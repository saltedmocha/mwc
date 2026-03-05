use std::{
    fs::File,
    io::{BufReader, BufWriter, Read, Write, stdout},
    path::PathBuf,
};

use anyhow::Context;
use clap::Parser;

fn main() {
    let arg: mwc::arg::ArgInput = mwc::arg::ArgInput::parse();
    let filepath: PathBuf = arg.get_filepath();
    let file: File = match File::open(&filepath).context(
        "Failed on trying to open file, check if file exists or isn't being used somewhere else",
    ) {
        Ok(f) => f,
        Err(err) => {
            println!("Failed to read file, {}", err);
            return;
        }
    };

    let mut reader: BufReader<File> = BufReader::new(file);
    let mut buf: Vec<u8> = Vec::new();
    if let Err(err) = reader
        .read_to_end(&mut buf)
        .context("Failing to parse file data into string")
    {
        println!(
            "Failed to parse file:\nPath: {:?}\nError: {}",
            &filepath, err
        );
        return;
    };

    let mut writer = BufWriter::new(stdout());
    let _ = writer.write_all(&buf);
}
