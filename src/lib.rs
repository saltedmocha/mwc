use std::{fmt::Display, path::PathBuf};

pub struct CountInfo {
    pub bytes: Option<u32>,
    pub chars: Option<u32>,
    pub lines: Option<u32>,
    pub words: Option<u32>,
}

pub struct WordCount {
    pub filepath: PathBuf,
    pub wc: CountInfo,
}

impl CountInfo {
    pub fn new(
        bytes: Option<u32>,
        chars: Option<u32>,
        lines: Option<u32>,
        words: Option<u32>,
    ) -> Self {
        CountInfo {
            bytes,
            chars,
            lines,
            words,
        }
    }
}

impl WordCount {
    pub fn add_bytes_count(&mut self, bytes_vec: Vec<u8>) {
        let mut count: u32 = 0;

        for _ in bytes_vec.iter() {
            count = count.saturating_add(1);
        }

        self.wc.bytes = Some(count);
    }

    pub fn add_char_count(&mut self, chars: &u8) {
        if self.wc.chars.is_none() {
            self.wc.chars = Some(0);
        }

        if chars.is_ascii()
            && let Some(count) = self.wc.chars
        {
            self.wc.chars = Some(count.saturating_add(1));
        }
    }

    pub fn add_line_count(&mut self, lines: &u8) {
        if !lines.is_ascii_control() {
            println!("Input is not a valid utf-8 control");
            return;
        }

        if self.wc.lines.is_none() {
            self.wc.lines = Some(0)
        }

        let Some(char_cvt) = char::from_digit((*lines).into(), 10) else {
            println!("Failed to parse input into char, please make sure input is valid utf-8");
            return;
        };

        if (char_cvt == '\n' || char_cvt == '\r')
            && let Some(count) = self.wc.lines
        {
            self.wc.lines = Some(count.saturating_add(1));
        }
    }

    pub fn add_words_count(&mut self, words: &u8) {
        if self.wc.words.is_none() {
            self.wc.words = Some(0)
        }

        if words.is_ascii_whitespace()
            && let Some(count) = self.wc.words
        {
            self.wc.words = Some(count.saturating_add(1));
        }
    }
}

impl Display for WordCount {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let byte_string: String = {
            if self.wc.bytes.is_some()
                && let Some(byte_count) = self.wc.bytes
            {
                format!("\t{}\t", byte_count)
            } else {
                String::new()
            }
        };

        let char_string: String = {
            if self.wc.chars.is_some()
                && let Some(char_count) = self.wc.chars
            {
                format!("\t{}\t", char_count)
            } else {
                String::new()
            }
        };

        let line_string: String = {
            if self.wc.lines.is_some()
                && let Some(line_count) = self.wc.lines
            {
                format!("\t{}\t", line_count)
            } else {
                String::new()
            }
        };

        let word_string: String = {
            if self.wc.words.is_some()
                && let Some(word_count) = self.wc.words
            {
                format!("\t{}\t", word_count)
            } else {
                String::new()
            }
        };

        write!(
            f,
            "{}{}{}{}{}",
            byte_string,
            char_string,
            line_string,
            word_string,
            self.filepath.display()
        )
    }
}

pub mod arg;
