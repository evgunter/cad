//! Review probes (k3): an oracle of its own for the spheroid wall. Not for
//! the PR.

use core::f64::consts::{FRAC_PI_2, PI, TAU};

use geom::Surface;
use geom_core::{Ellipse2, RigidMotion, UnitVec2, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

use super::*;
use crate::swept::{Placing, SweptKind, placed_segment_spec};

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A sketch rigid motion: local (r, z) to sketch. `z` runs along the angle
/// `t` from +y; r is z turned -90 degrees; `flip` puts the profile at
/// r < 0 of an axis written the other way.
#[derive(Clone, Copy, Debug)]
struct Pose {
    t: f64,
    o: (f64, f64),
}
impl Pose {
    fn z(self) -> (f64, f64) {
        (-self.t.sin(), self.t.cos())
    }
    fn r(self) -> (f64, f64) {
        (self.t.cos(), self.t.sin())
    }
    fn at(self, r: f64, z: f64) -> Point2<f64> {
        let (a, b) = (self.r(), self.z());
        Point2::new(
            self.o.0 + r * a.0 + z * b.0,
            self.o.1 + r * a.1 + z * b.1,
        )
    }
}

/// The ellipse in local coordinates about (0, 0): principal direction the
/// `q`th quarter from r̂.
fn oval(p: Pose, a: f64, c: f64, q: usize, sweep: f64) -> Ellipse2<f64> {
    let mut principal = UnitVec2::of_angle(p.t);
    for _ in 0..q {
        principal = principal.quarter_turn();
    }
    let (semi_u, semi_v) = if q % 2 == 0 { (a, c) } else { (c, a) };
    Ellipse2 {
        centre: p.at(0.0, 0.0),
        principal,
        semi_u,
        semi_v,
        sweep,
    }
}

#[derive(Clone, Copy, Debug)]
enum Shape {
    Half,
    Zone,
    Bowl,
    /// An outer block whose side is bitten by the ellipse, material outside.
    Waist,
}

/// The loop drawn: local polygon for the oracle's inside test, and the
/// loop. `cw` draws it the other way round. `side` = -1 mirrors to r < 0.
fn drawn(
    shape: Shape,
    p: Pose,
    a: f64,
    c: f64,
    q: usize,
    cw: bool,
    side: f64,
) -> (ProfileLoop<f64>, Vec<(f64, f64)>) {
    // Each vertex (r, z) at side +1, and the leaving segment: None a line,
    // Some((e0, e1)) the anomalies (from r̂ to ẑ) at side +1.
    let pt = |e: f64| (a * e.cos(), c * e.sin());
    let list: Vec<((f64, f64), Option<(f64, f64)>)> = match shape {
        Shape::Half => vec![
            ((0.0, -c), Some((-FRAC_PI_2, FRAC_PI_2))),
            ((0.0, c), None),
        ],
        Shape::Zone => {
            let (e0, e1) = (-0.9, 0.5);
            let (p0, p1) = (pt(e0), pt(e1));
            let w = 0.3 * p0.0.min(p1.0);
            vec![
                (p0, Some((e0, e1))),
                (p1, None),
                ((w, p1.1), None),
                ((w, p0.1), None),
            ]
        }
        Shape::Bowl => vec![
            // block under the ellipse centre, bitten from the top
            ((0.0, -c), None),
            ((0.0, -2.0 * c), None),
            ((2.0 * a, -2.0 * c), None),
            ((2.0 * a, 0.0), None),
            ((a, 0.0), Some((0.0, -FRAC_PI_2))),
        ],
        Shape::Waist => {
            let (e0, e1) = (0.8, -0.6);
            let (p0, p1) = (pt(e0), pt(e1));
            vec![
                (p0, Some((e0, e1))),
                (p1, None),
                ((3.0 * a, p1.1), None),
                ((3.0 * a, p0.1), None),
            ]
        }
    };
    // `list` is counterclockwise for side +1 in every shape but as checked
    // by nothing: validation canonicalizes.
    let n = list.len();
    let mut poly = Vec::new();
    for (v, seg) in &list {
        poly.push((side * v.0, v.1));
        if let Some((e0, e1)) = seg {
            for k in 1..500 {
                let e = e0 + (e1 - e0) * f64::from(k) / 500.0;
                let x = pt(e);
                poly.push((side * x.0, x.1));
            }
        }
    }
    let mut chain = Vec::new();
    let seg_of = |s: &Option<(f64, f64)>, back: bool| match s {
        None => Segment::Line,
        Some((e0, e1)) => {
            let mut d = e1 - e0;
            if back {
                d = -d;
            }
            Segment::Ellipse(oval(p, a, c, q, d * side))
        }
    };
    if cw {
        for k in (0..n).rev() {
            let v = list[(k + 1) % n].0;
            chain.push((p.at(side * v.0, v.1), seg_of(&list[k].1, true)));
        }
    } else {
        for (v, s) in &list {
            chain.push((p.at(side * v.0, v.1), seg_of(s, false)));
        }
    }
    (RawLoop::new(chain), poly)
}

fn inside(poly: &[(f64, f64)], x: (f64, f64)) -> bool {
    let mut odd = false;
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        if (a.1 > x.1) != (b.1 > x.1) {
            let r = a.0 + (x.1 - a.1) * (b.0 - a.0) / (b.1 - a.1);
            if x.0 < r {
                odd = !odd;
            }
        }
    }
    odd
}

fn planes() -> Vec<SketchPlane<f64>> {
    let tilted = RigidMotion::gram_schmidt(
        Point3::new(3.0, -7.0, 11.0),
        Vec3::new(0.6, 0.3, -0.7),
        Vec3::new(0.1, 0.9, 0.4),
        ClearanceDecision::LineAxial,
        band(),
    )
    .unwrap();
    vec![SketchPlane::xy(), SketchPlane::from_frame(tilted)]
}

/// Claim 1, 2, 7: the wall against the arc turned by hand.
#[test]
fn k3_oracle() {
    let mut walls = 0;
    let mut worst = 0.0f64;
    for plane in planes() {
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (0.1, 1.0), (1.0, 0.1), (10.0, 1.0), (1.0, 10.0)] {
            for shape in [Shape::Half, Shape::Zone, Shape::Bowl, Shape::Waist] {
                for q in 0..4 {
                    for cw in [false, true] {
                        for side in [1.0, -1.0] {
                            for heading in [1.0, -1.0] {
                                for (t, o) in [(0.0, (0.0, 0.0)), (0.7, (2.0, -5.0)), (4.0, (-30.0, 12.0))] {
                                    for rev in [
                                        Revolution::Full,
                                        Revolution::Partial(2.0),
                                        Revolution::Partial(-0.8),
                                        Revolution::Partial(5.0),
                                    ] {
                                        let case = format!(
                                            "{a} {c} {shape:?} q{q} cw{cw} side{side} head{heading} t{t} {rev:?}"
                                        );
                                        let p = Pose { t, o };
                                        let (lp, poly) = drawn(shape, p, a, c, q, cw, side);
                                        let vp = Profile::new(plane, vec![lp])
                                            .validate(tol())
                                            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                        let z = p.z();
                                        let origin = p.at(0.0, 0.37);
                                        let axis = RevolveAxis {
                                            origin,
                                            dir: Vec2::new(heading * z.0, heading * z.1) * 3.0,
                                        };
                                        let got = Classified::of(&vp, axis, rev, tol())
                                            .unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                        // by hand: the axis in space
                                        let o3 = plane.to_world(p.at(0.0, 0.0));
                                        let z3 = plane.to_world(p.at(0.0, 1.0)) - o3;
                                        let r3 = (plane.to_world(p.at(1.0, 0.0)) - o3) * side;
                                        let y3 = z3.cross(r3);
                                        let mut found = 0;
                                        for (seg, wall) in got.loops[0].iter().zip(&got.classes[0].walls) {
                                            let axis::WallClass::Wall { kind, sense } = wall else { continue };
                                            let SweptKind::Ellipse(arc) = seg.kind.get() else { continue };
                                            found += 1;
                                            let s = surfaces::wall_surface(kind, seg, &got.frame);
                                            let Surface::Spheroid { frame, radii } = &s else { panic!("{case}") };
                                            // The chart's axis is the authored heading, its seam toward the profile.
                                            assert!((frame.axis() - z3 * heading).norm() < 1e-13, "{case} axis");
                                            assert!((frame.u_ref() - r3).norm() < 1e-13, "{case} seam");
                                            let size = a.max(c);
                                            let far = 1e-14 * (size + 40.0);
                                            // forward: arc points turned lie on it
                                            for k in 0..=12 {
                                                let f = f64::from(k) / 12.0;
                                                let q2 = arc.ellipse.point_from(seg.a, f);
                                                let w3 = plane.to_world(q2) - o3;
                                                let (r, h) = (w3.dot(r3), w3.dot(z3));
                                                assert!(r > -1e-12);
                                                for th in [0.0, 1.0, 2.5, -2.0] {
                                                    let x = o3 + (r3 * th.cos() + y3 * th.sin()) * r + z3 * h;
                                                    // chart coordinates by hand
                                                    let d = x - frame.origin();
                                                    let hh = d.dot(frame.axis().into());
                                                    let (du, dv) = (d.dot(frame.u_ref().into()), d.dot(frame.v_ref().into()));
                                                    let rr = du.hypot(dv);
                                                    let v = (hh / c).atan2(rr / a);
                                                    let u = dv.atan2(du);
                                                    let back = s.eval(u, v);
                                                    let off = (back - x).norm();
                                                    worst = worst.max(off);
                                                    assert!(off < far, "{case}: {off} at {k}");
                                                    // the material side
                                                    if k > 0 && k < 12 {
                                                        let nn = s.normal(u, v) * if sense.same_sense() { 1.0 } else { -1.0 };
                                                        let step = 1e-3 * a.min(c);
                                                        let loc = |y: Point3<f64>| {
                                                            let w = y - o3;
                                                            let h = w.dot(z3);
                                                            let r = (w - z3 * h).norm();
                                                            (side * r, h)
                                                        };
                                                        assert!(!inside(&poly, loc(x + nn * step)), "{case}: outward is inside, k {k}");
                                                        assert!(inside(&poly, loc(x - nn * step)), "{case}: inward is outside, k {k}");
                                                    }
                                                }
                                            }
                                            assert_eq!((radii.equatorial_radius(), radii.polar_radius()), (a, c));
                                            // backward: chart points are at the ellipse's level
                                            for i in 0..7 {
                                                for j in 0..7 {
                                                    let x = s.eval(f64::from(i), -FRAC_PI_2 + PI * f64::from(j) / 6.0);
                                                    let w = x - o3;
                                                    let h = w.dot(z3);
                                                    let r = (w - z3 * h).norm();
                                                    let l = (r / a).hypot(h / c);
                                                    assert!((l - 1.0).abs() < far / a.min(c), "{case}: level {l}");
                                                }
                                            }
                                            // The poles: chart v=+π/2 is toward the heading.
                                            let north = s.eval(0.0, FRAC_PI_2) - o3;
                                            assert!((north - z3 * (heading * c)).norm() < far * 4.0, "{case} north");
                                            // The placed meridian, near and far.
                                            let near = Placing::from(got.frame.motion);
                                            for (place, th) in [
                                                (near, 0.0),
                                                (Placing::turned(got.frame.motion, got.frame.origin3, got.frame.axis, 0.9).unwrap(), 0.9),
                                            ] {
                                                let spec = placed_segment_spec(seg, place, place.point(seg.a), tol());
                                                for k in 0..=10 {
                                                    let f = f64::from(k) / 10.0;
                                                    let at = spec.carrier.eval(f * spec.param_end);
                                                    let want = place.point(arc.ellipse.point_from(seg.a, f));
                                                    assert!((at - want).norm() < 4.0 * far, "{case} meridian {th} {k}: {}", (at - want).norm());
                                                }
                                                let end = spec.carrier.eval(spec.param_end);
                                                assert!((end - place.point(seg.b)).norm() < 4.0 * far, "{case} end");
                                            }
                                        }
                                        assert_eq!(found, 1, "{case}");
                                        walls += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("k3_oracle: {walls} walls, worst {worst:e}");
}

/// Claim 3: the lever against the sup distance the tilt moves the locus,
/// and pointwise.
#[test]
fn k3_lever_bounds_the_tilt() {
    let mut tight = 0.0f64;
    for (a, c) in [(1.0, 0.1), (0.1, 1.0), (1.0, 0.999), (3.0, 3.0), (1.0, 1e-4), (2.0, 5.0)] {
        for phi in [1e-1, 1e-2, 1e-3, 1e-5] {
            let lever = f64::max(a, c) * f64::sin(phi);
            let mut hausdorff = 0.0f64;
            let mut point = 0.0f64;
            for k in 0..20_000 {
                let e = TAU * f64::from(k) / 20_000.0;
                // support difference = Hausdorff of convex bodies
                let h = |t: f64| (a * t.cos()).hypot(c * t.sin());
                hausdorff = hausdorff.max((h(e) - h(e + phi)).abs());
                let (x, y) = (a * e.cos(), c * e.sin());
                let (u, v) = (x * phi.cos() - y * phi.sin(), x * phi.sin() + y * phi.cos());
                point = point.max((u - x).hypot(v - y));
            }
            tight = tight.max(hausdorff / lever);
            println!("a {a} c {c} phi {phi:e}: hausdorff/lever {:.4} point/lever {:.6}", hausdorff / lever, point / lever);
            assert!(hausdorff <= lever * (1.0 + 1e-9), "{a} {c} {phi}");
        }
    }
    println!("tightest {tight}");
}

fn say(got: &Result<Classified<f64>, RevolveError>) -> String {
    match got {
        Ok(g) => {
            let kinds: Vec<_> = g.classes[0]
                .walls
                .iter()
                .map(|w| match w {
                    axis::WallClass::OnAxis => "axis".to_owned(),
                    axis::WallClass::Wall { kind, .. } => {
                        let s = format!("{kind:?}");
                        s.split([' ', '{']).next().unwrap().to_owned()
                    }
                })
                .collect();
            format!("OK {}", kinds.join(","))
        }
        Err(e) => format!("{}\n      = {e}", format!("{e:?}").chars().take(150).collect::<String>()),
    }
}

/// Claim 3 through the whole door: offs either side of each edge of the
/// band, for zone and half.
#[test]
fn k3_band_edges() {
    let (z, e) = (band().zero(), band().escalate());
    println!("band {z:e} {e:e}");
    for (a, c) in [(1.0, 0.1), (0.1, 1.0), (1.0, 0.9)] {
        for (name, off) in [("0.9z", 0.9 * z), ("1.1z", 1.1 * z), ("0.9e", 0.9 * e), ("1.1e", 1.1 * e)] {
            for q in [0, 1] {
                for tilted in [false, true] {
                    // axis moved, profile a waist whose lines are square to the axis at zero tilt
                    let p = Pose { t: 0.0, o: (0.0, 0.0) };
                    let sweep = oval(p, a, c, q, 1.0);
                    let lead = sweep.on_phase(UnitVec2::of_angle(if q == 0 { -0.5 } else { -0.5 - FRAC_PI_2 }));
                    let land = sweep.landing(lead);
                    let lp = RawLoop::new([
                        (lead, Segment::Ellipse(sweep)),
                        (land, Segment::Line),
                    ]);
                    let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
                    let axis = if tilted {
                        let t = off / a.max(c);
                        RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(t, 1.0) }
                    } else {
                        RevolveAxis { origin: Point2::new(off, 0.0), dir: Vec2::new(0.0, 1.0) }
                    };
                    let got = Classified::of(&vp, axis, Revolution::Full, tol());
                    println!("a{a} c{c} q{q} {} {name}: {}", if tilted { "tilt" } else { "off" }, say(&got));
                }
            }
        }
    }
}

/// Claim 4: near a circle.
#[test]
fn k3_near_circle() {
    let e = band().escalate();
    for gap in [1.01 * e, 3.0 * e, 1e3 * e] {
        for grow in [1.0, -1.0] {
            for q in 0..4 {
                let p = Pose { t: 0.4, o: (1.0, 1.0) };
                let (a, c) = (1.0, 1.0 + grow * gap);
                let (lp, _) = drawn(Shape::Half, p, a, c, q, false, 1.0);
                let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
                    Ok(v) => v,
                    Err(er) => {
                        println!("gap {gap:e} {grow} q{q}: profile refuses {er:?}");
                        continue;
                    }
                };
                let z = p.z();
                let at = |t: f64| RevolveAxis { origin: p.at(0.0, 0.0), dir: Vec2::new(z.0 * t.cos() - z.1 * t.sin(), z.0 * t.sin() + z.1 * t.cos()) };
                let got = Classified::of(&vp, at(0.0), Revolution::Full, tol()).unwrap();
                let axis::WallClass::Wall { kind: axis::WallKind::Spheroid { radii, .. }, .. } = &got.classes[0].walls.iter().find(|w| w.kind().is_some()).unwrap() else { panic!() };
                assert_eq!((radii.equatorial_radius(), radii.polar_radius()), (a, c));
            }
        }
    }
    // A nearly round zone, tilted: moves nothing past the band, refused.
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    let el = oval(p, 1.0, 1.0 + 2.0 * e, 0, 1.0);
    let lead = el.on_phase(UnitVec2::of_angle(-0.5));
    let vp = Profile::new(SketchPlane::xy(), vec![RawLoop::new([(lead, Segment::Ellipse(el)), (el.landing(lead), Segment::Line)])]).validate(tol());
    match vp {
        Ok(vp) => {
            for t in [1e-3, 0.3, 0.7853981633974483] {
                let got = Classified::of(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(t, 1.0) }, Revolution::Full, tol());
                println!("near round, tilt {t}: {}", say(&got));
            }
        }
        Err(er) => println!("near round: profile {er:?}"),
    }
}

/// Claim 5: runs.
#[test]
fn k3_runs() {
    let mut runs_read = 0;
    let mut worst = 0.0f64;
    for (a, c) in [(1.0, 1.5), (1.0, 0.1), (0.1, 1.0)] {
        for t in [0.0, 0.7] {
            for q1 in 0..4usize {
                for q2 in 0..4usize {
                    for (e0, em, e1) in [
                        (-FRAC_PI_2, 0.3, FRAC_PI_2),
                        (-FRAC_PI_2, -1.5, FRAC_PI_2),
                        (-FRAC_PI_2, 1.5, FRAC_PI_2),
                        (-0.4, 0.0, 0.5),
                        (-1.5, 0.2, 1.5),
                    ] {
                        for cw in [false, true] {
                            for side in [1.0, -1.0] {
                                let p = Pose { t, o: (0.3, 0.2) };
                                let pt = |e: f64| p.at(side * a * f64::cos(e), c * f64::sin(e));
                                let mut v = vec![
                                    (pt(e0), Segment::Ellipse(oval(p, a, c, q1, side * (em - e0)))),
                                    (pt(em), Segment::Ellipse(oval(p, a, c, q2, side * (e1 - em)))),
                                    (pt(e1), Segment::Line),
                                ];
                                if (e0 + FRAC_PI_2).abs() > 1e-9 {
                                    // close clear of the chord
                                }
                                if cw {
                                    v = vec![
                                        (pt(e1), Segment::Ellipse(oval(p, a, c, q2, side * (em - e1)))),
                                        (pt(em), Segment::Ellipse(oval(p, a, c, q1, side * (e0 - em)))),
                                        (pt(e0), Segment::Line),
                                    ];
                                }
                                let case = format!("{a} {c} t{t} q{q1}{q2} {e0} {em} {e1} cw{cw} {side}");
                                let vp = match Profile::new(SketchPlane::xy(), vec![RawLoop::new(v)]).validate(tol()) {
                                    Ok(vp) => vp,
                                    Err(e) => { println!("{case}: profile {e:?}"); continue }
                                };
                                let z = p.z();
                                for rev in [Revolution::Full, Revolution::Partial(1.0), Revolution::Partial(-1.0)] {
                                    let got = Classified::of(&vp, RevolveAxis { origin: p.at(0.0, 0.0), dir: Vec2::new(z.0, z.1) }, rev, tol()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                    let col = runs::collapse_runs(&got.loops[0], &got.classes[0], 0, got.band).unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                    assert_eq!(col.segs.len(), 2, "{case}");
                                    let seg = col.segs.iter().find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                                    let SweptKind::Ellipse(arc) = seg.kind.get() else { unreachable!() };
                                    assert!((arc.ellipse.sweep.abs() - (e1 - e0)).abs() < 1e-14, "{case}");
                                    for (ph, end) in arc.phases.into_iter().zip([seg.a, seg.b]) {
                                        worst = worst.max(arc.ellipse.on_phase(ph).distance(end));
                                    }
                                    // the span, the start phase and the end phase agree
                                    let turned = arc.ellipse.phase_from(arc.phases[0], 1.0).get();
                                    let d = (turned - arc.phases[1].get()).norm();
                                    assert!(d < 1e-13, "{case}: {d}");
                                    let near = Placing::from(got.frame.motion);
                                    let spec = placed_segment_spec(seg, near, near.point(seg.a), tol());
                                    let end = spec.carrier.eval(spec.param_end);
                                    assert!((end - near.point(seg.b)).norm() < 1e-13, "{case}");
                                    runs_read += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!("k3_runs {runs_read}, worst {worst:e}");
}

/// Claim 5: carriers that differ by a little. The second arc's ellipse is
/// changed so that it still passes the joint.
#[test]
fn k3_runs_apart() {
    let (z, e) = (band().zero(), band().escalate());
    let (a, c) = (1.0, 0.4);
    for (name, d) in [("0.3z", 0.3 * z), ("0.45*(z+e)", 0.45 * (z + e)), ("2e", 2.0 * e), ("100e", 100.0 * e), ("1e4e", 1e4 * e)] {
        for how in ["polar", "tilt"] {
            // joint at the equator (a, 0): a change of c, keeps the joint and its tangent.
            let first = Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: a, semi_v: c, sweep: FRAC_PI_2 };
            let second = match how {
                "polar" => Ellipse2 { semi_v: c + d, ..first },
                _ => Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::of_angle(d), semi_u: a, semi_v: c, sweep: FRAC_PI_2 - d },
            };
            let joint = Point2::new(a, 0.0);
            let lp = RawLoop::new([
                (Point2::new(0.0, -c), Segment::Ellipse(first)),
                (joint, Segment::Ellipse(second)),
                (second.landing(joint), Segment::Line),
            ]);
            let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
                Ok(vp) => vp,
                Err(er) => { println!("{how} {name}: profile {}", format!("{er:?}").chars().take(160).collect::<String>()); continue }
            };
            let got = Classified::of(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol());
            match got {
                Err(er) => println!("{how} {name}: classify {er:?}"),
                Ok(got) => {
                    let col = runs::collapse_runs(&got.loops[0], &got.classes[0], 0, got.band);
                    println!("{how} {name}: {}", match col { Ok(col) => format!("{} segs", col.segs.len()), Err(er) => format!("{er:?}") });
                }
            }
        }
    }
}

/// Claim 6: the interior and refusals.
#[test]
fn k3_reach_of_axis() {
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    let read = |name: &str, lp: ProfileLoop<f64>, ax: RevolveAxis<f64>| {
        match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) {
            Err(e) => println!("{name}: profile {e:?}"),
            Ok(vp) => {
                for rev in [Revolution::Full, Revolution::Partial(1.0)] {
                    println!("{name} {rev:?}: {}", say(&Classified::of(&vp, ax, rev, tol())));
                }
            }
        }
    };
    let up = |x: f64| RevolveAxis { origin: Point2::new(x, 0.0), dir: Vec2::new(0.0, 1.0) };
    for q in [0, 1] {
        // from the right, over a pole, round the far side and back.
        let e = oval(p, 1.0, 0.5, q, 5.0);
        let lead = Point2::new((1.2f64).cos(), 0.5 * (1.2f64).sin());
        read("round the far side", RawLoop::new([(lead, Segment::Ellipse(e)), (e.landing(lead), Segment::Line)]), up(0.0));
        // From the pole round the far side to the right side.
        let e = oval(p, 1.0, 0.5, q, 4.0);
        let lead = Point2::new(0.0, 0.5);
        read("pole, far side, right", RawLoop::new([(lead, Segment::Ellipse(e)), (e.landing(lead), Segment::Line)]), up(0.0));
        // Both ends right of an axis off the centre, the arc across it.
        let e = oval(p, 1.0, 0.5, q, 5.0);
        let lead = Point2::new((0.64f64).cos(), 0.5 * (0.64f64).sin());
        read("off centre and across", RawLoop::new([(lead, Segment::Ellipse(e)), (e.landing(lead), Segment::Line)]), up(-0.3));
        // The circle of the same shape for comparison.
    }
    let circ = |x: f64| {
        let c = geom_core::Arc2 { centre: Point2::new(0.0, 0.0), radius: 1.0, sweep: 5.0 };
        let lead = Point2::new((0.64f64).cos(), (0.64f64).sin());
        (RawLoop::new([(lead, Segment::Arc(c)), (c.landing(lead), Segment::Line)]), up(x))
    };
    let (lp, ax) = circ(-0.3);
    read("circle off centre and across", lp, ax);
    // whole ellipse touching the axis at its side, centre off by a
    let e = oval(p, 1.0, 0.5, 0, TAU);
    read("whole, tangent to the axis", RawLoop::new([(Point2::new(1.0, 0.0), Segment::Ellipse(e))]), up(-1.0));
    // short arc clear of the axis whose vertex is close to the far point
}

/// What the build says of a spheroid today.
#[test]
fn k3_what_the_build_says() {
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    let up = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    for shape in [Shape::Half, Shape::Zone, Shape::Bowl, Shape::Waist] {
        for side in [1.0, -1.0] {
            let (lp, _) = drawn(shape, p, 1.0, 1.5, 0, false, side);
            let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
            for rev in [Revolution::Full, Revolution::Partial(1.0), Revolution::Partial(4.0)] {
                let got = revolve(&vp, up, rev, tol());
                println!("{shape:?} {side} {rev:?} admits {:?}: {}", revolve_admits(&vp, up, rev, tol()).is_ok(), got.err().map_or("BUILT".into(), |e| e.to_string()));
            }
        }
    }
}

/// Claim 6: an arc round the far side while the rest of the loop is right
/// of the axis, both its ends on the axis.
#[test]
fn k3_far_side_between_poles() {
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    for q in 0..4 {
        for (a, c) in [(1.0, 0.5), (0.1, 1.0)] {
            let lp = RawLoop::new([
                (Point2::new(0.0, -c), Segment::Line),
                (Point2::new(3.0, -c), Segment::Line),
                (Point2::new(3.0, c), Segment::Line),
                (Point2::new(0.0, c), Segment::Ellipse(oval(p, a, c, q, PI))),
            ]);
            let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
            for rev in [Revolution::Full, Revolution::Partial(1.0)] {
                let got = Classified::of(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, rev, tol());
                assert!(matches!(got, Err(RevolveError::ArcCrossesAxis { segment_index: 3, .. })), "{}", say(&got));
            }
        }
    }
}

fn at_scalar<T: Decide + geom::StoresFoot>(name: &str, enc: impl Fn(&str, T, f64)) {
    for (a, c) in [(1.0, 1.5), (1.0, 0.1), (0.1, 1.0)] {
        for shape in [Shape::Half, Shape::Zone, Shape::Bowl] {
            for q in [0usize, 1] {
                for t in [0.0, 0.7] {
                    for cw in [false, true] {
                        let p = Pose { t, o: (0.5, -0.25) };
                        let (lp, _) = drawn(shape, p, a, c, q, cw, 1.0);
                        let case = format!("{name} {a} {c} {shape:?} q{q} t{t} cw{cw}");
                        let vp = match Profile::new(SketchPlane::xy(), vec![lp.fixture_at(T::from_f64)]).validate(tol()) {
                            Ok(vp) => vp,
                            Err(e) => {
                                println!("{case}: profile {}", format!("{e:?}").chars().take(160).collect::<String>());
                                continue;
                            }
                        };
                        let z = p.z();
                        let o = p.at(0.0, 0.0);
                        let ax = RevolveAxis {
                            origin: Point2::new(T::from_f64(o.x), T::from_f64(o.y)),
                            dir: Vec2::new(T::from_f64(z.0), T::from_f64(z.1)),
                        };
                        for rev in [Revolution::Full, Revolution::Partial(T::from_f64(1.0))] {
                            let got = match Classified::of(&vp, ax, rev, tol()) {
                                Ok(g) => g,
                                Err(e) => {
                                    println!("{case}: classify {}", format!("{e:?}").chars().take(200).collect::<String>());
                                    continue;
                                }
                            };
                            let seg = got.loops[0].iter().find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                            for place in [Placing::from(got.frame.motion), Placing::turned(got.frame.motion, got.frame.origin3, got.frame.axis, T::from_f64(0.7)).unwrap()] {
                                let from = place.point(seg.a);
                                let spec = placed_segment_spec(seg, place, from, tol());
                                let end = spec.carrier.eval(spec.param_end);
                                let want = place.point(seg.b);
                                enc(&case, (end - want).norm(), 0.0);
                                let start = spec.carrier.eval(spec.param_start);
                                enc(&case, (start - from).norm(), 0.0);
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Claim 7 at the other scalars.
#[test]
fn k3_scalars() {
    use geom_core::{Bounds as _, Dual64, Interval};
    let hi = std::cell::Cell::new(0.0f64);
    at_scalar::<Interval>("Interval", |case, got, want| {
        let e = got.ends().unwrap_or_else(|| panic!("{case}: poison"));
        // π as drawn is no true half turn, so a gap of its rounding is real.
        assert!(e.lo() <= want + 1e-15 && want <= e.hi(), "{case}: {} {}", e.lo(), e.hi());
        hi.set(hi.get().max(e.hi()));
    });
    println!("Interval widest end gap {:e}", hi.get());
    at_scalar::<Dual64>("Dual64", |case, got, _| {
        assert!(got.value < 1e-14 * 10.0, "{case}: {got:?}");
    });
}

/// `Sym`, one shape.
#[test]
fn k3_sym() {
    use geom_core::sym::{Sym, with_session};
    let at = std::time::Instant::now();
    with_session(BUDGET, || {
        at_scalar_one::<Sym<f64>>();
    });
    println!("sym took {:?}", at.elapsed());
}

fn at_scalar_one<T: Decide + geom::StoresFoot>() {
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    for shape in [Shape::Half, Shape::Zone] {
        for q in [0usize, 1] {
            let (lp, _) = drawn(shape, p, 1.0, 1.5, q, false, 1.0);
            let vp = match Profile::new(SketchPlane::xy(), vec![lp.fixture_at(T::from_f64)]).validate(tol()) {
                Ok(v) => v,
                Err(e) => { println!("{shape:?} q{q}: profile {e:?}"); continue }
            };
            let ax = RevolveAxis { origin: Point2::new(T::zero(), T::zero()), dir: Vec2::new(T::zero(), T::one()) };
            for rev in [Revolution::Full, Revolution::Partial(T::from_f64(1.0))] {
                match Classified::of(&vp, ax, rev, tol()) {
                    Err(e) => println!("{shape:?} q{q}: classify {e:?}"),
                    Ok(got) => {
                        let seg = got.loops[0].iter().find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                        let place = Placing::from(got.frame.motion);
                        let spec = placed_segment_spec(seg, place, place.point(seg.a), tol());
                        let gap = (spec.carrier.eval(spec.param_end) - place.point(seg.b)).norm();
                        let sign = geom_core::k_stats::decide(ClearanceDecision::ArcCenter, geom_core::Margin::of(gap), band());
                        println!("{shape:?} q{q}: end gap reads {sign:?}");
                    }
                }
            }
        }
    }
}

const BUDGET: geom_core::sym::SymBudget = geom_core::sym::SymBudget {
    max_terms: 64,
    max_degree: 8,
};

/// An ellipse section turned along a path: which refusal answers.
#[test]
fn k3_path_turn() {
    use crate::path_sweep::{path_sweep, PathLeg};
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    for (name, x) in [("clear", -5.0), ("through the centre", 0.0)] {
        let (lp, _) = drawn(Shape::Zone, p, 1.0, 1.5, 0, false, 1.0);
        let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
        for angle in [1.0, -1.0] {
            let legs = [PathLeg::Turn { axis: RevolveAxis { origin: Point2::new(x, 0.0), dir: Vec2::new(0.0, 1.0) }, angle }];
            println!("{name} {angle}: {:?}", path_sweep(&vp, &legs, tol()).err());
        }
    }
}

/// Claims 3 and 6: random arcs on an ellipse about the axis, closed by
/// their chord, against the arc sampled: a spheroid where it stays on one
/// side, a crossing where it does not.
#[test]
fn k3_fuzz_sides() {
    let mut x = 0x9e37_79b9_7f4a_7c15u64;
    let mut unit = || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as f64 / (1u64 << 53) as f64
    };
    let (mut ok, mut cross, mut skipped, mut near) = (0, 0, 0, 0);
    for i in 0..6000 {
        let (a, c) = (10f64.powf(unit() * 2.0 - 1.0), 10f64.powf(unit() * 2.0 - 1.0));
        let p = Pose { t: unit() * TAU, o: (unit() * 10.0, -unit() * 10.0) };
        let q = (unit() * 4.0) as usize;
        let e0 = unit() * TAU;
        let sweep = (unit() - 0.5) * 2.0 * 6.2;
        let el = oval(p, a, c, q, sweep);
        let lead = p.at(a * e0.cos(), c * e0.sin());
        let lp = RawLoop::new([(lead, Segment::Ellipse(el)), (el.landing(lead), Segment::Line)]);
        let Ok(vp) = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) else { skipped += 1; continue };
        let rs: Vec<f64> = (0..=4000).map(|k| a * (e0 + sweep * f64::from(k) / 4000.0).cos()).collect();
        let (lo, hi) = rs.iter().fold((f64::MAX, f64::MIN), |(l, h), &r| (l.min(r), h.max(r)));
        let z = p.z();
        let h = if unit() < 0.5 { 1.0 } else { -1.0 };
        let got = Classified::of(&vp, RevolveAxis { origin: p.at(0.0, unit()), dir: Vec2::new(h * z.0, h * z.1) }, Revolution::Full, tol());
        let sided = lo > 1e-5 || hi < -1e-5;
        let crossing = lo < -1e-5 && hi > 1e-5;
        if !sided && !crossing { near += 1; continue }
        match got {
            Ok(g) => {
                assert!(sided, "{i}: built and crosses {lo} {hi}");
                let kind = g.classes[0].walls.iter().find_map(|w| match w { axis::WallClass::Wall { kind: axis::WallKind::Spheroid { radii, .. }, .. } => Some(*radii), _ => None }).unwrap();
                assert_eq!((kind.equatorial_radius(), kind.polar_radius()), (a, c), "{i}");
                ok += 1;
            }
            Err(RevolveError::ArcCrossesAxis { .. } | RevolveError::VertexCrossesAxis { .. }) => {
                assert!(crossing, "{i}: refused and on one side {lo} {hi}");
                cross += 1;
            }
            Err(e) => panic!("{i}: {e:?} [{lo} {hi}]"),
        }
    }
    println!("fuzz: {ok} spheroids, {cross} crossings, {near} near, {skipped} not valid");
    assert!(ok > 500 && cross > 500);
}

/// Claim 10: the first way out of a whole ellipse clear of its axis.
#[test]
fn k3_way_out_of_a_whole_ellipse() {
    let p = Pose { t: 0.0, o: (0.0, 0.0) };
    let whole = RawLoop::new([(Point2::new(1.0, 0.0), Segment::Ellipse(oval(p, 1.0, 0.5, 0, TAU)))]);
    let vp = Profile::new(SketchPlane::xy(), vec![whole]).validate(tol()).unwrap();
    for x in [-5.0, 0.0] {
        let got = revolve(&vp, RevolveAxis { origin: Point2::new(x, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol());
        println!("axis at {x}: {}", got.err().unwrap());
    }
}
