//! **A body built on a rod's end cap glues as its rim reads.** Each
//! fixture's walls both end on the cap's rim (or the inner rim of a
//! pipe), and the glue door's verdict on every pair of faces sharing that
//! rim is pinned (`topo::boolean::rim_door`): a junction where the
//! routing reads the π seam, the walls leave on opposite sides and both
//! bodies' own rim edges are convex creases; the tangency the door read
//! before the junction lane where one of those edges is concave; no glue
//! where the walls leave on one side or meet at a cusp; no tangency at a
//! corner. Then the unions: the closed form where one builds, sound at
//! tier 3 and 3′, or a typed refusal, never a wrong body. Every junction
//! also parts under ∖ and ∩, each difference its minuend whole and each
//! ∩ empty.
//!
//! The fixtures are the two reviews' probes of PR 7432 and the rod rows
//! of `a_rod_unions_with_what_ends_on_its_rim`, rewritten as rows. A
//! mutant of the junction's three reads (routing, departures, convex
//! rim edges) turns a door row red where the union's outcome alone
//! would not (`probes/heldrecords-elbow/README.md`, the mutant table).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::SurfaceKind::{Cone, Cylinder, Plane, Sphere, Spindle, Torus};
use geom_core::{Interval, Point2, Real, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{extruded, finished, revolved_about_y, revolved_about_y_at};
use topo::boolean::RimDoor;
use topo::{AtRestBody, BooleanResult, FinishedBody as _};

fn body(what: &str, verts: Vec<(Point2<f64>, f64)>, rev: Revolution<f64>) -> AtRestBody<f64> {
    finished(
        what,
        revolved_about_y(verts, rev, Tol::witness()),
        Tol::witness(),
    )
}

fn p(x: f64, y: f64, bulge: f64) -> (Point2<f64>, f64) {
    (Point2::new(x, y), bulge)
}

/// The bulge of a quarter circle.
fn q() -> f64 {
    (PI / 8.0).tan()
}

/// The rod: radius 1, `y ∈ [−2, 0]`.
fn rod() -> AtRestBody<f64> {
    body(
        "rod",
        vec![
            p(0.0, -2.0, 0.0),
            p(1.0, -2.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 0.0, 0.0),
        ],
        Revolution::Full,
    )
}

/// The unit ball's half above `y = 0`.
fn half_ball() -> AtRestBody<f64> {
    body(
        "half ball",
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, q()), p(0.0, 1.0, 0.0)],
        Revolution::Full,
    )
}

/// The rod with a flange 0.3 thick and 1.5 wide on top: its wall ends on
/// the rim `r = 1, y = 0` at a CONCAVE edge, the flange's underside.
fn flanged_rod() -> AtRestBody<f64> {
    body(
        "flanged rod",
        vec![
            p(0.0, -2.0, 0.0),
            p(1.0, -2.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.5, 0.0, 0.0),
            p(1.5, 0.3, 0.0),
            p(0.0, 0.3, 0.0),
        ],
        Revolution::Full,
    )
}

/// The unit ball's half below `y = 0`, hanging in the rod's mouth.
fn bowl() -> AtRestBody<f64> {
    body(
        "bowl",
        vec![p(0.0, -1.0, q()), p(1.0, 0.0, 0.0), p(0.0, 0.0, 0.0)],
        Revolution::Full,
    )
}

/// A pipe: radii 0.6 to 1, `y ∈ [−2, 0]`.
fn pipe() -> AtRestBody<f64> {
    body(
        "pipe",
        vec![
            p(0.6, -2.0, 0.0),
            p(1.0, -2.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.6, 0.0, 0.0),
        ],
        Revolution::Full,
    )
}

/// The ball of radius 0.6's upper half, on the pipe's inner rim.
fn small_half_ball() -> AtRestBody<f64> {
    body(
        "small half ball",
        vec![p(0.0, 0.0, 0.0), p(0.6, 0.0, q()), p(0.0, 0.6, 0.0)],
        Revolution::Full,
    )
}

/// A frustum: radius 1 at `y = 0` to 0.8 at `y = 1`.
fn frustum() -> AtRestBody<f64> {
    body(
        "frustum",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.8, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
        Revolution::Full,
    )
}

/// The half ball revolved a quarter turn: its sphere ends on a quarter
/// of the rim.
fn quarter_ball() -> AtRestBody<f64> {
    body(
        "quarter ball",
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, q()), p(0.0, 1.0, 0.0)],
        Revolution::Partial(PI / 2.0),
    )
}

/// A trumpet flare: a torus leaving the rim G1, curving away from the
/// rod's axis, to radius 2 at `y = 1`.
fn flare() -> AtRestBody<f64> {
    body(
        "flare",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, -q()),
            p(2.0, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
        Revolution::Full,
    )
}

/// The flare's volume.
fn flare_volume() -> f64 {
    PI * (14.0 / 3.0 - PI)
}

/// The bell's tube radius.
const BELL_RHO: f64 = 0.5;

/// A trumpet bell: a torus of minor radius [`BELL_RHO`] leaving the rim
/// G1 and flaring outward, so the rod's wall continued past the rim lies
/// on the bell's material side of the bell's carrier while the bell has
/// no material below the rim.
fn bell() -> AtRestBody<f64> {
    body(
        "bell",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, -q()),
            p(1.0 + BELL_RHO, BELL_RHO, 0.0),
            p(0.0, BELL_RHO, 0.0),
        ],
        Revolution::Full,
    )
}

/// The bell's volume, `∫₀^ρ π(1 + ρ − √(ρ² − y²))² dy`, in closed form:
/// `π(a²ρ − 2aπρ²/4 + ρ³·2/3)` with `a = 1 + ρ`.
fn bell_volume() -> f64 {
    let (rho, a) = (BELL_RHO, 1.0 + BELL_RHO);
    PI * (a * a * rho - a * PI * rho * rho / 2.0 + 2.0 / 3.0 * rho.powi(3))
}

/// **The door's row**: every pair of `a`'s and `b`'s faces that share a
/// rim and whose kinds are `walls` reads `want`, there is at least one,
/// and every other pair reads no tangency (a corner).
#[track_caller]
fn door<T: topo::AtRestPolicy>(
    what: &str,
    a: &AtRestBody<T>,
    b: &AtRestBody<T>,
    walls: (geom::SurfaceKind, geom::SurfaceKind),
    want: RimDoor,
) {
    let rows = topo::boolean::rim_door(a, b, Tol::witness());
    let (w, rest): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(kinds, _)| *kinds == walls);
    assert!(!w.is_empty(), "{what}: the walls share the rim");
    assert!(
        w.iter().all(|(_, d)| *d == want),
        "{what}: every wall pair reads {want:?}: {w:?}"
    );
    assert!(
        rest.iter().all(|(_, d)| *d == RimDoor::NotTangent),
        "{what}: every other pair meets at a corner: {rest:?}"
    );
}

#[test]
fn a_half_ball_on_the_rods_cap_glues_a_junction() {
    door(
        "half ball",
        &rod(),
        &half_ball(),
        (Cylinder, Sphere),
        RimDoor::AloneAtRim,
    );
}

#[test]
fn a_quarter_turn_half_ball_glues_a_junction_on_its_quarter_of_the_rim() {
    door(
        "quarter ball",
        &rod(),
        &quarter_ball(),
        (Cylinder, Sphere),
        RimDoor::AloneAtRim,
    );
}

/// The bowl's sphere and the bell's ring torus are coaxial and tangent
/// along the rim, the bowl hanging below it and the bell flaring above:
/// a sphere × ring-torus junction.
#[test]
fn a_bell_on_a_bowls_rim_glues_a_junction() {
    door(
        "bowl and bell",
        &bowl(),
        &bell(),
        (Sphere, Torus),
        RimDoor::AloneAtRim,
    );
}

/// **A junction whose carriers may meet away from its rim says no more than
/// that it is one**, and no reading of the rim alone answers for their edges:
///
/// - a straight tube on a bend's end: the tube's axis is not the bend's, and
///   its cylinder crosses the bend's torus farther on;
/// - a flare on a flat cone's rim: the cone's carrier is both nappes, and its
///   other ruling crosses the tube. On a steep cone it passes the tube by, so
///   the rim is all that the two share, and that is claimed;
/// - half a lemon on the rod's cap. The spindle sheet is a kind of its own,
///   with no other sheet to meet, but no pose reading is built for it.
///
/// Each union is the two volumes' sum or refuses. Red where the pose is not
/// asked and a kind of junction answers for it.
#[test]
fn a_junction_whose_carriers_may_meet_again_claims_the_rim_and_no_more() {
    let tol = Tol::witness();
    let disc = || vec![p(1.5, 0.0, 1.0), p(2.5, 0.0, 1.0)];
    let bend = body("the bend", disc(), Revolution::Partial(PI / 2.0));
    let tube = finished(
        "the tube",
        extruded(
            profile::SketchPlane::xy(),
            vec![profile::test_support::bulge_loop(disc())],
            1.0,
            tol,
        ),
        tol,
    );
    let area = PI / 4.0;
    // A cone `down` deep below its rim and the flare on it, `turn` round a tube
    // of radius a half: the cone's side and the flare's first direction are
    // `(slope, 1)`.
    let flared = |slope: f64, down: f64, turn: f64| {
        let (rho, lean) = (0.5, slope.atan());
        let (centre, end) = ((1.0 + rho * lean.cos(), -rho * lean.sin()), lean + turn);
        // How far the other nappe's ruling, `x = -(1 + slope y)`, is from the
        // tube's centre.
        let other = (centre.0 + 1.0 + slope * centre.1) / slope.hypot(1.0);
        let lip = (centre.0 - rho * end.cos(), centre.1 + rho * end.sin());
        let cone = vec![
            p(0.0, -down, 0.0),
            p(1.0 - slope * down, -down, 0.0),
            p(1.0, 0.0, 0.0),
            p(0.0, 0.0, 0.0),
        ];
        let flare = vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, -(turn / 4.0).tan()),
            p(lip.0, lip.1, 0.0),
            p(0.0, lip.1, 0.0),
        ];
        let whole = |what, outline| body(what, outline, Revolution::Full);
        (
            whole("the cone", cone),
            whole("the flare", flare),
            other < rho,
        )
    };
    let (flat, out, crossed) = flared(3.0, 0.2, PI / 12.0);
    assert!(crossed, "the flat cone's other ruling crosses the tube");
    let (steep, up, crossed) = flared(0.3, 1.0, PI / 6.0);
    assert!(!crossed, "the steep cone's other ruling passes the tube by");
    let top = 2.0_f64.sqrt();
    let lemon = body(
        "half a lemon",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, ((1.0_f64 / 3.0).acos() / 4.0).tan()),
            p(0.0, top, 0.0),
        ],
        Revolution::Full,
    );
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    for (what, a, b, walls) in [
        ("a tube on a bend", &tube, &bend, (Cylinder, Torus)),
        ("a flare on a flat cone", &flat, &out, (Cone, Torus)),
        ("half a lemon", &rod(), &lemon, (Cylinder, Spindle)),
    ] {
        let mut read = topo::boolean::rim_door(a, b, tol);
        read.retain(|(kinds, _)| *kinds == walls);
        assert!(!read.is_empty(), "{what}: the walls share the rim");
        assert!(
            read.iter().all(|(_, door)| *door == RimDoor::Junction),
            "{what}: {read:?}"
        );
        never_wrong(what, a, b, volume(a) + volume(b));
    }
    let what = "a flare on a steep cone";
    door(what, &steep, &up, (Cone, Torus), RimDoor::AloneAtRim);
    never_wrong(what, &steep, &up, volume(&steep) + volume(&up));
    assert!((volume(&tube) - area).abs() < 1e-9, "the tube's own volume");
}

/// The flange's underside closes the rod's wedge at the rim ABOVE π, so
/// the half ball's sphere leaves the rim inside the rod's material: no
/// junction. The door reads the rim as before the junction lane, a
/// tangency along its turn.
#[test]
fn a_half_ball_on_a_flanged_rod_is_no_junction_and_glues_as_before() {
    door(
        "flanged",
        &flanged_rod(),
        &half_ball(),
        (Cylinder, Sphere),
        RimDoor::Tangent,
    );
    // The other member order, so the convexity read of each operand's own
    // rim edges is pinned: here the concave edge is operand B's.
    door(
        "flanged, swapped",
        &half_ball(),
        &flanged_rod(),
        (Sphere, Cylinder),
        RimDoor::Tangent,
    );
}

/// The bowl's sphere leaves the rim on the rod's own side: no junction,
/// and the routing leaves it unglued.
#[test]
fn a_bowl_in_the_rods_mouth_is_not_glued() {
    door(
        "bowl",
        &rod(),
        &bowl(),
        (Cylinder, Sphere),
        RimDoor::Unrouted,
    );
}

/// The small half ball's outward normal opposes the pipe's inner wall's
/// across the inner rim: a cusp, not glued.
#[test]
fn a_half_ball_on_a_pipes_inner_rim_is_a_cusp_and_not_glued() {
    door(
        "cusp",
        &pipe(),
        &small_half_ball(),
        (Cylinder, Sphere),
        RimDoor::Unrouted,
    );
}

/// The frustum's cone meets the rod's wall at a corner all round.
#[test]
fn a_frustum_on_the_rods_cap_meets_it_at_a_corner() {
    door(
        "frustum",
        &rod(),
        &frustum(),
        (Cylinder, Cone),
        RimDoor::NotTangent,
    );
}

/// **The flanged rod and the half ball union to the closed form**, on
/// the tangency the door read before the junction lane: the rod and its
/// flange, and the half ball's cap above the flange's top.
#[test]
fn a_half_ball_on_a_flanged_rod_unions_to_its_closed_form() {
    let t = 0.3;
    let h = 1.0 - t;
    let want = 2.0 * PI + PI * 1.5 * 1.5 * t + PI * h * h * (3.0 - h) / 3.0;
    for r in outcome(&flanged_rod(), &half_ball()) {
        let v = r.unwrap_or_else(|e| panic!("the flanged union builds: {e}"));
        assert!((v - want).abs() <= 1e-9 * want, "volume {v} against {want}");
    }
}

/// `b` turned `by` about the axis.
fn turned(b: &AtRestBody<f64>, by: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let axis =
        geom_core::Affine3::rotation_about_axis(geom_core::Point3::origin(), Vec3::unit_y(), by);
    let turn = geom_core::test_support::rigid(&axis, tol);
    finished("turned", topo::transform_rigid(b, &turn).unwrap(), tol)
}

/// What the union of `a` and `b` answers in both orders: `Ok(volume)` for
/// one sound solid, else the refusal or the failed check, in words.
fn outcome(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> [Result<f64, String>; 2] {
    [(a, b), (b, a)].map(|(x, y)| match topo::union(x, y, Tol::witness()) {
        Ok(BooleanResult::Body(bb)) => {
            let solids = bb.body.solids().count();
            let t3 = topo::validate_geometric(&bb.body, Tol::witness());
            let t3p = topo::validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness());
            if solids != 1 || t3.is_err() || t3p.is_err() {
                return Err(format!("BUILT solids {solids} t3 {t3:?} t3' {t3p:?}"));
            }
            let at_rest = topo::test_support::finished("the union", bb.body, Tol::witness());
            Ok(topo::test_support::pinned_volume("the union", &at_rest, Tol::witness()).volume)
        }
        Ok(other) => Err(format!("BUILT non-body {other:?}")),
        Err(e) => Err(format!("REFUSED {:?}: {e}", e.kind())),
    })
}

/// A union row: a wrong volume or an unsound body is red; a typed
/// refusal passes (the row's job is to find a WRONG body).
#[track_caller]
fn never_wrong(what: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, want: f64) {
    for (i, r) in outcome(a, b).into_iter().enumerate() {
        match r {
            Ok(v) => assert!(
                (v - want).abs() <= 1e-9 * want,
                "{what} order {i}: volume {v} vs {want}"
            ),
            Err(e) => assert!(e.starts_with("REFUSED"), "{what} order {i}: {e}"),
        }
    }
}

#[test]
fn no_body_on_the_rods_cap_unions_to_a_wrong_solid() {
    let unit = 2.0 * PI;
    never_wrong("half ball", &rod(), &half_ball(), unit + 2.0 / 3.0 * PI);
    never_wrong("quarter ball", &rod(), &quarter_ball(), unit + PI / 6.0);
    never_wrong("bowl", &rod(), &bowl(), unit);
    never_wrong(
        "cusp",
        &pipe(),
        &small_half_ball(),
        PI * (1.0 - 0.36) * 2.0 + 2.0 / 3.0 * PI * 0.216,
    );
    never_wrong(
        "frustum",
        &rod(),
        &frustum(),
        unit + PI / 3.0 * (1.0 + 0.8 + 0.64),
    );
    // A widening frustum, 1 to 1.3: a crease of the other sign.
    let wide = body(
        "wide frustum",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
            p(1.3, 1.0, 0.0),
            p(0.0, 1.0, 0.0),
        ],
        Revolution::Full,
    );
    never_wrong(
        "wide frustum",
        &rod(),
        &wide,
        unit + PI / 3.0 * (1.0 + 1.3 + 1.69),
    );
    // A whole ball centred on the cap: one sphere face through the rim.
    let ball = body(
        "ball",
        vec![p(0.0, -1.0, q()), p(1.0, 0.0, q()), p(0.0, 1.0, 0.0)],
        Revolution::Full,
    );
    never_wrong("ball", &rod(), &ball, unit + 2.0 / 3.0 * PI);
    never_wrong("flare", &rod(), &flare(), unit + flare_volume());
    // A flange whose torus wall leaves the rim with its outward normal
    // opposed to the rod's: a cusp, the two sharing only the rim.
    let flange = body(
        "flange",
        vec![
            p(1.0, 0.0, 0.0),
            p(3.0, 0.0, 0.0),
            p(3.0, 1.0, 0.0),
            p(2.0, 1.0, q()),
        ],
        Revolution::Full,
    );
    never_wrong("flange", &rod(), &flange, unit + PI * (13.0 / 3.0 + PI));
    // A bowl hanging in a wider pipe's mouth (inner radius 1, outer 1.4):
    // the nested touch on an inner rim.
    let wide_pipe = body(
        "wide pipe",
        vec![
            p(1.0, -2.0, 0.0),
            p(1.4, -2.0, 0.0),
            p(1.4, 0.0, 0.0),
            p(1.0, 0.0, 0.0),
        ],
        Revolution::Full,
    );
    never_wrong(
        "pipe and bowl",
        &wide_pipe,
        &bowl(),
        PI * (1.96 - 1.0) * 2.0 + 2.0 / 3.0 * PI,
    );
    never_wrong("bell", &rod(), &bell(), unit + bell_volume());
    never_wrong(
        "bowl and bell",
        &bowl(),
        &bell(),
        2.0 / 3.0 * PI + bell_volume(),
    );
}

/// **A flared body unions with the rod off the origin as at it.** The
/// flare's torus proves no side of the rod's wall, so the rim, one closed
/// edge, is read against the wall at each of its ends, which are one
/// vertex. About the origin the rim's point a whole turn on stands
/// `2.4e-16` off that vertex, `sin 2π` as it rounds; about an axis 5 off,
/// that rounds away and the two are one point to the bit. Red where which
/// end the junction is at is read off the two ends' distances from it:
/// they tie.
#[test]
fn a_flared_body_unions_with_the_rod_off_the_origin() {
    let off = geom_core::RigidMotion::translation(geom_core::Vec3::new(5.0, 0.0, 5.0)).unwrap();
    let moved = |body: AtRestBody<f64>| body.moved(&off, Tol::witness()).unwrap();
    let want = 2.0 * PI + bell_volume();
    for (i, r) in outcome(&moved(rod()), &moved(bell()))
        .into_iter()
        .enumerate()
    {
        let v = r.unwrap_or_else(|e| panic!("order {i}: {e}"));
        assert!((v - want).abs() <= 1e-9 * want, "order {i}: {v} vs {want}");
    }
}

/// **The ball's seam is read against the wall once.** It runs into the rim
/// tangent to the wall, and the stretch beside the rim is walked over the
/// wall's trim, which leaves two of its pieces open. Whether the seam lies on
/// the wall is its pose's to say, and takes no walk. Red (four pieces) where
/// a look ahead for a lying arc walks the stretch as well.
#[test]
fn the_balls_seam_is_read_against_the_wall_once() {
    for (what, a, b) in [
        ("rod first", rod(), half_ball()),
        ("ball first", half_ball(), rod()),
    ] {
        let bracket = geom_core::k_stats::Bracket::open();
        let built = topo::union(&a, &b, Tol::witness());
        let open = bracket.finish().escalations;
        assert!(built.is_ok(), "{what}: {:?}", built.map(|_| ()));
        let walks = open
            .iter()
            .filter(|e| format!("{}", e.predicate()).ends_with("CarrierTouchRead::PieceClear"))
            .count();
        assert!(walks <= 2, "{what}: {walks} pieces left open");
    }
}

/// **A rod and what stands on its cap leave nothing open**, at `f64` and over a
/// box of the rod's length, in both orders: a half ball and a bell, and a
/// quarter turn of each. The glue holds that the two walls meet at the rim
/// alone, so no edge beside it, curved or straight, is asked how near the other
/// wall it runs, and an edge that leaves the rim leaves to its own wall's side.
/// Red where the pose is not asked, where only an edge's own wall's junction
/// says how it leaves (the flat sides of the quarter turns), or where a straight
/// edge is read against the bell's torus.
///
/// The rays that check the result leave nothing either. Some run through the
/// point where the rim closes on itself, which the box leaves undecided and
/// each reads as two crossings of one point, both farther than the one it
/// answers by. Red where a ray keeps what stood open past its answer, or puts
/// the order of those two on the record.
#[test]
fn a_rod_and_what_stands_on_its_cap_leave_nothing_open() {
    fn hold<T: topo::AtRestPolicy + geom_core::Bounds>(lane: &str, deep: T) {
        let tol = Tol::witness();
        let k = T::from_f64;
        let turned = |what: &str, verts: Vec<(T, T, f64)>, by| {
            let verts = verts.into_iter().map(|(x, y, b)| (Point2::new(x, y), k(b)));
            let raw = revolved_about_y_at::<T>(verts.collect(), by, tol);
            topo::test_support::finished(what, raw, tol)
        };
        let at = |x: f64, y: f64, b: f64| (k(x), k(y), b);
        let ball = || vec![at(0.0, 0.0, 0.0), at(1.0, 0.0, q()), at(0.0, 1.0, 0.0)];
        let (wide, high) = (1.0 + BELL_RHO, BELL_RHO);
        let bell = || {
            vec![
                at(0.0, 0.0, 0.0),
                at(1.0, 0.0, -q()),
                at(wide, high, 0.0),
                at(0.0, high, 0.0),
            ]
        };
        let quarter = || Revolution::Partial(k(PI / 2.0));
        let tops = [
            ("half ball", turned("half ball", ball(), Revolution::Full)),
            ("quarter ball", turned("quarter ball", ball(), quarter())),
            ("bell", turned("bell", bell(), Revolution::Full)),
            ("quarter bell", turned("quarter bell", bell(), quarter())),
        ];
        let rod = turned(
            "the rod",
            vec![
                (k(0.0), deep, 0.0),
                (k(1.0), deep, 0.0),
                at(1.0, 0.0, 0.0),
                at(0.0, 0.0, 0.0),
            ],
            Revolution::Full,
        );
        for (what, top) in &tops {
            for (order, a, b) in [("rod first", &rod, top), ("rod second", top, &rod)] {
                let bracket = geom_core::k_stats::Bracket::open();
                let built = topo::union(a, b, tol);
                let open = bracket.finish().escalations;
                let open: Vec<_> = open.iter().map(|e| e.predicate().to_string()).collect();
                let what = format!("{what}, {order}, {lane}");
                assert!(built.is_ok(), "{what}: {:?}", built.map(|_| ()));
                assert!(open.is_empty(), "{what}: {open:?}");
            }
        }
    }
    hold("f64", -2.0);
    // Wider, the rod's own drawing is undecided at this scalar.
    let wide = 0.1 * Tol::witness().eps();
    hold("a box", Interval::from_bounds(-2.0, -2.0 + wide));
}

/// **A corner of the wall in band of the bell's surface does not unread the
/// wall's side**: a rod cut to three heights round its turn, at the rim,
/// a little past it and well under it, and a part turn of a bell over the first
/// and the last. The corners past the rim are in band of the bell's torus and
/// the wall's others are decided off it, so its side is theirs, and the ruling
/// that runs down from the rim under the bell is read off the rim. All six
/// operations build, and leave the side of neither wall open. A direction at a
/// shared corner that one reference reads in band and the next one answers may
/// stay open beside its answer
/// (`work/attempts/a-reference-in-band-stays-open-at-a-point-though-the-next-one-answers.md`).
/// Red where a corner in band ends the reading of the side: it stays open, and
/// the ruling refuses where an unread side is taken for one that holds no end
/// off the torus.
#[test]
fn a_corner_in_band_far_off_leaves_the_walls_side_read() {
    let tol = Tol::witness();
    // Where the torus falls off the wall by some two `ε`: `past²` is.
    let past = 1.33 * tol.eps().sqrt();
    let tall = body(
        "the tall rod",
        vec![
            p(0.0, -1.0, 0.0),
            p(1.0, -1.0, 0.0),
            p(1.0, past, 0.0),
            p(0.0, past, 0.0),
        ],
        Revolution::Full,
    );
    // The rod less all that is over `y`, `by` round from `from`.
    let lowered = |rod: &AtRestBody<f64>, (from, by): (f64, f64), y: f64| {
        let over = body(
            "what is cut",
            vec![
                p(0.0, y, 0.0),
                p(3.0, y, 0.0),
                p(3.0, 2.0, 0.0),
                p(0.0, 2.0, 0.0),
            ],
            Revolution::Partial(by),
        );
        match topo::subtract(rod, &turned(&over, from), tol) {
            Ok(BooleanResult::Body(b)) => b.body,
            other => panic!("the rod builds: {other:?}"),
        }
    };
    let rod = lowered(&tall, (0.7, 0.6), 0.0);
    let rod = lowered(&rod, (2.7, 2.0 * PI - 2.0), -0.2);
    let bell = body(
        "a part of the bell",
        vec![
            p(0.0, 0.0, 0.0),
            p(1.0, 0.0, -q()),
            p(1.0 + BELL_RHO, BELL_RHO, 0.0),
            p(0.0, BELL_RHO, 0.0),
        ],
        Revolution::Partial(0.7),
    );
    let bell = turned(&bell, 0.4);
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    let (va, vb) = (volume(&rod), volume(&bell));
    for r in outcome(&rod, &bell) {
        let v = r.unwrap_or_else(|e| panic!("the union builds: {e}"));
        assert!((v - va - vb).abs() <= 1e-9 * v, "{v}");
    }
    parts_whole("the bell", (&rod, va), (&bell, vb));
    for (x, y) in [(&rod, &bell), (&bell, &rod)] {
        for op in [topo::union, topo::subtract, topo::intersect] {
            let record = geom_core::k_stats::Bracket::open();
            assert!(op(x, y, tol).is_ok());
            let read = record.finish();
            let of_a_side =
                |name: String| name.ends_with("::CoverSide") || name.ends_with("::CoverPoint");
            let decided = read
                .verdicts
                .iter()
                .any(|v| of_a_side(v.predicate.to_string()));
            assert!(decided, "a wall's side is read");
            let mut open = read.escalations.iter();
            let open = open.find(|e| of_a_side(e.predicate().to_string()));
            assert!(open.is_none(), "a wall's side is left open: {open:?}");
        }
    }
}

/// **Two bends end to end claim the circle round their tubes and no more**: the
/// two tori stand alike all along it, but turn about two axes, and cross again
/// beside it. The union is the two volumes' sum or refuses. Red where any two
/// tori that touch along a rim are taken to meet there alone.
#[test]
fn two_bends_end_to_end_claim_their_rim_and_no_more() {
    let tol = Tol::witness();
    let disc = vec![p(1.5, 0.0, 1.0), p(2.5, 0.0, 1.0)];
    let bend = body("the bend", disc, Revolution::Partial(PI / 2.0));
    // Half a turn about the line up through the middle of the bend's end.
    let about = geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::new(2.0, 0.0, 0.0),
        Vec3::unit_y(),
        PI,
    );
    let about = geom_core::test_support::rigid(&about, tol);
    let back = finished(
        "the bend back",
        topo::transform_rigid(&bend, &about).unwrap(),
        tol,
    );
    let what = "a bend on a bend";
    door(what, &back, &bend, (Torus, Torus), RimDoor::Junction);
    let volume = topo::test_support::pinned_volume("the bend", &bend, tol).volume;
    never_wrong(what, &back, &bend, 2.0 * volume);
}

/// **Two tubes about one axis that touch at their rim meet there alone**, as an
/// ogee's do: a barrel's wall, whose tube bulges out over the rim's radius, and
/// a waist's, whose tube is outside it, each under a shoulder that turns in and
/// a bell that flares out. The tubes touch from outside or one within the other,
/// and each upper body is whole and a third of a turn. Each unites at the
/// parts' volumes in either order, and leaves nothing open. Red where the pose
/// has no reading of two tori.
#[test]
fn two_tubes_about_one_axis_meet_at_their_rim_alone() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    // A profile from the rim, `(1, 0)`, along a tube of radius `r` centred
    // `r` inside the rim (`side` 1) or outside it (−1), to the height `h`.
    let arc = |side: f64, r: f64, h: f64| {
        let turn = (h / r).asin();
        let x = 1.0 - side * r * (1.0 - turn.cos());
        (x, side * (turn.abs() / 4.0).tan())
    };
    for (low, side, r) in [("a barrel", 1.0, 0.4), ("a waist", -1.0, 0.5)] {
        let (x, bulge) = arc(side, r, -0.3);
        let below = body(
            low,
            vec![
                p(0.0, -0.3, 0.0),
                p(x, -0.3, bulge),
                p(1.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
            ],
            Revolution::Full,
        );
        for (up, side, r) in [("a shoulder", 1.0, 0.35), ("a bell", -1.0, 0.45)] {
            let (x, bulge) = arc(side, r, 0.3);
            for turn in [Revolution::Full, Revolution::Partial(2.0)] {
                let above = body(
                    up,
                    vec![
                        p(0.0, 0.0, 0.0),
                        p(1.0, 0.0, bulge),
                        p(x, 0.3, 0.0),
                        p(0.0, 0.3, 0.0),
                    ],
                    turn,
                );
                let what = format!("{up} on {low}, {turn:?}");
                door(&what, &below, &above, (Torus, Torus), RimDoor::AloneAtRim);
                for (x, y) in [(&below, &above), (&above, &below)] {
                    let record = geom_core::k_stats::Bracket::open();
                    assert!(topo::union(x, y, tol).is_ok(), "{what}: unites");
                    let open = record.finish().escalations;
                    assert!(open.is_empty(), "{what}: left open: {open:?}");
                }
                let (va, vb) = (volume(&below), volume(&above));
                for r in outcome(&below, &above) {
                    let v = r.unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
                    assert!((v - va - vb).abs() <= 1e-9 * v, "{what}: {v}");
                }
            }
        }
    }
}

/// **A tube that runs round and back to the rim makes no wrong body**: a ring of
/// tube radius 0.35 that leaves the rim upward and comes round to a thin wedge cut
/// just under it, inside what it stands on, so its last stretch runs within `ε` of
/// the lower wall. How far a face runs is not asked where the
/// two carriers are said to meet at the rim alone. On a barrel, whose tube is
/// 0.4, and on a rod. Each union is the lower body and the ring's upper half, or
/// refuses.
#[test]
fn a_tube_that_comes_round_to_the_rim_makes_no_wrong_body() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    let turn = (0.38_f64 / 0.4).asin();
    let foot = 1.0 - 0.4 * (1.0 - turn.cos());
    let barrel = body(
        "the barrel",
        vec![
            p(0.0, -0.38, 0.0),
            p(foot, -0.38, (turn / 4.0).tan()),
            p(1.0, 0.0, 0.0),
            p(0.0, 0.0, 0.0),
        ],
        Revolution::Full,
    );
    let (r, centre) = (0.35, 0.65);
    for slit in [1e-5, 1e-4, 1e-3, 1e-2, 0.1] {
        // A slit in the band is refused at the profile.
        if r * slit < 20.0 * tol.eps() {
            continue;
        }
        // Half way round, and round to the slit.
        let rest = (PI - slit) / 4.0;
        let end = (centre + r * f64::cos(slit), -r * f64::sin(slit));
        let ring = body(
            "the ring",
            vec![
                p(1.0, 0.0, (PI / 4.0).tan()),
                p(centre - r, 0.0, rest.tan()),
                p(end.0, end.1, 0.0),
                p(0.9, 0.0, 0.0),
            ],
            Revolution::Full,
        );
        let upper = 2.0 * PI * centre * PI * r * r / 2.0;
        for (what, below) in [("a barrel", &barrel), ("a rod", &rod())] {
            let what = format!("a ring slit by {slit} on {what}");
            never_wrong(&what, below, &ring, volume(below) + upper);
        }
    }
}

/// **Two tubes of almost one radius are one surface, or refuse, or meet at their
/// rim alone**: a barrel under a shoulder whose tube is wider or narrower than its
/// own by a part of `ε` to a thousand `ε`, one within the other. Of one radius
/// they are one carrier. Between, from a part of `ε` to some twenty, the union
/// refuses: how the two walls stand is in the band, and the author is told which
/// reading and by how much. From fifty `ε` on the pair is claimed, though the two
/// circles run within `ε` of each other for centimetres past the rim, and no
/// union is a wrong body. Red where the near pairs are claimed by their rim.
#[test]
fn two_tubes_of_almost_one_radius_make_no_wrong_body() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    let arc = |r: f64, h: f64| {
        let turn = (h / r).asin();
        (1.0 - r * (1.0 - turn.cos()), (turn.abs() / 4.0).tan())
    };
    let (x, bulge) = arc(0.4, -0.3);
    let below = body(
        "the barrel",
        vec![
            p(0.0, -0.3, 0.0),
            p(x, -0.3, bulge),
            p(1.0, 0.0, 0.0),
            p(0.0, 0.0, 0.0),
        ],
        Revolution::Full,
    );
    for by in [0.0, 0.5, 5.0, 50.0, 1e3] {
        for by in [by, -by] {
            let (x, bulge) = arc(0.4 + by * tol.eps(), 0.3);
            let above = body(
                "the shoulder",
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 0.0, bulge),
                    p(x, 0.3, 0.0),
                    p(0.0, 0.3, 0.0),
                ],
                Revolution::Full,
            );
            let what = format!("a tube {by} eps wider");
            let claimed = topo::boolean::rim_door(&below, &above, tol)
                .iter()
                .any(|(kinds, door)| *kinds == (Torus, Torus) && *door == RimDoor::AloneAtRim);
            assert_eq!(claimed, by.abs() >= 50.0, "{what}");
            never_wrong(&what, &below, &above, volume(&below) + volume(&above));
        }
    }
}

/// **A ball on a cone meets it at their rim alone**: both of the cone's nappes
/// touch the ball there and nowhere else, so the junction is read as a rod's
/// is. A cone narrowing up and one widening, with a zone of the ball whose
/// sphere leaves the rim along the cone, whole and a third of a turn: each
/// unites at the parts' volumes in either order, and leaves nothing open. Red
/// where a cone claims nothing.
#[test]
fn a_ball_on_a_cone_meets_it_at_the_rim_alone() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    for lean in [0.3, -0.3] {
        // The cone's radius falls by `lean` a unit up, so the ball's centre is
        // that far under the rim.
        let cone = body(
            "the cone",
            vec![
                p(0.0, -0.8, 0.0),
                p(1.0 + 0.8 * lean, -0.8, 0.0),
                p(1.0, 0.0, 0.0),
                p(0.0, 0.0, 0.0),
            ],
            Revolution::Full,
        );
        let radius = 1.0_f64.hypot(lean);
        let (from, to) = ((lean / radius).asin(), ((0.5 + lean) / radius).asin());
        let zone = |turn| {
            body(
                "the zone",
                vec![
                    p(0.0, 0.0, 0.0),
                    p(1.0, 0.0, ((to - from) / 4.0).tan()),
                    p(radius * to.cos(), 0.5, 0.0),
                    p(0.0, 0.5, 0.0),
                ],
                turn,
            )
        };
        for (what, turn) in [
            ("whole", Revolution::Full),
            ("a third", Revolution::Partial(2.0)),
        ] {
            let zone = zone(turn);
            let what = format!("a {what} zone on a cone leaning {lean}");
            door(&what, &cone, &zone, (Cone, Sphere), RimDoor::AloneAtRim);
            for (x, y) in [(&cone, &zone), (&zone, &cone)] {
                let record = geom_core::k_stats::Bracket::open();
                assert!(topo::union(x, y, tol).is_ok(), "{what}: unites");
                let open = record.finish().escalations;
                assert!(open.is_empty(), "{what}: left open: {open:?}");
            }
            let (va, vb) = (volume(&cone), volume(&zone));
            for r in outcome(&cone, &zone) {
                let v = r.unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
                assert!((v - va - vb).abs() <= 1e-9 * v, "{what}: {v}");
            }
        }
    }
}

/// **A wall that runs on past the rim beside what stands on it makes no wrong
/// body**: a rod with a quarter notch down to `y = 0`, and a third of that turn
/// of a ball or a bell standing in the notch, its radius the rod's to within
/// `0.9 ε`. The rod's wall goes on up beside it, to one radius or to where the
/// two walls, a hair apart in radius, still stand within the zero of each other
/// (`√(2δ)` up, at 0.3 and 0.9 of it) or just past that. Clear of the notch's
/// sides each builds the two volumes' sum or refuses, the same in either order;
/// flush with one of them it refuses or is right. Clear of them, the bell builds
/// beside the high wall and the ball beside the one 0.3 of the stretch up. Red
/// where an edge's own wall alone is asked how the edge leaves the rim, or the
/// junction holds no side for the bell.
#[test]
fn a_wall_past_the_rim_beside_what_stands_on_it_makes_no_wrong_body() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    for off in [0.0, 0.9, -0.9] {
        let r = 1.0 + off * tol.eps();
        let near = (2.0 * f64::max(off.abs(), 0.5) * tol.eps()).sqrt();
        for (up, builds) in [
            (1.0, "bell"),
            (0.3 * near, "ball"),
            (0.9 * near, ""),
            (1.1 * near, ""),
        ] {
            let tall = body(
                "the tall rod",
                vec![
                    p(0.0, -2.0, 0.0),
                    p(1.0, -2.0, 0.0),
                    p(1.0, up, 0.0),
                    p(0.0, up, 0.0),
                ],
                Revolution::Full,
            );
            let notch = body(
                "the notch",
                vec![
                    p(0.0, 0.0, 0.0),
                    p(3.0, 0.0, 0.0),
                    p(3.0, 2.0, 0.0),
                    p(0.0, 2.0, 0.0),
                ],
                Revolution::Partial(PI / 2.0),
            );
            let rod = match topo::subtract(&tall, &notch, tol) {
                Ok(BooleanResult::Body(b)) => b.body,
                other => panic!("the notched rod builds: {other:?}"),
            };
            for (kind, outline) in [
                (
                    "ball",
                    vec![p(0.0, 0.0, 0.0), p(r, 0.0, q()), p(0.0, r, 0.0)],
                ),
                (
                    "bell",
                    vec![
                        p(0.0, 0.0, 0.0),
                        p(r, 0.0, -q()),
                        p(r + BELL_RHO, BELL_RHO, 0.0),
                        p(0.0, BELL_RHO, 0.0),
                    ],
                ),
            ] {
                let third = body(kind, outline, Revolution::Partial(PI / 3.0));
                for (place, by) in [("flush", 0.0), ("clear", PI / 12.0)] {
                    let top = if by == 0.0 {
                        third.clone()
                    } else {
                        turned(&third, by)
                    };
                    let want = volume(&rod) + volume(&top);
                    let what = format!("a {kind} {off} of the zero out, {place}, a wall {up:e} up");
                    let got = outcome(&rod, &top);
                    for r in &got {
                        match r {
                            Ok(v) => {
                                assert!((v - want).abs() <= 1e-6 * want, "{what}: {v} vs {want}")
                            }
                            Err(e) => assert!(e.starts_with("REFUSED"), "{what}: {e}"),
                        }
                    }
                    assert_eq!(
                        got[0].is_ok(),
                        got[1].is_ok(),
                        "{what}: alike in either order"
                    );
                    if builds == kind && place == "clear" {
                        assert!(got[0].is_ok(), "{what}: builds: {got:?}");
                    }
                }
            }
        }
    }
}

/// Two bodies of these volumes that touch and do not overlap part under every
/// other operation: each difference is its minuend whole, and each ∩ empty.
#[track_caller]
fn parts_whole(what: &str, (a, va): (&AtRestBody<f64>, f64), (b, vb): (&AtRestBody<f64>, f64)) {
    for (op, r, want) in [
        ("a ∖ b", topo::subtract(a, b, Tol::witness()), va),
        ("b ∖ a", topo::subtract(b, a, Tol::witness()), vb),
    ] {
        let Ok(BooleanResult::Body(bb)) = r else {
            panic!("{what}, {op}: builds: {:?}", r.map(|_| ()));
        };
        assert_eq!(bb.body.solids().count(), 1, "{what}, {op}: one solid");
        assert_eq!(
            topo::validate_geometric(&bb.body, Tol::witness()),
            Ok(()),
            "{what}, {op}: tier 3"
        );
        assert_eq!(
            topo::validate_pseudomanifold(&bb.body, bb.contacts(), Tol::witness()),
            Ok(()),
            "{what}, {op}: tier 3′"
        );
        let at_rest = topo::test_support::finished(what, bb.body, Tol::witness());
        let v = topo::test_support::pinned_volume(what, &at_rest, Tol::witness()).volume;
        assert!(
            (v - want).abs() <= 1e-9 * want,
            "{what}, {op}: the minuend whole: {v} vs {want}"
        );
    }
    for (op, r) in [
        ("a ∩ b", topo::intersect(a, b, Tol::witness())),
        ("b ∩ a", topo::intersect(b, a, Tol::witness())),
    ] {
        assert!(
            matches!(r, Ok(BooleanResult::Empty)),
            "{what}, {op}: empty: {:?}",
            r.map(|_| ())
        );
    }
}

/// **Every junction on the rim parts under ∖ and ∩**, in both member
/// orders: the two bodies share only the rim (and the cap's disc), so each
/// difference is its minuend whole, at tier 3 and 3′, and each ∩ is empty.
/// The no-crossings path answers the walls' junction by its own arm: the
/// two carriers are coaxial and tangent along the rim alone
/// (`topo` `section_cert::lone_tangent_parallel`).
#[test]
fn every_junction_on_the_rim_parts_under_subtract_and_intersect() {
    let unit = 2.0 * PI;
    let half = 2.0 / 3.0 * PI;
    let rows = [
        ("half ball", rod(), unit, half_ball(), half),
        ("quarter ball", rod(), unit, quarter_ball(), PI / 6.0),
        ("flare", rod(), unit, flare(), flare_volume()),
        ("bell", rod(), unit, bell(), bell_volume()),
        ("bowl and bell", bowl(), half, bell(), bell_volume()),
    ];
    for (what, a, va, b, vb) in &rows {
        parts_whole(what, (a, *va), (b, *vb));
    }
}

/// **A rim whose end stands off the ball in band refuses typed**: a sector
/// of the rod whose corner stands `0.9ε` outside the rim, under a half ball
/// `0.9ε` narrower than the rod. The rim's arc lies on the sphere to within
/// the band, and its end at the corner stands `1.8ε` off it. The mirrored
/// pose has the corner inside the rim and the ball wider.
///
/// Red (a panic in `topo`'s `Held::check`) where an end of a covered arc is
/// held on the partner's face as constructed there.
/// Pinned red at every ε since PR 11156, escalated on the covered vertex: `work/boxfinish/two-rows-a-join-of-pairs-that-move-nothing-turned-red.md`.
#[test]
fn a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way",
        &["Coincidence(VertexOnCoveredFace, Spent(Junction))"],
        a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way_row,
    );
}

fn a_sector_with_its_corner_off_the_rim_refuses_a_half_ball_off_it_the_other_way_row() {
    use geom_core::{Affine3, Point3, Vec3};
    let tol = Tol::witness();
    for off in [0.9 * tol.eps(), -0.9 * tol.eps()] {
        let at = |r: f64, t: f64| p(r * f64::cos(t), r * f64::sin(t), 0.0);
        let outline = vec![at(1.0 + off, 0.5), at(6.0, 0.5), at(6.0, 1.9), at(6.0, 3.3)];
        let wedge = sweep::test_support::prism_at(outline, -3.0, 3.7, tol);
        let upright = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), -PI / 2.0);
        let wedge = topo::transform_rigid(
            &finished("the wedge", wedge, tol),
            &geom_core::test_support::rigid(&upright, tol),
        )
        .unwrap();
        // The wedge first: the sector keeps the wedge's corner.
        let sector = match topo::intersect(&finished("the wedge", wedge, tol), &rod(), tol) {
            Ok(BooleanResult::Body(b)) => b.body,
            other => panic!("the sector builds: {other:?}"),
        };
        let r = 1.0 - off;
        let ball = body(
            "the ball",
            vec![p(0.0, 0.0, 0.0), p(r, 0.0, q()), p(0.0, r, 0.0)],
            Revolution::Full,
        );
        let answer = topo::union(&sector, &ball, tol);
        assert!(
            matches!(
                answer,
                Err(topo::BooleanError::Escalated(asked)) if matches!(asked.decision(), topo::BooleanDecision::Containment { .. })
            ),
            "the corner {off:e} off the rim: {answer:?}"
        );
    }
}

/// The polygon or circle of `v` in the plane `z = -3`, extruded to `z = 3`.
fn across(what: &str, v: &[(Point2<f64>, f64)]) -> AtRestBody<f64> {
    let foot = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, -3.0)).unwrap();
    let outline = vec![profile::test_support::bulge_loop(v.to_vec())];
    let plane = profile::SketchPlane::from_frame(foot);
    let tol = Tol::witness();
    finished(what, extruded(plane, outline, 6.0, tol), tol)
}

/// The rod less `cut`.
fn cut_rod(cut: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::subtract(&rod(), cut, Tol::witness()) {
        Ok(BooleanResult::Body(b)) => {
            topo::test_support::finished("the cut rod", b.body, Tol::witness())
        }
        other => panic!("the cut rod builds: {other:?}"),
    }
}

/// The rod cut off below by the plane through `(1, -d)` and `(-1, -d - 2s)`:
/// its wall ends below on an ellipse, `d` under the rim at the nearest, and it
/// holds `π(d + s)`.
fn slanted_rod(d: f64, s: f64) -> AtRestBody<f64> {
    let y = |x: f64| -d + s * (x - 1.0);
    cut_rod(&across(
        "the slant cut",
        &[
            p(-3.0, y(-3.0), 0.0),
            p(-3.0, -9.0, 0.0),
            p(3.0, -9.0, 0.0),
            p(3.0, y(3.0), 0.0),
        ],
    ))
}

/// **A rod whose far end is cut on a slant unions with what is built on its
/// cap**, at the closed form in either order: its wall has an ellipse for an
/// edge, which does not meet the rim, from a rod's length off to `10⁴ ε`. Red
/// where an ellipse beside a rim is a curve that the rim's reading does not
/// place: no junction is glued, and the union refuses.
#[test]
fn a_rod_cut_on_a_slant_unions_with_a_body_on_its_cap() {
    let ball = 2.0 / 3.0 * PI;
    let near = 1e4 * Tol::witness().eps();
    for (d, s) in [(1.0, 0.3), (0.1, 0.05), (near, 0.3)] {
        let rod = slanted_rod(d, s);
        let mut tops = vec![
            ("half ball", half_ball(), Sphere, ball, RimDoor::AloneAtRim),
            (
                "quarter ball",
                quarter_ball(),
                Sphere,
                ball / 4.0,
                RimDoor::AloneAtRim,
            ),
        ];
        if d > near {
            tops.push(("bell", bell(), Torus, bell_volume(), RimDoor::AloneAtRim));
        }
        for (what, top, wall, volume, glued) in &tops {
            let what = format!("{what}, {d:e} under the rim");
            door(&what, &rod, top, (Cylinder, *wall), *glued);
            let want = PI * (d + s) + volume;
            for r in outcome(&rod, top) {
                let v = r.unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
                assert!(
                    (v - want).abs() <= 1e-8 * want,
                    "{what}: {v} against {want}"
                );
            }
        }
    }
}

/// How far off the rim a cut of [`a_cut_near_the_rim_is_off_the_other_wall`]
/// ends: `3ε` off the other body's wall, and far past the band from the rim.
fn beside() -> f64 {
    (6.0 * Tol::witness().eps()).sqrt()
}

/// **A cut that ends near the rim is off the other body's wall, however near**:
/// a half ball less a wedge whose floor falls towards the rim, less all past a
/// leaning plane that clears the rim, a rod less a wedge under the rim, and a rod
/// cut on a slant below it. Each cut's corner stands [`beside`] the rim, in band
/// of the other body's wall, and turned against the seams. All six operations build at the closed form, since the two walls meet
/// at the rim alone, and a union leaves no end's distance from the other wall
/// open. Red where an end off the rim is read by that distance.
#[test]
fn a_cut_near_the_rim_is_off_the_other_wall() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    let d = beside();
    let cut_ball = |cut: &AtRestBody<f64>| match topo::subtract(&half_ball(), cut, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the cut ball builds: {other:?}"),
    };
    let floor = [
        p(0.6, d + 0.2, 0.0),
        p(1.5, d - 0.25, 0.0),
        p(1.5, 2.0, 0.0),
        p(0.6, 2.0, 0.0),
    ];
    let lean = [
        p(2.0 + d, -1.0, 0.0),
        p(4.0, -1.0, 0.0),
        p(4.0, 2.0, 0.0),
        p(d - 1.0, 2.0, 0.0),
    ];
    let under = [
        p(0.6, -d - 0.2, 0.0),
        p(0.6, -0.9, 0.0),
        p(1.5, -0.9, 0.0),
        p(1.5, 0.25 - d, 0.0),
    ];
    let rows = [
        (
            "a wedge off the ball",
            rod(),
            cut_ball(&across("a wedge", &floor)),
        ),
        (
            "a dimple in the ball",
            rod(),
            cut_ball(&across("a dimple", &lean)),
        ),
        (
            "a wedge off the rod",
            cut_rod(&across("a wedge", &under)),
            half_ball(),
        ),
        ("a slant under the rod", slanted_rod(d, 0.3), half_ball()),
    ];
    for (what, below, above) in rows {
        let above = turned(&above, 0.7);
        let (va, vb) = (volume(&below), volume(&above));
        for r in outcome(&below, &above) {
            let v = r.unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
            assert!((v - va - vb).abs() <= 1e-8 * v, "{what}: {v}");
        }
        parts_whole(what, (&below, va), (&above, vb));
        let bracket = geom_core::k_stats::Bracket::open();
        assert!(topo::union(&below, &above, tol).is_ok(), "{what}");
        for open in bracket.finish().escalations {
            let read = open.predicate().to_string();
            assert!(!read.starts_with("topo::VertexFaceRead"), "{what}: {read}");
        }
    }
}

/// **A wall raised past the rim beside a ball is off the ball's surface**: a rod
/// whose wall ends on the rim under a part turn of a ball, and past the ball's
/// two sides goes on up to where it stands `0.9ε` off the ball's sphere. The rim
/// is glued where the two share it, and the raised wall's corners are on neither
/// the rim nor the ball. All six operations build at the closed form.
#[test]
fn a_wall_raised_beside_a_ball_ends_off_its_surface() {
    let tol = Tol::witness();
    let volume = |b: &AtRestBody<f64>| topo::test_support::pinned_volume("a part", b, tol).volume;
    let up = (1.8 * tol.eps()).sqrt();
    let turned_up = |foot: f64, wide: f64, top: f64| {
        vec![
            p(0.0, foot, 0.0),
            p(wide, foot, 0.0),
            p(wide, top, 0.0),
            p(0.0, top, 0.0),
        ]
    };
    let tall = body("the tall rod", turned_up(-2.0, 1.0, up), Revolution::Full);
    let over = body(
        "what is cut",
        turned_up(0.0, 3.0, 2.0),
        Revolution::Partial(2.5),
    );
    let rod = match topo::subtract(&tall, &over, tol) {
        Ok(BooleanResult::Body(b)) => b.body,
        other => panic!("the rod builds: {other:?}"),
    };
    let ball = body(
        "a part of the ball",
        vec![p(0.0, 0.0, 0.0), p(1.0, 0.0, q()), p(0.0, 1.0, 0.0)],
        Revolution::Partial(2.0),
    );
    let ball = turned(&ball, 0.3);
    let what = "the raised wall";
    door(what, &rod, &ball, (Cylinder, Sphere), RimDoor::AloneAtRim);
    let (va, vb) = (volume(&rod), volume(&ball));
    for r in outcome(&rod, &ball) {
        let v = r.unwrap_or_else(|e| panic!("{what}: the union builds: {e}"));
        assert!((v - va - vb).abs() <= 1e-9 * v, "{v}");
    }
    parts_whole(what, (&rod, va), (&ball, vb));
}

/// **A rod whose far end is cut by a cylinder across it glues a junction on its
/// cap**: the wall has a spline for an edge, which does not meet the rim. Red
/// as [`a_rod_cut_on_a_slant_unions_with_a_body_on_its_cap`].
#[test]
fn a_rod_cut_by_a_cylinder_across_it_glues_a_junction_on_its_cap() {
    let rod = cut_rod(&across(
        "the cross cut",
        &[p(-1.5, -2.5, 1.0), p(1.5, -2.5, 1.0)],
    ));
    for (what, top, wall, glued) in [
        ("half ball", half_ball(), Sphere, RimDoor::AloneAtRim),
        ("bell", bell(), Torus, RimDoor::AloneAtRim),
    ] {
        door(what, &rod, &top, (Cylinder, wall), glued);
    }
}

/// **A face that runs over its rim along a long arc is no junction there,
/// however the rim leans.** A ring of radius `5000 ε` whose rounded top comes in
/// flat to its hole, and a peg in the hole. The peg's top ends on the ring's
/// rim over `50°` of it, and beside that runs out over the rim both ways, its
/// far edge an arc of radius `10⁹ ε` through the hole's middle. So over part of
/// the rim the peg's top does not end there, and nothing glues. The peg leans
/// about the arc's chord by up to `9e-5`, which takes no point of the rim off
/// its top by the zero. Red where the arc's two meetings with the rim are lost,
/// as they are to a reader that takes the two for circles across each other's
/// planes: the door then glues a junction.
#[test]
fn a_top_running_out_over_a_small_leaning_rim_is_no_junction() {
    let far = 1e9 * Tol::witness().eps();
    let r = 5e-6 * far;
    let ring = body(
        "the ring",
        vec![
            p(r, -0.5 * r, 0.0),
            p(1.5 * r, -0.5 * r, q()),
            p(r, 0.0, 0.0),
        ],
        Revolution::Full,
    );
    let on_rim = |deg: f64| Point2::new(r * deg.to_radians().cos(), r * deg.to_radians().sin());
    let (half, over) = (5e-3_f64, 0.2 * r);
    let sag = half * half / 2.0 * far;
    let bulge = -(half.asin() / 2.0).tan();
    let half = half * far;
    let outline = [
        p(-half, -sag, bulge),
        p(half, -sag, 0.0),
        p(half, over, 0.0),
        p(0.4 * r, over, 0.0),
        (on_rim(30.0), (50.0_f64.to_radians() / 4.0).tan()),
        (on_rim(80.0), 0.0),
        p(0.0, over, 0.0),
        p(-half, over, 0.0),
    ];
    for lean in [0.0, 5e-5, 9e-5] {
        for along in [1.0, -1.0] {
            let up = Vec3::new(f64::sin(lean), f64::cos(lean), 0.0);
            let foot = geom_core::Point3::origin() - up * r;
            let frame = geom_core::RigidMotion::squared(foot, up, Vec3::new(0.0, 0.0, along));
            let peg = finished(
                "the peg",
                extruded(
                    profile::SketchPlane::from_frame(frame),
                    vec![profile::test_support::bulge_loop(outline.to_vec())],
                    r,
                    Tol::witness(),
                ),
                Tol::witness(),
            );
            let what = format!("leaning {lean:e}, along {along}");
            door(&what, &ring, &peg, (Torus, Plane), RimDoor::Unrouted);
            door(&what, &peg, &ring, (Plane, Torus), RimDoor::Unrouted);
        }
    }
}

/// **The door reads a rim over a box as it does at every member of it**: the
/// rod, its length in a box of no width and in one a tenth of `ε` wide, with a
/// half ball and with a bell on its cap, in either order. Every edge that ends
/// on the rim ends at the rim's own seam, where two cuts are one place and an
/// angle of the circle's own frame is on either side of its branch. Red where
/// a cut's angle is read there: the rim's reading is then left undecided, and
/// nothing is glued.
#[test]
fn a_rims_reading_decides_over_a_box() {
    let tol = Tol::witness();
    let i = Interval::from_f64;
    let turned = |what: &str, verts: Vec<(Interval, Interval, f64)>| {
        let verts = verts.into_iter().map(|(x, y, b)| (Point2::new(x, y), i(b)));
        let raw = revolved_about_y_at::<Interval>(verts.collect(), Revolution::Full, tol);
        topo::test_support::finished(what, raw, tol)
    };
    let half_ball = turned(
        "the half ball",
        vec![
            (i(0.0), i(0.0), 0.0),
            (i(1.0), i(0.0), q()),
            (i(0.0), i(1.0), 0.0),
        ],
    );
    let bell = turned(
        "the bell",
        vec![
            (i(0.0), i(0.0), 0.0),
            (i(1.0), i(0.0), -q()),
            (i(1.5), i(0.5), 0.0),
            (i(0.0), i(0.5), 0.0),
        ],
    );
    for width in [0.0, 0.1 * tol.eps()] {
        let deep = Interval::from_bounds(-2.0, -2.0 + width);
        let rod = turned(
            "the rod",
            vec![
                (i(0.0), deep, 0.0),
                (i(1.0), deep, 0.0),
                (i(1.0), i(0.0), 0.0),
                (i(0.0), i(0.0), 0.0),
            ],
        );
        for (what, top, wall, glued) in [
            ("half ball", &half_ball, Sphere, RimDoor::AloneAtRim),
            ("bell", &bell, Torus, RimDoor::AloneAtRim),
        ] {
            let what = format!("{what}, a box {width:e} wide");
            door(&what, &rod, top, (Cylinder, wall), glued);
            door(&what, top, &rod, (wall, Cylinder), glued);
        }
    }
}

/// **Two walls whose rims are one circle within the zero glue, though their
/// vertices on it stand in band of each other**: a half ball 0.7 of the zero
/// wider than the rod, turned 0.8 of the zero along the rim. The gap between
/// the two seams is 1.06 zeros, and along the rim 0.8. Red where two cuts are
/// compared as they stand and not where on the rim they are.
#[test]
fn a_half_ball_wider_and_turned_within_the_zero_glues_a_junction() {
    let tol = Tol::witness();
    let r = 1.0 + 0.7 * tol.eps();
    let ball = body(
        "the wider half ball",
        vec![p(0.0, 0.0, 0.0), p(r, 0.0, q()), p(0.0, r, 0.0)],
        Revolution::Full,
    );
    let turn = geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::origin(),
        Vec3::unit_y(),
        0.8 * tol.eps(),
    );
    let turn = geom_core::test_support::rigid(&turn, tol);
    let ball = finished(
        "the turned half ball",
        topo::transform_rigid(&ball, &turn).unwrap(),
        tol,
    );
    door(
        "rod first",
        &rod(),
        &ball,
        (Cylinder, Sphere),
        RimDoor::AloneAtRim,
    );
    door(
        "ball first",
        &ball,
        &rod(),
        (Sphere, Cylinder),
        RimDoor::AloneAtRim,
    );
}

/// **An edge of a face is read against the circle that face ends on**, so a
/// junction is one in either order. Half a collar with a rounded top, and in
/// its bore a peg with a half-round nose on the rim and a straight bar behind
/// it that runs out over the collar's circle, up to 40 radii each way. The peg
/// leans by 0.8 of the zero over the rim: the collar's circle then leans out of
/// the peg's top, where the bar is, by many times the zero. Red where the bar's
/// edges are read against the collar's circle.
#[test]
fn a_bar_behind_a_leaning_rim_glues_a_junction_in_either_order() {
    let tol = Tol::witness();
    let r = 5e6 * tol.eps();
    let collar = body(
        "the half collar",
        vec![
            p(r, -0.5 * r, 0.0),
            p(1.5 * r, -0.5 * r, q()),
            p(r, 0.0, 0.0),
        ],
        Revolution::Partial(PI),
    );
    for bar in [1.5, 5.0, 40.0] {
        let outline = [
            (1.0, 0.0, 1.0),
            (-1.0, 0.0, 0.0),
            (-0.5, -0.4, 0.0),
            (-bar, -0.4, 0.0),
            (-bar, -0.8, 0.0),
            (bar, -0.8, 0.0),
            (bar, -0.4, 0.0),
            (0.5, -0.4, 0.0),
        ]
        .map(|(x, y, bulge)| p(r * x, r * y, bulge));
        for lean in [0.0, 0.25, 0.8] {
            let (sin, cos) = (lean * tol.eps() / r).sin_cos();
            let up = Vec3::new(sin, cos, 0.0);
            let foot = geom_core::Point3::origin() - up * r;
            let frame = geom_core::RigidMotion::squared(foot, up, Vec3::new(cos, -sin, 0.0));
            let peg = finished(
                "the peg",
                extruded(
                    profile::SketchPlane::from_frame(frame),
                    vec![profile::test_support::bulge_loop(outline.to_vec())],
                    r,
                    tol,
                ),
                tol,
            );
            let what = format!("a bar of {bar} radii, leaning {lean} of the zero");
            // The pose is read over where the two faces can meet, and at the most
            // lean it is in band there: a junction, and nothing said of the
            // carriers.
            let glued = if lean < 0.5 {
                RimDoor::AloneAtRim
            } else {
                RimDoor::Junction
            };
            // The two walls the junction is of, and no other pair: at the
            // most lean a wall across the rim is in band of the collar's.
            for (x, y, walls) in [
                (&collar, &peg, (Torus, Plane)),
                (&peg, &collar, (Plane, Torus)),
            ] {
                let mut read = topo::boolean::rim_door(x, y, tol);
                read.retain(|(kinds, _)| *kinds == walls);
                assert_eq!(read, [(walls, glued)], "{what}, {walls:?}");
            }
        }
    }
}
