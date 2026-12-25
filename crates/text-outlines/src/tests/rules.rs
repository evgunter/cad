//! The rules of `font-readers/CALL.md` that only a reader can keep, held
//! against the newest one, on fonts made for them: `tests/fonts/made/make.py`
//! says what each letter is.

use super::{LATIN, OLDER, read, record, words};
use crate::readers;
use crate::run::{self, CAPS};
use crate::{Contour, Glyph, Line, Refusal, Segment, newest};

const RULES: &[u8] = include_bytes!("../../tests/fonts/made/rules.ttf");
const FRACTIONS: &[u8] = include_bytes!("../../tests/fonts/made/fractions.otf");
const SLANTED: &[u8] = include_bytes!("../../tests/fonts/made/slanted.otf");
const FINE: &[u8] = include_bytes!("../../tests/fonts/made/fine.otf");
const SHAPER: &[u8] = include_bytes!("../../tests/fonts/made/shaper.ttf");
const VARIABLE: &[u8] = include_bytes!("../../tests/fonts/made/variable.ttf");
/// `FRACTIONS` with its outlines in CFF2.
const FRACTIONS_2: &[u8] = include_bytes!("../../tests/fonts/made/fractions-2.otf");
const CAPITALS: &[u8] = include_bytes!("../../tests/fonts/EBGaramond08-Italic-capitals.otf");
/// It draws `->` and `|||>` in their last cell, and leaves the rest blank.
const ARROWS: &[u8] = include_bytes!("../../tests/fonts/JetBrainsMono-Regular-arrows.ttf");

fn line(text: &str) -> Line {
    let line = read(RULES, text);
    assert_eq!(OLDER.outlines(RULES, text), line, "{text:?}");
    line.unwrap_or_else(|refusal| panic!("{text:?}: {refusal}"))
}

/// Each glyph's letters, and how many contours it has.
fn drawn(line: &Line) -> Vec<(usize, usize, usize)> {
    let of = |glyph: &Glyph| (glyph.from.start, glyph.from.end, glyph.contours.len());
    line.glyphs.iter().map(of).collect()
}

/// The letter's own shape, and the font's rules leave its place blank.
#[test]
fn what_a_fonts_rules_leave_out_is_served() {
    // Taken out, and so with the letter before it, or the first there is.
    assert_eq!(drawn(&line("abc")), [(0, 2, 1), (2, 3, 1)]);
    assert_eq!(drawn(&line("bbac")), [(0, 3, 1), (3, 4, 1)]);
    assert_eq!(drawn(&line("d")), []);
    assert_eq!(drawn(&line("ad")), [(0, 2, 1)]);
    assert_eq!(drawn(&line("bb")), []);
    // The space that is left is judged as a space.
    assert_eq!(drawn(&line(" d")), [(0, 2, 0)]);
    assert_eq!(drawn(&line("a d")), [(0, 1, 1), (1, 3, 0)]);
    assert_eq!(drawn(&line(" bb")), [(0, 3, 0)]);
    // Blank, by itself, and with its shape in the next glyph.
    assert_eq!(drawn(&line("na")), [(0, 1, 0), (1, 2, 1)]);
    assert_eq!(drawn(&line("n")), [(0, 1, 0)]);
    let narrow = line("Aj");
    assert_eq!(drawn(&narrow), [(0, 1, 0), (1, 2, 1)]);
    assert_eq!(narrow.glyphs[0].advance, [0.0, 0.0]);
    assert_eq!(drawn(&line("||>")), [(0, 1, 0), (1, 2, 0), (2, 3, 1)]);
    // Several letters in one blank, and the next one drawn over its place.
    assert_eq!(drawn(&line("klm")), [(0, 2, 0), (2, 3, 1)]);
    assert_eq!(drawn(&line("בגד")), [(4, 6, 1), (0, 4, 0)]);
    // The same with nothing beside it: no glyph of the font's map is there.
    assert_eq!(drawn(&line("akl")), [(0, 1, 1), (1, 3, 0)]);
    assert_eq!(drawn(&line("דבג")), [(2, 6, 0), (0, 2, 1)]);
    // Blank by itself, and its rule gives it another blank, or a shape.
    assert_eq!(drawn(&line("y")), [(0, 1, 0)]);
    assert_eq!(drawn(&line("w")), [(0, 1, 1)]);
    assert_eq!(drawn(&line("e")), [(0, 1, 0), (0, 1, 1)]);

    let arrows = read(ARROWS, "|||>").unwrap();
    let [first, .., last] = &drawn(&arrows)[..] else {
        panic!()
    };
    assert_eq!((first.2, last.2 > 0), (0, true));
}

#[test]
fn a_letter_with_no_shape_refuses() {
    let refuses = |text: &str, from| {
        let refusal = Err(Refusal::LeavesNothing { from });
        assert_eq!(read(RULES, text), refusal, "{text:?}");
        assert_eq!(OLDER.outlines(RULES, text), refusal, "{text:?}");
    };
    // One point, one line, there and back, twice over, and no contour.
    for letter in ["p", "q", "r", "s", "t"] {
        refuses(letter, 0..1);
        refuses(&format!("a{letter}c"), 1..2);
    }
    // A mark with none, over a letter that has one.
    refuses("a\u{301}", 0..3);
    // The font has no `á`, so the shaper sets its parts.
    refuses("á", 0..2);
}

/// The shaper splits, joins and swaps characters by itself, with no rule of
/// the font. `shaper.ttf` has no rules, and a blank for one glyph of each.
#[test]
fn a_blank_that_the_shaper_chose_refuses() {
    let refuses = |font: &[u8], text: &str, from| {
        let refusal = Err(Refusal::LeavesNothing { from });
        assert_eq!(read(font, text), refusal, "{text:?}");
        assert_eq!(OLDER.outlines(font, text), refusal, "{text:?}");
    };
    // Split into parts, by Unicode's table and by the shaper's for Thai.
    refuses(SHAPER, "Ё", 0..2);
    refuses(SHAPER, "Ӓ", 0..2);
    refuses(SHAPER, "각", 0..3);
    refuses(SHAPER, "กำ", 0..6);
    // Joined, each to one character that the font has.
    refuses(SHAPER, "i\u{308}", 0..3);
    refuses(SHAPER, "ש\u{5c1}", 0..4);
    // Swapped: the hyphen that does not break, and the first form of a letter.
    refuses(SHAPER, "\u{2011}", 0..3);
    // (The older library takes no such form by itself.)
    let first = Err(Refusal::LeavesNothing { from: 0..2 });
    assert_eq!(read(SHAPER, "بب"), first);

    // A released font: it has U+0415 and U+0388 as one blank glyph each.
    refuses(CAPITALS, "Ё", 0..2);
    refuses(CAPITALS, "Ε\u{301}", 0..4);
    refuses(CAPITALS, "\u{388}", 0..2);
}

#[test]
fn an_outline_shows_by_what_it_encloses() {
    // Two halves whose areas cancel, and a box beside a lone point.
    assert_eq!(drawn(&line("uv")), [(0, 1, 1), (1, 2, 1)]);
}

/// `slanted.otf` has `·` as the very glyph of its space.
#[test]
fn a_space_is_no_letter_where_a_letter_has_its_glyph() {
    let sentence = read(SLANTED, "a a H").unwrap();
    assert_eq!(drawn(&sentence)[1], (1, 2, 0));
    let refusal = Err(Refusal::LeavesNothing { from: 1..3 });
    assert_eq!(read(SLANTED, "a·"), refusal);
}

/// The characters that may leave nothing, and the range that covers them.
#[test]
fn what_gives_no_glyph_is_in_a_range() {
    // This font has none of these, and none of them refuses.
    for ignored in ['\u{200b}', '\u{200d}', '\u{fe0f}', '\u{180e}', '\u{ad}'] {
        let end = 1 + ignored.len_utf8();
        for (text, first) in [(format!("a{ignored}c"), end), (format!("{ignored}ac"), end)] {
            let line = read(LATIN, &text).unwrap();
            let shown = line
                .glyphs
                .iter()
                .filter(|glyph| !glyph.contours.is_empty());
            assert_eq!(shown.count(), 2, "{text:?}");
            let ends: Vec<_> = line.glyphs.iter().map(|glyph| glyph.from.end).collect();
            assert!(ends.contains(&first), "{text:?}");
            assert_eq!(ends.last(), Some(&text.len()));
        }
    }
    // One of each run of them, in a font that has them as one blank glyph.
    for ignored in "\u{ad}\u{34f}\u{115f}\u{17b4}\u{180e}\u{200b}\u{2060}\u{2800}\u{3164}\u{fe0f}\u{feff}\u{ffa0}\u{fff0}\u{1bca0}\u{1d159}\u{1d173}\u{e0001}".chars() {
        let line = read(FRACTIONS, &format!("a{ignored}"));
        let line = line.unwrap_or_else(|refusal| panic!("{ignored:?}: {refusal}"));
        assert_eq!(line.glyphs[0].glyph, 1);
    }
    // A run of one script that gives none, beside one of another.
    assert_eq!(drawn(&line("bα")), [(0, 3, 1)]);
    assert_eq!(drawn(&line("αb")), [(0, 3, 1)]);
    let ends =
        ["i\u{200b}", "\u{200b}i"].map(|text| read(SHAPER, text).unwrap().glyphs[0].from.clone());
    assert_eq!(ends, [0..4, 0..4]);
}

#[test]
fn each_script_is_shaped_by_its_own_rules() {
    // `α` has a rule for Greek alone, after a Latin letter too.
    let both = line("aα");
    assert_eq!(both.glyphs[1].glyph, line("α").glyphs[0].glyph);
    // The glyph that the rule gives, and not the one the font's map has.
    assert_eq!(both.glyphs[1].glyph, 62);
    // Two scripts that both run leftwards: the last stands first.
    assert_eq!(drawn(&line("אא")), [(2, 4, 1), (0, 2, 1)]);
    assert_eq!(drawn(&line("אا")), [(2, 4, 1), (0, 2, 1)]);
    let line = line("אا");
    assert_eq!(
        line.glyphs[1].glyph,
        read(RULES, "א").unwrap().glyphs[0].glyph
    );
}

#[test]
fn capitals_are_as_high_as_the_font_says_or_else_as_its_h() {
    assert_eq!(read(FINE, "a").unwrap().capital_height, Some(650.0));
    assert_eq!(line("a").capital_height, Some(700.0));
    assert_eq!(read(super::ARABIC, "س").unwrap().capital_height, None);
}

#[test]
fn a_variable_font_stands_at_its_default() {
    let line = read(VARIABLE, "a").unwrap();
    let glyph = &line.glyphs[0];
    assert_eq!(glyph.advance, [600.0, 0.0]);
    let box_ = [
        100.0, 0.0, 100.0, 500.0, 500.0, 500.0, 500.0, 0.0, 100.0, 0.0,
    ];
    assert_eq!(points(&glyph.contours[0]), box_);
}

fn points(contour: &Contour) -> Vec<f64> {
    let mut points = contour.start.to_vec();
    for segment in &contour.segments {
        match segment {
            Segment::Line(end) => points.extend(end),
            Segment::Quadratic(all) => points.extend(all.iter().flatten()),
            Segment::Cubic(all) => points.extend(all.iter().flatten()),
        }
    }
    points
}

#[test]
fn numbers_between_whole_units_are_the_fonts_own() {
    let a = |font| points(&read(font, "a").unwrap().glyphs[0].contours[0]);
    let finest = 1.0 / 65536.0;
    let (top, end) = (400.75 + finest, 300.0 + finest);
    assert_eq!(a(FRACTIONS), [0.5, 0.0, 10.25, top, end, 0.0, 0.5, 0.0]);
    assert_eq!(a(FRACTIONS_2), a(FRACTIONS));
    // Each x has a quarter of its y added to it.
    let slanted = a(SLANTED);
    assert_eq!(slanted[2..4], [10.25 + top / 4.0, top]);

    // A line past 2^21 units, which the finest fraction cannot say, and a
    // coarser one can.
    let long = "H".repeat(100);
    let line = read(FINE, &long).unwrap();
    assert_eq!(line.glyphs[99].place, [2_970_000.0, 0.0]);
    assert_eq!(read(FINE, "a").unwrap().glyphs.len(), 1);
    let refusal = read(FINE, &format!("{long}a")).unwrap_err();
    assert!(
        matches!(refusal, Refusal::NumberDoesNotFit { .. }),
        "{refusal}"
    );

    // Doubled twenty times, which is more than a number can say.
    let refusal = read(RULES, "z").unwrap_err();
    assert!(matches!(refusal, Refusal::NumberDoesNotFit { glyph: _, from } if from == (0..1)));
}

/// `tests/harfbuzz.txt` is what HarfBuzz says of these, and
/// `tests/harfbuzz.py` writes it.
#[test]
fn the_newest_reader_says_what_harfbuzz_says() {
    for row in include_str!("../../tests/harfbuzz.txt").lines() {
        let [kind, name, text, glyphs] = row.split('\t').collect::<Vec<_>>()[..] else {
            panic!("{row}")
        };
        let font = match name {
            "Caladea-Regular.ttf" => super::KERNED,
            "Cantarell-Regular.otf" => LATIN,
            "NotoNaskhArabic-Regular.ttf" => super::ARABIC,
            "NotoSansDevanagari-Regular.ttf" => super::DEVANAGARI,
            "JetBrainsMono-Regular-arrows.ttf" => ARROWS,
            "made/rules.ttf" => RULES,
            "made/fractions.otf" => FRACTIONS,
            _ => panic!("{name}"),
        };
        let line = read(font, text).unwrap_or_else(|refusal| panic!("{name} {text}: {refusal}"));
        let glyphs: Vec<_> = glyphs.split(" ; ").collect();
        assert_eq!(line.glyphs.len(), glyphs.len(), "{name} {text}");
        for (glyph, said) in line.glyphs.iter().zip(glyphs) {
            let mut parts = said.split(" / ");
            let numbers = |part: &str| -> Vec<f64> {
                part.split(' ')
                    .map(|number| number.parse().unwrap())
                    .collect()
            };
            let head = numbers(parts.next().unwrap());
            let [place, advance] = [glyph.place, glyph.advance];
            let mine = [place[0], place[1], advance[0], advance[1]];
            assert_eq!(
                (f64::from(glyph.glyph), &mine[..]),
                (head[0], &head[2..]),
                "{name} {text}"
            );
            assert!(glyph.from.contains(&(head[1] as usize)), "{name} {text}");
            if kind == "drawn" {
                let said: Vec<_> = parts.map(numbers).collect();
                let mine = glyph.contours.iter().map(|contour| {
                    let mut points = points(contour);
                    // The font may leave the closing line unsaid.
                    let closing = matches!(contour.segments.last(), Some(Segment::Line(_)));
                    points.truncate(points.len() - if closing { 2 } else { 0 });
                    // HarfBuzz's own numbers are no finer.
                    points.iter().map(|&n| f64::from(n as f32)).collect()
                });
                assert_eq!(mine.collect::<Vec<Vec<_>>>(), said, "{name} {text}");
            }
        }
    }
}

#[test]
fn a_request_that_departs_from_the_call_is_refused() {
    let module = run::translate(readers::find(newest()).unwrap().file).unwrap();
    let asked = |fields: &[(u32, Vec<u8>)]| run::answer_to(&module, CAPS, &record(fields), 1);
    let [font, text] = [(1, LATIN.to_vec()), (2, b"R".to_vec())];
    let refuses = |fields: &[(u32, Vec<u8>)], code: &[u32]| {
        assert_eq!(asked(fields).unwrap(), record(&[(1, words(code))]));
    };
    assert!(
        asked(&[font.clone(), text.clone()])
            .unwrap()
            .starts_with(&[2])
    );
    refuses(&[font.clone(), text.clone(), (3, vec![])], &[2, 3]);
    refuses(
        &[font.clone(), text.clone(), (4_000_000_000, vec![1])],
        &[2, 4_000_000_000],
    );
    refuses(&[text.clone(), font.clone()], &[1]);
    refuses(&[font.clone(), font.clone(), text.clone()], &[1]);
    refuses(std::slice::from_ref(&font), &[1]);
    refuses(&[text], &[1]);
    refuses(&[font, (2, vec![0xff])], &[1]);
    let cut = run::answer_to(&module, CAPS, &[1, 0, 0, 0, 9], 1);
    assert_eq!(cut.unwrap(), record(&[(1, words(&[1]))]));
}
