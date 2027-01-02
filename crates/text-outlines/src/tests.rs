#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use sha2::{Digest, Sha256};
use test_utils::fuzz;

use crate::readers::{self, Reader, hash};
use crate::run::{self, CAPS, Caps};
use crate::{Cap, Line, ReaderId, Refusal, Segment, answer, newest, outlines, published};

mod rules;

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
    hash("279e7a1100aacf5a2dd26ce3c804d7e17598d4d7f5b41a311b4d04beac9913cf"),
    include_bytes!(
        "../tests/readers/279e7a1100aacf5a2dd26ce3c804d7e17598d4d7f5b41a311b4d04beac9913cf.wasm"
    ),
);

fn read(font: &[u8], text: &str) -> Result<Line, Refusal> {
    outlines(newest(), font, text)
}

/// **The font that ships is what its script draws.** The script needs two
/// Python libraries that no build has, so this holds the pair: run
/// `fonts/make.py` after any change of it, and write both hashes here.
#[test]
fn the_font_that_ships_is_what_its_script_draws() {
    let hex = |bytes: &[u8]| ReaderId(Sha256::digest(bytes).into()).to_string();
    assert_eq!(
        [
            hex(include_bytes!("../fonts/make.py")),
            hex(crate::STRAIGHT)
        ],
        [
            "b89bcf3dd22f868891f5bb1b81cf7a1c016598186994906cd873cb72024ce609",
            "f74cc394916c45755777f1ce8e0150dec80784a20641d956da7db040ead16194"
        ],
    );
}

#[test]
fn a_reader_is_named_by_the_hash_of_its_file_and_an_unlisted_one_refuses() {
    let named = |reader: &Reader| assert_eq!(Sha256::digest(reader.file)[..], reader.id.0);
    named(&OLDER);
    for id in published() {
        named(readers::find(id).unwrap());
    }
    let refusal = outlines(OLDER.id, LATIN, "R2").unwrap_err();
    assert_eq!(refusal, Refusal::ReaderNotPublished { reader: OLDER.id });
    let name = "279e7a1100aacf5a2dd26ce3c804d7e17598d4d7f5b41a311b4d04beac9913cf";
    assert!(refusal.to_string().contains(name));
    assert_eq!(name.parse(), Ok(OLDER.id));
    for not in [&name[1..], &name.to_uppercase(), &format!("{name}0"), ""] {
        assert!(not.parse::<ReaderId>().is_err(), "{not}");
    }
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
        let from = line.glyphs.into_iter();
        let from = from.map(|glyph| [glyph.from.start, glyph.from.end]);
        from.collect::<Vec<_>>()
    };
    assert_eq!(from(LATIN, "fix"), [[0, 2], [2, 3]]);
    // The line runs leftwards, so its last letter stands first.
    let salaam = from(ARABIC, "سلام");
    assert_eq!(salaam, [[6, 8], [4, 6], [2, 4], [0, 2]]);
    assert_eq!(from(DEVANAGARI, "क्ष"), [[0, 9]]);
    // The short i is written after its letter and stands before it.
    let ki = from(DEVANAGARI, "कि");
    assert_eq!(ki, [[0, 6], [0, 6]]);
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
    // The first in the text, wherever it stands in the line.
    refuses(LATIN, "R漢x漣", lacks('漢', 1));
    refuses(ARABIC, "אسב", lacks('א', 0));
    refuses(ARABIC, "سבאس", lacks('ב', 2));
    // The letter is there, and the mark over it is not.
    refuses(LATIN, "q\u{1ab0}", lacks('\u{1ab0}', 1));
    for c in "\u{a}\u{b}\u{c}\u{d}\u{1c}\u{1d}\u{1e}\u{85}\u{2028}\u{2029}".chars() {
        refuses(LATIN, &format!("é{c}b"), Refusal::LineBreak { at: 2 });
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

#[test]
fn a_font_whose_outlines_are_gone_refuses() {
    // Every glyph starts and ends at the same place, so every one is empty.
    let blank = with_table(ARABIC, b"loca", |loca| loca.fill(0));
    let refusal = read(&blank, "س").unwrap_err();
    assert_eq!(refusal, Refusal::LeavesNothing { from: 0..2 });
    assert_eq!(read(&blank, " ").unwrap().glyphs.len(), 1);
    let garbled = with_table(LATIN, b"CFF ", |cff| cff.fill(0xff));
    let refusal = read(&garbled, "R").unwrap_err();
    assert!(matches!(refusal, Refusal::NoOutline { glyph: _, from } if from == (0..1)));
}

#[test]
fn a_damaged_font_never_panics() {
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
            Ok(_) => lines += 1,
            Err(Refusal::Broken { what }) => panic!("{what}; {}", fuzz::replay()),
            Err(_) => refusals += 1,
        }
    }
    println!("{lines} lines and {refusals} refusals");
}

/// A reader that answers with what `outlines` leaves, and `more` beside.
fn written(more: &str, outlines: &str) -> Result<wasmi::Module, Refusal> {
    let text = format!(
        r#"(module {more} (memory (export "memory") 1)
             (func (export "space") (param i32) (result i32) (i32.const 0))
             (func $f (export "outlines_1") (param i32 i32) (result i64) {outlines}))"#
    );
    run::translate(&wat::parse_str(text).unwrap())
}

const FEW: Caps = Caps {
    steps: 100_000,
    steps_for_a_byte: 10_000,
    memory: 1 << 20,
    table: 100,
    answer: 1_000,
};

fn answers(more: &str, outlines: &str, text: usize) -> Result<Vec<u8>, Refusal> {
    run::answer_to(&written(more, outlines)?, FEW, b"", text)
}

const NOTHING: &str = "(i64.const 0)";

#[test]
fn a_reader_is_stopped_at_each_cap() {
    let stops = |outlines, cap| {
        let stopped = answers("(table 1 funcref)", outlines, 0).unwrap_err();
        assert_eq!(stopped, Refusal::Capped(cap), "{outlines}");
    };
    stops("(loop (br 0)) unreachable", Cap::Steps);
    let grow = "(drop (memory.grow (i32.const 20))) (i64.const 0)";
    stops(grow, Cap::Memory);
    let grow = "(drop (table.grow (ref.null func) (i32.const 100))) (i64.const 0)";
    stops(grow, Cap::Memory);
    stops("(i64.const 1001)", Cap::Memory);
    assert_eq!(answers("", "(i64.const 1000)", 0).unwrap().len(), 1000);
    assert_eq!(answers("", "unreachable", 0).unwrap_err(), Refusal::Trapped);

    // More than the cap is refused before the reader is asked.
    let module = written("", "unreachable").unwrap();
    let large = vec![0; 1 << 20];
    let refusal = run::run(&module, FEW, &large, "").unwrap_err();
    assert_eq!(refusal, Refusal::Capped(Cap::Memory));
}

/// The caps that a caller gets, and not those of these tests.
#[test]
fn the_real_caps_stop_a_reader() {
    let stops = |outlines: &str| {
        let module = written("(table 1 funcref)", outlines).unwrap();
        run::answer_to(&module, CAPS, b"", 0).map(|answer| answer.len())
    };
    let capped = Err(Refusal::Capped(Cap::Memory));
    let room = "(drop (memory.grow (i32.const 1100)))";
    assert_eq!(
        stops(&format!("{room} (i64.const 0x4000000)")),
        Ok(64 << 20)
    );
    assert_eq!(stops(&format!("{room} (i64.const 0x4000001)")), capped);
    let grow = |by| format!("(drop (table.grow (ref.null func) (i32.const {by}))) (i64.const 0)");
    assert_eq!(stops(&grow(9_999)), Ok(0));
    assert_eq!(stops(&grow(10_000)), capped);
    let grow = |by| format!("(drop (memory.grow (i32.const {by}))) (i64.const 0)");
    assert_eq!(stops(&grow(8_191)), Ok(0));
    assert_eq!(stops(&grow(8_192)), capped);
}

/// A reader may depend on which NaN it gets, and processors differ in that.
#[test]
fn every_nan_is_the_canonical_one() {
    let said = |to_bits: &str| {
        let outlines = format!("(i64.store (i32.const 0) ({to_bits})) (i64.const 8)");
        let bytes = answers("", &outlines, 0).unwrap();
        u64::from_le_bytes(bytes.try_into().unwrap())
    };
    let zero = "(f32.convert_i32_u (local.get 1))";
    for nan in [
        format!("(f32.div {zero} {zero})"),
        format!("(f32.add {zero} (f32.const -nan:0x1234))"),
        "(f32.demote_f64 (f64.const -nan:0x123456789))".to_owned(),
    ] {
        let bits = said(&format!("i64.extend_i32_u (i32.reinterpret_f32 {nan})"));
        assert_eq!(bits, 0x7fc0_0000, "{nan}");
    }
    let zero = "(f64.convert_i32_u (local.get 1))";
    for nan in [
        format!("(f64.div {zero} {zero})"),
        format!("(f64.add {zero} (f64.const -nan:0x1234))"),
    ] {
        let bits = said(&format!("i64.reinterpret_f64 {nan}"));
        assert_eq!(bits, 0x7ff8_0000_0000_0000, "{nan}");
    }
}

/// `$deep` calls itself as many times as it is told, and holds `locals`.
fn nests(times: u32, locals: &str) -> Result<Vec<u8>, Refusal> {
    let deep = format!(
        "(func $deep (param i32) {locals}
           (if (local.get 0) (then (call $deep (i32.sub (local.get 0) (i32.const 1))))))"
    );
    let outlines = format!("(call $deep (i32.const {times})) (i64.const 0)");
    answers(&deep, &outlines, 100)
}

#[test]
fn calls_within_calls_are_capped_by_their_number_and_by_what_they_hold() {
    let much = format!("(local {})", "i64 ".repeat(400));
    let capped = Err(Refusal::Capped(Cap::Depth));
    assert_eq!(nests(900, ""), Ok(vec![]));
    assert_eq!(nests(1_100, ""), capped);
    assert_eq!(nests(100, &much), Ok(vec![]));
    assert_eq!(nests(700, &much), capped);
}

#[test]
fn a_longer_text_is_given_more_steps_and_translation_takes_none() {
    let count = "(local i32)
        (loop (br_if 0 (i32.lt_u
          (local.tee 2 (i32.add (local.get 2) (i32.const 1))) (i32.const 50000))))
        (i64.const 0)";
    assert_eq!(answers("", count, 0), Err(Refusal::Capped(Cap::Steps)));
    assert_eq!(answers("", count, 200), Ok(vec![]));

    // As few steps as will do for a reader that has run are enough for one
    // that has not.
    let long = "(drop (i32.add (local.get 0) (local.get 1)))".repeat(1_000);
    let long = format!("{long} {NOTHING}");
    let has_run = written("", &long).unwrap();
    let run = |module, steps| run::answer_to(module, Caps { steps, ..FEW }, b"", 0);
    assert_eq!(run(&has_run, 100_000), Ok(vec![]));
    let few = (0..100_000)
        .find(|&steps| run(&has_run, steps).is_ok())
        .unwrap();
    assert!(few > 100);
    assert_eq!(run(&written("", &long).unwrap(), few), Ok(vec![]));
}

#[test]
fn a_file_that_is_no_reader_is_told_from_a_bad_font() {
    let broken = |refusal: Refusal| assert!(matches!(refusal, Refusal::Broken { .. }), "{refusal}");
    assert_eq!(answers("", NOTHING, 0), Ok(vec![]));
    broken(answers("", "(i64.const 0xffffffff_00000001)", 0).unwrap_err());
    // What the call does not list, though some interpreters run it.
    for more in [
        "(func $g) (start $g)",
        "(memory 1)",
        "(func $g (result i32) (return_call $g))",
        "(global i32 (i32.add (i32.const 1) (i32.const 2)))",
        "(func (drop (v128.const i64x2 0 0)))",
        "(func (param i64) (drop (drop (i64.mul_wide_u (local.get 0) (local.get 0)))))",
        r#"(import "env" "clock" (func (result i64)))"#,
        "(table 101 funcref)",
        "(table 1 funcref) (table 1 funcref)",
    ] {
        broken(answers(more, NOTHING, 0).unwrap_err());
    }
    for file in ["(module)", r#"(module (memory (export "memory") 1))"#] {
        let module = run::translate(&wat::parse_str(file).unwrap()).unwrap();
        broken(run::answer_to(&module, FEW, b"", 0).unwrap_err());
    }
    broken(run::translate(b"no module").unwrap_err());
    // More memory to begin with than the cap.
    let large = r#"(module (memory (export "memory") 17)
        (func (export "space") (param i32) (result i32) (i32.const 0))
        (func (export "outlines_1") (param i32 i32) (result i64) (i64.const 0)))"#;
    let module = run::translate(&wat::parse_str(large).unwrap()).unwrap();
    broken(run::answer_to(&module, FEW, b"", 0).unwrap_err());
}

fn words(words: &[u32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_le_bytes()).collect()
}

type Fields = Vec<(u32, Vec<u8>)>;

fn record(fields: &[(u32, Vec<u8>)]) -> Vec<u8> {
    let field = |(tag, field): &(u32, Vec<u8>)| {
        [&words(&[*tag, field.len() as u32])[..], &field[..]].concat()
    };
    fields.iter().flat_map(field).collect()
}

/// A contour's or a segment's numbers after its count or degree.
type Counted = (u32, Vec<i64>);

struct Drawn {
    from: [u32; 2],
    numbers: Vec<i64>,
    /// Each a start, and its segments.
    contours: Vec<([i64; 2], Vec<Counted>)>,
}

fn drawn(from: [u32; 2]) -> Drawn {
    Drawn {
        from,
        numbers: vec![0, 0, 600, 0],
        contours: vec![(
            [0, 0],
            vec![
                (1, vec![500, 0]),
                (2, vec![9, 9, 0, 500]),
                (3, vec![1, 2, 3, 4, 0, 0]),
            ],
        )],
    }
}

/// What an answer over the text `abc` says, a glyph for each letter.
struct Said {
    units_per_em: Vec<u8>,
    capital_height: Option<i64>,
    fraction: u32,
    glyphs: Vec<Drawn>,
}

impl Said {
    fn record(&self) -> Fields {
        let numbers = |to: &mut Vec<u8>, from: &[i64]| {
            to.extend(from.iter().flat_map(|number| number.to_le_bytes()));
        };
        let mut glyphs = words(&[self.glyphs.len() as u32]);
        for glyph in &self.glyphs {
            glyphs.extend(words(&[7, glyph.from[0], glyph.from[1]]));
            numbers(&mut glyphs, &glyph.numbers);
            glyphs.extend(words(&[glyph.contours.len() as u32]));
            for (start, segments) in &glyph.contours {
                numbers(&mut glyphs, start);
                glyphs.extend(words(&[segments.len() as u32]));
                for (degree, points) in segments {
                    glyphs.extend(words(&[*degree]));
                    numbers(&mut glyphs, points);
                }
            }
        }
        let height = self
            .capital_height
            .map(|height| (3, height.to_le_bytes().to_vec()));
        let mut fields = vec![(2, self.units_per_em.clone())];
        fields.extend(height);
        fields.extend([(4, words(&[self.fraction])), (5, glyphs)]);
        fields
    }
}

const ABC: &str = "abc";

/// The answer with one change made to it.
fn said(change: impl Fn(&mut Said)) -> Fields {
    let mut said = Said {
        units_per_em: words(&[1000]),
        capital_height: Some(700),
        fraction: 0,
        glyphs: vec![drawn([0, 1]), drawn([1, 2]), drawn([2, 3])],
    };
    change(&mut said);
    said.record()
}

fn is_read(fields: &[(u32, Vec<u8>)]) -> Option<Line> {
    match answer::read(&record(fields), ABC) {
        Ok(line) => Some(line),
        Err(Refusal::Broken { .. }) => None,
        Err(refusal) => panic!("{refusal}"),
    }
}

/// Each departure stands alone in an answer that is otherwise as the call
/// says, and beside a neighbour that is read.
#[test]
fn an_answer_that_departs_from_the_call_is_refused() {
    let reads = |what, change: &dyn Fn(&mut Said)| is_read(&said(change)).expect(what);
    let refuses =
        |what, change: &dyn Fn(&mut Said)| assert_eq!(is_read(&said(change)), None, "{what}");
    let from = |ranges: &'static [[u32; 2]]| {
        move |said: &mut Said| said.glyphs = ranges.iter().map(|&range| drawn(range)).collect()
    };
    let line = reads("nothing changed", &|_| ());
    assert_eq!(line.capital_height, Some(700.0));
    assert_eq!(line.glyphs[1].advance, [600.0, 0.0]);

    reads("no height", &|said| said.capital_height = None);
    refuses("capitals of no height", &|said| {
        said.capital_height = Some(0)
    });
    refuses("no units to an em", &|said| said.units_per_em = words(&[0]));
    refuses("a field too long", &|said| {
        said.units_per_em = words(&[1000, 0])
    });

    let fine = reads("the finest fraction", &|said| said.fraction = 32);
    assert_eq!(fine.capital_height, Some(700.0 / 4_294_967_296.0));
    refuses("too fine a fraction", &|said| said.fraction = 33);
    let most = (1 << 53) - 1;
    let line = reads("the largest number", &|said| {
        said.glyphs[0].numbers[0] = -most
    });
    assert_eq!(line.glyphs[0].place[0], -9_007_199_254_740_991.0);
    refuses("past it", &|said| said.glyphs[0].numbers[0] = most + 1);
    refuses("past it, below", &|said| {
        said.glyphs[0].numbers[0] = i64::MIN
    });

    let segments = |said: &mut Said, to: &[Counted]| said.glyphs[0].contours[0].1 = to.to_vec();
    reads("one point", &|said| segments(said, &[(1, vec![0, 0])]));
    refuses("no segments", &|said| segments(said, &[]));
    refuses("not closed", &|said| segments(said, &[(1, vec![0, 1])]));
    refuses("degree 0", &|said| {
        segments(said, &[(0, vec![]), (1, vec![0, 0])])
    });
    refuses("degree 4, of one point", &|said| {
        segments(said, &[(4, vec![0, 0]), (1, vec![0, 0])])
    });
    refuses("degree 4", &|said| {
        segments(said, &[(4, vec![0; 8]), (1, vec![0, 0])])
    });

    reads("leftwards", &from(&[[2, 3], [1, 2], [0, 1]]));
    reads("a range shared", &from(&[[0, 2], [0, 2], [2, 3]]));
    reads("no glyphs", &from(&[]));
    refuses("a gap", &from(&[[0, 1], [2, 3]]));
    refuses("not from the first", &from(&[[1, 2], [2, 3]]));
    refuses("not to the last", &from(&[[0, 1], [1, 2]]));
    refuses("out of order", &from(&[[0, 1], [2, 3], [1, 2]]));
    refuses(
        "out of order, from the last",
        &from(&[[2, 3], [0, 1], [1, 2]]),
    );
    refuses("back again", &from(&[[0, 1], [1, 2], [2, 3], [0, 1]]));
    refuses("ranges that meet", &from(&[[0, 2], [1, 3]]));
    refuses("no letters", &from(&[[0, 1], [1, 1], [1, 3]]));
    refuses("past the text", &from(&[[0, 1], [1, 4]]));
}

#[test]
fn an_answer_whose_fields_are_not_a_record_is_refused() {
    let true_ = said(|_| ());
    let whole = record(&true_);
    for len in 0..whole.len() {
        assert!(
            answer::read(&whole[..len], ABC).is_err(),
            "cut to {len} bytes"
        );
    }
    assert!(answer::read(&[&whole[..], &[0]].concat(), ABC).is_err());
    let refuses = |what: &str, change: &dyn Fn(&mut Fields)| {
        let mut fields = true_.clone();
        change(&mut fields);
        assert_eq!(is_read(&fields), None, "{what}");
    };
    refuses("a tag twice", &|fields| fields.insert(0, fields[0].clone()));
    refuses("out of order", &|fields| fields.swap(0, 1));
    refuses("an unknown tag", &|fields| fields.push((6, vec![])));
    refuses("tag 0", &|fields| fields.insert(0, (0, vec![])));
    for gone in [0, 2, 3] {
        refuses("a field gone", &|fields| drop(fields.remove(gone)));
    }
    let refusal = (1, words(&[3]));
    refuses("a refusal beside a line", &|fields| {
        fields.insert(0, refusal.clone())
    });
    refuses("a refusal beside a field", &|fields| {
        *fields = vec![refusal.clone(), fields[0].clone()]
    });
}

/// The call's page, the host and the readers each write the codes and the
/// tags down. Here the host is held to the page, and `rules` holds the reader
/// to the host.
#[test]
fn the_page_and_the_host_agree() {
    let page = include_str!("../../../font-readers/CALL.md");
    let rows = |heading: &str| -> Vec<(u32, &str)> {
        let part = page.split_once(heading).unwrap().1;
        let table = part.lines().skip_while(|line| !line.starts_with('|'));
        let table = table.take_while(|line| line.starts_with('|')).skip(2);
        let row = |line: &'static str| {
            let mut cells = line.split('|').skip(1).map(str::trim);
            (
                cells.next().unwrap().parse().unwrap(),
                cells.next().unwrap(),
            )
        };
        table.map(row).collect()
    };
    let refuses = |fields: &[u32]| answer::read(&record(&[(1, words(fields))]), "a\n").unwrap_err();
    let lacks = Refusal::NoCharacter {
        character: 'a',
        at: 0,
    };
    let from = 0..1;
    let codes = [
        ("the bytes are no font", vec![3], Refusal::NotAFont),
        ("the file is a collection", vec![4], Refusal::Collection),
        ("the font does not have a character", vec![5, 97, 0], lacks),
        (
            "no outline that can be read",
            vec![6, 9, 0, 1],
            Refusal::NoOutline {
                glyph: 9,
                from: from.clone(),
            },
        ),
        (
            "the font has no shape",
            vec![7, 0, 1],
            Refusal::LeavesNothing { from: from.clone() },
        ),
        (
            "a number too large",
            vec![8, 9, 0, 1],
            Refusal::NumberDoesNotFit { glyph: 9, from },
        ),
        (
            "the text holds a line break",
            vec![9, 1],
            Refusal::LineBreak { at: 1 },
        ),
        (
            "the text runs both ways",
            vec![10, 1],
            Refusal::RunsBothWays { at: 1 },
        ),
        ("its library allows", vec![11], Refusal::LibraryLimit),
    ];
    let page_codes = rows("### Refusals");
    assert_eq!(page_codes.len(), codes.len() + 2, "{page_codes:?}");
    // The first two are of a request that this crate does not write.
    for ((code, row), (what, fields, refusal)) in page_codes[2..].iter().zip(codes) {
        assert_eq!(*code, fields[0]);
        assert!(row.contains(what), "{row}: {what}");
        assert_eq!(refuses(&fields), refusal);
        let long = [&fields[..], &[0]].concat();
        assert!(matches!(refuses(&long), Refusal::Broken { .. }), "{code}");
    }
    for not in [
        &[0][..],
        &[1],
        &[2, 1],
        &[12],
        // A character, a break and a place that are not there.
        &[5, 98, 0],
        &[9, 0],
        &[10, 2],
        &[7, 1, 1],
    ] {
        assert!(matches!(refuses(not), Refusal::Broken { .. }), "{not:?}");
    }
    let tags = |rows: Vec<(u32, &'static str)>| {
        rows.into_iter()
            .map(|(tag, what)| format!("{tag} {what}"))
            .collect::<Vec<_>>()
    };
    assert_eq!(tags(rows("## The request")), ["1 the font", "2 the text"]);
    let fields = [
        "1 a refusal",
        "2 the font's units to an em",
        "3 the height of its capitals",
        "4 the fraction `k`",
        "5 the glyphs",
    ];
    assert_eq!(tags(rows("## The answer")), fields);
}
