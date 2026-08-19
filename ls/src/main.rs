use std::{io, path::PathBuf};

use clap::Parser;

#[derive(Parser)]
struct Args {
    file: PathBuf,

    #[arg(short, long)]
    all: bool,
}

fn main() -> io::Result<()> {
    let Args { file, all } = Args::parse();

    let mut file_names = file
        .read_dir()?
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let file_name = entry.file_name();
            let file_name_str = file_name.to_str().unwrap();
            if !all && file_name_str.starts_with(".") {
                return None;
            }
            Some(file_name)
        })
        .collect::<Vec<_>>();
    file_names.sort();

    dbg!(file_names);

    Ok(())
}
