//! Bytes to lines to fields, and back: encodings, CR LF, quoting.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use crate::cp1252;
use crate::error::{Error, ErrorKind, Result};

/// The character set of a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Encoding {
    /// Windows-1252, without a byte order mark: DATEV's default and what new batches use.
    #[doc(alias = "ANSI")]
    Windows1252,
    /// UTF-8 with a byte order mark (`EF BB BF`). Without the mark DATEV reads Windows-1252.
    Utf8,
}

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The text of `bytes` and the encoding it was in.
pub(crate) fn decode(bytes: &[u8]) -> Result<(Cow<'_, str>, Encoding)> {
    if bytes.is_empty() {
        return Err(Error::new(ErrorKind::Empty));
    }
    if let Some(rest) = bytes.strip_prefix(BOM) {
        return match core::str::from_utf8(rest) {
            Ok(text) => Ok((Cow::Borrowed(text), Encoding::Utf8)),
            Err(e) => {
                let line = line_of(&rest[..e.valid_up_to()]);
                Err(Error::at(line, None, ErrorKind::InvalidUtf8))
            }
        };
    }
    if bytes.starts_with(b"\xFE\xFF") || bytes.starts_with(b"\xFF\xFE") || bytes.starts_with(b"\0\0\xFE\xFF")
    {
        return Err(Error::new(ErrorKind::Encoding));
    }
    if bytes.is_ascii() {
        // ASCII is the same in both; no copy.
        return Ok((Cow::Borrowed(core::str::from_utf8(bytes).unwrap_or_default()), Encoding::Windows1252));
    }
    let mut text = String::with_capacity(bytes.len() + bytes.len() / 2);
    for (i, &byte) in bytes.iter().enumerate() {
        match cp1252::decode(byte) {
            Some(ch) => text.push(ch),
            None => {
                return Err(Error::at(line_of(&bytes[..i]), None, ErrorKind::UndefinedByte { byte }));
            }
        }
    }
    Ok((Cow::Owned(text), Encoding::Windows1252))
}

/// The line number of the byte after `before`.
#[allow(clippy::naive_bytecount)] // once per error, no dependency for it
fn line_of(before: &[u8]) -> u32 {
    let lines = before.iter().filter(|b| **b == b'\n').count();
    u32::try_from(lines).unwrap_or(u32::MAX - 1) + 1
}

/// The lines of `text`, each without its CR LF; every line, the last included, must end with
/// CR LF.
pub(crate) fn lines(text: &str) -> impl Iterator<Item = Result<(u32, &str)>> {
    let mut rest = text;
    let mut number: u32 = 0;
    core::iter::from_fn(move || {
        if rest.is_empty() {
            return None;
        }
        number = number.saturating_add(1);
        let end = rest.find('\n');
        let (line, next) = match end {
            Some(i) => (&rest[..i], &rest[i + 1..]),
            None => (rest, ""),
        };
        rest = next;
        match line.strip_suffix('\r') {
            Some(line) if end.is_some() && !line.contains('\r') => Some(Ok((number, line))),
            _ => {
                rest = "";
                Some(Err(Error::at(number, None, ErrorKind::LineEnding)))
            }
        }
    })
}

/// One field of a line, as written: `raw` still has its quotes doubled.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Raw<'a> {
    pub(crate) quoted: bool,
    raw: &'a str,
}

impl<'a> Raw<'a> {
    /// The field's text, quotes undone.
    pub(crate) fn text(self) -> Cow<'a, str> {
        if self.quoted && self.raw.contains('"') {
            Cow::Owned(self.raw.replace("\"\"", "\""))
        } else {
            Cow::Borrowed(self.raw)
        }
    }
}

/// The first `limit` fields of `line`, split at `;` outside quotes, and the number of fields.
/// Fields past `limit` are checked and counted, not kept, so a line of semicolons costs no
/// memory.
pub(crate) fn fields(line: &str, number: u32, limit: usize) -> Result<(Vec<Raw<'_>>, usize)> {
    let mut out = Vec::with_capacity(limit.min(line.len() + 1));
    let mut count = 0usize;
    let mut rest = line;
    loop {
        let field = u8::try_from(count + 1).ok();
        let error = |kind| Error::at(number, field, kind);
        let (raw, after) = if let Some(inner) = rest.strip_prefix('"') {
            let mut end = None;
            let mut chars = inner.char_indices();
            while let Some((i, ch)) = chars.next() {
                if ch == '"' {
                    if inner[i + 1..].starts_with('"') {
                        chars.next();
                    } else {
                        end = Some(i);
                        break;
                    }
                }
            }
            let end = end.ok_or_else(|| error(ErrorKind::Quote))?;
            let after = &inner[end + 1..];
            if !after.is_empty() && !after.starts_with(';') {
                return Err(error(ErrorKind::Quote));
            }
            (Raw { quoted: true, raw: &inner[..end] }, after)
        } else {
            let end = rest.find(';').unwrap_or(rest.len());
            let raw = &rest[..end];
            if raw.contains('"') {
                return Err(error(ErrorKind::Quote));
            }
            (Raw { quoted: false, raw }, &rest[end..])
        };
        if let Some(position) = raw.raw.chars().position(char::is_control) {
            return Err(error(ErrorKind::ControlCharacter { position: position + 1 }));
        }
        if out.len() < limit {
            out.push(raw);
        }
        count += 1;
        match after.strip_prefix(';') {
            Some(next) => rest = next,
            None => return Ok((out, count)),
        }
    }
}

/// Appends `text` as a field: quoted with quotes doubled, or bare.
pub(crate) fn write_field(out: &mut String, quoted: bool, text: &str) {
    if quoted {
        out.push('"');
        for ch in text.chars() {
            if ch == '"' {
                out.push('"');
            }
            out.push(ch);
        }
        out.push('"');
    } else {
        out.push_str(text);
    }
}

/// The bytes of `text` in `encoding`. Every character was checked to be encodable on the way
/// in, so nothing is replaced.
pub(crate) fn encode(text: &str, encoding: Encoding) -> Vec<u8> {
    match encoding {
        Encoding::Utf8 => {
            let mut out = Vec::with_capacity(BOM.len() + text.len());
            out.extend_from_slice(BOM);
            out.extend_from_slice(text.as_bytes());
            out
        }
        Encoding::Windows1252 => text
            .chars()
            .filter_map(|ch| {
                let byte = cp1252::encode(ch);
                debug_assert!(byte.is_some(), "unchecked character {ch:?}");
                byte
            })
            .collect(),
    }
}

/// The first character of `text` Windows-1252 cannot write, with its 1-based position.
pub(crate) fn unencodable(text: &str) -> Option<ErrorKind> {
    text.chars()
        .position(|ch| cp1252::encode(ch).is_none())
        .and_then(|i| Some(ErrorKind::Unencodable { ch: text.chars().nth(i)?, position: i + 1 }))
}

/// The first control character of `text`, with its 1-based position.
pub(crate) fn control(text: &str) -> Option<ErrorKind> {
    text.chars().position(char::is_control).map(|i| ErrorKind::ControlCharacter { position: i + 1 })
}

/// One field as stored: its text with quotes undone, and whether the file quoted it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Cell {
    pub(crate) field: u8,
    pub(crate) quoted: bool,
    pub(crate) text: alloc::boxed::Box<str>,
}
