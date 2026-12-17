//! The Luminary099 source behind the rope (APS-88): for each word of fixed memory, the listing
//! line that assembled it, to show what the computer is running.
//!
//! The map is read from `data/Luminary099.map`, made from the yaYUL assembly listing published
//! by the Virtual AGC project; its words are checked against the rope by the crate's tests.

use std::sync::OnceLock;

use crate::{BANK_WORDS, BANKS, Error};

/// The Luminary099 source map: one line per listing line that assembles to rope words.
pub const LUMINARY099_MAP: &str = include_str!("../data/Luminary099.map");

/// The Comanche055 source map (APS-114): the listing line behind each word of
/// [`crate::COMANCHE055`].
pub const COMANCHE055_MAP: &str = include_str!("../data/Comanche055.map");

/// A line of the listing that assembled to words of the rope.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLine {
    /// The fixed bank (fixed-fixed 4000–7777 are banks 2 and 3).
    pub bank: usize,
    /// The first word's offset in the bank, 0–1777.
    pub offset: usize,
    /// The words the line assembled to (two for a double-precision constant), as listed.
    pub words: Vec<u16>,
    /// The source file, without `.agc`.
    pub file: usize,
    /// The line in the source file, counted from 1.
    pub line: u32,
    /// The source text, label first, as listed.
    pub text: String,
}

impl SourceLine {
    /// The label the line defines, if any.
    #[must_use]
    pub fn label(&self) -> Option<&str> {
        if self.text.starts_with(' ') {
            None
        } else {
            self.text.split_whitespace().next()
        }
    }

    /// The address as the listing writes it: `BB,AAAA` for a switchable bank, `AAAA`
    /// (4000–7777) in fixed-fixed memory.
    #[must_use]
    pub fn address(&self) -> String {
        address(self.bank, self.offset)
    }
}

/// A fixed-memory word's address as the listing writes it: `BB,AAAA` for banks 0, 1 and 4–43,
/// `AAAA` (4000–7777) for banks 2 and 3.
#[must_use]
pub fn address(bank: usize, offset: usize) -> String {
    match bank {
        2 | 3 => format!("{:04o}", 0o4000 + (bank - 2) * BANK_WORDS + offset),
        _ => format!("{bank:02o},{:04o}", 0o2000 + offset),
    }
}

/// The listing lines of a rope, by address.
#[derive(Debug, Clone)]
pub struct SourceMap {
    files: Vec<String>,
    lines: Vec<SourceLine>,
    /// For each word, its line's index plus one (0: none).
    at: Box<[[u32; BANK_WORDS]; BANKS]>,
}

impl SourceMap {
    /// The Luminary099 listing, read once.
    ///
    /// # Panics
    ///
    /// Never: the embedded map is checked by the crate's tests.
    #[must_use]
    pub fn luminary099() -> &'static Self {
        static MAP: OnceLock<SourceMap> = OnceLock::new();
        MAP.get_or_init(|| Self::parse(LUMINARY099_MAP).expect("the embedded map is valid"))
    }

    /// The Comanche055 listing, read once (APS-114).
    ///
    /// # Panics
    ///
    /// Never: the embedded map is checked by the crate's tests.
    #[must_use]
    pub fn comanche055() -> &'static Self {
        static MAP: OnceLock<SourceMap> = OnceLock::new();
        MAP.get_or_init(|| Self::parse(COMANCHE055_MAP).expect("the embedded map is valid"))
    }

    /// Reads a source map.
    ///
    /// - `#` starts a comment line.
    /// - `F n name` names file `n`.
    /// - `BB AAAA w,w f l text`: bank and address (octal, 2000–3777), the words (octal), file,
    ///   line and the source text, in address order.
    ///
    /// # Errors
    ///
    /// The first line that cannot be read.
    pub fn parse(text: &str) -> Result<Self, Error> {
        let mut map = Self {
            files: Vec::new(),
            lines: Vec::new(),
            at: Box::new([[0; BANK_WORDS]; BANKS]),
        };
        for (index, raw) in text.lines().enumerate() {
            let error = |message: &str| Error {
                line: index + 1,
                message: message.into(),
            };
            if raw.is_empty() || raw.starts_with('#') {
                continue;
            }
            if let Some(file) = raw.strip_prefix("F ") {
                let (n, name) = file.split_once(' ').ok_or_else(|| error("file name"))?;
                if n.parse() != Ok(map.files.len()) {
                    return Err(error("file number out of order"));
                }
                map.files.push(name.into());
                continue;
            }
            let mut fields = raw.splitn(6, ' ');
            let mut next = |what: &str| fields.next().ok_or_else(|| error(what));
            let bank = usize::from_str_radix(next("bank")?, 8).map_err(|_| error("bank"))?;
            let address =
                usize::from_str_radix(next("address")?, 8).map_err(|_| error("address"))?;
            let words = next("words")?
                .split(',')
                .map(|w| u16::from_str_radix(w, 8).ok().filter(|&w| w <= 0o77777))
                .collect::<Option<Vec<u16>>>()
                .ok_or_else(|| error("words"))?;
            let file: usize = next("file")?.parse().map_err(|_| error("file"))?;
            let line: u32 = next("line")?.parse().map_err(|_| error("line"))?;
            let text = next("text").unwrap_or_default();
            let offset = address.checked_sub(0o2000).unwrap_or(usize::MAX);
            if bank >= BANKS || offset >= BANK_WORDS || offset + words.len() > BANK_WORDS {
                return Err(error("address out of the rope"));
            }
            if file >= map.files.len() {
                return Err(error("unknown file"));
            }
            let span = offset..offset + words.len();
            map.lines.push(SourceLine {
                bank,
                offset,
                words,
                file,
                line,
                text: text.into(),
            });
            let id = u32::try_from(map.lines.len()).map_err(|_| error("too many lines"))?;
            for word in &mut map.at[bank][span] {
                *word = id;
            }
        }
        Ok(map)
    }

    /// Every line, in address order.
    #[must_use]
    pub fn lines(&self) -> &[SourceLine] {
        &self.lines
    }

    /// The index in [`Self::lines`] of the line that assembled the word at `offset` in `bank`.
    #[must_use]
    pub fn index(&self, bank: usize, offset: usize) -> Option<usize> {
        let id = *self.at.get(bank)?.get(offset)?;
        (id > 0).then(|| id as usize - 1)
    }

    /// The line that assembled the word at `offset` in `bank`.
    #[must_use]
    pub fn line(&self, bank: usize, offset: usize) -> Option<&SourceLine> {
        self.index(bank, offset).map(|i| &self.lines[i])
    }

    /// The source file's name, without `.agc`.
    #[must_use]
    pub fn file(&self, line: &SourceLine) -> &str {
        &self.files[line.file]
    }

    /// The line that defines `label`, ignoring case.
    #[must_use]
    pub fn label(&self, label: &str) -> Option<&SourceLine> {
        self.lines
            .iter()
            .find(|l| l.label().is_some_and(|own| own.eq_ignore_ascii_case(label)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rope;

    #[test]
    fn every_word_listed_is_the_ropes() {
        let (map, rope) = (SourceMap::luminary099(), Rope::luminary099());
        let mut listed = 0;
        for line in map.lines() {
            for (i, &word) in line.words.iter().enumerate() {
                assert_eq!(map.line(line.bank, line.offset + i), Some(line));
                assert_eq!(rope.word(line.bank, line.offset + i), word, "{}", line.text);
                listed += 1;
            }
        }
        // All but the unused words and the banks' check sums.
        assert!(listed > 36_500, "{listed}");
        assert_eq!(map.lines().len(), 35_831);
        assert!(rope.word(2, 0) == 0o00004 && map.line(2, 0).unwrap().text.contains("INHINT"));
    }

    #[test]
    fn lines_have_a_file_a_label_and_an_address() {
        let map = SourceMap::luminary099();
        let p63 = map.label("p63lm").unwrap();
        assert_eq!(map.file(p63), "THE_LUNAR_LANDING");
        assert_eq!(
            (p63.bank, p63.address(), p63.line),
            (0o32, "32,2776".into(), 47)
        );
        assert_eq!(p63.label(), Some("P63LM"));
        let go = map.line(2, 0).unwrap();
        assert_eq!((go.address(), go.label()), ("4000".into(), None));
        assert_eq!(address(3, 0o1777), "7777");
        assert_eq!(
            map.index(2, 0),
            Some(map.lines().iter().position(|l| l == go).unwrap())
        );
        assert!(map.label("NOSUCHLABEL").is_none());
        assert!(map.line(BANKS, 0).is_none() && map.line(0, BANK_WORDS).is_none());
    }

    #[test]
    fn every_word_of_the_comanche055_map_is_the_ropes() {
        let (map, rope) = (SourceMap::comanche055(), Rope::comanche055());
        let mut listed = 0;
        for line in map.lines() {
            for (i, &word) in line.words.iter().enumerate() {
                assert_eq!(map.line(line.bank, line.offset + i), Some(line));
                assert_eq!(rope.word(line.bank, line.offset + i), word, "{}", line.text);
                listed += 1;
            }
        }
        // Every used word but the banks' check sums.
        assert_eq!(listed, 36_504);
        assert_eq!(map.lines().len(), 35_642);
        let p40 = map.label("P40CSM").unwrap();
        assert_eq!(
            (map.file(p40), p40.address(), p40.line),
            ("P40-P47", "24,2073".into(), 55)
        );
        assert_eq!(map.file(map.label("P61").unwrap()), "P61-P67");
        assert_eq!(map.label("GOTOPOOH").unwrap().address(), "4106");
        // The two programs keep their own maps.
        assert!(SourceMap::luminary099().label("P40CSM").is_none());
        assert!(map.label("P63LM").is_none());
    }

    #[test]
    fn a_bad_map_names_its_line() {
        for (text, line, message) in [
            ("F 1 X\n", 1, "file number out of order"),
            ("F 0\n", 1, "file name"),
            ("F 0 X\n02 2000 1 1 1 X\n", 2, "unknown file"),
            (
                "F 0 X\n# c\n44 2000 1 0 1 X\n",
                3,
                "address out of the rope",
            ),
            ("F 0 X\n02 1777 1 0 1 X\n", 2, "address out of the rope"),
            ("F 0 X\n02 3777 1,1 0 1 X\n", 2, "address out of the rope"),
            ("F 0 X\n9 2000 1 0 1 X\n", 2, "bank"),
            ("F 0 X\n02 x 1 0 1 X\n", 2, "address"),
            ("F 0 X\n02 2000 x 0 1 X\n", 2, "words"),
            ("F 0 X\n02 2000 1,177777 0 1 X\n", 2, "words"),
            ("F 0 X\n02 2000 1 x 1 X\n", 2, "file"),
            ("F 0 X\n02 2000 1 0 x X\n", 2, "line"),
            ("F 0 X\n02\n", 2, "address"),
        ] {
            let e = SourceMap::parse(text).unwrap_err();
            assert_eq!((e.line, e.message.as_str()), (line, message), "{text}");
        }
        let map = SourceMap::parse("F 0 X\n02 2000 1 0 7\n").unwrap();
        assert_eq!(map.lines()[0].text, "");
    }
}
