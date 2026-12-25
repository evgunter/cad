use geom_core::{Point2, Tol};
use profile::*;
fn main() {
    let tol = Tol::witness(); let p = Point2::new;
    for b in [0.0, (std::f64::consts::PI / 8.0).tan(), 1.0] {
    let st = [Step::At(p(0.0, 0.0)), Step::Angle(0.0), Step::Line(4.0), Step::Tangent, Step::ArcTo(ArcData::Bulge { target: Target::Point(p(4.0, 5e-10)), b }), Step::Tangent, Step::Line(3.0)];
    match replay_open(&st, tol) { Ok(c) => { for (l, i) in c.legs().zip(0..) { println!("b {b} leg {i}: ({:.4},{:.4}) -> ({:.4},{:.4})", l.from.x, l.from.y, l.to.x, l.to.y); } println!("  joints {:?}", c.joints().map(|j| format!("{:?}", j.kind)).collect::<Vec<_>>()); } Err(e) => println!("b {b}: {e}") }
    // the same leg from the leg end with no declaration
    let mut u = st.to_vec(); u.remove(3); println!("  undeclared: {:?}", replay_open(&u, tol).err().map(|e| e.to_string()));
    }
}
