//! Reviewer probe (claim 8): what the next unit would write. `sketch FONT TEXT HEIGHT_MM`
//! turns a line into closed loops in millimetres, names each piece by the text
//! it came from, and shows a refusal to a person.
#![allow(clippy::unwrap_used, clippy::print_stdout)]
use std::collections::BTreeMap;
use text_outlines::{Line, Refusal, Segment, newest, outlines};

/// A closed loop: a start and Bézier pieces, in millimetres, in the line's frame.
struct Loop {
    name: String,
    start: [f64; 2],
    pieces: Vec<Vec<[f64; 2]>>,
    /// Twice its signed area, by its control polygon's ends (a hint of which way it runs).
    turn: f64,
}

fn loops(line: &Line, text: &str, capital_mm: f64) -> Result<Vec<Loop>, String> {
    // The only height a person states is the capital's, so a font without one cannot be sized.
    let cap = line
        .capital_height
        .ok_or("the font states no capital height and has no H")?;
    let scale = capital_mm / cap;
    let mut seen: BTreeMap<(usize, usize), usize> = BTreeMap::new();
    let mut out = vec![];
    for glyph in &line.glyphs {
        // Several glyphs can share one range (a letter in two glyphs), so a name needs a count.
        let nth = seen.entry((glyph.from.start, glyph.from.end)).or_default();
        let letters = &text[glyph.from.clone()];
        let at = |p: [f64; 2]| {
            [
                (glyph.place[0] + p[0]) * scale,
                (glyph.place[1] + p[1]) * scale,
            ]
        };
        for (k, contour) in glyph.contours.iter().enumerate() {
            let mut turn = 0.0;
            let mut from = contour.start;
            let pieces: Vec<Vec<[f64; 2]>> = contour
                .segments
                .iter()
                .map(|segment| {
                    let points: Vec<[f64; 2]> = match segment {
                        Segment::Line(p) => vec![*p],
                        Segment::Quadratic(p) => p.to_vec(),
                        Segment::Cubic(p) => p.to_vec(),
                    };
                    let end = points[points.len() - 1];
                    turn += from[0] * end[1] - end[0] * from[1];
                    from = end;
                    points.into_iter().map(at).collect()
                })
                .collect();
            let nowhere = contour.segments.iter().all(|s| match s {
                Segment::Line(p) => *p == contour.start,
                Segment::Quadratic(p) => p.iter().all(|p| *p == contour.start),
                Segment::Cubic(p) => p.iter().all(|p| *p == contour.start),
            });
            if nowhere {
                println!("  (dropped: a contour of {letters:?} that is one point)");
                continue;
            }
            out.push(Loop {
                name: format!("{letters:?}@{}#{nth}.{k}", glyph.from.start),
                start: at(contour.start),
                pieces,
                turn,
            });
        }
        *nth += 1;
    }
    Ok(out)
}

/// A refusal as a person reads it: the text with the place marked, not a count of bytes.
fn told(refusal: &Refusal, text: &str) -> String {
    let mark = |from: std::ops::Range<usize>| {
        format!(
            "{}[{}]{}",
            &text[..from.start],
            &text[from.clone()],
            &text[from.end..]
        )
    };
    match refusal {
        Refusal::NoCharacter { character, at } => format!(
            "the font has no '{character}': {}",
            mark(*at..*at + character.len_utf8())
        ),
        Refusal::NoOutline { from, .. }
        | Refusal::LeavesNothing { from }
        | Refusal::NumberDoesNotFit { from, .. } => format!("{refusal} -> {}", mark(from.clone())),
        Refusal::LineBreak { at } | Refusal::RunsBothWays { at } => {
            format!("{refusal} -> {}[HERE]{}", &text[..*at], &text[*at..])
        }
        other => other.to_string(),
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let font = std::fs::read(args.next().unwrap()).unwrap();
    let text = args.next().unwrap();
    let mm: f64 = args.next().unwrap().parse().unwrap();
    match outlines(&newest(), &font, &text) {
        Err(refusal) => println!(
            "refused: {}\n   Display alone: {refusal}",
            told(&refusal, &text)
        ),
        Ok(line) => match loops(&line, &text, mm) {
            Err(why) => println!("cannot size: {why}"),
            Ok(loops) => {
                let width: f64 = line.glyphs.iter().map(|g| g.advance[0]).sum();
                println!("{} loops; line advance {width} units", loops.len());
                for l in &loops {
                    println!(
                        "  {} start ({:.3},{:.3}) {} pieces, runs {}",
                        l.name,
                        l.start[0],
                        l.start[1],
                        l.pieces.len(),
                        if l.turn > 0.0 {
                            "counter-clockwise"
                        } else {
                            "clockwise"
                        }
                    );
                }
            }
        },
    }
}
