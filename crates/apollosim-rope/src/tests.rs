use super::*;
use sha2::{Digest, Sha256};

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// A listing of every bank, each word given, its bugger word set so that it sums to its number.
fn listing(edit: impl Fn(usize, &mut Vec<u16>)) -> String {
    let mut text = String::from("; a test listing\n");
    for bank in 0..BANKS {
        let mut words = vec![0u16; BANK_WORDS];
        words[0] = u16::try_from(bank).unwrap();
        edit(bank, &mut words);
        text.push_str(&format!("BANK={bank:o}, V\n"));
        for line in words.chunks(8) {
            let line: Vec<String> = line.iter().map(|word| format!("{word:05o}")).collect();
            text.push_str(&line.join(" "));
            text.push('\n');
        }
    }
    text
}

#[test]
fn crate_name_is_published() {
    assert_eq!(CRATE, "apollosim-rope");
}

#[test]
fn the_listing_is_the_upstream_file() {
    assert_eq!(
        hex(LUMINARY099.as_bytes()),
        "edad1f7d07f2ac9b35ac47a96b223cbbe96535c0ea1daf323e2e830a924abe93"
    );
}

#[test]
fn luminary099_loads_and_every_bank_sums_to_its_number() {
    let rope = Rope::luminary099();
    for bank in 0..BANKS {
        let sum = bank_sum(rope.bank(bank));
        let number = u16::try_from(bank).unwrap();
        assert!(sum == number || sum == !number & 0o77777, "bank {bank:o}");
    }
    assert_eq!(hex(&rope.image()), LUMINARY099_IMAGE_SHA256);
    assert_eq!(rope.image().len(), BANKS * BANK_WORDS * 2);
}

#[test]
fn known_words_of_luminary099() {
    let rope = Rope::luminary099();
    // Source: [SRC-30 p. 1590] — the first words of the listing, fixed addresses 4000 to 4002;
    // 4000, the GOJAM restart entry, is INHINT (00004).
    assert_eq!(rope.word(2, 0), 0o00004);
    assert_eq!(rope.word(2, 1), 0o34054);
    assert_eq!(rope.banks()[2][0], 0o00004);
    assert_eq!(rope.bank(2)[..3], [0o00004, 0o34054, 0o56006]);
}

#[test]
fn comanche055_is_the_upstream_file_and_every_bank_sums_to_its_number() {
    assert_eq!(
        hex(COMANCHE055.as_bytes()),
        "5a910b1d69cf9ef3b0f1ecc241271e0dd15f27e305d533028061ed2b71ffafcf"
    );
    let rope = Rope::comanche055();
    for bank in 0..BANKS {
        let sum = bank_sum(rope.bank(bank));
        let number = u16::try_from(bank).unwrap();
        assert!(sum == number || sum == !number & 0o77777, "bank {bank:o}");
    }
    assert_eq!(hex(&rope.image()), COMANCHE055_IMAGE_SHA256);
    // Fixed address 4000, the restart entry, is INHINT in both programs.
    assert_eq!(rope.word(2, 0), 0o00004);
    assert_ne!(rope, Rope::luminary099());
}

#[test]
fn ones_complement_sums() {
    assert_eq!(bank_sum(&[1, 2]), 3);
    // −0 adds as +0, and 5 + (−5) is +0.
    assert_eq!(bank_sum(&[0o77777]), 0);
    assert_eq!(bank_sum(&[5, 0o77772]), 0);
    assert_eq!(bank_sum(&[0o77772]), 0o77772);
    // Overflow wraps around: 37777 + 1 = 1 (end-around), as in the AGC self-check.
    assert_eq!(bank_sum(&[0o37777, 1]), 1);
    // Negative overflow: −37777 − 1 = −1.
    assert_eq!(bank_sum(&[0o40000, 0o77776]), 0o77776);
}

#[test]
fn a_built_listing_parses_with_unused_words() {
    let text = listing(|_, _| {}).replacen("00000", "@", 3);
    let rope = Rope::parse(&text).unwrap();
    assert_eq!(rope.word(0o43, 0), 0o43);
    assert_eq!(rope.word(0, 0), 0);
    assert!(format!("{rope:?}").contains("Rope"));
}

#[test]
fn errors_name_the_line() {
    let bad_sum = listing(|bank, words| {
        if bank == 3 {
            words[7] = 1;
        }
    });
    let error = Rope::parse(&bad_sum).unwrap_err();
    assert!(error.message.contains("bank 03 sums to"), "{error}");
    assert_eq!(error.line, 1 + 3 * 129 + 1);

    let short =
        listing(|_, _| {}).replacen("00000 00000 00000 00000 00000 00000 00000 00000\n", "", 1);
    assert!(
        Rope::parse(&short)
            .unwrap_err()
            .message
            .contains("holds 1016 words")
    );

    let long = listing(|_, _| {}).replacen("BANK=1, V\n", "BANK=1, V\n00000\n", 1);
    assert!(
        Rope::parse(&long)
            .unwrap_err()
            .message
            .contains("more than 1024")
    );

    let cases = [
        ("00000\n", "line 1: words before the first BANK="),
        ("BANK=44\n", "line 1: no such bank \"44\""),
        ("BANK=8\n", "line 1: no such bank \"8\""),
        (
            "BANK=0\n0001\n",
            "line 2: \"0001\" is not a five-digit octal word",
        ),
        ("BANK=0\n00009\n", "line 2: \"00009\" is not an octal word"),
        ("", "bank 00 is missing"),
    ];
    for (text, expected) in cases {
        let error = Rope::parse(text).unwrap_err();
        assert_eq!(error.to_string(), expected);
    }
    let twice = format!("{}BANK=2\n", listing(|_, _| {}));
    assert!(
        Rope::parse(&twice)
            .unwrap_err()
            .message
            .contains("bank 02 appears twice")
    );
    let missing = listing(|_, _| {}).replace("BANK=43, V", "; gone");
    let missing: String = missing
        .lines()
        .take(1 + 35 * 129)
        .map(|line| format!("{line}\n"))
        .collect();
    assert_eq!(
        Rope::parse(&missing).unwrap_err().to_string(),
        "bank 43 is missing"
    );
    let _: &dyn std::error::Error = &Error {
        line: 0,
        message: String::new(),
    };
}
