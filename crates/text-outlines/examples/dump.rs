//! Reviewer probe: `dump FONT TEXT...` prints each line, for a script to read.
#![allow(clippy::unwrap_used, clippy::print_stdout)]
use text_outlines::{Segment, newest, outlines};

fn main() {
    let mut args = std::env::args().skip(1);
    let font = std::fs::read(args.next().unwrap()).unwrap();
    for text in args {
        println!("text {text:?}");
        match outlines(&newest(), &font, &text) {
            Err(refusal) => println!("refusal {refusal:?} | {refusal}"),
            Ok(line) => {
                println!("upem {} cap {:?}", line.units_per_em, line.capital_height);
                for g in &line.glyphs {
                    println!(
                        "g {} {} {} {} {} {} {} {}",
                        g.glyph,
                        g.from.start,
                        g.from.end,
                        g.place[0],
                        g.place[1],
                        g.advance[0],
                        g.advance[1],
                        g.contours.len()
                    );
                    for c in &g.contours {
                        println!("c {} {}", c.start[0], c.start[1]);
                        for s in &c.segments {
                            let pts: Vec<[f64; 2]> = match s {
                                Segment::Line(p) => vec![*p],
                                Segment::Quadratic(p) => p.to_vec(),
                                Segment::Cubic(p) => p.to_vec(),
                            };
                            let flat: Vec<String> =
                                pts.iter().flatten().map(f64::to_string).collect();
                            println!("s {} {}", pts.len(), flat.join(" "));
                        }
                    }
                }
            }
        }
        println!("end");
    }
}
