//! **A split keeps the lines its edges hold over a parameter box**, and
//! certifies the boxes it certifies with every line redrawn between its
//! vertices (`geom_brep::edge_line`, `geom::Curve3::gap_at`).

#![allow(clippy::unwrap_used)]

use geom_core::{Interval, Point3, Real, Tol, Vec3};
use topo::Body;

type Boxed = geom_core::Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

/// A prism a metre high over four corners, the `i`th at `corner(i, t)`, `t`
/// the one parameter of a box `half` wide about zero, split by the plane
/// through `at` square to `normal`: the refusal, if any.
fn split_over(
    half: f64,
    corner: impl Fn(usize, Boxed) -> (Boxed, Boxed),
    (at, normal): (Point3<Boxed>, Vec3<Boxed>),
) -> Option<String> {
    use topo::test_support as fixtures;
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let rules = geom_core::SymRules::shipped();
    let (out, _) = geom_core::sym::with_session_rules(budget, rules, || {
        let t = Boxed::param_over(
            geom_core::ParamSymbol::new(0xe7),
            Interval::from_bounds(-half, half),
            -half,
            half,
        );
        let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
        let mut body = Body::<Boxed>::new();
        fixtures::prism_ops(
            &mut body,
            &square,
            (0.0, 1.0),
            |x, y, z| {
                let i = square.iter().position(|&c| c == (x, y)).unwrap();
                let (x, y) = corner(i, t);
                Point3::new(x, y, Boxed::from_f64(z))
            },
            fixtures::FaceGeometry::Certified,
            tol(),
        );
        fixtures::describe_as_intersections(&mut body, tol());
        let body = fixtures::finished("the prism", body, tol());
        let plane = fixtures::split_plane(at, normal, tol());
        topo::split(&body, &plane, tol())
            .err()
            .map(|e| format!("{e:?}"))
    });
    out
}

/// The unit square's corner `i`, the third drawn out to `1.25 + t` along x.
fn third_corner_moves(i: usize, t: Boxed) -> (Boxed, Boxed) {
    let k = Boxed::from_f64;
    [
        (k(0.0), k(0.0)),
        (k(1.0), k(0.0)),
        (k(1.25) + t, k(1.0)),
        (k(0.0), k(1.0)),
    ][i]
}

/// **A prism one of whose corners is a parameter splits over the box**
/// that its chords split over: the corner `± 1e-3`, cut level at
/// mid-height. Two walls turn with it, and the edges on them hold lines
/// whose directions are a box wide. Red where an edge's end is read as
/// the line's point there against the vertex: the end of a line just kept
/// is then undecided.
#[test]
fn a_prism_with_a_corner_in_a_box_splits_over_it() {
    let k = Boxed::from_f64;
    let cut = (
        Point3::new(k(0.0), k(0.0), k(0.5)),
        Vec3::new(k(0.0), k(0.0), k(1.0)),
    );
    assert_eq!(split_over(1e-3, third_corner_moves, cut), None);
}

/// **So does one whose coordinates fill the mantissa**, its cut leaned: the
/// corner `± 1e-4`. There the algebra does not show that a
/// kept direction is unit, so the line's far end is not shown to be its
/// vertex. Red where the cut plane's height there is read at that point,
/// and not as the line's start and its rise along the plane's normal.
#[test]
fn so_does_one_whose_coordinates_fill_the_mantissa() {
    let k = Boxed::from_f64;
    let corner = |i: usize, t: Boxed| {
        [
            (k(0.0123), k(0.0345)),
            (k(1.0712), k(0.0291)),
            (k(1.2512) + t, k(1.0333)),
            (k(0.1312), k(0.9712)),
        ][i]
    };
    let cut = (
        Point3::new(k(0.45), k(0.0), k(0.8)),
        Vec3::new(k(0.3).sin(), k(0.1), k(0.3).cos()),
    );
    assert_eq!(split_over(1e-4, corner, cut), None);
}
