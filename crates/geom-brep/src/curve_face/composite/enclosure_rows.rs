//! **The ring composite's bracket encloses the model's root**, held
//! against the root found in exact rational arithmetic: the carrier's
//! point at a dyadic parameter (de Boor's algorithm over the rationals)
//! and the surface's residual there, each computed exactly from the
//! `f64` data the model holds. The rows run at the run's ε.

#![allow(clippy::unwrap_used, clippy::panic)]

use geom::{NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Bounds, Interval, Point3, Tol, Vec3};

use crate::curve_face::{Each, Held, Place, Proposal, StoreRefusal};
use crate::curve_pair::Span;
use crate::exact_q::Q;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn unit(v: Vec3<f64>) -> Vec3<f64> {
    v * (1.0 / v.norm())
}

/// A fixture: what it is, the surface, the carrier and the span read.
struct Fx {
    label: String,
    surface: Surface<f64>,
    net: NurbsCurve3<f64>,
    span: (f64, f64),
}

fn net(
    degree: usize,
    knots: Vec<f64>,
    control: Vec<Point3<f64>>,
    weights: Vec<f64>,
) -> NurbsCurve3<f64> {
    NurbsCurve3::new(
        KnotVector::clamped(knots, degree).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// A Bézier carrier of `degree` that is the straight segment from `a`
/// to `b`, its parameter `t ∈ [0, 1]` linear along it.
fn segment(degree: usize, a: Point3<f64>, b: Point3<f64>) -> NurbsCurve3<f64> {
    let mut k = vec![0.0; degree + 1];
    k.extend(vec![1.0; degree + 1]);
    #[allow(clippy::cast_precision_loss)]
    let control = (0..=degree)
        .map(|i| a + (b - a) * (i as f64 / degree as f64))
        .collect();
    net(degree, k, control, vec![1.0; degree + 1])
}

fn ground() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    }
}

/// A surface of `kind` through `p` with outward normal `n` there.
fn through(kind: &str, p: Point3<f64>, n: Vec3<f64>, size: (f64, f64)) -> Surface<f64> {
    let n = unit(n);
    let helper = if n.z.abs() < 0.9 {
        Vec3::unit_z()
    } else {
        Vec3::unit_x()
    };
    let a = unit(n.cross(helper));
    let tol = Tol::witness();
    match kind {
        "plane" => Surface::Plane {
            frame: geom::Frame::new(p, n, a),
        },
        "cylinder" => Surface::Cylinder {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, tol),
        },
        "sphere" => Surface::Sphere {
            frame: geom::Frame::new(p - n * size.0, a, n),
            radius: geom::Radius::fixture(size.0, tol),
        },
        "torus" => Surface::Torus {
            frame: geom::Frame::new(p - n * (size.0 + size.1), a, n),
            ring: geom::RingTorus::fixture(size.0, size.1, tol),
        },
        _ => panic!("kind"),
    }
}

/// `net` crossing a surface of `kind` at `t`, the surface's normal there
/// at the sine `sin` to the carrier.
fn crossing_at(
    label: &str,
    kind: &str,
    size: (f64, f64),
    sin: f64,
    net: NurbsCurve3<f64>,
    t: f64,
) -> Fx {
    let p = net.eval(t);
    let h = 1e-6;
    let d = unit(net.eval(t + h) - net.eval(t - h));
    let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    Fx {
        label: label.to_owned(),
        surface: through(kind, p, d * sin + side * (1.0f64 - sin * sin).sqrt(), size),
        net,
        span: (0.0, 1.0),
    }
}

fn sign(q: &Q) -> i8 {
    let zero = Q::of(0.0);
    match (q.le(&zero), zero.le(q)) {
        (true, true) => 0,
        (true, false) => -1,
        _ => 1,
    }
}

/// The carrier's point at `t`, exactly: de Boor's algorithm on the
/// homogeneous net, over the rationals.
fn point(net: &NurbsCurve3<f64>, t: f64) -> [Q; 3] {
    let kv = net.knot_values();
    let p = kv.degree();
    let knots: Vec<f64> = kv.values().to_vec();
    let n = net.control().len();
    // The span `k` with `knots[k] ≤ t < knots[k + 1]`, the last one at
    // the domain's end.
    let k = (p..n).rev().find(|&k| knots[k] <= t).unwrap();
    let k = if k == n { n - 1 } else { k };
    let q = |x: f64| Q::of(x);
    let mut d: Vec<[Q; 4]> = (0..=p)
        .map(|j| {
            let i = k - p + j;
            let (c, w) = (net.control()[i], net.weights()[i]);
            let w = q(w);
            [q(c.x).mul(&w), q(c.y).mul(&w), q(c.z).mul(&w), w]
        })
        .collect();
    let t = q(t);
    for r in 1..=p {
        for j in (r..=p).rev() {
            let i = k - p + j;
            let (a, b) = (q(knots[i]), q(knots[i + p + 1 - r]));
            let alpha = t.sub(&a).div(&b.sub(&a));
            let one_minus = Q::of(1.0).sub(&alpha);
            d[j] = core::array::from_fn(|c| d[j - 1][c].mul(&one_minus).add(&d[j][c].mul(&alpha)));
        }
    }
    let [x, y, z, w] = d[p].clone();
    [x.div(&w), y.div(&w), z.div(&w)]
}

fn dot(a: &[Q; 3], b: &[Q; 3]) -> Q {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1])).add(&a[2].mul(&b[2]))
}

fn exact(v: Vec3<f64>) -> [Q; 3] {
    [Q::of(v.x), Q::of(v.y), Q::of(v.z)]
}

/// **The sign of the surface's residual at the carrier's point at `t`**,
/// exactly, as `crate::implicit_residual` writes it on the model's data:
/// its frame's origin and axis as stored, its radii as stored.
pub(super) fn exact_side(net: &NurbsCurve3<f64>, surface: &Surface<f64>, t: f64) -> i8 {
    let p = point(net, t);
    let local = |origin: Point3<f64>| {
        let o = exact(origin - Point3::origin());
        let q: [Q; 3] = core::array::from_fn(|k| p[k].sub(&o[k]));
        q
    };
    let axial = |origin: Point3<f64>, axis: Vec3<f64>| {
        let q = local(origin);
        let a = exact(axis);
        let h = dot(&q, &a);
        let w: [Q; 3] = core::array::from_fn(|k| q[k].sub(&a[k].mul(&h)));
        (h, dot(&w, &w))
    };
    match surface {
        Surface::Plane { frame } => sign(&axial(frame.origin(), frame.axis()).0),
        Surface::Cylinder { frame, radius, .. } => {
            let (_, rho2) = axial(frame.origin(), frame.axis());
            let r = Q::of(radius.get());
            sign(&rho2.sub(&r.mul(&r)))
        }
        Surface::Sphere { frame, radius, .. } => {
            let q = local(frame.origin());
            let r = Q::of(radius.get());
            sign(&dot(&q, &q).sub(&r.mul(&r)))
        }
        Surface::Torus { frame, .. } => {
            let (major, minor) = surface.revolved_radii();
            let (h, rho2) = axial(frame.origin(), frame.axis());
            let (big, small) = (Q::of(major), Q::of(minor));
            // `(ρ − R)² + h² − r² = S − 2Rρ`, `S = ρ² + h² + R² − r²`:
            // negative where `S ≤ 0`, else the sign of `S² − 4R²ρ²`.
            let s = rho2
                .add(&h.mul(&h))
                .add(&big.mul(&big))
                .sub(&small.mul(&small));
            if sign(&s) <= 0 {
                -1
            } else {
                let four_r2 = Q::of(4.0).mul(&big).mul(&big);
                sign(&s.mul(&s).sub(&four_r2.mul(&rho2)))
            }
        }
        _ => panic!("no exact residual written for this surface"),
    }
}

/// The fixtures: straight Bézier pieces against planes, rings thin and
/// far, a cylinder a kilometre across, at sines from `10⁻³` to `0.7`; a
/// crossing on and beside an interior knot; curved rational carriers; a
/// crossing thirty zero bands from either end of the span; and crossings
/// near parameter zero.
fn fixtures() -> Vec<Fx> {
    let zero = band().zero();
    let mut out = Vec::new();
    for sin in [1e-2, 1e-3, 0.7] {
        let t_star = 0.3;
        let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
        out.push(Fx {
            label: format!("plane sin={sin}"),
            surface: ground(),
            net: segment(
                3,
                Point3::origin() - d * t_star,
                Point3::origin() + d * (1.0 - t_star),
            ),
            span: (0.0, 1.0),
        });
    }
    for (major, minor, sin) in [
        (100.0, 0.1, 1e-3),
        (100.0, 0.1, 1e-2),
        (100.0, 0.01, 1e-2),
        (10.0, 0.01, 1e-2),
        (2.0, 0.5, 1e-2),
        (2.0, 0.5, 0.7),
    ] {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let ring = Surface::Torus {
            frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
            ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * (major + minor) * sin.min(0.1);
        out.push(Fx {
            label: format!("torus {major}x{minor} sin={sin}"),
            surface: ring,
            net: segment(3, q - d * (0.37 * len), q + d * (0.63 * len)),
            span: (0.0, 1.0),
        });
    }
    for sin in [1e-2, 1e-3] {
        let radius = 1000.0;
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-radius, 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let d = unit(Vec3::new(sin, (1.0f64 - sin * sin).sqrt(), 0.0));
        let len = 0.5 * radius * sin;
        out.push(Fx {
            label: format!("cylinder 1km sin={sin}"),
            surface: wall,
            net: segment(
                3,
                Point3::origin() - d * (0.37 * len),
                Point3::origin() + d * (0.63 * len),
            ),
            span: (0.0, 1.0),
        });
    }
    // A cubic B-spline with an interior knot at ½, its two pieces of
    // unequal speed, its height over the ground `0.3·(t − ½ − δ)`.
    for delta_bands in [0.0, 30.0, -30.0] {
        let delta = delta_bands * zero / 2.4;
        let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
        let greville = [0.0, 1.0 / 6.0, 0.5, 5.0 / 6.0, 1.0];
        let (xs, ys) = ([0.0, 0.1, 0.5, 2.0, 6.0], [0.0, 0.3, -0.2, 0.4, 0.0]);
        let control = (0..5)
            .map(|i| Point3::new(xs[i], ys[i], 0.3 * (greville[i] - 0.5 - delta)))
            .collect();
        out.push(Fx {
            label: format!("knot, the crossing {delta_bands} zero bands along"),
            surface: ground(),
            net: net(3, knots, control, vec![1.0; 5]),
            span: (0.0, 1.0),
        });
    }
    // A curved rational cubic against surfaces through its point at 0.41.
    for (kind, size, sin) in [
        ("plane", (0.0, 0.0), 1e-2),
        ("plane", (0.0, 0.0), 0.8),
        ("cylinder", (1000.0, 0.0), 1e-2),
        ("cylinder", (1000.0, 0.0), 0.8),
        ("sphere", (500.0, 0.0), 1e-2),
    ] {
        let control = [
            (0.0, 0.0, 0.0),
            (1.0, 2.0, 0.5),
            (3.0, -1.0, 1.5),
            (4.0, 1.0, 0.2),
        ]
        .iter()
        .map(|&(x, y, z)| Point3::new(x, y, z))
        .collect();
        let curve = net(
            3,
            vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
            control,
            vec![1.0, 0.7, 1.3, 1.0],
        );
        out.push(crossing_at(
            &format!("curved rational {kind} sin={sin}"),
            kind,
            size,
            sin,
            curve,
            0.41,
        ));
    }
    // A crossing thirty zero bands from either end of the span.
    let sin = 1e-2;
    let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
    let line = segment(3, Point3::origin() - d * 0.37, Point3::origin() + d * 0.63);
    for (end, span) in [
        ("start", (0.37 - 30.0 * zero, 1.0)),
        ("stop", (0.0, 0.37 + 30.0 * zero)),
    ] {
        out.push(Fx {
            label: format!("a crossing thirty zero bands from the span's {end}"),
            surface: ground(),
            net: line.clone(),
            span,
        });
    }
    // Crossings near parameter zero on a kilometre segment.
    for t_star in [1e-5, 1e-7] {
        let d = unit(Vec3::new(0.6, 0.0, 0.8));
        out.push(Fx {
            label: format!("near parameter zero, t* = {t_star:e}"),
            surface: ground(),
            net: segment(
                3,
                Point3::origin() - d * (1e3 * t_star),
                Point3::origin() + d * (1e3 * (1.0 - t_star)),
            ),
            span: (0.0, 1.0),
        });
    }
    out
}

/// The fixture at the scalar of `lift`: its carrier and surface.
fn at<T: crate::ScalarLanes>(fx: &Fx, lift: &dyn Fn(f64) -> T) -> (geom::Curve3<T>, Surface<T>) {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()))
        .map_scalar(geom_core::lift::Stated(lift));
    (
        carrier,
        fx.surface.map_scalar(geom_core::lift::Stated(lift)),
    )
}

/// What the table proposes on the fixture's span at the scalar of
/// `lift`: each crossing's place, the carrier and the surface.
fn proposed<T: crate::ScalarLanes>(
    fx: &Fx,
    lift: &dyn Fn(f64) -> T,
) -> (Vec<Place<T>>, geom::Curve3<T>, Surface<T>) {
    let (carrier, surface) = at(fx, lift);
    let span = Span::new(&carrier, (lift(fx.span.0), lift(fx.span.1)));
    let found = crate::curve_face::cross(&span, &surface, band())
        .unwrap_or_else(|e| panic!("{}: the crossings are read: {e:?}", fx.label));
    assert!(
        !found.meetings.is_empty(),
        "{}: a crossing is found",
        fx.label
    );
    let places = found.meetings.iter().map(|m| m.place).collect();
    (places, carrier, surface)
}

/// **A long shallow bracket the table refuses by its reach, at `f64`**:
/// `true` where the walk closed every crossing on a band bracket that
/// lies wholly inside the span, and the table refuses it
/// `Unsettled(Reach)` and nothing else. The end reading
/// (`cross::clear_of_ends`) holds every candidate to the chord from the
/// proposed point less the bracket's arc, which a bracket wider than its
/// distance to an end does not clear although it lies inside the span
/// (the ring of 100 m by 0.1 m at sine `10⁻³` at ε `10⁻⁶`: the bracket
/// (0.159, 0.561) of the span (0, 1)). The refusal is conservative,
/// typed and honest, not a wrong answer; reading such a bracket is the
/// question of `work/scalar/a-long-shallow-bracket-inside-the-span-is-refused-by-its-reach.md`.
fn long_band_bracket_refuses_reach(fx: &Fx) -> bool {
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()));
    let span = Span::new(&carrier, fx.span);
    let Err(refusal) = crate::curve_face::cross(&span, &fx.surface, band()) else {
        return false;
    };
    // Numbers past the box: no pose reads there (`walk::lever_length`).
    let posed = |w: &crate::curve_face::Undecided<f64, crate::curve_face::CrossWhy>| {
        matches!(
            w.why,
            crate::curve_face::CrossWhy::Method {
                fault: crate::curve_pair::MeetFault::Unsettled(crate::roots::Unsettled::Meter {
                    row: "spline_composite_posed"
                }),
                ..
            }
        )
    };
    if refusal.windows.iter().all(posed) {
        assert!(
            past_the_box(fx),
            "{}: only numbers past the box refuse the pose: {refusal:?}",
            fx.label
        );
        return true;
    }
    let walked = super::method(&span, &fx.surface, band());
    let inside = !walked.held.is_empty()
        && walked.held.iter().all(|held| {
            matches!(held, Held::Composite(super::Bracket::Crossing(b, super::Closing::Band))
                if fx.span.0 < b.ends().0 && b.ends().1 < fx.span.1)
        });
    let reach = refusal.windows.iter().all(|w| {
        matches!(
            w.why,
            crate::curve_face::CrossWhy::Method {
                fault: crate::curve_pair::MeetFault::Unsettled(crate::roots::Unsettled::Reach),
                ..
            }
        )
    });
    assert!(
        inside && reach && refusal.found.is_empty(),
        "{}: at f64 the table refuses only a long band bracket inside the span, by its reach: \
         {refusal:?} {:?}",
        fx.label,
        walked.held
    );
    true
}

/// **Whether a fixture's numbers pass the session box**, per coordinate:
/// a control point's coordinate (the net's hull holds the span) plus the
/// surface's chart origin's, or the form's radius, past
/// `SESSION_BOX_EXTENT`.
fn past_the_box(fx: &Fx) -> bool {
    let box_extent = geom_core::tolerance::SESSION_BOX_EXTENT;
    let Some((origin, _)) = crate::pcurve_cache::projected::chart_frame(&fx.surface) else {
        return true;
    };
    let most = |pick: fn(&Point3<f64>) -> f64| {
        fx.net
            .control()
            .iter()
            .map(|p| pick(p).abs())
            .fold(0.0, f64::max)
            + pick(&origin).abs()
    };
    let radius = match &fx.surface {
        Surface::Cylinder { radius, .. } | Surface::Sphere { radius, .. } => radius.get(),
        Surface::Torus { .. } => fx.surface.revolved_radii().0,
        _ => 0.0,
    };
    most(|p| p.x)
        .max(most(|p| p.y))
        .max(most(|p| p.z))
        .max(radius)
        > box_extent
}

/// The bracket a proposal holds, at its outer ends.
fn outer<T: geom_core::Real>(
    place: &Place<T>,
    ends: impl Fn(T::Value, T::Value) -> (f64, f64),
) -> (f64, f64) {
    let Place::Proposed(found) = place else {
        panic!("a searched crossing is proposed");
    };
    let (lo, hi) = found.bracket();
    ends(lo, hi)
}

/// **The bracket a crossing is admitted inside encloses the model's
/// root, and the door admits the walk's own proposal.** On every
/// fixture:
///
/// - At `Interval`, on the model's own data as point intervals, the
///   exact residual at each bracket's two outer ends has opposite signs
///   (or is zero at one): the bracket holds an exact root. It is under
///   ten nanometres long along the carrier on every fixture (the form's
///   sign change held it to twelve micrometres on the thin ring). The
///   door admits the walk's proposal: it reads each end's side where the
///   walk proved it.
/// - At `f64`, whose arithmetic is real numbers by DESIGN
///   `[simple.conditioned]`, a crossing the walk posed steep has a
///   bracket of two adjacent scalars about the residual's `f64` sign
///   change (or one where it reads zero), near parameter zero too, and
///   [`Place::decide_each`] reads it at one or two scalars. Its value is
///   read as a real number, its rounding the band's headroom's, so an
///   exact root lies within the point's and the residual's rounding of
///   the numbers' size over the sine,
///   `(2d + SHORT_CHAIN_ULPS) · UNIT_ROUNDOFF · L ÷ s` along the carrier
///   (`d` the degree, `L` the production one, `walk::lever_length`): the
///   test's oracle, derived at the assertion. A crossing posed shallow has a bracket
///   on the residual's signs decided past the band, which holds an exact
///   root. The door admits the proposal inside the bracket, with the
///   bracket's length as its reach. A shallow bracket wider than its
///   distance to a span end is refused `Unsettled(Reach)` by the end
///   reading, conservatively ([`long_band_bracket_refuses_reach`]).
#[test]
fn a_crossings_bracket_encloses_the_models_root() {
    for fx in fixtures() {
        let label = &fx.label;
        let side = |t: f64| exact_side(&fx.net, &fx.surface, t);
        let speed_at = |t: f64| (fx.net.eval(t + 1e-9) - fx.net.eval(t - 1e-9)).norm() / 2e-9;

        let point = |x: f64| Interval::from_bounds(x, x);
        let (places, carrier, surface) = proposed(&fx, &point);
        let span = Span::new(&carrier, (point(fx.span.0), point(fx.span.1)));
        for place in &places {
            let (lo, hi) = outer(place, |lo: Interval, hi: Interval| (lo.lo(), hi.hi()));
            assert!(
                lo <= hi && side(lo) * side(hi) <= 0,
                "{label}: at Interval the bracket ({lo:e}, {hi:e}) holds an exact root: \
                 signs ({}, {})",
                side(lo),
                side(hi)
            );
            assert!(
                (hi - lo) * speed_at(lo) < 1e-8,
                "{label}: at Interval the bracket is {:e} m long",
                (hi - lo) * speed_at(lo)
            );
            assert!(
                place.stored(&span, &surface, band()).is_ok(),
                "{label}: at Interval the door admits the walk's own bracket: {:?}",
                place.stored(&span, &surface, band())
            );
        }

        if long_band_bracket_refuses_reach(&fx) {
            continue;
        }
        let (places, carrier, surface) = proposed(&fx, &|x| x);
        let span = Span::new(&carrier, fx.span);
        // The production `L` the pose reads (`walk::lever_length`).
        let chart = super::chart(&fx.surface, |v| v, f64::is_finite).unwrap();
        let length = super::walk::lever_length(
            &geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone())),
            fx.span,
            chart.origin,
            chart.meters,
        );
        #[allow(clippy::cast_precision_loss)]
        let degree = fx.net.knot_values().degree() as f64;
        for place in &places {
            let (lo, hi) = outer(place, |lo, hi| (lo, hi));
            let Place::Proposed(found) = place else {
                unreachable!("outer reads a proposal")
            };
            let shallow = matches!(
                found.held(),
                Held::Composite(super::Bracket::Crossing(_, super::Closing::Band))
            );
            if shallow {
                // The shallow bracket's claim is exact containment.
                assert!(
                    side(lo) * side(hi) <= 0,
                    "{label}: at f64 the shallow bracket ({lo:e}, {hi:e}) holds an exact root"
                );
            } else {
                assert!(
                    hi == lo || hi == lo.next_up(),
                    "{label}: at f64 the steep bracket is adjacent, or a zero: ({lo:e}, {hi:e})"
                );
                assert!(
                    matches!(place.decide_each(|_| true), Each::Every(v) if (1..=2).contains(&v.len())),
                    "{label}: at f64 decide_each reads one or two scalars"
                );
                // A steep value is read as a real number, its rounding
                // the band's headroom's. The `f64` residual at a parameter
                // stands from the exact one by the point's rounding and
                // the residual's: de Boor's convex combinations, `d` deep,
                // round each coordinate by at most about `2d` units of `u`
                // at its size, and the residual's own chain (the chart
                // frame's difference and turn, the form, the metre) by a
                // short chain's, `SHORT_CHAIN_ULPS` units at the size of
                // the numbers it is formed from, `L` per coordinate. The
                // residual grows at least at the sine `s` per metre, so
                // the exact root stands within
                // `(2d + SHORT_CHAIN_ULPS) · UNIT_ROUNDOFF · L ÷ s` of the
                // bracket along the carrier: the test's oracle.
                let h = 1e-6 * (fx.span.1 - fx.span.0);
                let residual = |t: f64| crate::implicit_residual(&fx.surface, fx.net.eval(t));
                let sine = ((residual(lo + h) - residual(lo - h)) / (2.0 * h)).abs() / speed_at(lo);
                let slack = (2.0 * degree + geom_core::running::SHORT_CHAIN_ULPS)
                    * geom_core::running::UNIT_ROUNDOFF
                    * length
                    / sine
                    / speed_at(lo);
                assert!(
                    side(lo - slack) * side(hi + slack) <= 0,
                    "{label}: at f64 an exact root lies within a short chain's rounding of \
                     ({lo:e}, {hi:e}), {slack:e} along"
                );
            }
            let (t, _, candidates) = place
                .stored(&span, &surface, band())
                .unwrap_or_else(|e| panic!("{label}: the door admits the proposal: {e:?}"))
                .into_parts();
            assert!(
                lo <= t && t <= hi,
                "{label}: the stored crossing {t:e} is inside the bracket"
            );
            let crate::curve_face::Candidates::Within(reach) = candidates else {
                panic!("{label}: a searched crossing states its reach");
            };
            assert!(
                reach.along() <= (hi - lo) * speed_at(lo) * 100.0 + f64::MIN_POSITIVE,
                "{label}: the reach is the bracket's length at a bound on the carrier's speed: {:e}",
                reach.along()
            );
            // From below: the reach covers the bracket, at half the
            // carrier's least speed at its ends (a zero reach is red).
            assert!(
                reach.along() >= 0.5 * (hi - lo) * speed_at(lo).min(speed_at(hi)),
                "{label}: the reach covers the bracket: {:e} for ({lo:e}, {hi:e})",
                reach.along()
            );
        }
    }
}

/// **The storing door reads the composite's sign change again.** A
/// shallow line `z = 10⁻³·(t − 0.3)` reads on the ground for a micro-unit
/// of parameter either side of its root. A bracket stated past the root,
/// both ends above the ground, holds a candidate whose point reads ON:
/// the door refuses it ([`StoreRefusal::Unbracketed`]), and a bracket
/// about the root admits the same candidate. Red where the door's
/// composite arm skips `spline_composite_stored_root_bracket`.
#[test]
fn the_door_refuses_a_composite_bracket_with_no_sign_change() {
    let line = segment(
        3,
        Point3::new(0.0, 0.0, -0.3e-3),
        Point3::new(1.0, 0.0, 0.7e-3),
    );
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(line));
    let span = Span::new(&carrier, (0.0, 1.0));
    let fixed = Band::new(1e-9, 1e-8).unwrap();
    let candidate = 0.3 + 3e-7;
    let store = |(lo, hi): (f64, f64)| {
        Place::Proposed(Proposal::stated_within(
            &carrier,
            candidate,
            super::Bracket::stated(lo, hi, 1.0),
        ))
        .stored(&span, &ground(), fixed)
    };
    assert!(
        store((0.3 - 1e-7, 0.3 + 5e-7)).is_ok(),
        "about the root: {:?}",
        store((0.3 - 1e-7, 0.3 + 5e-7))
    );
    assert!(
        matches!(
            store((0.3 + 1e-7, 0.3 + 5e-7)),
            Err(StoreRefusal::Unbracketed(None))
        ),
        "past the root: {:?}",
        store((0.3 + 1e-7, 0.3 + 5e-7))
    );
}

/// **A walk's bracket is held as the walk minted it**: the composite's
/// crossings each hold a [`super::Bracket::Crossing`], and a span end
/// read as the meeting holds its own parameter
/// ([`super::Bracket::End`]).
#[test]
fn a_span_end_on_the_surface_is_its_own_bracket() {
    // The shallow line ending on the ground: its end is the meeting.
    let line = segment(3, Point3::new(0.0, 0.0, -1e-3), Point3::new(1.0, 0.0, 0.0));
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(line));
    let span = Span::new(&carrier, (0.0, 1.0));
    let walked = super::method(&span, &ground(), band());
    assert!(
        matches!(&walked.held[..], [Held::Composite(super::Bracket::End(t, _))] if *t == 1.0),
        "the end is the meeting: {:?}",
        walked.held
    );
}

/// **A steep near end whose residual reads the far side is the end's
/// meeting.** A straight cubic crosses a cylinder of a metre's radius at
/// a sine of `10⁻²` at `t = 0.37` (posed steep: `L ÷ s` about 140 against
/// the box), and the span starts 195 float steps before that: within the
/// band of the crossing. The form, read at the
/// start, is on the near side of its change, so the walk locates a
/// crossing on the start's piece; the residual, read at the start, is
/// already on the far side, so it has no change on the piece. The start
/// reads ON, and the meeting is the start's own, its parameter the
/// span's. Red where that reading is a refusal of the piece
/// ([`crate::roots::Unsettled::Meter`]).
#[test]
fn a_near_end_whose_residual_reads_the_far_side_is_the_ends_meeting() {
    let fixed = Band::new(1e-9, 1e-8).unwrap();
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let q = Point3::new(0.13, -0.27, 0.41);
    let line = segment(3, q - d * (0.37 * 0.5), q + d * (0.63 * 0.5));
    let fx = crossing_at("near end", "cylinder", (1.0, 0.0), 1e-2, line.clone(), 0.37);
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(line));
    let mut start = 0.37f64;
    for _ in 0..195 {
        start = start.next_down();
    }
    let span = Span::new(&carrier, (start, 1.0));
    let walked = super::method(&span, &fx.surface, fixed);
    assert!(
        walked.windows.is_empty()
            && matches!(&walked.held[..], [Held::Composite(super::Bracket::End(t, _))] if *t == start),
        "the start is the meeting: {:?} {:?}",
        walked.held,
        walked.windows
    );
}

/// **The six fixtures of the shallow-root question hold the model's
/// root**: the crossings one review measured standing bands from the
/// stored root at `f64` while the stated reach was about zero. Rebuilt
/// from the PR's own fixtures (a 1 km cylinder at sines `10⁻²` and
/// `10⁻³`, a 100 × 0.1 ring at `10⁻³`, at ε `10⁻¹²`) and from that
/// review's in-box fixtures (a 1 km sphere at `10⁻³`, a 1 km cylinder at
/// `10⁻⁴` and `10⁻⁵`, at the default ε). Each the door answers, it
/// answers with a bracket holding the exact root (the exact residual's
/// signs at its two ends are opposite) and the stored value inside it.
/// The two cylinders whose chart origin stands a kilometre off read
/// numbers past the box per coordinate (`walk::lever_length`, its origin
/// term), and refuse the pose's meter; the cylinder at `10⁻⁵` refuses its
/// long bracket's reach ([`long_band_bracket_refuses_reach`]). Red where
/// `L` drops the chart origin's term: the two then place.
#[test]
fn the_shallow_fixtures_hold_the_models_root() {
    let fine = Band::new(1e-12, 1e-11).unwrap();
    let default = Band::new(1e-9, 1e-8).unwrap();
    let cylinder = |sin: f64| {
        let radius = 1000.0;
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(-radius, 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let d = unit(Vec3::new(sin, (1.0f64 - sin * sin).sqrt(), 0.0));
        let len = 0.5 * radius * sin;
        (
            wall,
            segment(
                3,
                Point3::origin() - d * (0.37 * len),
                Point3::origin() + d * (0.63 * len),
            ),
        )
    };
    let ring = |sin: f64| {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let surface = Surface::Torus {
            frame: geom::Frame::new(q - e1 * 100.1, n, e1),
            ring: geom::RingTorus::fixture(100.0, 0.1, Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * 100.1 * sin;
        (
            surface,
            segment(3, q - d * (0.37 * len), q + d * (0.63 * len)),
        )
    };
    // The review's in-box recipe: a straight cubic through `q`, the
    // surface's normal there at the sine to it.
    let inbox = |kind: &str, sin: f64| {
        let q = Point3::new(0.13, -0.27, 0.41);
        let d = unit(Vec3::new(0.61, 0.33, -0.2));
        let side = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
        let n = d * sin + side * (1.0f64 - sin * sin).sqrt();
        let len = 0.5 * 1000.0 * sin;
        (
            through(kind, q, n, (1000.0, 0.0)),
            segment(3, q - d * (0.37 * len), q + d * (0.63 * len)),
        )
    };
    // What each answers: placed, or the refusal it is owed.
    let (placed, posed, reach) = (None, Some("posed"), Some("reach"));
    let fixtures = [
        (
            "cylinder 1 km, sine 1e-3, ε 1e-12",
            fine,
            cylinder(1e-3),
            posed,
        ),
        (
            "cylinder 1 km, sine 1e-2, ε 1e-12",
            fine,
            cylinder(1e-2),
            posed,
        ),
        (
            "torus 100 × 0.1, sine 1e-3, ε 1e-12",
            fine,
            ring(1e-3),
            placed,
        ),
        (
            "sphere 1 km, sine 1e-3",
            default,
            inbox("sphere", 1e-3),
            placed,
        ),
        (
            "cylinder 1 km, sine 1e-4",
            default,
            inbox("cylinder", 1e-4),
            placed,
        ),
        (
            "cylinder 1 km, sine 1e-5",
            default,
            inbox("cylinder", 1e-5),
            reach,
        ),
    ];
    for (label, band, (surface, net), owed) in fixtures {
        let side = |t: f64| exact_side(&net, &surface, t);
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (0.0, 1.0));
        let answer = crate::curve_face::cross(&span, &surface, band);
        let refused = answer.as_ref().err().map(|refusal| {
            let fault = |w: &crate::curve_face::Undecided<f64, crate::curve_face::CrossWhy>| match w
                .why
            {
                crate::curve_face::CrossWhy::Method {
                    fault:
                        crate::curve_pair::MeetFault::Unsettled(crate::roots::Unsettled::Meter {
                            row: "spline_composite_posed",
                        }),
                    ..
                } => "posed",
                crate::curve_face::CrossWhy::Method {
                    fault: crate::curve_pair::MeetFault::Unsettled(crate::roots::Unsettled::Reach),
                    ..
                } => "reach",
                _ => "other",
            };
            refusal.windows.iter().map(fault).collect::<Vec<_>>()
        });
        assert!(
            match (&refused, owed) {
                (None, None) => true,
                (Some(kinds), Some(owed)) => kinds.iter().all(|k| *k == owed),
                _ => false,
            },
            "{label}: owed {owed:?}, answered {answer:?}"
        );
        let Ok(found) = answer else {
            continue;
        };
        let [meeting] = &found.meetings[..] else {
            panic!("{label}: one meeting: {:?}", found.meetings);
        };
        let Place::Proposed(proposal) = meeting.place else {
            panic!("{label}: proposed");
        };
        let (lo, hi) = proposal.bracket();
        let (t, _, _) = meeting
            .place
            .stored(&span, &surface, band)
            .unwrap_or_else(|e| panic!("{label}: stored: {e:?}"))
            .into_parts();
        assert!(
            lo <= t && t <= hi && side(lo) * side(hi) <= 0,
            "{label}: the bracket ({lo:e}, {hi:e}) holds the exact root and the stored {t:e}: \
             exact signs ({}, {})",
            side(lo),
            side(hi)
        );
    }
}

/// A cylinder of radius `R` about the `z` axis, and a circle of the
/// same radius in the plane `z = 0` whose centre stands `d` off the
/// axis, carried from angle `from` to `to` (radians, about its own
/// centre) on two rational quadratic spans: the circle crosses the
/// cylinder where `cos φ = d ÷ 2R`, at the sine `d ÷ R` or so. The
/// residual's terms stand at `R²` and its slope at `R · d`.
fn offset_circle(radius: f64, d: f64, (from, to): (f64, f64)) -> (Surface<f64>, NurbsCurve3<f64>) {
    let wall = Surface::Cylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    };
    let half = (to - from) / 4.0;
    let at = |phi: f64, r: f64| Point3::new(d + r * phi.cos(), r * phi.sin(), 0.0);
    let control = vec![
        at(from, radius),
        at(from + half, radius / half.cos()),
        at(from + 2.0 * half, radius),
        at(from + 3.0 * half, radius / half.cos()),
        at(to, radius),
    ];
    let weights = vec![1.0, half.cos(), 1.0, half.cos(), 1.0];
    (
        wall,
        net(
            2,
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
            control,
            weights,
        ),
    )
}

/// **The slope's verdict is read only where its own pose holds**
/// (`walk::slope_lever`). A circle crossing a cylinder of 800 m at
/// the shallow sine `d ÷ R`, read with a zero of `2·10⁻¹³` m: the slope
/// row's terms stand at `R²`, its least coefficient at `R · d`. Where
/// `d` keeps the lever within the box, the crossing is placed, its
/// bracket holding the exact root. Where the lever is past the box, the
/// monotone verdict is not read: the span is a window, its fault the
/// pose's meter ([`crate::roots::Unsettled::Meter`]), and the same holds
/// of the circle carried round to cross twice. `Interval` reads its
/// proved signs with no pose (an enclosure holds its own rounding):
/// where it answers, its bracket holds the exact root.
#[test]
fn a_slope_verdict_past_its_lever_is_a_window() {
    use std::f64::consts::PI;
    let band = Band::new(2e-13, 1e-12).unwrap();
    let once = (PI / 3.0, 3.0 * PI / 4.0);
    let twice = (PI / 3.0, 7.0 * PI / 4.0);
    let read = |label: &str, (surface, net): (Surface<f64>, NurbsCurve3<f64>)| {
        let side = |t: f64| exact_side(&net, &surface, t);
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
        let span = Span::new(&carrier, (0.0, 1.0));
        let at_f64 = crate::curve_face::cross(&span, &surface, band);
        let lift = |v: f64| Interval::from_bounds(v, v);
        let wide_carrier = carrier.map_scalar(geom_core::lift::Stated(&lift));
        let wide_surface = surface.map_scalar(geom_core::lift::Stated(&lift));
        let wide_span = Span::new(&wide_carrier, (lift(0.0), lift(1.0)));
        let at_interval = crate::curve_face::cross(&wide_span, &wide_surface, band);
        let holds = |label: &str, lo: f64, hi: f64| {
            assert!(
                side(lo) * side(hi) <= 0,
                "{label}: the bracket ({lo:e}, {hi:e}) holds the exact root"
            );
        };
        let placed = at_f64.as_ref().ok().map(|found| {
            let [meeting] = &found.meetings[..] else {
                panic!("{label}: one meeting: {:?}", found.meetings);
            };
            let (lo, hi) = outer(&meeting.place, |lo, hi| (lo, hi));
            holds(label, lo, hi);
        });
        // `Interval` reads its proved signs with no pose: where it
        // answers, its bracket holds the root.
        if let Ok(found) = &at_interval {
            let [meeting] = &found.meetings[..] else {
                panic!("{label}: one meeting at Interval: {:?}", found.meetings);
            };
            let (lo, hi) = outer(&meeting.place, |lo: Interval, hi: Interval| {
                (lo.lo(), hi.hi())
            });
            holds(label, lo, hi);
        }
        fn posed_refusal(r: &impl std::fmt::Debug) -> bool {
            format!("{r:?}").contains("spline_composite_posed")
        }
        (
            placed.is_some(),
            at_f64.as_ref().err().is_some_and(posed_refusal),
        )
    };
    assert_eq!(
        read("inside", offset_circle(800.0, 1e-9, once)),
        (true, false),
        "inside its lever the shallow crossing is placed"
    );
    assert_eq!(
        read("past", offset_circle(800.0, 1e-11, once)),
        (false, true),
        "past its lever the slope's verdict is a window"
    );
    assert_eq!(
        read("twice, past", offset_circle(800.0, 1e-11, twice)),
        (false, true),
        "a double crossing past its lever is the same window"
    );
}

/// **Numbers past the box read no pose** (`walk::lever_length`): a
/// cylinder and a sphere a thousand kilometres across, a straight cubic
/// crossing each at a sine of `10⁻⁴` about a point near the world's
/// origin, at ε `10⁻¹²` and `2·10⁻¹³`. The form's radius alone passes
/// the session box, so a sign decided past the band is read on numbers
/// that round past the headroom: one review found band brackets there
/// whose two ends read the same exact side, the root up to `6·10⁵` bands
/// outside. At `f64` each refuses the pose's meter
/// (`spline_composite_posed`) over the span; at `Interval` the proved
/// signs decide or refuse, and where they answer, the bracket holds the
/// exact root.
#[test]
fn numbers_past_the_box_read_no_pose() {
    let q = Point3::new(0.13, -0.27, 0.41);
    let d = unit(Vec3::new(0.61, 0.33, -0.2));
    let side_dir = unit(d.cross(Vec3::new(0.1, 0.9, 0.3)));
    let sin = 1e-4;
    let n = d * sin + side_dir * (1.0f64 - sin * sin).sqrt();
    for kind in ["cylinder", "sphere"] {
        for zero in [1e-12, 2e-13] {
            let band = Band::new(zero, 10.0 * zero).unwrap();
            let surface = through(kind, q, n, (1.0e6, 0.0));
            let len = 10.0;
            let net = segment(3, q - d * (0.37 * len), q + d * (0.63 * len));
            let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net.clone()));
            let span = Span::new(&carrier, (0.0, 1.0));
            let answer = crate::curve_face::cross(&span, &surface, band);
            assert!(
                matches!(&answer, Err(refusal) if refusal.found.is_empty() && refusal.windows.iter().all(|w| matches!(
                    w.why,
                    crate::curve_face::CrossWhy::Method {
                        fault: crate::curve_pair::MeetFault::Unsettled(crate::roots::Unsettled::Meter {
                            row: "spline_composite_posed"
                        }),
                        ..
                    }
                ))),
                "{kind}, ε {zero:e}: no pose reads past the box: {answer:?}"
            );
            let lift = |v: f64| Interval::from_bounds(v, v);
            let wide = carrier.map_scalar(geom_core::lift::Stated(&lift));
            let wide_surface = surface.map_scalar(geom_core::lift::Stated(&lift));
            let wide_span = Span::new(&wide, (lift(0.0), lift(1.0)));
            if let Ok(found) = crate::curve_face::cross(&wide_span, &wide_surface, band) {
                for meeting in &found.meetings {
                    let (lo, hi) = outer(&meeting.place, |lo: Interval, hi: Interval| {
                        (lo.lo(), hi.hi())
                    });
                    assert!(
                        exact_side(&net, &surface, lo) * exact_side(&net, &surface, hi) <= 0,
                        "{kind}, ε {zero:e}: at Interval the bracket holds the exact root"
                    );
                }
            }
        }
    }
}

/// **A two-piece arm that refuses windows both pieces.** A cubic B-spline
/// along a straight line at a sine of `10⁻³` to a plane, its knot at
/// `½`, the piece before the knot a tenth of the line, crosses the plane
/// a fifth of a zero band before the knot's point, so the walk reads the
/// crossing at the knot's arm over both pieces. The line stands two
/// kilometres off the world's origin, past the box, so the arm's pose
/// refuses (`spline_composite_posed`, forced): its window holds the run
/// it read, both pieces, and the root with it. Red where the window is
/// the piece after the knot alone.
#[test]
fn a_knot_arm_that_refuses_windows_both_pieces() {
    let sin = 1e-3;
    let zero = 1e-9;
    let band = Band::new(zero, 10.0 * zero).unwrap();
    let d = Vec3::new((1.0f64 - sin * sin).sqrt(), 0.0, sin);
    let o = Point3::new(2000.0, 0.0, 0.0);
    let control: Vec<Point3<f64>> = [0.0, 0.05, 0.1, 0.6, 1.0]
        .iter()
        .map(|&s| o + d * s)
        .collect();
    let knotted = net(
        3,
        vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0],
        control,
        vec![1.0; 5],
    );
    let knot = knotted.eval(0.5);
    let height = knot.z - 0.2 * zero;
    let ground = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(knot.x, knot.y, height),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
    };
    let (mut lo, mut hi) = (0.0f64, 1.0f64);
    for _ in 0..200 {
        let c = 0.5 * (lo + hi);
        if knotted.eval(c).z < height {
            lo = c;
        } else {
            hi = c;
        }
    }
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(knotted));
    let span = Span::new(&carrier, (0.0, 1.0));
    let answer = crate::curve_face::cross(&span, &ground, band);
    assert!(
        matches!(&answer, Err(refusal) if refusal.found.is_empty()
            && refusal.windows.iter().any(|w| w.window.0 <= lo && lo <= w.window.1 && w.window.0 < 0.5)),
        "the window holds both pieces and the root {lo}: {answer:?}"
    );
}

/// **The composite's refusals that remain, each typed, each holding
/// what it refuses.**
///
/// - The curved rational cubic against a kilometre's cylinder at a sine
///   of `10⁻⁵`, at a zero of `10⁻⁹`, crosses it twice `3·10⁻⁵` apart
///   near `t = 0.41` (the cylinder bends back over the carrier): within
///   the band's reach of each other, the form cannot part them, and the
///   walk windows the two as a touch (`spline_composite_past_the_band`).
///   The window holds both crossings, which a zero of `10⁻¹²` places.
/// - A ring of 100 m by 0.1 m crossed at a sine of `10⁻⁵`: the slope's
///   verdict is past its own lever (`walk::slope_lever`), and the span
///   is the pose's meter (`spline_composite_posed`) at both zeros.
///
/// Numbers past the box are [`numbers_past_the_box_read_no_pose`]'s, and
/// a long band bracket's reach [`long_band_bracket_refuses_reach`]'s.
#[test]
fn the_composites_remaining_refusals_hold_what_they_refuse() {
    use crate::curve_face::CrossWhy;
    use crate::curve_pair::MeetFault;
    let control: Vec<Point3<f64>> = [
        (0.0, 0.0, 0.0),
        (1.0, 2.0, 0.5),
        (3.0, -1.0, 1.5),
        (4.0, 1.0, 0.2),
    ]
    .iter()
    .map(|&(x, y, z)| Point3::new(x, y, z))
    .collect();
    let curve = net(
        3,
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        control,
        vec![1.0, 0.7, 1.3, 1.0],
    );
    let fx = crossing_at(
        "curved rational cylinder sin=1e-5",
        "cylinder",
        (1000.0, 0.0),
        1e-5,
        curve,
        0.41,
    );
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(fx.net.clone()));
    let span = Span::new(&carrier, (0.0, 1.0));
    let fine = crate::curve_face::cross(&span, &fx.surface, Band::new(1e-12, 1e-11).unwrap())
        .unwrap_or_else(|e| panic!("at 1e-12 the crossings are read: {e:?}"));
    let twins: Vec<f64> = fine
        .meetings
        .iter()
        .map(|m| m.place.value())
        .filter(|t| (t - 0.41).abs() < 1e-3)
        .collect();
    assert_eq!(twins.len(), 2, "two crossings by 0.41: {twins:?}");
    let coarse = crate::curve_face::cross(&span, &fx.surface, Band::new(1e-9, 1e-8).unwrap());
    assert!(
        matches!(&coarse, Err(refusal) if refusal.windows.iter().any(|w| matches!(
            w.why,
            CrossWhy::Method { fault: MeetFault::Touch(_), .. }
        ) && twins.iter().all(|&t| w.window.0 <= t && t <= w.window.1))),
        "at 1e-9 a touch window holds both crossings {twins:?}: {coarse:?}"
    );
    let ring = |major: f64, minor: f64, sin: f64| {
        let n = unit(Vec3::new(0.3, 0.5, 0.81));
        let e1 = unit(n.cross(Vec3::unit_z()));
        let e2 = n.cross(e1);
        let q = Point3::new(0.1, 0.2, 0.3);
        let surface = Surface::Torus {
            frame: geom::Frame::new(q - e1 * (major + minor), n, e1),
            ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
        };
        let d = unit(e2 * (1.0f64 - sin * sin).sqrt() + e1 * sin);
        let len = 0.5 * (major + minor) * sin;
        (
            surface,
            segment(3, q - d * (0.37 * len), q + d * (0.63 * len)),
        )
    };
    for zero in [1e-9, 1e-12] {
        let (surface, net) = ring(100.0, 0.1, 1e-5);
        let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
        let span = Span::new(&carrier, (0.0, 1.0));
        let answer =
            crate::curve_face::cross(&span, &surface, Band::new(zero, 10.0 * zero).unwrap());
        assert!(
            matches!(&answer, Err(refusal) if refusal.windows.iter().all(|w| matches!(
                w.why,
                CrossWhy::Method {
                    fault: MeetFault::Unsettled(crate::roots::Unsettled::Meter {
                        row: "spline_composite_posed"
                    }),
                    ..
                }
            ))),
            "zero {zero:e}: the slope's pose refuses: {answer:?}"
        );
    }
}
