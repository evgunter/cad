//! **A loft wall against itself at its collapsed side** touches through
//! the vertex the side is, never crosses there. A pinned corner's wall
//! and a lune's are spline faces whose chart holds a whole side at one
//! point, the vertex tier 3 places on the chart's singular set, with no
//! null edge in the loop there. Two cells of the wall that both reach
//! the side hold that one point of M at two chart points, so the pair
//! touches, and the question reads it by a certificate at the side (the
//! blow-up `S − x = t·D`: a plane through the side's point parts cells
//! apart along it, and the blown-up chart is one-to-one over cells that
//! meet), not by the distance test, whose verifier would read the two
//! chart points as two points at distance zero, a crossing. So each body
//! is embedded.
//!
//! The last body puts such a wall beside another face: a lune over a slab,
//! whose curved wall meets the slab's flat one at the lune's two tips alone.
//!
//! Each body in the program's five poses, at `f64` and `Interval`; the
//! lune at `Interval` is refused at the loft door, its arc's rational
//! weight an enclosure wider than a point (`CarrierWeightNotAPoint`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{
    Affine3, Bounds, CertifiedBounds, Decide, Interval, Point2, Point3, Real, Tol, Vec3,
};
use sweep::test_support::{pinned_square, rigid_places, turn_about};
use topo::Body;
use topo::LeafBody as _;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

/// The scalars the rows run at.
trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + Real
    + geom_core::Certifies
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + Real
        + geom_core::Certifies
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>,
> Scalar for T
{
}

/// The document door's pair budget.
const BUDGET: usize = 65_536;

fn tol() -> Tol {
    Tol::witness()
}

/// The pinned square lofted to its image turned half a radian about the
/// diagonal through its corner (−1, −1): that corner is pinned.
fn pinned_corner<T: Scalar>() -> Body<T> {
    let ms = [
        Affine3::identity(),
        turn_about([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0], 0.5),
    ];
    loft::<T>(&pinned_square(), &ms).unwrap_or_else(|e| panic!("the loft builds: {e}"))
}

/// A segment of a disc on the chord from (−1, 0) to (1, 0), its arc a
/// quarter turn, lofted to its image turned 0.8 about the chord: one
/// wall, collapsed at both ends of its `u`.
fn lune<T: Scalar>() -> Result<Body<T>, sweep::LoftError> {
    let section = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
    ])];
    let ms = [
        Affine3::identity(),
        turn_about([0.0; 3], [1.0, 0.0, 0.0], 0.8),
    ];
    loft::<T>(&section, &ms)
}

fn loft<T: Scalar>(
    section: &sweep::Section,
    ms: &[Affine3<f64>],
) -> Result<Body<T>, sweep::LoftError> {
    let sections = sweep::test_support::lift_sections::<T>(&vec![section.clone(); ms.len()]);
    let places = sweep::test_support::lift_places::<T>(&rigid_places(ms, tol()), tol());
    sweep::loft_body::<T>(&sections, &places, 1, tol()).map(|l| l.body.into_body())
}

/// `b` moved rigidly by `m`, stated at `f64`.
fn moved<T: Scalar>(b: &Body<T>, m: &Affine3<f64>) -> Body<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
    topo::transform_rigid(b, &rigid).unwrap()
}

/// `body` in the program's five poses, a mirror image's rows completed.
fn poses<T: Scalar>(body: &Body<T>) -> Vec<(&'static str, Body<T>)> {
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let across = topo::Reflection::across(
        Point3::new(0.1, -0.2, 0.4).map(T::from_f64),
        Vec3::new(1.0, 2.0, 3.0).map(T::from_f64),
        tol(),
    )
    .unwrap();
    vec![
        ("as built", body.clone()),
        ("turned about a generic axis", moved(body, &turn)),
        (
            "a hundred units out",
            moved(body, &Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        (
            "on non-dyadic coordinates",
            moved(body, &Affine3::translation(Vec3::new(0.1, 0.2, 0.3))),
        ),
        (
            "mirrored across a generic plane",
            topo::test_support::completed(topo::mirror_body(body, &across, tol()).unwrap(), tol())
                .expect("the mirror image's rows complete"),
        ),
    ]
}

/// The door's verdict on every face of `body`.
fn verdict<T: Scalar>(what: &str, body: &Body<T>) -> Embedding {
    let of = topo::geometric(body, tol())
        .unwrap_or_else(|findings| panic!("{what}: tier 3 passes it: {findings:?}"));
    topo::clearance::embedded(
        &of,
        body.faces().map(|(k, _)| k).collect(),
        geom_core::Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
        },
    )
    .verdict
}

/// The vertices of `body` at the points `at`, read within the band.
fn vertices_at<T: Scalar>(body: &Body<T>, at: &[Point3<f64>]) -> Vec<topo::VertexKey> {
    body.vertex_points()
        .filter(|&(_, p)| {
            let p = p.map(|c| 0.5 * (c.lo() + c.hi()));
            at.iter().any(|q| (p - *q).norm() < 1e-9)
        })
        .map(|(v, _)| v)
        .collect()
}

/// Every pose of `body` named in `only` (every pose where it is empty)
/// is embedded, each pose asked and every one that is not named in the
/// one failure. `body` holds a vertex at each of `collapse`'s points as
/// built, so the row reads a collapsed side.
fn embedded_at_its_side<T: Scalar>(
    shape: &str,
    body: &Body<T>,
    collapse: &[Point3<f64>],
    only: &[&str],
) {
    assert_eq!(
        vertices_at(body, collapse).len(),
        collapse.len(),
        "{shape}: the loft holds its collapse vertices"
    );
    let mut asked = 0;
    let not: Vec<String> = poses(body)
        .into_iter()
        .filter(|(pose, _)| only.is_empty() || only.contains(pose))
        .filter_map(|(pose, posed)| {
            asked += 1;
            let what = format!("{shape}, {pose}");
            match verdict(&what, &posed) {
                Embedding::Embedded => None,
                got => Some(format!("{what}: {got:?}")),
            }
        })
        .collect();
    assert_eq!(
        asked,
        if only.is_empty() { 5 } else { only.len() },
        "{shape}: every pose named is one of the five"
    );
    assert!(
        not.is_empty(),
        "a wall against itself at its collapsed side is embedded, in every pose:\n{}",
        not.join("\n")
    );
}

#[test]
fn a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_f64() {
    embedded_at_its_side(
        "a pinned corner",
        &pinned_corner::<f64>(),
        &[Point3::new(-1.0, -1.0, 0.0)],
        &[],
    );
}

/// The two poses where the pinned corner at `Interval` is embedded.
#[test]
fn a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out() {
    embedded_at_its_side(
        "a pinned corner",
        &pinned_corner::<Interval>(),
        &[Point3::new(-1.0, -1.0, 0.0)],
        &["as built", "a hundred units out"],
    );
}

/// Pinned red at every ε, in each of the other three poses: the pinned
/// corner's two walls at the pole refuse `Uncertified` on the departure
/// arm (`work/embedsmooth/the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it.md`).
#[test]
fn a_pinned_corners_wall_is_embedded_at_its_collapsed_side_at_interval() {
    let refused = "Refused(Uncertified { a: FaceKey(3v1), b: FaceKey(6v1), \
                   shared: Vertex(VertexKey(1v1)), arm: Departure })";
    let says: Vec<String> = [
        "turned about a generic axis",
        "on non-dyadic coordinates",
        "mirrored across a generic plane",
    ]
    .iter()
    .map(|pose| format!("a pinned corner, {pose}: {refused}"))
    .collect();
    let says: Vec<&str> = says.iter().map(String::as_str).collect();
    test_utils::pinned_red::row(
        tol().eps(),
        &test_utils::pinned_red::every_row(),
        "a pinned corner's wall at Interval",
        &says,
        || {
            embedded_at_its_side(
                "a pinned corner",
                &pinned_corner::<Interval>(),
                &[Point3::new(-1.0, -1.0, 0.0)],
                &[
                    "turned about a generic axis",
                    "on non-dyadic coordinates",
                    "mirrored across a generic plane",
                ],
            );
        },
    );
}

#[test]
fn a_lunes_wall_is_embedded_at_its_collapsed_sides_at_f64() {
    embedded_at_its_side(
        "a lune",
        &lune::<f64>().unwrap_or_else(|e| panic!("the loft builds: {e}")),
        &[Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
        &[],
    );
}

/// **A lune over a straight slab is embedded.** The slab's flat wall ends
/// on the lune's hinge line, and the lune's curved wall meets that wall at
/// the hinge's two ends alone, where it is a fan about the vertex. Every
/// ray of the fan leaves the hinge line at one angle, so the plane across
/// the two faces' headings is square to the hinge and parts nothing: the
/// two are parted by a plane leaning off both (`topo::injective`'s
/// `fan_apart`). Red without that plane: the pair spends the pair budget.
#[test]
fn a_lune_over_a_slab_is_embedded_beside_the_slabs_flat_wall_at_f64() {
    let section = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
    ])];
    let body = loft::<f64>(
        &section,
        &[
            Affine3::translation(Vec3::new(0.0, 0.0, -2.0)),
            Affine3::identity(),
            turn_about([0.0; 3], [1.0, 0.0, 0.0], 0.8),
        ],
    )
    .unwrap_or_else(|e| panic!("the loft builds: {e}"));
    embedded_at_its_side(
        "a lune over a slab",
        &body,
        &[Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)],
        &[],
    );
}

#[test]
fn a_lune_is_refused_at_the_loft_door_at_interval() {
    use sweep::{LoftError, ProfileRefusal, SegmentError, SkinError};
    match lune::<Interval>() {
        Err(LoftError::Skin(SkinError::Section {
            source: ProfileRefusal::Segment(SegmentError::Structure(built)),
            ..
        })) => assert!(
            matches!(
                built.refusal(),
                geom_core::SplineError::CarrierWeightNotAPoint { .. }
            ),
            "the lune's arc refuses its weight wider than a point: {built:?}"
        ),
        Err(e) => panic!("the lune refuses at its arc's weight, not: {e:?}"),
        Ok(_) => panic!("the lune lofts at Interval: ask it in its five poses"),
    }
}

/// `section` lofted through its images turned `angles` about the axis
/// through `at` along `about`.
fn wrapped(section: &sweep::Section, at: [f64; 3], about: [f64; 3], angles: &[f64]) -> Body<f64> {
    let ms: Vec<Affine3<f64>> = angles
        .iter()
        .map(|&a| {
            if a == 0.0 {
                Affine3::identity()
            } else {
                turn_about(at, about, a)
            }
        })
        .collect();
    loft::<f64>(section, &ms).unwrap_or_else(|e| panic!("the wrapped loft builds: {e}"))
}

/// **A loft turning forward past a full turn crosses itself, and the
/// question says so**: the lune and the pinned square lofted through
/// their images turned 2.2, 4.4 and 6.6 about their hinges pass the loft
/// door and tier 3, and their walls cross. The question reads `Crosses`,
/// never `Embedded`: a certificate at the collapsed side lets the walk
/// past the side to the crossing.
#[test]
fn a_loft_turning_past_a_full_turn_crosses_itself() {
    let turns = [0.0, 2.2, 4.4, 6.6];
    let section = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
    ])];
    for (shape, body) in [
        (
            "a lune",
            wrapped(&section, [0.0; 3], [1.0, 0.0, 0.0], &turns),
        ),
        (
            "a pinned square",
            wrapped(
                &pinned_square(),
                [-1.0, -1.0, 0.0],
                [1.0, -1.0, 0.0],
                &turns,
            ),
        ),
    ] {
        let got = verdict(shape, &body);
        assert!(
            matches!(got, Embedding::Crosses(..)),
            "{shape} turned past a full turn crosses itself: {got:?}"
        );
    }
}

/// **A loft turned by less than a full turn is embedded**: the two shapes of
/// [`a_loft_turning_past_a_full_turn_crosses_itself`], through sections placed
/// evenly over the turn. Between two sections more than a radian apart a wall
/// sags toward the hinge, so a cap's edge that leaves the hinge's corner is
/// nearest the wall halfway round, and not at the cap's own side of it.
///
/// Red where an edge's head beside the wall ends by the cap's side alone: its
/// rest then starts inside the band, and the lunes refuse. Red in time where
/// the head asks a point door which side of the trim that foot is on: the
/// pinned square at 6.0 takes over 400 s.
fn turned_short_of_a_full_turn(total: f64, sections: u32, square: bool) {
    let turns: Vec<f64> = (0..sections)
        .map(|k| total * f64::from(k) / f64::from(sections - 1))
        .collect();
    let (shape, body) = if square {
        let hinge = ([-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]);
        let body = wrapped(&pinned_square(), hinge.0, hinge.1, &turns);
        ("a pinned square", body)
    } else {
        let lune = vec![profile::test_support::bulge_loop(vec![
            (Point2::new(-1.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), core::f64::consts::FRAC_PI_8.tan()),
        ])];
        ("a lune", wrapped(&lune, [0.0; 3], [1.0, 0.0, 0.0], &turns))
    };
    let got = verdict(shape, &body);
    assert!(
        matches!(got, Embedding::Embedded),
        "{shape} turned {total} through {sections} sections: {got:?}"
    );
}

#[test]
fn a_lune_turned_3_5_is_embedded() {
    turned_short_of_a_full_turn(3.5, 4, false);
}

#[test]
fn a_lune_turned_4_5_is_embedded() {
    turned_short_of_a_full_turn(4.5, 4, false);
}

#[test]
fn a_lune_turned_6_2_is_embedded() {
    turned_short_of_a_full_turn(6.2, 4, false);
}

#[test]
fn a_lune_turned_6_0_through_six_sections_is_embedded() {
    turned_short_of_a_full_turn(6.0, 6, false);
}

#[test]
fn a_pinned_square_turned_6_0_is_embedded() {
    turned_short_of_a_full_turn(6.0, 4, true);
}

#[test]
fn a_pinned_square_turned_6_2_is_embedded() {
    turned_short_of_a_full_turn(6.2, 4, true);
}

fn zz_count<T: Scalar>(shape: &str, body: &Body<T>) {
    let band = geom_core::Band::linear(tol()).unwrap();
    for (pose, b) in poses(body) {
        let mut open = 0;
        let mut all = 0;
        for (e, _) in b.edges() {
            all += 1;
            let got = topo::edge_wedge(&b, e, band);
            let unread = !matches!(got, Some(geom_brep::WedgeVerdict::Crease { .. } | geom_brep::WedgeVerdict::Seam { .. } | geom_brep::WedgeVerdict::End { .. }));
            if unread {
                open += 1;
            }
            println!("ZZ   {shape} {} {pose}: {e:?} unread={unread} {}", T::NAME, format!("{got:?}").chars().take(330).collect::<String>());
        }
        println!("ZZ {shape} {} {pose}: {open} of {all} not a class", T::NAME);
    }
}

#[test]
fn zz_table() {
    zz_count("pinned corner", &pinned_corner::<f64>());
    zz_count("pinned corner", &pinned_corner::<Interval>());
    zz_count("lune", &lune::<f64>().unwrap());
    panic!("ZZ done");
}
