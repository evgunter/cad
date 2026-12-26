//! **A chart's sups are its cells' own, on drawn charts**: the table
//! [`form_chart_sups`] forms against the one read off
//! [`patch_cells_across_creases`]. The static witnesses are
//! `a_charts_sups_are_its_cells`.

test_utils::gated_to![
    "crates/geom-brep/src/patch_bound.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/spline/",
];

use super::*;
use geom_core::Point3;
use test_utils::fuzz::{self, Rng};

/// A clamped knot vector over `[0, 1]` of degree one to four, with up to
/// two interior knots of any multiplicity up to the degree.
fn draw_knots(g: &mut Rng) -> KnotVector {
    let p = 1 + g.below(4);
    let mut knots = vec![0.0; p + 1];
    for at in 0..g.below(3) {
        let knot = [0.3, 0.7][at] + g.range(-0.1, 0.1);
        knots.extend(vec![knot; 1 + g.below(p)]);
    }
    knots.extend(vec![1.0; p + 1]);
    KnotVector::clamped(knots, p).expect("a clamped vector")
}

/// A drawn chart, a grid with each point moved off its place, at a scale
/// that leaves its norms' squares in range, or takes them past either end
/// of it. Some of its heights are `-0.0`. Its weights are one constant, vary
/// along one axis, or vary along both by a little or by many powers.
fn draw_chart(g: &mut Rng) -> NurbsSurface<f64> {
    let (ku, kv) = (draw_knots(g), draw_knots(g));
    let (nu, nv) = (ku.control_count(), kv.control_count());
    let scale = [1.0, 1e-3, 1e6, 1e-160, 1e150, 1e300][g.below(6)];
    let mode = g.below(8);
    let along: Vec<f64> = (0..nu.max(nv)).map(|_| g.range(0.3, 1.3)).collect();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, &by_u) in along[..nu].iter().enumerate() {
        for (j, &by_v) in along[..nv].iter().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let [x, y] = [i, j].map(|at| at as f64 + g.range(0.0, 0.3));
            let z = if g.below(3) == 0 { -0.0 } else { g.unit() };
            control.push(Point3::new(scale * x, scale * y, scale * z));
            weights.push(match mode {
                0 => 1.0,
                1 => 3.7,
                2 => by_u,
                3 => by_v,
                4 => g.range(0.2, 1.2),
                5 => g.log_uniform(1e-3, 1e3),
                6 => g.log_uniform(1e-30, 1e30),
                _ => 1e-90 * g.range(0.5, 1.5),
            });
        }
    }
    NurbsSurface::new(ku, kv, control, weights).expect("a drawn chart is admitted")
}

/// A cell's extent and sups by their bits, every NaN one.
fn bits(s: &CellSups) -> [u64; 9] {
    let read = [
        s.u.0, s.u.1, s.v.0, s.v.1, s.s_u, s.s_v, s.s_uu, s.s_uv, s.s_vv,
    ];
    read.map(|x| if x.is_nan() { f64::NAN } else { x }.to_bits())
}

/// Red where a sup, a cell's extent, the cells' order or a refusal of one
/// reading is not the other's.
#[test]
fn a_drawn_charts_sups_are_its_cells() {
    let mut g = fuzz::start("a_drawn_charts_sups_are_its_cells");
    for case in 0..fuzz::scaled(12) {
        let chart = draw_chart(&mut g);
        let want = patch_cells_across_creases(&chart).map(|cells| {
            let sups = |c: &PatchCell| {
                let boxes = [c.s_u, c.s_v, c.s_uu, c.s_uv, c.s_vv];
                bits(&CellSups::of((c.u, c.v), boxes))
            };
            cells.iter().map(sups).collect::<Vec<_>>()
        });
        let got = form_chart_sups(&chart.included())
            .map(|sups| sups.iter().map(bits).collect::<Vec<_>>());
        assert!(
            want == got,
            "case {case}: {chart:?}\n{want:?}\n{got:?}\n{}",
            fuzz::replay()
        );
    }
}
