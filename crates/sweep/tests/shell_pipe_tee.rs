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
use sweep::test_support::crossed_run::{BIG, Cross, REACH, Run, crossing, rod_of_arcs, tee_volume};
use sweep::test_support::slanted_hole::SlantedHole;
use sweep::test_support::{ball_poled_z, finished, prism_at, revolved_about_y};
use topo::construction::Construct;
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
    let out = crate::common::shell_flat(body, t, open, tol, geom_core::WorkAllowance::ONE)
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
        shells_as_said(&label, &body, (t, 5.0), open, (want, rel(want)));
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
    shells_as_said(label, &body, (t, 5.0), &[], (want, rel));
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

/// `out`, which a move of `body` by `by` made and says `said` of, says of
/// each of its cells what it was ([`topo::test_support::origins_stand`]). A
/// wall that moves by `t` carries a corner between two walls at right angles
/// by a few times `t`, and `lean` is how many.
fn origins_stand(
    label: &str,
    (body, out): (&Body<f64>, &Body<f64>),
    said: &topo::test_support::SaidOrigins,
    (by, lean): (f64, f64),
) {
    let stand = topo::test_support::origins_stand(body, out, said, lean * by.abs(), Tol::witness());
    assert_eq!(stand, Ok(()), "{label}");
}

/// [`shells`], each cell of the cavity [`origins_stand`]s.
pub(crate) fn shells_as_said(
    label: &str,
    body: &AtRestBody<f64>,
    (t, lean): (f64, f64),
    open: &[FaceKey],
    (want, rel): (f64, f64),
) -> topo::Shelled<f64> {
    let out = shells(label, body, t, open, want, rel);
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    origins_stand(label, (body, &out.body), &said, (t, lean));
    rims_are_drawn(label, body, &out, t);
    out
}

/// **Each round edge of a rim against the drawing.** An end's plane stands
/// square to the walls that it cuts, so it cuts the hollow in circles about
/// the operand's own there, one wall off them. Each edge that the hollow has
/// on the rim is on such a circle, and the old edges that it is said to be of
/// are those that it runs beside.
fn rims_are_drawn(label: &str, before: &Body<f64>, out: &topo::Shelled<f64>, t: f64) {
    let along = |body: &Body<f64>, edge, steps: u32| -> Vec<Point3<f64>> {
        let curve = body.edge(edge).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let at = |i| t0 + (t1 - t0) * f64::from(i) / f64::from(steps);
        (0..=steps).map(|i| curve.carrier().eval(at(i))).collect()
    };
    for rim in &out.naming.rims {
        let arcs: Vec<_> = (before.edges().map(|(edge, _)| edge))
            .filter(|&edge| {
                let sides = topo::edge_faces(before, edge);
                sides.iter().any(|side| rim.sources.contains(side))
            })
            .filter_map(|edge| {
                let curve = before.edge(edge).unwrap().certified().unwrap();
                let geom::Curve3::Circle(circle) = curve.carrier() else {
                    return None;
                };
                let centre = circle.frame().origin();
                Some((edge, centre, circle.radius(), along(before, edge, 4096)))
            })
            .collect();
        let mut held = 0;
        for (edge, origin) in rim.parts.iter().flat_map(|part| &part.hollow_edges) {
            let drawn = out.body.edge(*edge).unwrap().certified().unwrap();
            if !matches!(drawn.carrier(), geom::Curve3::Circle { .. }) {
                continue;
            }
            held += 1;
            // Which old arc runs beside each point: more than one at a corner.
            let points = along(&out.body, *edge, 64);
            let beside = points[1..64].iter().map(|p| {
                let near = arcs.iter().filter(|(_, centre, radius, old)| {
                    let out = *p - *centre;
                    let was = *centre + out * (*radius / out.norm());
                    let step = 8.0 * radius / 4096.0;
                    ((out.norm() - radius).abs() - t).abs() < 1e-9 + 10.0 * Tol::witness().eps()
                        && old.iter().any(|at| at.distance(was) < step)
                });
                near.map(|arc| arc.0).collect::<Vec<_>>()
            });
            let beside: Vec<_> = beside.collect();
            let said = origin.edges();
            assert!(
                beside
                    .iter()
                    .all(|at| at.iter().any(|of| said.contains(of))),
                "{label}: {edge:?} is said to be {origin:?}, and runs beside {beside:?}"
            );
            let met = |of: &topo::EdgeKey| beside.iter().any(|at| at[..] == [*of]);
            assert!(
                said.iter().all(met),
                "{label}: {edge:?} is said to be {origin:?}, and runs beside {beside:?}"
            );
        }
        assert_eq!(held > 0, !arcs.is_empty(), "{label}: an edge is held");
    }
}

/// Shells `run` by `t`: the body, and the shell.
fn run_shells(run: &Run, label: &str, t: f64) -> (AtRestBody<f64>, topo::Shelled<f64>) {
    let body = run
        .inset(0.0, Tol::witness())
        .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
    let want = run.volume(0.0) - run.volume(t);
    let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
    let out = shells_as_said(label, &body, (t, 5.0), &[], (want, rel));
    (body, out)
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
    shells_as_said(&label, &body, (t, 5.0), &ends, (want, rel))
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

/// **A run shells alike wherever nobody placed its cuts**: its outline in
/// one arc to six, one to three holes and branches along it, each at a turn,
/// an offset and a radius of its own and in one arc to four, and a thickness.
/// The volume is the one the drawing has, which no cut is in, and each cell of
/// the cavity is held to the one it is said to be.
///
/// A draw may refuse for a reason that is known here and no other: a reading
/// falls in the band, or a cut touches a hole or ends too near a corner of it.
/// Where the tolerance is a fine one some draw shells.
#[test]
fn a_shell_does_not_depend_on_where_the_seams_are() {
    let mut rng = test_utils::fuzz::start("shell_pipe_tee_seams");
    let wanted = test_utils::fuzz::scaled(4);
    let mut refused = Vec::new();
    for _ in 0..wanted {
        let count = 1 + rng.below(3);
        let t = rng.range(0.0003, 0.0014);
        let crosses: Vec<Cross> = (0..count)
            .map(|k| Cross {
                r: rng.range(0.003, 0.0062),
                hole: rng.below(2) == 0,
                z: (k as f64 - (count - 1) as f64 / 2.0) * 0.018,
                turn: rng.range(0.0, 360.0),
                off: rng.range(-0.001, 0.001),
                spin: rng.range(0.0, 360.0),
                through: rng.below(2) == 0,
                arcs: 1 + rng.below(4),
            })
            .collect();
        let run = Run {
            half: REACH,
            arcs: 1 + rng.below(6),
            seam: rng.range(0.0, 360.0),
            crosses: &crosses,
        };
        let label = format!(
            "{t} thick, {} arcs at {}°, {crosses:?}, {}",
            run.arcs,
            run.seam,
            test_utils::fuzz::replay()
        );
        let body = match run.inset(0.0, Tol::witness()) {
            Ok(body) => body,
            Err(e) => {
                refused.push(format!("{label}: it does not build: {e:?}"));
                continue;
            }
        };
        let tol = Tol::witness();
        match topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE) {
            Ok(out) => {
                let want = run.volume(0.0) - run.volume(t);
                is_sound(&label, &out.body, want, 1e-9 + 6e-3 * tol.eps() / want);
                let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
                origins_stand(&label, (&body, &out.body), &said, (t, 6.0));
            }
            Err(e) => {
                use topo::{CutTrouble, ReplaceFaceError as R};
                let topo::ShellError::Face { error, .. } = &e else {
                    panic!("{label}: it shells, got {e:?}")
                };
                let why = match &**error {
                    R::Escalated { .. } => "undecided",
                    R::CutNotLaid {
                        why: CutTrouble::Touches | CutTrouble::TooNear,
                        ..
                    } => "a cut touches",
                    _ => panic!("{label}: it shells, got {e:?}"),
                };
                refused.push(format!("{label}: {why}: {e:?}"));
            }
        }
    }
    assert!(
        refused.len() < wanted || Tol::witness().eps() > 1e-7,
        "none of {wanted} shells: {refused:#?}"
    );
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
    shells_as_said("two holes", &body, (t, 5.0), &[], (want, rel));
}

/// **A run of three arcs shells with a branch on two of its faces.** Each
/// branch is on a face between two of the run's rulings, and its wall's
/// surface comes off the line of a third, on the run's far side. Nothing that a
/// ruling meets on its own faces changes.
#[test]
fn two_branches_on_a_run_of_three_arcs_shell() {
    let (label, half) = ("two branches on three arcs", 0.035);
    let crosses = [
        crossing(false, -0.017, 144.8),
        crossing(false, 0.017, 335.2),
    ];
    let run = Run {
        half,
        arcs: 3,
        seam: 0.0,
        crosses: &crosses,
    };
    let (body, out) = run_shells(&run, label, 0.001);
    assert_eq!(
        body.faces().count() * 2,
        out.body.faces().count(),
        "{label}"
    );
}

/// **Two lines of cuts come off one wall and go back.** The run's rulings
/// 30° to either side of the hole's axis, one at each of its mouths, stand
/// clear of the hole (`10·sin 30° > 4.5`) and are run into by it on the inset
/// walls (`9·sin 30° < 5.5`). Each cut that comes off makes two of the wall's
/// three faces one, and they are three again after.
#[test]
fn two_lines_of_one_wall_are_laid_again() {
    let hole = Cross {
        r: 0.0045,
        through: true,
        ..crossing(true, 0.0, 0.0)
    };
    for seam in [-30.0, 32.0] {
        let run = Run {
            half: REACH,
            arcs: 3,
            seam,
            crosses: &[hole],
        };
        let label = format!("three arcs at {seam}°");
        let (body, out) = run_shells(&run, &label, 0.001);
        assert_eq!(
            body.faces().count() * 2,
            out.body.faces().count(),
            "{label}"
        );
    }
}

/// **Two seams that pass each other on a loop round both walls shell.** A
/// frustum about `z`, 10 mm at `z = 0` and half a millimetre less for each up,
/// has a rod of 6 mm out of its top, tilted 0.1 rad. Each wall has one seam, so
/// their loop has two corners and two arcs, one of 0.4 mm and one of the rest
/// of the turn, and once the seams have passed, each arc runs between the same
/// two corners as the other did. The rod's seam comes off for a hole of 2 mm
/// that it stands 0.3 mm clear of, and each arc is then a part of the loop and
/// neither of the old two.
#[test]
fn two_seams_that_pass_on_a_loop_round_both_walls_shell() {
    let (t, tilt, tol) = (0.001, 0.1_f64, Tol::witness());
    if tol.eps() > 1e-7 {
        test_utils::vacuity::stood_down(
            "two_seams_that_pass_on_a_loop_round_both_walls_shell",
            "the union of the two walls is undecided",
        );
        return;
    }
    let still = Vec3::new(0.0, 0.0, 0.0);
    let of = |t: f64| {
        let cone = placed(
            &frustum((BIG, 0.5, 0.011), t),
            Vec3::unit_x(),
            FRAC_PI_2,
            still,
        );
        // The rod's seam meets the loop 1.4395 rad round from the way it
        // tilts, and on the inset walls 1.4185. The frustum's is between.
        let cone = placed(&cone, Vec3::unit_z(), 1.429, still);
        let rod = rod_of_arcs(0.006 - t, (0.0, 0.040 - t), 1, 90.0, Tol::witness());
        let hole = rod_x(0.002 + t, (-0.012, 0.012), 0.0, still);
        let hole = placed(
            &hole,
            Vec3::unit_z(),
            FRAC_PI_2 - 0.393,
            Vec3::new(0.0, 0.0, 0.025),
        );
        let tilted = |body| placed(body, Vec3::unit_y(), tilt, still);
        let both = united(&cone, &tilted(&rod));
        match topo::subtract(&both, &tilted(&hole), tol) {
            Ok(BooleanResult::Body(built)) => built.body,
            other => panic!("the hole is cut: {other:?}"),
        }
    };
    let body = of(0.0);
    let want = volume(&body) - volume(&of(t));
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let out = shells_as_said("a rod out of a frustum", &body, (t, 5.0), &[], (want, rel));
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    // Two arcs of the loop, two pieces of the seam and the three that the
    // seam cuts the hole's edges into.
    let parts = said
        .edges
        .iter()
        .filter(|(_, o)| matches!(o, topo::EdgeOrigin::PartOf(_)));
    assert_eq!(parts.count(), 7, "{:?}", said.edges);
}

/// A run in two lengths that meet at `z = 0`, each an outline of `arcs` arcs
/// from `seam` degrees round. The upper is drawn from its other end where
/// `turned`, so that its cuts run the other way.
fn two_lengths((arcs, seam): (usize, f64), turned: bool) -> AtRestBody<f64> {
    let (tol, still) = (Tol::witness(), Vec3::new(0.0, 0.0, 0.0));
    let length = |span, seam| finished("a length", rod_of_arcs(BIG, span, arcs, seam, tol), tol);
    let below = length((-REACH, 0.0), seam);
    let above = if turned {
        let other = length((-REACH, 0.0), 180.0 - seam);
        placed(&other, Vec3::unit_y(), PI, still)
    } else {
        length((0.0, REACH), seam)
    };
    united(&below, &above)
}

/// `run` in [`two_lengths`], with what crosses it. `None` at a coarse
/// tolerance where the band leaves its Boolean undecided.
fn crossed_at_a_joint(label: &str, run: &Run, turned: bool) -> Option<AtRestBody<f64>> {
    let tol = Tol::witness();
    match run.crossed(two_lengths((run.arcs, run.seam), turned), 0.0, tol) {
        Ok(body) => Some(body),
        Err(topo::BooleanError::Escalated(_)) if tol.eps() > 1e-7 => {
            test_utils::vacuity::stood_down(label, "its Boolean is undecided");
            None
        }
        Err(e) => panic!("{label}: it builds, got {e:?}"),
    }
}

/// **A cut that comes to end on an edge inside its own wall shells.** A run
/// built in two lengths keeps the circle they meet at, one wall on both its
/// sides, and a branch or a hole there covers a stretch of it. Where the
/// moved wall uncovers the place that a seam crosses the circle at, the seam
/// ends there, and the corner is where it meets the next length. The volume is
/// the run's in one length.
///
/// The last body's upper length is drawn from its other end, its two cuts on
/// the lines of the lower's and running against them, and an inset hole cuts
/// the lower's.
#[test]
fn a_cut_that_ends_on_a_joint_of_two_lengths_shells() {
    let (t, tol) = (0.001, Tol::witness());
    let branch = |arcs| Cross {
        spin: 77.0,
        arcs,
        ..crossing(false, 0.0, 0.0)
    };
    let hole = Cross {
        spin: 77.0,
        through: true,
        ..crossing(true, -0.015, 0.0)
    };
    for (label, lengths, turned, cross) in [
        ("a branch at a joint", (1, 35.0), false, branch(1)),
        ("a branch, the lengths opposed", (1, 35.0), true, branch(2)),
        ("a hole beside a joint", (2, 39.0), true, hole),
    ] {
        let run = Run {
            half: REACH,
            arcs: lengths.0,
            seam: lengths.1,
            crosses: &[cross],
        };
        let Some(body) = crossed_at_a_joint(label, &run, turned) else {
            continue;
        };
        let want = run.volume(0.0) - run.volume(t);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        shells_as_said(label, &body, (t, 5.0), &[], (want, rel));
    }
}

/// **An arc of the circle that two lengths meet at is the arc it was, whatever
/// the faces beside it became.** The upper length has two corners, at 30° to
/// either side of a branch of 5.3 mm that covers both. On the inset walls the
/// branch draws back from them, and the narrow face's two pieces, one at each end
/// of the branch, are one. The lower length's two cuts, 10° apart, meet the circle
/// under that face. Of the three arcs beside it, the outer two are split off the
/// circle's one long arc again when the upper cuts are laid, and each is told from
/// the other by its corners and the way that it runs. That way is read off which of
/// its two faces comes first by key, and here a face below the circle comes between
/// the two that are one.
#[test]
fn an_arc_between_two_lengths_is_itself_beside_a_joined_face() {
    let (t, tol) = (0.001, Tol::witness());
    let label = "a joined face at a joint";
    let run = Run {
        half: REACH,
        arcs: 2,
        seam: 0.0,
        crosses: &[Cross {
            r: 0.0053,
            ..crossing(false, 0.012, 0.0)
        }],
    };
    let upper = length_with_corners(&[-30.0, 30.0], (0.0, REACH));
    let lower = length_with_corners(&[0.0, 10.0], (-REACH, 0.0));
    let body = match run.crossed(united(&upper, &lower), 0.0, tol) {
        Ok(body) => body,
        Err(topo::BooleanError::Escalated(_)) if tol.eps() > 1e-7 => {
            test_utils::vacuity::stood_down(label, "its Boolean is undecided");
            return;
        }
        Err(e) => panic!("{label}: it builds, got {e:?}"),
    };
    let want = run.volume(0.0) - run.volume(t);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let out = shells_as_said(label, &body, (t, 5.0), &[], (want, rel));
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    assert_eq!(
        said.other_faces(&body),
        [1, 0, 0],
        "{label}: {:?}",
        said.faces
    );
    // The circle's arcs have one wall on both of their sides.
    let on_the_joint = |body: &Body<f64>, edge| {
        let [a, b] = topo::edge_faces(body, edge).map(|f| body.get_face(f).unwrap().surface);
        let curve = body.edge(edge).unwrap().certified().unwrap().carrier();
        a == b && matches!(curve, geom::Curve3::Circle(_))
    };
    let mut arcs = 0;
    for (moved, origin) in &said.edges {
        if !on_the_joint(&out.body, *moved) {
            continue;
        }
        let topo::EdgeOrigin::Edge(was) = *origin else {
            panic!("{label}: {moved:?} is {origin:?}");
        };
        assert!(on_the_joint(&body, was), "{label}: {moved:?} is {was:?}");
        arcs += 1;
    }
    assert_eq!(arcs, 4, "{label}");
}

/// **A hole at a joint of two lengths narrows off their seams**: moved alone
/// from 6 to 5 mm it uncovers the place where the seams cross the circle
/// that the lengths meet at, and each runs on to it.
#[test]
fn a_hole_narrowed_at_a_joint_leaves_the_seams_whole() {
    let tol = Tol::witness();
    let hole = |r| Cross {
        r,
        spin: 77.0,
        through: true,
        arcs: 1,
        ..crossing(true, 0.0, 0.0)
    };
    let [wide, narrow] = [[hole(0.006)], [hole(0.005)]];
    let run = |crosses| Run {
        half: REACH,
        arcs: 1,
        seam: 35.0,
        crosses,
    };
    for turned in [false, true] {
        let label = format!("a hole narrowed at a joint, opposed: {turned}");
        let Some(before) = crossed_at_a_joint(&label, &run(&wide), turned) else {
            continue;
        };
        let mut body: Body<f64> = (*before).clone();
        let out = wall_moved(&label, &mut body, 0.006, -0.001);
        let ends_on_the_joint = body
            .vertices()
            .filter(|&(v, _)| out.moved.vertex(v).vertex().is_none())
            .count();
        assert!(ends_on_the_joint > 0, "{label}");
        let said = topo::test_support::SaidOrigins::of_move(&body, &out.moved);
        origins_stand(&label, (&before, &body), &said, (0.001, 5.0));
        let want = run(&narrow).volume(0.0);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        is_sound(&label, &finished(&label, body, tol), want, rel);
    }
}

/// The run's inset walls have other faces than the run's, the count of which
/// [`SaidOrigins::other_faces`] gives: those that are several in one, the
/// parts, and those used up.
///
/// [`SaidOrigins::other_faces`]: topo::test_support::SaidOrigins::other_faces
type OtherFaces = (&'static str, usize, f64, &'static [Cross], [usize; 3]);

/// Four arcs with two of their corners in the way of a hole that goes
/// through: the hole widened parts the face between them in two, on each side.
/// Six, with two corners on a branch that the inset takes off it: the faces
/// between them at its two ends are one. The same with a narrower hole along
/// that strip: one part of the farther face is one with the nearer.
///
/// Two through holes of 6 mm, 10 mm apart along the run, overlap, and their
/// loops cross `√(36 − 25) = 3.32` mm off the run's middle. A seam of the run
/// at 30°, 5 mm off it, leaves a small face between the holes on each side. On
/// the inset walls the loops cross `√(49 − 25) = 4.90` off, past the seam at
/// 4.5, and both small faces are gone.
const OTHER_FACES: [OtherFaces; 4] = {
    const fn cross(hole: bool, r: f64, z: f64) -> Cross {
        Cross {
            r,
            through: hole,
            ..crossing(hole, z, 0.0)
        }
    }
    [
        ("parted", 4, 45.0, &[cross(true, 0.006, 0.0)], [0, 4, 0]),
        ("joined", 6, 30.0, &[cross(false, 0.0053, 0.0)], [1, 0, 0]),
        (
            "joined and parted",
            6,
            30.0,
            &[cross(false, 0.0053, -0.012), cross(true, 0.004, 0.012)],
            [0, 4, 0],
        ),
        (
            "used up",
            2,
            30.0,
            &[cross(true, 0.006, -0.005), cross(true, 0.006, 0.005)],
            [0, 0, 2],
        ),
    ]
};

/// Shells each of `kinds` by 1 mm, its run's ends open or not, and holds the
/// map to the counts.
fn shells_to_other_faces(kinds: &[OtherFaces], open: bool) {
    let (t, tol) = (0.001, Tol::witness());
    for &(label, arcs, seam, crosses, other) in kinds {
        let label = format!("{label}, open: {open}");
        let run = |half| Run {
            half,
            arcs,
            seam,
            crosses,
        };
        let build = |run: &Run, inset| {
            run.inset(inset, tol)
                .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"))
        };
        // Holes that overlap are not in the drawing's formula, so their
        // volume is read off the body drawn inset.
        let volume = |run: &Run, inset| {
            if other[2] == 0 {
                return run.volume(inset);
            }
            let fine = topo::test_support::pinned_resolution(tol);
            let read = topo::mass_properties(&build(run, inset), tol, fine);
            read.expect("it measures").enclosure.volume
        };
        let body = build(&run(REACH), 0.0);
        let ends: Vec<FaceKey> = if open {
            let on_an_end = |f: &FaceKey| {
                let plane = body.face_surface(*f).expect("it is live");
                matches!(plane, geom::Surface::Plane { frame, .. } if frame.axis().z.abs() > 0.5)
            };
            flat_ends(&body).into_iter().filter(on_an_end).collect()
        } else {
            Vec::new()
        };
        assert_eq!(ends.len(), if open { 2 } else { 0 }, "{label}");
        // An open end is no wall, so the cavity runs out to it.
        let cavity = run(if open { REACH + t } else { REACH });
        let want = volume(&run(REACH), 0.0) - volume(&cavity, t);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        let out = shells_as_said(&label, &body, (t, 5.0), &ends, (want, rel));
        let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
        assert_eq!(said.other_faces(&body), other, "{label}: {:?}", said.faces);
        let of_several = |o: &topo::FaceOrigin| o.faces().len() > 1;
        assert_eq!(
            said.faces.values().filter(|o| of_several(o)).count(),
            usize::from(label.starts_with("joined")),
            "{label}: {:?}",
            said.faces
        );
    }
}

/// **A wall whose inset has other faces shells, and says which**: which are
/// parted and which are one.
#[test]
fn a_wall_whose_inset_has_other_faces_shells() {
    shells_to_other_faces(&OTHER_FACES[..3], false);
}

/// **It shells with its ends open too.**
#[test]
fn an_open_run_whose_inset_has_other_faces_shells() {
    shells_to_other_faces(&OTHER_FACES[..3], true);
}

/// **A wall of which the inset uses faces up shells, and says which.** Two
/// holes side by side come to overlap, and the two small faces between them,
/// one on each side of the run, have no inset.
#[test]
fn a_wall_whose_inset_uses_faces_up_shells() {
    shells_to_other_faces(&OTHER_FACES[3..], false);
}

/// **It shells with its ends open too.**
#[test]
fn an_open_run_whose_inset_uses_faces_up_shells() {
    shells_to_other_faces(&OTHER_FACES[3..], true);
}

/// **What each face became is what the others are of, read from its side**, where
/// a wall that moves alone gives the run other faces: each of [`OTHER_FACES`]'
/// four kinds, its first branch narrowed or its hole widened, and between two holes
/// the run itself narrowed, until their walls meet over its seams.
///
/// The run's outline starts at one corner or another, which is one body under
/// other keys. In one of them the wall that is left has the key of a face that
/// is used up.
#[test]
fn a_wall_that_moves_alone_says_what_became_of_each_face() {
    let tol = Tol::witness();
    let mut under_its_key = 0;
    for &(label, arcs, seam, crosses, other) in &OTHER_FACES {
        for turn in 0..2_u32 {
            let turned = seam + 360.0 * f64::from(turn) / arcs as f64;
            let label = format!("{label}, from {turned} degrees");
            let run = Run {
                half: REACH,
                arcs,
                seam: turned,
                crosses,
            };
            let before = run
                .inset(0.0, tol)
                .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"));
            let mut body: Body<f64> = (*before).clone();
            let (wall, by) = match (crosses[0].hole, crosses.len()) {
                (true, 1) => (0.006, 0.0013),
                (true, _) => (BIG, -0.0036),
                (false, _) => (0.0053, -0.0006),
            };
            let out = wall_moved(&label, &mut body, wall, by);
            assert_eq!(
                topo::test_support::fates_stand(&before, &body, &out),
                Ok(()),
                "{label}"
            );
            let map = topo::test_support::SaidOrigins::of_move(&body, &out.moved);
            origins_stand(&label, (&before, &body), &map, (by, 6.0));
            let gone = |f: &FaceKey| out.moved.became(*f).is_empty();
            under_its_key += (before.faces().map(|(f, _)| f))
                .filter(|f| gone(f) && body.get_face(*f).is_some())
                .count();
            println!("{label}: {:?} for {other:?}", map.other_faces(&before));
        }
    }
    assert!(under_its_key > 0, "no key of a used-up face is used again");
}

/// **A corner that parts nothing is joined away on every part of a moved
/// wall.** Each arc of the run's two ends is split in the middle, and the run's
/// wall narrowed alone comes to have two of its faces parted by the hole. The
/// door ends with the join over what it wrote, which is all the parts of a face
/// and not the first of them.
#[test]
fn a_parted_walls_loose_corners_are_joined_on_every_part() {
    let tol = Tol::witness();
    let (label, arcs, seam, crosses, _) = OTHER_FACES[0];
    let run = Run {
        half: REACH,
        arcs,
        seam,
        crosses,
    };
    let before = run.inset(0.0, tol).expect("it builds");
    let mut body: Body<f64> = (*before).clone();
    let rims: Vec<topo::EdgeKey> = (body.edges().map(|(e, _)| e))
        .filter(|&e| {
            let sides = topo::edge_faces(&body, e).map(|f| body.face_surface(f).unwrap().clone());
            sides
                .iter()
                .any(|s| matches!(s, geom::Surface::Plane { .. }))
        })
        .collect();
    assert_eq!(rims.len(), 2 * arcs);
    for edge in rims {
        let (t0, t1) = body.edge(edge).unwrap().certified().unwrap().params();
        body.split_edge(edge, 0.5 * (t0 + t1), tol)
            .expect("it splits");
    }
    let out = wall_moved(label, &mut body, BIG, -0.0018);
    let parted = |f: FaceKey| out.moved.became(f).len() == 2;
    assert_eq!(before.faces().filter(|&(f, _)| parted(f)).count(), 2);
    assert_eq!(out.joins.len(), 2 * arcs, "each is joined away");
    let want = tee_volume(BIG - 0.0018, REACH, 0.006, 0.0, 0.0, 2.0);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    is_sound(label, &finished(label, body, tol), want, rel);
}

/// **Two holes that grow into each other are a cavity that crosses itself, and
/// say so**, where a cut of the run is lost with them too. The run is in seven
/// unlike arcs. Its holes are 9.38 mm apart along it and turned 20° from each
/// other, clear of each other at 3.95 and 3.88 mm; on the inset walls the two
/// are 9.83 across. The second body has a third hole beside them.
///
/// The last is a small face with its cuts covered ([`SmallFace`]), whose run keeps
/// its faces. Farther along, two holes of 2 mm cross each other's way 4.5 mm apart.
#[test]
fn holes_that_grow_into_each_other_beside_a_lost_cut_refuse() {
    let tol = Tol::witness();
    let at = [93.028, 203.873, 220.437, 251.419, 278.623, 344.418, 346.029];
    let run = run_with_corners(&at);
    let hole = |r, z, turn, spin, through| Cross {
        r,
        spin,
        through,
        ..crossing(true, z, turn)
    };
    let holes = [
        hole(0.00395, -0.013, 195.10, 144.4, true),
        hole(0.00388, -0.00362, 174.72, 152.8, true),
        hole(0.00497, 0.00823, 180.37, 22.1, false),
    ];
    for count in [2, 3] {
        let crossed = Run {
            half: REACH,
            arcs: at.len(),
            seam: 0.0,
            crosses: &holes[..count],
        };
        let body = crossed.crossed(run.clone(), 0.0, tol).expect("it builds");
        crosses_itself(&format!("{count} holes"), &body);
    }

    let small = SmallFace {
        across: 0.0017,
        far: vec![1.75, 2.0 * PI - 1.75],
        branch: 0.004,
        apart: 0.0012,
        holes: vec![(0.0026, 0.0046, 0.0), (0.0026, -0.0046, 0.0)],
    };
    let far = [(0.018, 45.0), (0.0225, 135.0)];
    let far = far.map(|(z, turn)| hole(0.002, z, turn, 0.0, true));
    let body = small.inset(0.0).expect("it builds");
    let body = small.run(&far).crossed(body, 0.0, tol).expect("it builds");
    crosses_itself("beside a small face", &body);
}

/// **An edge is the edge it was where a cut slides past the whole of it**, though
/// the face beside it is then the wall's next one. The run has two corners 7.6°
/// apart in a hole's mouth, and the hole's own cut meets the mouth past both of
/// them on the inset walls. The short edge between them was on one half of the
/// hole and is on the other.
#[test]
fn an_edge_that_a_cut_slides_past_is_the_edge_it_was() {
    let (t, tol) = (0.001, Tol::witness());
    let at = [10.0, 204.8, 212.4];
    let hole = Cross {
        spin: 44.0,
        through: true,
        ..crossing(true, 0.0, 0.0)
    };
    let run = Run {
        half: REACH,
        arcs: at.len(),
        seam: 0.0,
        crosses: &[hole],
    };
    let body = run
        .crossed(run_with_corners(&at), 0.0, tol)
        .expect("it builds");
    let want = run.volume(0.0) - run.volume(t);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let out = shells_as_said("a short edge", &body, (t, 5.0), &[], (want, rel));
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    let slid = said.edges.iter().filter(|(moved, origin)| {
        let topo::EdgeOrigin::Edge(was) = *origin else {
            return false;
        };
        let was = topo::edge_faces(&body, was);
        let beside = |f: &FaceKey| {
            let of = said.faces.get(f).map(topo::FaceOrigin::faces);
            of.is_some_and(|of| was.iter().any(|w| of.contains(w)))
        };
        !topo::edge_faces(&out.body, *moved).iter().all(beside)
    });
    assert!(slid.count() > 0, "no edge is beside another face");
}

/// The run of 10 mm with its corners at the angles `at`, in degrees.
fn run_with_corners(at: &[f64]) -> AtRestBody<f64> {
    length_with_corners(at, (-REACH, REACH))
}

/// The same between two heights.
fn length_with_corners(at: &[f64], (z0, z1): (f64, f64)) -> AtRestBody<f64> {
    let next = at[1..].iter().copied().chain([at[0] + 360.0]);
    let outline = at.iter().zip(next).map(|(a, b)| {
        let (sin, cos) = a.to_radians().sin_cos();
        let bulge = ((b - a).to_radians() / 4.0).tan();
        (Point2::new(BIG * cos, BIG * sin), bulge)
    });
    let tol = Tol::witness();
    let run = prism_at(outline.collect(), z0, z1 - z0, tol);
    finished("the run", run, tol)
}

/// `body` refuses to shell by 1 mm, since its cavity crosses itself.
fn crosses_itself(label: &str, body: &AtRestBody<f64>) {
    let got = topo::shell(body, 0.001, Tol::witness(), geom_core::WorkAllowance::ONE);
    assert!(
        matches!(got, Err(topo::ShellError::CavityCrosses { .. })),
        "{label}: {:?}",
        got.map(|_| "it shells")
    );
}

/// **A cut's line that comes out on ground that was covered.** Two branches of
/// 4 mm overlap, and their loops cross `√(16 − 8.41) = 2.75` mm off the run's
/// middle, past its seam at 1.5. Inset they cross at `√(9 − 8.41) = 0.77`, inside
/// the seam at 1.35, which so runs across the valley between them.
///
/// A hole that grows into the seam farther along it has the line laid again. The
/// valley is open to one side of the seam alone and goes with that face, as it
/// does where no cut comes off.
#[test]
fn a_cut_that_comes_out_on_covered_ground_parts_no_face() {
    let (t, tol) = (0.001, Tol::witness());
    let branch = |z| Cross {
        r: 0.004,
        ..crossing(false, z, 0.0)
    };
    let hole = Cross {
        r: 0.0026,
        off: 0.0044,
        through: true,
        ..crossing(true, 0.018, 0.0)
    };
    let run = Run {
        half: REACH,
        arcs: 2,
        seam: 0.15_f64.asin().to_degrees(),
        crosses: &[branch(-0.0029), branch(0.0029), hole],
    };
    let [body, drawn] = [0.0, t].map(|by| run.inset(by, tol).expect("it builds"));
    let want = volume(&body) - volume(&drawn);
    let label = "a valley open to one side";
    let out = topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: it shells, got {e:?}"));
    is_sound(label, &out.body, want, 1e-9 + 6e-3 * tol.eps() / want);
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    origins_stand(label, (&body, &out.body), &said, (t, 6.0));
    assert_eq!(
        said.other_faces(&body),
        [0, 0, 0],
        "{label}: {:?}",
        said.faces
    );
}

/// **A small face of a run**, between two seams `asin(across / 10 mm)` to
/// either side of a line along it and two branches of radius `branch` on that
/// line, whose loops are `apart` from its middle each. The run has seams at
/// the turns `far` too, and `holes` beside the face: the radius of each, how
/// far off that line it is, and how far along.
#[derive(Clone, Debug)]
struct SmallFace {
    across: f64,
    far: Vec<f64>,
    branch: f64,
    apart: f64,
    holes: Vec<(f64, f64, f64)>,
}

impl SmallFace {
    fn crosses(&self) -> Vec<Cross> {
        let branch = |z| Cross {
            r: self.branch,
            ..crossing(false, z, 0.0)
        };
        let hole = |&(r, off, z)| Cross {
            r,
            off,
            through: true,
            ..crossing(true, z, 0.0)
        };
        let out = self.branch + self.apart;
        [branch(-out), branch(out)]
            .into_iter()
            .chain(self.holes.iter().map(hole))
            .collect()
    }

    /// The body with every wall inset by `t`.
    fn inset(&self, t: f64) -> Result<AtRestBody<f64>, topo::BooleanError> {
        let (tol, r, half) = (Tol::witness(), BIG - t, REACH - t);
        let seam = (self.across / BIG).asin();
        let mut at = vec![-seam, seam];
        at.extend(&self.far);
        let next = at[1..].iter().copied().chain([2.0 * PI - seam]);
        let outline = at.iter().zip(next).map(|(a, b)| {
            let corner = Point2::new(r * a.cos(), r * a.sin());
            (corner, ((b - a) / 4.0).tan())
        });
        let run = prism_at(outline.collect(), -half, 2.0 * half, tol);
        self.run(&self.crosses())
            .crossed(finished("the run", run, tol), t, tol)
    }

    fn run<'a>(&self, crosses: &'a [Cross]) -> Run<'a> {
        Run {
            half: REACH,
            arcs: 2 + self.far.len(),
            seam: 0.0,
            crosses,
        }
    }

    fn volume(&self, t: f64) -> f64 {
        self.run(&self.crosses()).volume(t)
    }
}

/// **A small face that every cut of it is covered at shells, and is not lost
/// from the map.** The holes stand clear of its seams, and on the walls inset
/// by 1 mm they are over all that the seams had between the branches, which
/// draw back as far. The first three have a branch still on each seam, so each
/// seam goes on for the stretch that its branch left, as it does in the inset
/// drawing, and the faces are the drawing's:
///
/// - a hole beyond each seam, 0.3 mm clear of it: the face's middle is left
///   between them;
/// - the same with one far seam and not two, whose two sides stay two faces;
/// - one hole in the middle, which grows over all of the face. What is left
///   between the seams is on ground that the branches covered.
///
/// In the last the branches are off the seams too, and the face is one with
/// those beyond them. No cut beside it is one that it had.
#[test]
fn a_small_face_whose_cuts_are_covered_shells() {
    let t = 0.001;
    let far = vec![1.75, 2.0 * PI - 1.75];
    let beyond = vec![(0.0026, 0.0046, 0.0), (0.0026, -0.0046, 0.0)];
    let two = SmallFace {
        across: 0.0017,
        far: far.clone(),
        branch: 0.004,
        apart: 0.0012,
        holes: beyond,
    };
    let covered = SmallFace {
        across: 0.0012,
        holes: vec![(0.001, 0.0, 0.0)],
        ..two.clone()
    };
    let narrow = SmallFace {
        across: 0.0015,
        branch: 0.0019,
        apart: 0.00045,
        holes: vec![(0.0026, 0.00455, 0.0), (0.0026, -0.00455, 0.0)],
        ..two.clone()
    };
    let one = SmallFace {
        far: vec![PI],
        ..two.clone()
    };
    for (label, face, other) in [
        ("a hole beyond each seam", two, [0, 0, 0]),
        ("and one far seam", one, [0, 0, 0]),
        ("a hole over all of it", covered, [0, 2, 0]),
        ("the branches off the seams", narrow, [1, 0, 0]),
    ] {
        let built = |t| {
            face.inset(t)
                .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"))
        };
        let (body, drawn) = (built(0.0), built(t));
        let want = face.volume(0.0) - face.volume(t);
        let rel = 1e-9 + 6e-3 * Tol::witness().eps() / want;
        let out = shells_as_said(label, &body, (t, 5.0), &[], (want, rel));
        let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
        assert_eq!(said.other_faces(&body), other, "{label}: {:?}", said.faces);
        assert_eq!(said.faces.len(), drawn.faces().count(), "{label}");
    }
}

/// **A shell's map is so wherever a hole stands beside a small face**
/// ([`SmallFace`]): the face, its branches, one hole or two at random near its
/// ends and its seams, and a thickness. Each part of the cavity is held to the
/// faces that it lies over, and the volume to the drawing's.
///
/// A draw may refuse for the reasons that
/// [`a_shell_does_not_depend_on_where_the_seams_are`] gives, and where what is
/// left of a face is not read.
#[test]
fn a_hole_beside_a_small_face_leaves_the_map_so() {
    let mut rng = test_utils::fuzz::start("shell_pipe_tee_small_face");
    let wanted = test_utils::fuzz::scaled(4);
    let tol = Tol::witness();
    let (mut refused, mut asked) = (Vec::new(), 0);
    while asked < wanted {
        let t = rng.range(0.0006, 0.0013);
        let across = rng.range(0.0008, 0.0025);
        let holes = (0..1 + rng.below(2)).map(|k| {
            let side = if k == 0 { 1.0 } else { -1.0 };
            let r = rng.range(0.0008, 0.003);
            (
                r,
                side * rng.range(0.0, across + r + 0.0006),
                rng.range(-0.001, 0.001),
            )
        });
        let holes: Vec<_> = holes.collect();
        let face = SmallFace {
            across,
            far: vec![1.75, 2.0 * PI - 1.75],
            branch: rng.range(across + 0.0002, 0.0045),
            apart: rng.range(0.0003, 0.0018),
            holes,
        };
        // What crosses the run is apart, on both walls, by a tenth of a
        // millimetre, and the holes are inside it.
        let crosses = face.crosses();
        let clear = crosses.iter().enumerate().all(|(k, a)| {
            crosses[..k].iter().all(|b| {
                let grow = |c: &Cross| if c.hole { t } else { -t };
                let reach = a.r + b.r + (grow(a) + grow(b)).max(0.0);
                (a.z - b.z).hypot(a.off - b.off) > reach + 1e-4
            }) && a.off.abs() + a.r + t < BIG - t - 1e-3
        });
        if !clear || face.branch < t + 2e-4 {
            continue;
        }
        asked += 1;
        let label = format!("{t} thick, {face:?}, {}", test_utils::fuzz::replay());
        let body = match face.inset(0.0) {
            Ok(body) => body,
            Err(e) => {
                refused.push(format!("{label}: it does not build: {e:?}"));
                continue;
            }
        };
        match topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE) {
            Ok(out) => {
                let want = face.volume(0.0) - face.volume(t);
                is_sound(&label, &out.body, want, 1e-9 + 6e-3 * tol.eps() / want);
                let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
                origins_stand(&label, (&body, &out.body), &said, (t, 6.0));
            }
            Err(e) => {
                use topo::{CutTrouble, ReplaceFaceError as R};
                let topo::ShellError::Face { error, .. } = &e else {
                    panic!("{label}: it shells, got {e:?}")
                };
                match &**error {
                    R::Escalated { .. }
                    | R::CutNotLaid {
                        why: CutTrouble::Touches | CutTrouble::TooNear | CutTrouble::WhichFace,
                        ..
                    } => refused.push(format!("{label}: {e}")),
                    _ => panic!("{label}: it shells, got {e:?}"),
                }
            }
        }
    }
    for why in &refused {
        println!("{why}");
    }
    assert!(
        refused.len() < wanted || tol.eps() > 1e-7,
        "none of {wanted} shells: {refused:#?}"
    );
}

/// **A cone of which the inset uses a face up shells, and says which**,
/// whichever way it leans. The last of [`OTHER_FACES`] on a run whose wall is
/// a cone with one seam, so on one side alone is there a small face between
/// the holes.
#[test]
fn a_cone_whose_inset_uses_a_face_up_shells() {
    let (t, tol) = (0.001, Tol::witness());
    let still = Vec3::new(0.0, 0.0, 0.0);
    let run = Run {
        half: REACH,
        arcs: 1,
        seam: 30.0,
        crosses: OTHER_FACES[3].3,
    };
    for slope in [-0.1, 0.25] {
        let label = format!("a cone of slope {slope}");
        let of = |inset| {
            let about_y = frustum((BIG, slope, REACH), inset);
            let up = placed(&about_y, Vec3::unit_x(), FRAC_PI_2, still);
            let cone = placed(&up, Vec3::unit_z(), run.seam.to_radians(), still);
            run.crossed(cone, inset, tol)
                .unwrap_or_else(|e| panic!("{label}: it builds, got {e:?}"))
        };
        let body = of(0.0);
        let want = volume(&body) - volume(&of(t));
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        let out = shells_as_said(&label, &body, (t, 6.0), &[], (want, rel));
        let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
        assert_eq!(
            said.other_faces(&body),
            [0, 0, 1],
            "{label}: {:?}",
            said.faces
        );
    }
}

/// **A cut comes off only where what it meets on its wall changes.** The
/// run's seam passes well through a branch on its one side; on the other, the
/// surface of a second branch, carried on to where that branch is not, comes
/// off the seam's line. No cell of the cavity is new, and each is said to be
/// the one it was.
#[test]
fn a_cut_whose_line_a_far_wall_leaves_stays() {
    let far = 180.0 + 0.5 * ((5.0_f64 / 9.0).asin() + 0.6_f64.asin()).to_degrees();
    let crosses = [crossing(false, -0.013, 0.0), crossing(false, 0.013, far)];
    let run = Run {
        half: REACH,
        arcs: 1,
        seam: 0.0,
        crosses: &crosses,
    };
    let (body, out) = run_shells(&run, "a far wall", 0.001);
    let said = topo::test_support::SaidOrigins::of_shell(&out.naming);
    assert_eq!(
        said.plain(),
        (body.edges().count(), body.vertices().count()),
        "{:?}",
        out.naming.inner_edges
    );
}

/// **Two equal holes one above the other shell**: a cut enters both at one
/// place along each, and which of the two is first is not asked.
#[test]
fn a_run_with_two_equal_holes_shells() {
    let hole = |z, spin| Cross {
        through: true,
        spin,
        ..crossing(true, z, 0.0)
    };
    let run = Run {
        half: REACH,
        arcs: 2,
        seam: 40.1,
        crosses: &[hole(-0.012, 0.0), hole(0.012, 0.0)],
    };
    run_shells(&run, "two equal holes", 0.001);
}

/// **A cross whose seams pass on one side alone keeps each corner on its
/// side**, shelled, and with its branch moved by itself. The seams of the two
/// rods meet the loops at both ends of the branch, and each corner is the one
/// that stood at its end.
#[test]
fn a_crosss_corners_are_told_apart_by_their_side() {
    let tol = Tol::witness();
    let branch = |inset: f64| Cross {
        r: 0.005978 - inset,
        off: -0.0007746,
        spin: 167.078,
        through: true,
        ..crossing(false, 0.0, 0.0)
    };
    let cross = [branch(0.0)];
    let run = |crosses| Run {
        half: REACH,
        arcs: 2,
        seam: 2.347,
        crosses,
    };
    run_shells(&run(&cross), "a cross", 0.0009746);
    for by in [0.001, -0.001] {
        let label = format!("its branch moved by {by}");
        let before = run(&cross).inset(0.0, Tol::witness()).unwrap();
        let mut body: Body<f64> = (*before).clone();
        let moved = wall_moved(&label, &mut body, 0.005978, by).moved;
        let said = topo::test_support::SaidOrigins::of_move(&body, &moved);
        origins_stand(&label, (&before, &body), &said, (by, 5.0));
        // The branch's ends stay where they are.
        let grown = Run {
            crosses: &[branch(-by)],
            ..run(&cross)
        };
        let want = grown.volume(0.0);
        let rel = 1e-9 + 6e-3 * tol.eps() / want;
        is_sound(&label, &finished(&label, body, tol), want, rel);
    }
}

/// **A hole in a pipe that the inset's cut passes keeps the cross's names.**
/// The branch carries a hole of its own near one end, so its wall is in more
/// parts than its loops say.
#[test]
fn a_cross_with_a_hole_in_its_branch_shells_as_said() {
    let (t, tol) = (0.0005, Tol::witness());
    let still = Vec3::new(0.0, 0.0, 0.0);
    let of = |inset: f64| {
        let run = rod_of_arcs(
            BIG - inset,
            (inset - REACH, REACH - inset),
            2,
            50.0,
            Tol::witness(),
        );
        let arm = 0.040 - inset;
        let arm = rod_of_arcs(0.006 - inset, (-arm, arm), 2, 200.0, Tol::witness());
        let arm = placed(&arm, Vec3::unit_y(), FRAC_PI_2, still);
        let drill = rod_of_arcs(
            0.0025 + inset,
            (0.001 - inset, 0.010),
            2,
            100.0,
            Tol::witness(),
        );
        let drill = placed(&drill, Vec3::unit_z(), 0.0, Vec3::new(0.025, -0.0006, 0.0));
        let cross = united(&finished("the run", run, tol), &arm);
        match topo::subtract(&cross, &drill, tol) {
            Ok(BooleanResult::Body(made)) => made.body,
            other => panic!("the hole cuts: {other:?}"),
        }
    };
    let body = of(0.0);
    let want = volume(&body) - volume(&of(t));
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    shells_as_said("a cross with a hole", &body, (t, 6.0), &[], (want, rel));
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

/// `drilled` shelled by `t`, against the wall's closed volume.
fn a_slanted_hole_shells(drilled: SlantedHole, t: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let want = drilled.volume(0.0) - drilled.volume(t);
    let rel = 1e-9 + 6e-3 * tol.eps() / want;
    let label = format!("{drilled:?}, by {t}");
    // At a slant a corner runs along its wall by more the shallower it is.
    let lean = 5.0 / drilled.degrees.to_radians().sin();
    shells_as_said(&label, &drilled.body(tol), (t, lean), &[], (want, rel)).body
}

/// `drilled`, whose corners keep their order by `t`, shelled by it, **with no
/// cut taken off**. The offset takes a cut off where the move refuses on it, and
/// a cut that comes off for a false refusal hides it: the body shells all the
/// same. So every wall is moved in as the shell moves it, and each cell must
/// keep its key.
fn a_slanted_hole_shells_with_its_cuts_on(drilled: SlantedHole, t: f64) -> AtRestBody<f64> {
    assert!(
        drilled.corners_keep_their_order(t),
        "no corner passes another"
    );
    let shell = a_slanted_hole_shells(drilled, t);
    let tol = Tol::witness();
    let mut body: Body<f64> = drilled.body(tol).into_body();
    let mut charts: Vec<(topo::SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (key, face) in body.faces() {
        match charts.iter_mut().find(|(s, _)| *s == face.surface) {
            Some((_, chart)) => chart.faces.push(key),
            None => {
                let (faces, distance) = (vec![key], face.sense.signed(-t));
                charts.push((face.surface, topo::ChartMove { faces, distance }));
            }
        }
    }
    let moves: Vec<_> = charts.into_iter().map(|(_, chart)| chart).collect();
    let band = geom_core::Band::linear(tol).unwrap();
    let one = geom_core::WorkAllowance::ONE;
    match topo::offset_surfaces_together(&mut body, &moves, band, tol, one) {
        Ok(out) => assert!(out.moved.is_identity(), "{drilled:?}: a cut came off"),
        Err(e) => panic!("{drilled:?}: its walls move in, got {e:?}"),
    }
    shell
}

/// **A hole at a shallow slant shells**: its loop on the run is long and
/// thin, and the corners at its tips slide farther than the ball the
/// section is first read over, which is sized at the edge's middle.
#[test]
fn a_hole_whose_tips_outrun_the_edges_middle_shells() {
    a_slanted_hole_shells_with_its_cuts_on(SlantedHole::crossing(25.0, 0.003, (0.0, 0.0)), 0.0005);
}

/// **A corner past the middle of the widened hole keeps its own side**: the
/// run's seam enters and leaves the hole of 4 mm, and the old corner on
/// the hole of 1.5 mm stands nearer the other crossing.
#[test]
fn a_corner_nearer_the_holes_far_side_keeps_its_own() {
    a_slanted_hole_shells_with_its_cuts_on(SlantedHole::crossing(45.0, 0.0015, (0.0, 0.0)), 0.0025);
}

/// **A loop's corner that slides past its old end's side of the loop is
/// named on its own turn.** The old end stands between the widened loop's
/// two sides, and its foot is on either.
#[test]
fn a_thin_hole_widened_at_a_slant_shells() {
    a_slanted_hole_shells_with_its_cuts_on(SlantedHole::crossing(25.0, 0.0015, (0.0, 0.0)), 0.0025);
}

/// **A loop's arc whose tip leaves its reading is read over a wider one.**
/// The hole's two corners stand inside the ball that the section is first
/// read over, and the loop's long tip between them outside it.
#[test]
fn a_loop_whose_tip_stands_past_its_corners_shells() {
    let drilled = SlantedHole::crossing(18.0, 0.0015, (2.002, 1.015));
    a_slanted_hole_shells_with_its_cuts_on(drilled, 0.0025);
}

/// **A loop's arcs are told by the order of its corners**, with three seams
/// on each wall: where the walls face along the moved loop does not tell
/// which of its arcs an old one became. Told by that alone, a cut comes
/// off, and the body still shells.
#[test]
fn a_loop_of_many_corners_is_told_by_their_order() {
    let drilled = SlantedHole {
        degrees: 38.2,
        hole: 0.001,
        off: -0.001,
        seams: (3, 3),
        spins: (PI + 0.67, PI + 0.009),
    };
    a_slanted_hole_shells_with_its_cuts_on(drilled, 0.0025);
}

/// **An arc at a loop's tip keeps its loop**: its nearest place on the
/// moved loop is on the flank, which runs across it, and on the loop at the
/// rod's far side there is one that runs with it.
#[test]
fn an_arc_at_a_loops_tip_keeps_its_loop() {
    let drilled = SlantedHole::crossing(48.65, 0.002, (-1.05, -3.07));
    a_slanted_hole_shells_with_its_cuts_on(drilled, 0.0025);
}

/// **A loop far longer than its edges is followed whole**: a ball about an
/// edge, even one that holds every point of it, cuts this one open. Red where
/// the section is read near the edge.
#[test]
fn a_loop_longer_than_a_ball_about_its_edge_shells() {
    let drilled = SlantedHole {
        degrees: 16.936,
        hole: 0.002_352_3,
        off: 0.0,
        seams: (1, 2),
        spins: (4.4729, 0.3251),
    };
    a_slanted_hole_shells_with_its_cuts_on(drilled, 0.000_158_8);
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
    a_slanted_hole_shells_with_its_cuts_on(drilled, 0.000_980_4);
}

/// **A loop a hundred times as long as its hole is wide is followed whole**:
/// a hole at 1°, 1.2 m long through a rod of 10 mm. Each of the cavity's two
/// loops runs once about the hole's axis and never turns back.
#[test]
fn a_hole_at_a_degree_shells() {
    let drilled = SlantedHole {
        degrees: 1.0,
        hole: 0.0009,
        off: 0.0051,
        seams: (2, 2),
        spins: (5.13, 0.02),
    };
    let (inset, tol) = (0.0003, Tol::witness());
    if tol.eps() > 5e-8 {
        return test_utils::vacuity::stood_down(
            "a_hole_at_a_degree_shells",
            "the cut that makes the body is not decided at a coarse ε, since its march of the \
             same loop steps by less than the band",
        );
    }
    let out = a_slanted_hole_shells_with_its_cuts_on(drilled, inset);
    loops_wind_once(&drilled, inset, &out);
}

/// **A disc with a round pin or groove along its rim**, the two axes a little
/// out of parallel: the disc of radius 1 cm and half the `height`, and the pin
/// of radius `pin` leaned by `lean` about y, its axis through `at`. Each wall
/// has `seams`, the first at `spins`.
struct RimPin {
    height: f64,
    pin: f64,
    at: (f64, f64),
    lean: f64,
    groove: bool,
    seams: (usize, usize),
    spins: (f64, f64),
}

impl RimPin {
    /// The body with every wall moved in by `t`, for the row `asked`. `None` at
    /// a tolerance far from the default one where its Boolean is not decided.
    fn moved(&self, t: f64, asked: &str) -> Option<AtRestBody<f64>> {
        let half = self.height / 2.0;
        let still = Vec3::new(0.0, 0.0, 0.0);
        let round = |radius, half: f64, seams, spin| {
            let rod = rod_of_arcs(radius, (-half, half), seams, 0.0, Tol::witness());
            placed(&rod, Vec3::unit_z(), spin, still)
        };
        let disc = round(BIG - t, half - t, self.seams.0, self.spins.0);
        let grown = if self.groove { t } else { -t };
        let pin = round(
            self.pin + grown,
            half + 0.008 + grown,
            self.seams.1,
            self.spins.1,
        );
        let at = Vec3::new(self.at.0, self.at.1, 0.0);
        let pin = placed(&pin, Vec3::unit_y(), self.lean, at);
        let made = if self.groove {
            topo::subtract(&disc, &pin, Tol::witness())
        } else {
            topo::union(&disc, &pin, Tol::witness())
        };
        match made {
            Ok(BooleanResult::Body(made)) => Some(made.body),
            Err(e) if !(1e-10..=1e-8).contains(&Tol::witness().eps()) => {
                test_utils::vacuity::stood_down(asked, &format!("its Boolean refuses: {e:?}"));
                None
            }
            other => panic!("the disc and its pin: {other:?}"),
        }
    }
}

/// **Two walls a little out of parallel shell**, whose loop is hundreds of
/// times as long as the disc that keeps only its side. Followed whole, the
/// first one's loop ends undecided far out, so it is red where the section is
/// read only whole. In the second, the part of a loop near one edge does not
/// hold that edge's end.
#[test]
fn a_pin_along_a_discs_rim_shells() {
    let groove = RimPin {
        height: 0.005_311_851,
        pin: 0.002_219_016_6,
        at: (0.009_625_425_9, -0.003_264_611_2),
        lean: 4.689_750_99e-5,
        groove: true,
        seams: (2, 3),
        spins: (1.052_075_47, 2.917_798_05),
    };
    let pin = RimPin {
        height: 0.019_965_106_3,
        pin: 0.001_123_777_15,
        at: (0.009_541_899_2, -0.001_544_495_1),
        lean: 0.001_863_989_06,
        groove: false,
        seams: (1, 1),
        spins: (3.674_308_95, 4.784_470_53),
    };
    for (label, body, t) in [("a groove", groove, 0.000_489), ("a pin", pin, 0.000_123)] {
        let row = "a_pin_along_a_discs_rim_shells";
        let (Some(whole), Some(inset)) = (body.moved(0.0, row), body.moved(t, row)) else {
            continue;
        };
        let want = volume(&whole) - volume(&inset);
        shells(label, &whole, t, &[], want, 1e-8);
    }
}

/// **A slanted hole in a frustum shells, whose corner has no place on the part of
/// the loop near its edges**: 2.9 mm off the axis of a wall that narrows by 3.5°,
/// at 16° and at 21°. Red where a move that refuses on such a part is not made
/// again with the whole loop.
#[test]
fn a_corner_off_the_part_of_the_loop_near_its_edges_shells() {
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let holes = [
        (
            15.621_f64,
            0.061_24,
            0.001_028_2,
            0.002_900_8,
            1,
            (5.3045, 5.2361),
            0.000_956_5,
        ),
        (
            21.413,
            0.053_28,
            0.002_038_8,
            -0.002_155_7,
            2,
            (2.0262, 4.0009),
            0.000_955_2,
        ),
    ];
    for (degrees, slope, radius, off, seams, (own, runs), t) in holes {
        let label = format!("a hole at {degrees}° in a frustum");
        let slant = degrees.to_radians();
        let half = 0.016 / slant.tan() + 0.014 / slant.sin() + 0.006;
        let moved = |t: f64| {
            let wall = frustum((BIG, slope, half), t);
            let wall = placed(&wall, Vec3::unit_x(), -core::f64::consts::FRAC_PI_2, still);
            let wall = placed(&wall, Vec3::unit_z(), runs, still);
            let hole = rod_of_arcs(radius + t, (-0.2, 0.2), seams, 0.0, tol);
            let hole = placed(&hole, Vec3::unit_z(), own, still);
            let hole = placed(&hole, Vec3::unit_y(), slant, Vec3::new(0.0, off, 0.0));
            match topo::subtract(&wall, &hole, tol) {
                Ok(BooleanResult::Body(made)) => made.body,
                other => panic!("{label}: {other:?}"),
            }
        };
        let whole = moved(0.0);
        let want = volume(&whole) - volume(&moved(t));
        shells(&label, &whole, t, &[], want, 1e-8);
    }
}

/// **A corner that passes another on a loop read in part is said to have**, and
/// not the loop to be cut: a pin through a disc's rim, one of whose seams
/// crosses the disc's wall between its flat faces, and no longer does on the
/// walls moved in.
#[test]
fn a_seam_that_leaves_a_discs_wall_is_named() {
    let pin = RimPin {
        height: 0.005_248_488_2,
        pin: 0.001_807_038_74,
        at: (0.009_036_530_1, 0.003_060_156_2),
        lean: 0.001_276_115_6,
        groove: false,
        seams: (3, 3),
        spins: (0.506_316_78, 1.730_282_99),
    };
    let Some(body) = pin.moved(0.0, "a_seam_that_leaves_a_discs_wall_is_named") else {
        return;
    };
    let error = face_refusal("a pin", &body, 0.000_514);
    let passed = matches!(
        error,
        topo::ReplaceFaceError::MovedCornersPass {
            cause: topo::PassCause::Seam,
            ..
        }
    );
    assert!(passed, "{error:?}");
}

/// The two loops where the walls of the cavity of `drilled`, inset by `t`,
/// meet in the shell `body`: each runs once about the hole's axis and never
/// turns back, so neither crosses itself.
fn loops_wind_once(drilled: &SlantedHole, t: f64, body: &Body<f64>) {
    let slant = drilled.degrees.to_radians();
    let axis = Vec3::new(slant.sin(), 0.0, slant.cos());
    let side = Vec3::unit_y();
    let up = axis.cross(side);
    let foot = Point3::new(0.0, drilled.off, 0.0);
    // A loop's edges are fits, within ε of both walls.
    let on = |got: f64, want: f64| (got - want).abs() <= 1e-9 + 10.0 * Tol::witness().eps();
    let mut turned = [0.0_f64; 2];
    for (key, _) in body.edges() {
        let curve = body.edge(key).unwrap().certified().unwrap();
        let (t0, t1) = curve.params();
        let points: Vec<Vec3<f64>> = (0..=256)
            .map(|i| curve.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 256.0) - foot)
            .collect();
        let of_both = points.iter().all(|&p| {
            let run = p + (foot - Point3::origin());
            on(p.reject_from(axis).norm(), drilled.hole + t)
                && on(run.reject_from(Vec3::unit_z()).norm(), BIG - t)
        });
        if !of_both {
            continue;
        }
        let about = |p: Vec3<f64>| (p.dot(side), p.dot(up));
        let steps: Vec<f64> = points
            .windows(2)
            .map(|w| {
                let ((a, b), (c, d)) = (about(w[0]), about(w[1]));
                (a * d - b * c).atan2(a * c + b * d)
            })
            .collect();
        assert!(
            steps.iter().all(|s| *s > 0.0) || steps.iter().all(|s| *s < 0.0),
            "{key:?} turns back"
        );
        let end = usize::from(points[128].dot(axis) > 0.0);
        turned[end] += steps.iter().sum::<f64>().abs();
    }
    for turn in turned {
        assert!((turn - 2.0 * PI).abs() < 1e-6, "{turned:?}");
    }
}

/// The refusal of `body`'s shell by `t`, on a face.
fn face_refusal(label: &str, body: &AtRestBody<f64>, t: f64) -> topo::ReplaceFaceError<f64> {
    match topo::shell(body, t, Tol::witness(), geom_core::WorkAllowance::ONE).map(|_| ()) {
        Err(topo::ShellError::Face { error, .. }) => *error,
        got => panic!("{label}: a face of it refuses: {got:?}"),
    }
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
/// wall by 0.03 mm and not the inset one, and the two faces share no edge. This row
/// holds the defect. What closes it is the cavity gate at `f64`
/// (`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`),
/// and it refuses `CavityCrosses` from then on.
#[test]
fn a_floor_through_the_cavitys_far_wall_shells_silently() {
    let (t, tol) = (0.004, Tol::witness());
    let drilled = |inset: f64| {
        let still = Vec3::new(0.0, 0.0, 0.0);
        let run = rod_z(0.02 - inset, (-0.1 + inset, 0.1 - inset));
        let run = placed(&run, Vec3::unit_z(), 3.2346, still);
        let aside = Vec3::new(0.0, 0.008_771, 0.0);
        let to = (-0.2, 0.004_271 + inset);
        let hole = rod_x(0.003_127 + inset, to, 0.7562, aside);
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

/// **A mouth that the walls swallow takes no other mouth's place.** A bar of
/// 2 mm crosses a ring whose hole is 1.2 mm wide: deep through one side of its
/// tube, and only 1 mm into the other's top, where its loop is a mouth of its
/// own. Both walls are the same two at each mouth, and the mouths stand a few
/// millimetres apart. Inset by over half a millimetre the shallow mouth is
/// gone and the deep ones stay, and the shell refuses at a corner of the mouth
/// that went: the bar's seam meets the moved ring nowhere near it.
#[test]
fn a_mouth_that_the_walls_swallow_refuses() {
    let tol = Tol::witness();
    let still = Vec3::new(0.0, 0.0, 0.0);
    let (spine, tube, thin, bite) = (0.0056, 0.005, 0.002, 0.001);
    let turn = [(spine - tube, 1.0), (spine + tube, 1.0)].map(|(x, b)| (Point2::new(x, 0.0), b));
    let ring = revolved_about_y(turn.to_vec(), sweep::Revolution::Full, tol);
    // The bar's axis passes through the far side's middle, and `high` over
    // this side's.
    let high = tube + thin - bite;
    let lean = (high / (2.0 * spine)).asin();
    let up = Vec3::new(0.0, 0.5 * high / lean.cos(), 0.0);
    let bar = rod_x(thin, (-REACH, REACH), 0.0, still);
    let bar = placed(&bar, Vec3::unit_z(), lean, up);
    let body = united(&finished("the ring", ring, tol), &bar);
    let shell = |t| topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE).map(|_| ());
    assert!(shell(0.0001).is_ok(), "the mouth is there");
    for t in [0.00055, 0.0009, 0.0016] {
        let got = shell(t);
        let at_a_corner = matches!(
            &got,
            Err(topo::ShellError::Face { error, .. })
                if matches!(
                    **error,
                    topo::ReplaceFaceError::CornerSection {
                        verdict: topo::CornerVerdict::NoRoot,
                        ..
                    }
                )
        );
        assert!(at_a_corner, "{t}: {got:?}");
    }
}

/// **Two seams that pass each other on a slanted loop shell.** The hole's
/// seam at 0.6 rad meets the loop at `y = 1.5·sin 0.6 = 0.85` mm and the
/// run's at `10·sin 0.1 = 1.00`; on the walls moved by 0.5 mm they are at
/// 1.13 and 0.95, and by 2.5 mm at 2.26 and 0.75.
#[test]
fn two_seams_that_pass_on_a_slanted_loop_shell() {
    for (degrees, inset) in [(25.0, 0.0005), (60.0, 0.0025)] {
        let drilled = SlantedHole::crossing(degrees, 0.0015, (0.6, 0.1));
        assert!(
            !drilled.corners_keep_their_order(inset),
            "{degrees}° by {inset}: two pass"
        );
        a_slanted_hole_shells(drilled, inset);
    }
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
        let label = format!("off the loop, {how}");
        let out = shells_as_said(&label, &body, (t, 5.0), open, (want, rel));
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
        let said = topo::test_support::SaidOrigins::of_move(&body, &moved);
        origins_stand(label, (&before, &body), &said, (by, 5.0));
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

/// `body` with the first of its walls of radius `from` offset by `by`.
fn wall_moved(label: &str, body: &mut Body<f64>, from: f64, by: f64) -> topo::OffsetOutcome {
    let surface = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let worn = |k: &FaceKey| {
        matches!(body.face_surface(*k), Ok(geom::Surface::Cylinder { radius, .. })
            if (radius.get() - from).abs() < 1e-9)
    };
    let mut faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).filter(worn).collect();
    assert!(!faces.is_empty(), "{label}: a wall of radius {from}");
    let first = surface(body, faces[0]);
    faces.retain(|&f| surface(body, f) == first);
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
/// and lies near its rim, and is inside it. Every seam meets what it met, so
/// none comes off and every cell keeps its key.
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
    let out = wall_moved(tee.label, &mut body, 0.006, 0.001);
    assert!(out.moved.is_identity(), "no cut came off");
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
    let out =
        crate::common::shell_flat(body, t, open, Tol::witness(), geom_core::WorkAllowance::ONE)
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
