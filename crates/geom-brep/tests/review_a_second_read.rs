//! **Pairs of edges on walls that touch, against samples**: plane cuts of
//! two shafts or balls that touch at the point, at any heading, any lean of
//! the cut's plane off the walls' normal and any radius, stated as conics or
//! as the splines that are them, their starts up to `0.9ε` apart.
//!
//! The truth is each edge's own points: the foot on the other by a dense
//! search, and how far the point stands to its foot's left on the first
//! wall. A side is wrong where the edges first stand `Kε` beside each other
//! the other way; "together" is wrong where a point stands past `ε`; "over"
//! is counted by the lean where they come beside each other farther on.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;

use geom::{Curve3, Surface};
use geom_brep::claim::corner::{Holds, corner_holds};
use geom_brep::claim::edge::{EdgeRun, EdgeSide, EdgeSideRefusal, FaceAt, edge_side};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, NonzeroSign, Point3, Size, Tol, UnitVec3, Vec3};
use test_utils::fuzz;

type Edge = EdgeRun<f64>;

/// `C + cos t·U + sin t·V` over `[0, sweep]`, as its own kind or a spline.
fn conic(
    c: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    from: f64,
    sweep: f64,
    spline: bool,
) -> Option<Edge> {
    let eval = |t: f64| c + u * t.cos() + v * t.sin();
    if spline {
        let h = 0.5 * sweep;
        if h > 1.3 {
            return None;
        }
        let m = from + h;
        let p1 = c + (u * m.cos() + v * m.sin()) * (1.0 / h.cos());
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let net = geom::NurbsCurve3::new(
            knots,
            vec![eval(from), p1, eval(from + sweep)],
            vec![1.0, h.cos(), 1.0],
        )
        .unwrap();
        return Some(EdgeRun {
            carrier: Curve3::Nurbs(Arc::new(net)),
            params: (0.0, 1.0),
            from: SpanEnd::Start,
        });
    }
    // Principal axes.
    let mut t0 = 0.5 * (2.0 * u.dot(v)).atan2(u.dot(u) - v.dot(v));
    if (u * t0.cos() + v * t0.sin()).norm() < (v * t0.cos() - u * t0.sin()).norm() {
        t0 += 0.5 * PI;
    }
    let (a, b) = (u * t0.cos() + v * t0.sin(), v * t0.cos() - u * t0.sin());
    let axis = a.cross(b).normalize();
    let (ra, rb) = (a.norm(), b.norm());
    let carrier = if (ra - rb).abs() < 1e-14 * ra {
        Curve3::circle(c, axis, Size::fixture(ra), a * (1.0 / ra))
    } else {
        Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(c, axis, a * (1.0 / ra)),
            Size::fixture(ra),
            Size::fixture(rb),
        ))
    };
    Some(EdgeRun {
        carrier,
        params: (from - t0, from - t0 + sweep),
        from: SpanEnd::Start,
    })
}

/// The wall of signed radius `r` (outward normal `+x` at the origin, its
/// axis at `-r`), its axis turned `psi` about the normal; a ball where
/// `None`.
#[derive(Clone, Copy, Debug)]
struct Wall {
    r: f64,
    axis: Option<f64>,
}

impl Wall {
    fn surface(self) -> Surface<f64> {
        let x = Vec3::unit_x();
        let at = Point3::origin() - x * self.r;
        let radius = geom::Radius::fixture(self.r.abs(), Tol::witness());
        match self.axis {
            Some(psi) => Surface::Cylinder {
                frame: geom::Frame::new(at, tang(psi), x),
                radius,
            },
            None => Surface::Sphere {
                frame: geom::Frame::new(at, Vec3::unit_z(), x),
                radius,
            },
        }
    }
    /// The normal at `q`, `+x` at the origin.
    fn normal(self, q: Point3<f64>) -> Vec3<f64> {
        let d = q - (Point3::origin() - Vec3::unit_x() * self.r);
        let d = self.axis.map_or(d, |psi| d - tang(psi) * d.dot(tang(psi)));
        d.normalize() * self.r.signum()
    }
    /// Its cut by the plane through the origin, the heading `th` and the
    /// normal leant by `phi` to the heading's left.
    fn cut(self, (th, phi): (f64, f64), sweep: f64, spline: bool, by: Vec3<f64>) -> Option<Edge> {
        let (n, d) = (Vec3::unit_x(), tang(th));
        let left = n.cross(d);
        let m = d.cross(n * phi.cos() + left * phi.sin());
        let o = Point3::origin();
        let Some(psi) = self.axis else {
            // A circle: the plane's foot of the centre.
            let c0 = o - n * self.r;
            let c = c0 + m * ((o - c0).dot(m));
            let u = o - c;
            if u.norm() < 0.05 * self.r.abs() {
                return None;
            }
            return conic(c + by, u, d * u.norm(), 0.0, sweep, spline);
        };
        let a = tang(psi);
        if m.dot(a).abs() < 0.08 {
            return None;
        }
        // The wall's points at the angle t: c0 + r(cos t n + sin t b) + z a.
        let b = a.cross(n);
        let k = |w: Vec3<f64>| w - a * (w.dot(m) / m.dot(a));
        let u = k(n * self.r);
        let mut v = k(b * self.r);
        if v.dot(d) < 0.0 {
            v = -v;
        }
        conic(o - u + by, u, v, 0.0, sweep, spline)
    }
}

/// The tangent direction at the angle `a`: `y` toward `z`.
fn tang(a: f64) -> Vec3<f64> {
    Vec3::new(0.0, a.cos(), a.sin())
}

fn at(e: &Edge, w: f64) -> Point3<f64> {
    e.carrier.eval(e.params.0 + (e.params.1 - e.params.0) * w)
}

/// The nearest point of `e` to `q` near the share `w`.
fn foot(e: &Edge, q: Point3<f64>, mut w: f64) -> f64 {
    let l = e.params.1 - e.params.0;
    for _ in 0..12 {
        let t = e.params.0 + l * w;
        let (d, h) = (e.carrier.eval(t) - q, e.carrier.deriv(t) * l);
        w = (w - d.dot(h) / h.dot(h)).clamp(0.0, 1.0);
    }
    w
}

#[derive(Debug, Clone, Copy)]
struct Truth {
    side: Option<bool>,
    most: f64,
    first: Option<f64>,
}

/// What the samples say of `a` against `b` on `wall`, over the shorter.
fn truth(a: &Edge, b: &Edge, wall: Wall, band: Band) -> Truth {
    let past = band.escalate();
    let len = |e: &Edge| (e.carrier.deriv(e.params.0) * (e.params.1 - e.params.0)).norm();
    let (la, lb) = (len(a), len(b));
    let mut out = Truth {
        side: None,
        most: 0.0,
        first: None,
    };
    let n = 700;
    for k in 0..=n {
        let w = 1e-9_f64.powf(1.0 - f64::from(k) / f64::from(n));
        let q = at(a, w);
        let f = foot(b, q, (w * la / lb).min(1.0));
        if f >= 1.0 {
            break;
        }
        let t = b.params.0 + (b.params.1 - b.params.0) * f;
        let p = b.carrier.eval(t);
        let h = b.carrier.deriv(t).normalize();
        let off = (q - p).dot(wall.normal(p).cross(h));
        let d = (q - p).norm();
        out.most = out.most.max(d);
        if d > past && out.first.is_none() {
            out.first = Some(off);
        }
        if out.side.is_none() && off.abs() > past {
            out.side = Some(off > 0.0);
        }
    }
    out
}

/// How far `a` stands off `b` and beside it, in `ε`, as they run, and where
/// the point the reader knows is.
fn profile(a: &Edge, b: &Edge, wall: Wall, zero: f64, known: Point3<f64>) {
    let o = at(a, 0.0);
    let read = (known - o).norm();
    let mut last = 0;
    for k in 0..=400 {
        let w = 1e-9_f64.powf(1.0 - f64::from(k) / 400.0);
        let q = at(a, w);
        let s = (q - o).norm();
        let f = foot(b, q, w.min(1.0));
        let t = b.params.0 + (b.params.1 - b.params.0) * f;
        let p = b.carrier.eval(t);
        let off = (q - p).dot(wall.normal(p).cross(b.carrier.deriv(t).normalize())) / zero;
        let d = (q - p).norm() / zero;
        let near = (s / read - 1.0).abs() < 0.06;
        if (d > 0.5 && k >= last + 12) || near {
            last = k;
            println!(
                "    s {s:.3e} off {d:.3e} beside {off:.3e}{}",
                if near { "  <- known" } else { "" }
            );
        }
    }
}

fn band(zero: f64) -> Band {
    Band::new(zero, 10.0 * zero).unwrap()
}

fn search(mut run: fuzz::Rng, zero: f64, cases: usize) {
    let band = band(zero);
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let (mut wrong, mut steepest) = (0, 0.0_f64);
    for case in 0..cases {
        let wall = |run: &mut fuzz::Rng| Wall {
            r: run.log_uniform(0.01, 1.0) * [1.0, 1.0, -1.0][run.below(3)],
            axis: [Some(0.0), Some(0.0), Some(run.range(0.0, PI)), None][run.below(4)],
        };
        let first = wall(&mut run);
        let second = if run.below(3) == 0 {
            first
        } else {
            wall(&mut run)
        };
        let th = run.range(0.0, TAU);
        let lean = [
            0.0,
            run.log_uniform(1e-4, 1.4),
            run.log_uniform(0.01, 0.4),
            run.range(0.0, 1.45),
        ][run.below(4)]
            * [1.0, -1.0][run.below(2)];
        let (dth, dl) = match run.below(4) {
            0 => (0.0, 0.0),
            1 => (run.log_uniform(1e-9, 1.0), 0.0),
            2 => (0.0, run.log_uniform(1e-9, 0.5)),
            _ => (run.log_uniform(1e-7, 1.0), run.range(-0.5, 0.5)),
        };
        let sp = [run.below(3) == 0, run.below(3) == 0];
        let (sa, sb) = (run.log_uniform(1e-3, 2.4), run.log_uniform(1e-3, 2.4));
        let by = [0.0, run.range(-0.9, 0.9) * zero][run.below(2)];
        let shift = tang(run.range(0.0, TAU)) * by;
        let Some(a) = first.cut((th, lean), sa, sp[0], Vec3::unit_x() * 0.0) else {
            continue;
        };
        let Some(b) = second.cut((th + dth, lean + dl), sb, sp[1], shift) else {
            continue;
        };
        let surface = first.surface();
        let face = FaceAt {
            surface: &surface,
            normal: Vec3::unit_x(),
        };
        let said = edge_side(&a, &b, face, band);
        let one_wall = first.r.to_bits() == second.r.to_bits() && first.axis == second.axis;
        let kind = format!(
            "{}{}{}",
            if one_wall { "one wall, " } else { "" },
            if sp[0] || sp[1] { "spline" } else { "conics" },
            if dl == 0.0 && dth == 0.0 {
                " one plane"
            } else {
                " two planes"
            }
        );
        let what = match &said {
            Ok(EdgeSide::Clear(clear)) => {
                let left = clear.side() == NonzeroSign::Positive;
                let true_ = truth(&a, &b, first, band);
                if true_.side == Some(!left) {
                    wrong += 1;
                    println!(
                        "WRONG side {case} {kind}: left {left} {true_:?}\n {first:?} {second:?} th {th} lean {lean} dth {dth:e} dl {dl:e} {sp:?} sweeps {sa} {sb} by {by:e}"
                    );
                    profile(&a, &b, first, zero, clear.known().point().point());
                }
                "clear".to_owned()
            }
            Ok(EdgeSide::Together(_)) => {
                let true_ = truth(&a, &b, first, band);
                if true_.most > 1.5 * zero + by.abs() {
                    wrong += 1;
                    println!(
                        "WRONG together {case} {kind}: {true_:?}\n {first:?} {second:?} th {th} lean {lean} dth {dth:e} dl {dl:e} {sp:?} sweeps {sa} {sb} by {by:e}"
                    );
                }
                "together".to_owned()
            }
            Ok(EdgeSide::Over(_)) => {
                let true_ = truth(&a, &b, first, band);
                if true_.side.is_some() {
                    if lean.abs() > steepest {
                        steepest = lean.abs();
                        println!(
                            "over, steepest lean {lean:.4} {true_:?} {first:?} {second:?} dth {dth:e} dl {dl:e} sweeps {sa} {sb}"
                        );
                    }
                    "over, beside farther on".to_owned()
                } else {
                    "over".to_owned()
                }
            }
            Ok(EdgeSide::Apart) => "apart".to_owned(),
            Err(EdgeSideRefusal::InBand(_)) => "in band".to_owned(),
            Err(EdgeSideRefusal::Unread(why)) => {
                format!("unread {why:?}").chars().take(24).collect()
            }
        };
        *tally.entry(format!("{kind}: {what}")).or_default() += 1;
    }
    println!("zero {zero:e}: {tally:#?} wrong {wrong}, over-then-beside up to lean {steepest}");
    assert_eq!(wrong, 0);
}

#[test]
fn cuts_of_two_walls_that_touch_at_a_nanometre() {
    search(fuzz::start("cuts_nm"), 1e-9, fuzz::scaled(1500));
}
#[test]
fn cuts_of_two_walls_that_touch_at_a_micron() {
    search(fuzz::start("cuts_um"), 1e-6, fuzz::scaled(1500));
}
#[test]
fn cuts_of_two_walls_that_touch_at_a_picometre() {
    search(fuzz::start("cuts_pm"), 1e-12, fuzz::scaled(1500));
}

// ---- PR 10814's poses, asked of these readers ----

/// An edge of the plane `x = 0` out of `q`: at the angle `th`, bending by
/// `bend` to its left (none, a line), `long`.
fn leaf(q: Point3<f64>, th: f64, bend: f64, long: f64) -> Edge {
    if bend == 0.0 {
        return EdgeRun {
            carrier: Curve3::line(q, UnitVec3::squared(tang(th))),
            params: (0.0, long),
            from: SpanEnd::Start,
        };
    }
    let centre = q + tang(th + 0.5 * PI) * (1.0 / bend);
    let axis = if bend > 0.0 {
        Vec3::unit_x()
    } else {
        -Vec3::unit_x()
    };
    let r = 1.0 / bend.abs();
    EdgeRun {
        carrier: Curve3::circle(centre, axis, Size::fixture(r), (q - centre).normalize()),
        params: (0.0, (long / r).min(3.0)),
        from: SpanEnd::Start,
    }
}

fn plane() -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y()),
    }
}

fn side_of(a: &Edge, b: &Edge, zero: f64) -> String {
    let s = plane();
    match edge_side(
        a,
        b,
        FaceAt {
            surface: &s,
            normal: Vec3::unit_x(),
        },
        band(zero),
    ) {
        Ok(EdgeSide::Clear(c)) => format!("{:?}", c.side()),
        Ok(EdgeSide::Together(_)) => "Together".into(),
        Ok(EdgeSide::Over(_)) => "Over".into(),
        Ok(EdgeSide::Apart) => "Apart".into(),
        Err(EdgeSideRefusal::InBand(_)) => "in band".into(),
        Err(EdgeSideRefusal::Unread(w)) => format!("unread {w:?}"),
    }
}

fn holds(e: &Edge, b: [&Edge; 2], zero: f64) -> String {
    let s = plane();
    match corner_holds(
        e,
        b,
        FaceAt {
            surface: &s,
            normal: Vec3::unit_x(),
        },
        band(zero),
    ) {
        Ok(Holds::In) => "In".into(),
        Ok(h) => format!("{h:?}"),
        Err(EdgeSideRefusal::InBand(_)) => "in band".into(),
        Err(EdgeSideRefusal::Unread(w)) => format!("unread {w:?}"),
    }
}

/// `meets` as `star::corner::Corner` puts it together from `corner_holds`.
fn share(a: [&Edge; 2], b: [&Edge; 2], zero: f64) -> String {
    let mut open = None;
    let asked = [(b[0], a), (b[1], a), (a[0], b), (a[1], b)];
    let read: Vec<_> = asked.iter().map(|(e, c)| holds(e, *c, zero)).collect();
    if read.iter().any(|r| r == "In") {
        return "share".into();
    }
    for r in &read {
        if r.contains("band") || r.contains("unread") || r == "OneBound" {
            open = Some(r.clone());
        }
    }
    let one = |p: [&str; 2]| read[0].contains(p[0]) && read[1].contains(p[1]);
    if one(["First", "Second"]) && open.is_none() {
        return "share".into();
    }
    open.unwrap_or_else(|| "nothing".into())
}

/// The arc-end poses of PR 10814: a unit arc below its touch, against a
/// line, small or wide arc touching it from either side, the second's end
/// `x` from the touch and `0.9ε` off the first. Both run ways are read, with
/// the first's either arm out of the same point.
#[test]
fn arc_ends_in_a_touch_answer_as_the_touch() {
    let mut out = BTreeMap::<String, usize>::new();
    let mut bad = Vec::new();
    for zero in [1e-6, 1e-9, 1e-12] {
        let bends = [0.0_f64, 1.0, 20.0, 2.5, 0.6 / 1.69, 0.7 / 0.04];
        for (i, &ka) in bends.iter().enumerate() {
            for (j, &kb) in bends.iter().enumerate() {
                for below in [true, false] {
                    if i == j && (below || ka == 0.0) {
                        continue;
                    }
                    let (ka, kb): (f64, f64) = (-ka, if below { -kb } else { kb });
                    let arc = (2.0 * 0.9 * zero / (ka - kb).abs()).sqrt();
                    for x in [-arc, 0.0, arc] {
                        for ahead in [true, false] {
                            // Each curve's point and slope at x off the touch.
                            let run = |k: f64, ahead: bool| {
                                let phi = (k * x).asin();
                                let q = Point3::origin()
                                    + tang(0.0) * x
                                    + tang(0.5 * PI) * (0.5 * k * x * x);
                                let th = if ahead { phi } else { phi + PI };
                                leaf(q, th, if ahead { k } else { -k }, 0.8 / k.abs().max(1.0))
                            };
                            let (a, b) = (run(ka, ahead), run(kb, ahead));
                            // `b` above `a` where kb > ka; left is up ahead, down back.
                            let want = if (kb > ka) == ahead {
                                "Positive"
                            } else {
                                "Negative"
                            };
                            let got = side_of(&b, &a, zero);
                            *out.entry(format!(
                                "{} {}",
                                if got == want { "agrees" } else { "DIFFERS" },
                                if got == want { "" } else { &got }
                            ))
                            .or_default() += 1;
                            if got != want {
                                bad.push(format!("{zero:e} ka {ka} kb {kb} x {x:e} ahead {ahead}: {got}, touch says {want}"));
                            }
                        }
                    }
                }
            }
        }
    }
    println!("{out:#?}");
    for b in bad.iter().take(40) {
        println!("{b}");
    }
}

/// The corner poses of PR 10814, each with what its rows say.
#[test]
fn corner_poses_of_the_touch_rows() {
    let zero = 1e-9;
    let o = Point3::origin();
    let (h, l) = (0.5 * PI, 1.0);
    let row = |name: &str, got: String, want: &str| {
        println!(
            "{} {name}: got {got}, rows say {want}",
            if got == want || (want == "None" && got != "share" && got != "nothing") {
                "same  "
            } else {
                "DIFFER"
            }
        );
    };
    for (off, want) in [
        (0.5, "nothing"),
        (5.0, "None"),
        (50.0, "share"),
        (5000.0, "share"),
    ] {
        for (la, lb, w) in [
            (1.0, 1.0, want),
            (0.01, 1.0, if off > 1000.0 { "share" } else { "nothing" }),
        ] {
            let a = [leaf(o, -h, 0.0, la), leaf(o, 0.0, 0.0, la)];
            let b = [leaf(o, -off * zero, 0.0, lb), leaf(o, h, 0.0, lb)];
            row(
                &format!("straight, {off}e a metre, {la} by {lb}"),
                share([&a[0], &a[1]], [&b[0], &b[1]], zero),
                w,
            );
        }
    }
    for (gap, want) in [(0.5, "nothing"), (5.0, "None"), (30.0, "share")] {
        let x = (2.0 * gap * zero).sqrt();
        for (la, lb) in [(x, x), (x, 3.0 * x), (3.0 * x, x)] {
            // Under the outer arc, and over the inner.
            let a = [leaf(o, -h, 0.0, la), leaf(o, 0.0, -1.0, la)];
            let b = [leaf(o, 0.0, -2.0, lb), leaf(o, h, 0.0, lb)];
            row(
                &format!("abutting arcs, {gap}e apart, {la:.1e} by {lb:.1e}"),
                share([&a[0], &a[1]], [&b[0], &b[1]], zero),
                want,
            );
        }
    }
    // The horn between a unit arc and one of 0.4 inside it, both ahead.
    let horn = [leaf(o, 0.0, -2.5, 0.5), leaf(o, 0.0, -1.0, 0.5)];
    let left_back = |k: f64| [leaf(o, PI, k, 0.5), leaf(o, 0.0, -k, 0.5)];
    let right = |k: f64| [leaf(o, PI, k, 0.5), leaf(o, 0.0, -k, 0.5)];
    let _ = right;
    for (name, k, want) in [
        ("unit", 1.0, "share"),
        ("0.7", 1.0 / 0.7, "share"),
        ("0.4", 2.5, "nothing"),
    ] {
        let c = left_back(k);
        row(
            &format!("horn by {name}"),
            share([&horn[0], &horn[1]], [&c[0], &c[1]], zero),
            want,
        );
    }
    let kiss = [leaf(o, 0.0, 2.5, 0.5), leaf(o, PI, -2.5, 0.5)];
    row(
        "horn by a kiss",
        share([&horn[0], &horn[1]], [&kiss[0], &kiss[1]], zero),
        "nothing",
    );
    // All but the horn.
    let all = [&horn[1], &horn[0]];
    row(
        "all but a horn by the same all",
        share(all, all, zero),
        "share",
    );
    row(
        "all but a horn by a ray in the horn",
        holds(&leaf(o, 0.0, -1.7, 0.5), all, zero),
        "Out",
    );
    row(
        "the horn by a ray in it",
        holds(&leaf(o, 0.0, -1.7, 0.5), [&horn[0], &horn[1]], zero),
        "In",
    );
    // Ties that chain: the third runs with both of two that part.
    let g = 0.8 * zero;
    let (r0, r1, r2) = (
        leaf(o, 0.0, 0.0, l),
        leaf(o, g, 0.0, l),
        leaf(o, -g, 0.0, l),
    );
    row("a chain of ties", side_of(&r1, &r2, zero), "None");
    row(
        "a chain of ties, corner all but the hair",
        share([&r0, &leaf(o, 2.5, 0.0, l)], [&r1, &r2], zero),
        "None",
    );
    // Every fifteen degrees, by turn: straight corners.
    let (mut same, mut unread) = (0, 0);
    for a0 in 0..1 {
        for a1 in 1..24 {
            for b0 in 0..24 {
                for b1 in 0..24 {
                    if b0 == b1 {
                        continue;
                    }
                    let r = |k: i32| leaf(o, f64::from(k) * PI / 12.0, 0.0, l);
                    let p = |f: i32, t: i32| (t - f).rem_euclid(24);
                    let want = p(b0, a0) < p(b0, b1) || p(a0, b0) < p(a0, a1);
                    let got = share([&r(a0), &r(a1)], [&r(b0), &r(b1)], zero);
                    if got == if want { "share" } else { "nothing" } {
                        same += 1
                    } else {
                        unread += 1;
                        if unread < 15 {
                            println!("DIFFER straight {a0} {a1} {b0} {b1}: {got} want {want}");
                        }
                    }
                }
            }
        }
    }
    println!("straight corners every fifteen degrees: {same} same, {unread} not");
}

/// Two shafts along one ruling, each cut by its own plane
/// `z = gx·x + gy·y` through a point of it: which poses read a rim against
/// the other's on the wrong side, for bodies to be built of.
#[test]
fn rims_of_two_shafts_cut_by_two_planes() {
    let zero = Tol::witness().eps();
    let band = band(zero);
    let mut run = fuzz::start("rims_two_shafts");
    let (mut wrong, mut clear, mut other) = (0, 0, 0);
    for _ in 0..fuzz::scaled(4000) {
        let walls = [
            run.log_uniform(0.1, 1.0),
            run.log_uniform(0.1, 1.0) * [1.0, -1.0][run.below(2)],
        ]
        .map(|r| Wall {
            r,
            axis: Some(0.5 * PI),
        });
        let size = |run: &mut fuzz::Rng| {
            [0.0, run.range(-1.0, 1.0), run.range(-0.1, 0.1), 0.25, 0.5][run.below(5)]
        };
        let (gx, gy) = (size(&mut run), size(&mut run));
        let (dx, dy) = match run.below(4) {
            0 => (run.log_uniform(1e-4, 0.5), 0.0),
            1 => (-run.log_uniform(1e-4, 0.5), 0.0),
            2 => (run.range(-0.3, 0.3), run.log_uniform(1e-7, 0.1)),
            _ => (run.range(-0.3, 0.3), 0.0),
        };
        let g = [(gx, gy), (gx + dx, gy + dy)];
        for back in [false, true] {
            // The plane holds `d` and `(1, 0, gx)`.
            let edges = [0, 1].map(|k| {
                let (gx, gy) = g[k];
                let th = gy.atan() + if back { PI } else { 0.0 };
                let d = if back {
                    -tang(gy.atan())
                } else {
                    tang(gy.atan())
                };
                let _ = th;
                let left = Vec3::unit_x().cross(d);
                let m = Vec3::new(-gx, -gy, 1.0);
                // n cos phi + left sin phi lies in the plane.
                let phi = (-m.dot(Vec3::unit_x())).atan2(m.dot(left));
                walls[k]
                    .cut(
                        (gy.atan() + if back { PI } else { 0.0 }, phi),
                        PI,
                        false,
                        Vec3::unit_x() * 0.0,
                    )
                    .unwrap()
            });
            let surface = walls[0].surface();
            let face = FaceAt {
                surface: &surface,
                normal: Vec3::unit_x(),
            };
            match edge_side(&edges[0], &edges[1], face, band) {
                Ok(EdgeSide::Clear(c)) => {
                    clear += 1;
                    let left = c.side() == NonzeroSign::Positive;
                    if truth(&edges[0], &edges[1], walls[0], band).side == Some(!left) {
                        wrong += 1;
                        println!(
                            "SHAFTS {:?} {:?} {:?} {:?} {:?} {:?}",
                            walls[0].r, walls[1].r, g[0].0, g[0].1, g[1].0, g[1].1
                        );
                        profile(
                            &edges[0],
                            &edges[1],
                            walls[0],
                            zero,
                            c.known().point().point(),
                        );
                    }
                }
                _ => other += 1,
            }
        }
    }
    println!("{zero:e}: {wrong} wrong of {clear} clear, {other} others");
}

/// The rim of the wall of signed radius `r` cut by `z = gx·x + gy·y`, one
/// way round from the origin or the other.
fn rim(r: f64, (gx, gy): (f64, f64), back: bool, sweep: f64) -> Edge {
    let d = if back {
        -tang(gy.atan())
    } else {
        tang(gy.atan())
    };
    let m = Vec3::new(-gx, -gy, 1.0);
    let left = Vec3::unit_x().cross(d);
    let phi = (-m.dot(Vec3::unit_x())).atan2(m.dot(left));
    let wall = Wall {
        r,
        axis: Some(0.5 * PI),
    };
    wall.cut(
        (gy.atan() + if back { PI } else { 0.0 }, phi),
        sweep,
        false,
        Vec3::unit_x() * 0.0,
    )
    .unwrap()
}

/// The greatest lean at which two rims in one plane, 0.1 m and 0.3 m round,
/// read `Over` though they come beside each other farther on.
#[test]
fn how_far_over_reaches_on_two_shafts() {
    for zero in [1e-6, 1e-9, 1e-12] {
        for (r1, r2) in [(0.1, 0.3), (0.1, -0.3), (0.3, 0.1)] {
            let mut most = 0.0_f64;
            let mut least_side = 9.0_f64;
            for k in 0..=400 {
                let gx = 1e-4 * 3000.0_f64.powf(f64::from(k) / 400.0);
                let wall = Wall {
                    r: r1,
                    axis: Some(0.5 * PI),
                };
                let (a, b) = (
                    rim(r1, (gx, 0.0), false, 3.0),
                    rim(r2, (gx, 0.0), false, 3.0),
                );
                let s = wall.surface();
                match edge_side(
                    &a,
                    &b,
                    FaceAt {
                        surface: &s,
                        normal: Vec3::unit_x(),
                    },
                    band(zero),
                ) {
                    Ok(EdgeSide::Over(_)) if truth(&a, &b, wall, band(zero)).side.is_some() => {
                        most = most.max(gx)
                    }
                    Ok(EdgeSide::Clear(_)) => least_side = least_side.min(gx),
                    _ => {}
                }
            }
            println!(
                "{zero:e}: rims {r1} and {r2}: over, beside farther on, up to a lean of {most:.5}; a side from {least_side:.5}"
            );
        }
    }
}

/// **A corner between a shaft's rim and its ruling answers for the rim of a
/// shaft that touches it** by where that rim runs: 0.2059 m within 0.7957 m,
/// cut at slopes 0.25 and 0.2604, both rising by 0.5 across.
#[test]
fn a_corner_at_a_touching_shafts_rim() {
    let zero = Tol::witness().eps();
    let (r1, r2, g1, g2) = (
        0.2058891604233344,
        0.7957092230804522,
        (0.25, 0.5),
        (0.2603692908332507, 0.5),
    );
    for back in [false, true] {
        for swap in [false, true] {
            let ((r1, g1), (r2, g2)) = if swap {
                ((r2, g2), (r1, g1))
            } else {
                ((r1, g1), (r2, g2))
            };
            let (own, other) = (rim(r1, g1, back, PI), rim(r2, g2, back, PI));
            let wall = Wall {
                r: r1,
                axis: Some(0.5 * PI),
            };
            let down = EdgeRun {
                carrier: Curve3::line(Point3::origin(), UnitVec3::squared(-Vec3::unit_z())),
                params: (0.0, 1.0),
                from: SpanEnd::Start,
            };
            // The material is under the rim: counterclockwise about +x, from
            // the ruling to a rim along +y, or from one along −y to it.
            let bounds = if back { [&own, &down] } else { [&down, &own] };
            let s = wall.surface();
            let face = FaceAt {
                surface: &s,
                normal: Vec3::unit_x(),
            };
            let said = corner_holds(&other, bounds, face, band(zero));
            let side = truth(&other, &own, wall, band(zero)).side;
            // Left of a rim along +y is up, out of the corner.
            let inside = side.map(|left| left == back);
            println!(
                "{zero:e} back {back} swap {swap}: corner says {said:?}, samples say inside {inside:?}"
            );
        }
    }
}
