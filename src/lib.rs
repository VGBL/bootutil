pub mod elf;

use commkit::checksum::crc32;
use sha2::{Digest, Sha256};
use std::path::Path;
use vgbl::{
    boot::BootCandidate,
    hal::valid_cortex_m_vectors,
    segment::{ChecksumAlgorithm, ChecksumEntry, Entry, HeaderWriter},
    validation::{ImageValidator, ValidationTriggers},
};

const TARGET: &str = "stm32f446re";
pub const SLOT: u32 = 0x0802_0000;
const SLOT_SIZE: usize = (0x0808_0000 - SLOT) as usize;
const ALIGNMENT: usize = 512;
const VECTORS: u32 = SLOT + ALIGNMENT as u32;

pub fn segment(path: &Path, name: &str) -> Result<Vec<u8>, String> {
    let app = elf::load(path, SLOT_SIZE - ALIGNMENT)?;
    if app.base != VECTORS || app.vector_table != VECTORS {
        return Err(format!(
            "application must link its vector table at {VECTORS:#010x}"
        ));
    }
    encode(&app.bytes, name)
}

fn encode(payload: &[u8], name: &str) -> Result<Vec<u8>, String> {
    if payload.len() < 8 || payload.len() > SLOT_SIZE - ALIGNMENT {
        return Err("invalid application payload size".into());
    }
    let entry = u32::from_le_bytes(payload[4..8].try_into().unwrap());
    let mut buffer = [0; ALIGNMENT];
    let mut writer = HeaderWriter::new(&mut buffer, payload.len() as u32);
    for entry in [
        Entry::Name(name),
        Entry::Target(TARGET),
        Entry::Jump(entry),
        Entry::Checksum(ChecksumEntry {
            algorithm: ChecksumAlgorithm::Crc32,
            triggers: ValidationTriggers::COLD_BOOT.union(ValidationTriggers::UPDATE),
            offset: 0,
            len: payload.len() as u32,
            value: crc32(payload),
        }),
    ] {
        writer
            .push(&entry)
            .map_err(|e| format!("segment entry: {e:?}"))?;
    }
    let header = writer
        .finish(0, ALIGNMENT as u32, |data| Sha256::digest(data).into())
        .map_err(|e| format!("segment header: {e:?}"))?;
    if header.data_offset() != ALIGNMENT as u32 {
        return Err("header exceeds the reserved vector offset".into());
    }
    let mut segment = header.bytes().to_vec();
    segment.resize(ALIGNMENT, 0xff);
    segment.extend_from_slice(payload);
    validate(&segment)?;
    Ok(segment)
}

pub fn validate(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() > SLOT_SIZE {
        return Err("application exceeds its flash slot".into());
    }
    let image = BootCandidate {
        address: SLOT,
        bytes,
    };
    let target = ImageValidator::validate(&image, TARGET)
        .map_err(|e| format!("application validation: {e:?}"))?;
    if !valid_cortex_m_vectors(&image, target, 0x2000_0000..0x2002_0000, ALIGNMENT as u32) {
        return Err("invalid application stack or reset vector".into());
    }
    Ok(())
}

#[cfg(test)]
#[path = "../test/segment.rs"]
mod tests;
