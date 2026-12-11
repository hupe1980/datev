//! A booking line, compact: the texts of its non-empty fields in one buffer, eight bytes per
//! field, and one bit per empty field written with the other quoting than its type's. A line
//! read costs at most a few times its size, however it is written.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use crate::layout::{FIELDS, Kind};

/// Whether DATEV writes field `field` quoted: text fields are, others are not.
pub(crate) fn is_text(field: u8) -> bool {
    FIELDS.get(usize::from(field).wrapping_sub(1)).is_some_and(|f| f.kind == Kind::Text)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Slot {
    /// End of the field's text in `Row::text`.
    end: u32,
    field: u8,
    quoted: bool,
}

/// One field of a row: its number, whether it is quoted, its text with quotes undone.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Entry<'a> {
    pub(crate) field: u8,
    pub(crate) quoted: bool,
    pub(crate) text: &'a str,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Row {
    text: Box<str>,
    slots: Box<[Slot]>,
    /// Bit `n - 1`: empty field `n` is written with the other quoting than its type's.
    flipped: u128,
}

impl Row {
    /// The non-empty fields, by number.
    pub(crate) fn iter(&self) -> impl Iterator<Item = Entry<'_>> {
        let mut start = 0;
        self.slots.iter().map(move |slot| {
            let end = slot.end as usize;
            let text = self.text.get(start..end).unwrap_or_default();
            start = end;
            Entry { field: slot.field, quoted: slot.quoted, text }
        })
    }

    /// The text of field `field`, if not empty.
    pub(crate) fn get(&self, field: u8) -> Option<&str> {
        let i = self.slots.binary_search_by_key(&field, |s| s.field).ok()?;
        let start = i.checked_sub(1).map_or(0, |p| self.slots[p].end as usize);
        self.text.get(start..self.slots[i].end as usize)
    }

    /// Whether the empty field `field` is written `""`.
    pub(crate) fn quotes_empty(&self, field: u8) -> bool {
        let flipped = field > 0 && field <= 128 && self.flipped >> (field - 1) & 1 == 1;
        is_text(field) != flipped
    }

    /// This row with field `field` set to `text`, quoted as its type says; empty clears it.
    pub(crate) fn with(&self, field: u8, text: &str) -> Self {
        let mut out = Builder::new(self.text.len() + text.len(), self.slots.len() + 1);
        let mut placed = false;
        for f in self.iter() {
            if !placed && f.field >= field {
                out.push(field, is_text(field), text);
                placed = true;
            }
            if f.field != field {
                out.push(f.field, f.quoted, f.text);
            }
        }
        if !placed {
            out.push(field, is_text(field), text);
        }
        let mut row = out.finish();
        row.flipped = self.flipped & !bit(field);
        row
    }
}

fn bit(field: u8) -> u128 {
    if field == 0 || field > 128 { 0 } else { 1 << (field - 1) }
}

/// Builds a row from fields in ascending order.
pub(crate) struct Builder {
    text: String,
    slots: Vec<Slot>,
    flipped: u128,
}

impl Builder {
    pub(crate) fn new(text: usize, fields: usize) -> Self {
        Self { text: String::with_capacity(text), slots: Vec::with_capacity(fields), flipped: 0 }
    }

    pub(crate) fn push(&mut self, field: u8, quoted: bool, text: &str) {
        if text.is_empty() {
            if quoted != is_text(field) {
                self.flipped |= bit(field);
            }
            return;
        }
        self.text.push_str(text);
        let end = u32::try_from(self.text.len()).unwrap_or(u32::MAX);
        self.slots.push(Slot { end, field, quoted });
    }

    pub(crate) fn finish(self) -> Row {
        Row { text: self.text.into_boxed_str(), slots: self.slots.into_boxed_slice(), flipped: self.flipped }
    }
}
