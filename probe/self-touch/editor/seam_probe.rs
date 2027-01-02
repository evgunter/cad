#![allow(warnings, clippy::all)]
use crate::blocks::{failure, run};
use crate::emit_sphere_cut_in_cap::ball;
use crate::fixture::{self, against, band, desc, insert, len};
use editor_core::{Bodies, Node, ProfileDoc, RecipeNodeId};
use geom_core::Tol;
/// The rotation of columns `m`, as an axis and an angle.
fn axis_angle(m: [[f64; 3]; 3]) -> ([f64; 3], f64) {
    let tr = m[0][0] + m[1][1] + m[2][2];
    let by = ((tr - 1.) / 2.).clamp(-1., 1.).acos();
    let v = [m[1][2] - m[2][1], m[2][0] - m[0][2], m[0][1] - m[1][0]];
    let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
    (v.map(|x| x / n), by)
}
#[test]
fn a_blocks_corner_on_a_balls_seam() {
    let r = 0.2;
    for (deg, twist) in [0f64, 40.].into_iter().flat_map(|w| [30f64, 120., 210., 300., 330.].map(|d| (d, w))) { for op in ["union", "intersect", "subtract"] { for ball_first in [true, false] {
        let doc = ProfileDoc::empty_derived("seam", Tol::witness());
        let (doc, revolve) = ball(doc, r, 0.0);
        let read = fixture::body_read(&doc, revolve.into());
        let (doc, round) = insert(doc, fixture::stood(editor_core::BodyRead::plain(read)));
        let (doc, profile) = insert(doc, Node::Profile(desc(vec![vec![(0., 0.), (1., 0.), (1., 1.), (0., 1.)]])));
        let (doc, block) = insert(doc, Node::Extrude { profile: profile.into(), distance: len(1.), slide: [len(0.), len(0.)] });
        let (s, c) = deg.to_radians().sin_cos();
        // Turned by `twist` about the ball's pole, y: the edge along another meridian.
        let (ts, tc) = (twist as f64).to_radians().sin_cos();
        let turn = |v: [f64; 3]| [tc * v[0] + ts * v[2], v[1], -ts * v[0] + tc * v[2]];
        let (axis, by) = axis_angle([[0., 1., 0.], [s, 0., -c], [-c, 0., -s]].map(turn));
        let Ok(at) = editor_core::rotate_then_translate(axis, by, turn([r, 0., 0.]), band()) else { println!("SEAM {deg} no rotation"); continue };
        let (doc, block) = against(doc, round, block, &at);
        let (x, y): (editor_core::Operand, editor_core::Operand) = if ball_first { (round.into(), block.into()) } else { (block.into(), round.into()) };
        let node = match op {
            "subtract" => Node::Subtract { from: x.into(), tool: y.into() },
            "union" => Node::Union { members: Bodies::spelled(vec![x.into(), y.into()]) },
            _ => Node::Intersect { members: Bodies::spelled(vec![x.into(), y.into()]) },
        };
        let (doc, out) = insert(doc, node);
        let ev = run(&doc);
        for (what, n) in [("ball", round), ("block", block)] { if let Some(e) = failure(&ev, n) { println!("SEAM {deg} {what} fails {e}"); } }
        println!("SEAM {twist}/{deg} {op} ball first {ball_first}: {}", failure(&ev, out).map_or("NAMED".into(), |e| format!("{e}").chars().take(700).collect::<String>()));
    } } }
}
