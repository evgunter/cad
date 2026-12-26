//! **A cone cut in a conic reads back from the file we write**: the native
//! body's census, face kinds and volume, whether or not the cone's face
//! holds its apex. A hyperbola is written as a rational spline, a parabola
//! as a plain one.
//!
//! Each file is read a second time as another CAD would write it, with no
//! seam run out to a pole or an apex inside a face: import mints that vertex
//! and says so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, NormalizationKind, SingularityFound, StepImport, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common::{arena_census, at_rest};

const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
/// Farther than any body here reaches.
const FAR: (f64, f64) = (-9.0, 9.0);

fn tol() -> Tol {
    Tol::witness()
}

/// The polygon `(x, y)` turned whole about the y axis.
fn turned(polygon: &[(f64, f64)]) -> AtRestBody<f64> {
    let corners = polygon
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()))
}

fn moved(body: &AtRestBody<f64>, by: Affine3<f64>) -> AtRestBody<f64> {
    let by = geom_core::test_support::rigid(&by, tol());
    at_rest(&topo::transform_rigid(body, &by).unwrap())
}

fn turn(about: Vec3<f64>, by: f64) -> Affine3<f64> {
    Affine3::rotation_about_axis(Point3::origin(), about, by)
}

/// A hexagonal bar of apothem 1 about the y axis, over `y`.
fn hex(y: (f64, f64)) -> AtRestBody<f64> {
    let r = 1.0 / FRAC_PI_6.cos();
    let corners = (0..6)
        .map(|k| {
            let at = 0.1 + f64::from(k) * FRAC_PI_3;
            (Point2::new(r * at.cos(), r * at.sin()), 0.0)
        })
        .collect();
    let bar = at_rest(&ts::prism_at(corners, y.0, y.1 - y.0, tol()));
    moved(&bar, turn(X, -FRAC_PI_2))
}

/// All of `x ≥ from`, its wall leant by `lean` about z.
fn beyond(from: f64, lean: f64) -> AtRestBody<f64> {
    let block = at_rest(&ts::brick((0.0, 9.0), FAR, FAR, tol()));
    let leant = moved(&block, turn(Z, lean));
    moved(&leant, Affine3::translation(X * from))
}

/// All of `y ≥ from` on the axis, its floor leant by `lean` about z.
fn above(from: f64, lean: f64) -> AtRestBody<f64> {
    let block = at_rest(&ts::brick(FAR, (0.0, 9.0), FAR, tol()));
    let leant = moved(&block, turn(Z, lean));
    moved(&leant, Affine3::translation(Vec3::new(0.0, from, 0.0)))
}

/// Radius 1 at `y = 0`, its apex at `y = 2`.
fn cone() -> AtRestBody<f64> {
    turned(&[(0.0, 0.0), (1.0, 0.0), (0.0, 2.0)])
}

/// [`cone`]'s lower half.
fn frustum() -> AtRestBody<f64> {
    turned(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)])
}

/// The lean of a wall that runs along a generator of [`cone`].
fn generator() -> f64 {
    0.5_f64.atan()
}

type Made = Result<BooleanResult<f64>, BooleanError>;

fn body(made: Made) -> AtRestBody<f64> {
    match made.unwrap() {
        BooleanResult::Body(made) => at_rest(&made.body),
        other => panic!("a body: {other:?}"),
    }
}

fn less(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    body(topo::subtract(a, b, tol()))
}

fn common(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    body(topo::intersect(a, b, tol()))
}

/// How many faces lie on each kind of surface.
fn kinds(body: &AtRestBody<f64>) -> BTreeMap<String, usize> {
    let mut kinds = BTreeMap::new();
    for (_, face) in body.faces() {
        let kind = body.get_surface(face.surface).unwrap().kind();
        *kinds.entry(format!("{kind:?}")).or_default() += 1;
    }
    kinds
}

fn written(native: &AtRestBody<f64>) -> String {
    step_export::step_string(native, &step_export::StepOptions::default(), tol()).unwrap()
}

/// `text` with every edge that a loop walks straight out and back left out
/// of the loop.
fn seamless(text: &str) -> String {
    let edge_of: BTreeMap<&str, &str> = text
        .lines()
        .filter_map(|line| {
            let (id, rest) = line.split_once(" = ORIENTED_EDGE('', *, *, ")?;
            Some((id, rest.split_once(',')?.0))
        })
        .collect();
    text.lines()
        .map(|line| {
            let Some((id, rest)) = line.split_once(" = EDGE_LOOP('', (") else {
                return format!("{line}\n");
            };
            let uses: Vec<&str> = rest.trim_end_matches("));").split(", ").collect();
            let kept =
                geom_brep::chart_image::without_reversals(&uses, |a, b| edge_of[a] == edge_of[b]);
            format!("{id} = EDGE_LOOP('', ({}));\n", kept.join(", "))
        })
        .collect()
}

/// Reads `text` back as `native`, minting `tips` poles and apexes.
fn reads_back(what: &str, native: &AtRestBody<f64>, text: &str, tips: usize) -> AtRestBody<f64> {
    let (back, said) = match import_step(text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid {
            body,
            normalizations,
            ..
        }) => (body, normalizations),
        Ok(other) => panic!("{what}: one solid: {other:?}"),
        Err(e) => panic!("{what}: imports: {}", e.render()),
    };
    let minted = said
        .iter()
        .filter(|n| {
            n.kind
                == NormalizationKind::ChartSingularityVertex {
                    found: SingularityFound::Interior,
                }
        })
        .count();
    assert_eq!(minted, tips, "{what}: poles and apexes minted: {said:?}");
    assert_eq!(kinds(&back), kinds(native), "{what}: face kinds");
    let [(want, held), (got, pad)] = [native, &back].map(|body| {
        let read = topo::test_support::pinned_volume(what, body, tol());
        (read.volume, read.volume_pad)
    });
    assert!(
        (got - want).abs() <= held + pad + 1e-13 * want,
        "{what}: volume {got} within {pad} against the native {want} within {held}"
    );
    back
}

/// `native`, written and read back as it was written, its vertices within ε
/// of where they stood: a hyperbola's volume pad is far wider than that.
fn round_trips(what: &str, native: &AtRestBody<f64>) {
    let back = reads_back(what, native, &written(native), 0);
    assert_eq!(arena_census(&back), arena_census(native), "{what}: census");
    let points = |of: &AtRestBody<f64>| -> Vec<Point3<f64>> {
        of.vertices()
            .map(|(_, v)| *of.get_point(v.point).unwrap())
            .collect()
    };
    let (there, here) = (points(native), points(&back));
    for (from, to) in [(&there, &here), (&here, &there)] {
        for p in from {
            let off = to
                .iter()
                .map(|q| p.distance(*q))
                .fold(f64::INFINITY, f64::min);
            assert!(off <= tol().eps(), "{what}: a vertex moved {off}: {p:?}");
        }
    }
}

/// [`round_trips`], and again with the seams to its `tips` poles and apexes
/// left out.
fn round_trips_seamless(what: &str, native: &AtRestBody<f64>, tips: usize) {
    round_trips(what, native);
    reads_back(what, native, &seamless(&written(native)), tips);
}

/// Twelve hyperbolas, six on each chamfer's cone, whose faces hold no apex.
#[test]
fn a_hex_nut_chamfered_on_both_faces_reads_back() {
    let round = turned(&[
        (0.0, -0.4),
        (0.95, -0.4),
        (1.3, -0.2),
        (1.3, 0.2),
        (0.95, 0.4),
        (0.0, 0.4),
    ]);
    let bore = turned(&[(0.0, -1.0), (0.5, -1.0), (0.5, 1.0), (0.0, 1.0)]);
    let nut = less(&common(&hex((-0.4, 0.4)), &round), &bore);
    round_trips("the nut", &nut);
}

#[test]
fn a_hex_bolt_reads_back() {
    let round = turned(&[
        (0.0, -0.4),
        (1.3, -0.4),
        (1.3, 0.2),
        (0.95, 0.4),
        (0.0, 0.4),
    ]);
    let shank = turned(&[(0.0, -3.0), (0.5, -3.0), (0.5, 0.0), (0.0, 0.0)]);
    let head = common(&hex((-0.4, 0.4)), &round);
    round_trips("the bolt", &body(topo::union(&head, &shank, tol())));
}

/// Six hyperbolas round the apex, all equally near it.
#[test]
fn a_pencils_point_reads_back() {
    let point = turned(&[(0.0, -2.0), (1.3, -2.0), (1.3, 0.0), (0.0, 3.0)]);
    round_trips_seamless("the pencil", &common(&hex((-2.0, 4.0)), &point), 1);
}

#[test]
fn a_frustum_cut_parallel_to_its_axis_reads_back() {
    round_trips("clear of its top", &less(&frustum(), &beyond(0.6, 0.0)));
    round_trips("through its top", &less(&frustum(), &beyond(0.3, 0.0)));
}

#[test]
fn a_cone_cut_in_a_hyperbola_reads_back() {
    let wall = beyond(0.4, 0.0);
    round_trips_seamless("the apex kept", &less(&cone(), &wall), 1);
    round_trips("the apex cut away", &common(&cone(), &wall));
}

/// The cut's plane leans near a generator, so the hyperbola's stored
/// parameter runs from 7e4 to 0.2 and its speed over as many orders.
#[test]
fn a_cone_cut_in_a_hyperbola_near_a_parabola_reads_back() {
    round_trips("the cone", &less(&cone(), &beyond(0.4, 0.2)));
}

#[test]
fn a_frustum_cut_parallel_to_a_generator_reads_back() {
    round_trips("the frustum", &less(&frustum(), &beyond(0.5, generator())));
}

#[test]
fn a_cone_cut_in_a_parabola_reads_back_with_its_apex_kept() {
    let native = common(&cone(), &beyond(0.5, generator()));
    round_trips("the cone", &native);
    let back = reads_back("the cone", &native, &seamless(&written(&native)), 1);
    // The parabola's point nearest the apex, on the generator facing the
    // cut's: the seam that import mints ends there.
    let nearest = Point3::new(-0.25, 1.5, 0.0);
    let off = back
        .vertices()
        .map(|(_, v)| back.get_point(v.point).unwrap().distance(nearest))
        .fold(f64::INFINITY, f64::min);
    assert!(off < 1e-8, "no vertex within {off} of the nearest point");
}

#[test]
fn a_cone_cut_in_an_ellipse_reads_back() {
    let block = above(1.0, 0.3);
    round_trips_seamless("the apex kept", &common(&cone(), &block), 1);
    round_trips("the apex cut away", &less(&cone(), &block));
}

#[test]
fn a_cone_cut_in_a_part_of_an_ellipse_reads_back() {
    round_trips_seamless("the cone", &common(&cone(), &above(0.4, 0.6)), 1);
}

/// The parabola is one spline with a knot at its vertex, where the cone's
/// seam meets it when the cut lies across from the seam. An edge that ends
/// there ends at the knot, and leaves no span between the two. Red with each
/// carrier cut at its end's own foot, which stands a rounding off the knot in
/// these poses: the solid imports, and its volume cannot be measured.
#[test]
fn a_parabolas_edge_that_ends_a_rounding_off_a_knot_reads_back() {
    for ((r, h, from), (spin, tilt), about, shift) in [
        (
            (0.974900950633618, 1.4341241809869172, 0.8587397889865479),
            (2.430845622537922, 0.22971363193981498),
            Vec3::new(0.3258000610694769, 0.3892762632888338, 0.775520684519935),
            Vec3::new(
                -0.7726742347131914,
                -0.5364385726929669,
                -0.7885537358700954,
            ),
        ),
        (
            (0.44070942413408054, 1.8398991839167111, 0.3773922570272846),
            (4.711411301867727, 1.098806256775576),
            Vec3::new(-0.9245953513897354, 0.6381317305393746, 0.5120209047928205),
            Vec3::new(-1.2375252958334584, -0.4940394058166837, 0.705317693235783),
        ),
    ] {
        let y = Vec3::new(0.0, 1.0, 0.0);
        let pose = |body: &AtRestBody<f64>| {
            let turned = moved(&moved(body, turn(y, spin)), turn(about.normalize(), tilt));
            moved(&turned, Affine3::translation(shift))
        };
        let cone = pose(&turned(&[(0.0, 0.0), (r, 0.0), (0.0, h)]));
        let across = moved(&beyond(from, (r / h).atan()), turn(y, std::f64::consts::PI));
        let wall = pose(&across);
        round_trips(&format!("less, from {from}"), &less(&cone, &wall));
        round_trips(&format!("common, from {from}"), &common(&cone, &wall));
    }
}

/// The cone of base radius `r` and height `h` less `by`, which cuts it in
/// two solids, its tip and its base. The base's wall lies on the cone whose
/// apex is the tip's corner, and the import asks which side of the base that
/// corner lies wherever the two solids' extents overlap. Its rows are red
/// with a ray from that corner set aside for its roots of the wall's cone,
/// both of which are where it starts.
fn severed(r: f64, h: f64, by: &AtRestBody<f64>) -> AtRestBody<f64> {
    let native = less(&turned(&[(0.0, 0.0), (r, 0.0), (0.0, h)]), by);
    assert_eq!(native.solids().count(), 2, "a tip and a base");
    native
}

/// `native` comes back whole. Its volume is not measured, which would double
/// what these rows cost.
fn comes_back(native: &AtRestBody<f64>) {
    let Ok(StepImport::Solid { body, .. }) =
        import_step(&written(native), &ImportOptions::default(), tol())
    else {
        panic!("the severed cone imports");
    };
    assert_eq!(arena_census(&body), arena_census(native), "census");
}

#[test]
fn a_cone_severed_by_a_ball_reads_back() {
    let centre = Vec3::new(0.266892528445456, 1.05064350044878, 0.0707764926632415);
    let ball = at_rest(&ts::ball_poled_y(0.669178535762082, centre, tol()));
    comes_back(&severed(1.36896178375786, 1.7097534199279, &ball));
}

#[test]
fn a_cone_severed_by_another_ball_reads_back() {
    let centre = Vec3::new(-0.165095775434633, 1.18571495175458, -0.226322626965687);
    let ball = at_rest(&ts::ball_poled_y(0.591977432364977, centre, tol()));
    comes_back(&severed(1.27020318627606, 1.80211384241292, &ball));
}

#[test]
fn a_cone_severed_by_a_ring_reads_back() {
    let (big, small) = (0.491623803012486, 0.268341910596335);
    let corners = vec![
        (Point2::new(big, -small), 1.0),
        (Point2::new(big, small), 1.0),
    ];
    let ring = at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()));
    let about = Vec3::new(0.0955358107467916, 0.2, -0.706003750359613).normalize();
    let up = Vec3::new(0.402302863682799, 1.77188429700815, -0.396508455695742);
    let leant = moved(&ring, turn(about, 0.139608814384333));
    let ring = moved(&leant, Affine3::translation(up));
    comes_back(&severed(0.505786561188662, 2.18203012782034, &ring));
}
