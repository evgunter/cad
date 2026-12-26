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

/// `body` shelled by `t` with `open` left open: valid at rest, of volume
/// `want` within a relative `rel`, and closed when meshed, its triangles
/// holding that volume to the mesh's own bound. An edge that runs across a
/// hole passes the first two and not the third.
fn shells(
    label: &str,
    body: &AtRestBody<f64>,
    t: f64,
    open: &[FaceKey],
    want: f64,
    rel: f64,
) -> topo::Shelled<f64> {
    let tol = Tol::witness();
    let out = topo::shell_open(body, t, open, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"));
    is_sound(label, &out.body, want, rel);
    out
}

/// Holds `body` to what [`shells`] says of one.
fn is_sound(label: &str, body: &AtRestBody<f64>, want: f64, rel: f64) {
    let tol = Tol::witness();
    assert_eq!(topo::validate_geometric(body, tol), Ok(()), "{label}");
    let got = volume(body);
    assert!(
        (got - want).abs() <= rel * want,
        "{label}: volume {got}, want {want}"
    );
    let area = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .surface_area;
    let delta = 1e-4;
    let mesh = mesh::tessellate(body, delta, tol)
        .unwrap_or_else(|e| panic!("{label}: it meshes, got {e:?}"));
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{label}");
    mesh::validate::check_volume(&mesh, want, area, delta)
        .unwrap_or_else(|e| panic!("{label}: the mesh's volume, {e:?}"));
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
/// loop builds**, the two in the other order on the cavity's loop. The
/// branch's axis is 2 mm off the run's and its seam turned 0.37, so the seam
/// meets the loop at `y = 2 − 6·sin 0.37 = −0.17` mm, beside the run's own
/// at `y = 0`; on the branch inset to 5 mm it is at `+0.19` mm, on the
/// other side.
#[test]
fn a_shell_that_slides_one_seam_past_another_builds() {
    tee_shells(&Tee {
        label: "a tee with its seams close",
        thin: 0.006,
        off: 0.002,
        spin: 0.37,
        through: false,
    });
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

/// **The volume of the drilled run** with its round wall inset by `inset`,
/// its ends by `ends`, and the hole grown by `inset`. The hole takes the
/// run's wall and what the thin disc's prism holds inside it:
/// [`tee_volume`]'s arms of no length, less.
fn drilled_volume(inset: f64, ends: f64) -> f64 {
    tee_volume(BIG - inset, REACH - ends, 0.006 + inset, 0.0, 0.0, 2.0)
}

/// Shells the run drilled with its seam at `seam` by 1 mm, closed or with
/// both ends open, against [`drilled_volume`]: the shell's edges.
fn drilled_shells(seam: f64, open: bool) -> usize {
    let (t, tol) = (0.001, Tol::witness());
    let body = drilled(seam);
    let (ends, kept) = if open {
        (flat_ends(&body), 0.0)
    } else {
        (Vec::new(), t)
    };
    let want = drilled_volume(0.0, 0.0) - drilled_volume(t, kept);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let label = format!("{}°, open: {open}", seam.to_degrees());
    shells(&label, &body, t, &ends, want, rel)
        .body
        .edges()
        .count()
}

/// **A moved seam runs into a hole it stood clear of, and is cut in two by
/// it.** The rod's seam at `β` from the hole's axis passes the hole where
/// `R·sin β > r`, and meets it on the inset walls where
/// `(R − t)·sin β < r + t`, which at 40.1° are 6.44 > 6 and 5.80 < 7 mm.
/// Beside the rod with its seams clear on both walls, at 53°, each of the
/// two seams is in two pieces, and each of the four corners parts the loop
/// it is on: 2 + 4 edges more.
#[test]
fn a_seam_the_inset_moves_into_a_hole_is_cut_by_it() {
    let edges = |degrees: f64| [false, true].map(|open| drilled_shells(degrees.to_radians(), open));
    assert_eq!(edges(40.1), edges(53.0).map(|clear| clear + 6));
}

/// **A shell does not ask where a rod's seams are**: the drilled run with
/// its seams all the way round, both walls crossed by the hole and clear of
/// it, on either side of the hole, and at each place the inset moves a seam
/// into it.
#[test]
fn a_drilled_rod_shells_wherever_its_seam_is() {
    for degrees in [0.0_f64, 36.5, 50.5, 90.0, 129.5, 143.5] {
        drilled_shells(degrees.to_radians(), false);
    }
}

/// **A tee and a drilled run shell alike wherever nobody placed their
/// seams**: each is drawn a turn for each rod's seams, an offset and a
/// thickness, and the volume is the one the drawing has, which no seam is
/// in. At a tolerance over 1e-7 a reading of a draw in seven or so falls in
/// the band, in the union, the cut or the shell, and such a draw is drawn
/// again; at a finer one so few do that none is allowed for.
#[test]
fn a_shell_does_not_depend_on_where_the_seams_are() {
    let mut rng = test_utils::fuzz::start("shell_pipe_tee_seams");
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let undecided =
        |e: &dyn std::fmt::Debug| tol.eps() > 1e-7 && format!("{e:?}").contains("Indeterminate");
    let wanted = test_utils::fuzz::scaled(2);
    let (mut drew, mut shelled) = (0, 0);
    'draw: while shelled < wanted {
        drew += 1;
        assert!(
            drew <= 5 * wanted,
            "most draws are read: {}",
            test_utils::fuzz::replay()
        );
        let (run, branch) = (rng.range(0.0, PI), rng.range(0.0, PI));
        let off = rng.range(-0.003, 0.003);
        // The widened hole stays inside the inset rod: `|off| + 6 + t < 10 − t`.
        let t = rng.range(0.0003, ((0.0038 - off.abs()) / 2.0).min(0.002));
        let drawn = |thin| {
            let shift = Vec3::new(0.0, off, 0.0);
            let from = if thin { 0.0 } else { -REACH };
            (
                placed(&rod_z(BIG, (-REACH, REACH)), Vec3::unit_z(), run, still),
                rod_x(0.006, (from, REACH), branch, shift),
            )
        };
        let cut = |thin| {
            let (a, b) = drawn(thin);
            let made = if thin {
                topo::union(&a, &b, tol)
            } else {
                topo::subtract(&a, &b, tol)
            };
            match made {
                Ok(BooleanResult::Body(made)) => Some(made.body),
                other if undecided(&other) => None,
                other => panic!("{}: got {other:?}", test_utils::fuzz::replay()),
            }
        };
        let (Some(tee), Some(bored)) = (cut(true), cut(false)) else {
            continue;
        };
        let tee_of = |inset: f64| {
            let reach = REACH - inset;
            tee_volume(BIG - inset, reach, 0.006 - inset, off, reach, 1.0)
        };
        let bored_of =
            |inset: f64| tee_volume(BIG - inset, REACH - inset, 0.006 + inset, off, 0.0, 2.0);
        for (what, body, want) in [
            ("tee", &tee, tee_of(0.0) - tee_of(t)),
            ("bore", &bored, bored_of(0.0) - bored_of(t)),
        ] {
            let label = format!(
                "{what}: seams at {run} and {branch}, {off} off, {t} thick, {}",
                test_utils::fuzz::replay()
            );
            if tol.eps() > 1e-7
                && topo::shell(body, t, tol, geom_core::WorkAllowance::ONE)
                    .is_err_and(|e| undecided(&e))
            {
                continue 'draw;
            }
            shells(&label, body, t, &[], want, 1e-9 + 6e-3 * tol.eps() / want);
        }
        shelled += 1;
    }
}

/// **A run with two holes at right angles shells**, its seams at 45° to
/// both. Each of its seams runs into both holes on the inset walls, and no
/// turn of the run stands them clear.
#[test]
fn a_rod_with_two_crossed_holes_shells() {
    let (t, tol) = (0.001, Tol::witness());
    let hole = |turn: f64, z: f64| {
        let rod = rod_x(0.006, (-REACH, REACH), 0.0, Vec3::new(0.0, 0.0, z));
        placed(&rod, Vec3::unit_z(), turn, Vec3::new(0.0, 0.0, 0.0))
    };
    let still = Vec3::new(0.0, 0.0, 0.0);
    let mut body = placed(
        &rod_z(BIG, (-REACH, REACH)),
        Vec3::unit_z(),
        PI / 4.0,
        still,
    );
    for (turn, z) in [(0.0, 0.012), (FRAC_PI_2, -0.012)] {
        let Ok(BooleanResult::Body(cut)) = topo::subtract(&body, &hole(turn, z), tol) else {
            panic!("the hole at {z} cuts")
        };
        body = cut.body;
    }
    let of = |inset: f64| {
        let r: f64 = BIG - inset;
        let holes = tee_volume(r, 0.0, 0.006 + inset, 0.0, 0.0, 2.0);
        PI * r * r * 2.0 * (REACH - inset) + 2.0 * holes
    };
    let want = of(0.0) - of(t);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    shells("two holes", &body, t, &[], want, rel);
}

/// **A cut that would touch the hole on the inset wall and not cross it
/// refuses, with ways out that work.** The seam at `β = asin(7/9)` stands
/// 7 mm off the hole's axis on the wall of radius 9, and the hole grown to 7
/// reaches it at one point.
#[test]
fn a_seam_that_grazes_the_hole_refuses_with_a_way_out() {
    let tol = Tol::witness();
    let graze = (7.0_f64 / 9.0).asin();
    let shell = |seam: f64, t: f64| {
        topo::shell(&drilled(seam), t, tol, geom_core::WorkAllowance::ONE).map(|_| ())
    };
    let error = match shell(graze, 0.001) {
        Err(error) => error.to_string(),
        Ok(()) => panic!("a cut on the hole's rim shells"),
    };
    assert!(error.contains("Recourse: "), "{error}");
    assert!(shell(graze + 0.02, 0.001).is_ok(), "the cut turned");
    assert!(shell(graze, 0.0009).is_ok(), "another thickness");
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

/// [`slanted`] shelled by `t`, against the wall's own
/// volume: a hole of radius `r` slanted by `φ` takes `1/sin φ` of what it
/// takes square, which is [`tee_volume`]'s arms of no length.
fn a_slanted_hole_shells(degrees: f64, hole: f64, spins: (f64, f64), t: f64) {
    let of = |inset: f64| {
        let (big, half) = (BIG - inset, SLANT_HALF - inset);
        let square = tee_volume(big, 0.0, hole + inset, 0.0, 0.0, 2.0);
        PI * big * big * 2.0 * half + square / degrees.to_radians().sin()
    };
    let label = format!("{degrees}°, a hole of {hole}, by {t}");
    let want = of(0.0) - of(t);
    let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
    shells(&label, &slanted(degrees, hole, spins), t, &[], want, rel);
}

/// **A hole at a shallow slant shells**: its loop on the run is long and
/// thin, and the corners at its tips slide farther than the ball the
/// section is first read over, which is sized at the edge's middle.
#[test]
fn a_hole_whose_tips_outrun_the_edges_middle_shells() {
    a_slanted_hole_shells(25.0, 0.003, (0.0, 0.0), 0.0005);
}

/// **A corner past the middle of the widened hole keeps its own side**: the
/// run's seam enters and leaves the hole of 4 mm, and the old corner on
/// the hole of 1.5 mm stands nearer the other crossing.
#[test]
fn a_corner_nearer_the_holes_far_side_keeps_its_own() {
    a_slanted_hole_shells(45.0, 0.0015, (0.0, 0.0), 0.0025);
}

/// **A loop's corner that slides past its old end's side of the loop is
/// named on its own turn.** The old end stands between the widened loop's
/// two sides, and its foot is on either.
#[test]
fn a_thin_hole_widened_at_a_slant_shells() {
    a_slanted_hole_shells(25.0, 0.0015, (0.0, 0.0), 0.0025);
}

/// **Two seams that pass each other on a slanted loop shell.** The hole's
/// seam at 0.6 rad meets the loop at `y = 1.5·sin 0.6 = 0.85` mm and the
/// run's at `10·sin 0.1 = 1.00`; on the walls moved by 0.5 mm they are at
/// 1.13 and 0.95.
#[test]
fn two_seams_that_pass_on_a_slanted_loop_shell() {
    a_slanted_hole_shells(25.0, 0.0015, (0.6, 0.1), 0.0005);
}

/// **A seam that leaves the loop runs whole on the cavity.** The run's seam
/// at `sin β = 0.595` crosses the branch's loop at `y = 5.95` mm of its 6;
/// on the walls inset by 0.5 mm it stands at 5.65 mm and the branch reaches
/// 5.5, so it runs from end to end beside the loop, which has no corner of
/// it.
#[test]
fn a_seam_that_leaves_the_loop_runs_whole() {
    let (t, tol) = (0.0005, Tol::witness());
    let still = Vec3::new(0.0, 0.0, 0.0);
    let run = rod_z(BIG, (-REACH, REACH));
    let run = placed(&run, Vec3::unit_z(), 0.595_f64.asin(), still);
    let body = united(&run, &rod_x(0.006, (0.0, REACH), 0.3, still));
    let ends = flat_ends(&body);
    let of = |inset: f64, ends: f64| {
        let reach = REACH - ends;
        tee_volume(BIG - inset, reach, 0.006 - inset, 0.0, reach, 1.0)
    };
    for (how, open, end) in [("closed", &[][..], t), ("open", &ends[..], 0.0)] {
        let want = of(0.0, 0.0) - of(t, end);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        let out = shells(&format!("off the loop, {how}"), &body, t, open, want, rel);
        // One edge of the cavity is what the seam's two pieces were.
        let whole = out
            .naming
            .inner_edges
            .iter()
            .filter(|(_, o)| matches!(o, topo::EdgeOrigin::Whole(of) if of.len() == 2))
            .count();
        assert_eq!(whole, 1, "{how}: {:?}", out.naming.inner_edges);
    }
}

/// **One wall that moves takes the other's seams with it**: the hole alone
/// grown into a seam that stood clear, and shrunk off one that it cut, and
/// what the door says each cell is of the body before.
#[test]
fn a_hole_that_moves_alone_cuts_a_seam_and_leaves_one() {
    let tol = Tol::witness();
    for (label, deg, by, edges) in [
        ("grown into the seams", 40.0_f64, 0.001, 6_isize),
        ("shrunk off the seams", 36.0, -0.0002, -6),
    ] {
        let before = drilled(deg.to_radians());
        let mut body: Body<f64> = (*before).clone();
        let moved = wall_moved(label, &mut body, 0.006, by).moved;
        assert_eq!(
            body.edges().count().cast_signed() - before.edges().count().cast_signed(),
            edges,
            "{label}"
        );
        for (face, _) in body.faces() {
            assert!(before.get_face(moved.face(face)).is_some(), "{label}");
        }
        for (edge, _) in body.edges() {
            let origin = moved.edge(edge);
            assert!(!origin.edges().is_empty(), "{label}");
            for &e in origin.edges() {
                assert!(before.get_edge(e).is_some(), "{label}: {origin:?}");
            }
        }
        let new = body
            .vertices()
            .filter(|&(v, _)| moved.vertex(v).vertex().is_none())
            .count();
        assert_eq!(new, if by > 0.0 { 4 } else { 0 }, "{label}");
        let want = tee_volume(BIG, REACH, 0.006 + by, 0.0, 0.0, 2.0);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        is_sound(label, &finished(label, body, tol), want, rel);
    }
}

/// `body` with the walls of radius `from` offset by `by`.
fn wall_moved(label: &str, body: &mut Body<f64>, from: f64, by: f64) -> topo::OffsetOutcome {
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
    .unwrap_or_else(|e| panic!("{label}: the wall moves, got {e:?}"))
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
