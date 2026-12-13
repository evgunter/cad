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

use super::{Pose, Span, pose};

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

impl LineGraze {
    /// The pose read on the line's run `(-10, 10)` and the conic's turn:
    /// `Some(meets)` where it is definite (`Apart`, or a meeting decided
    /// with no window), `None` otherwise.
    fn read(&self, band: Band) -> Option<bool> {
        match pose(
            &Span::new(&self.line, (-10.0, 10.0)),
            &Span::new(&self.graze.conic, (0.0, TAU)),
            band,
        ) {
            Ok(Pose::Apart) => Some(false),
            Ok(Pose::Generic(found)) if found.iter().any(|c| c.bound.is_none()) => Some(true),
            _ => None,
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

/// `(wrong, beyond, definite)` of 1000 line grazes ([`line_graze`]) read
/// at `far`, the ellipse held at its centre or (`arc_held`) on its arc,
/// judged across [`LineGraze::plane`].
fn far_line_grazes(far: f64, arc_held: bool) -> (usize, usize, usize) {
    let band = band();
    let mut rng = test_utils::fuzz::start("curve_pair::far_line_grazes");
    let (mut wrong, mut beyond, mut definite) = (0, 0, 0);
    for _ in 0..test_utils::fuzz::scaled(1000) {
        let pose = line_graze(&mut |lo, hi| rng.range(lo, hi), far, arc_held, band);
        if let Some(meets) = pose.read(band) {
            definite += 1;
            let (w, b) = judge(pose.graze.stored, pose.plane(), meets, band);
            wrong += usize::from(w);
            beyond += usize::from(b);
        }
    }
    (wrong, beyond, definite)
}

/// **A line grazing a far-centred conic is read wrong nowhere**, at any
/// angle round the turn. The pose charges no rounding
/// (`[simple.conditioned]`), so no reading may be definite where the
/// exact belly is not. Both placements: the ellipse held at its centre
/// and held on its arc (`line_conic`'s router height and slant read
/// through the conic since
/// `work/oneround/an-arc-held-ellipses-readers-decide-apart-from-its-derived-centre.md`).
#[test]
fn a_line_grazing_a_far_centred_conic_is_read_wrong_nowhere() {
    let got: Vec<_> = [
        (1e4, false),
        (1e5, false),
        (1e6, false),
        (1e4, true),
        (1e5, true),
        (1e6, true),
    ]
    .map(|(far, arc_held)| ((far, arc_held), far_line_grazes(far, arc_held)))
    .to_vec();
    println!("((far, arc-held), (wrong, beyond the escalation, definite)): {got:?}");
    assert!(
        got.iter().all(|g| g.1.0 == 0),
        "read wrong: {got:?}; {}",
        test_utils::fuzz::replay()
    );
}

/// **A line touching a far conic held on its arc is placed or refused,
/// never read `Apart`**: two poses of [`line_graze`], their draws as
/// recorded (`CAD_FUZZ_SEED=0x1 CAD_FUZZ_EFFORT=20`, far 1e5 and 1e6),
/// whose exact belly lies within the band's zero. Each was read `Apart`
/// when `place` decided the ball about the conic's point at the touch
/// clear of the line by the reach alone: that point rounds at the
/// conic's own digits, 3e-11 to 7e-11 m off the conic here, past the
/// 1e-11 m reach (`Curve3::eval_rounding`).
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
        assert_ne!(
            pose.read(band),
            Some(false),
            "far {far:e}: a touch read Apart"
        );
    }
}

/// **The ball of its own rounding about a point evaluated on a far conic
/// is never read clear of the conic** (`Span::clear_by`, the carrier
/// walk): over the whole turn, and over a short arc about the point, at
/// three ε. The walk's pieces' points round at the conic's own digits,
/// about `u·far`, many times the band at ε 1e-12; each piece's distance
/// is charged its rounding (`Curve3::eval_rounding`).
#[test]
fn a_far_conics_own_point_is_never_read_clear_of_it() {
    let mut rng = test_utils::fuzz::start("curve_pair::far_own_point");
    let mut got = Vec::new();
    for (far, arc_held) in [(1e5, false), (1e6, false), (1e5, true), (1e6, true)] {
        for eps in [1e-12, 1e-9, 1e-6] {
            let band = Band::linear_at(geom_core::Tol::witness(), eps).unwrap();
            let mut clear = 0;
            for _ in 0..test_utils::fuzz::scaled(60) {
                let g = graze(&mut rng, far, arc_held);
                let theta = rng.range(0.0, TAU);
                let q = g.conic.eval(theta);
                let ball = band.escalate() + g.conic.eval_rounding(theta);
                clear += usize::from(
                    Span::new(&g.conic, (0.0, TAU)).clear_by(q, ball, band)
                        || Span::new(&g.conic, (theta - 0.1, theta + 0.1)).clear_by(q, ball, band),
                );
            }
            got.push(((far, arc_held, eps), clear));
        }
    }
    println!("((far, arc-held, ε), read clear): {got:?}");
    assert!(
        got.iter().all(|g| g.1 == 0),
        "a conic read clear of its own point: {got:?}; {}",
        test_utils::fuzz::replay()
    );
}
