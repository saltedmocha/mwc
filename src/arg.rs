use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(name = "mwc")]
#[command(about = "Minimal implementation of mwc tool written in rust", long_about = None)]
pub struct ArgInput {
    /// Count number of bytes
    #[arg(short = 'c', long)]
    bytes: bool,
    /// Count number of lines
    #[arg(short = 'l', long)]
    lines: bool,
    /// Count number of words
    #[arg(short = 'w', long)]
    words: bool,
    /// Count number of characters
    #[arg(short = 'm', long)]
    chars: bool,

    /// Text files to read
    filepath: Option<PathBuf>,
}

impl ArgInput {
    pub fn get_bytes(&self) -> bool {
        self.bytes
    }

    pub fn get_lines(&self) -> bool {
        self.lines
    }

    pub fn get_words(&self) -> bool {
        self.words
    }

    pub fn get_chars(&self) -> bool {
        self.chars
    }

    pub fn get_filepath(self) -> PathBuf {
        if self.filepath.is_none() {
            return PathBuf::from("<stdin>");
        }

        self.filepath.unwrap()
    }
}
