use std::{fs, io, path::PathBuf};

use clap::Parser;

#[derive(Parser)]
struct Args {
    file: PathBuf,

    #[arg(short, long)]
    force: bool,

    #[arg(short, long)]
    recursive: bool,
}

fn main() -> io::Result<()> {
    let Args {
        file,
        force,
        recursive,
    } = Args::parse();

    if force || recursive {
        todo!();
    }

    fs::remove_file(file)
}
