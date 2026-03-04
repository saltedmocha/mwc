use std::{
    fs::File,
    io::{BufReader, Read},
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

    // About 16MB, while testing with test.txt it seems to be faster than 8/32MB
    // Benchmarking needed
    let capacity: usize = 1024 * 128;
    let mut reader: BufReader<File> = BufReader::with_capacity(capacity, file);
    let mut buf: String = String::new();
    if let Err(err) = reader
        .read_to_string(&mut buf)
        .context("Failing to parse file data into string")
    {
        println!(
            "Failed to parse file:\nPath: {:?}\nError: {}",
            &filepath, err
        );
        return;
    };
    println!("{}", buf);
}
