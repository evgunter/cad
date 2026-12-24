use std::io::{BufRead, Write};
use std::time::Instant;
use text_outlines::*;
// stdin: "FONT\tTEXT" lines (text \-escaped as Rust unicode by python json); prints one JSON-ish line each.
fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for l in stdin.lock().lines() {
        let l = l.unwrap();
        let (font, hex) = l.split_once('\t').unwrap();
        let bytes: Vec<u8> = (0..hex.len() / 2).map(|i| u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).unwrap()).collect();
        let text = String::from_utf8(bytes).unwrap();
        let font = std::fs::read(font).unwrap();
        let t = Instant::now();
        let r = outlines(&newest(), &font, &text);
        let ms = t.elapsed().as_millis();
        match r {
            Err(e) => writeln!(out, "{{\"ms\":{ms},\"err\":{:?},\"say\":{:?}}}", format!("{e:?}").replace('\\', "/").replace('"', "'").replace('\'', "~"), e.to_string().replace('\\', "/").replace('"', "~").replace('\'', "~")).unwrap(),
            Ok(line) => {
                let g: Vec<String> = line.glyphs.iter().map(|g| {
                    let c: Vec<String> = g.contours.iter().map(|c| {
                        let s: Vec<String> = c.segments.iter().map(|s| match s {
                            Segment::Line(p) => format!("[{:?}]", p),
                            Segment::Quadratic(p) => format!("{:?}", p),
                            Segment::Cubic(p) => format!("{:?}", p),
                        }).collect();
                        format!("[{:?},[{}]]", c.start, s.join(","))
                    }).collect();
                    format!("[{},[{},{}],{:?},{:?},[{}]]", g.glyph, g.from.start, g.from.end, g.place, g.advance, c.join(","))
                }).collect();
                writeln!(out, "{{\"ms\":{ms},\"upem\":{},\"cap\":{},\"glyphs\":[{}]}}", line.units_per_em, line.capital_height.map_or("null".into(), |c| c.to_string()), g.join(",")).unwrap();
            }
        }
    }
}
