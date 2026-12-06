//! **An outward offset that carries two moved caps' meeting line across
//! a curved wall refuses typed** (`offset_axial::meeting_lines_hold`).
//!
//! The fat klein elbow — the disc of `r = 0.5` revolved a quarter turn
//! about a spine of `R = 1.2` — offset outward by `d`: its two moved
//! caps meet in a line parallel to the axis, `d√2` from it, on the far
//! side of the axis from the wedge. Once `d√2 > R − r − d`
//! (`d > 0.7/(1 + √2) ≈ 0.2899`) that line is inside the grown tube, and
//! the true offset gains an edge along it and a second region on each
//! cap plane; every corner and edge still solves locally, and the door
//! used to return the operand's census, a strict subset of the offset.
//! Each row here names the one measured clearance `|d√2 − R| − (r + d)`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, Interval, Point2, Tol};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{Body, ReplaceFaceError};

use crate::common::charts::hollow_moves;
use crate::common::interval::{iv, p2, v2};
use crate::common::torus_walls::klein_elbow;
use sweep::test_support::finished;

const SPINE: f64 = 1.2;
const TUBE: f64 = 0.5;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).expect("band")
}

fn fat_elbow() -> Body<f64> {
    klein_elbow(vec![bulge_loop(vec![
        (Point2::new(-TUBE, 0.0), 1.0),
        (Point2::new(TUBE, 0.0), 1.0),
    ])])
}

/// The moved caps' meeting line's clearance from the tube grown by `d`.
fn clearance(d: f64) -> f64 {
    (d * 2.0_f64.sqrt() - SPINE).abs() - (TUBE + d)
}

/// `body` grown outward by `d` at the door; the body is untouched on a
/// refusal, which the census read after it checks.
fn grown<T: geom_core::Decide + topo::AtRestPolicy>(
    body: &Body<T>,
    d: T,
) -> (Body<T>, Result<(), ReplaceFaceError<T>>) {
    let mut out = body.clone();
    let result =
        topo::offset_charts_together(&mut out, &hollow_moves(body, -d), band(), tol()).map(|_| ());
    (out, result)
}

fn census<T: geom_core::Real>(body: &Body<T>) -> (usize, usize, usize) {
    (
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    )
}

/// One refusing row: the variant, the two caps and the tube named, the
/// clearance the closed form gives, and the body left as it was.
fn refuses(what: &str, body: &Body<f64>, d: f64, want: f64) {
    let (after, result) = grown(body, d);
    match result {
        Err(ReplaceFaceError::TogetherAxialMeetingLine {
            caps,
            wall,
            clearance,
        }) => {
            assert_ne!(caps[0], caps[1], "{what}: two distinct caps are named");
            assert!(
                !caps.contains(&wall),
                "{what}: the wall named is not one of the caps"
            );
            assert!(
                matches!(
                    body.face_surface(wall).ok(),
                    Some(geom::Surface::Torus { .. } | geom::Surface::Cylinder { .. })
                ),
                "{what}: the wall named is the curved wall, got {:?}",
                body.face_surface(wall).ok()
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
        assert!(clearance(d) < 0.0, "the row's own premise at d = {d}");
        refuses(&format!("d = {d}"), &elbow, d, clearance(d));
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
    refuses("0.2 then 0.12", &once, 0.12, clearance(0.32));
}

/// **Just short of the threshold the elbow still builds**, the line
/// `0.096` clear of the tube, with the operand's census — the topology
/// the true offset still has. Goes red if the detector refuses a line
/// that stays on its side.
#[test]
fn the_fat_elbow_grown_short_of_the_threshold_builds() {
    let elbow = fat_elbow();
    assert!(clearance(0.25) > 0.09, "the row's own premise");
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
    assert!(clearance(d).abs() < 1e-15, "the row's own premise");
    refuses("the graze", &fat_elbow(), d, clearance(d));
}

/// **Not the elbow's own: a cylinder wall reads the same.** A square
/// cross-section revolved a quarter turn about the spine is a sector of
/// a thick ring — two caps, two station planes, a bore of radius `0.9`
/// and an outer wall of `1.5`. Grown by `d`, the caps' meeting line
/// stands `d√2` out and the bore shrinks to `0.9 − d`: past
/// `d = 0.9/(1 + √2) ≈ 0.373` the line is in the material, where the
/// operand's axis stood inside the bore.
#[test]
fn a_ring_sector_grown_past_its_bore_refuses_typed() {
    let h = 0.3;
    let sector = klein_elbow(vec![bulge_loop(vec![
        (Point2::new(-h, -h), 0.0),
        (Point2::new(h, -h), 0.0),
        (Point2::new(h, h), 0.0),
        (Point2::new(-h, h), 0.0),
    ])]);
    let bore = SPINE - h;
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
        d * 2.0_f64.sqrt() - (bore - d),
    );
}

/// **`shell` of the same elbow is not touched**: a cavity moves its caps
/// inward, toward the wedge, and its lifts back toward the operand's
/// pose, so no meeting line crosses the shrunk tube.
#[test]
fn shelling_the_fat_elbow_still_hollows() {
    topo::shell(&finished("the operand", fat_elbow(), tol()), 0.05, tol())
        .unwrap_or_else(|e| panic!("the fat elbow hollows, got {e:?}"));
}

/// **At `T = Interval` the refusal is the same**, its clearance enclosing
/// the closed form's.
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
    let want = clearance(0.32);
    match grown(&elbow, iv(0.32)).1 {
        Err(ReplaceFaceError::TogetherAxialMeetingLine { clearance, .. }) => assert!(
            clearance.lo() - 1e-12 <= want && want <= clearance.hi() + 1e-12,
            "the clearance encloses {want}, got {clearance:?}"
        ),
        other => panic!("the interval elbow refuses TogetherAxialMeetingLine, got {other:?}"),
    }
}
