//! Rows of the blend's fit and certificate, on bands built from two
//! supports.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::f64::consts::TAU;
use std::sync::Arc;

use geom::{
    ApproxWindow, BlendCertificate, BlendDescription, BlendForm, BlendSupport, NormalSide,
    NurbsSurface, Surface,
};
use geom_core::{Point3, Tol, Vec3};

use super::certificate::{Report, measure};
use super::spine::{Band, Guide, newton};
use super::{
    BlendCertError, BlendDescriptionError, BlendFitError, BlendLimb, SpineStretch, StretchEnd,
    certify_blend, fit_to,
};

const X: Vec3<f64> = Vec3 {
    x: 1.0,
    y: 0.0,
    z: 0.0,
};
const Y: Vec3<f64> = Vec3 {
    x: 0.0,
    y: 1.0,
    z: 0.0,
};
const Z: Vec3<f64> = Vec3 {
    x: 0.0,
    y: 0.0,
    z: 1.0,
};

fn cylinder(axis: Vec3<f64>, u_ref: Vec3<f64>, radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u_ref),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

/// Two cylinders about `z` and `x`, blended all round where they cross
/// on the side `x > 0`.
fn crossing(
    form: BlendForm,
    radii: (f64, f64),
    sides: [NormalSide; 2],
    length: f64,
) -> (BlendDescription<f64>, SpineStretch<f64>) {
    crossing_at(90.0, form, radii, sides, length)
}

/// [`crossing`] with the second axis at `degrees` from `z`, in the plane
/// of `x` and `z`.
fn crossing_at(
    degrees: f64,
    form: BlendForm,
    (big, small): (f64, f64),
    sides: [NormalSide; 2],
    length: f64,
) -> (BlendDescription<f64>, SpineStretch<f64>) {
    let sign = |s: NormalSide| if s == NormalSide::Along { 1.0 } else { -1.0 };
    let at = |k: usize| match form {
        BlendForm::Ball => sign(sides[k]) * length,
        BlendForm::Chamfer => 0.0,
    };
    let axis = if degrees == 90.0 {
        X
    } else {
        X * degrees.to_radians().sin() + Z * degrees.to_radians().cos()
    };
    // In the plane of the axes, `big + at(0)` out from the first and
    // `small + at(1)` from the second, on its far side in `z`.
    let x = big + at(0);
    let start = Point3::new(x, 0.0, (small + at(1) + x * axis.z) / axis.x);
    let description = BlendDescription {
        form,
        supports: [
            BlendSupport {
                surface: cylinder(Z, X, big),
                side: sides[0],
            },
            BlendSupport {
                surface: cylinder(axis, Y, small),
                side: sides[1],
            },
        ],
        length,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Y,
        end: StretchEnd::Closes,
    };
    (description, stretch)
}

/// The witnesses: a boss meeting a shaft, blended in the void, and a
/// cross-hole through a shaft, blended in the material.
fn witnesses() -> [(&'static str, BlendDescription<f64>, SpineStretch<f64>); 4] {
    use NormalSide::{Against, Along};
    let boss = |form| crossing(form, (0.010, 0.006), [Along, Along], 0.001);
    let hole = |form| crossing(form, (0.010, 0.003), [Against, Along], 0.0005);
    let named = |name, (d, s)| (name, d, s);
    [
        named("the boss's fillet", boss(BlendForm::Ball)),
        named("the boss's chamfer", boss(BlendForm::Chamfer)),
        named("the hole's fillet", hole(BlendForm::Ball)),
        named("the hole's chamfer", hole(BlendForm::Chamfer)),
    ]
}

/// The described band of a [`crossing`], in closed form and by none of
/// the module's code: the spine at angle `t` about the small axis, and
/// the feet and the section there.
struct Exact {
    d: BlendDescription<f64>,
    radii: [f64; 2],
}

impl Exact {
    fn of(d: &BlendDescription<f64>) -> Self {
        let radii = d.supports.each_ref().map(|s| match s.surface {
            Surface::Cylinder { radius, .. } => radius.get(),
            _ => panic!("a crossing is of two cylinders"),
        });
        Self {
            d: d.clone(),
            radii,
        }
    }

    fn signs(&self) -> [f64; 2] {
        self.d.supports.each_ref().map(|s| match s.side {
            NormalSide::Along => 1.0,
            NormalSide::Against => -1.0,
        })
    }

    fn spine(&self, t: f64) -> Point3<f64> {
        let signs = self.signs();
        let level = |k: usize| match self.d.form {
            BlendForm::Ball => self.radii[k] + signs[k] * self.d.length,
            BlendForm::Chamfer => self.radii[k],
        };
        let (y, z) = (level(1) * t.sin(), level(1) * t.cos());
        Point3::new((level(0).powi(2) - y * y).sqrt(), y, z)
    }

    fn normals(p: Point3<f64>) -> [Vec3<f64>; 2] {
        [
            Vec3::new(p.x, p.y, 0.0).normalize(),
            Vec3::new(0.0, p.y, p.z).normalize(),
        ]
    }

    /// The two feet at `t`.
    fn feet(&self, t: f64) -> [Point3<f64>; 2] {
        self.feet_leaning(t, [0.0, 0.0])
    }

    /// [`Self::feet`], a chamfer's each turned by its angle of `lean`
    /// along the edge, still on its support and at the setback.
    fn feet_leaning(&self, t: f64, lean: [f64; 2]) -> [Point3<f64>; 2] {
        let (c, signs, r) = (self.spine(t), self.signs(), self.d.length);
        let n = Self::normals(c);
        match self.d.form {
            BlendForm::Ball => [0, 1].map(|k| c - n[k] * (signs[k] * r)),
            // The angle that a point at `r` from the edge has turned out
            // of the tangent plane, by bisection on the support's own
            // equation.
            BlendForm::Chamfer => [0, 1].map(|k| {
                let o = n[1 - k] * signs[1 - k];
                let square = (o - n[k] * o.dot(n[k])).normalize();
                let edge = n[0].cross(n[1]).normalize();
                let out = square * lean[k].cos() + edge * lean[k].sin();
                let at = |a: f64| c + out * (r * a.cos()) - n[k] * (r * a.sin());
                let off = |p: Point3<f64>| match k {
                    0 => p.x.hypot(p.y) - self.radii[0],
                    _ => p.y.hypot(p.z) - self.radii[1],
                };
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..60 {
                    let mid = 0.5 * (lo + hi);
                    if off(at(mid)) > 0.0 {
                        lo = mid
                    } else {
                        hi = mid
                    }
                }
                at(lo)
            }),
        }
    }

    /// The band's point at `t`, `v` of the way across.
    fn at(&self, t: f64, v: f64) -> Point3<f64> {
        let (c, [p, q]) = (self.spine(t), self.feet(t));
        match self.d.form {
            BlendForm::Chamfer => p + (q - p) * v,
            BlendForm::Ball => {
                let (a, b) = (p - c, q - c);
                let whole = a.cross(b).norm().atan2(a.dot(b));
                c + (a * ((1.0 - v) * whole).sin() + b * (v * whole).sin()) * (1.0 / whole.sin())
            }
        }
    }
}

/// How far `p` is from the points `at(u, v)`, `u` periodic with `turn`
/// and `v` in `[0, 1]`: the least over a grid, then over ever smaller
/// ones about the best.
pub(super) fn nearest(p: Point3<f64>, turn: f64, at: impl Fn(f64, f64) -> Point3<f64>) -> f64 {
    nearest_at(p, turn, at).0
}

/// [`nearest`], and the parameters it is at.
pub(super) fn nearest_at(
    p: Point3<f64>,
    turn: f64,
    at: impl Fn(f64, f64) -> Point3<f64>,
) -> (f64, f64, f64) {
    let far = |u: f64, v: f64| (at(u.rem_euclid(turn), v) - p).norm();
    let mut best = (f64::INFINITY, 0.0, 0.0);
    for i in 0..256 {
        for j in 0..=8 {
            let (u, v) = (turn * f64::from(i) / 256.0, f64::from(j) / 8.0);
            let d = far(u, v);
            if d < best.0 {
                best = (d, u, v);
            }
        }
    }
    let (mut du, mut dv) = (turn / 256.0, 0.125);
    while dv > 1e-13 {
        let (_, u, v) = best;
        let mut moved = false;
        for (a, b) in [
            (1.0, 0.0),
            (-1.0, 0.0),
            (0.0, 1.0),
            (0.0, -1.0),
            (1.0, 1.0),
            (1.0, -1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
        ] {
            let (u, v) = (u + a * du, (v + b * dv).clamp(0.0, 1.0));
            let d = far(u, v);
            if d < best.0 {
                best = (d, u, v);
                moved = true;
            }
        }
        if !moved {
            du *= 0.5;
            dv *= 0.5;
        }
    }
    best
}

fn read(d: &BlendDescription<f64>, fit: &NurbsSurface<f64>) -> Report {
    measure(&Band::of(d).unwrap(), fit).expect("the fit has a band's shape")
}

pub(super) fn certifies(
    d: &BlendDescription<f64>,
    fit: &NurbsSurface<f64>,
    tolerance: f64,
) -> Result<BlendCertificate, BlendCertError> {
    certify_blend(d, fit, ApproxWindow::of(fit), tolerance)
}

/// **Both witnesses, in both forms, fit and certify at the run's ε**,
/// through the lane's own doors, and once round closes on itself: the
/// first and last sections are one, and the fit is C² across them.
/// *Breaks if* a limb cannot be proved on a real band at the run's ε, or
/// the closed fit is made as an open one whose ends happen to meet.
#[test]
fn the_witnesses_fit_and_certify_at_the_runs_eps() {
    let tol = Tol::witness();
    let lane = crate::OffsetFitLane::fit();
    for (name, d, stretch) in witnesses() {
        let spec = lane
            .fit_blend_spec(Arc::new(d), stretch, tol)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let approx = geom::ApproxSurface::new(spec);
        let held = lane
            .recertify(&approx, tol)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let held = held.blend().expect("a blend's certificate");
        assert!(held.hull_sup <= tol.eps(), "{name}: {held:?}");
        let fit = approx.fit();
        let chart = Surface::Nurbs(Arc::new(fit.clone()));
        for v in [0.0, 0.3, 1.0] {
            let (a, b) = (fit.eval(0.0, v), fit.eval(1.0, v));
            assert!(a.same_bits(b), "{name}: the seam's section");
            let size = held.length;
            let (p, q) = (chart.jet(0.0, v), chart.jet(1.0, v));
            assert!((p.du - q.du).norm() <= 1e-6 * size, "{name}: a kink");
            assert!((p.duu - q.duu).norm() <= 1e-3 * size, "{name}: a jump");
        }
    }
}

/// **The certified bound covers the distance in both directions**, each
/// row against its foot curve too, by an oracle that shares no code with
/// the fit. *Breaks if* a term of the bound is dropped: the largest
/// distance found is within a small factor of the bound.
#[test]
fn the_bound_covers_what_an_independent_oracle_finds() {
    for (name, d, stretch) in witnesses() {
        let fit = fit_to(&d, &stretch, 1e-6).unwrap();
        let held = certifies(&d, &fit, 1e-6).unwrap();
        let exact = Exact::of(&d);
        let mut worst = 0.0f64;
        for i in 0..12 {
            for j in 0..=2 {
                let (u, v) = ((f64::from(i) + 0.37) / 12.0, f64::from(j) / 2.0);
                let there = nearest(fit.eval(u, v), TAU, |t, v| exact.at(t, v));
                let back = nearest(exact.at(TAU * u, v), 1.0, |u, v| fit.eval(u, v));
                worst = worst.max(there).max(back);
            }
            for (k, v) in [(0, 0.0), (1, 1.0)] {
                let u = (f64::from(i) + 0.37) / 12.0;
                let row = nearest(fit.eval(u, v), TAU, |t, _| exact.feet(t)[k]);
                assert!(row <= held.feet_sup[k], "{name}: row {k} is {row} off");
            }
        }
        assert!(worst <= held.hull_sup, "{name}: {worst} against {held:?}");
        assert!(
            worst >= held.hull_sup / 20.0,
            "{name}: {worst} against {held:?}"
        );
    }
}

/// `fit` with its homogeneous control net restated, a section at a time.
fn restated(
    fit: &NurbsSurface<f64>,
    section: impl Fn(&[(Vec3<f64>, f64)]) -> Vec<(Vec3<f64>, f64)>,
) -> NurbsSurface<f64> {
    let across = fit.knot_values_v().structure().control_count();
    let held: Vec<(Vec3<f64>, f64)> = fit
        .control()
        .iter()
        .zip(fit.weights())
        .map(|(p, w)| ((*p - Point3::origin()) * *w, *w))
        .collect();
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for s in held.chunks(across) {
        for (p, w) in section(s) {
            control.push(Point3::origin() + p * (1.0 / w));
            weights.push(w);
        }
    }
    NurbsSurface::new(
        fit.knot_values_u().clone(),
        fit.knot_values_v().clone(),
        control,
        weights,
    )
    .unwrap()
}

/// **A fit moved past ε does not certify**, whichever way it moves, and
/// one moved well within ε does. *Breaks if* the certificate reads its
/// spine from the fit without admitting it, so that the two move
/// together.
#[test]
fn a_fit_moved_past_eps_does_not_certify() {
    const EPS: f64 = 1e-6;
    for (name, d, stretch) in witnesses() {
        let fit = fit_to(&d, &stretch, EPS / 16.0).unwrap();
        for way in [X, Y, Z] {
            for (by, certified) in [(EPS / 8.0, true), (1.01 * EPS, false)] {
                let moved = restated(&fit, |s| {
                    s.iter().map(|(p, w)| (*p + way * (by * w), *w)).collect()
                });
                let read = certifies(&d, &moved, EPS);
                assert_eq!(read.is_ok(), certified, "{name} by {by}: {read:?}");
            }
        }
        // One control point, and so a few sections alone.
        let bumped = {
            let mut control = fit.control().to_vec();
            control[7] = control[7] + (control[7] - d.witness).normalize() * (4.0 * EPS);
            NurbsSurface::new(
                fit.knot_values_u().clone(),
                fit.knot_values_v().clone(),
                control,
                fit.weights().to_vec(),
            )
            .unwrap()
        };
        assert!(certifies(&d, &bumped, EPS).is_err(), "{name}: a bump");
    }
}

/// **A fillet slipped along its support does not certify.** Every point
/// of the fit stays on the band: its section is the same arc, begun a
/// little way in. Only the first row is wrong, and by a slip whose
/// distance from the support is of second order. *Breaks if* the foot
/// limb reads a distance to the support in place of a vector.
#[test]
fn a_fit_slipped_along_its_support_does_not_certify() {
    const EPS: f64 = 1e-6;
    let (_, d, stretch) = witnesses()[0].clone();
    let fit = fit_to(&d, &stretch, EPS / 16.0).unwrap();
    // The first control leg is about r·tan(θ/2) long, so a share this
    // size begins the arc 4ε in.
    let leg = (fit.control()[1] - fit.control()[0]).norm();
    let cut = 2.0 * EPS / leg;
    let slipped = restated(&fit, |s| {
        let mix = |a: (Vec3<f64>, f64), b: (Vec3<f64>, f64)| {
            (a.0 * (1.0 - cut) + b.0 * cut, a.1 * (1.0 - cut) + b.1 * cut)
        };
        let (a, b) = (mix(s[0], s[1]), mix(s[1], s[2]));
        let first = mix(a, b);
        let scale = |p: (Vec3<f64>, f64), k: f64| (p.0 * k, p.1 * k);
        vec![
            (first.0 * (1.0 / first.1), 1.0),
            scale(b, 1.0 / first.1.sqrt()),
            s[2],
        ]
    });
    let exact = Exact::of(&d);
    let (mut off_band, mut off_support, mut off_foot) = (0.0f64, 0.0f64, f64::INFINITY);
    for i in 0..20 {
        let u = f64::from(i) / 20.0;
        let p = slipped.eval(u, 0.0);
        off_support = off_support.max((p.x.hypot(p.y) - 0.010).abs());
        off_foot = off_foot.min(nearest(p, TAU, |t, _| exact.feet(t)[0]));
        off_band = off_band.max(nearest(slipped.eval(u, 0.5), TAU, |t, v| exact.at(t, v)));
    }
    assert!(
        off_band <= EPS / 4.0 && off_support <= EPS / 4.0,
        "{off_band} {off_support}"
    );
    assert!(off_foot >= 1.5 * EPS, "{off_foot}");
    let e = certifies(&d, &slipped, EPS).unwrap_err();
    assert!(matches!(e, BlendCertError::Bound { .. }), "{e:?}");
    let held = read(&d, &slipped).certificate;
    assert!(
        held.feet_sup[0] >= off_foot && held.feet_sup[1] <= EPS / 4.0,
        "{held:?}"
    );
}

/// **A fillet whose edges are right and whose arc is wrong does not
/// certify**: its middle control point weighs too much, which bulges it
/// off its circle. *Breaks if* the distance from the circle is left out
/// of the section's error.
#[test]
fn a_fillet_wrong_only_between_its_edges_does_not_certify() {
    const EPS: f64 = 1e-6;
    for (name, d, stretch) in [&witnesses()[0], &witnesses()[2]].map(Clone::clone) {
        let fit = fit_to(&d, &stretch, EPS / 16.0).unwrap();
        let exact = Exact::of(&d);
        // The arc's middle stands `w/(1 + w)` of the chord's height, so a
        // share `k` more of `w` lifts it by some `k/4` of that height.
        let bulged = restated(&fit, |s| {
            let chord = (s[0].0 + s[2].0) * 0.5;
            let height = (s[1].0 * (1.0 / s[1].1) - chord).norm();
            let k = 1.0 + 12.0 * EPS / height;
            vec![s[0], (s[1].0 * k, s[1].1 * k), s[2]]
        });
        for u in [0.0, 0.21, 0.43, 0.68] {
            let off = nearest(bulged.eval(u, 0.5), TAU, |t, v| exact.at(t, v));
            assert!(off >= 1.2 * EPS, "{name}: {off}");
        }
        let e = certifies(&d, &bulged, EPS).unwrap_err();
        assert!(matches!(e, BlendCertError::Bound { .. }), "{name}: {e:?}");
    }
}

/// The closed fit of a chamfer through the feet `at` gives at `n` angles
/// in even steps round.
pub(super) fn closed_chamfer(n: u32, at: impl Fn(f64) -> [Point3<f64>; 2]) -> NurbsSurface<f64> {
    let params: Vec<f64> = (0..=n).map(|k| f64::from(k) / f64::from(n)).collect();
    let rows: Vec<Vec<f64>> = params[..params.len() - 1]
        .iter()
        .map(|u| at(TAU * u).iter().flat_map(|p| p.to_array()).collect())
        .collect();
    let (ku, net) = geom::curves::interpolate_periodic_columns(&params, &rows).unwrap();
    let control: Vec<_> = net
        .iter()
        .flat_map(|r| [Point3::new(r[0], r[1], r[2]), Point3::new(r[3], r[4], r[5])])
        .collect();
    let weights = vec![1.0; control.len()];
    let kv = geom_core::spline::KnotVector::bezier(1, (0.0, 1.0)).unwrap();
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// **A chamfer whose segments run aslant does not certify.** Each foot
/// lies on its support and stands the setback from the edge's point, but
/// the two lean opposite ways along the edge, so each is nearer to the
/// edge than the setback. *Breaks if* the feet are not held to the plane
/// square to the edge.
#[test]
fn a_chamfer_set_aslant_does_not_certify() {
    const EPS: f64 = 1e-6;
    const LEAN: f64 = 0.1;
    for (name, d, _) in [&witnesses()[1], &witnesses()[3]].map(Clone::clone) {
        let exact = Exact::of(&d);
        let built = |lean: f64| closed_chamfer(96, |t| exact.feet_leaning(t, [lean, -lean]));
        certifies(&d, &built(0.0), EPS).unwrap_or_else(|e| panic!("{name}: {e}"));
        let aslant = built(LEAN);
        for (k, v) in [(0, 0.0), (1, 1.0)] {
            let off = nearest(aslant.eval(0.21, v), TAU, |t, _| exact.feet(t)[k]);
            assert!(off >= 1.5 * EPS, "{name}, row {k}: {off}");
        }
        assert!(certifies(&d, &aslant, EPS).is_err(), "{name}");
    }
}

/// **A fit on the wrong side, or on the wrong branch, does not certify.**
/// A side is the description's, so the true fit is read against each
/// other choice of sides. The other branch is the band on the shaft's far
/// side, whose own fit is as good as this one: only the witness tells
/// them apart. *Breaks if* the sides or the witness stop being read.
#[test]
fn a_fit_on_another_side_or_another_branch_does_not_certify() {
    const EPS: f64 = 1e-6;
    for (name, d, stretch) in witnesses() {
        let fit = fit_to(&d, &stretch, EPS).unwrap();
        for flips in [[true, false], [false, true], [true, true]] {
            let mut other = d.clone();
            for (s, flip) in other.supports.iter_mut().zip(flips) {
                if flip {
                    s.side = s.side.flipped();
                }
            }
            let read = certifies(&other, &fit, EPS);
            assert!(read.is_err(), "{name}, {flips:?}: {read:?}");
        }
        let across = |p: Point3<f64>| Point3::new(-p.x, p.y, p.z);
        let far = fit.map_points(across);
        assert_eq!(
            certifies(&d, &far, EPS).unwrap_err(),
            BlendCertError::Unproved {
                limb: BlendLimb::Branch
            },
            "{name}"
        );
        let mut there = d.clone();
        there.witness = across(d.witness);
        certifies(&there, &far, EPS).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

/// **A fit that goes twice round does not certify**, though every section
/// of it is right, nor does an open one that overlaps its own start, nor
/// one that goes once round but turns back twice on the way. *Breaks if*
/// the turn limb is dropped, or reads only the direction or only the
/// returns to the start.
#[test]
fn a_fit_that_goes_round_more_than_once_does_not_certify() {
    const EPS: f64 = 1e-6;
    let params: Vec<f64> = (0..=96).map(|k| f64::from(k) / 96.0).collect();
    for (name, d, _) in witnesses() {
        let band = Band::of(&d).unwrap();
        let exact = Exact::of(&d);
        let turns = |many: f64, closed: bool| {
            let n = 60;
            let points: Vec<_> = (0..if closed { n } else { n + 1 })
                .map(|k| exact.spine(many * TAU * f64::from(k) / f64::from(n)))
                .collect();
            let guide = if closed {
                Guide::Closed(Box::new(
                    geom::curves::PeriodicNurbs3::interpolate(&points).unwrap(),
                ))
            } else {
                Guide::Open(Box::new(
                    geom::curves::NurbsCurve3::interpolate(&points, 3).unwrap(),
                ))
            };
            guide.fit(&band, &params).unwrap().unwrap()
        };
        for (many, closed, certified) in [
            (1.0, true, true),
            (2.0, true, false),
            (0.9, false, true),
            (1.1, false, false),
        ] {
            let fit = turns(many, closed);
            let report = read(&d, &fit);
            assert!(
                report.certificate.hull_sup <= EPS,
                "{name}, {many}: each section"
            );
            let unproved = (!certified).then_some(BlendLimb::Turn);
            assert_eq!(report.unproved, unproved, "{name}, {many} turns");
        }
        if d.form == BlendForm::Chamfer {
            let there_and_back = |t: f64| exact.feet(t + 0.55 * (2.0 * t).sin());
            let report = read(&d, &closed_chamfer(192, there_and_back));
            assert!(report.certificate.hull_sup <= EPS, "{name}, turning back");
            assert_eq!(report.unproved, Some(BlendLimb::Turn), "{name}");
        }
    }
}

/// **Planes and spheres, and an open stretch.** Each pair is coaxial, so
/// its band is a torus or a cone in closed form, and the certified
/// distance covers the fit's from it. *Breaks if* a support kind's
/// reading has a wrong sign, or an open stretch does not end where it was
/// asked to.
#[test]
fn a_plane_and_a_sphere_are_served_and_an_open_stretch_ends_where_asked() {
    const EPS: f64 = 1e-7;
    use NormalSide::{Against, Along};
    let plane = Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X),
    };
    let sphere = |h: f64, r: f64| Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, h), Z, X),
        radius: geom::Radius::fixture(r, Tol::witness()),
    };
    let (r, big) = (0.002, 0.010);
    // The ring and the height of the ball's centre about `z`.
    let cases = [
        ("a post on a floor", cylinder(Z, X, big), big + r, r),
        (
            "a dome on a floor",
            sphere(-0.004, big),
            ((big + r).powi(2) - 0.006f64.powi(2)).sqrt(),
            r,
        ),
    ];
    for (name, support, ring, height) in cases {
        let at = |t: f64| Point3::new(ring * t.cos(), ring * t.sin(), height);
        let d = BlendDescription {
            form: BlendForm::Ball,
            supports: [
                BlendSupport {
                    surface: plane.clone(),
                    side: Along,
                },
                BlendSupport {
                    surface: support,
                    side: Along,
                },
            ],
            length: r,
            witness: at(0.3),
        };
        for end in [StretchEnd::Closes, StretchEnd::At(at(4.0))] {
            let stretch = SpineStretch {
                start: at(0.0),
                along: Y,
                end,
            };
            let fit = fit_to(&d, &stretch, EPS).unwrap_or_else(|e| panic!("{name}: {e}"));
            let held = certifies(&d, &fit, EPS).unwrap();
            for i in 0..200 {
                let u = f64::from(i) / 199.0;
                for v in [0.0, 0.2, 0.7, 1.0] {
                    let p = fit.eval(u, v);
                    let off = (p.x.hypot(p.y) - ring).hypot(p.z - height) - r;
                    assert!(off.abs() <= held.hull_sup, "{name}: {off} at ({u}, {v})");
                }
            }
            let last = fit.eval(1.0, 0.0);
            let turned = last.y.atan2(last.x).rem_euclid(TAU);
            let want = if matches!(end, StretchEnd::Closes) {
                0.0
            } else {
                4.0
            };
            let off = (turned - want).sin().abs();
            assert!(off <= 1e-9, "{name}: ends at {turned}");
        }
    }
    // A chamfer of a post's edge on a floor, whose floor foot is straight
    // out and whose post foot is straight up: the cone between two rings.
    let at = |t: f64| Point3::new(big * t.cos(), big * t.sin(), 0.0);
    let d = BlendDescription {
        form: BlendForm::Chamfer,
        supports: [
            BlendSupport {
                surface: plane,
                side: Along,
            },
            BlendSupport {
                surface: cylinder(Z, X, big),
                side: Against,
            },
        ],
        length: r,
        witness: at(0.0),
    };
    let stretch = SpineStretch {
        start: at(0.0),
        along: Y,
        end: StretchEnd::Closes,
    };
    let fit = fit_to(&d, &stretch, EPS).unwrap();
    let held = certifies(&d, &fit, EPS).unwrap();
    for i in 0..200 {
        let (p, q) = (
            fit.eval(f64::from(i) / 200.0, 0.0),
            fit.eval(f64::from(i) / 200.0, 1.0),
        );
        assert!((p.x.hypot(p.y) - (big - r)).abs().max(p.z.abs()) <= held.feet_sup[0]);
        assert!((q.x.hypot(q.y) - big).abs().max((q.z - r).abs()) <= held.feet_sup[1]);
    }
}

/// Two planes' band runs straight, where no support has a radius to size
/// the march by.
#[test]
fn two_planes_fit_over_an_open_stretch() {
    use NormalSide::Along;
    let plane = |n, u| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, u),
    };
    for (form, start) in [
        (BlendForm::Ball, Point3::new(0.001, 0.001, 0.0)),
        (BlendForm::Chamfer, Point3::new(0.0, 0.0, 0.0)),
    ] {
        let d = BlendDescription {
            form,
            supports: [
                BlendSupport {
                    surface: plane(X, Y),
                    side: Along,
                },
                BlendSupport {
                    surface: plane(Y, X),
                    side: Along,
                },
            ],
            length: 0.001,
            witness: start,
        };
        let stretch = SpineStretch {
            start,
            along: Z,
            end: StretchEnd::At(start + Z * 0.05),
        };
        let fit = fit_to(&d, &stretch, 1e-9).unwrap_or_else(|e| panic!("{form:?}: {e}"));
        certifies(&d, &fit, 1e-9).unwrap();
        assert!((fit.eval(1.0, 0.0).z - 0.05).abs() <= 1e-12);
    }
}

/// What names no band refuses by name.
#[test]
fn a_description_of_no_band_refuses_typed() {
    let (_, d, stretch) = witnesses()[2].clone();
    let refused = |d: &BlendDescription<f64>| fit_to(d, &stretch, 1e-6).unwrap_err();
    for length in [0.0, -0.001, f64::NAN, f64::INFINITY] {
        let e = refused(&BlendDescription {
            length,
            ..d.clone()
        });
        assert!(
            matches!(
                e,
                BlendFitError::Description(BlendDescriptionError::Length { .. })
            ),
            "{length}: {e:?}"
        );
    }
    let e = refused(&BlendDescription {
        length: 0.010,
        ..d.clone()
    });
    assert!(
        matches!(
            e,
            BlendFitError::Description(BlendDescriptionError::NoRoom { support: 0, .. })
        ),
        "{e:?}"
    );
    let mut stretched = d.clone();
    stretched.supports[1].surface = Surface::Spheroid {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X),
        radii: geom::SpheroidRadii::fixture(0.010, 0.012, Tol::witness()),
    };
    let e = refused(&stretched);
    assert!(
        matches!(
            e,
            BlendFitError::Description(BlendDescriptionError::Support {
                support: 1,
                kind: geom::SurfaceKind::Spheroid
            })
        ),
        "{e:?}"
    );
    let (_, d, stretch) = witnesses()[3].clone();
    let e = fit_to(
        &BlendDescription {
            length: 0.0061,
            ..d
        },
        &stretch,
        1e-6,
    )
    .unwrap_err();
    assert!(
        matches!(
            e,
            BlendFitError::Description(BlendDescriptionError::NoRoom { support: 1, .. })
        ),
        "{e:?}"
    );
}

/// One fit of `d`'s band through `legs`, each from one spine angle to
/// another, joined at triple knots.
fn joined(d: &BlendDescription<f64>, legs: &[(f64, f64)]) -> NurbsSurface<f64> {
    let (band, exact) = (Band::of(d).unwrap(), Exact::of(d));
    let params: Vec<f64> = (0..=48).map(|k| f64::from(k) / 48.0).collect();
    #[allow(clippy::cast_precision_loss)]
    let of = |k: usize, u: f64| (k as f64 + u) / legs.len() as f64;
    let (mut knots, mut control, mut weights) = (vec![0.0; 4], Vec::new(), Vec::new());
    for (k, (from, to)) in legs.iter().enumerate() {
        let points: Vec<_> = (0..=40)
            .map(|i| exact.spine(from + (to - from) * f64::from(i) / 40.0))
            .collect();
        let guide = Guide::Open(Box::new(
            geom::curves::NurbsCurve3::interpolate(&points, 3).unwrap(),
        ));
        let leg = guide.fit(&band, &params).unwrap().unwrap();
        let held = leg.knot_values_u().values();
        knots.extend(held[4..held.len() - 4].iter().map(|u| of(k, *u)));
        let last = k + 1 == legs.len();
        knots.extend(vec![of(k, 1.0); if last { 4 } else { 3 }]);
        let skip = if k == 0 {
            0
        } else {
            leg.knot_values_v().structure().control_count()
        };
        control.extend_from_slice(&leg.control()[skip..]);
        weights.extend_from_slice(&leg.weights()[skip..]);
    }
    let across = match d.form {
        BlendForm::Ball => 3,
        BlendForm::Chamfer => 2,
    };
    if exact
        .spine(legs[0].0)
        .distance(exact.spine(legs[legs.len() - 1].1))
        < 1e-9
    {
        let tail = control.len() - across;
        for j in 0..across {
            control[tail + j] = control[j];
            weights[tail + j] = weights[j];
        }
    }
    let ku = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
    let kv = geom_core::spline::KnotVector::bezier(across - 1, (0.0, 1.0)).unwrap();
    NurbsSurface::new(ku, kv, control, weights).unwrap()
}

/// **A fit that turns back at a triple knot does not certify**, though
/// its every section is right: the closed one goes half way round and
/// home by the same way, and the band beyond is as far from it as the
/// blend is wide. One that only has such a knot does certify. *Breaks if*
/// the cells are each held to one direction and not all to the same one.
#[test]
fn a_fit_that_turns_back_at_a_triple_knot_does_not_certify() {
    const EPS: f64 = 1e-6;
    for (name, d, _) in witnesses() {
        for (legs, certified) in [
            (&[(0.0, 2.0), (2.0, 4.0)][..], true),
            (&[(0.0, 3.0), (3.0, TAU)][..], true),
            (&[(0.0, 2.0), (2.0, 0.0)][..], false),
            (&[(0.0, 2.0), (2.0, 1.0)][..], false),
            (&[(0.0, 2.0), (2.0, 1.0), (1.0, 3.0)][..], false),
        ] {
            let fit = joined(&d, legs);
            let report = read(&d, &fit);
            assert!(report.certificate.hull_sup <= EPS, "{name}, {legs:?}");
            let unproved = (!certified).then_some(BlendLimb::Turn);
            assert_eq!(report.unproved, unproved, "{name}, {legs:?}");
        }
        let half = joined(&d, &[(0.0, 2.0), (2.0, 0.0)]);
        assert!(half.eval(0.0, 0.0).same_bits(half.eval(1.0, 0.0)), "{name}");
        let beyond = Exact::of(&d).at(4.0, 0.5);
        assert!(
            nearest(beyond, 1.0, |u, v| half.eval(u, v)) > 1e-3,
            "{name}"
        );
    }
}

/// **A chamfer whose edge turns within a few setbacks certifies**: the
/// spine point square to the feet is a zero of an equation whose own
/// gradient turns with the edge. *Breaks if* that solve leaves the turn
/// out, so that it closes in too slowly or not at all.
#[test]
fn a_chamfer_long_beside_its_edges_bend_certifies() {
    use NormalSide::{Against, Along};
    let hole = crossing(BlendForm::Chamfer, (0.010, 0.003), [Against, Along], 0.0015);
    let outer = crossing(BlendForm::Chamfer, (0.010, 0.003), [Along, Along], 0.0015);
    let lean = |sides| crossing_at(20.0, BlendForm::Chamfer, (0.010, 0.004), sides, 0.0005);
    let shallow = lean([Against, Along]);
    let steep = lean([Along, Along]);
    for (name, (d, stretch), eps) in [
        ("a hole's", hole.clone(), 1e-6),
        ("a hole's", hole, 1e-9),
        ("a boss's", outer.clone(), 1e-6),
        ("a boss's", outer, 1e-9),
        ("a leaning hole's", shallow, 1e-6),
        ("a leaning boss's", steep, 1e-6),
    ] {
        let fit = fit_to(&d, &stretch, eps).unwrap_or_else(|e| panic!("{name}, {eps}: {e}"));
        certifies(&d, &fit, eps).unwrap_or_else(|e| panic!("{name}, {eps}: {e}"));
    }
}

/// **A band too sharp for the first round's stations is fitted by later
/// ones**: a hole nearly as wide as its shaft, whose spine all but meets
/// itself, and holes that lean. *Breaks if* a round that makes no spline,
/// or beside which no spine is found, is taken for an answer, or two such
/// rounds for a fit that has stopped improving.
#[test]
fn a_band_too_sharp_for_the_first_round_is_refined() {
    use NormalSide::{Against, Along};
    let ball = BlendForm::Ball;
    let near = |small| crossing(ball, (0.011, small), [Against, Along], 0.001);
    let lean = |a| crossing_at(a, ball, (0.010, 0.004), [Along, Along], 0.0005);
    let wide = |a| crossing_at(a, ball, (0.010, 0.006), [Along, Along], 0.0008);
    for (name, (d, stretch)) in [
        ("8.9 mm through 11 mm", near(0.0089)),
        ("spines 0.9999 alike", near(0.008_999)),
        ("10 degrees", lean(10.0)),
        ("5 degrees", lean(5.0)),
        ("2 degrees", lean(2.0)),
        ("10 mm and 6 mm at 4 degrees", wide(4.0)),
        ("10 mm and 6 mm at 2 degrees", wide(2.0)),
    ] {
        let fit = fit_to(&d, &stretch, 1e-6).unwrap_or_else(|e| panic!("{name}: {e}"));
        certifies(&d, &fit, 1e-6).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

/// **A request that no fit could answer is refused by its own name**, in
/// words about the request: a witness on the branch and off the stretch,
/// and a stretch whose ends are one point to the tolerance, which is how
/// a closed one asked for as open looks. *Breaks if* either is left for
/// the certificate to refuse, which knows neither the stretch nor that
/// nothing is stored yet.
#[test]
fn a_request_that_no_fit_answers_is_refused_by_name() {
    const EPS: f64 = 1e-6;
    for (name, d, stretch) in witnesses() {
        let exact = Exact::of(&d);
        let from_to = |a: f64, b: f64| SpineStretch {
            start: exact.spine(a),
            along: exact.spine(a + 1e-3) - exact.spine(a),
            end: StretchEnd::At(exact.spine(b)),
        };
        let e = fit_to(&d, &from_to(1.0, 2.0), EPS).unwrap_err();
        let want = (exact.spine(1.0) - exact.spine(0.0)).norm();
        assert!(
            matches!(e, BlendFitError::WitnessOff { away } if (away - want).abs() <= 1e-6),
            "{name}: {e:?}"
        );
        assert!(!e.to_string().contains("stored"), "{e}");
        let start = SpineStretch {
            end: StretchEnd::At(stretch.start),
            ..stretch
        };
        for whole in [start, from_to(0.0, TAU - 5e-5)] {
            let e = fit_to(&d, &whole, EPS).unwrap_err();
            assert!(
                matches!(e, BlendFitError::EndsMeet { gap, .. } if gap <= EPS),
                "{name}: {e:?}"
            );
        }
        // Past the tolerance, the same stretch is an open band.
        let open = fit_to(&d, &from_to(0.0, TAU - 1e-3), EPS);
        let open = open.unwrap_or_else(|e| panic!("{name}: {e}"));
        certifies(&d, &open, EPS).unwrap();
    }
}

/// **A shallow arc that runs back past its first foot does not certify.**
/// The two planes are 0.045 radians apart, so the whole arc is a quarter
/// of ε high and no point of the fit is far from the ball's circle; only
/// the cover sees that it overruns the foot. *Breaks if* the cover is
/// dropped.
#[test]
fn a_shallow_arc_past_its_foot_does_not_certify() {
    use NormalSide::Along;
    const EPS: f64 = 1e-6;
    let (r, turn) = (0.001, 0.045f64);
    let plane = |n| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, Y),
    };
    let start = Point3::new(r * (0.5 * turn).tan(), 0.0, r);
    let d = BlendDescription {
        form: BlendForm::Ball,
        supports: [Z, X * turn.sin() + Z * turn.cos()].map(|n| BlendSupport {
            surface: plane(n),
            side: Along,
        }),
        length: r,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Y,
        end: StretchEnd::At(start + Y * 0.01),
    };
    let fit = fit_to(&d, &stretch, EPS).unwrap();
    let past = restated(&fit, |s| {
        let (p, q, w) = (s[0].0, s[2].0, s[1].1);
        vec![s[0], ((p + (p - q) * 0.3) * w, w), s[2]]
    });
    let (foot, other) = (past.eval(0.5, 0.0), past.eval(0.5, 1.0));
    let across = (other - foot).normalize();
    let over = (0..=100)
        .map(|k| -(past.eval(0.5, f64::from(k) / 100.0) - foot).dot(across))
        .fold(0.0, f64::max);
    assert!(over >= 2.0 * EPS, "{over}");
    let e = certifies(&d, &past, EPS).unwrap_err();
    assert_eq!(
        e,
        BlendCertError::Unproved {
            limb: BlendLimb::Cover
        }
    );
}

/// **An end section bowed along the spine does not certify.** Inside a
/// stretch such a section lies on the ones beside it, and at an open end
/// there are none: the band's last arc has no point of the fit near its
/// middle. *Breaks if* the tilt is dropped, or charged as if it were
/// always taken up by the sections beside it.
#[test]
fn an_end_section_bowed_along_the_spine_does_not_certify() {
    const EPS: f64 = 1e-6;
    let (_, d, stretch) = witnesses()[0].clone();
    let exact = Exact::of(&d);
    let open = SpineStretch {
        end: StretchEnd::At(exact.spine(1.0)),
        ..stretch
    };
    let fit = fit_to(&d, &open, EPS / 4.0).unwrap();
    let back = (exact.spine(0.999) - exact.spine(1.0)).normalize();
    let mut control = fit.control().to_vec();
    let middle = control.len() - 2;
    control[middle] = control[middle] + back * 20e-6;
    let bowed = NurbsSurface::new(
        fit.knot_values_u().clone(),
        fit.knot_values_v().clone(),
        control,
        fit.weights().to_vec(),
    )
    .unwrap();
    let bare = nearest(exact.at(1.0, 0.5), 1.0, |u, v| bowed.eval(u, v));
    assert!(bare >= 4.0 * EPS, "{bare}");
    let e = certifies(&d, &bowed, EPS).unwrap_err();
    assert!(matches!(e, BlendCertError::Bound { .. }), "{e:?}");
}

/// How far the band reaches towards the centre that its spine bends
/// about, at most, as a share of the way: from 1 on, neighbouring sections
/// meet there and the band folds.
fn reach_to_the_bends_centre(band: &Band, guide: &Guide) -> f64 {
    let share = |u: f64| {
        let (x, _) = guide.at(u);
        let [a, b] = &band.supports;
        let (n, m) = (a.normal(x), b.normal(x));
        let t = n.cross(m);
        let along = t.normalize();
        // The tangent n × m turns as its two normals do.
        let turning = a.turn(x, along).cross(m) + n.cross(b.turn(x, along));
        let bend = (turning - along * turning.dot(along)) * (1.0 / t.norm());
        let feet = guide.station(band, u).unwrap().feet;
        feet.into_iter()
            .map(|p| (p - x).dot(bend))
            .fold(f64::NEG_INFINITY, f64::max)
    };
    (0..4096)
        .map(|k| share(f64::from(k) / 4096.0))
        .fold(f64::NEG_INFINITY, f64::max)
}

/// **A hole beside its shaft's axis has its chamfer**: 12.2 mm through
/// 31 mm in radius, 9.2 mm off the axis and 65.6 degrees to it. *Breaks
/// if* a solve that has come down to rounding is not known to have
/// finished, which loses the edge partway round. The numbers are written
/// out because the solve creeps so at two in five of the offsets next to
/// this one, and not at rounded ones.
#[test]
fn a_hole_beside_its_shafts_axis_has_its_chamfer() {
    let (shaft, hole) = (0.031_035_786_914_705_852_f64, 0.012_183_938_877_174_552);
    let (off, degrees) = (0.009_198_828_651_076_8, 65.560_745_142_456_07_f64);
    let axis = X * degrees.to_radians().sin() + Z * degrees.to_radians().cos();
    let up = X * -axis.z + Z * axis.x;
    // Where the plane through the hole's axis, square to `y`, meets both.
    let x = (shaft * shaft - off * off).sqrt();
    let along = (x - up.x * hole) / axis.x;
    let start = Point3::new(0.0, off, 0.0) + axis * along + up * hole;
    let surface = Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, off, 0.0), axis, up),
        radius: geom::Radius::fixture(hole, Tol::witness()),
    };
    let d = BlendDescription {
        form: BlendForm::Chamfer,
        supports: [
            BlendSupport {
                surface,
                side: NormalSide::Along,
            },
            BlendSupport {
                surface: cylinder(Z, X, shaft),
                side: NormalSide::Against,
            },
        ],
        length: 0.000_649_079_872_837_147_8,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Y,
        end: StretchEnd::Closes,
    };
    let fit = fit_to(&d, &stretch, 1e-6).unwrap();
    certifies(&d, &fit, 1e-6).unwrap();
}

/// **A solve whose steps go on shrinking ends once they move nothing**:
/// one coordinate at rest a metre out, and another that closes in on
/// zero by halves. *Breaks if* a solve ends only at a step that is no
/// shorter than the last, which these never take.
#[test]
fn a_solve_ends_where_its_steps_are_lost() {
    let start = Point3::new(1.0, 0.0, 1e-7);
    let end = newton(start, 1.0, 1.0, |x| Z * (x.z * -0.5)).unwrap();
    assert!(end.z.abs() <= f64::EPSILON, "{end:?}");
}

/// **A part of a few tolerances has its blend**: a crossing of two
/// cylinders of 1 mm at a tolerance of 0.1 mm, and one of 30 and 15 µm at
/// 1 µm. *Breaks if* a place that a round cannot read is given up because
/// its sections are within the tolerance of each other, as those of so
/// small a part are from the first, however much the band turns between
/// them.
#[test]
fn a_part_of_a_few_tolerances_has_its_blend() {
    use NormalSide::Along;
    for (degrees, form, radii, length, eps) in [
        (20.0, BlendForm::Chamfer, (1e-3, 0.999e-3), 5e-5, 1e-4),
        (6.0, BlendForm::Ball, (3e-5, 1.5e-5), 6e-6, 1e-6),
    ] {
        let (d, s) = crossing_at(degrees, form, radii, [Along, Along], length);
        let fit = fit_to(&d, &s, eps).unwrap_or_else(|e| panic!("{radii:?}: {e}"));
        certifies(&d, &fit, eps).unwrap();
    }
}

/// **A band that folds where it cannot be read is refused by that place,
/// and at once**: a chamfer long beside the bend of a shallow crossing.
/// *Breaks if* a round that cannot be read is refined there until some
/// limit, which says neither where nor why.
#[test]
fn a_band_that_folds_is_refused_where_it_folds() {
    use NormalSide::Against;
    let small = 0.003_372;
    let (d, s) = crossing_at(
        9.05,
        BlendForm::Chamfer,
        (0.010, small),
        [Against, Against],
        0.1275 * small,
    );
    let band = Band::of(&d).unwrap();
    let guide = Guide::follow(&band, &s, 1e-6).unwrap();
    assert!(reach_to_the_bends_centre(&band, &guide) > 1.0);
    let e = fit_to(&d, &s, 1e-6).unwrap_err();
    assert!(matches!(e, BlendFitError::Unreadable { .. }), "{e:?}");
}

/// **No ordinary crossing is refused**: a sweep of cylinders of ratio 0.1
/// to 0.95 that cross at 8 to 90 degrees, both forms, on all sides. The
/// march and the sections are asked of every one, and the fit of one in
/// forty.
///
/// One refusal is allowed, and to the fit alone: that it cannot be read
/// at some place, for a band that folds. There the point halfway between
/// the two feet can stand at the centre that the spine bends about, and
/// the plane square to the spine through it is not one plane. *Breaks if*
/// a solve that has come down to rounding is not known to have finished,
/// which happens at a spine point near a coordinate plane, one crossing in
/// a hundred.
#[test]
fn no_ordinary_crossing_is_refused() {
    use NormalSide::{Against, Along};
    let mut z = 0x0123_4567_u64;
    let mut random = move || {
        z ^= z << 13;
        z ^= z >> 7;
        z ^= z << 17;
        #[allow(clippy::cast_precision_loss)]
        let x = (z >> 11) as f64 / (1_u64 << 53) as f64;
        x
    };
    let params: Vec<f64> = (0..=32).map(|k| f64::from(k) / 32.0).collect();
    let mut refused = Vec::new();
    let (mut asked, mut fitted) = (0, 0);
    while asked < 1200 {
        let small = 0.010 * (0.1 + 0.85 * random());
        let degrees = 8.0 + 82.0 * random();
        let length = small * (0.02 + 0.13 * random());
        let form = [BlendForm::Ball, BlendForm::Chamfer][usize::from(random() < 0.5)];
        let sides = [(); 2].map(|()| [Along, Against][usize::from(random() < 0.5)]);
        let level = |side| if side == Along { length } else { -length };
        // Past this the small cylinder's spine sheet is no longer inside
        // the big one's, and the two do not cross in one loop about `x`.
        let inside = 0.010 + level(sides[0]) > 1.002 * (small + level(sides[1]));
        if form == BlendForm::Ball && !inside {
            continue;
        }
        asked += 1;
        let (d, s) = crossing_at(degrees, form, (0.010, small), sides, length);
        let case = format!("{form:?} {sides:?} {small} {degrees} {length}");
        let band = Band::of(&d).unwrap();
        let guide = match Guide::follow(&band, &s, 1e-6) {
            Ok(guide) => guide,
            Err(e) => {
                refused.push(format!("march {case}: {e:?}"));
                continue;
            }
        };
        if let Err(e) = guide.fit(&band, &params) {
            refused.push(format!("sections {case}: {e:?}"));
        }
        if asked % 40 != 0 {
            continue;
        }
        match fit_to(&d, &s, 1e-6) {
            Ok(fit) => {
                fitted += 1;
                certifies(&d, &fit, 1e-6).unwrap();
            }
            Err(BlendFitError::Unreadable { .. })
                if reach_to_the_bends_centre(&band, &guide) >= 1.0 => {}
            Err(e) => refused.push(format!("fit {case}: {e:?}")),
        }
    }
    assert!(
        refused.is_empty(),
        "{}:\n{}",
        refused.len(),
        refused.join("\n")
    );
    assert!(fitted >= 25, "{fitted}");
}
