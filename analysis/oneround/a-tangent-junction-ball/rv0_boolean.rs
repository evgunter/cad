//! Item 0 probe (scratch, never committed): the unit ball (revolved about
//! y, poles at (0, ±1, 0)) less two bricks whose near faces are planes
//! through one line tangent to the ball at P = (1, 0, 0) along y, so the
//! circles they cut touch at P; and controls with the second plane moved
//! off the tangent line. Each op's outcome, then the result's tier 3,
//! mass properties and tessellation.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::blocks::{failure, run};
use crate::emit_sphere_cut_in_cap::{ball, brick_toward, world_in_brick};
use crate::fixture::{against, insert};
use editor_core::{Node, ProfileDoc};
use geom_core::Tol;

fn case(b1: f64, b2: f64, shift: f64) -> String {
    let doc = ProfileDoc::empty_derived("rv0", Tol::witness());
    let (doc, b) = ball(doc, 1.0, 0.0);
    let n1 = [b1.cos(), 0.0, b1.sin()];
    let n2 = [b2.cos(), 0.0, -b2.sin()];
    let (doc, k1, st1) = brick_toward(doc, n1, b1.cos(), 1.3, 1.0);
    let (doc, k2, st2) = brick_toward(doc, n2, b2.cos() + shift, 1.3, 1.0);
    let (doc, b_in1) = world_in_brick(doc, k1, &st1, editor_core::Operand::output(b, 0));
    let (doc, cut1) = insert(
        doc,
        Node::Subtract {
            from: b_in1.into(),
            tool: k1.into(),
        },
    );
    // cut1 stands in brick 1's coordinates; place it in brick 2's.
    let at = editor_core::Frame::from_affine(st2.affine().inverse()).compose(&st1);
    let (doc, cut1_in2) = against(doc, k2, editor_core::Operand::output(cut1, 0), &at);
    let (doc, out) = insert(
        doc,
        Node::Subtract {
            from: cut1_in2.into(),
            tool: k2.into(),
        },
    );
    let ev = run(&doc);
    if let Some(e) = failure(&ev, cut1) {
        return format!("first cut refuses: {}", format!("{e}").replace('\n', " "));
    }
    if let Some(e) = failure(&ev, out) {
        return format!(
            "REFUSES: {}",
            format!("{e}")
                .replace('\n', " ")
                .chars()
                .take(400)
                .collect::<String>()
        );
    }
    let framed = ev.value(out).unwrap().payload.output_body(0).unwrap();
    let tol = Tol::witness();
    let body = framed.body();
    let tier3 = match topo::validate_geometric(body, tol) {
        Ok(()) => "tier3 ok".to_string(),
        Err(e) => format!(
            "tier3 refuses: {}",
            format!("{e:?}").chars().take(200).collect::<String>()
        ),
    };
    let fin = match framed.holding().finished(tol) {
        Ok(f) => f,
        Err(e) => return format!("builds; {tier3}; not finished: {e:?}"),
    };
    let mp = match topo::mass_properties(&*fin, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => format!("volume {:.9}", m.enclosure.volume),
        Err(e) => format!(
            "props refuses: {}",
            e.render(geom_brep::recourse::Reading::AtRest)
                .replace('\n', " ")
                .chars()
                .take(200)
                .collect::<String>()
        ),
    };
    let mesh = match mesh::tessellate(&fin, 0.01, tol) {
        Ok(m) => format!(
            "mesh ok ({} tris)",
            m.patches.iter().map(|p| p.triangles.len()).sum::<usize>()
        ),
        Err(e) => format!(
            "mesh refuses: {}",
            format!("{e:?}").chars().take(200).collect::<String>()
        ),
    };
    format!("builds; {tier3}; {mp}; {mesh}")
}

#[test]
fn rv0_tangent_flats() {
    for (b1, b2) in [(0.5, 0.5), (0.3, 0.9), (0.8, 0.2)] {
        for shift in [0.0, 1e-3, -1e-3] {
            println!("RV0 b{b1},{b2} shift {shift:e}\t{}", case(b1, b2, shift));
        }
    }
}
