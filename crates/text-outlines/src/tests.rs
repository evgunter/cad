#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::ops::Range;

use sha2::{Digest, Sha256};
use test_utils::fuzz;

use crate::readers::{self, Reader, hash};
use crate::run::{self, CAPS, Caps};
use crate::{Cap, Line, Refusal, Segment, answer, newest, outlines, published};

test_utils::gated_to!["crates/text-outlines/", "font-readers/"];

/// TrueType curves, kerning.
const KERNED: &[u8] = include_bytes!("../tests/fonts/Caladea-Regular.ttf");
/// PostScript curves, and `fi` as one glyph.
const LATIN: &[u8] = include_bytes!("../tests/fonts/Cantarell-Regular.otf");
/// TrueType curves, letters that join. It states no capital height.
const ARABIC: &[u8] = include_bytes!("../tests/fonts/NotoNaskhArabic-Regular.ttf");
/// Letters that change shape and place.
const DEVANAGARI: &[u8] = include_bytes!("../tests/fonts/NotoSansDevanagari-Regular.ttf");

/// The same reader over harfrust 0.12.0 and skrifa 0.44.0.
static OLDER: Reader = Reader::new(
    hash("82b7d811a21b16ce78e2d6dd26fce407bb2ed7846699c3c606f7a08594a36a94"),
    include_bytes!(
        "../tests/readers/82b7d811a21b16ce78e2d6dd26fce407bb2ed7846699c3c606f7a08594a36a94.wasm"
    ),
);

fn read(font: &[u8], text: &str) -> Result<Line, Refusal> {
    outlines(&newest(), font, text)
}

#[test]
fn a_reader_is_named_by_the_hash_of_its_file_and_an_unlisted_one_refuses() {
    let named = |reader: &Reader| assert_eq!(Sha256::digest(reader.file)[..], reader.id.0);
    named(&OLDER);
    for id in published() {
        named(readers::find(&id).unwrap());
    }
    let refusal = outlines(&OLDER.id, LATIN, "R2").unwrap_err();
    assert_eq!(refusal, Refusal::ReaderNotPublished { reader: OLDER.id });
    assert!(
        refusal
            .to_string()
            .contains("82b7d811a21b16ce78e2d6dd26fce407bb2ed7846699c3c606f7a08594a36a94")
    );
}

#[test]
fn two_readers_run_side_by_side() {
    for (font, text) in [(KERNED, "AVATAR"), (ARABIC, "سلام"), (DEVANAGARI, "नमस्ते")]
    {
        let older = OLDER.outlines(font, text).unwrap();
        assert_eq!(older, read(font, text).unwrap(), "{text}");
        assert!(older.glyphs.iter().all(|glyph| !glyph.contours.is_empty()));
    }
}

#[test]
fn a_line_says_what_the_font_says() {
    let line = read(KERNED, "AV V").unwrap();
    assert_eq!(line.units_per_em, 1000);
    assert_eq!(line.capital_height, Some(667.0));
    let from: Vec<_> = line.glyphs.iter().map(|glyph| glyph.from.clone()).collect();
    assert_eq!(from, [0..1, 1..2, 2..3, 3..4]);
    let [a, kerned, space, alone] = &line.glyphs[..] else {
        panic!("{line:?}")
    };
    assert_eq!(a.advance, [482.0, 0.0]);
    assert_eq!(read(KERNED, "A").unwrap().glyphs[0].advance, [599.0, 0.0]);
    assert_eq!(kerned.place, [482.0, 0.0]);
    assert!(space.contours.is_empty());
    assert_eq!(kerned.contours, alone.contours);
    let cubic = |line: &Line| {
        let contours = line.glyphs.iter().flat_map(|glyph| &glyph.contours);
        contours
            .flat_map(|contour| &contour.segments)
            .any(|segment| matches!(segment, Segment::Cubic(_)))
    };
    assert!(cubic(&read(LATIN, "O").unwrap()) && !cubic(&read(ARABIC, "س").unwrap()));

    let nothing = read(KERNED, "").unwrap();
    assert!(nothing.glyphs.is_empty());
    assert_eq!(nothing.capital_height, line.capital_height);
}

#[test]
fn letters_that_join_and_move_say_where_they_came_from() {
    let from = |font, text| {
        let line = read(font, text).unwrap();
        let from = line.glyphs.into_iter().map(|glyph| glyph.from);
        from.collect::<Vec<_>>()
    };
    assert_eq!(from(LATIN, "fix"), [0..2, 2..3]);
    // The line runs leftwards, so its last letter stands first.
    let salaam = from(ARABIC, "سلام");
    assert_eq!(salaam, [6..8, 4..6, 2..4, 0..2]);
    assert_eq!(from(DEVANAGARI, "क्ष"), [Range { start: 0, end: 9 }]);
    // The short i is written after its letter and stands before it.
    let ki = from(DEVANAGARI, "कि");
    assert_eq!(ki, [0..6, 0..6]);
    // Two scripts of one direction, each shaped as its own.
    let both = from(DEVANAGARI, "2 कि");
    assert_eq!(both[..2], [0..1, 1..2]);
    assert_eq!(both[2..], [2..8, 2..8]);
}

#[test]
fn each_refusal_says_what_and_where() {
    let refuses = |font: &[u8], text: &str, refusal: Refusal| {
        assert_eq!(read(font, text).unwrap_err(), refusal, "{text:?}");
    };
    for font in [&b""[..], b"no font", &LATIN[..40], b"wOFF\0\x01\0\0"] {
        refuses(font, "R", Refusal::NotAFont);
    }
    refuses(b"ttcf\0\x01\0\0", "R", Refusal::Collection);
    let lacks = |character, at| Refusal::NoCharacter { character, at };
    refuses(LATIN, "R2س", Refusal::RunsBothWays { at: 2 });
    refuses(LATIN, "28 漢", lacks('漢', 3));
    // The letter is there, and the mark over it is not.
    refuses(LATIN, "q\u{1ab0}", lacks('\u{1ab0}', 1));
    for (text, at) in [("a\nb", 1), ("a\r\n", 1), ("\u{2028}", 0), ("é\u{85}", 2)] {
        refuses(LATIN, text, Refusal::LineBreak { at });
    }
    // Shaped as one run, the digits would come out backwards.
    refuses(ARABIC, "س 12", Refusal::RunsBothWays { at: 3 });
}

/// `font` with `change` made to the bytes of one of its tables.
fn with_table(font: &[u8], tag: &[u8; 4], change: impl Fn(&mut [u8])) -> Vec<u8> {
    let mut font = font.to_vec();
    let entry = 12
        + 16 * font[12..]
            .chunks(16)
            .position(|entry| entry.starts_with(tag))
            .unwrap();
    let word = |at: usize| u32::from_be_bytes(font[at..at + 4].try_into().unwrap()) as usize;
    let (at, len) = (word(entry + 8), word(entry + 12));
    change(&mut font[at..at + len]);
    font
}

/// A font whose outlines are gone gives a refusal, and never a line that is
/// short of a letter.
#[test]
fn a_letter_that_would_leave_nothing_refuses() {
    // Every glyph starts and ends at the same place, so every one is empty.
    let blank = with_table(ARABIC, b"loca", |loca| loca.fill(0));
    let refusal = read(&blank, "س").unwrap_err();
    assert_eq!(refusal, Refusal::LeavesNothing { from: 0..2 });
    assert_eq!(read(&blank, " ").unwrap().glyphs.len(), 1);
    let garbled = with_table(LATIN, b"CFF ", |cff| cff.fill(0xff));
    let refusal = read(&garbled, "R").unwrap_err();
    assert!(matches!(refusal, Refusal::NoOutline { glyph: _, from } if from == (0..1)));
}

/// Every letter of `text`, which has no space in it, is there and is drawn.
fn is_whole(line: &Line, text: &str) -> bool {
    let mut covered = vec![false; text.len()];
    for glyph in &line.glyphs {
        covered[glyph.from.clone()].fill(!glyph.contours.is_empty());
    }
    covered.iter().all(|&letter| letter)
}

#[test]
fn a_damaged_font_never_panics_and_never_drops_a_letter() {
    let mut rng = fuzz::start("text-outlines: damaged fonts");
    let (mut lines, mut refusals) = (0, 0);
    for _ in 0..fuzz::scaled(30) {
        let (font, text) = [(LATIN, "first"), (ARABIC, "سلام"), (DEVANAGARI, "नमस्ते")][rng.below(3)];
        let mut font = font.to_vec();
        // The directory and the first tables, half of the time.
        let reach = if rng.below(2) == 0 { 2000 } else { font.len() };
        for _ in 0..1 + rng.below(20) {
            font[rng.below(reach)] = rng.next_u64() as u8;
        }
        if rng.below(8) == 0 {
            font.truncate(rng.below(reach));
        }
        match read(&font, text) {
            Ok(line) => {
                assert!(is_whole(&line, text), "{line:?}; {}", fuzz::replay());
                lines += 1;
            }
            Err(Refusal::Broken { what }) => panic!("{what}; {}", fuzz::replay()),
            Err(_) => refusals += 1,
        }
    }
    println!("{lines} lines and {refusals} refusals");
}

/// A reader whose `outlines_1` is `body`, over one page of memory.
fn written(body: &str) -> wasmi::Module {
    let text = format!(
        r#"(module (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func $f (export "outlines_1") (param i32 i32) (result i64) {body}))"#
    );
    run::translate(&wat::parse_str(text).unwrap()).unwrap()
}

#[test]
fn a_reader_is_stopped_at_each_cap_and_a_trap_is_told() {
    let caps = Caps {
        steps: 100_000,
        memory: 1 << 20,
    };
    let stops = |body, refusal| {
        let stopped = run::answer_to(&written(body), caps, b"").unwrap_err();
        assert_eq!(stopped, refusal, "{body}");
    };
    stops("(loop (br 0)) unreachable", Refusal::Capped(Cap::Steps));
    let grow = "(drop (memory.grow (i32.const 20))) (i64.const 0)";
    stops(grow, Refusal::Capped(Cap::Memory));
    let nest = "(call $f (local.get 0) (local.get 1))";
    stops(nest, Refusal::Capped(Cap::Depth));
    let what = "wasm `unreachable` instruction executed".to_owned();
    stops("unreachable", Refusal::Trapped { what });

    // More than the cap is refused before the reader is asked.
    let large = vec![0; 1 << 20];
    let refusal = run::answer_to(&written("unreachable"), caps, &large).unwrap_err();
    assert_eq!(refusal, Refusal::Capped(Cap::Memory));
}

#[test]
fn a_reader_that_breaks_the_call_is_told_from_a_bad_font() {
    let broken = |refusal: Refusal| assert!(matches!(refusal, Refusal::Broken { .. }), "{refusal}");
    let far = "(i64.const 0xffffffff_ffffffff)";
    broken(run::answer_to(&written(far), CAPS, b"").unwrap_err());
    for file in [
        r#"(module)"#,
        r#"(module (memory (export "memory") 1))"#,
        r#"(module (import "env" "clock" (func (result i64))))"#,
    ] {
        let module = run::translate(&wat::parse_str(file).unwrap()).unwrap();
        broken(run::answer_to(&module, CAPS, b"").unwrap_err());
    }
    let starts = wat::parse_str("(module (func $f) (start $f))").unwrap();
    let refused = run::translate(&starts).and_then(|m| run::answer_to(&m, CAPS, b""));
    broken(refused.unwrap_err());
    broken(run::translate(b"no module").unwrap_err());
}

/// Every answer that departs from the call is refused, one departure at a
/// time from a true answer.
#[test]
fn an_answer_is_read_to_the_letter() {
    let module = run::translate(readers::find(&newest()).unwrap().file).unwrap();
    let text = "I";
    let whole = run::answer_to(&module, CAPS, &run::request(LATIN, text)).unwrap();
    assert_eq!(
        answer::read(&whole, text).unwrap(),
        read(LATIN, text).unwrap()
    );
    let refuses = |bytes: &[u8], what: &str| {
        let refused = matches!(answer::read(bytes, text), Err(Refusal::Broken { .. }));
        assert!(refused, "{what}");
    };
    for len in 0..whole.len() {
        refuses(&whole[..len], &format!("cut to {len} bytes"));
    }
    refuses(&[&whole[..], &[0]].concat(), "a byte too many");
    // Tags 2, 3, 4 and 5 open at 0, 12, 28 and 40; the glyph at 52.
    let changed = |at: usize, to: &[u8], what: &str| {
        let mut bytes = whole.clone();
        assert_ne!(bytes[at..at + to.len()], *to, "{what}");
        bytes[at..at + to.len()].copy_from_slice(to);
        refuses(&bytes, what);
    };
    changed(0, &[1], "a refusal that is not alone");
    changed(0, &[3], "a tag twice");
    changed(28, &[6], "tags out of order, and one unknown");
    changed(8, &[0; 4], "no units to an em");
    changed(20, &[0; 8], "capitals of no height");
    changed(36, &[17], "too fine a fraction");
    changed(48, &[2], "a glyph too few");
    changed(56, &[1], "a glyph from no letters");
    changed(60, &[2], "letters past the text");
    changed(71, &[0x7f], "a number too large");
    changed(100, &[1], "a contour that does not close");
    // A refusal of the call's, with a character that is not in the text.
    let refusal = |words: &[u32]| {
        let len = 4 * words.len() as u32;
        let head = [1, len];
        let words = head.iter().chain(words);
        words
            .flat_map(|word| word.to_le_bytes())
            .collect::<Vec<u8>>()
    };
    let character = 'I';
    let lacks = answer::read(&refusal(&[5, 73, 0]), text).unwrap_err();
    assert_eq!(lacks, Refusal::NoCharacter { character, at: 0 });
    refuses(&refusal(&[5, 74, 0]), "a character that is not there");
    refuses(&refusal(&[9, 1]), "a place past the text");
    refuses(&refusal(&[3, 0]), "a refusal that says too much");
    refuses(&refusal(&[12]), "an unknown refusal");
    refuses(&refusal(&[2, 1]), "a field that every reader knows");
}
