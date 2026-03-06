use std::{
    fs::File,
    io::{BufReader, Read},
    path::PathBuf,
    time::Instant,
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
    // TODO: Benchmarking different sizes of buffer
    let start_read = Instant::now();
    let capacity: usize = 1024 * 256;
    let mut reader: BufReader<File> = BufReader::new(file);
    let mut buf: Vec<u8> = Vec::with_capacity(capacity);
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
    let end_read = start_read.elapsed();
    println!("Read time: {:?}", end_read);
}
