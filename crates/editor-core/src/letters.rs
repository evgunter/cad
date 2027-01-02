//! **What a string draws in a font** (`docs/DESIGN.md` `[variables.text]`):
//! the closed outlines of its letters, as a profile's loops need them.
//!
//! Everything here is decided exactly, in the font's own units. The reader
//! gives every number as a count of one power of two
//! (`font-readers/CALL.md`), so the differences and products below are whole
//! numbers that fit an `i128`, and no tolerance enters.

use core::fmt;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use text_outlines::{Contour, Refusal, Segment};

use crate::text::{CharId, FileHash, Font, ReaderId, Text};

/// **Which outline of a text** (`names/README.md`, N1, the letters): by the
/// characters that drew it, and never by where they stand in the string.
#[derive(
    Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[serde(deny_unknown_fields)]
pub struct LetterRef {
    /// The characters that the glyph came from: several for one that joins
    /// letters.
    pub chars: Vec<CharId>,
    /// Which glyph of theirs, for characters that draw several, as a letter
    /// and its accent can.
    #[serde(default, skip_serializing_if = "is_first")]
    pub glyph: u32,
    /// Which contour of the glyph, as the font lists them.
    #[serde(default, skip_serializing_if = "is_first")]
    pub contour: u32,
}

#[allow(clippy::trivially_copy_pass_by_ref)] // serde's signature
fn is_first(k: &u32) -> bool {
    *k == 0
}

/// **One closed outline**, its sides straight, no two in one line.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Outline {
    /// Which one it is, its characters by their places in the string.
    pub(crate) chars: core::ops::Range<usize>,
    pub(crate) glyph: u32,
    pub(crate) contour: u32,
    /// Where each side starts, from the line's origin, as the drawing counts.
    pub(crate) corners: Vec<[i128; 2]>,
    /// The number of the font's segment that each side starts with. A run of
    /// segments in one line is one side.
    pub(crate) segments: Vec<u32>,
}

/// **What a string draws**, from the line's origin. Every number is a whole
/// count of one unit, a power of two of the font's own, so a length here is
/// exact and only its share of another says how long it is.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Drawing {
    /// The height of a capital.
    pub(crate) capitals: i128,
    /// How far the line runs.
    pub(crate) advance: i128,
    pub(crate) outlines: Vec<Outline>,
}

/// **Characters of a text as a person finds them**: which ones, counted
/// from 1, and what they are.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Letters {
    /// Their places among the characters, counted from 0.
    pub at: core::ops::Range<usize>,
    /// What they are.
    pub chars: String,
}

impl Letters {
    /// The characters of `text` at the places `at`.
    #[must_use]
    pub fn of(text: &str, at: core::ops::Range<usize>) -> Self {
        let chars = text.chars().skip(at.start).take(at.len()).collect();
        Self { at, chars }
    }

    /// The characters at the bytes `from` of `text`.
    fn of_bytes(text: &str, from: &core::ops::Range<usize>) -> Self {
        Self::of(text, places(text, from))
    }
}

/// The places among `text`'s characters of those at the bytes `from`.
fn places(text: &str, from: &core::ops::Range<usize>) -> core::ops::Range<usize> {
    let before = |byte: usize| text.char_indices().take_while(|&(at, _)| at < byte).count();
    before(from.start)..before(from.end)
}

/// `"R" (character 3)`, or `"fi" (characters 3 to 4)`.
impl fmt::Display for Letters {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (first, last) = (self.at.start + 1, self.at.end.max(self.at.start + 1));
        write!(f, "{} ", geom_core::prose::Quoted(self.chars.as_str()))?;
        if first == last {
            write!(f, "(character {first})")
        } else {
            write!(f, "(characters {first} to {last})")
        }
    }
}

/// **Why a text draws nothing that a profile can hold.**
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LetterFault {
    /// It has no character that shows.
    Blank,
    /// The font does not say how tall its capitals are.
    NoCapitals,
    /// A letter with a curve, which no profile's loop holds yet
    /// (`work/lettering/a-letter-of-curves-is-drawn-as-its-font-states-it.md`).
    Curved(Letters),
    /// The outlines of two letters meet, or two of one letter do.
    Meet([Letters; 2]),
    /// An outline of a letter meets itself.
    MeetsItself(Letters),
    /// An outline inside another that runs the same way. The font fills it,
    /// and a profile's loop inside another is a hole.
    FilledTwice {
        /// The letter of the inner one.
        inner: Letters,
        /// The letter of the one around it.
        outer: Letters,
    },
    /// The font's reader refused, over these letters where it says which.
    Reader {
        /// What it says.
        refusal: Refusal,
        /// Where in the string.
        letters: Option<Letters>,
    },
}

impl fmt::Display for LetterFault {
    /// What is wrong, and then what to do about it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        const ANOTHER_FONT: &str = "use another font";
        let recourse = match self {
            Self::Blank => {
                f.write_str("the text has no character that shows")?;
                "write one, or take the text out of the profile"
            }
            Self::NoCapitals => {
                f.write_str(
                    "the font does not say how tall its capitals are and has no H to measure, \
                     so a height for the text has no meaning in it",
                )?;
                ANOTHER_FONT
            }
            Self::Curved(letters) => {
                write!(
                    f,
                    "the font draws {letters} with a curve, and only letters of straight lines \
                     can be drawn yet"
                )?;
                "use a font of straight lines"
            }
            Self::Meet([a, b]) if a == b => {
                write!(
                    f,
                    "two outlines of {a} meet, and outlines that meet are not joined yet"
                )?;
                ANOTHER_FONT
            }
            Self::Meet([a, b]) => {
                write!(
                    f,
                    "the outlines of {a} and {b} meet, and outlines that meet are not joined yet"
                )?;
                "use another font, or write them in two texts set apart"
            }
            Self::MeetsItself(letters) => {
                write!(f, "an outline of {letters} crosses or touches itself")?;
                ANOTHER_FONT
            }
            Self::FilledTwice { inner, outer } => {
                write!(
                    f,
                    "the font fills an outline of {inner} that stands inside one of {outer}, \
                     and a profile would read it as a hole"
                )?;
                ANOTHER_FONT
            }
            Self::Reader { refusal, letters } => match (refusal, letters) {
                (Refusal::NoCharacter { .. }, Some(letters)) => {
                    write!(f, "the font does not have {letters}")?;
                    "write another character, or use a font that has it"
                }
                (Refusal::LeavesNothing { .. }, Some(letters)) => {
                    write!(f, "the font draws nothing for {letters}")?;
                    ANOTHER_FONT
                }
                (Refusal::NoOutline { .. }, Some(letters)) => {
                    write!(f, "the font has no outline that can be read for {letters}")?;
                    ANOTHER_FONT
                }
                (Refusal::NumberDoesNotFit { .. }, Some(letters)) => {
                    write!(
                        f,
                        "a number is out of range in the font's outline of {letters}"
                    )?;
                    ANOTHER_FONT
                }
                (Refusal::LineBreak { .. }, Some(letters)) => {
                    write!(f, "a text is one line, and {letters} breaks it")?;
                    "write each line as a text of its own"
                }
                (Refusal::RunsBothWays { .. }, Some(letters)) => {
                    write!(
                        f,
                        "the text runs from left to right in one part and from right to left in \
                         another, from {letters} on"
                    )?;
                    "write each part as a text of its own"
                }
                (Refusal::ReaderNotPublished { .. }, _) => {
                    write!(f, "{refusal}")?;
                    "open the document in a newer version of the program"
                }
                _ => {
                    write!(f, "{refusal}")?;
                    ANOTHER_FONT
                }
            },
        };
        write!(f, ". Recourse: {recourse}")
    }
}

impl LetterFault {
    fn of_reader(text: &str, refusal: Refusal) -> Self {
        let one = |at: usize| Some(Letters::of_bytes(text, &(at..at + 1)));
        let letters = match &refusal {
            Refusal::NoCharacter { at, .. }
            | Refusal::LineBreak { at }
            | Refusal::RunsBothWays { at } => one(*at),
            Refusal::NoOutline { from, .. }
            | Refusal::LeavesNothing { from }
            | Refusal::NumberDoesNotFit { from, .. } => Some(Letters::of_bytes(text, from)),
            _ => None,
        };
        Self::Reader { refusal, letters }
    }
}

/// What [`drawing`] has worked out, by everything that it reads.
type Drawn = BTreeMap<([u8; 32], FileHash, String), Result<Arc<Drawing>, LetterFault>>;

/// How many strings a process keeps the drawing of. Past it, it starts
/// again: what is kept is work saved, and never an answer.
const KEPT: usize = 256;

/// **What `text` draws in `font`**, worked out once in a process for each
/// string and font.
///
/// # Errors
///
/// [`LetterFault`].
pub(crate) fn drawing(font: &Font, text: &str) -> Result<Arc<Drawing>, LetterFault> {
    static DRAWN: Mutex<Drawn> = Mutex::new(BTreeMap::new());
    let ReaderId(reader) = font.reader;
    let key = (reader, font.file.hash(), text.to_owned());
    // A poisoned lock holds whole entries, since each is put in by one call.
    if let Some(held) = (DRAWN.lock().unwrap_or_else(PoisonError::into_inner)).get(&key) {
        return held.clone();
    }
    let drawn = read(font, text).map(Arc::new);
    let mut held = DRAWN.lock().unwrap_or_else(PoisonError::into_inner);
    if held.len() >= KEPT {
        held.clear();
    }
    held.insert(key, drawn.clone());
    drawn
}

fn read(font: &Font, text: &str) -> Result<Drawing, LetterFault> {
    // The reader answers a string that shows nothing with no outline, or
    // refuses a break in it: either way the string is blank.
    if text.chars().all(char::is_whitespace) {
        return Err(LetterFault::Blank);
    }
    let line = text_outlines::outlines(font.reader, font.file.bytes(), text)
        .map_err(|refusal| LetterFault::of_reader(text, refusal))?;
    let capitals = match line.capital_height {
        Some(height) if height > 0.0 => height,
        _ => return Err(LetterFault::NoCapitals),
    };

    let mut numbers = Numbers::default();
    numbers.reads([capitals, 0.0]);
    let mut shapes = Vec::new();
    let mut nth: BTreeMap<(usize, usize), u32> = BTreeMap::new();
    for glyph in &line.glyphs {
        numbers.reads(glyph.place);
        numbers.reads(glyph.advance);
        let chars = places(text, &glyph.from);
        let count = nth.entry((chars.start, chars.end)).or_default();
        let number = *count;
        *count += 1;
        for (contour, at) in glyph.contours.iter().zip(0..) {
            let Some(points) = straight(contour) else {
                return Err(LetterFault::Curved(Letters::of(text, chars)));
            };
            points.iter().for_each(|&p| numbers.reads(p));
            shapes.push((chars.clone(), number, at, glyph, points));
        }
    }

    let mut outlines = Vec::new();
    let mut exact = Vec::new();
    for (chars, number, contour, glyph, points) in shapes {
        let place_at = numbers.whole(glyph.place);
        let at: Vec<[i128; 2]> = (points.iter())
            .map(|&p| {
                let [x, y] = numbers.whole(p);
                [x + place_at[0], y + place_at[1]]
            })
            .collect();
        // Past this an `f64` rounds a count, and no enclosure says so.
        if at.iter().flatten().any(|count| count.abs() > 1 << 53) {
            let (glyph, from) = (glyph.glyph, glyph.from.clone());
            let refusal = Refusal::NumberDoesNotFit { glyph, from };
            return Err(LetterFault::of_reader(text, refusal));
        }
        let sides = match sides(&at) {
            Sides::Nothing => continue,
            Sides::TurnsBack => {
                return Err(LetterFault::MeetsItself(Letters::of(text, chars)));
            }
            Sides::At(sides) => sides,
        };
        let polygon: Vec<[i128; 2]> = sides.iter().map(|&s| at[s as usize]).collect();
        outlines.push(Outline {
            chars,
            glyph: number,
            contour,
            corners: polygon.clone(),
            segments: sides,
        });
        exact.push(polygon);
    }
    if outlines.is_empty() {
        return Err(LetterFault::Blank);
    }
    fits_a_profile(text, &outlines, &exact)?;
    Ok(Drawing {
        capitals: numbers.whole([capitals, 0.0])[0],
        advance: (line.glyphs.iter())
            .map(|glyph| numbers.whole(glyph.advance)[0])
            .sum(),
        outlines,
    })
}

/// Where each segment of `contour` starts, or `None` where one is a curve.
/// A curve whose points are all one point is a segment of no length.
fn straight(contour: &Contour) -> Option<Vec<[f64; 2]>> {
    let mut at = contour.start;
    let mut points = Vec::with_capacity(contour.segments.len());
    for segment in &contour.segments {
        points.push(at);
        at = match *segment {
            Segment::Line(to) => to,
            Segment::Quadratic([a, to]) if a == at && to == at => to,
            Segment::Cubic([a, b, to]) if a == at && b == at && to == at => to,
            Segment::Quadratic(_) | Segment::Cubic(_) => return None,
        };
    }
    Some(points)
}

/// **The unit that every number read is a whole count of**: a power of two,
/// the lowest bit that any of them has.
#[derive(Default)]
struct Numbers {
    /// Its exponent, once a number that is not 0 has been read.
    unit: Option<i32>,
}

impl Numbers {
    fn reads(&mut self, point: [f64; 2]) {
        for value in point {
            if let Some((_, exponent)) = odd(value) {
                self.unit = Some(self.unit.map_or(exponent, |held| held.min(exponent)));
            }
        }
    }

    /// `point` as counts of the unit. Every count is under 2^53
    /// (`font-readers/CALL.md`), so a difference of two sums of two is under
    /// 2^55, and a cross product of differences under 2^111.
    fn whole(&self, point: [f64; 2]) -> [i128; 2] {
        point.map(|value| match (odd(value), self.unit) {
            (Some((count, exponent)), Some(unit)) => i128::from(count) << (exponent - unit),
            _ => 0,
        })
    }
}

/// `value` as an odd whole number of a power of two, which every finite
/// number but 0 is in one way.
fn odd(value: f64) -> Option<(i64, i32)> {
    if value == 0.0 || !value.is_finite() {
        return None;
    }
    let bits = value.to_bits();
    let exponent = i32::try_from(bits >> 52 & 0x7ff).unwrap_or(0);
    let fraction = i64::try_from(bits & ((1 << 52) - 1)).unwrap_or(0);
    let (count, exponent) = if exponent == 0 {
        (fraction, -1074)
    } else {
        (fraction | 1 << 52, exponent - 1075)
    };
    let low = count.trailing_zeros();
    let count = count >> low;
    let signed = if value < 0.0 { -count } else { count };
    Some((signed, exponent + i32::try_from(low).unwrap_or(0)))
}

/// Twice the area of the triangle `a b c`, positive where it turns left.
fn turn(a: [i128; 2], b: [i128; 2], c: [i128; 2]) -> i128 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

/// Whether the way from `a` to `b` and the way from `b` to `c` point apart
/// by less than a right angle.
fn onward(a: [i128; 2], b: [i128; 2], c: [i128; 2]) -> bool {
    (b[0] - a[0]) * (c[0] - b[0]) + (b[1] - a[1]) * (c[1] - b[1]) > 0
}

/// What [`sides`] makes of a contour.
enum Sides {
    /// It is one point, or runs back over itself the whole way, and so
    /// encloses nothing.
    Nothing,
    /// It encloses something, and a side of it turns back over the one
    /// before.
    TurnsBack,
    /// The segment that each side starts with.
    At(Vec<u32>),
}

/// The sides of the closed contour through `at`, one for each run of
/// segments in one line.
fn sides(at: &[[i128; 2]]) -> Sides {
    // The segments that go somewhere, by where each starts.
    let n = at.len();
    let moves: Vec<usize> = (0..n).filter(|&k| at[k] != at[(k + 1) % n]).collect();
    let m = moves.len();
    let point = |k: usize| at[moves[k % m]];
    if m < 3 || (0..m).all(|k| turn(point(k), point(k + 1), point(k + 2)) == 0) {
        return Sides::Nothing;
    }
    let mut sides = Vec::new();
    for (k, &start) in moves.iter().enumerate() {
        let (before, here, after) = (point(k + m - 1), point(k), point(k + 1));
        if turn(before, here, after) != 0 {
            sides.push(u32::try_from(start).unwrap_or(u32::MAX));
        } else if !onward(before, here, after) {
            return Sides::TurnsBack;
        }
    }
    Sides::At(sides)
}

/// The smallest box around a polygon.
fn bounds(polygon: &[[i128; 2]]) -> [[i128; 2]; 2] {
    polygon
        .iter()
        .fold([[i128::MAX; 2], [i128::MIN; 2]], |[low, high], p| {
            [
                [low[0].min(p[0]), low[1].min(p[1])],
                [high[0].max(p[0]), high[1].max(p[1])],
            ]
        })
}

fn apart([a_low, a_high]: [[i128; 2]; 2], [b_low, b_high]: [[i128; 2]; 2]) -> bool {
    (0..2).any(|k| a_high[k] < b_low[k] || b_high[k] < a_low[k])
}

/// Whether two closed segments have a point in common.
fn meet([a, b]: [[i128; 2]; 2], [c, d]: [[i128; 2]; 2]) -> bool {
    if apart(bounds(&[a, b]), bounds(&[c, d])) {
        return false;
    }
    let sides = |p, q, r, s| turn(p, q, r).signum() * turn(p, q, s).signum() <= 0;
    sides(a, b, c, d) && sides(c, d, a, b)
}

/// The side of `polygon` from corner `k`.
fn side(polygon: &[[i128; 2]], k: usize) -> [[i128; 2]; 2] {
    [polygon[k], polygon[(k + 1) % polygon.len()]]
}

/// Whether two sides of `polygon` that are not neighbours have a point in
/// common. Neighbours share their corner and no more, since [`sides`] keeps
/// no side that turns back.
fn meets_itself(polygon: &[[i128; 2]]) -> bool {
    let n = polygon.len();
    (0..n).any(|i| {
        (i + 2..n)
            .filter(|&j| (j + 1) % n != i)
            .any(|j| meet(side(polygon, i), side(polygon, j)))
    })
}

/// Whether `point`, which is not on `polygon`, is inside it.
fn inside(polygon: &[[i128; 2]], point: [i128; 2]) -> bool {
    (0..polygon.len())
        .filter(|&k| {
            let [a, b] = side(polygon, k);
            // The ray to the right of the point, each side closed at its
            // lower end and open at its upper one.
            let up = a[1] <= point[1] && point[1] < b[1];
            let down = b[1] <= point[1] && point[1] < a[1];
            (up && turn(a, b, point) > 0) || (down && turn(a, b, point) < 0)
        })
        .count()
        % 2
        == 1
}

/// 1 for a polygon that runs to the left, and -1 for one that runs to the
/// right.
fn direction(polygon: &[[i128; 2]]) -> i128 {
    // Measured from a corner, so that the products stay small.
    let from = polygon[0];
    (0..polygon.len())
        .map(|k| {
            let [a, b] = side(polygon, k);
            turn(from, a, b)
        })
        .sum::<i128>()
        .signum()
}

/// **Whether a profile's loops fill what the font fills**: no outline meets
/// another or itself, and what stands inside an even number of them is
/// empty by the font's rule too. That rule (`font-readers/CALL.md`, "The
/// glyphs") is each glyph's own: it fills where the turns of its contours
/// around a place do not come to 0, and the text is all of its glyphs
/// together, so no glyph is a hole in another.
fn fits_a_profile(
    text: &str,
    outlines: &[Outline],
    exact: &[Vec<[i128; 2]>],
) -> Result<(), LetterFault> {
    let letters = |k: usize| Letters::of(text, outlines[k].chars.clone());
    let boxes: Vec<_> = exact.iter().map(|polygon| bounds(polygon)).collect();
    for (k, polygon) in exact.iter().enumerate() {
        if meets_itself(polygon) {
            return Err(LetterFault::MeetsItself(letters(k)));
        }
        for (j, other) in exact.iter().enumerate().take(k) {
            if !apart(boxes[j], boxes[k])
                && (0..other.len())
                    .any(|a| (0..polygon.len()).any(|b| meet(side(other, a), side(polygon, b))))
            {
                return Err(LetterFault::Meet([letters(j), letters(k)]));
            }
        }
    }
    let turns: Vec<i128> = exact.iter().map(|polygon| direction(polygon)).collect();
    for (k, polygon) in exact.iter().enumerate() {
        let around: Vec<usize> = (0..exact.len())
            .filter(|&j| j != k && !apart(boxes[j], boxes[k]) && inside(&exact[j], polygon[0]))
            .collect();
        // The turns around a place just inside this outline, by glyph.
        let mut by_glyph: BTreeMap<(usize, u32), i128> = BTreeMap::new();
        for &j in around.iter().chain([&k]) {
            let of = &outlines[j];
            *by_glyph.entry((of.chars.start, of.glyph)).or_default() += turns[j];
        }
        let filled = by_glyph.values().any(|&turns| turns != 0);
        if filled == around.len().is_multiple_of(2) {
            continue;
        }
        // The nearest one around it is the one that stands inside all the
        // others.
        let nearest = (around.iter().copied()).max_by_key(|&j| {
            around
                .iter()
                .filter(|&&i| inside(&exact[i], exact[j][0]))
                .count()
        });
        let outer = letters(nearest.unwrap_or(k));
        return Err(LetterFault::FilledTwice {
            inner: letters(k),
            outer,
        });
    }
    Ok(())
}

impl Outline {
    /// Its name in `text`.
    pub(crate) fn letter(&self, text: &Text) -> LetterRef {
        LetterRef {
            chars: text.ids()[self.chars.clone()].to_vec(),
            glyph: self.glyph,
            contour: self.contour,
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    type Polygon = Vec<[i128; 2]>;

    fn square(at: i128, size: i128) -> Polygon {
        let to = at + size;
        vec![[at, at], [to, at], [to, to], [at, to]]
    }

    fn back(mut polygon: Polygon) -> Polygon {
        polygon.reverse();
        polygon
    }

    /// The `k`th polygon as an outline of the `k`th letter of `abcd`.
    fn checked(polygons: &[Polygon]) -> Result<(), LetterFault> {
        drawn_by(&[0, 1, 2, 3][..polygons.len()], polygons)
    }

    /// The polygons as outlines of one letter.
    fn of_one(polygons: &[Polygon]) -> Result<(), LetterFault> {
        drawn_by(&vec![0; polygons.len()], polygons)
    }

    /// The `k`th polygon as an outline of the letter `by[k]` of `abcd`.
    fn drawn_by(by: &[usize], polygons: &[Polygon]) -> Result<(), LetterFault> {
        let outlines: Vec<Outline> = (by.iter())
            .map(|&k| Outline {
                chars: k..k + 1,
                glyph: 0,
                contour: 0,
                corners: Vec::new(),
                segments: Vec::new(),
            })
            .collect();
        fits_a_profile("abcd", &outlines, polygons)
    }

    fn letter(k: usize) -> Letters {
        Letters::of("abcd", k..k + 1)
    }

    #[test]
    fn a_hole_runs_against_the_outline_around_it() {
        for turned in [false, true] {
            let run = |p: Polygon| if turned { back(p) } else { p };
            assert_eq!(
                of_one(&[run(square(0, 9)), run(back(square(2, 5)))]),
                Ok(())
            );
            // And an island in the hole runs as the outline does.
            let ring = [
                run(square(0, 9)),
                run(back(square(1, 7))),
                run(square(3, 2)),
            ];
            assert_eq!(of_one(&ring), Ok(()));
        }
    }

    /// Each glyph is filled on its own, so one in the ink of another is
    /// filled twice, whichever way it runs, and is no hole in it. One in
    /// the hole of another is drawn.
    #[test]
    fn a_glyph_inside_another_is_never_a_hole_in_it() {
        let [inner, outer] = [letter(1), letter(0)];
        let twice = Err(LetterFault::FilledTwice { inner, outer });
        for turned in [false, true] {
            let run = |p: Polygon| if turned { back(p) } else { p };
            assert_eq!(checked(&[square(0, 9), run(square(2, 5))]), twice);
            let ring = [square(0, 9), back(square(1, 7)), run(square(3, 2))];
            assert_eq!(drawn_by(&[0, 0, 1], &ring), Ok(()));
        }
    }

    /// The font fills it, and even-odd would draw a hole.
    #[test]
    fn an_outline_inside_one_that_runs_its_way_refuses_by_letter() {
        let [inner, outer] = [letter(1), letter(0)];
        assert_eq!(
            checked(&[square(0, 9), square(2, 5)]),
            Err(LetterFault::FilledTwice { inner, outer })
        );
        // Found whichever is written first, and by the nearest one around:
        // a letter in another, which stands in the hole of a third.
        let [inner, outer] = [letter(0), letter(2)];
        let island = square(3, 3);
        let line = [square(4, 1), square(0, 9), back(square(1, 7)), island];
        assert_eq!(
            drawn_by(&[0, 1, 1, 2], &line),
            Err(LetterFault::FilledTwice { inner, outer })
        );
    }

    /// At a point, along a side, or across.
    #[test]
    fn outlines_that_meet_refuse_by_letter() {
        let met = Err(LetterFault::Meet([letter(0), letter(1)]));
        let corner = square(0, 2);
        for other in [
            square(2, 3),
            vec![[2, 0], [4, 0], [4, 1], [2, 1]],
            square(1, 5),
        ] {
            assert_eq!(checked(&[corner.clone(), other]), met);
        }
        assert_eq!(checked(&[corner, square(3, 3)]), Ok(()));
    }

    #[test]
    fn an_outline_that_crosses_or_touches_itself_refuses() {
        let itself = Err(LetterFault::MeetsItself(letter(0)));
        let bow = vec![[0, 0], [4, 4], [4, 0], [0, 4]];
        let pinched = vec![[0, 0], [4, 0], [4, 4], [2, 0], [0, 4]];
        assert_eq!(checked(&[bow]), itself);
        assert_eq!(checked(&[pinched]), itself);
    }

    /// Segments in one line are one side, named by the first of them, and
    /// a segment of no length is in none.
    #[test]
    fn a_side_is_each_run_of_segments_in_one_line() {
        let at = [[0, 0], [1, 0], [1, 0], [3, 0], [3, 3], [0, 3], [0, 1]];
        let Sides::At(sides) = sides(&at) else {
            panic!("it encloses an area")
        };
        assert_eq!(sides, [0, 3, 4, 5]);
    }

    #[test]
    fn a_contour_that_encloses_nothing_is_told_from_one_that_turns_back() {
        let nothing: [&[[i128; 2]]; 4] = [
            &[[1, 1]],
            &[[0, 0], [5, 0]],
            &[[0, 0], [2, 2], [4, 4], [2, 2]],
            &[[3, 1], [3, 1], [3, 1]],
        ];
        for at in nothing {
            assert!(matches!(sides(at), Sides::Nothing), "{at:?}");
        }
        // A spike on a square.
        let spike = [[0, 0], [2, 0], [2, 2], [2, 5], [2, 2], [0, 2]];
        assert!(matches!(sides(&spike), Sides::TurnsBack));
    }

    /// Numbers of a font that are no whole numbers are counted exactly.
    #[test]
    fn a_number_is_a_whole_count_of_the_lowest_bit_read() {
        let mut numbers = Numbers::default();
        let points = [[0.5, -3.0], [0.0, 1024.125]];
        points.iter().for_each(|&p| numbers.reads(p));
        assert_eq!(points.map(|p| numbers.whole(p)), [[4, -24], [0, 8193]]);
    }

    /// Every character of the font that ships with the program but the
    /// space draws, alone and beside any other.
    #[test]
    fn the_font_that_ships_draws_every_character_that_it_has() {
        let font = Font::straight();
        let all: Vec<char> = ('!'..='~').chain("°±×Øµ".chars()).collect();
        for &c in &all {
            let alone = drawing(&font, &c.to_string());
            assert!(alone.is_ok(), "{c}: {alone:?}");
        }
        let line: String = all.iter().collect();
        let drawn = read(&font, &line).expect("the whole font in a line");
        let letters: std::collections::BTreeSet<usize> =
            drawn.outlines.iter().map(|o| o.chars.start).collect();
        assert_eq!(letters.len(), all.len());
    }
}
