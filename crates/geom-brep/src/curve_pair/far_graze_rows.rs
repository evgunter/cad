//! **A far-centred conic's graze is read to the belly's own digits**
//! ([`geom::Conic::belly_along`]): an ellipse of semi-axes of the order
//! `far`, centred `far` from the point of it a plane or a line grazes,
//! the graze at any angle round the turn and the ellipse held at its
//! centre or on its arc. Every row judges its readings exactly on the
//! stored data ([`geom_core::test_support::stored_belly`]), never through
//! the code's own terms.

#![allow(clippy::unwrap_used, clippy::panic)]

use core::f64::consts::TAU;

use geom::Curve3;
use geom_core::test_support::stored_belly;
use geom_core::{Band, Point3, StoredHarmonic, Vec3};

use super::pose::PoseRefusal;
use super::{MeetFault, Pose, Span, pose};
use crate::roots::Unsettled;

/// The band the rows read at: ε 1e-12.
pub(crate) fn band() -> Band {
    Band::linear_at(geom_core::Tol::witness(), 1e-12).unwrap()
}

/// **One graze**: an ellipse of semi-axes `far` and `far/3` in any
/// orientation, its point `crest` at the angle `θ*` round the turn lying
/// in the box, and its centre `far` off; `outward` the in-plane unit
/// normal there and `along` the unit tangent. Held at its centre, or on
/// its arc (`Ellipse::anchored`, its seam then turned under the anchor so
/// the anchor sits at any of the four vertices' phases: no public door
/// anchors one at a general phase), `stored` the placement it stores.
pub(crate) struct Graze {
    pub(crate) conic: Curve3<f64>,
    pub(crate) stored: StoredHarmonic<f64>,
    pub(crate) crest: Point3<f64>,
    pub(crate) outward: Vec3<f64>,
    pub(crate) along: Vec3<f64>,
    pub(crate) axis: Vec3<f64>,
}

pub(crate) fn graze(rng: &mut test_utils::fuzz::Rng, far: f64, arc_held: bool) -> Graze {
    graze_drawn(&mut |lo, hi| rng.range(lo, hi), far, arc_held)
}

/// [`graze`] on the draws `draw` gives, each in `[lo, hi)`: the rng's,
/// or a recorded pose's replayed.
fn graze_drawn(draw: &mut impl FnMut(f64, f64) -> f64, far: f64, arc_held: bool) -> Graze {
    let unit = |draw: &mut dyn FnMut(f64, f64) -> f64| {
        Vec3::new(draw(-1.0, 1.0), draw(-1.0, 1.0), draw(-1.0, 1.0)).normalize()
    };
    let axis = unit(draw);
    let u = unit(draw).cross(axis).normalize();
    let v = axis.cross(u);
    let (a, b) = (far, far / 3.0);
    let theta = draw(0.0, TAU);
    let crest = Point3::new(
        draw(-500.0, 500.0),
        draw(-500.0, 500.0),
        draw(-500.0, 500.0),
    );
    let centre = crest - (u * (a * theta.cos()) + v * (b * theta.sin()));
    let outward = (u * (b * theta.cos()) + v * (a * theta.sin())).normalize();
    let conic = Curve3::Ellipse(if arc_held {
        // Anchored at its seam vertex, then the seam turned a random
        // quarter or half turn under the anchor, so the anchor's phase is
        // any of the four vertices'.
        let turn = draw(0.0, TAU);
        geom::Ellipse::anchored(
            centre + u * a,
            axis,
            u,
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        )
        .seamed_toward(turn.cos(), turn.sin())
    } else {
        geom::Ellipse::new(
            geom::Frame::new(centre, axis, u),
            geom_core::Size::fixture(a),
            geom_core::Size::fixture(b),
        )
    });
    Graze {
        stored: stored_placement(&conic),
        conic,
        crest,
        outward,
        along: axis.cross(outward),
        axis,
    }
}

/// **The placement `conic` stores**, read through its datum walk
/// ([`Curve3::data`]): the stored point (centre or anchor), axis, seam,
/// semi-axes, and an anchor's phase.
fn stored_placement(conic: &Curve3<f64>) -> StoredHarmonic<f64> {
    use geom::{CurveDatum as D, DatumValue as V};
    let point = |d| match conic.data().named(d) {
        Some(V::Point(p)) => Some([p.x, p.y, p.z]),
        Some(V::Direction(v)) => Some([v.x, v.y, v.z]),
        _ => None,
    };
    let scalar = |d| match conic.data().named(d) {
        Some(V::Scalar(x) | V::Held(x)) => x,
        other => panic!("{d:?} is no scalar: {other:?}"),
    };
    let (at, phase) = match (point(D::Center), point(D::Anchor), point(D::Phase)) {
        (Some(c), None, None) => (c, (0.0, 0.0)),
        (None, Some(x), Some(p)) => (x, (p[0], p[1])),
        other => panic!("no stored point: {other:?}"),
    };
    StoredHarmonic {
        at,
        axis: point(D::Axis).unwrap(),
        u_ref: point(D::URef).unwrap(),
        semi: (scalar(D::SemiU), scalar(D::SemiV)),
        phase,
    }
}

/// **A definite reading judged** against the exact belly of `stored`
/// across the plane through `o` with normal `n`: `(wrong, beyond)`,
/// wrong where it is definite on a belly the band does not decide
/// (within `Kε`, less the reading's own rounding at the threshold) or
/// against the exact sign, and beyond where it is against the sign past
/// `Kε`.
pub(crate) fn judge(
    stored: StoredHarmonic<f64>,
    (o, n): (Point3<f64>, Vec3<f64>),
    meets: bool,
    band: Band,
) -> (bool, bool) {
    let (o, n) = ([o.x, o.y, o.z], [n.x, n.y, n.z]);
    let e = band.escalate();
    let threshold = e * (1.0 - 64.0 * f64::EPSILON);
    let decided = stored_belly::exceeds(stored, o, n, threshold)
        || stored_belly::below(stored, o, n, -threshold);
    let against = meets != stored_belly::exceeds(stored, o, n, 0.0);
    let past = stored_belly::exceeds(stored, o, n, e) || stored_belly::below(stored, o, n, -e);
    (!decided || against, against && past)
}

/// **One line grazing**: a [`graze`], and a line in its plane along its
/// tangent at the graze, set off it by a gap within twice the band's
/// escalation, its origin slid along it by up to 3 m. `m` is the pose's
/// own in-plane normal, `axis × dir`, the question's direction: the
/// belly's change with `m` is levered by the graze's distance from the
/// line's origin, metres, not `far`.
struct LineGraze {
    graze: Graze,
    line: Curve3<f64>,
    origin: Point3<f64>,
    m: Vec3<f64>,
}

fn line_graze(
    draw: &mut impl FnMut(f64, f64) -> f64,
    far: f64,
    arc_held: bool,
    band: Band,
) -> LineGraze {
    let graze = graze_drawn(draw, far, arc_held);
    let gap = draw(-2.0, 2.0) * band.escalate();
    let origin = graze.crest + graze.outward * gap + graze.along * draw(-3.0, 3.0);
    let line = Curve3::line(origin, geom::stated_direction(graze.along));
    let Curve3::Line(stored) = line else {
        unreachable!("a line")
    };
    let m = Vec3::from_array(graze.stored.axis)
        .cross(stored.dir.get())
        .normalize();
    LineGraze {
        graze,
        line,
        origin,
        m,
    }
}

/// What a pose reads: definite (`Apart`, or a meeting decided with no
/// window), refused at the kernel's limit (the pair past the band's
/// rounding reach, [`super::read_within_rounding_reach`]), or anything
/// else (a window, another refusal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reading {
    Definite(bool),
    Limit,
    Other,
}

impl LineGraze {
    /// The pose read on the line's run `(-10, 10)` and the conic's turn.
    fn read(&self, band: Band) -> Reading {
        match pose(
            &Span::new(&self.line, (-10.0, 10.0)),
            &Span::new(&self.graze.conic, (0.0, TAU)),
            band,
        ) {
            Ok(Pose::Apart) => Reading::Definite(false),
            Ok(Pose::Generic(found)) if found.iter().any(|c| c.bound.is_none()) => {
                Reading::Definite(true)
            }
            Err(PoseRefusal::Closed(MeetFault::Unsettled(Unsettled::KernelLimit))) => {
                Reading::Limit
            }
            _ => Reading::Other,
        }
    }

    /// The plane the pose is judged across: through the line's origin,
    /// along `m`.
    fn plane(&self) -> (Point3<f64>, Vec3<f64>) {
        (self.origin, self.m)
    }

    /// Whether the exact belly on the stored data lies within the band's
    /// zero: the line touches the conic.
    fn touches(&self, band: Band) -> bool {
        let (o, n) = self.plane();
        let (o, n) = ([o.x, o.y, o.z], [n.x, n.y, n.z]);
        let zero = band.zero() * (1.0 + 64.0 * f64::EPSILON);
        !stored_belly::exceeds(self.graze.stored, o, n, zero)
            && !stored_belly::below(self.graze.stored, o, n, -zero)
    }
}

/// `(wrong, beyond, definite, refused)` of 1000 line grazes
/// ([`line_graze`]) read at `far` and `eps`, the ellipse held at its
/// centre or (`arc_held`) on its arc, judged across
/// [`LineGraze::plane`]; `refused` counts the typed refusals at the
/// kernel's limit.
fn far_line_grazes(far: f64, arc_held: bool, eps: f64) -> [usize; 4] {
    let band = Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
    let mut rng = test_utils::fuzz::start("curve_pair::far_line_grazes");
    let mut got = [0; 4];
    for _ in 0..test_utils::fuzz::scaled(1000) {
        let pose = line_graze(&mut |lo, hi| rng.range(lo, hi), far, arc_held, band);
        match pose.read(band) {
            Reading::Definite(meets) => {
                got[2] += 1;
                let (w, b) = judge(pose.graze.stored, pose.plane(), meets, band);
                got[0] += usize::from(w);
                got[1] += usize::from(b);
            }
            Reading::Limit => got[3] += 1,
            Reading::Other => {}
        }
    }
    got
}

/// **A line grazing a far-centred conic is read right or refused
/// typed**, at any angle round the turn, at ε 1e-12, 1e-9 and 1e-6. A
/// counterexample search, blind to the door at effort 1 (it passes with
/// the door bypassed): the door is pinned by
/// [`a_circle_crossing_a_far_centre_held_ellipse_is_refused`],
/// [`a_line_touching_a_far_arc_held_conic_is_not_read_apart`] and
/// [`a_pair_is_read_inside_the_box_and_refused_past_it`]. The
/// pose charges no rounding (`[simple.conditioned]`), so no reading may
/// be definite where the exact belly is not: an `Apart` on a touch is
/// wrong. A pair whose lever passes the session box, which stands in for
/// the rounding reach ([`geom::lever_is_read`]), is refused at the
/// kernel's limit ([`super::read_within_rounding_reach`]): every far from
/// 1e4 is, at every ε. At far 1e2 the lever is inside the box and the
/// poses read. Both placements: the ellipse held at its centre and held
/// on its arc.
#[test]
fn a_line_grazing_a_far_centred_conic_is_read_wrong_nowhere() {
    let mut got = Vec::new();
    for eps in [1e-12, 1e-9, 1e-6] {
        for arc_held in [false, true] {
            for far in [1e2, 1e4, 1e5, 1e6] {
                got.push(((eps, far, arc_held), far_line_grazes(far, arc_held, eps)));
            }
        }
    }
    println!("((ε, far, arc-held), [wrong, beyond the escalation, definite, refused]): {got:?}");
    assert!(
        got.iter().all(|g| g.1[0] == 0),
        "read wrong: {got:?}; {}",
        test_utils::fuzz::replay()
    );
}

/// **A line touching a far conic held on its arc is refused typed,
/// never read `Apart`**: two poses of [`line_graze`], their draws as
/// recorded (`CAD_FUZZ_SEED=0x1 CAD_FUZZ_EFFORT=20`, far 1e5 and 1e6),
/// whose exact belly lies within the band's zero. Each was read `Apart`
/// when `place` decided the ball about the conic's point at the touch
/// clear of the line by the reach alone: that point rounds at the
/// conic's own digits, 3e-11 to 7e-11 m off the conic here, past the
/// 1e-11 m reach. Both lie past the band's rounding reach, so the pair
/// is refused typed ([`super::read_within_rounding_reach`]).
#[test]
fn a_line_touching_a_far_arc_held_conic_is_not_read_apart() {
    let band = band();
    let recorded: [(f64, [u64; 13]); 2] = [
        (
            1e5,
            [
                0x3fd1_ae77_4e48_dd9c,
                0x3fea_5c6d_53c7_42c0,
                0xbfe0_6928_a69e_b5ca,
                0x3fe4_a4a1_b864_946a,
                0x3fc8_f426_57b7_80d8,
                0xbfef_2162_4781_9268,
                0x400b_9f46_bbd8_be4f,
                0x407d_ae3d_9cee_cb2a,
                0xc06c_34ec_8983_f39e,
                0xc07c_73bc_cdd3_d7cf,
                0x3ff9_fac6_2d48_f975,
                0xbffa_fc69_5438_4170,
                0x4000_b010_0bde_5afc,
            ],
        ),
        (
            1e6,
            [
                0x3fe4_b41f_63c2_a012,
                0xbfef_5acd_ca1a_f304,
                0x3fef_888e_4d40_1260,
                0x3fe8_2f38_fd38_2178,
                0x3fe9_fb41_78dd_184c,
                0xbfba_565b_0aa6_7780,
                0x4015_5670_9ead_3dc6,
                0x4075_8102_b52b_75fe,
                0x4078_527c_445d_bb62,
                0xc07c_51ff_b360_d108,
                0x3fe4_b618_76c4_ac34,
                0xbfef_7cca_972f_6990,
                0x4007_f7d0_2b0a_d33a,
            ],
        ),
    ];
    for (far, draws) in recorded {
        let mut draws = draws.into_iter().map(f64::from_bits);
        let pose = line_graze(&mut |_, _| draws.next().unwrap(), far, true, band);
        assert!(
            pose.touches(band),
            "far {far:e}: the recorded pose is no touch"
        );
        assert_eq!(
            pose.read(band),
            Reading::Limit,
            "far {far:e}: a touch past the reach is not refused typed"
        );
    }
}

/// The typed refusal at the kernel's limit, through `meet` or `pose`.
fn limit<T>(got: &Result<T, super::MeetRefusal<f64>>) -> bool {
    matches!(got, Err(r) if r.fault == MeetFault::Unsettled(Unsettled::KernelLimit))
}

/// **A pair is read inside the session box, which stands in for the
/// rounding reach, and refused typed past it**
/// ([`super::read_within_rounding_reach`], [`geom::lever_is_read`]),
/// through `meet` and `pose` alike, the edge read off the box and the
/// fixture as built. A circle of radius 1 held at its centre `(x, 0, 0)`
/// in `z = 0`, whose lever is `x` plus its two radii, and a line in its
/// plane along `y` half a metre outside it, whose lever `x + 1.5` is the
/// lesser: at a lever a tenth inside the box, and at a lever equal to it
/// (`x + 2` the box exactly, which fits), the pair reads `Apart`; a tenth
/// past it, it refuses. And a line along `y` through the origin against
/// that circle past the box: the pair's lever is the farther
/// span's, so it refuses too. At the least ε a run admits, 1e-9 and
/// 1e-6.
#[test]
fn a_pair_is_read_inside_the_box_and_refused_past_it() {
    let along_y = || geom::stated_direction(Vec3::unit_y());
    for eps in [geom_core::tolerance::EPS_MIN, 1e-9, 1e-6] {
        let band = Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
        for (scale, inside) in [(0.9, true), (1.0, true), (1.1, false)] {
            let x = scale * geom_core::tolerance::SESSION_BOX_EXTENT - 2.0;
            let circle = Curve3::circle(
                Point3::new(x, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            );
            let beside = Curve3::line(Point3::new(x + 1.5, 0.0, 0.0), along_y());
            let (a, b) = (
                Span::new(&beside, (-1.0, 1.0)),
                Span::new(&circle, (0.0, TAU)),
            );
            let what = format!("ε {eps:e}, lever {scale} of the reach");
            let (posed, met) = (pose(&a, &b, band), super::meet(&a, &b, band));
            if inside {
                assert!(matches!(posed, Ok(Pose::Apart)), "{what}: posed {posed:?}");
                assert!(
                    met.as_ref().is_ok_and(|m| m.points.is_empty()),
                    "{what}: met {met:?}"
                );
            } else {
                assert!(
                    matches!(
                        posed,
                        Err(PoseRefusal::Closed(MeetFault::Unsettled(
                            Unsettled::KernelLimit
                        )))
                    ),
                    "{what}: posed {posed:?}"
                );
                assert!(limit(&met), "{what}: met {met:?}");
                let near = Curve3::line(Point3::origin(), along_y());
                let met = super::meet(&Span::new(&near, (-1.0, 1.0)), &b, band);
                assert!(limit(&met), "{what}, a line at the origin: met {met:?}");
            }
        }
    }
}

/// **A pair inside its lever reads at the least ε a run admits**, as it
/// did before the door, where `R` is the box: two circles of radius 100 held at their centres
/// `(600, 0, 0)` and `(600, 150, 0)` in `z = 0`, and a line along `x`
/// through the first's centre, each pair meeting at two points; and two
/// circles of radius 30 near the box's corner, at `(900, 900, 0)` and
/// `(900, 930, 0)`, meeting at two points.
#[test]
fn a_pair_inside_its_lever_reads_at_the_least_eps() {
    let band = Band::linear_at(geom_core::Tol::witness(), geom_core::tolerance::EPS_MIN).unwrap();
    let circle = |x: f64, y: f64, r: f64| {
        Curve3::circle(
            Point3::new(x, y, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        )
    };
    let (first, second) = (circle(600.0, 0.0, 100.0), circle(600.0, 150.0, 100.0));
    let line = Curve3::line(
        Point3::new(450.0, 0.0, 0.0),
        geom::stated_direction(Vec3::unit_x()),
    );
    let (corner, beside) = (circle(900.0, 900.0, 30.0), circle(900.0, 930.0, 30.0));
    let turn = |c| Span::new(c, (0.0, TAU));
    for (what, a, b) in [
        ("the two circles", turn(&first), turn(&second)),
        (
            "the line through the first",
            Span::new(&line, (0.0, 300.0)),
            turn(&first),
        ),
        (
            "the two circles at the corner",
            turn(&corner),
            turn(&beside),
        ),
    ] {
        let met = super::meet(&a, &b, band);
        assert!(
            met.as_ref().is_ok_and(|m| m.points.len() == 2),
            "{what}: {met:?}"
        );
    }
}

/// **A pair in the box whose lever passes it refuses, at every ε**: the
/// lever counts both semi-axes ([`super::read_within_rounding_reach`]),
/// so a conic whose stored point plus both semi-axes passes the box
/// refuses, although its coordinates stop inside it
/// (`work/conic/an-in-box-conic-pair-refuses-at-the-least-eps-because-its-lever-counts-both-semi-axes.md`);
/// and while the box stands in for the run's rounding reach
/// ([`geom::lever_is_read`]) it refuses at every ε, not only at the least,
/// where the rounding reach is the box. Handing the reach down
/// (`work/oneround/a-conic-walks-tangent-pose-reaches-to-the-rounding-reach-handed-down-from-a-tol.md`)
/// lifts it at the wider ε. A circle of radius 600 held at the origin and
/// a line along `x` through it (lever 1200), and two circles of radius
/// 200 held at `(700, 0, 0)` and `(700, 300, 0)` (lever 1100), each at
/// the least ε, 1e-12 and 1e-9.
#[test]
fn a_pair_in_the_box_past_its_lever_refuses_at_every_eps() {
    let circle = |x: f64, y: f64, r: f64| {
        Curve3::circle(
            Point3::new(x, y, 0.0),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        )
    };
    let (wide, line) = (
        circle(0.0, 0.0, 600.0),
        Curve3::line(Point3::origin(), geom::stated_direction(Vec3::unit_x())),
    );
    let (first, second) = (circle(700.0, 0.0, 200.0), circle(700.0, 300.0, 200.0));
    let turn = |c| Span::new(c, (0.0, TAU));
    for (what, a, b) in [
        (
            "the line through the wide circle",
            Span::new(&line, (-700.0, 700.0)),
            turn(&wide),
        ),
        ("the two circles", turn(&first), turn(&second)),
    ] {
        for eps in [geom_core::tolerance::EPS_MIN, 1e-12, 1e-9] {
            let band = Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
            let met = super::meet(&a, &b, band);
            assert!(limit(&met), "{what}, at ε {eps:e}: {met:?}");
        }
    }
}

/// **A circle crossing a far centre-held ellipse just past the band's
/// zero is refused, not read apart**
/// (`work/conic/a-curve-pair-reads-a-centre-held-far-conic-definitely-past-what-its-placement-fixes.md`):
/// an ellipse of semi-axes 1e6 and 1e6/3 in `z = 0`, its major vertex at
/// (123.4, −56.7, 0) and its centre 1e6 m off; a circle of radius 30 in
/// its plane, 50 m of arc along it from the vertex, crossing it 9.4e-12 m
/// deep, at the least ε a run admits. `meet` refused the radius-1 twin
/// and answered this one with no meeting; both orders now refuse typed.
#[test]
fn a_circle_crossing_a_far_centre_held_ellipse_is_refused() {
    use geom::Conic;
    let band = Band::linear_at(geom_core::Tol::witness(), geom_core::tolerance::EPS_MIN).unwrap();
    let (a, b) = (1e6, 1e6 / 3.0);
    let vertex = Point3::new(123.4, -56.7, 0.0);
    let ellipse = geom::Ellipse::new(
        geom::Frame::new(vertex - Vec3::unit_x() * a, Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(a),
        geom_core::Size::fixture(b),
    );
    let theta = 50.0 / b;
    let (at, along) = ellipse.jet_at(theta);
    let outward = along.cross(Vec3::unit_z()).normalize();
    let centre = at + outward * (30.0 - 9.4e-12);
    let (e, c) = (
        Curve3::Ellipse(ellipse),
        Curve3::circle(
            centre,
            Vec3::unit_z(),
            geom_core::Size::fixture(30.0),
            Vec3::unit_x(),
        ),
    );
    let (se, sc) = (Span::new(&e, (0.0, TAU)), Span::new(&c, (0.0, TAU)));
    for (first, second, order) in [(&se, &sc, "ellipse first"), (&sc, &se, "circle first")] {
        let met = super::meet(first, second, band);
        assert!(
            matches!(&met, Err(r) if r.fault == MeetFault::Unsettled(Unsettled::KernelLimit)),
            "{order}: {met:?}"
        );
    }
}

/// How the probe's ellipse is held: at its centre, on its arc at the
/// seam's own vertex (phase `(1, 0)`), or on its arc with the seam turned
/// under the anchor.
#[derive(Clone, Copy, Debug)]
enum Holding {
    Centre,
    Seam,
    Turned,
}

/// **The door's counterexample search**
/// ([`super::read_within_rounding_reach`]): `[wrong, definite, refused]`
/// of `n` line grazes ([`line_graze`]) read at `far`, `eps`, the
/// ellipse held as `holding`, the graze at its anchor's vertex
/// (`at_anchor`) or at an angle a quarter to three quarters of a turn
/// from it, the conic read over its whole turn or (`short`) a stretch of
/// `±20` m of arc about the graze. Judged against the exact belly on the
/// stored data ([`judge`]).
fn door_probe(
    rng: &mut test_utils::fuzz::Rng,
    (far, eps, n): (f64, f64, usize),
    holding: Holding,
    at_anchor: bool,
    short: bool,
) -> [usize; 3] {
    let band = Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
    let mut got = [0; 3];
    for _ in 0..n {
        let theta = if at_anchor {
            0.0
        } else {
            rng.range(0.25, 0.75) * TAU
        };
        // `graze_drawn`'s seventh draw is the graze's angle and its
        // eleventh (held on the arc) the seam's turn: pinned here.
        let mut count = 0;
        let mut draw = |lo: f64, hi: f64| {
            count += 1;
            match (count, holding) {
                (7, _) => theta,
                (11, Holding::Seam) => 0.0,
                _ => rng.range(lo, hi),
            }
        };
        let pose = line_graze(&mut draw, far, !matches!(holding, Holding::Centre), band);
        let span = if short {
            // The crest's parameter: the graze's angle about the centre,
            // which an arc-held conic counts from its anchor's phase.
            let (c0, s0) = pose.graze.stored.phase;
            let t = theta + s0.atan2(c0);
            let off = (pose.graze.conic.eval(t) - pose.graze.crest).norm();
            assert!(
                off < 1e-6 * far,
                "the crest's parameter misread: {off:e} m off"
            );
            let half = 20.0 / (far / 3.0);
            (t - half, t + half)
        } else {
            (0.0, TAU)
        };
        let read = match pose_on(&pose, span, band) {
            Ok(Pose::Apart) => Some(false),
            Ok(Pose::Generic(found)) if found.iter().any(|c| c.bound.is_none()) => Some(true),
            Err(PoseRefusal::Closed(MeetFault::Unsettled(Unsettled::KernelLimit))) => {
                got[2] += 1;
                None
            }
            _ => None,
        };
        if let Some(meets) = read {
            got[1] += 1;
            got[0] += usize::from(judge(pose.graze.stored, pose.plane(), meets, band).0);
        }
    }
    got
}

fn pose_on(pose: &LineGraze, span: (f64, f64), band: Band) -> Result<Pose<f64>, PoseRefusal> {
    super::pose::pose(
        &Span::new(&pose.line, (-10.0, 10.0)),
        &Span::new(&pose.graze.conic, span),
        band,
    )
}

/// **The door reads nothing wrong at any size or holding**: the line
/// graze of [`door_probe`] on ellipses of semi-axes 1e6 to 1e9, held at
/// the centre, at the seam's vertex and with the seam turned, the graze
/// at the anchor and away from it, over the whole turn and a short
/// stretch, at ε 1e-12, 1e-9 and 1e-6. No definite reading is wrong
/// against the exact belly; the refused fraction of each cell is printed.
/// A counterexample search, blind to the door at effort 1: the
/// deterministic rows the line row names pin it.
#[test]
fn the_door_reads_nothing_wrong_at_any_size_or_holding() {
    let mut rng = test_utils::fuzz::start("curve_pair::door_probe");
    let n = test_utils::fuzz::scaled(25);
    let mut got = Vec::new();
    for eps in [1e-12, 1e-9, 1e-6] {
        for far in [1e6, 1e7, 1e8, 1e9] {
            for holding in [Holding::Centre, Holding::Seam, Holding::Turned] {
                for (at_anchor, short) in
                    [(true, true), (true, false), (false, true), (false, false)]
                {
                    if matches!(holding, Holding::Centre) && at_anchor {
                        continue;
                    }
                    let cell = door_probe(&mut rng, (far, eps, n), holding, at_anchor, short);
                    got.push(((eps, far, holding, at_anchor, short), cell));
                }
            }
        }
    }
    for g in &got {
        println!(
            "{:?}: wrong {}, definite {}, refused {}/{n}",
            g.0, g.1[0], g.1[1], g.1[2]
        );
    }
    assert!(
        got.iter().all(|g| g.1[0] == 0),
        "read wrong: {got:?}; {}",
        test_utils::fuzz::replay()
    );
}
