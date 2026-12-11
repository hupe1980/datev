//! Windows-1252, both ways. Not Latin-1: `0x80` is `€`, `0x84` `„`, `0x96` `–`; five bytes have
//! no character and are refused.

/// The characters of `0x80`–`0x9F`; `'\0'` marks the five unassigned bytes.
const HIGH: [char; 32] = [
    '€', '\0', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\0', 'Ž', '\0', //
    '\0', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\0', 'ž', 'Ÿ',
];

/// The character of `byte`, or `None` for an unassigned byte.
pub(crate) fn decode(byte: u8) -> Option<char> {
    match byte {
        0x80..=0x9F => Some(HIGH[usize::from(byte - 0x80)]).filter(|c| *c != '\0'),
        _ => Some(char::from(byte)),
    }
}

/// The byte of `ch`, or `None` if Windows-1252 has no byte for it.
pub(crate) fn encode(ch: char) -> Option<u8> {
    match u32::from(ch) {
        0x00..=0x7F | 0xA0..=0xFF => u8::try_from(u32::from(ch)).ok(),
        _ => HIGH.iter().position(|c| *c == ch && ch != '\0').and_then(|i| u8::try_from(i + 0x80).ok()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_every_assigned_byte() {
        for byte in 0..=255u8 {
            if let Some(ch) = decode(byte) {
                assert_eq!(encode(ch), Some(byte));
            }
        }
        assert_eq!(encode('€'), Some(0x80));
        assert_eq!(encode('ł'), None);
        assert_eq!(encode('\u{81}'), None);
    }

    /// All 256 bytes against Unicode's mapping (via Python's codec).
    #[test]
    fn matches_unicodes_table() {
        let table = include_str!("../tests/data/cp1252.tsv");
        let mut seen = 0;
        for line in table.lines().filter(|l| !l.starts_with('#') && !l.starts_with("byte")) {
            let (byte, code) = line.split_once('\t').unwrap();
            let byte = u8::from_str_radix(byte.trim_start_matches("0x"), 16).unwrap();
            let expected = (code != "-").then(|| {
                char::from_u32(
                    u32::from_str_radix(code.trim_start_matches("U+").trim_start_matches("0x"), 16).unwrap(),
                )
                .unwrap()
            });
            assert_eq!(decode(byte), expected, "byte {byte:#04x}");
            seen += 1;
        }
        assert_eq!(seen, 256);
    }
}
