use std::{fs, io, path::PathBuf};

use clap::Parser;

#[derive(Parser)]
struct Args {
    path: PathBuf,

    #[arg(short, long)]
    recursive: bool,
}

fn main() -> io::Result<()> {
    let Args { path, recursive } = Args::parse();

    if recursive {
        fs::create_dir_all(path)
    } else {
        fs::create_dir(path)
    }
}
