//! **An offset that carries two moved planes' meeting line into another
//! region of a curved wall refuses typed**
//! (`offset_axial::meeting_lines_hold`).
//!
//! The fat klein elbow — the disc of `r = 0.5` revolved a quarter turn
//! about a spine of `R = 1.2` — offset outward by `d`: its two moved
//! caps meet in a line parallel to the axis, `d√2` from it, on the far
//! side of the axis from the wedge. Once `d√2 > R − r − d`
//! (`d > 0.7/(1 + √2) ≈ 0.2899`) that line has left the grown tube's
//! hole for the tube itself, and the true offset gains an edge along it
//! and a second region on each cap plane; every corner and edge still
//! solves locally, and the door used to return the operand's census, a
//! strict subset of the offset. A refusal's `clearance` is the moved
//! line's distance from the axis less the boundary radius it crossed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, Interval, Point2, Real, Tol, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, ReplaceFaceError};

use crate::common::charts::hollow_moves;
use crate::common::interval::{iv, p2, v2};
use crate::common::torus_walls::{klein_elbow, vessel_quarter};
use sweep::test_support::finished;

const SPINE: f64 = 1.2;
const TUBE: f64 = 0.5;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("band")
}

fn disc(r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-r, 0.0), 1.0),
        (Point2::new(r, 0.0), 1.0),
    ])
}

fn fat_elbow() -> Body<f64> {
    klein_elbow(vec![disc(TUBE)])
}

/// The fat elbow's moved caps' meeting line, `d√2` out, less the grown
/// tube's inner boundary radius `R − r − d`.
fn past_the_hole(d: f64) -> f64 {
    d * 2.0_f64.sqrt() - (SPINE - TUBE - d)
}

/// `body` offset by `d` along every chart, away from the material, at
/// the door; the body is untouched on a refusal, which the census read
/// after it checks.
fn grown<T: geom_core::Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    d: T,
) -> (Body<T>, Result<(), ReplaceFaceError<T>>) {
    let mut out = body.clone();
    let result =
        topo::offset_charts_together(&mut out, &hollow_moves(body, -d), band(), tol()).map(|_| ());
    (out, result)
}

fn census<T: Real>(body: &Body<T>) -> (usize, usize, usize) {
    (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    )
}

fn is_plane(body: &Body<f64>, face: topo::FaceKey) -> bool {
    matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. }))
}

/// One refusing row: the variant, two distinct planes and a curved wall
/// named, the clearance the closed form gives, and the body left as it
/// was.
fn refuses(what: &str, body: &Body<f64>, d: f64, want: f64) {
    let (after, result) = grown(body, d);
    match result {
        Err(ReplaceFaceError::TogetherAxialMeetingLine {
            caps,
            wall,
            clearance,
        }) => {
            assert!(
                caps[0] != caps[1] && is_plane(body, caps[0]) && is_plane(body, caps[1]),
                "{what}: two distinct planes are named, got {caps:?}"
            );
            assert!(
                matches!(
                    body.face_surface(wall),
                    Ok(geom::Surface::Torus { .. } | geom::Surface::Cylinder { .. })
                ),
                "{what}: the wall named is the curved wall, got {:?}",
                body.face_surface(wall)
            );
            assert!(
                (clearance - want).abs() <= 1e-12,
                "{what}: the clearance is the closed form's {want}, got {clearance}"
            );
        }
        other => panic!("{what}: an offset of {d} refuses TogetherAxialMeetingLine, got {other:?}"),
    }
    assert_eq!(
        census(&after),
        census(body),
        "{what}: a refusal leaves the body as it was"
    );
}

/// **d ∈ {0.30, 0.32, 0.34}, one call each: the meeting line is inside
/// the grown tube, and the door refuses** — where it used to build the
/// operand's 4 faces, 6 edges and 4 vertices. Goes red if the detector
/// stops reading the cap pair against the tube.
#[test]
fn the_fat_elbow_grown_past_its_caps_meeting_line_refuses_typed() {
    let elbow = fat_elbow();
    for d in [0.30, 0.32, 0.34] {
        assert!(past_the_hole(d) > 0.0, "the row's own premise at d = {d}");
        refuses(&format!("d = {d}"), &elbow, d, past_the_hole(d));
    }
}

/// **The same total reached in two calls refuses at the second.** The
/// first call's body (caps standing `0.2` beside the axis, their meeting
/// line `0.2√2` from it and no edge's image) passes the gate and builds;
/// the second carries that line `0.32√2` out, inside the tube.
#[test]
fn the_fat_elbow_grown_in_two_calls_refuses_at_the_second() {
    let (once, first) = grown(&fat_elbow(), 0.2);
    first.unwrap_or_else(|e| panic!("the first call builds, got {e:?}"));
    refuses("0.2 then 0.12", &once, 0.12, past_the_hole(0.32));
}

/// **Just short of the threshold the elbow still builds**, the line
/// `0.096` short of the tube, with the operand's census — the topology
/// the true offset still has. Goes red if the detector refuses a line
/// that stays in its region.
#[test]
fn the_fat_elbow_grown_short_of_the_threshold_builds() {
    let elbow = fat_elbow();
    assert!(past_the_hole(0.25) < -0.09, "the row's own premise");
    let (after, result) = grown(&elbow, 0.25);
    result.unwrap_or_else(|e| panic!("d = 0.25 builds, got {e:?}"));
    assert_eq!(
        census(&after),
        census(&elbow),
        "the census is the operand's"
    );
}

/// **At the threshold the line grazes the tube**, its clearance in the
/// band, and that refuses typed rather than building on a guessed side.
#[test]
fn the_fat_elbow_grown_to_the_threshold_refuses_on_the_graze() {
    let d = (SPINE - TUBE) / (1.0 + 2.0_f64.sqrt());
    assert!(past_the_hole(d).abs() < 1e-15, "the row's own premise");
    refuses("the graze", &fat_elbow(), d, past_the_hole(d));
}

/// The thin elbow: the disc of `r = 1` revolved 30° about a spine of
/// `R = 10`.
fn thin_elbow() -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![disc(1.0)])
        .validate(tol())
        .expect("the cross-section validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(10.0, 0.0),
            dir: Vec2::new(0.0, -1.0),
        },
        Revolution::Partial(-core::f64::consts::PI / 6.0),
        tol(),
    )
    .expect("the elbow revolves")
    .body
    .into_body()
}

/// **A line that crosses the whole tube in one offset refuses.** Grown
/// by 4, the thin elbow's caps meet `4/sin 15° ≈ 15.455` out, past the
/// grown tube's outer radius `15`: in the hole before and beyond the
/// tube after, so outside the tube in both poses, and the region read
/// is what sees it. It names the outer radius, the nearer one crossed.
#[test]
fn a_thin_elbow_whose_meeting_line_crosses_the_whole_tube_refuses() {
    let d = 4.0;
    let rho = d / (core::f64::consts::PI / 12.0).sin();
    refuses("the whole tube", &thin_elbow(), d, rho - (10.0 + 1.0 + d));
}

/// **The refusal is monotone in the offset on the thin elbow**: from
/// the first offset its meeting line leaves the hole (`d/sin 15° = 9 −
/// d`, `d ≈ 1.85`) it refuses at every larger one, through the tube and
/// beyond it, the enumeration running every quarter to `6`; every row
/// below the threshold builds.
#[test]
fn the_thin_elbows_refusal_never_goes_back_to_a_build() {
    let body = thin_elbow();
    let threshold = 9.0 / (1.0 + 1.0 / (core::f64::consts::PI / 12.0).sin());
    for step in 1..=24 {
        let d = f64::from(step) * 0.25;
        let (_, result) = grown(&body, d);
        if d < threshold - 0.01 {
            result.unwrap_or_else(|e| panic!("d = {d}, short of the hole's edge, builds: {e:?}"));
        } else if d > threshold + 0.01 {
            assert!(
                matches!(
                    result,
                    Err(ReplaceFaceError::TogetherAxialMeetingLine { .. })
                ),
                "d = {d}, past the hole's edge, refuses TogetherAxialMeetingLine: {result:?}"
            );
        }
    }
}

/// A square cross-section revolved a quarter turn about the spine: a
/// sector of a thick ring, two caps, two station planes, a bore of
/// radius `0.9` and an outer wall of `1.5`.
fn ring_sector() -> Body<f64> {
    let h = 0.3;
    klein_elbow(vec![bulge_loop(vec![
        (Point2::new(-h, -h), 0.0),
        (Point2::new(h, -h), 0.0),
        (Point2::new(h, h), 0.0),
        (Point2::new(-h, h), 0.0),
    ])])
}

/// **Not the elbow's own: a cylinder wall reads the same.** Grown by
/// `d`, the ring sector's caps meet `d√2` out and the bore shrinks to
/// `0.9 − d`: past `d = 0.9/(1 + √2) ≈ 0.373` the line is in the
/// material, where the operand's axis stood inside the bore.
#[test]
fn a_ring_sector_grown_past_its_bore_refuses_typed() {
    let sector = ring_sector();
    let (after, result) = grown(&sector, 0.3);
    result.unwrap_or_else(|e| panic!("d = 0.3, short of the bore, builds, got {e:?}"));
    assert_eq!(
        census(&after),
        census(&sector),
        "the census is the operand's"
    );
    let d = 0.4;
    refuses(
        "the ring sector",
        &sector,
        d,
        d * 2.0_f64.sqrt() - (0.9 - d),
    );
}

/// The plate a profile extrudes to, `0.25` deep along `+z`.
fn plate(lp: ProfileLoop<f64>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the profile validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: 0.25,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the profile extrudes")
    .body
    .into_body()
}

/// The point at radius `r` and angle `deg` about the origin.
fn polar(r: f64, deg: f64) -> Point2<f64> {
    let a = deg.to_radians();
    Point2::new(r * a.cos(), r * a.sin())
}

/// **A line a supporting third plane cuts away is not read.** The
/// one-arc hexagon (`sf2a_r2_probes`' own: circumradius `0.2`, its first
/// side bulged by `0.2` into a cylinder of radius `0.26` whose axis is
/// the door's) shrunk by `0.02`. Its sides two apart meet beyond the
/// side between them, which supports the convex plate and cuts the line
/// away; read anyway, one such line changes region against the shrunk
/// cylinder and the door refuses a body whose offset has no new edge.
#[test]
fn a_convex_plates_cut_away_meeting_lines_are_not_read() {
    let hex: Vec<(Point2<f64>, f64)> = (0..6)
        .map(|i| {
            (
                polar(0.2, 60.0 * f64::from(i)),
                if i == 0 { 0.2 } else { 0.0 },
            )
        })
        .collect();
    let body = plate(bulge_loop(hex));
    let (after, result) = grown(&body, -0.02);
    result.unwrap_or_else(|e| panic!("the one-arc hexagon shrinks, got {e:?}"));
    assert_eq!(census(&after), census(&body), "the census is the operand's");
}

/// **A cut a notch face would make proves nothing.** A quarter of a
/// ring (bore `0.9`, outer wall `1.5`) extruded along its axis, with a
/// notch in the bore whose floor is the plane `x·û₄₅ = 1` facing the
/// axis. Grown by `0.4`, its side planes meet `0.4√2` out, and a side
/// plane meets the notch's far wall about `0.52` out: both lines have
/// moved past the bore's shrunk radius `0.5` into the material, as on
/// the revolved ring sector. Each stands outside the notch floor's
/// half-space, but the floor does not support the plate — material
/// stands past its plane on either side of the notch — so the lines are
/// read and the door refuses, naming the bore. Short of the bore, at
/// `0.35`, it builds.
#[test]
fn a_notched_plates_meeting_line_is_read_past_its_notch_floor() {
    let (r_in, r_out) = (0.9, 1.5);
    let floor = |side: f64| {
        let (u, v) = (polar(1.0, 45.0), polar(0.45 * side, 135.0));
        Point2::new(u.x + v.x, u.y + v.y)
    };
    let narrow = -(7.5_f64.to_radians() / 2.0).tan();
    let body = plate(bulge_loop(vec![
        (polar(r_out, 0.0), (22.5_f64.to_radians()).tan()),
        (polar(r_out, 90.0), 0.0),
        (polar(r_in, 90.0), narrow),
        (polar(r_in, 75.0), 0.0),
        (floor(1.0), 0.0),
        (floor(-1.0), 0.0),
        (polar(r_in, 15.0), narrow),
        (polar(r_in, 0.0), 0.0),
    ]));
    let (after, result) = grown(&body, 0.35);
    result.unwrap_or_else(|e| panic!("d = 0.35, short of the bore, builds, got {e:?}"));
    assert_eq!(census(&after), census(&body), "the census is the operand's");
    match grown(&body, 0.4).1 {
        Err(ReplaceFaceError::TogetherAxialMeetingLine {
            caps,
            wall,
            clearance,
        }) => {
            assert!(
                is_plane(&body, caps[0]) && is_plane(&body, caps[1]),
                "two planes are named, got {caps:?}"
            );
            assert!(
                matches!(
                    body.face_surface(wall),
                    Ok(geom::Surface::Cylinder { radius, .. }) if (radius.get() - r_in).abs() < 1e-12
                ),
                "the wall named is the bore, got {:?}",
                body.face_surface(wall)
            );
            assert!(
                clearance > 0.0 && clearance < 0.07,
                "the line stands past the shrunk bore by less than the side planes' own \
                 0.4√2 − 0.5, got {clearance}"
            );
        }
        other => panic!("the notched plate refuses TogetherAxialMeetingLine, got {other:?}"),
    }
}

/// **`shell` of the same elbow is not touched**: a cavity moves its caps
/// inward, toward the wedge, and its lifts back toward the operand's
/// pose, so no meeting line crosses the shrunk tube.
#[test]
fn shelling_the_fat_elbow_still_hollows() {
    topo::shell(&finished("the operand", fat_elbow(), tol()), 0.05, tol())
        .unwrap_or_else(|e| panic!("the fat elbow hollows, got {e:?}"));
}

/// **`shell` hollows the sectioned vessel, whose band is a torus face.**
/// Each cap's support is decided on the faces' boundaries and their
/// carriers' extremes on them, `0` to rounding; read on the torus face's
/// cover, whose window the band widens, it stood a few ε past the cap
/// plane, inside the band's indeterminate zone, and the door escalated.
#[test]
fn shelling_the_sectioned_vessel_hollows() {
    let vessel = vessel_quarter();
    assert!(
        vessel
            .faces()
            .any(|(f, _)| matches!(vessel.face_surface(f), Ok(geom::Surface::Torus { .. }))),
        "the vessel has a torus face"
    );
    topo::shell(&finished("the operand", vessel, tol()), 1.0 / 128.0, tol())
        .unwrap_or_else(|e| panic!("the sectioned vessel hollows, got {e:?}"));
}

/// **At `T = Interval` the refusal is the same**, its clearance
/// enclosing the closed form's own enclosure, `d√2 − (R − r − d)` taken
/// in the certified scalar.
#[test]
fn the_interval_fat_elbow_grown_past_its_caps_meeting_line_refuses_typed() {
    let profile = Profile::new(
        SketchPlane::<Interval>::xy(),
        vec![bulge_loop(vec![
            (p2(-TUBE, 0.0), iv(1.0)),
            (p2(TUBE, 0.0), iv(1.0)),
        ])],
    )
    .validate(tol())
    .expect("the elbow's cross-section validates");
    let elbow = revolve(
        &profile,
        RevolveAxis {
            origin: p2(SPINE, 0.0),
            dir: v2(0.0, -1.0),
        },
        Revolution::Partial(iv(-core::f64::consts::FRAC_PI_2)),
        tol(),
    )
    .expect("the elbow revolves")
    .body
    .into_body();
    let d = iv(0.32);
    let want = d * iv(2.0).sqrt() - (iv(SPINE) - iv(TUBE) - d);
    match grown(&elbow, d).1 {
        Err(ReplaceFaceError::TogetherAxialMeetingLine { clearance, .. }) => assert!(
            clearance.lo() <= want.lo() && want.hi() <= clearance.hi(),
            "the clearance encloses the closed form's {want:?}, got {clearance:?}"
        ),
        other => panic!("the interval elbow refuses TogetherAxialMeetingLine, got {other:?}"),
    }
}
