use std::{env, fs, path::Path, process::ExitCode};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [command, input, output, rest @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    if command != "segment" || rest.len() > 1 {
        return Err(USAGE.into());
    }
    let elf = Path::new(input);
    let name = rest
        .first()
        .map(String::as_str)
        .or_else(|| elf.file_stem()?.to_str())
        .ok_or("missing application name")?;
    let bytes = bootutil::segment(elf, name)?;
    if fs::canonicalize(elf).ok() == fs::canonicalize(output).ok() {
        return Err("choose an output file separate from the ELF".into());
    }
    fs::write(output, &bytes).map_err(|e| format!("writing {output}: {e}"))?;
    println!(
        "{output}: {} bytes at {:#010x}",
        bytes.len(),
        bootutil::SLOT
    );
    Ok(())
}

const USAGE: &str = "usage: bootutil segment <input.elf> <output.bin> [name]";
