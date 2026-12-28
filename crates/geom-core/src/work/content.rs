//! **What a kept result was worked out from, as 128 bits** ([`Content`]):
//! how one entry of a store is told from another in a count of work
//! ([`super::Held`]).
//!
//! It is a digest and compares nothing whole, so it names an entry in a
//! count and never finds a value: two inputs that shared one would be
//! counted once for both, and would change no answer.

use core::hash::Hasher;

use crate::Real;

/// A function's input, written word by word: each list behind its length
/// and each variant behind its tag, so that two inputs that differ write
/// two runs of words. A number is its bits, never a rounding of them.
///
/// It is a [`Hasher`], so a key that is `Hash` writes itself.
#[derive(Clone, Copy, Debug)]
pub struct Content(u128);

impl Content {
    // work-bound: unspendable — no loop: a digest's start
    const START: u128 = 0x243f_6a88_85a3_08d3_1319_8a2e_0370_7344;
    // work-bound: unspendable — no loop: a digest's factor, odd so that a step loses nothing
    const FACTOR: u128 = 0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835;

    /// The input of the function `what`.
    pub(super) fn of(what: &str) -> Self {
        let mut c = Self(Self::START);
        c.text(what);
        c
    }

    /// A text, behind its length.
    fn text(&mut self, text: &str) {
        self.write_usize(text.len());
        self.write(text.as_bytes());
    }

    /// **The digest of what `write` writes**, for the function `what`: for an input that many kept results share (a spline's
    /// net), which each then writes as these two words.
    #[must_use]
    pub fn digest(what: &str, write: impl FnOnce(&mut Self)) -> u128 {
        let mut c = Self::of(what);
        write(&mut c);
        c.bits()
    }

    /// One word.
    #[inline]
    pub fn word(&mut self, word: u64) {
        let mixed = (self.0 ^ u128::from(word)).wrapping_mul(Self::FACTOR);
        self.0 = mixed ^ (mixed >> 71);
    }

    /// A list of scalars, behind their scalar's name and before its length.
    pub fn scalars<T: Real>(&mut self, xs: impl Iterator<Item = T>) {
        self.text(T::NAME);
        let mut n = 0;
        for x in xs {
            x.write_content(self);
            n += 1;
        }
        self.write_usize(n);
    }

    /// The 128 bits.
    pub(super) const fn bits(self) -> u128 {
        self.0
    }
}

impl Hasher for Content {
    fn finish(&self) -> u64 {
        #[allow(clippy::cast_possible_truncation)]
        let low = self.0 as u64;
        low
    }

    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.word(u64::from_le_bytes(word));
        }
    }

    fn write_u8(&mut self, i: u8) {
        self.word(u64::from(i));
    }

    fn write_u32(&mut self, i: u32) {
        self.word(u64::from(i));
    }

    fn write_u64(&mut self, i: u64) {
        self.word(i);
    }

    fn write_u128(&mut self, i: u128) {
        #[allow(clippy::cast_possible_truncation)]
        let low = i as u64;
        self.word(low);
        self.word((i >> 64) as u64);
    }

    fn write_usize(&mut self, i: usize) {
        self.word(i as u64);
    }
}

#[cfg(test)]
mod tests {
    use super::Content;
    use crate::{Interval, Real};
    use std::collections::BTreeSet;

    /// Every input here writes a digest of its own: the function's name,
    /// the scalar, a word's place, a list's end, the sign of a zero and an
    /// enclosure's decoration are all in it. Red where one is left out.
    #[test]
    fn inputs_that_differ_write_digests_that_differ() {
        let lists = |a: &[f64], b: &[f64]| {
            let mut c = Content::of("f");
            c.scalars(a.iter().copied());
            c.scalars(b.iter().copied());
            c.bits()
        };
        let interval = |x: f64| {
            let mut c = Content::of("f");
            c.scalars([Interval::from_f64(x)].into_iter());
            c.bits()
        };
        let point = |x: Interval| {
            let mut c = Content::of("f");
            x.write_content(&mut c);
            c.bits()
        };
        let all = [
            Content::of("f").bits(),
            Content::of("g").bits(),
            interval(1.0),
            lists(&[], &[1.0, 2.0]),
            lists(&[1.0], &[2.0]),
            lists(&[1.0, 2.0], &[]),
            lists(&[2.0], &[1.0]),
            lists(&[1.0], &[]),
            lists(&[0.0], &[]),
            lists(&[-0.0], &[]),
            point(Interval::from_f64(4.0).sqrt()),
            point(Interval::from_bounds(-1.0, 4.0).sqrt()),
            point(Interval::from_bounds(0.0, 2.0)),
        ];
        assert_eq!(all.iter().collect::<BTreeSet<_>>().len(), all.len());
    }
}
