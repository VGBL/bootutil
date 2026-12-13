use object::elf::PT_LOAD;
use object::read::elf::{ElfFile32, ProgramHeader};
use object::{Object, ObjectSection};
use std::{fs, path::Path};

pub struct Elf {
    pub base: u32,
    pub bytes: Vec<u8>,
    pub vector_table: u32,
}

pub fn load(path: &Path, max_size: usize) -> Result<Elf, String> {
    let data = fs::read(path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    let elf = ElfFile32::<object::Endianness>::parse(&*data)
        .map_err(|e| format!("parsing {}: {e}", path.display()))?;
    let endian = elf.endian();
    let vector_table = elf
        .section_by_name(".vector_table")
        .ok_or(format!("{}: no .vector_table section", path.display()))?
        .address() as u32;

    let mut loads = Vec::new();
    for header in elf.elf_program_headers() {
        if header.p_type(endian) != PT_LOAD || header.p_filesz(endian) == 0 {
            continue;
        }
        let bytes = header
            .data(endian, &*data)
            .map_err(|_| format!("{}: bad program header", path.display()))?;
        let address = header.p_paddr(endian);
        let end = address
            .checked_add(header.p_filesz(endian))
            .ok_or("ELF load address overflow")?;
        // LLD can place a header-only segment before the vector table.
        if header.p_offset(endian) == 0 && bytes.starts_with(b"\x7fELF") && end <= vector_table {
            continue;
        }
        loads.push((address, end, bytes));
    }

    let base = loads
        .iter()
        .map(|(addr, _, _)| *addr)
        .min()
        .ok_or(format!("{}: nothing to load", path.display()))?;
    let end = loads.iter().map(|(_, end, _)| *end).max().unwrap();
    let size = (end - base) as usize;
    if size > max_size || !(base..end).contains(&vector_table) {
        return Err(format!(
            "{}: invalid load span or vector table",
            path.display()
        ));
    }
    let mut contents = vec![0xff; size];
    for (addr, _, bytes) in loads {
        let offset = (addr - base) as usize;
        contents[offset..offset + bytes.len()].copy_from_slice(bytes);
    }

    Ok(Elf {
        base,
        bytes: contents,
        vector_table,
    })
}
