//! **Which line a straight edge is read on asks no other question.** An
//! edge is read along its two planes' direction where that joins its
//! vertices to rounding, and along its chord otherwise, and that pick is off
//! the record (ledger row F63). So a box that cannot show the miss reads a
//! chord where the build at its middle reads the planes, and the two must
//! still record the same decisions.
//!
//! The union of a skew block, one dimension of it boxed, with a small brick
//! through its side. The premise is asserted: over the box some of the
//! block's edges fall back to their chords, and at the middle none does.
//!
//! Red with a reader that asks something of one line and not of the other.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Role;
use geom_core::{Decide, Interval, Point3, Sign, Sym, Tol};
use topo::Body;
use topo::test_support as fx;

type Boxed = Sym<Interval>;

/// The block's profile, height, and the brick's x, y and z spans.
const BLOCK: [(f64, f64); 4] = [(-0.13, 0.05), (1.07, -0.11), (1.16, 0.94), (0.08, 1.12)];
const HEIGHT: f64 = 0.9;
const BRICK: [(f64, f64); 3] = [(0.3, 1.4), (0.31, 0.65), (0.4, 0.7)];

/// What of the block moves: a corner of its profile, or its top.
#[derive(Clone, Copy, Debug)]
enum Moves {
    Corner,
    Top,
}

fn block<T>(moves: Moves, t: T, tol: Tol) -> T::Finished
where
    T: Decide + topo::AtRestPolicy,
{
    let k = T::from_f64;
    let mut body = Body::<T>::new();
    fx::prism_ops(
        &mut body,
        &BLOCK,
        (0.0, HEIGHT),
        |x, y, z| match moves {
            Moves::Corner if (x, y) == BLOCK[2] => Point3::new(k(x) + t, k(y), k(z)),
            Moves::Top if z == HEIGHT => Point3::new(k(x), k(y), k(z) + t),
            _ => Point3::new(k(x), k(y), k(z)),
        },
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut body, tol);
    fx::finished("block", body, tol)
}

/// How many of `body`'s edges their two planes' direction does not join.
fn on_chords<T: Decide>(body: &Body<T>) -> usize {
    let normal = |key| match body.get_surface(key).unwrap() {
        geom::Surface::Plane { frame } => frame.axis(),
        other => panic!("a block's walls are planes: {:?}", other.kind()),
    };
    body.edges()
        .filter(|&(key, _)| {
            let curve = body.edge(key).unwrap().certified().unwrap();
            let geom_brep::EdgeDescription::Intersection { pair, .. } = curve.description() else {
                panic!("a block's edges are its planes' crossings");
            };
            let [a, b] = pair.keys();
            let dir = geom_core::UnitVec3::squared(normal(a).cross(normal(b)));
            let (start, end) = body.edge_vertices(key).unwrap();
            let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            geom_brep::line_along(dir, (at(start), at(end))).is_none()
        })
        .count()
}

type Record = Vec<(geom_core::decision::Predicate, Sign, Role)>;

/// The union's record, what it left open, and the block's edges that are
/// read on their chords.
fn union<T>(moves: Moves, t: T) -> (Record, usize, usize)
where
    T: Decide + geom_core::Bounds + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let a = block(moves, t, tol);
    let mut brick = Body::<T>::new();
    let [xs, ys, zs] = BRICK;
    let sides = [(xs.0, ys.0), (xs.1, ys.0), (xs.1, ys.1), (xs.0, ys.1)];
    let k = T::from_f64;
    fx::prism_ops(
        &mut brick,
        &sides,
        zs,
        |x, y, z| Point3::new(k(x), k(y), k(z)),
        fx::FaceGeometry::Certified,
        tol,
    );
    fx::describe_as_intersections(&mut brick, tol);
    let b = fx::finished("brick", brick, tol);
    let chords = on_chords(&*a);
    let (built, run) = geom_core::k_stats::detached(|| topo::union(&a, &b, tol).map(|_| ()));
    built.unwrap_or_else(|e| panic!("{moves:?}: {e:?}"));
    let recorded = run.recorded();
    let record = recorded
        .verdicts
        .iter()
        .map(|v| (v.predicate, v.sign, v.role))
        .collect();
    (record, recorded.escalations.len(), chords)
}

#[test]
fn a_box_read_on_its_chords_records_as_its_middle_does() {
    for moves in [Moves::Corner, Moves::Top] {
        let (middle, _, on_planes) = union::<f64>(moves, 0.0);
        assert_eq!(
            on_planes, 0,
            "{moves:?}: the middle reads every edge's planes"
        );
        let half = 1e-4;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ((over, open, chords), _) =
            geom_core::sym::with_session_rules(budget, geom_core::SymRules::shipped(), || {
                let t = Boxed::param_over(
                    geom_core::ParamSymbol::new(1),
                    Interval::from_bounds(-half, half),
                    -half,
                    half,
                );
                union::<Boxed>(moves, t)
            });
        assert!(
            chords > 0,
            "{moves:?}: the box reads some edge on its chord"
        );
        assert_eq!(open, 0, "{moves:?}");
        let part = middle.iter().zip(&over).position(|(a, b)| a != b);
        assert!(
            part.is_none() && middle.len() == over.len(),
            "{moves:?}: {} and {}, parting at {part:?}: {:?} against {:?}",
            middle.len(),
            over.len(),
            part.map(|i| middle[i]),
            part.map(|i| over[i])
        );
    }
}
