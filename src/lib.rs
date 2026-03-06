use std::path::PathBuf;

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

pub mod arg;
