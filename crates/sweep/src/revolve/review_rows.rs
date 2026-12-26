//! Reviewer's probes for PR 11541. Not for merge.
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::Surface;
use geom_core::{Dual64, Ellipse2, Margin, Interval, RigidMotion, UnitVec2, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};

use super::*;
use crate::swept::{SweptKind, placed_segment_spec};

fn tol() -> Tol {
    Tol::witness()
}
fn band() -> Band {
    Band::linear(tol()).unwrap()
}
fn rot(p: (f64, f64), t: f64) -> (f64, f64) {
    (p.0 * t.cos() - p.1 * t.sin(), p.0 * t.sin() + p.1 * t.cos())
}
fn v3(v: Vec3<f64>) -> [f64; 3] {
    [v.x, v.y, v.z]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
/// Rodrigues about unit k through o.
fn turn_about(p: [f64; 3], o: [f64; 3], k: [f64; 3], t: f64) -> [f64; 3] {
    let v = [p[0] - o[0], p[1] - o[1], p[2] - o[2]];
    let c = cross(k, v);
    let d = dot(k, v);
    core::array::from_fn(|i| o[i] + v[i] * t.cos() + c[i] * t.sin() + k[i] * d * (1.0 - t.cos()))
}

/// A drawn piece in the axis's own coordinates (r, z), the ellipse about
/// (0, 0) with radius a in r and c in z.
#[derive(Clone, Copy)]
enum Draw {
    L((f64, f64)),
    /// start, anomaly start, anomaly sweep (r = a cos, z = c sin)
    E((f64, f64), f64),
}
struct Pose {
    /// where the axis's origin stands, its heading's angle from +y, r's side
    at: (f64, f64),
    spin: f64,
    mirror: bool,
}
impl Pose {
    fn put(&self, p: (f64, f64)) -> Point2<f64> {
        let x = if self.mirror { -p.0 } else { p.0 };
        let q = rot((x, p.1), self.spin);
        Point2::new(q.0 + self.at.0, q.1 + self.at.1)
    }
    fn dir(&self, v: (f64, f64)) -> (f64, f64) {
        let x = if self.mirror { -v.0 } else { v.0 };
        rot((x, v.1), self.spin)
    }
}
/// name: 0 = ê_r, 1 = ẑ, 2 = −ê_r, 3 = −ẑ named first
fn draw(ds: &[Draw], a: f64, c: f64, pose: &Pose, name: usize) -> ProfileLoop<f64> {
    RawLoop::new(ds.iter().map(|d| match *d {
        Draw::L(p) => (pose.put(p), Segment::Line),
        Draw::E(p, sweep) => {
            let v = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)][name];
            let v = pose.dir(v);
            let (semi_u, semi_v) = if name % 2 == 0 { (a, c) } else { (c, a) };
            let sweep = if pose.mirror { -sweep } else { sweep };
            (
                pose.put(p),
                Segment::Ellipse(Ellipse2 {
                    centre: pose.put((0.0, 0.0)),
                    principal: UnitVec2::of_angle(v.1.atan2(v.0)),
                    semi_u,
                    semi_v,
                    sweep,
                }),
            )
        }
    }))
}
/// (name, pieces, sign of the outward normal against the ellipse's own)
fn shapes(a: f64, c: f64) -> Vec<(&'static str, Vec<Draw>, bool)> {
    use Draw::{E, L};
    let on = |t: f64| (a * t.cos(), c * t.sin());
    vec![
        ("half", vec![E((0.0, -c), PI), L((0.0, c))], true),
        ("half cw", vec![E((0.0, c), -PI), L((0.0, -c))], true),
        (
            "zone",
            vec![L((0.0, on(-0.7).1)), E(on(-0.7), 1.6), L(on(0.9)), L((0.0, on(0.9).1))],
            true,
        ),
        (
            "bowl",
            vec![
                L((0.0, -2.0 * c)),
                L((2.0 * a, -2.0 * c)),
                L((2.0 * a, 0.0)),
                E((a, 0.0), -FRAC_PI_2),
                L((0.0, -c)),
            ],
            false,
        ),
        (
            "dome pit from below",
            vec![
                L((0.0, 2.0 * c)),
                E((0.0, c), -FRAC_PI_2),
                L((a, 0.0)),
                L((2.0 * a, 0.0)),
                L((2.0 * a, 2.0 * c)),
            ],
            false,
        ),
        (
            "ring's inner wall",
            vec![L((2.0 * a, on(-0.5).1)), L((2.0 * a, on(0.8).1)), E(on(0.8), -1.3), L(on(-0.5))],
            false,
        ),
    ]
}

fn plane(k: usize) -> SketchPlane<f64> {
    match k {
        0 => SketchPlane::xy(),
        1 => SketchPlane::yz(),
        _ => {
            let s = SketchPlane::zx();
            let m: RigidMotion<f64> = s.frame();
            SketchPlane::from_frame(m.with_origin(Point3::new(40.0, -70.0, 3.0)))
        }
    }
}

/// Claims 1 and 2.
#[test]
fn oracle_wall_is_the_arc_turned() {
    let mut n = 0;
    let mut worst = 0.0f64;
    for (a, c) in [(1.0, 1.5), (1.5, 1.0), (0.1, 1.0), (1.0, 0.1), (1.0, 10.0), (10.0, 1.0)] {
        for (shape, ds, out) in shapes(a, c) {
            for name in 0..4 {
                for mirror in [false, true] {
                    for (at, spin) in [((0.0, 0.0), 0.0), ((3.0, -7.0), 0.7), ((-20.0, 5.0), 2.9)] {
                        let pose = Pose { at, spin, mirror };
                        for back in [false, true] {
                            for k in 0..3 {
                                for turn in [
                                    Revolution::Full,
                                    Revolution::Partial(1.1),
                                    Revolution::Partial(-1.1),
                                    Revolution::Partial(PI),
                                    Revolution::Partial(-5.0),
                                ] {
                                    let case = format!(
                                        "{shape} ({a},{c}) name {name} mirror {mirror} at {at:?} spin {spin} back {back} plane {k} {turn:?}"
                                    );
                                    let pl = plane(k);
                                    let lp = draw(&ds, a, c, &pose, name);
                                    let vp = Profile::new(pl, vec![lp]).validate(tol()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                    let zdir = pose.dir((0.0, 1.0));
                                    let s = if back { -1.0 } else { 1.0 };
                                    // the axis' origin off along the axis
                                    let o = pose.put((0.0, 1.3));
                                    let axis = RevolveAxis {
                                        origin: o,
                                        dir: Vec2::new(2.0 * s * zdir.0, 2.0 * s * zdir.1),
                                    };
                                    let got = Classified::of(&vp, axis, turn, tol()).unwrap_or_else(|e| panic!("{case}: {e:?}"));
                                    let (seg, wall) = got.loops[0].iter().zip(&got.classes[0].walls)
                                        .find(|(g, _)| matches!(g.kind.get(), SweptKind::Ellipse(_))).unwrap();
                                    let axis::WallClass::Wall { kind, sense } = wall else { panic!("{case}") };
                                    let surf = surfaces::wall_surface(kind, seg, &got.frame);
                                    let Surface::Spheroid { frame, radii } = &surf else { panic!("{case}") };
                                    let (w, u, org) = (v3(frame.axis()), v3(frame.u_ref()), frame.origin());
                                    let org = [org.x, org.y, org.z];
                                    let vv = cross(w, u);
                                    let (ra, rc) = (radii.equatorial_radius(), radii.polar_radius());
                                    // The world axis, by the oracle: the authored heading placed.
                                    let p0 = pl.to_world(pose.put((0.0, 0.0)));
                                    let p1 = pl.to_world(pose.put((0.0, s)));
                                    let k3 = v3(p1 - p0);
                                    assert!((dot(w, k3) - 1.0).abs() < 1e-12, "{case}: axis {w:?} {k3:?}");
                                    let r1 = v3(pl.to_world(pose.put((1.0, 0.0))) - p0);
                                    assert!((dot(u, r1) - 1.0).abs() < 1e-12, "{case}: seam {u:?} {r1:?}");
                                    let sz = 1.0 + a.max(c) + norm(org);
                                    // points of the drawn arc, turned.
                                    let Some((start, sweep)) = ds.iter().find_map(|d| match d { Draw::E(p, s) => Some((*p, *s)), _ => None }) else { panic!() };
                                    let t0 = (start.1 / c).atan2(start.0 / a);
                                    for i in 0..=6 {
                                        let t = t0 + sweep * f64::from(i) / 6.0;
                                        let (r, z) = (a * t.cos(), c * t.sin());
                                        let q = pl.to_world(pose.put((r, z)));
                                        for az in [0.0, 0.9, -2.0, PI] {
                                            let x = turn_about([q.x, q.y, q.z], [p0.x, p0.y, p0.z], k3, az);
                                            // (i) my own residual.
                                            let d: [f64; 3] = core::array::from_fn(|j| x[j] - org[j]);
                                            let (rr, zz) = ((dot(d, u).powi(2) + dot(d, vv).powi(2)).sqrt(), dot(d, w));
                                            let f = ((rr / ra).powi(2) + (zz / rc).powi(2)).sqrt();
                                            let g = 2.0 * ((rr / ra / ra).powi(2) + (zz / rc / rc).powi(2)).sqrt();
                                            let dist = ((f * f - 1.0) / g).abs();
                                            worst = worst.max(dist / sz);
                                            assert!(dist < 1e-13 * sz, "{case}: {dist}");
                                            // (ii) the surface's own point at (az, asin(zz/rc)).
                                            let e = surf.eval(az, (zz / rc).atan2(rr / ra));
                                            let de = norm([e.x - x[0], e.y - x[1], e.z - x[2]]);
                                            assert!(de < 1e-12 * sz, "{case}: eval {de}");
                                            // (iii) outward normal: the drawn material side.
                                            if r > 1e-6 * a {
                                                let nn = surf.normal(az, (zz / rc).atan2(rr / ra));
                                                let nn = v3(nn);
                                                let rad: [f64; 3] = core::array::from_fn(|j| (d[j] - w[j] * zz) / rr);
                                                let own: [f64; 3] = core::array::from_fn(|j| rad[j] * rr / ra / ra + w[j] * zz / rc / rc);
                                                let sg = if sense.same_sense() { 1.0 } else { -1.0 };
                                                let want = if out { 1.0 } else { -1.0 };
                                                assert!(sg * want * dot(nn, own) > 0.0, "{case}: normal inside out");
                                            }
                                        }
                                    }
                                    n += 1;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("cases {n}, worst relative residual {worst:e}");
}

/// The greatest distance of the arc's own points from its wall, in ε, for
/// an axis moved and tilted by what each verdict reads as zero.
#[test]
fn both_verdicts_at_once() {
    let eps = band().zero();
    for (a, c) in [(1.0, 10.0), (10.0, 1.0), (1.0, 0.1), (1.0, 1.5), (1.0, 1.001)] {
        for sh in [0.0, 0.95] {
            for ti in [-0.95, 0.0, 0.95] {
                let ds = vec![Draw::E((0.0, -c), PI), Draw::L((0.0, c))];
                let pose = Pose { at: (0.0, 0.0), spin: 0.0, mirror: false };
                let vp = Profile::new(SketchPlane::xy(), vec![draw(&ds, a, c, &pose, 0)]).validate(tol()).unwrap();
                let phi = ti * eps / a.max(c);
                // axis through (-sh·eps, 0), tilted by phi.
                let axis = RevolveAxis { origin: Point2::new(sh * eps, 0.0), dir: Vec2::new(phi.sin(), phi.cos()) };
                let got = Classified::of(&vp, axis, Revolution::Partial(1.0), tol());
                let said = match &got {
                    Ok(g) => {
                        let (seg, wall) = g.loops[0].iter().zip(&g.classes[0].walls).find(|(s, _)| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                        let surf = surfaces::wall_surface(wall.kind().unwrap(), seg, &g.frame);
                        let Surface::Spheroid { frame, .. } = &surf else { panic!() };
                        let (w, u, o) = (frame.axis(), frame.u_ref(), frame.origin());
                        let mut worst = 0.0f64;
                        for i in 0..=400 {
                            let t = -FRAC_PI_2 + PI * f64::from(i) / 400.0;
                            // exact differences: d = p − o
                            let (px, py) = (a * t.cos(), c * t.sin());
                            let d = Vec3::new(px - o.x, py - o.y, -o.z);
                            let (rr, zz) = (d.dot(u), d.dot(w));
                            // (r/a)^2+(z/c)^2-1 
                            let f = (rr / a).powi(2) + (zz / c).powi(2) - 1.0;
                            let gr = 2.0 * ((rr / a / a).powi(2) + (zz / c / c).powi(2)).sqrt();
                            worst = worst.max((f / gr).abs());
                        }
                        format!("spheroid, {:.3} eps", worst / eps)
                    }
                    Err(e) => format!("{e:?}").chars().take(120).collect(),
                };
                eprintln!("({a},{c}) shift {sh} tilt {ti}: {said}");
            }
        }
    }
}

/// Claim 3: near round, what the lever refuses though the tilt moves
/// nothing.
#[test]
fn near_round_tilts() {
    let eps = band().zero();
    for gap in [1e-1, 1e-2, 1e-3, 1e-4, 1e-5] {
        for phi in [0.5 * eps, 5.0 * eps, 20.0 * eps, 1e-4, 0.01, 0.5] {
            for name in [0, 1] {
                let (a, c) = (1.0, 1.0 + gap);
                let ds = vec![Draw::E((a * 0.7f64.cos(), -c * 0.7f64.sin()), 1.4), Draw::L((a * 0.7f64.cos(), c * 0.7f64.sin()))];
                let pose = Pose { at: (0.0, 0.0), spin: 0.0, mirror: false };
                let vp = match Profile::new(SketchPlane::xy(), vec![draw(&ds, a, c, &pose, name)]).validate(tol()) { Ok(v) => v, Err(e) => { eprintln!("gap {gap}: {e:?}"); continue } };
                let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(phi.sin(), phi.cos()) };
                // the segment alone is asked, so the chord's classes do not speak first
                let square = Classified::of(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).unwrap();
                let j = square.loops[0].iter().position(|s| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                let frame = axis::AxisFrame::build(SketchPlane::xy(), &axis, band()).unwrap();
                let got = axis::classify_segment(&square.loops[0][j], &square.classes[0].verts[j], &square.classes[0].verts[(j + 1) % 2], &frame, 0, true, band());
                eprintln!("gap {gap:e} phi {phi:e} name {name}: moves {:.2} eps → {}", phi * gap / eps, match got { Ok(axis::WallClass::Wall { kind: axis::WallKind::Spheroid { radii, .. }, .. }) => format!("spheroid ({}, {})", radii.equatorial_radius(), radii.polar_radius()), Ok(_) => "?".into(), Err(e) => e.to_string() });
            }
        }
    }
}

/// Claim 5: runs, each cut and each pair of names, crossing phase 0 and
/// nearly the whole half.
#[test]
fn runs_of_two_and_three() {
    for (a, c) in [(1.0, 1.5), (1.0, 0.1), (0.1, 1.0), (1.0, 1.0 + 1e-4), (1.0, 1.0 + 1e-7)] {
        for cuts in [vec![0.5], vec![1e-3], vec![0.999], vec![0.3, 0.6], vec![0.5, 0.501]] {
            for whole in [true, false] {
                let (t0, sw) = if whole { (-FRAC_PI_2, PI) } else { (-FRAC_PI_2 + 1e-3, PI - 2e-3) };
                let on = |t: f64| (a * t.cos(), c * t.sin());
                for names in 0..16usize {
                    let nm = |i: usize| match i { 0 => names % 4, 1 => names / 4, _ => (names + 1) % 4 };
                    let pose = Pose { at: (0.3, 0.2), spin: 0.4, mirror: false };
                    let mut ts = vec![0.0];
                    ts.extend(&cuts);
                    ts.push(1.0);
                    let mut chain = Vec::new();
                    for i in 0..ts.len() - 1 {
                        let p = if whole && i == 0 { (0.0, -c) } else { on(t0 + sw * ts[i]) };
                        let l = draw(&[Draw::E(p, sw * (ts[i + 1] - ts[i])), Draw::L((0.0, 0.0))], a, c, &pose, nm(i));
                        chain.push((l.vertices()[0], l.segments()[0]));
                    }
                    let end = if whole { (0.0, c) } else { on(t0 + sw) };
                    chain.push((pose.put(end), Segment::Line));
                    if !whole {
                        chain.push((pose.put((0.0, end.1)), Segment::Line));
                        let s0 = on(t0);
                        chain.push((pose.put((0.0, s0.1)), Segment::Line));
                    }
                    let vp = match Profile::new(SketchPlane::xy(), vec![RawLoop::new(chain)]).validate(tol()) {
                        Ok(v) => v,
                        Err(e) => { eprintln!("({a},{c}) {cuts:?} {whole} names {names}: validate {}", e); break; }
                    };
                    let d = pose.dir((0.0, 1.0));
                    let ax = RevolveAxis { origin: Point2::new(0.3, 0.2), dir: Vec2::new(d.0, d.1) };
                    for turn in [Revolution::Full, Revolution::Partial(-1.0)] {
                        let g = Classified::of(&vp, ax, turn, tol()).unwrap();
                        let col = runs::collapse_runs(&g.loops[0], &g.classes[0], 0, g.band).unwrap();
                        let arcs: Vec<_> = col.segs.iter().filter_map(|s| match s.kind.get() { SweptKind::Ellipse(e) => Some((*s, e)), _ => None }).collect();
                        assert_eq!(arcs.len(), 1, "({a},{c}) {cuts:?} {whole} names {names}: arcs");
                        let (s, e) = arcs[0];
                        assert!((e.ellipse.sweep.abs() - sw).abs() < 1e-13, "({a},{c}) {cuts:?} {whole} names {names} {turn:?}: sweep {} against {sw}", e.ellipse.sweep);
                        for (ph, p) in e.phases.into_iter().zip([s.a, s.b]) {
                            assert!(e.ellipse.on_phase(ph).distance(p) < 1e-13);
                        }
                        // the placed meridian's far end meets the vertex
                        let place = crate::swept::Placing::from(g.frame.motion);
                        let spec = placed_segment_spec(&s, place, place.point(s.a), tol());
                        assert!(spec.carrier.eval(spec.param_end).distance(place.point(s.b)) < 1e-13);
                    }
                }
            }
        }
    }
}

/// Claim 5's other half: a second arc whose carrier differs by `off`.
#[test]
fn runs_of_near_carriers() {
    let e = band().zero();
    for off in [0.5 * e, 3.0 * e, 100.0 * e, 1e5 * e] {
        for axis_shift in [false, true] {
            let (a, c) = (1.0, 1.5);
            // The second arc is polar radius c+off (vertex shared at the equator).
            let c2 = if axis_shift { c } else { c + off };
            let up = if axis_shift { off } else { 0.0 };
            let first = Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: a, semi_v: c, sweep: FRAC_PI_2 };
            let second = Ellipse2 { centre: Point2::new(0.0, up), semi_v: c2, ..first };
            let lp = RawLoop::new([(Point2::new(0.0, -c), Segment::Ellipse(first)), (Point2::new(a, 0.0), Segment::Ellipse(second)), (Point2::new(0.0, up + c2), Segment::Line)]);
            let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) { Ok(v) => v, Err(x) => { eprintln!("off {} eps shift {axis_shift}: validate: {x}", off / e); continue } };
            let g = Classified::of(&vp, RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) }, Revolution::Full, tol()).unwrap();
            let said = match runs::collapse_runs(&g.loops[0], &g.classes[0], 0, g.band) { Ok(col) => format!("{} segs", col.segs.len()), Err(x) => x.to_string() };
            eprintln!("off {} eps shift {axis_shift}: {said}", off / e);
        }
    }
}

/// Claims 6 and 10: the words said, by pose.
#[test]
fn words() {
    let up = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let mk = |cx: f64, tilt: f64, a: f64, c: f64, t0: f64, sw: f64| {
        let e = Ellipse2 { centre: Point2::new(cx, 0.0), principal: UnitVec2::of_angle(tilt), semi_u: a, semi_v: c, sweep: sw };
        let p = e.on_phase(UnitVec2::of_angle(t0));
        RawLoop::new([(p, Segment::Ellipse(e)), (e.landing(p), Segment::Line)])
    };
    for (what, lp) in [
        ("off axis, crosses inside, ends clear", mk(0.5, 0.0, 1.0, 0.6, 0.9 - PI + PI + PI * 0.0 - 0.0 - 0.0 + 0.0, 2.0 * PI - 1.8)),
        ("off axis, clear", mk(3.0, 0.0, 1.0, 0.6, -1.0, 2.0)),
        ("on axis, tilted, crosses", mk(0.0, 0.5, 1.0, 0.6, 0.9, 2.0 * PI - 1.8)),
        ("on axis, tilted, clear", mk(0.0, 0.5, 1.0, 0.6, -0.9, 1.4)),
        ("on axis, square, crosses", mk(0.0, 0.0, 1.0, 0.6, 1.0, 2.0 * PI - 2.0)),
        ("on axis in band", mk(5.0 * band().zero(), 0.0, 1.0, 0.6, -0.9, 1.8)),
        ("tilt in band", mk(0.0, 5.0 * band().zero(), 1.0, 0.6, -0.9, 1.8)),
        ("half", RawLoop::new([(Point2::new(0.0, -1.5), Segment::Ellipse(Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: 1.0, semi_v: 1.5, sweep: PI })), (Point2::new(0.0, 1.5), Segment::Line)])),
        ("zone", RawLoop::new([(Point2::new(0.5, -1.5 * 0.4f64.sin()), Segment::Line), (Point2::new(0.4f64.cos(), -1.5 * 0.4f64.sin()), Segment::Ellipse(Ellipse2 { centre: Point2::new(0.0, 0.0), principal: UnitVec2::exact_x(), semi_u: 1.0, semi_v: 1.5, sweep: 0.8 })), (Point2::new(0.4f64.cos(), 1.5 * 0.4f64.sin()), Segment::Line), (Point2::new(0.5, 1.5 * 0.4f64.sin()), Segment::Line)])),
    ] {
        let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) { Ok(v) => v, Err(e) => { eprintln!("{what}: validate {e}"); continue } };
        for turn in [Revolution::Full, Revolution::Partial(1.0)] {
            let admits = revolve_admits(&vp, up, turn, tol()).is_ok();
            match crate::revolve(&vp, up, turn, tol()) { Ok(_) => eprintln!("{what} {turn:?}: BUILT"), Err(e) => eprintln!("{what} {turn:?} admits {admits}: {}\n     {}", e.render(geom_brep::recourse::Reading::Build), format!("{e:?}").chars().take(200).collect::<String>()) }
        }
    }
}

/// Claim 6: a circle's answer for the same crossing.
#[test]
fn a_circle_off_its_axis_that_crosses_says_so() {
    let arc = geom_core::Arc2 { centre: Point2::new(0.5, 0.0), radius: 1.0, sweep: TAU - 1.8 };
    let p = Point2::new(0.5 + 0.9f64.cos(), 0.9f64.sin());
    let lp = RawLoop::new([(p, Segment::Arc(arc)), (Point2::new(p.x, -p.y), Segment::Line)]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()).unwrap();
    let up = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    eprintln!("circle: {:?}", crate::revolve(&vp, up, Revolution::Full, tol()).err());
}

/// Claim 7: ends at each scalar.
fn ends_at<T: Decide + geom::StoresFoot + geom_core::SpanLocate>(name: &str, half: bool, along: bool, show: impl Fn(T) -> String) {
    let (a, c) = (1.0, 1.5);
    let ds = if half { vec![Draw::E((0.0, -c), PI), Draw::L((0.0, c))] } else { shapes(a, c)[2].1.clone() };
    let pose = Pose { at: (0.0, 0.0), spin: 0.0, mirror: false };
    let lp = draw(&ds, a, c, &pose, usize::from(along));
    let n = lp.segments().len();
    let lp = RawLoop::new((0..n).map(|i| {
        let p = lp.vertices()[i];
        (Point2::new(T::from_f64(p.x), T::from_f64(p.y)), match lp.segments()[i] {
            Segment::Ellipse(e) => Segment::Ellipse(Ellipse2 {
                centre: Point2::new(T::zero(), T::zero()),
                principal: if along { UnitVec2::exact_x().quarter_turn() } else { UnitVec2::exact_x() },
                semi_u: T::from_f64(e.semi_u), semi_v: T::from_f64(e.semi_v),
                sweep: if half { T::pi() } else { T::from_f64(e.sweep) },
            }),
            _ => Segment::Line,
        })
    }));
    let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) { Ok(v) => v, Err(e) => { eprintln!("{name}: validate {e}"); return } };
    let up = RevolveAxis { origin: Point2::new(T::zero(), T::zero()), dir: Vec2::new(T::zero(), T::one()) };
    for turn in [Revolution::Full, Revolution::Partial(T::one())] {
        let g = Classified::of(&vp, up, turn, tol()).unwrap();
        let s = g.loops[0].iter().find(|s| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
        let near = crate::swept::Placing::from(g.frame.motion);
        let far = crate::swept::Placing::turned(g.frame.motion, g.frame.origin3, g.frame.axis, T::from_f64(0.7)).unwrap();
        for place in [near, far] {
            let spec = placed_segment_spec(s, place, place.point(s.a), tol());
            let d0 = spec.carrier.eval(spec.param_start).distance(place.point(s.a));
            let d1 = spec.carrier.eval(spec.param_end).distance(place.point(s.b));
            eprintln!("{name} half {half} along {along}: start {} end {} decided {:?}", show(d0), show(d1), crate::swept::decide(crate::swept::CosurfaceRead::WallArcs, Margin::of(d1), band()).map(|d| d));
        }
    }
}

#[test]
fn ends_at_every_scalar() {
    for half in [true, false] {
        for along in [true, false] {
            ends_at::<f64>("f64", half, along, |d| format!("{d:e}"));
            ends_at::<Interval>("Interval", half, along, |d| format!("{d:?}"));
            ends_at::<Dual64>("Dual64", half, along, |d| format!("{d:?}"));
            geom_core::sym::with_session_rules(geom_core::SymBudget { max_terms: 4096, max_degree: 128 }, geom_core::SymRules::none(), || {
                ends_at::<geom_core::Sym<Interval>>("Sym<Interval>", half, along, |_| "·".into());
            });
        }
    }
}

/// Claim 6: a left profile, the reach against samples for random ellipses
/// on either side of a random axis.
#[test]
fn reach_random() {
    let mut x = 0x9E3779B97F4A7C15u64;
    let mut r = || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; (x >> 11) as f64 / (1u64 << 53) as f64 };
    let mut n = 0;
    for _ in 0..3000 {
        let e = Ellipse2 { centre: Point2::new(8.0 * r() - 4.0, 8.0 * r() - 4.0), principal: UnitVec2::of_angle(TAU * r()), semi_u: 0.2 + 3.0 * r(), semi_v: 0.2 + 3.0 * r(), sweep: (0.3 + 5.6 * r()) * if r() < 0.5 { -1.0 } else { 1.0 } };
        let p = e.on_phase(UnitVec2::of_angle(TAU * r()));
        let lp = RawLoop::new([(p, Segment::Ellipse(e)), (e.landing(p), Segment::Line)]);
        let Ok(vp) = Profile::new(SketchPlane::xy(), vec![lp]).validate(tol()) else { continue };
        let th = TAU * r();
        let ax = RevolveAxis { origin: Point2::new(r(), r()), dir: Vec2::new(th.cos(), th.sin()) };
        let f = axis::AxisFrame::build(SketchPlane::xy(), &ax, band()).unwrap();
        let got = axis::RadialReach::of(&vp, &f).extent();
        let rad = |q: Point2<f64>| (q.x - ax.origin.x) * th.sin() - (q.y - ax.origin.y) * th.cos();
        let most = (0..=4000).map(|k| rad(e.point_from(p, f64::from(k) / 4000.0)).abs()).fold(0.0, f64::max);
        assert!((got - most).abs() < 1e-4, "{got} {most}");
        n += 1;
    }
    eprintln!("{n} reaches");
}

/// A band's arc, clear of the poles: how far its points stand from its wall
/// where both verdicts read zero, and what the whole classification says.
#[test]
fn both_verdicts_at_once_on_a_band() {
    let eps = band().zero();
    for (a, c) in [(1.0, 10.0), (10.0, 1.0), (1.0, 100.0), (100.0, 1.0)] {
        for ti in [-0.95, 0.95] {
            let mut top = (0.0, 0.0);
            for t1 in [0.05, 0.1, 0.2, 0.4, 0.6, 0.8, 1.0, 1.2, 1.3, 1.4, 1.5] {
                // Closed by its chord: r at the ends a·cos t1.
                let (r, z) = (a * f64::cos(t1), c * f64::sin(t1));
                let ds = vec![Draw::L((0.5 * r, -z)), Draw::E((r, -z), 2.0 * t1), Draw::L((r, z)), Draw::L((0.5 * r, z))];
                let pose = Pose { at: (0.0, 0.0), spin: 0.0, mirror: false };
                let Ok(vp) = Profile::new(SketchPlane::xy(), vec![draw(&ds, a, c, &pose, 0)]).validate(tol()) else { continue };
                let phi = ti * eps / a.max(c);
                let axis = RevolveAxis { origin: Point2::new(0.95 * eps, 0.0), dir: Vec2::new(phi.sin(), phi.cos()) };
                let Ok(g) = Classified::of(&vp, axis, Revolution::Partial(1.0), tol()) else { continue };
                let (seg, wall) = g.loops[0].iter().zip(&g.classes[0].walls).find(|(s, _)| matches!(s.kind.get(), SweptKind::Ellipse(_))).unwrap();
                let surf = surfaces::wall_surface(wall.kind().unwrap(), seg, &g.frame);
                let Surface::Spheroid { frame, .. } = &surf else { panic!() };
                let (w, u, o) = (frame.axis(), frame.u_ref(), frame.origin());
                for i in 0..=400 {
                    let t = t1 * (f64::from(i) / 200.0 - 1.0);
                    let d = Vec3::new(a * t.cos() - o.x, c * t.sin() - o.y, 0.0);
                    let (rr, zz) = (d.dot(u), d.dot(w));
                    let f = (rr / a).powi(2) + (zz / c).powi(2) - 1.0;
                    let gr = 2.0 * ((rr / a / a).powi(2) + (zz / c / c).powi(2)).sqrt();
                    if (f / gr).abs() / eps > top.0 { top = ((f / gr).abs() / eps, t1); }
                }
            }
            eprintln!("band ({a},{c}) tilt {ti}: worst {:.3} eps, at half anomaly {}", top.0, top.1);
        }
    }
}

/// A band of a spheroid clear of its equator, drawn on either side of the
/// axis: its arc's own least and greatest radii are its ends', and not the
/// whole ellipse's. (Mutant `lo.min(rc − by)` with no membership: red here,
/// green on the PR's own rows.)
#[test]
fn a_band_clear_of_the_equator_revolves_on_its_own_side() {
    let (a, c) = (1.0, 1.5);
    let on = |t: f64| (a * t.cos(), c * t.sin());
    let ds = vec![Draw::L((0.0, on(0.3).1)), Draw::E(on(0.3), 0.9), Draw::L((0.0, on(1.2).1))];
    let ds: Vec<Draw> = vec![ds[0], Draw::E(on(0.3), 0.9), Draw::L(on(1.2)), Draw::L((0.0, on(1.2).1))];
    for mirror in [false, true] {
        for name in 0..4 {
            let pose = Pose { at: (0.0, 0.0), spin: 0.0, mirror };
            let vp = Profile::new(SketchPlane::xy(), vec![draw(&ds, a, c, &pose, name)]).validate(tol()).unwrap();
            let up = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
            for turn in [Revolution::Full, Revolution::Partial(1.0)] {
                let got = Classified::of(&vp, up, turn, tol());
                assert!(got.is_ok(), "mirror {mirror} name {name}: {:?}", got.err());
            }
        }
    }
}
