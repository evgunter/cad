//! **Two crossing walls shell, the edge between them following the moved
//! walls' section**: a rod united with a curved body, then shelled with
//! `topo::shell` and `topo::shell_open`.
//!
//! A tee's volume is a closed form or an integral over the thin rod's
//! disc ([`tee_volume`]); its cavity is the same tee with every radius
//! and every free end inset by the thickness, so the wall's volume is a
//! difference of two such numbers and reads nothing off the kernel. A
//! rod on a cone or a ball has no such number here, and its cavity is
//! held to the union of the two inset operands, which the boolean builds
//! and the offset lane has no part in.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled_z, finished, prism_at, revolved_about_y};
use topo::{AtRestBody, Body, BooleanResult, FaceKey};

/// `body` turned `by` about `axis` through the origin, then moved.
fn placed(body: &Body<f64>, axis: Vec3<f64>, by: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let m = Affine3::translation(shift) * Affine3::rotation_about_axis(Point3::origin(), axis, by);
    let m = geom_core::test_support::rigid(&m, tol);
    finished(
        "a placed operand",
        topo::transform_rigid(body, &m).unwrap(),
        tol,
    )
}

/// A rod of radius `r` about `x` over `[x0, x1]`, its two seams spun
/// `spin` about it, its axis moved by `shift`.
fn rod_x(r: f64, (x0, x1): (f64, f64), spin: f64, shift: Vec3<f64>) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let spun = placed(&rod_z(r, (x0, x1)), Vec3::unit_z(), spin, still);
    placed(&spun, Vec3::unit_y(), FRAC_PI_2, shift)
}

/// A rod of radius `r` about `z` over `[z0, z1]`.
fn rod_z(r: f64, (z0, z1): (f64, f64)) -> Body<f64> {
    let half = vec![(Point2::new(-r, 0.0), 1.0), (Point2::new(r, 0.0), 1.0)];
    prism_at(half, z0, z1 - z0, Tol::witness())
}

fn united(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> AtRestBody<f64> {
    match topo::union(a, b, Tol::witness()) {
        Ok(BooleanResult::Body(u)) => u.body,
        other => panic!("the union builds: {other:?}"),
    }
}

fn volume(body: &AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// `body` shelled by `t` with `open` left open: valid at rest, and of
/// volume `want` within a relative `rel`.
fn shells(label: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey], want: f64, rel: f64) {
    let tol = Tol::witness();
    let out = topo::shell_open(body, t, open, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"))
        .body;
    assert_eq!(topo::validate_geometric(&out, tol), Ok(()), "{label}");
    let got = volume(&out);
    assert!(
        (got - want).abs() <= rel * want,
        "{label}: volume {got}, want {want}"
    );
}

/// The plane faces of `body`: a tee's pipe ends.
fn flat_ends(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .filter(|(k, _)| matches!(body.face_surface(*k), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .collect()
}

/// **A tee's volume**: the rod `big` about `z` over `|z| ≤ half`, and
/// `arms` rods `thin` about `x`, their axes at `y = off`, from inside it
/// out to `|x| = reach`. An arm adds the prism between the big wall and
/// its end over the thin disc, `∫ 2h(y)·(reach − √(big² − y²)) dy` with
/// `y = off + thin·cos θ` and `h = thin·sin θ`: the midpoint sum, whose
/// integrand is smooth and periodic in `θ` for `off + thin < big`, so it
/// converges faster than any power of its count.
fn tee_volume(big: f64, half: f64, thin: f64, off: f64, reach: f64, arms: f64) -> f64 {
    let n = 4000;
    let step = PI / f64::from(n);
    let arm: f64 = (0..n)
        .map(|i| {
            let (sin, cos) = ((f64::from(i) + 0.5) * step).sin_cos();
            let y = off + thin * cos;
            2.0 * (thin * sin).powi(2) * (reach - (big * big - y * y).sqrt()) * step
        })
        .sum();
    PI * big * big * 2.0 * half + arms * arm
}

/// A tee in metres: the rod of radius 10 mm about `z`, 60 mm long, and
/// one of radius `thin` about `x` out to 30 mm.
struct Tee {
    label: &'static str,
    thin: f64,
    /// The thin axis' height off the big one.
    off: f64,
    /// The turn of the thin rod's seams about its axis.
    spin: f64,
    /// Whether the thin rod runs through the big one, out the other side.
    through: bool,
}

/// The run's radius, and how far each pipe reaches from their crossing.
const BIG: f64 = 0.010;
const REACH: f64 = 0.030;

impl Tee {
    fn body(&self) -> AtRestBody<f64> {
        let from = if self.through { -REACH } else { 0.0 };
        let run = finished("the run", rod_z(BIG, (-REACH, REACH)), Tol::witness());
        let shift = Vec3::new(0.0, self.off, 0.0);
        united(&run, &rod_x(self.thin, (from, REACH), self.spin, shift))
    }
}

/// Shells `tee` by 1 mm, closed and with every pipe end open, against
/// [`tee_volume`].
fn tee_shells(tee: &Tee) {
    let (big, reach, t) = (BIG, REACH, 0.001);
    let arms = if tee.through { 2.0 } else { 1.0 };
    let tol = Tol::witness();
    let body = tee.body();
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), if tee.through { 4 } else { 3 }, "{}", tee.label);
    let of = |inset: f64, ends: f64| {
        tee_volume(
            big - inset,
            reach - ends,
            tee.thin - inset,
            tee.off,
            reach - ends,
            arms,
        )
    };
    // The tee's section is a fit, within ε of its walls: the volume it
    // bounds is off by at most ε over the walls' area, 6e-3 m².
    let whole = of(0.0, 0.0);
    let rel = |want: f64| 1e-9 + 6e-3 * tol.eps() / want;
    for (how, open, want) in [
        ("closed", &[][..], whole - of(t, t)),
        ("open", &ends[..], whole - of(t, 0.0)),
    ] {
        let label = format!("{}, {how}", tee.label);
        shells(&label, &body, t, open, want, rel(want));
    }
}

/// **A pipe tee shells**, closed and with its pipe ends open. The branch's
/// loop on the run is a marched one, cut by both rods' seams.
#[test]
fn a_pipe_tee_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a tee",
        thin: 0.006,
        off: 0.0,
        spin: 0.0,
        through: false,
    });
}

/// **A cross shells, each loop following its own**: a branch through the
/// run, its axis off the run's and its seams turned off the run's, has
/// two loops on the run's wall, and each edge must take the loop on its
/// own side.
#[test]
fn a_cross_with_offset_axes_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a cross off its axis",
        thin: 0.006,
        off: 0.002,
        spin: 1.0,
        through: true,
    });
}

/// **A shell that slides one pipe's seam past the other's along their
/// loop refuses by the edge between them.** The branch's axis is 2 mm off
/// the run's and its seam turned 0.4, so the seam meets the loop at
/// `y = 2 − 6·sin 0.4 = −0.34` mm, beside the run's own at `y = 0`; on
/// the branch inset to 5 mm it is at `+0.05` mm, on the other side. The
/// edge between the two seams would run backwards.
#[test]
fn a_shell_that_slides_one_seam_past_another_refuses() {
    let tee = Tee {
        label: "a tee with its seams close",
        thin: 0.006,
        off: 0.002,
        spin: 0.4,
        through: false,
    };
    let got = topo::shell(
        &tee.body(),
        0.001,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .map(|_| ());
    let Err(topo::ShellError::Face { error, .. }) = got else {
        panic!("a face of it refuses: {got:?}")
    };
    assert!(
        matches!(
            *error,
            topo::ReplaceFaceError::MovedCornersPass {
                cause: topo::PassCause::Seam,
                ..
            }
        ),
        "{error:?}"
    );
}

/// **A tee whose branch is nearly the run's radius shells**: the two
/// loops the moved walls meet in pass each other 2.7 mm apart across the
/// run at their closest, where the edge runs between the two.
#[test]
fn a_near_pinched_tee_shells_closed_and_open() {
    tee_shells(&Tee {
        label: "a near-pinched tee",
        thin: 0.0099,
        off: 0.0,
        spin: 0.4,
        through: false,
    });
}

/// **A mitre of two equal pipes shells**: the walls meet in two ellipses
/// crossing at the two points where the walls are tangent, which are
/// vertices of the tee and of its cavity. Its volume is the two rods'
/// less the half of Steinmetz's solid they share, `8R³/3`.
#[test]
fn an_equal_tee_shells_closed_and_open() {
    let (big, half, t) = (1.0, 3.0, 0.1);
    let run = finished("the run", rod_z(big, (-half, half)), Tol::witness());
    let branch = rod_x(big, (0.0, half), 0.0, Vec3::new(0.0, 0.0, 0.0));
    let body = united(&run, &branch);
    let of = |r: f64, l: f64| PI * r * r * 3.0 * l - 8.0 * r.powi(3) / 3.0;
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), 3);
    let (closed, open) = (
        of(big, half) - of(big - t, half - t),
        of(big, half) - of(big - t, half),
    );
    shells("an equal tee, closed", &body, t, &[], closed, 1e-7);
    shells("an equal tee, open", &body, t, &ends, open, 1e-7);
}

/// A frustum about `y` over `|y| ≤ half`, its radius `mid − slope·y`, with
/// every face inset by `t`.
fn frustum((mid, slope, half): (f64, f64, f64), t: f64) -> AtRestBody<f64> {
    let r = |y: f64| mid - slope * y - t * slope.hypot(1.0);
    let (a, b) = (t - half, half - t);
    let turn = [(0.0, a), (r(a), a), (r(b), b), (0.0, b)];
    let turn = turn.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let tol = Tol::witness();
    let body = revolved_about_y(turn, sweep::Revolution::Full, tol);
    finished("the frustum", body, tol)
}

/// A rod of radius 4 mm out of `of(0)`, its axis `off` the other's, its
/// seams turned `spin` and the whole of it `turn` about `y`, shelled by `t`:
/// its cavity is held to the same rod, inset, out of `of(t)`.
fn a_rod_out_of_it_shells(
    label: &str,
    (off, spin, turn): (f64, f64, f64),
    t: f64,
    of: impl Fn(f64) -> AtRestBody<f64>,
) {
    let joined = |t: f64| {
        let shift = Vec3::new(0.0, off, 0.0);
        let rod = rod_x(0.004 - t, (0.0, REACH - t), spin, shift);
        let still = Vec3::new(0.0, 0.0, 0.0);
        united(&of(t), &placed(&rod, Vec3::unit_y(), turn, still))
    };
    let body = joined(0.0);
    let want = volume(&body) - volume(&joined(t));
    let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
    shells(label, &body, t, &[], want, rel);
}

/// **A rod on a cone shells**: the lane reads what the section value
/// carries, and asks no kind.
#[test]
fn a_rod_on_a_cone_shells() {
    a_rod_out_of_it_shells("a rod on a cone", (0.003, 1.0, 0.0), 0.001, |t| {
        frustum((BIG, 0.1, 0.020), t)
    });
}

/// **A rod square on a steep cone shells.** The first ball its section's
/// pose is asked over cuts a branch of it within the band, and a wider one
/// does not. Red where the first answer is final.
#[test]
fn a_rod_square_on_a_steep_cone_shells() {
    a_rod_out_of_it_shells(
        "a rod square on a steep cone",
        (0.0, 0.0, 0.4),
        0.0003,
        |t| frustum((0.012, 0.5, 0.015), t),
    );
}

/// **A rod on a ball, off its centre, shells.**
#[test]
fn a_rod_on_a_ball_shells() {
    a_rod_out_of_it_shells("a rod on a ball", (0.002, 0.3, 0.0), 0.001, |t| {
        let tol = Tol::witness();
        let ball = ball_poled_z(BIG - t, Vec3::new(0.0, 0.0, 0.0), tol);
        finished("the ball", ball, tol)
    });
}

/// The run less a through hole of radius 6 mm, its own seams turned
/// `seam` about its axis.
fn drilled(seam: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let run = placed(&rod_z(BIG, (-REACH, REACH)), Vec3::unit_z(), seam, still);
    let hole = rod_x(0.006, (-REACH, REACH), 0.0, still);
    match topo::subtract(&run, &hole, tol) {
        Ok(BooleanResult::Body(u)) => u.body,
        other => panic!("the cut builds: {other:?}"),
    }
}

/// The refusal of `body`'s shell by `t`, on a face.
fn face_refusal(label: &str, body: &AtRestBody<f64>, t: f64) -> topo::ReplaceFaceError<f64> {
    match topo::shell(body, t, Tol::witness(), geom_core::WorkAllowance::ONE).map(|_| ()) {
        Err(topo::ShellError::Face { error, .. }) => *error,
        got => panic!("{label}: a face of it refuses: {got:?}"),
    }
}

/// **A moved seam that runs into a hole it stood clear of refuses.** The
/// rod's seam at `β` from the hole's axis passes the hole where
/// `R·sin β > r`, and meets it on the inset walls where
/// `(R − t)·sin β < r + t`, which at 40.1° are 6.44 > 6 and 5.80 < 7 mm: a
/// cavity with that seam carried from cap to cap has an edge that runs
/// across the hole, and neither its volume nor tier 3 reads it.
#[test]
fn a_seam_the_inset_moves_into_a_hole_refuses() {
    let error = face_refusal("40.1°", &drilled(40.1_f64.to_radians()), 0.001);
    assert!(
        matches!(error, topo::ReplaceFaceError::MovedEdgesMeet { .. }),
        "{error:?}"
    );
}

/// **A seam clear of the hole on both walls shells**, at 53°
/// (`9·sin 53° = 7.19 > 7` mm), and the shell meshes. The hole takes the
/// run's wall and what the thin disc's prism holds inside it:
/// [`tee_volume`]'s arms of no length, less.
#[test]
fn a_drilled_rod_whose_seam_stands_clear_shells() {
    let (t, tol) = (0.001, Tol::witness());
    let of = |inset: f64| {
        let (big, half, hole) = (BIG - inset, REACH - inset, 0.006 + inset);
        tee_volume(big, half, hole, 0.0, 0.0, 2.0)
    };
    let out = topo::shell(
        &drilled(53.0_f64.to_radians()),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("it shells, got {e:?}"))
    .body;
    assert_eq!(topo::validate_geometric(&out, tol), Ok(()));
    let (got, want) = (volume(&out), of(0.0) - of(t));
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    assert!((got - want).abs() <= rel * want, "{got}, want {want}");
    let mesh = mesh::tessellate(&out, 1e-4, tol);
    assert!(mesh.is_ok(), "it meshes: {:?}", mesh.map(|_| ()));
}

/// A run of radius 10 mm about `z`, 160 mm long, less a through rod of
/// radius `hole` crossing it at `degrees`; the seams of the hole and of
/// the run turned `spins` about their own axes.
fn slanted(degrees: f64, hole: f64, spins: (f64, f64)) -> AtRestBody<f64> {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let rod = |r, spin| {
        let long = (-SLANT_HALF, SLANT_HALF);
        placed(&rod_z(r, long), Vec3::unit_z(), spin, still)
    };
    let run = rod(BIG, spins.1);
    let thin = placed(
        &rod(hole, spins.0),
        Vec3::unit_y(),
        degrees.to_radians(),
        still,
    );
    match topo::subtract(&run, &thin, Tol::witness()) {
        Ok(BooleanResult::Body(u)) => u.body,
        other => panic!("the cut builds: {other:?}"),
    }
}

/// Half the length of a [`slanted`] run.
const SLANT_HALF: f64 = 0.080;

/// [`slanted`] with its seams at 0 shelled by `t`, against the wall's own
/// volume: a hole of radius `r` slanted by `φ` takes `1/sin φ` of what it
/// takes square, which is [`tee_volume`]'s arms of no length.
fn a_slanted_hole_shells(degrees: f64, hole: f64, t: f64) {
    let of = |inset: f64| {
        let (big, half) = (BIG - inset, SLANT_HALF - inset);
        let square = tee_volume(big, 0.0, hole + inset, 0.0, 0.0, 2.0);
        PI * big * big * 2.0 * half + square / degrees.to_radians().sin()
    };
    let label = format!("{degrees}°, a hole of {hole}, by {t}");
    let want = of(0.0) - of(t);
    let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
    shells(
        &label,
        &slanted(degrees, hole, (0.0, 0.0)),
        t,
        &[],
        want,
        rel,
    );
}

/// **A hole at a shallow slant shells**: its loop on the run is long and
/// thin, and the corners at its tips slide farther than the ball the
/// section is first read over, which is sized at the edge's middle.
#[test]
fn a_hole_whose_tips_outrun_the_edges_middle_shells() {
    a_slanted_hole_shells(25.0, 0.003, 0.0005);
}

/// **A corner past the middle of the widened hole keeps its own side**: the
/// run's seam enters and leaves the hole of 4 mm, and the old corner on
/// the hole of 1.5 mm stands nearer the other crossing.
#[test]
fn a_corner_nearer_the_holes_far_side_keeps_its_own() {
    a_slanted_hole_shells(45.0, 0.0015, 0.0025);
}

/// **A loop's corner that slides past its old end's side of the loop is
/// named on its own turn.** The old end stands between the widened loop's
/// two sides, and its foot is on either.
#[test]
fn a_thin_hole_widened_at_a_slant_shells() {
    a_slanted_hole_shells(25.0, 0.0015, 0.0025);
}

/// **Two seams that pass each other on a slanted loop refuse**, though the
/// loop's own turn would name the arc between them: it is not the old
/// edge's. The hole's seam at 0.6 rad meets the loop at
/// `y = 1.5·sin 0.6 = 0.85` mm and the run's at `10·sin 0.1 = 1.00`; on
/// the walls moved by 0.5 mm they are at 1.13 and 0.95.
#[test]
fn two_seams_that_pass_on_a_slanted_loop_refuse() {
    let error = face_refusal("25°", &slanted(25.0, 0.0015, (0.6, 0.1)), 0.0005);
    assert!(
        matches!(
            error,
            topo::ReplaceFaceError::MovedCornersPass {
                cause: topo::PassCause::Seam,
                ..
            }
        ),
        "{error:?}"
    );
}

/// **A seam that leaves the loop refuses with a way out.** The run's seam
/// at `sin β = 0.595` crosses the branch's loop at `y = 5.95` mm of its 6;
/// on the walls inset by 0.5 mm it stands at 5.65 mm and the branch reaches
/// 5.5, so the corner it made there has no place.
#[test]
fn a_seam_that_leaves_the_loop_refuses() {
    let still = Vec3::new(0.0, 0.0, 0.0);
    let run = rod_z(BIG, (-REACH, REACH));
    let run = placed(&run, Vec3::unit_z(), 0.595_f64.asin(), still);
    let body = united(&run, &rod_x(0.006, (0.0, REACH), 0.3, still));
    let error = face_refusal("a seam off the loop", &body, 0.0005);
    assert!(
        matches!(
            error,
            topo::ReplaceFaceError::CornerSection {
                verdict: topo::CornerVerdict::NoRoot,
                ..
            }
        ),
        "{error:?}"
    );
    assert!(error.to_string().contains("Recourse: "), "{error}");
}

/// `body` with the walls of radius `from` offset by `by`.
fn wall_moved(label: &str, body: &mut Body<f64>, from: f64, by: f64) {
    let worn = |k: &FaceKey| {
        matches!(body.face_surface(*k), Ok(geom::Surface::Cylinder { radius, .. })
            if (radius.get() - from).abs() < 1e-9)
    };
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).filter(worn).collect();
    assert!(!faces.is_empty(), "{label}: a wall of radius {from}");
    topo::replace_faces_offset(
        body,
        &faces,
        by,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("{label}: the wall moves, got {e:?}"));
}

/// **One pipe of a tee grows alone**: the branch from 6 to 7 mm, the run
/// left where it is. A moved edge is long beside the ball it is read over
/// and lies near its rim, and is inside it.
#[test]
fn a_tees_branch_grows_alone() {
    let tee = Tee {
        label: "a grown branch",
        thin: 0.006,
        off: 0.0,
        spin: 0.0,
        through: false,
    };
    let mut body: Body<f64> = (*tee.body()).clone();
    wall_moved(tee.label, &mut body, 0.006, 0.001);
    let tol = Tol::witness();
    let got = volume(&finished("grown", body, tol));
    let want = tee_volume(BIG, REACH, 0.007, 0.0, REACH, 1.0);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    assert!((got - want).abs() <= rel * want, "{got}, want {want}");
}

/// **A corner on two walls alone, away from a tangency, lands on the
/// moved section.** Two rods of 10 and 6 mm at right angles, their axes 12
/// mm apart, meet in one loop that goes round neither, and with no seam
/// across it the loop is one edge whose one vertex only the walls hold. What the
/// two share, and what the first keeps, both shell.
///
/// What they share is `∫ 4·√(R² − y²)·√(r² − (y − d)²) dy` over
/// `d − r ≤ y ≤ R`, summed at the middles of even steps of the angle that
/// makes both ends smooth.
#[test]
fn a_loop_round_neither_rod_shells() {
    let (thin, off, half, t) = (0.006, 0.012, 0.04, 0.001);
    let lens = |big: f64, thin: f64| {
        let (lo, hi) = (off - thin, big);
        let n = 4000;
        let step = PI / f64::from(n);
        let at = |i: i32| {
            let (sin, cos) = ((f64::from(i) + 0.5) * step).sin_cos();
            let y = 0.5 * (lo + hi) - 0.5 * (hi - lo) * cos;
            let across = (big * big - y * y) * (thin * thin - (y - off).powi(2));
            4.0 * across.max(0.0).sqrt() * 0.5 * (hi - lo) * sin * step
        };
        (0..n).map(at).sum::<f64>()
    };
    let tol = Tol::witness();
    let run = finished("the run", rod_z(BIG, (-half, half)), tol);
    let across = rod_x(thin, (-half, half), FRAC_PI_2, Vec3::new(0.0, off, 0.0));
    let built = |got| match got {
        Ok(BooleanResult::Body(built)) => built.body,
        other => panic!("the operand builds: {other:?}"),
    };
    let shared = built(topo::intersect(&run, &across, tol));
    let kept = built(topo::subtract(&run, &across, tol));
    let rod = |inset: f64| PI * (BIG - inset).powi(2) * 2.0 * (half - inset);
    for (label, body, want) in [
        (
            "what they share",
            shared,
            lens(BIG, thin) - lens(BIG - t, thin - t),
        ),
        (
            "what the first keeps",
            kept,
            rod(0.0) - lens(BIG, thin) - rod(t) + lens(BIG - t, thin + t),
        ),
    ] {
        shells(label, &body, t, &[], want, 1e-9 + 6e-3 * tol.eps() / want);
    }
}
