//! **Two crossing walls shell, the edge between them following the moved
//! walls' section**: a rod united with a curved body, then shelled with
//! `topo::shell` and `topo::shell_open`.
//!
//! A tee's volume is a closed form or an integral over the thin rod's
//! disc ([`tee_volume`]); its cavity is the same tee with every radius
//! and every free end inset by the thickness, so the wall's volume is a
//! difference of two such numbers and reads nothing off the kernel. A rod
//! on a cone or a ball has no such number here, and its cavity is held to
//! the union of the two inset operands, which the boolean builds and the
//! offset lane has no part in.
//!
//! A ring's walls carry a sketch record of a turned point, which no volume
//! sees, so its rows read that record on the moved edge as well.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::slanted_hole::SlantedHole;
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

/// `drilled` shelled by `t`, against the wall's closed volume. Its corners
/// keep their order, or there would be no such body to shell to.
fn a_slanted_hole_shells(drilled: SlantedHole, t: f64) {
    let tol = Tol::witness();
    assert!(
        drilled.corners_keep_their_order(t),
        "the pose has a shell: {drilled:?}, by {t}"
    );
    let want = drilled.volume(0.0) - drilled.volume(t);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let label = format!("{drilled:?}, by {t}");
    shells(&label, &drilled.body(tol), t, &[], want, rel);
}

/// **A hole at a shallow slant shells**: its loop on the run is long and
/// thin, and the corners at its tips slide farther than the ball the
/// section is first read over, which is sized at the edge's middle.
#[test]
fn a_hole_whose_tips_outrun_the_edges_middle_shells() {
    a_slanted_hole_shells(SlantedHole::crossing(25.0, 0.003, (0.0, 0.0)), 0.0005);
}

/// **A corner past the middle of the widened hole keeps its own side**: the
/// run's seam enters and leaves the hole of 4 mm, and the old corner on
/// the hole of 1.5 mm stands nearer the other crossing.
#[test]
fn a_corner_nearer_the_holes_far_side_keeps_its_own() {
    a_slanted_hole_shells(SlantedHole::crossing(45.0, 0.0015, (0.0, 0.0)), 0.0025);
}

/// **A loop's corner that slides past its old end's side of the loop is
/// named on its own turn.** The old end stands between the widened loop's
/// two sides, and its foot is on either.
#[test]
fn a_thin_hole_widened_at_a_slant_shells() {
    a_slanted_hole_shells(SlantedHole::crossing(25.0, 0.0015, (0.0, 0.0)), 0.0025);
}

/// **A loop's arc whose tip leaves its reading is read over a wider one.**
/// The hole's two corners stand inside the ball that the section is first
/// read over, and the loop's long tip between them outside it.
#[test]
fn a_loop_whose_tip_stands_past_its_corners_shells() {
    let drilled = SlantedHole::crossing(18.0, 0.0015, (2.002, 1.015));
    a_slanted_hole_shells(drilled, 0.0025);
}

/// **A loop's arcs are told by the order of its corners**, with three seams
/// on each wall: where the walls face along the moved loop does not tell
/// which of its arcs an old one became.
#[test]
fn a_loop_of_many_corners_is_told_by_their_order() {
    let drilled = SlantedHole {
        degrees: 38.2,
        hole: 0.001,
        off: -0.001,
        seams: (3, 3),
        spins: (PI + 0.67, PI + 0.009),
    };
    a_slanted_hole_shells(drilled, 0.0025);
}

/// **An arc at a loop's tip keeps its loop**: its nearest place on the
/// moved loop is on the flank, which runs across it, and on the loop at the
/// rod's far side there is one that runs with it.
#[test]
fn an_arc_at_a_loops_tip_keeps_its_loop() {
    let drilled = SlantedHole::crossing(48.65, 0.002, (-1.05, -3.07));
    a_slanted_hole_shells(drilled, 0.0025);
}

/// **A loop far longer than its edges is followed whole**: a ball about an
/// edge, even one that holds every point of it, cuts this one open. Red where
/// the section is read near the edge.
#[test]
fn a_loop_longer_than_a_ball_about_its_edge_shells() {
    let drilled = SlantedHole {
        degrees: 13.247,
        hole: 0.002_905_4,
        off: 0.006_585_4,
        seams: (2, 1),
        spins: (2.8301, 0.7654),
    };
    a_slanted_hole_shells(drilled, 0.000_196_1);
}

/// **An edge round a long loop's tip keeps its loop's turn**: its corners do
/// not pass, and on a loop cut open near the edge they would read as if they
/// had. Red where the section is read near the edge.
#[test]
fn an_edge_round_a_long_loops_tip_shells() {
    let drilled = SlantedHole {
        degrees: 15.002,
        hole: 0.000_977_4,
        off: -0.006_792_5,
        seams: (2, 2),
        spins: (1.9995, 5.9295),
    };
    a_slanted_hole_shells(drilled, 0.000_980_4);
}

/// **A corner at a long loop's far tip is on it.** Red where the section is
/// read near the edge: the part of the loop with the corner is cut away.
#[test]
fn a_corner_at_a_long_loops_far_tip_shells() {
    let drilled = SlantedHole {
        degrees: 13.861,
        hole: 0.002_570_4,
        off: -0.004_540_2,
        seams: (2, 2),
        spins: (5.1338, 0.0211),
    };
    a_slanted_hole_shells(drilled, 0.000_05);
}

/// **An edge on a loop too long to be followed whole refuses in those
/// words**, and not as one whose corners passed. *Not yet*: its shell exists
/// (`work/shell/a-loop-too-long-to-march-whole-is-read-in-part.md`). Red
/// where a loop cut open is not known as cut.
#[test]
fn a_loop_too_long_to_march_whole_refuses_for_its_length() {
    let drilled = SlantedHole {
        degrees: 1.0,
        hole: 0.0009,
        off: 0.0051,
        seams: (2, 2),
        spins: (5.13, 0.02),
    };
    let inset = 0.0003;
    assert!(
        drilled.corners_keep_their_order(inset),
        "the pose has a shell"
    );
    let error = face_refusal("a hole at 1°", &drilled.body(Tol::witness()), inset);
    assert!(
        matches!(
            error,
            topo::ReplaceFaceError::MovedEdgeOffRegion {
                cause: topo::MovedEdgeCause::CutOpen,
                ..
            }
        ),
        "{error:?}"
    );
}

/// **A mouth that goes as the walls move in refuses**, though the boss's other
/// mouth stays, however far off it is: a pointed boss through a rod, whose tip
/// draws back by `t / sin α`, from 2 mm out of the far side to inside it. Red
/// where a tip is not read against the wall that it leaves.
#[test]
fn a_mouth_that_goes_alone_refuses() {
    let (t, tol) = (0.0005, Tol::witness());
    let still = Vec3::new(0.0, 0.0, 0.0);
    let slope = 0.2;
    for radius in [0.004, 0.040] {
        let label = format!("a tip out of a rod of {radius}");
        let back = t * f64::hypot(1.0, slope) / slope;
        assert!(back > 0.002, "{label}: it draws back inside");
        let (tip, foot) = (radius + 0.002, -radius - 0.010);
        let side = [(0.0, foot), ((tip - foot) * slope, foot), (0.0, tip)];
        let side = side.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
        let boss = finished(
            "a pointed boss",
            revolved_about_y(side, sweep::Revolution::Full, tol),
            tol,
        );
        let run = placed(&rod_z(radius, (-0.060, 0.060)), Vec3::unit_z(), 0.4, still);
        let error = face_refusal(&label, &united(&run, &boss), t);
        assert!(
            matches!(error, topo::ReplaceFaceError::ApexWindow { .. }),
            "{label}: {error:?}"
        );
    }
}

/// **Two mouths that run into one as a hole breaks out of the rod's side
/// refuse**, square and at a slant: each edge has one corner, on the hole's
/// only seam, and the one loop that is left passes through both. Red where
/// that loop is read near the edge, which cuts it open.
#[test]
fn a_hole_that_breaks_out_of_the_side_refuses() {
    for degrees in [90.0, 40.0] {
        let label = format!("a hole at {degrees}°");
        let drilled = SlantedHole {
            degrees,
            hole: 0.003,
            off: 0.006,
            seams: (1, 1),
            spins: (4.3, 3.0),
        };
        // 10 − t < 6 + 3 + t.
        let error = face_refusal(&label, &drilled.body(Tol::witness()), 0.0008);
        assert!(
            matches!(error, topo::ReplaceFaceError::MovedEdgesMeet { .. }),
            "{label}: {error:?}"
        );
    }
}

/// **A blind hole whose floor runs through the cavity's far wall shells
/// silently into a body that crosses itself**: the floor clears the rod's
/// wall and not the inset one, and the two faces share no edge. This row
/// holds the defect. What closes it is the cavity gate at `f64`
/// (`work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`),
/// and it refuses `CavityCrosses` from then on.
#[test]
fn a_floor_through_the_cavitys_far_wall_shells_silently() {
    let (t, tol) = (0.0004, Tol::witness());
    let drilled = |inset: f64| {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let run = rod_z(0.002 - inset, (-0.010 + inset, 0.010 - inset));
        let run = placed(&run, Vec3::unit_z(), 3.2346, still);
        let aside = Vec3::new(0.0, 0.000_877_1, 0.0);
        let to = (-0.020, 0.000_427_1 + inset);
        let hole = rod_x(0.000_312_7 + inset, to, 0.7562, aside);
        match topo::subtract(&run, &hole, tol) {
            Ok(BooleanResult::Body(cut)) => cut.body,
            other => panic!("the cut builds: {other:?}"),
        }
    };
    let body = drilled(0.0);
    let out = topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE)
        .expect("it builds silently")
        .body;
    assert_eq!(topo::validate_geometric(&out, tol), Ok(()), "tier 3 passes");
    let want = volume(&body) - volume(&drilled(t));
    let over = volume(&out) / want - 1.0;
    assert!(1e-4 < over && over < 3e-4, "too large by {over}");
}

/// **Two seams that pass each other on a slanted loop refuse**, though the
/// loop's own turn would name the arc between them: it is not the old
/// edge's. The hole's seam at 0.6 rad meets the loop at
/// `y = 1.5·sin 0.6 = 0.85` mm and the run's at `10·sin 0.1 = 1.00`; on
/// the walls moved by 0.5 mm they are at 1.13 and 0.95, and by 2.5 mm at
/// 2.26 and 0.75.
#[test]
fn two_seams_that_pass_on_a_slanted_loop_refuse() {
    for (degrees, inset) in [(25.0, 0.0005), (60.0, 0.0025)] {
        let label = format!("{degrees}° by {inset}");
        let drilled = SlantedHole::crossing(degrees, 0.0015, (0.6, 0.1));
        assert!(
            !drilled.corners_keep_their_order(inset),
            "{label}: two pass"
        );
        let error = face_refusal(&label, &drilled.body(Tol::witness()), inset);
        assert!(
            matches!(
                error,
                topo::ReplaceFaceError::MovedCornersPass {
                    cause: topo::PassCause::Seam,
                    ..
                }
            ),
            "{label}: {error:?}"
        );
    }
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

/// The ring's radii: a tube of 5 mm on a spine of 20 mm about `y`.
const SPINE: f64 = 0.020;
const TUBE: f64 = 0.005;

/// A ring of tube radius `tube` about `y`.
fn ring(tube: f64) -> Body<f64> {
    bend(tube, sweep::Revolution::Full)
}

/// As [`ring`], swept `through` a turn.
fn bend(tube: f64, through: sweep::Revolution<f64>) -> Body<f64> {
    let turn = [(SPINE - tube, 1.0), (SPINE + tube, 1.0)].map(|(x, b)| (Point2::new(x, 0.0), b));
    revolved_about_y(turn.to_vec(), through, Tol::witness())
}

/// A ring of tube radius `tube`: `2π²·R·a²`.
fn ring_volume(tube: f64) -> f64 {
    2.0 * PI * PI * SPINE * tube * tube
}

/// `∫₀^π f(θ) dθ`, the midpoint sum over `n` steps.
fn half_turn(n: i32, f: impl Fn(f64) -> f64) -> f64 {
    let step = PI / f64::from(n);
    (0..n).map(|i| f((f64::from(i) + 0.5) * step) * step).sum()
}

/// The area two discs share, of radii `a` and `b`, their centres `d` apart.
fn discs_share(a: f64, b: f64, d: f64) -> f64 {
    if d >= a + b {
        return 0.0;
    }
    if d <= (a - b).abs() {
        return PI * a.min(b).powi(2);
    }
    let part = |r: f64, s: f64| {
        let x = (d * d + r * r - s * s) / (2.0 * d);
        r * r * (x / r).acos() - x * (r * r - x * x).max(0.0).sqrt()
    };
    part(a, b) + part(b, a)
}

/// What a ring shares with a solid whose section at height `y` is the disc
/// of radius `disc(y)` about a point of the spine: at each height the
/// ring's section is the annulus `R ± √(a² − y²)`.
fn ring_shares_with_discs(tube: f64, disc: impl Fn(f64) -> f64) -> f64 {
    half_turn(100_000, |at| {
        let (h, y) = at.sin_cos();
        let (h, r) = (tube * h, disc(tube * y));
        (discs_share(SPINE + h, r, SPINE) - discs_share(SPINE - h, r, SPINE)) * h
    })
}

/// `2·∫₀^w √(far² − z²) dz`.
fn under_arc(far: f64, w: f64) -> f64 {
    w * (far * far - w * w).sqrt() + far * far * (w / far).asin()
}

/// What a ring shares with a rod of radius `r` along a radius of its
/// spine, through the tube: over a point of the rod's disc at height `y`,
/// what lies between the cylinders `R ± √(a² − y²)`.
fn ring_shares_with_rod(tube: f64, r: f64) -> f64 {
    half_turn(2000, |at| {
        let (sin, cos) = at.sin_cos();
        let (h, w) = ((tube * tube - (r * cos).powi(2)).sqrt(), r * sin);
        (under_arc(SPINE + h, w) - under_arc(SPINE - h, w)) * w
    })
}

/// The part of a ring between a half-plane from its axis and the plane
/// `d` beside that one: at a height `y`, between two circles.
fn slab_of_ring(tube: f64, d: f64) -> f64 {
    half_turn(2000, |at| {
        let h = tube * at.sin();
        (under_arc(SPINE + h, d) - under_arc(SPINE - h, d)) / 2.0 * h
    })
}

/// **Every sketch record left on `body` runs its edge**: at stations no
/// certificate samples, the declared curve is at the carrier's own point.
/// How many records of a bent curve, an arc or a revolved point, it read.
fn records_run_their_edges(label: &str, body: &AtRestBody<f64>) -> usize {
    let eps = Tol::witness().eps();
    let mut bent = 0;
    for (edge, record) in body.edges() {
        let curve = body.get_curve_geom(record.curve);
        let curve = curve.and_then(topo::CurveGeom::certified).unwrap();
        let Some(declared) = curve.authority().declared() else {
            continue;
        };
        bent += usize::from(!matches!(curve.carrier(), geom::Curve3::Line(_)));
        let (t0, t1) = curve.params();
        for s in [0.0, 0.037, 0.31, 0.553, 0.871, 1.0] {
            let p = declared.eval(s);
            let gap = p.distance(curve.carrier().eval(t0 + (t1 - t0) * s));
            assert!(
                gap <= eps,
                "{label}, {edge:?} at {s}: {gap} off its carrier"
            );
        }
    }
    bent
}

/// `out`, which an offset made of `body`, is valid at rest, meshes, has
/// volume `want` within a relative `good`, and runs its edges on their
/// sketch records: how many bent ones `body` has, and `out`.
fn holds(
    label: &str,
    (body, out): (&AtRestBody<f64>, &AtRestBody<f64>),
    (want, good): (f64, f64),
) -> (usize, usize) {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(out, tol), Ok(()), "{label}");
    let question = topo::test_support::pinned_resolution(tol);
    let read = topo::mass_properties(out, tol, question).unwrap().enclosure;
    // The reading's own width, and the volume between these walls and
    // walls one `ε` off them.
    let slack = read.volume_pad + good * want + 6e-3 * tol.eps();
    let got = read.volume;
    assert!(
        (got - want).abs() <= slack,
        "{label}: volume {got}, want {want} within {slack}"
    );
    let mesh = mesh::tessellate(out, 1e-4, tol).map(|_| ());
    assert!(mesh.is_ok(), "{label}: it meshes: {mesh:?}");
    let before = records_run_their_edges(label, body);
    let after = records_run_their_edges(label, out);
    assert!(before > 0, "{label}: it has a bent record to carry");
    (before, after)
}

/// `body` shelled by `t` with `open` left open [`holds`], each bent record
/// of its outer walls beside one on the inner.
fn shells_and_meshes(
    label: &str,
    body: &AtRestBody<f64>,
    (t, open): (f64, &[FaceKey]),
    (want, good): (f64, f64),
) {
    let out = topo::shell_open(body, t, open, Tol::witness(), geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"))
        .body;
    let (before, after) = holds(label, (body, &out), (want, good));
    assert_eq!(after, 2 * before, "{label}: bent records on both skins");
}

/// **A ring united with a rod shells**, closed and with the rod's two ends
/// open, one of them on the ring's axis.
#[test]
fn a_ring_with_a_rod_shells_closed_and_open() {
    let (rod, reach, t) = (0.0025, 0.035, 0.001);
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let ringed = finished("the ring", ring(TUBE), tol);
    let body = united(&ringed, &rod_x(rod, (0.0, reach), 0.7, still));
    let of = |t: f64, ends: f64| {
        let (a, r) = (TUBE - t, rod - t);
        ring_volume(a) + PI * r * r * (reach - 2.0 * ends) - ring_shares_with_rod(a, r)
    };
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), 2);
    for (label, open, inset) in [("closed", &[][..], t), ("open", &ends[..], 0.0)] {
        let label = format!("a ring with a rod, {label}");
        shells_and_meshes(
            &label,
            &body,
            (t, open),
            (of(0.0, 0.0) - of(t, inset), 1e-9),
        );
    }
}

/// **A ring with a ball of 7 mm on its spine shells.**
#[test]
fn a_ring_with_a_ball_on_its_spine_shells() {
    let (r, t) = (0.007, 0.001);
    let tol = Tol::witness();
    let ball = ball_poled_z(r, Vec3::new(SPINE, 0.0, 0.0), tol);
    let ringed = finished("the ring", ring(TUBE), tol);
    let body = united(&ringed, &finished("the ball", ball, tol));
    let of = |t: f64| {
        let (a, r) = (TUBE - t, r - t);
        let shared = ring_shares_with_discs(a, |y| (r * r - y * y).sqrt());
        ring_volume(a) + 4.0 / 3.0 * PI * r.powi(3) - shared
    };
    shells_and_meshes(
        "a ring with a ball",
        &body,
        (t, &[]),
        (of(0.0) - of(t), 1e-9),
    );
}

/// **A ring with a frustum through its tube shells**, closed and with the
/// frustum's two ends open.
#[test]
fn a_ring_with_a_frustum_shells_closed_and_open() {
    let (mid, slope, half, t) = (0.003, 0.1, 0.010, 0.001);
    let tol = Tol::witness();
    let shift = Vec3::new(SPINE, 0.0, 0.0);
    let post = placed(
        &frustum((mid, slope, half), 0.0),
        Vec3::unit_y(),
        0.4,
        shift,
    );
    let body = united(&finished("the ring", ring(TUBE), tol), &post);
    let of = |t: f64, ends: f64| {
        let (a, mid, half) = (TUBE - t, mid - t * slope.hypot(1.0), half - ends);
        let post = PI * 2.0 * half * (mid * mid + (slope * half).powi(2) / 3.0);
        ring_volume(a) + post - ring_shares_with_discs(a, |y| mid - slope * y)
    };
    let ends = flat_ends(&body);
    assert_eq!(ends.len(), 2);
    for (label, open, inset) in [("closed", &[][..], t), ("open", &ends[..], 0.0)] {
        let label = format!("a ring with a frustum, {label}");
        shells_and_meshes(
            &label,
            &body,
            (t, open),
            (of(0.0, 0.0) - of(t, inset), 1e-9),
        );
    }
}

/// **Two rings shell**, the second about `z`, its tube of 3 mm through the
/// first's where their spines cross at right angles. At a height `y` and a
/// depth `z` each ring is a run in `x`, and the runs' overlap is summed at
/// the middles of a grid. The overlap bends where one run's end passes the
/// other's, so the sum is good to about `1e-6`.
#[test]
fn two_rings_through_each_other_shell() {
    let (thin, t) = (0.003, 0.001);
    let tol = Tol::witness();
    let shift = Vec3::new(2.0 * SPINE, 0.0, 0.0);
    let other = placed(&ring(thin), Vec3::unit_x(), FRAC_PI_2, shift);
    let body = united(&finished("the ring", ring(TUBE), tol), &other);
    let of = |t: f64| {
        let (a, b) = (TUBE - t, thin - t);
        // A ring's run from its axis, at a height off its plane and a
        // depth across the run.
        let run = |tube: f64, height: f64, depth: f64| {
            let h = (tube * tube - height * height).sqrt();
            [SPINE - h, SPINE + h].map(|far| (far * far - depth * depth).sqrt())
        };
        let shared = half_turn(1000, |at| {
            let (sy, cy) = at.sin_cos();
            half_turn(1000, |at| {
                let (sz, cz) = at.sin_cos();
                let (y, z) = (a * cy, b * cz);
                let ([p0, p1], [q0, q1]) = (run(a, y, z), run(b, z, y));
                let (lo, hi) = (p0.max(2.0 * SPINE - q1), p1.min(2.0 * SPINE - q0));
                (hi - lo).max(0.0) * a * sy * b * sz
            })
        });
        ring_volume(a) + ring_volume(b) - shared
    };
    shells_and_meshes("two rings", &body, (t, &[]), (of(0.0) - of(t), 1e-6));
}

/// **An elbow's end moves out of its axis's plane and back into the bend**:
/// the wall's two records end at the moved end, whose plane no longer holds
/// the axis.
#[test]
fn an_elbows_end_moves_with_its_records() {
    let tol = Tol::witness();
    let quarter = sweep::Revolution::Partial(FRAC_PI_2);
    let elbow = finished("the elbow", bend(TUBE, quarter), tol);
    for (end, d) in flat_ends(&elbow).into_iter().zip([0.001, -0.001]) {
        let mut moved = elbow.clone().into_body();
        topo::replace_face_offset(&mut moved, end, d, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("the end moves by {d}: {e:?}"));
        let moved = finished("the moved elbow", moved, tol);
        let want = ring_volume(TUBE) / 4.0 + d.signum() * slab_of_ring(TUBE, d.abs());
        let label = format!("an end moved by {d}");
        let (before, after) = holds(&label, (&elbow, &moved), (want, 1e-9));
        assert_eq!(after, before, "{label}: bent records");
    }
}

/// **An elbow with a rod through its bend shells closed**: its wall's two
/// records take the inset tube's radius, and end at the moved ends.
#[test]
fn an_elbow_with_a_rod_shells() {
    let (rod, reach, t) = (0.0025, 0.035, 0.001);
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let quarter = sweep::Revolution::Partial(FRAC_PI_2);
    let elbow = finished("the elbow", bend(TUBE, quarter), tol);
    let rod_along = rod_x(rod, (0.0, reach), 0.7, still);
    let body = united(
        &elbow,
        &placed(&rod_along, Vec3::unit_y(), FRAC_PI_2 / 2.0, still),
    );
    let of = |t: f64| {
        let (a, r) = (TUBE - t, rod - t);
        ring_volume(a) / 4.0 - 2.0 * slab_of_ring(a, t) + PI * r * r * (reach - 2.0 * t)
            - ring_shares_with_rod(a, r)
    };
    shells_and_meshes(
        "an elbow with a rod",
        &body,
        (t, &[]),
        (of(0.0) - of(t), 1e-9),
    );
}

/// **A bent pipe's solid shells**, closed and with an end open: a rod, a
/// quarter turn and a rod, one body, whose walls meet along circles.
#[test]
fn a_bent_rod_shells_closed_and_open() {
    let (leg, t) = (0.010, 0.001);
    let tol = Tol::witness();
    let turn = [(-TUBE, 1.0), (TUBE, 1.0)].map(|(x, b)| (Point2::new(x, 0.0), b));
    let section = profile::Profile::new(
        profile::SketchPlane::xy(),
        vec![profile::test_support::bulge_loop(turn.to_vec())],
    );
    let axis = sweep::RevolveAxis {
        origin: Point2::new(SPINE, 0.0),
        dir: geom_core::Vec2::new(0.0, 1.0),
    };
    let legs = [
        sweep::PathLeg::Line { length: leg },
        sweep::PathLeg::Turn {
            axis,
            angle: FRAC_PI_2,
        },
        sweep::PathLeg::Line { length: leg },
    ];
    let bent = sweep::path_sweep(&section.validate(tol).unwrap(), &legs, tol);
    let bent = bent.unwrap_or_else(|e| panic!("the rod builds: {e}")).body;
    let of = |t: f64, ends: f64| PI * (TUBE - t).powi(2) * (2.0 * leg + FRAC_PI_2 * SPINE - ends);
    let ends = flat_ends(&bent);
    assert_eq!(ends.len(), 2);
    for (label, open, inset) in [("closed", &[][..], 2.0 * t), ("open", &ends[..1], t)] {
        let label = format!("a bent rod, {label}");
        let want = of(0.0, 0.0) - of(t, inset);
        shells_and_meshes(&label, &bent, (t, open), (want, 1e-9));
    }
}
