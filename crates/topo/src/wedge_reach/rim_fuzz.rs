//! **A boundary's crossing count is the parity of its edges' counts**:
//! over random rims (circles, ellipses, circles about the line, segments;
//! each edge used once, twice or three times) and random lines and
//! half-planes, [`RimPieces::crossings`] of the whole rim is the
//! exclusive or of each edge's count taken alone, and no count where any
//! edge has none; and an edge used twice counts nothing, whatever it
//! reads used once. At `f64`, and at `Interval` on a quarter of the
//! draws.

test_utils::gated_to![
    "crates/geom/src/cover.rs",
    "crates/geom/src/cover/",
    "crates/geom/src/curves.rs",
    "crates/geom/src/curves/",
    "crates/geom-brep/src/extent.rs",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/real.rs",
    "crates/topo/src/validate.rs",
];

use core::f64::consts::{PI, TAU};

use super::*;
use geom_core::{Interval, Real, Size, UnitVec3};
use test_utils::fuzz::{self, Rng};

/// One to four edges, each a circle, an ellipse, a circle about the
/// `z` axis or a segment, over a random span, used one to three times.
fn rim(r: &mut Rng) -> Vec<Used<f64>> {
    let n = 1 + r.below(4);
    (0..n)
        .filter_map(|_| {
            let p = Point3::new(r.range(-2.0, 2.0), r.range(-2.0, 2.0), r.range(-2.0, 2.0));
            let axis = if r.unit() < 0.5 {
                Vec3::new(0.0, 0.0, 1.0)
            } else {
                Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(0.2, 1.0))
            };
            let u = axis.cross(Vec3::new(0.3, -0.8, 0.1));
            let span = match r.below(5) {
                0 => (0.0, TAU),
                1 => (r.range(4.0, 6.0), r.range(6.5, 9.0)),
                2 => (r.range(-2.0, -0.1), r.range(0.1, 2.0)),
                3 => (r.range(1.0, 3.0), r.range(0.0, 1.0)),
                _ => (0.0, PI),
            };
            let uses = 1 + r.below(3);
            let size = |r: &mut Rng| Size::new(r.range(0.3, 3.0)).ok();
            let curve = match r.below(4) {
                0 => Curve3::circle(p, axis, size(r)?, u),
                1 => Curve3::ellipse(p, axis, size(r)?, size(r)?, u).ok()?,
                2 => Curve3::circle(
                    Point3::new(0.0, 0.0, r.range(-1.0, 1.0)),
                    Vec3::new(0.0, 0.0, 1.0),
                    size(r)?,
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                _ => {
                    let (dir, _) = UnitVec3::chord(Vec3::new(
                        r.range(-1.0, 1.0),
                        r.range(-1.0, 1.0),
                        r.range(-1.0, 1.0),
                    ));
                    return Some((Curve3::line(p, dir), (0.0, r.range(0.5, 4.0)), uses));
                }
            };
            Some((curve, span, uses))
        })
        .collect()
}

/// The exclusive or of each edge's count taken alone, `None` where any
/// edge reads none.
fn composed<T: Decide>(edges: &[Used<T>], line: &geom::Line<T>, off: Vec3<T>) -> Option<bool> {
    edges.iter().try_fold(false, |odd, edge| {
        Some(odd ^ RimPieces::of(core::slice::from_ref(edge)).crossings(line, off)?)
    })
}

#[test]
fn a_rims_crossing_count_is_the_parity_of_its_edges_counts() {
    let mut r = fuzz::start("wedge_reach_rim_parity");
    let trials = fuzz::scaled(120);
    let (mut odd, mut even, mut none, mut twice) = (0usize, 0usize, 0usize, 0usize);
    for trial in 0..trials {
        let edges = rim(&mut r);
        let (dir, origin) = if trial % 3 == 0 {
            (Vec3::new(0.0, 0.0, 1.0), Point3::new(0.0, 0.0, 0.0))
        } else {
            (
                Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(0.1, 1.0)),
                Point3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)),
            )
        };
        let line = geom::Line {
            origin,
            dir: UnitVec3::chord(dir).0,
        };
        let offs = [
            world_off::<f64>(),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)),
        ];
        for off in offs {
            let whole = RimPieces::of(&edges).crossings(&line, off);
            assert_eq!(
                whole,
                composed(&edges, &line, off),
                "f64 trial {trial}: the rim's count against its edges' parity, \
                 {edges:?} across {line:?} toward {off:?}; {}",
                fuzz::replay()
            );
            match whole {
                Some(true) => odd += 1,
                Some(false) => even += 1,
                None => none += 1,
            }
            for (carrier, span, _) in &edges {
                let doubled = [(carrier.clone(), *span, 2)];
                assert_eq!(
                    RimPieces::of(&doubled).crossings(&line, off),
                    Some(false),
                    "f64 trial {trial}: an edge used twice counts nothing, {carrier:?} over \
                     {span:?} across {line:?} toward {off:?}; {}",
                    fuzz::replay()
                );
                twice += 1;
            }
        }
        if trial % 4 == 0 {
            let lift = Interval::from_f64;
            let edges: Vec<Used<Interval>> = edges
                .iter()
                .map(|(c, (a, b), u)| {
                    (
                        c.map_scalar(geom_core::lift::Stated(lift)),
                        (lift(*a), lift(*b)),
                        *u,
                    )
                })
                .collect();
            let line = geom::Line {
                origin: origin.map(lift),
                dir: UnitVec3::chord(dir.map(lift)).0,
            };
            let off = world_off::<Interval>();
            assert_eq!(
                RimPieces::of(&edges).crossings(&line, off),
                composed(&edges, &line, off),
                "Interval trial {trial}: the rim's count against its edges' parity, \
                 {edges:?}; {}",
                fuzz::replay()
            );
        }
    }
    println!("[fuzz] f64 counts: odd {odd}, even {even}, none {none}; edges asked twice {twice}");
}
