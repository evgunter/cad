// The next user: closed loops, pieces named by their letters, a refusal shown.
use text_outlines::*;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let font = std::fs::read(&a[1]).unwrap();
    let text = &a[2];
    match outlines(&newest(), &font, text) {
        Err(e) => println!("cannot engrave {text:?}: {e}"),
        Ok(line) => {
            // sized by capital height, in mm
            let Some(cap) = line.capital_height else { println!("no capital height"); return };
            let s = 5.0 / cap;
            let mut seen = std::collections::BTreeMap::new();
            for g in &line.glyphs {
                let n = seen.entry(g.from.start).or_insert(0usize);
                for c in &g.contours {
                    let mut at = c.start; let mut twice = 0.0; let mut degenerate = 0;
                    for seg in &c.segments {
                        let pts: &[[f64; 2]] = match seg { Segment::Line(p) => std::slice::from_ref(p), Segment::Quadratic(p) => p, Segment::Cubic(p) => p };
                        let end = pts[pts.len() - 1];
                        if pts.iter().all(|p| *p == at) { degenerate += 1 }
                        twice += at[0] * end[1] - at[1] * end[0]; at = end;
                    }
                    println!("{:?} loop {}: {} pieces ({degenerate} of no length), chord area {:.3} mm2, at x={:.3}", &text[g.from.clone()], n, c.segments.len(), twice / 2.0 * s * s, (g.place[0] + c.start[0]) * s);
                    *n += 1;
                }
            }
        }
    }
}
