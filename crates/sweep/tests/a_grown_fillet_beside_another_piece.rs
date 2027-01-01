//! **A fillet along a run that no arm covers is each piece's own**, as every
//! blend is (`docs/DESIGN.md`, `[operations.operators]`): the fillet of a host
//! with another piece laid beside it is the host's own fillet with that piece
//! beside it, and refuses nothing for the piece being there. Beside the root
//! of a tee, which the fillet fills, and the rim of a shaft's cross hole, which
//! it takes off. Lengths are in metres.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use sweep::blend::fillet_edges;
use sweep::test_support::{at_rest, brick};
use topo::{AtRestBody, Body, EdgeKey, FinishedBody};

use crate::a_fillet_along_two_crossing_cylinders_is_carved::{
    BALL, BRANCH, HOLE, PIPE, PIPE_LONG, cut, plane, rim, rod, shaft, tee, united,
};
use crate::common::beside::{Said, said};

fn tol() -> Tol {
    Tol::witness()
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    topo::test_support::pinned_volume("a fillet beside a piece", body, tol()).volume
}

fn together(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (topo::Censused<f64>, Vec<EdgeKey>) {
    let mut both = topo::Assembled::<f64>::new();
    let keys = both.graft_finished(a, None, tol()).unwrap();
    let of_a = a.edges().map(|(e, _)| keys.edge(e).unwrap()).collect();
    both.graft_finished(b, None, tol()).unwrap();
    (topo::finish_assembled(both, tol()).unwrap(), of_a)
}

/// How many overlaps the census finds in an assembly.
fn overlaps(of: &topo::Censused<f64>) -> usize {
    let found = of.findings.iter();
    let between = |f: &&_| topo::census_interference_solids(&of.body, f).is_some();
    found.filter(between).count()
}

/// Whether a place is in a body for certain, and not on it.
fn holds(body: &Body<f64>, at: Point3<f64>) -> bool {
    let band = Band::linear(tol()).unwrap();
    topo::point_in_solid(body, at, band, tol()).unwrap() == topo::SolidContainment::In
}

/// What the fillet of `edges` of `host` says with `other` beside it, held to
/// the host's own fillet with it beside that: one volume and as many touches,
/// and every overlap that the assembly gains is said. With the host's own
/// fillet, and how many records there are.
fn beside(
    host: &AtRestBody<f64>,
    edges: &[EdgeKey],
    other: &Body<f64>,
) -> (Said, AtRestBody<f64>, usize) {
    let other = at_rest(other, tol());
    let alone = fillet_edges(host, edges, BALL, tol()).unwrap().body;
    let (apart, _) = together(&alone, &other);
    let (before, of_host) = together(host, &other);
    let picked: Vec<EdgeKey> = host
        .edges()
        .zip(&of_host)
        .filter(|((e, _), _)| edges.contains(e))
        .map(|(_, &e)| e)
        .collect();
    let whole = fillet_edges(&before.body, &picked, BALL, tol())
        .unwrap_or_else(|e| panic!("another piece refuses nothing: {:?}", e.error));
    let (got, want) = (volume(&whole.body), volume(&apart.body));
    assert!((got - want).abs() < 1e-12, "{got} for {want}");
    let [got, want] = [&whole.body, &apart.body].map(|b| FinishedBody::records(b).rows().len());
    // One it found and did not record, for a round face near it that it does
    // not read, is one all the same, if the bodies had it not before.
    let unrecorded = |of: &topo::Censused<f64>| {
        let found = of.findings.iter();
        let one = |f: &&_| matches!(f, topo::ValidationError::UnrecordedContact { .. });
        found.filter(one).count()
    };
    let want = want + unrecorded(&apart).saturating_sub(unrecorded(&before));
    assert_eq!(got, want, "the records");
    let says = said(&whole.made);
    if overlaps(&apart) > overlaps(&before) {
        assert_eq!(says, Said::Overlap, "the assembly finds one");
    }
    (says, alone, got)
}

/// [`beside`], of the rim of `host` on +x and a cube of half-width `half` about
/// `at`. With whether the host holds the cube's middle before its fillet, and
/// after it.
fn says(host: &AtRestBody<f64>, at: Point2<f64>, half: f64) -> (Said, [bool; 2]) {
    let x = (at.x - half, at.x + half);
    let y = (at.y - half, at.y + half);
    let other = brick(x, y, (-half, half), tol());
    let (says, alone, _) = beside(host, &rim(host, 1.0), &other);
    let at = Point3::new(at.x, at.y, 0.0);
    (says, [host, &alone].map(|body| holds(body, at)))
}

/// Where the pipe's wall meets a rod's along x of radius `r` in the plane
/// `z = 0`, and from there `off` balls into the wedge between the two walls
/// along its bisector: the wedge that opens along the rod on the side `side`
/// of x.
fn in_the_wedge(r: f64, side: f64, off: f64) -> Point2<f64> {
    let x = (PIPE * PIPE - r * r).sqrt();
    // Up the pipe's wall, and along the rod's.
    let up = (-r / PIPE, x / PIPE);
    let (u, v) = (side + up.0, up.1);
    let k = off * BALL / u.hypot(v);
    Point2::new(x + k * u, r + k * v)
}

/// **A piece in what the fillet adds overlaps it, and is refused for
/// nothing**: a small cube in the root of a tee, off both walls. Red where the
/// reach takes another piece's face for one that the band must clear.
#[test]
fn a_piece_in_a_grown_fill_overlaps_it() {
    let got = says(
        &tee(PIPE_LONG),
        in_the_wedge(BRANCH, 1.0, 0.06),
        0.01 * BALL,
    );
    assert_eq!(got, (Said::Overlap, [false, true]));
}

/// **A piece clear of the fill is not spoken of**, in the same root past the
/// ball.
#[test]
fn a_piece_clear_of_a_grown_fill_is_not_said() {
    let got = says(&tee(PIPE_LONG), in_the_wedge(BRANCH, 1.0, 2.0), 0.2 * BALL);
    assert_eq!(got, (Said::Clear, [false, false]));
}

/// **A piece in what the fillet takes off is not spoken of, and refuses
/// nothing**: a cube sunk in a shaft under the rim of its cross hole, which
/// overlaps the shaft and is clear of it once the rim is round. Red where the
/// reach reads another piece beside a band that adds nothing.
#[test]
fn a_piece_in_what_a_grown_band_takes_off_is_not_said() {
    let got = says(&shaft(), in_the_wedge(HOLE, -1.0, 0.3), 0.05 * BALL);
    assert_eq!(got, (Said::Clear, [true, false]));
}

/// A plate with its top on `z = 0` and a rod of radius [`BRANCH`] that leans
/// from the upright toward x, stood on it or drilled through it, and the rim
/// between the two there: an ellipse, on a flat face.
fn leaning(drilled: bool) -> (AtRestBody<f64>, Vec<EdgeKey>) {
    let half = 3.0 * BRANCH;
    let plate: Body<f64> = brick((-half, half), (-half, half), (-0.004, 0.0), tol());
    let plate = at_rest(&plate, tol());
    let (sin, cos) = 0.3_f64.sin_cos();
    // From below the plate where it is drilled, and from inside it where not.
    let from = if drilled { -0.020 } else { -0.002 };
    let foot = [from * sin, 0.0, from * cos];
    let rod = rod(
        plane(foot, [cos, 0.0, -sin], [0.0, 1.0, 0.0]),
        BRANCH,
        0.040,
    );
    let host = if drilled {
        cut(&plate, &rod)
    } else {
        united(&plate, &rod)
    };
    let of_rim = |e: &EdgeKey| {
        let (f, g) = topo::readback::edge_sides(&host, *e).unwrap().faces();
        let round = |f| {
            matches!(
                host.face_surface(f).unwrap(),
                geom::Surface::Cylinder { .. }
            )
        };
        let (a, _) = host.edge_vertices(*e).unwrap();
        let a = host.get_point(host.get_vertex(a).unwrap().point).unwrap();
        round(f) != round(g) && a.z.abs() < 1e-9
    };
    let edges = host.edges().map(|(e, _)| e).filter(of_rim).collect();
    (host, edges)
}

/// **A piece that rests where a grown fill goes is in it, and keeps its rest
/// beside it**: a block on the plate at the root of a leaning rod, half under
/// the fill. Red where the cut strip is not named, or is read in the shape of
/// the stand-in that cut it.
#[test]
fn a_piece_resting_half_under_a_grown_fill_overlaps_it_and_rests_beside_it() {
    let (host, edges) = leaning(false);
    let y = (BRANCH + 0.3 * BALL, BRANCH + 2.0 * BALL);
    let block = brick((-0.2 * BALL, 0.2 * BALL), y, (0.0, BALL), tol());
    let (says, _, records) = beside(&host, &edges, &block);
    assert_eq!((says, records), (Said::Overlap, 1));
}

/// **A piece that rests where a grown band takes material off keeps the rest
/// that is left**, and nothing is said of it: a block on the plate over the rim
/// of a leaning hole. Red as above.
#[test]
fn a_piece_resting_half_on_what_a_grown_band_takes_off_rests_beside_it() {
    let (host, edges) = leaning(true);
    let y = (BRANCH + 0.3 * BALL, BRANCH + 2.0 * BALL);
    let block = brick((-0.2 * BALL, 0.2 * BALL), y, (0.0, BALL), tol());
    let (says, _, records) = beside(&host, &edges, &block);
    assert_eq!((says, records), (Said::Clear, 1));
}

/// **A piece that holds the whole of a grown fill overlaps it**, though no face
/// of it is near: a block round the root of a leaning rod, plate and all. Red
/// where only the faces near the fill are read.
#[test]
fn a_piece_round_a_whole_grown_fill_overlaps_it() {
    let (host, edges) = leaning(false);
    let block = brick((-0.030, 0.030), (-0.030, 0.030), (-0.015, 0.010), tol());
    let (says, _, _) = beside(&host, &edges, &block);
    assert_eq!(says, Said::Overlap);
}

/// **A piece that rests clear of a grown band rests as it did**, beside a root
/// that is filled and a rim that is taken off. Red where the band's new trim,
/// which does not read against a flat face, refuses the touch.
#[test]
fn a_piece_resting_clear_of_a_grown_band_rests_as_it_did() {
    for drilled in [false, true] {
        let (host, edges) = leaning(drilled);
        let y = (BRANCH + 2.5 * BALL, BRANCH + 4.0 * BALL);
        let block = brick((-BALL, BALL), y, (0.0, BALL), tol());
        let (says, _, records) = beside(&host, &edges, &block);
        assert_eq!((says, records), (Said::Clear, 1), "drilled {drilled}");
    }
}

/// **Two fills that overlap where neither solid has a wall in the other's fill
/// are said**: two balls apart, each with a thin post, and the feet of the posts
/// filleted, each fill a saddle where the two meet. With the posts on the
/// balls' axes, whose fills have a closed form, and a little beside them, where
/// each is grown. A wall of each is within a twentieth of the radius of the
/// other's fill, too near to be shown clear, so the pair is said whether or not
/// the two fills are read against each other. Red where neither is.
#[test]
fn two_fills_that_meet_clear_of_every_wall_are_said() {
    // Pinned red (`work/sectarms/two-fills-that-meet-clear-of-every-wall-escalate-a-second-order-link-at-1e-6-since-pr-12111.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[1e-6],
        "two fills that meet, at ε 1e-6",
        &[
            "BlendRefusal { verb: Fillet, error: Escalated",
            "decision: ContactSecondOrder",
        ],
        two_fills_that_meet_clear_of_every_wall_are_said_row,
    );
}

/// The row [`two_fills_that_meet_clear_of_every_wall_are_said`] runs, under its pin.
fn two_fills_that_meet_clear_of_every_wall_are_said_row() {
    let r = 0.01;
    // Each post's radius and ball's, and the angle down each fill at which the
    // two meet, a little within both.
    let [one, two] = [[0.0304945, 1.2583210], [0.0304216, 1.3680749]].map(|of| of.map(|x| x * r));
    let down = [0.2730042_f64, 0.2772833];
    let sink = 0.02 * r;
    let x = Vec3::new(1.0, 0.0, 0.0);
    let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    // How high the ball rolls round the foot, over the big ball's centre.
    let rolls = |[c, b]: [f64; 2]| ((b + r).powi(2) - (c + r).powi(2)).sqrt();
    let stood = |[c, b]: [f64; 2], off: f64| {
        let round = sweep::test_support::ball_poled_z(b, Vec3::new(0.0, 0.0, 0.0), tol());
        let at = plane([off, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        united(
            &at_rest(&round, tol()),
            &rod(at, c, rolls([c, b]) + 0.02 * r),
        )
    };
    let foot = |b: &AtRestBody<f64>| -> Vec<EdgeKey> {
        let round = |f| matches!(b.face_surface(f).unwrap(), geom::Surface::Sphere { .. });
        let edges = b.edges().map(|(e, _)| e);
        let sides = |e| topo::readback::edge_sides(b, e).unwrap().faces();
        edges
            .filter(|&e| round(sides(e).0) != round(sides(e).1))
            .collect()
    };
    // The place on a fill at `down` from the post, in its own frame.
    let on = |[c, b]: [f64; 2], a: f64| [c + r * (1.0 - a.cos()), rolls([c, b]) - r * a.sin()];
    let [p_at, q_at] = [on(one, down[0]), on(two, down[1])];
    let n = x * down[0].cos() + z * down[0].sin();
    let up = n * -down[1].sin() + y * down[1].cos();
    let out = n * -down[1].cos() - y * down[1].sin();
    let side = up.cross(out);
    let meet = x * p_at[0] + z * p_at[1] - n * sink;
    let to = meet - out * q_at[0] - up * q_at[1];
    let turn = ((out.x + side.y + up.z - 1.0) / 2.0).acos();
    let about = Vec3::new(side.z - up.y, up.x - out.z, out.y - side.x);
    let motion = RigidMotion::rotation_about_axis(Point3::origin(), UnitVec3::along(about), turn)
        .unwrap()
        .translated(to)
        .unwrap();
    for off in [0.0, 0.002 * r] {
        let p = stood(one, off);
        let q = stood(two, off);
        let q = at_rest(&topo::transform_rigid(&*q, &motion).unwrap(), tol());
        let mut both = topo::Assembled::<f64>::new();
        let mut edges = Vec::new();
        for piece in [&p, &q] {
            let keys = both.graft_finished(piece, None, tol()).unwrap();
            edges.extend(foot(piece).iter().map(|&e| keys.edge(e).unwrap()));
        }
        let both = topo::finish_assembled(both, tol()).unwrap();
        assert!(both.findings.is_empty(), "apart as they stand");
        let filled = [&p, &q].map(|b| fillet_edges(b, &foot(b), r, tol()).unwrap().body);
        let mid = meet + n * (0.5 * sink);
        let mid = Point3::new(mid.x, mid.y, mid.z);
        assert!([&p, &q].iter().all(|b| !holds(b, mid)), "{off}: in neither");
        assert!(filled.iter().all(|b| holds(b, mid)), "{off}: in both fills");
        let whole = fillet_edges(&both.body, &edges, r, tol()).unwrap();
        assert_ne!(said(&whole.made), Said::Clear, "{off}");
    }
}
