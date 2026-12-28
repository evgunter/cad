//! **What a split's vertex is recorded by** ([`super::StandsOn`]): a vertex
//! minted where an edge passes through a face takes no margin there, and
//! one minted where the edge touches the face, or lands on its boundary,
//! takes one.
//!
//! The piece past a split is read against the same face again wherever the
//! edge can meet it twice: a curved edge on a plane, and any edge on a
//! curved face. That piece starts at the minted vertex, so each row here is
//! an edge kind against a face kind, read at the sweep. `A`'s direction
//! runs alone, and a row lists each point the sweep put a vertex of `A` on
//! `B` at, with whether a margin decided it there. The points are closed
//! forms, never the kernel's evaluator.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::curved_lane_spline_rows::spline_sheet;
use crate::Body;
use crate::boolean::{BooleanError, Cell, GluedPairs, Operand};
use crate::test_support_fixtures::{
    CylFrame, bezier_arc_sheet, brick, cone_cap, cyl_wall_sheet, domed_cube, mapped_cube, prism_z,
    seamless_drum, sphere_cap,
};
use geom_core::{Point3, Tol, Vec3};

/// A point, and whether a margin decided `A`'s vertex there on `B`.
type Landing = ([f64; 3], bool);

/// [`swept`] of a pair the sweep reads.
fn landings(a: &Body<f64>, b: &Body<f64>) -> Vec<Landing> {
    swept(a, b).unwrap_or_else(|e| panic!("the sweep reads the pair: {e:?}"))
}

/// Every identity `A`'s direction of the sweep placed a vertex of `a` by.
fn swept(a: &Body<f64>, b: &Body<f64>) -> Result<Vec<Landing>, BooleanError> {
    let (mut x, mut y) = (a.clone(), b.clone());
    let mut acc = super::ContactAcc::default();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(a)),
        &mut y,
        Operand::A,
        &GluedPairs::default(),
        &mut acc,
        geom_core::Band::linear(Tol::witness()).unwrap(),
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        Tol::witness(),
    )?;
    let (_, rows) = acc.finish()?;
    let landed = rows
        .iter()
        .map(|row| {
            let (Operand::A, Cell::Vertex(w)) = row.cells[0] else {
                panic!("the sweep places a vertex of A: {row:?}");
            };
            let p = x.resolve_vertex_point(w, crate::live::Proven);
            ([p.x, p.y, p.z], row.margin.is_some())
        })
        .collect();
    Ok(landed)
}

/// `got` is `want`, in any order, each point within `1e-9`.
fn assert_landings(what: &str, got: &[Landing], want: &[Landing]) {
    let same = |a: &Landing, b: &Landing| {
        a.1 == b.1 && a.0.iter().zip(b.0).all(|(a, b)| (a - b).abs() < 1e-9)
    };
    assert!(
        got.len() == want.len() && want.iter().all(|w| got.iter().any(|g| same(g, w))),
        "{what}:\n  got  {got:?}\n  want {want:?}"
    );
}

/// The unit drum about `z` over heights `[0, 1]`.
fn drum() -> Body<f64> {
    seamless_drum(1.0, 1.0, Tol::witness())
}

/// Two arcs of the unit circle about `(1, 0)`, at heights `zs`, each the
/// side toward the origin.
fn arcs(zs: (f64, f64)) -> Body<f64> {
    let mut b = Body::new();
    let frame = CylFrame {
        origin: Point3::new(1.0, 0.0, 0.0),
        ..CylFrame::canonical(1.0)
    };
    cyl_wall_sheet(&mut b, frame, (1.8, 4.5), zs, Tol::witness());
    b
}

/// `points` at each of the heights `zs`, no margin deciding any.
fn crossings(points: &[(f64, f64)], zs: (f64, f64)) -> Vec<Landing> {
    points
        .iter()
        .flat_map(|&(x, y)| [zs.0, zs.1].map(|z| ([x, y, z], false)))
        .collect()
}

/// **A crossing of a plane takes no margin**, though a curved edge's piece
/// past it is read against the plane again, and the edge's other crossing
/// is still found. Red where the piece's end is decided against the face
/// that minted it (its value there is the split's rounding, which reads
/// zero), and red where the other crossing is not looked for.
#[test]
fn a_crossing_of_a_plane_takes_no_margin() {
    let tol = Tol::witness();
    let half = 0.5f64;

    let side = brick((0.6, 2.0), (-2.0, 2.0), (-1.0, 2.0), tol);
    assert_landings(
        "a circle through a plane, twice",
        &landings(&drum(), &side),
        &crossings(&[(0.6, 0.8), (0.6, -0.8)], (0.0, 1.0)),
    );

    let (sheet, _) = bezier_arc_sheet(1.0, 1.0, tol);
    let lid = brick((-1.0, 3.0), (0.5, 3.0), (-1.0, 1.0), tol);
    assert_landings(
        "a spline through a plane, twice",
        &landings(&sheet, &lid),
        &[1.0 - half.sqrt(), 1.0 + half.sqrt()].map(|x| ([x, 0.5, 0.0], false)),
    );
}

/// **A crossing of a cylinder takes no margin**, a straight edge's
/// included: every edge's piece is read against a curved face again. Red
/// as [`a_crossing_of_a_plane_takes_no_margin`] is.
#[test]
fn a_crossing_of_a_cylinder_takes_no_margin() {
    let tol = Tol::witness();
    let bar = |z| brick((0.0, 2.0), (-0.6, 0.6), z, tol);
    assert_landings(
        "a line through a cylinder",
        &landings(&bar((0.25, 0.75)), &drum()),
        &crossings(&[(0.8, 0.6), (0.8, -0.6)], (0.25, 0.75)),
    );
    let through = brick((-2.0, 2.0), (-0.6, 0.6), (0.25, 0.75), tol);
    assert_landings(
        "a line through a cylinder, twice",
        &landings(&through, &drum()),
        &crossings(
            &[(0.8, 0.6), (0.8, -0.6), (-0.8, 0.6), (-0.8, -0.6)],
            (0.25, 0.75),
        ),
    );
    let y = 0.75f64.sqrt();
    assert_landings(
        "a circle through a cylinder, twice",
        &landings(&arcs((0.25, 0.75)), &drum()),
        &crossings(&[(0.5, y), (0.5, -y)], (0.25, 0.75)),
    );
    // `(4t − 2, 2t(1 − t))` on the unit circle, at `s = t − ½`:
    // `4s⁴ + 14s² = ¾`; the chord back runs along `y = 0`.
    let (arch, _, _) = spline_sheet(
        [
            Point3::new(-2.0, 0.0, 0.5),
            Point3::new(0.0, 1.0, 0.5),
            Point3::new(2.0, 0.0, 0.5),
        ],
        [1.0; 3],
        -Vec3::unit_z(),
    );
    let ss = (208f64.sqrt() - 14.0) / 8.0;
    let (x, y) = (4.0 * ss.sqrt(), 0.5 - 2.0 * ss);
    assert_landings(
        "a spline and its chord through a cylinder, twice each",
        &landings(&arch, &drum()),
        &[[x, y], [-x, y], [1.0, 0.0], [-1.0, 0.0]].map(|[x, y]| ([x, y, 0.5], false)),
    );
}

/// **A crossing of a sphere or a cone takes no margin.** Red as
/// [`a_crossing_of_a_plane_takes_no_margin`] is.
#[test]
fn a_crossing_of_a_sphere_or_a_cone_takes_no_margin() {
    let tol = Tol::witness();
    let (ball, _) = sphere_cap(0.5, tol);
    let zs = (-0.25, 0.25);
    assert_landings(
        "a line through a sphere",
        &landings(&brick((0.0, 2.0), (-0.6, 0.6), zs, tol), &ball),
        &crossings(
            &[0.6, -0.6].map(|y| ((1.0 - 0.36 - 0.0625f64).sqrt(), y)),
            zs,
        ),
    );
    let rr = 1.0 - 0.0625f64;
    let y = (rr - 0.25 * rr * rr).sqrt();
    assert_landings(
        "a circle through a sphere, twice",
        &landings(&arcs(zs), &ball),
        &crossings(&[(0.5 * rr, y), (0.5 * rr, -y)], zs),
    );

    let (cone, _) = cone_cap(core::f64::consts::FRAC_PI_4, 1.0, tol);
    let cut = brick((0.0, 2.0), (-0.3, 0.3), (0.5, 0.75), tol);
    let at = |z: f64| [0.3, -0.3].map(|y| ([(z * z - 0.09).sqrt(), y, z], false));
    assert_landings(
        "a line through a cone",
        &landings(&cut, &cone),
        &[at(0.5), at(0.75)].concat(),
    );
    let at = |z: f64| {
        let x = 0.5 * z * z;
        let y = (z * z - x * x).sqrt();
        [([x, y, z], false), ([x, -y, z], false)]
    };
    assert_landings(
        "a circle through a cone, twice",
        &landings(&arcs((0.5, 0.75)), &cone),
        &[at(0.5), at(0.75)].concat(),
    );
}

/// **A crossing of a spline face takes no margin.** The dome stands
/// `0.4·b(x)·b(y)` over the cube's top, `b(u) = 2u(1 − u)`. Red where the
/// piece's end is decided against the dome by its foot's distance.
#[test]
fn a_crossing_of_a_spline_face_takes_no_margin() {
    let tol = Tol::witness();
    let (dome, _) = domed_cube();
    let post = brick((0.4, 0.6), (0.4, 0.6), (0.5, 2.0), tol);
    let z = 1.0 + 0.4 * (2.0f64 * 0.4 * 0.6).powi(2);
    assert_landings(
        "a line through a spline face",
        &landings(&post, &dome),
        &[[0.4, 0.4], [0.4, 0.6], [0.6, 0.4], [0.6, 0.6]].map(|[x, y]| ([x, y, z], false)),
    );
}

/// **What does coincide takes its margin**, beside a crossing that takes
/// none: a plane the rim is tangent to, a plane through the rim's own
/// vertex, and a tool's edge standing on the rim. Red where a split's
/// vertex is never decided, or the touch is taken for a crossing.
#[test]
fn a_touch_and_a_boundary_landing_take_their_margin() {
    let tol = Tol::witness();
    let h = 0.5f64.sqrt();
    // The plane tangent to the rim at `(0.6, 0.8, 1)`, falling outward at
    // 45°, under a box standing on it.
    let tangent = mapped_cube::<f64>(
        |a, b, c| {
            let (a, b) = (2.0 * a - 1.0, 2.0 * b - 1.0);
            let out = 1.0 + h * (a + c);
            Point3::new(0.6 * out - 0.8 * b, 0.8 * out + 0.6 * b, 1.0 + h * (c - a))
        },
        tol,
    );
    assert_landings(
        "a plane touching the rim",
        &landings(&drum(), &tangent),
        &[([0.6, 0.8, 1.0], true)],
    );

    let corner = prism_z::<f64>(&[(2.0, -1.0), (2.0, 2.0), (-1.0, 2.0)], -1.0, 2.0, tol).body;
    assert_landings(
        "a plane through the rims' vertices",
        &landings(&drum(), &corner),
        &[
            ([1.0, 0.0, 0.0], true),
            ([1.0, 0.0, 1.0], true),
            ([0.0, 1.0, 0.0], false),
            ([0.0, 1.0, 1.0], false),
        ],
    );

    let post = brick((0.6, 2.0), (-2.0, 0.8), (-1.0, 2.0), tol);
    assert_landings(
        "a tool's edge standing on the rims",
        &landings(&drum(), &post),
        &[
            ([0.6, 0.8, 0.0], true),
            ([0.6, 0.8, 1.0], true),
            ([0.6, -0.8, 0.0], false),
            ([0.6, -0.8, 1.0], false),
        ],
    );
}

/// **A later reading of a minted vertex gives a touch its margin, and a
/// crossing none**, whichever lane reads it: both record through
/// [`super::pend`]. A touch that nothing reads again is refused, since its
/// coincidence would go unsaid. Red where `pend` gives a crossing's row a
/// margin, or keeps a touch's from it, and red where `finish` lets a touch
/// go without one.
#[test]
fn a_later_reading_decides_a_touch_and_never_a_crossing() {
    let b = drum();
    let (vertex, _) = b.vertices().next().unwrap();
    let (face, _) = b.faces().next().unwrap();
    let zero = geom_core::MarginDiag::value(0.0);
    let margins = |inside, reads: usize| {
        let mut acc = super::ContactAcc::default();
        super::push_minted_in(&mut acc, Operand::A, vertex, face, inside);
        for _ in 0..reads {
            super::push_vf(&mut acc, Operand::A, vertex, face, Some(zero));
        }
        let (_, rows) = acc.finish()?;
        Ok::<_, BooleanError>(rows.iter().map(|row| row.margin).collect::<Vec<_>>())
    };
    for reads in 0..3 {
        assert_eq!(margins(super::MintedBy::Crossing, reads).unwrap(), [None]);
    }
    for reads in 1..3 {
        assert_eq!(
            margins(super::MintedBy::Touch, reads).unwrap(),
            [Some(zero)]
        );
    }
    let unread = margins(super::MintedBy::Touch, 0);
    assert!(
        matches!(unread, Err(BooleanError::ClassificationInvariant { .. })),
        "a touch nothing read: {unread:?}"
    );
}

/// The dips [`a_dip_within_the_band_is_never_two_crossings`] reads: half
/// the band's zero, and ten times its escalation.
fn dips() -> [f64; 2] {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    [0.5 * band.zero(), 10.0 * band.escalate()]
}

/// **An edge that dips through a face by less than the band is never two
/// crossings**, though its two roots stand far more than the band apart:
/// each lane reads how deep the edge goes, and not the roots' chord. Such a
/// dip is one coincidence, so a circle's is one touch, by a margin, and a
/// lane with no arm for a touch refuses. Ten escalations deep it is two
/// crossings, and nothing coincides. Red where two roots stand for a dip the
/// band reads zero, and red where a crossing past it takes a margin.
#[test]
fn a_dip_within_the_band_is_never_two_crossings() {
    let tol = Tol::witness();
    let h = 0.5f64.sqrt();
    // The tilted plane of `a_touch_and_a_boundary_landing_take_their_margin`,
    // moved in along its normal by `dip`.
    let tilted = |dip: f64| {
        let map = |a: f64, b: f64, c: f64| {
            let (a, b) = (2.0 * a - 1.0, 2.0 * b - 1.0);
            let out = 1.0 + h * (a + c - dip);
            let z = 1.0 + h * (c - a - dip);
            Point3::new(0.6 * out - 0.8 * b, 0.8 * out + 0.6 * b, z)
        };
        swept(&drum(), &mapped_cube::<f64>(map, tol))
    };
    let rod = |dip: f64| {
        let rod = brick((1.0 - dip, 3.0), (-3.0, 3.0), (0.25, 0.75), tol);
        swept(&rod, &drum())
    };
    // The arc is `y = x(2 − x)`, its top at `(1, 1)`.
    let lid = |dip: f64| {
        let (sheet, _) = bezier_arc_sheet(1.0, 1.0, tol);
        let lid = brick((-1.0, 3.0), (1.0 - dip, 3.0), (-1.0, 1.0), tol);
        swept(&sheet, &lid)
    };
    let [within, past] = dips();

    assert_landings(
        "a circle within the band of a plane",
        &tilted(within).unwrap(),
        &[([0.6, 0.8, 1.0], true)],
    );
    let on_wall = rod(within);
    assert!(
        matches!(on_wall, Err(BooleanError::CurvedPierceUnsupported { .. })),
        "a line within the band of a cylinder: {on_wall:?}"
    );
    let on_lid = lid(within);
    assert!(
        matches!(on_lid, Err(BooleanError::Escalated { .. })),
        "a spline within the band of a plane: {on_lid:?}"
    );

    let (c, y) = (1.0 - past / h, 1.0 - past);
    let s = (1.0 - c * c).sqrt();
    assert_landings(
        "a circle dipping through a plane",
        &tilted(past).unwrap(),
        &[s, -s].map(|s| ([0.6 * c - 0.8 * s, 0.8 * c + 0.6 * s, 1.0], false)),
    );
    let half = (1.0 - y * y).sqrt();
    assert_landings(
        "a line dipping through a cylinder",
        &rod(past).unwrap(),
        &crossings(&[(y, half), (y, -half)], (0.25, 0.75)),
    );
    // A searched root this shallow is placed to the band off the plane, not
    // along it.
    let on_lid = lid(past).unwrap();
    let placed = |side: f64| {
        on_lid.iter().any(|&([x, at, _], decided)| {
            (x - 1.0) * side > 0.0 && (at - y).abs() < within && !decided
        })
    };
    assert!(
        on_lid.len() == 2 && placed(1.0) && placed(-1.0),
        "a spline dipping through a plane: {on_lid:?}"
    );
}

/// [`a_dip_within_the_band_is_never_two_crossings`], for a line through the
/// top of the dome of [`a_crossing_of_a_spline_face_takes_no_margin`]:
/// `z = 1.1 − (x − ½)²·⅖` along `y = ½`.
#[test]
fn a_dip_within_the_band_of_a_spline_face_is_never_two_crossings() {
    let tol = Tol::witness();
    let post = |dip: f64| {
        let post = brick((-1.0, 2.0), (-1.0, 0.5), (1.1 - dip, 3.0), tol);
        swept(&post, &domed_cube().0)
    };
    // The box walk isolates two roots this near a touch only well past the
    // band.
    let ([within, _], past) = (dips(), 1e-4_f64);
    let on_dome = post(within);
    assert!(
        matches!(on_dome, Err(BooleanError::SplineCrossingUnsettled { .. })),
        "a line within the band of a spline face: {on_dome:?}"
    );
    let half = (2.5 * past).sqrt();
    assert_landings(
        "a line dipping through a spline face",
        &post(past).unwrap(),
        &[half, -half].map(|s| ([0.5 + s, 0.5, 1.1 - past], false)),
    );
}
