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
use super::spine::{Band, Guide};
use super::{BlendFitError, BlendLimb, SpineStretch, StretchEnd, certify_blend, fit_to};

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
    (big, small): (f64, f64),
    sides: [NormalSide; 2],
    length: f64,
) -> (BlendDescription<f64>, SpineStretch<f64>) {
    let sign = |s: NormalSide| if s == NormalSide::Along { 1.0 } else { -1.0 };
    let at = |k: usize| match form {
        BlendForm::Ball => sign(sides[k]) * length,
        BlendForm::Chamfer => 0.0,
    };
    let start = Point3::new(big + at(0), 0.0, small + at(1));
    let description = BlendDescription {
        form,
        supports: [
            BlendSupport {
                surface: cylinder(Z, X, big),
                side: sides[0],
            },
            BlendSupport {
                surface: cylinder(X, Z, small),
                side: sides[1],
            },
        ],
        length,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Vec3::new(0.0, 1.0, 0.0),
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
fn nearest(p: Point3<f64>, turn: f64, at: impl Fn(f64, f64) -> Point3<f64>) -> f64 {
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
    best.0
}

fn read(d: &BlendDescription<f64>, fit: &NurbsSurface<f64>) -> Report {
    measure(&Band::of(d).unwrap(), fit).expect("the fit has a band's shape")
}

fn certifies(
    d: &BlendDescription<f64>,
    fit: &NurbsSurface<f64>,
    tolerance: f64,
) -> Result<BlendCertificate, BlendFitError> {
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
    assert!(matches!(e, BlendFitError::Bound { .. }), "{e:?}");
    let held = read(&d, &slipped).certificate;
    assert!(
        held.feet_sup[0] >= off_foot && held.feet_sup[1] <= EPS / 4.0,
        "{held:?}"
    );
}

/// **A fillet whose edges are right and whose arc is wrong does not
/// certify**: its middle control point weighs too much, which bulges it
/// off its circle. *Breaks if* the distance from the circle is left out
/// of the section's error. An arc tilted along the spine is no such fit:
/// to first order it lies on the sections beside it. Nor is one that
/// fails the cover alone: an arc that does not run over the angle between
/// its ends leaves the circle by the arc's own height.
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
        assert!(matches!(e, BlendFitError::Bound { .. }), "{name}: {e:?}");
    }
}

/// The closed fit of a chamfer through the feet `at` gives at `n` angles
/// in even steps round.
fn closed_chamfer(n: u32, at: impl Fn(f64) -> [Point3<f64>; 2]) -> NurbsSurface<f64> {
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
            BlendFitError::Unproved {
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
            guide.fit(&band, &params).unwrap()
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
        assert!(matches!(e, BlendFitError::Length { .. }), "{length}: {e:?}");
    }
    let e = refused(&BlendDescription {
        length: 0.010,
        ..d.clone()
    });
    assert!(
        matches!(e, BlendFitError::NoRoom { support: 0, .. }),
        "{e:?}"
    );
    let mut cone = d.clone();
    cone.supports[1].surface = Surface::Torus {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Z, X),
        ring: geom::RingTorus::fixture(0.010, 0.001, Tol::witness()),
    };
    let e = refused(&cone);
    assert!(
        matches!(
            e,
            BlendFitError::Support {
                support: 1,
                kind: geom::SurfaceKind::Torus
            }
        ),
        "{e:?}"
    );
    let (_, d, stretch) = witnesses()[3].clone();
    let e = fit_to(
        &BlendDescription {
            length: 0.0043,
            ..d
        },
        &stretch,
        1e-6,
    )
    .unwrap_err();
    assert!(
        matches!(e, BlendFitError::NoRoom { support: 1, .. }),
        "{e:?}"
    );
}
