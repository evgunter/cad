//! **Windows cut in a screw's walls, by closed form**: one line for each
//! scene, with what the Boolean answers, the walls and windows of the body,
//! how far its volume is from the closed form in units of `ε · area`, and
//! whether tier 3, the census and the mesh pass. A scene whose name starts
//! with `near` brings a window within a few ε of something else; either a
//! right body or a refusal is right there.
//!
//! `cargo run -p sweep --example screw_window_probe -- [part of a name]`
//! (`CAD_TOLERANCE_EPS` picks the row).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use std::time::Instant;

use geom_core::{ArcSweep, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Center, ConstructedProfile, SketchPlane, Start, start};
use sweep::{
    ExtrudeSide, Extrusion, Revolution, RevolveAxis, ScrewExtent, ScrewSection, screw_sweep,
};
use topo::{AtRestBody, BooleanError, BooleanResult};

type Solid = AtRestBody<f64>;
type Made = Result<BooleanResult<f64>, BooleanError>;

const MM: f64 = 1.0e-3;

fn tol() -> Tol {
    Tol::witness()
}
fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x * MM, y * MM)
}

#[derive(Clone, Copy)]
struct Pose {
    o: Point3<f64>,
    u: Vec3<f64>,
    v: Vec3<f64>,
    w: Vec3<f64>,
}

impl Pose {
    fn upright() -> Self {
        let e = Vec3::new;
        Self {
            o: Point3::origin(),
            u: e(1.0, 0.0, 0.0),
            v: e(0.0, 1.0, 0.0),
            w: e(0.0, 0.0, 1.0),
        }
    }
    /// A frame turned about a skew direction by an angle of no round part.
    fn skew() -> Self {
        let k = Vec3::new(3.0, -1.0, 2.0) / 14.0_f64.sqrt();
        let (s, c) = 1.234_f64.sin_cos();
        let turn = |x: Vec3<f64>| x * c + k.cross(x) * s + k * (k.dot(x) * (1.0 - c));
        Self {
            o: Point3::new(-0.031, 0.27, 0.013),
            u: turn(Vec3::new(1.0, 0.0, 0.0)),
            v: turn(Vec3::new(0.0, 1.0, 0.0)),
            w: turn(Vec3::new(0.0, 0.0, 1.0)),
        }
    }
    fn square(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * (h * MM), self.u, self.v, tol())
    }
    fn along(&self, h: f64) -> SketchPlane<f64> {
        sweep::test_support::sketch_from_axes(self.o + self.w * (h * MM), self.u, self.w, tol())
    }
    fn rod(&self, r: f64, (a, b): (f64, f64)) -> Solid {
        let round = profile::circle(p(0.0, 0.0), r * MM, tol()).unwrap();
        let round = ConstructedProfile::new(self.square(a), vec![round.loop_]);
        let along = Extrusion::straight((b - a) * MM, ExtrudeSide::Along);
        sweep::extrude(&round.validate(tol()).unwrap(), along, tol())
            .unwrap()
            .body
    }
    /// A bar twisted about `(0, 0)`, its section a polygon.
    fn twisted(&self, corners: &[(f64, f64)], (climb, length): (f64, f64)) -> Solid {
        let mut path = start(p(corners[0].0, corners[0].1))
            .line_to(p(corners[1].0, corners[1].1), tol())
            .unwrap();
        for c in &corners[2..] {
            path = path.line_to(p(c.0, c.1), tol()).unwrap();
        }
        let whole = path.line_to(Start, tol()).unwrap();
        self.swept(
            &ConstructedProfile::new(self.square(0.0), vec![whole.into()]),
            (climb, length),
        )
    }
    fn swept(&self, profile: &ConstructedProfile<f64>, (climb, length): (f64, f64)) -> Solid {
        let profile = profile.clone().validate(tol()).unwrap();
        let section = ScrewSection::Across {
            profile: &profile,
            at: p(0.0, 0.0),
        };
        let long = ScrewExtent::Turns(length / climb.abs());
        screw_sweep(section, climb * MM, long, tol()).unwrap().body
    }
    /// A bar whose four sides bow in to 1.4 from the axis, corners at 2.2.
    fn bowed(&self, by: (f64, f64)) -> Solid {
        let (a, c) = (2.2, 4.825);
        let arc = |x: f64, y: f64, to: Point2<f64>| Center {
            c: p(x, y),
            winding: ArcSweep::Cw,
            p: to,
        };
        let path = start(p(-a, -a)).arc_to(arc(0.0, -c, p(a, -a)), tol());
        let path = path.unwrap().arc_to(arc(c, 0.0, p(a, a)), tol());
        let path = path.unwrap().arc_to(arc(0.0, c, p(-a, a)), tol());
        let last = Center {
            c: p(-c, 0.0),
            winding: ArcSweep::Cw,
            p: Start,
        };
        let whole = path.unwrap().arc_to(last, tol()).unwrap();
        self.swept(
            &ConstructedProfile::new(self.square(0.0), vec![whole.into()]),
            by,
        )
    }
    fn coil(&self, (about, wire): (f64, f64), climb: f64, turns: f64) -> Solid {
        let ring = profile::circle(p(about, 0.0), wire * MM, tol()).unwrap();
        let section = ConstructedProfile::new(self.along(0.0), vec![ring.loop_])
            .validate(tol())
            .unwrap();
        let section = ScrewSection::Beside {
            profile: &section,
            axis: RevolveAxis {
                origin: p(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
        };
        screw_sweep(section, climb * MM, ScrewExtent::Turns(turns), tol())
            .unwrap()
            .body
    }
    /// A frustum about the axis.
    fn frustum(&self, (r0, r1): (f64, f64), (a, b): (f64, f64)) -> Solid {
        let path = start(p(0.0, a)).line_to(p(r0, a), tol()).unwrap();
        let path = path.line_to(p(r1, b), tol()).unwrap();
        let path = path.line_to(p(0.0, b), tol()).unwrap();
        let whole = path.line_to(Start, tol()).unwrap();
        let section = ConstructedProfile::new(self.along(0.0), vec![whole.into()])
            .validate(tol())
            .unwrap();
        let axis = RevolveAxis {
            origin: p(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        sweep::revolve(&section, axis, Revolution::Full, tol())
            .unwrap()
            .body
    }
}

/// The area of a section star-shaped about the axis, within `r` of it: in
/// closed form for a polygon, a triangle to the axis at a time.
fn within(corners: &[(f64, f64)], r: f64) -> f64 {
    let n = corners.len();
    (0..n)
        .map(|k| {
            let (a, b) = (corners[k], corners[(k + 1) % n]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let len = dx.hypot(dy);
            let d = (a.0 * b.1 - a.1 * b.0) / len;
            let (from, to) = ((a.0 * dx + a.1 * dy) / len, (b.0 * dx + b.1 * dy) / len);
            let half = if r > d { (r * r - d * d).sqrt() } else { 0.0 };
            let (lo, hi) = (from.clamp(-half, half), to.clamp(-half, half));
            let angle = |x: f64| x.atan2(d);
            let round = (angle(lo) - angle(from)) + (angle(to) - angle(hi));
            0.5 * d * (hi - lo) + 0.5 * r * r * round
        })
        .sum()
}
/// [`within`] of the bowed section, by a sum over angles of an eighth.
fn bowed_within(r: f64) -> f64 {
    let n = 2_000_000;
    let h = PI / 4.0 / f64::from(n);
    let rho = |t: f64| {
        let m = 4.825 * t.cos();
        m - (m * m - 4.825 * 4.825 + 3.425 * 3.425).sqrt()
    };
    let sum: f64 = (0..n)
        .map(|i| rho((f64::from(i) + 0.5) * h).min(r).powi(2) / 2.0 * h)
        .sum();
    8.0 * sum
}
fn disc(r: f64) -> f64 {
    PI * r * r
}

/// What one line says of a body.
fn line(name: &str, made: Made, want: f64, from: Instant) -> Option<Solid> {
    let took = from.elapsed().as_secs_f64();
    let body = match made {
        Err(e) => {
            let says = e.to_string();
            let says: String = says.chars().take(230).collect();
            println!("{name}: REFUSED {says} ({took:.1} s)");
            return None;
        }
        Ok(BooleanResult::Empty) => {
            println!("{name}: EMPTY");
            return None;
        }
        Ok(BooleanResult::Body(b)) => b,
    };
    let solid = &body.body;
    let (mut walls, mut rings) = (0, 0);
    for (f, face) in solid.faces() {
        if solid.face_surface(f).unwrap().screw().is_some() {
            walls += 1;
            rings += face.rings.len();
        }
    }
    let tier = match topo::validate_geometric(solid, tol()) {
        Ok(()) => "ok".into(),
        Err(e) => format!("{e:?}").chars().take(200).collect::<String>(),
    };
    let census = match topo::validate_pseudomanifold(solid, body.contacts(), tol()) {
        Ok(()) => "ok".into(),
        Err(e) => format!("{e:?}").chars().take(90).collect::<String>(),
    };
    let at = topo::test_support::pinned_resolution(tol());
    let m = topo::mass_properties(solid, tol(), at)
        .unwrap()
        .met()
        .expect("met")
        .enclosure();
    let (lo, hi) = m.volume.expect("volume").pair();
    let want = want * 1.0e-9;
    let mid = 0.5 * (lo + hi);
    let unit = tol().eps() * m.surface_area;
    let off = (mid - want) / unit;
    let verdict = if lo - unit / 3.9 <= want && want <= hi + unit / 3.9 {
        "RIGHT"
    } else {
        "WRONG VOLUME"
    };
    let mesh = match mesh::tessellate(solid, 1.0e-4, tol()) {
        Err(e) => format!("no mesh: {e}").chars().take(120).collect(),
        Ok(mesh) => {
            let mut v = 0.0;
            for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
                let [a, b, c] = t.map(|i| mesh.positions[i as usize] - solid_origin(solid));
                v += a.dot(b.cross(c)) / 6.0;
            }
            format!("mesh {:+.3}%", 100.0 * (v - want) / want)
        }
    };
    println!(
        "{name}: {verdict} walls {walls} windows {rings} off {off:+.3} half-width {:.3} tier3 {tier} census {census} {mesh} ({took:.1} s)",
        0.5 * (hi - lo) / unit
    );
    Some(solid.clone())
}
fn solid_origin(_: &Solid) -> Point3<f64> {
    Point3::origin()
}

fn main() {
    let eps = tol().eps() / MM;
    let only = std::env::args().nth(1).unwrap_or_default();
    let on = |name: &str| name.contains(&only);
    let oblong = [(-2.1, -1.75), (2.1, -1.75), (2.1, 1.75), (-2.1, 1.75)];
    let uneven = [(-2.6, -1.3), (2.3, -1.55), (2.05, 1.9), (-2.45, 1.65)];
    let three = [(-3.0, -1.5), (2.7, -1.6), (-0.1, 3.2)];
    let nine = |f: &dyn Fn(&str, Pose, f64)| {
        for (s, pose) in [("upright", Pose::upright()), ("skew", Pose::skew())] {
            for (h, hand) in [("right", 1.0), ("left", -1.0)] {
                f(&format!("{h} {s}"), pose, hand);
            }
        }
    };
    // Families of sections, either hand and stance.
    nine(&|at, pose, hand| {
        for (shape, corners, radii, climb) in [
            ("oblong", &oblong[..], [1.76, 2.2], 10.0),
            ("uneven", &uneven[..], [1.7, 2.1], 7.3),
            ("three", &three[..], [1.75, 2.6], 21.0),
        ] {
            if !on(&format!("bar {shape} {at}")) {
                continue;
            }
            let bar = pose.twisted(corners, (hand * climb, 5.0));
            let area = within(corners, 1.0e3);
            for r in radii {
                let tool = pose.rod(r, (1.1, 3.37));
                let name = |op: &str| format!("bar {shape} {at} r{r} {op}");
                let kept = within(corners, r) * 2.27;
                let now = Instant::now;
                let (t, whole) = (now(), area * 5.0);
                line(
                    &name("cut"),
                    topo::subtract(&bar, &tool, tol()),
                    whole - kept,
                    t,
                );
                let t = now();
                let both = whole + disc(r) * 2.27 - kept;
                line(&name("bar+tool"), topo::union(&bar, &tool, tol()), both, t);
                let t = now();
                line(&name("tool+bar"), topo::union(&tool, &bar, tol()), both, t);
                let t = now();
                line(
                    &name("tool-bar"),
                    topo::subtract(&tool, &bar, tol()),
                    disc(r) * 2.27 - kept,
                    t,
                );
            }
        }
        if on(&format!("bowed {at}")) {
            let bar = pose.bowed((hand * 12.0, 4.0));
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(1.8, (1.0, 2.5)), tol());
            let want = 4.0 * bowed_within(9.0) - 1.5 * bowed_within(1.8);
            line(&format!("bowed {at} cut"), cut, want, t);
        }
        if on(&format!("coil {at}")) {
            let (about, wire, climb, turns) = (5.0, 0.5, 2.0, 1.3);
            let coil = pose.coil((about, wire), hand * climb, turns);
            let whole = TAU * about * disc(wire);
            for r in [4.8, 5.3] {
                let s: f64 = (r - about) / wire;
                let (root, angle) = ((1.0 - s * s).sqrt(), s.acos());
                let past = TAU
                    * (about * wire * wire * (angle - s * root)
                        + 2.0 / 3.0 * (wire * root).powi(3));
                let t = Instant::now();
                let cut = topo::subtract(&coil, &pose.rod(r, (0.7, 1.9)), tol());
                let want = turns * whole - 0.6 * (whole - past);
                line(&format!("coil {at} r{r} cut"), cut, want, t);
            }
        }
    });
    // Several windows and steps, one after another.
    let (pose, climb) = (Pose::skew(), -10.0);
    let area = within(&oblong, 1.0e3);
    let inside = |r: f64| within(&oblong, r);
    let bar = pose.twisted(&oblong, (climb, 6.0));
    if on("many") {
        let mut left = bar.clone();
        let (mut want, mut core) = (6.0 * area, 0.0);
        for (k, (r, a, b)) in [
            (1.9, 0.5, 1.0),
            (2.0, 1.5, 2.0),
            (1.8, 2.0, 2.6),
            (1.95, 3.0, 3.3),
            (1.85, 5.0, 5.9),
        ]
        .into_iter()
        .enumerate()
        {
            let less = want - inside(r) * (b - a);
            let t = Instant::now();
            let cut = topo::subtract(&left, &pose.rod(r, (a, b)), tol());
            match line(&format!("many cut {k}"), cut, less, t) {
                Some(next) => (left, want, core) = (next, less, core + b - a),
                None => break,
            }
        }
        // The last window is past the core.
        let past = if core > 2.0 { 0.9 } else { 0.0 };
        // Plugs: one narrower than its window, one that fills it and more.
        let t = Instant::now();
        let plug = topo::union(&left, &pose.rod(1.5, (0.2, 4.0)), tol());
        line(
            "many then a core put back",
            plug,
            want + disc(1.5) * (core - past),
            t,
        );
        let t = Instant::now();
        let neck = topo::intersect(&left, &pose.rod(2.3, (-1.0, 7.0)), tol());
        let want = want - 6.0 * (area - inside(2.3));
        line("many then turned down", neck, want, t);
    }
    // A groove round the bar, then a window in what it left.
    if on("groove") {
        let blank = pose.rod(4.0, (1.0, 3.0));
        let ring = topo::subtract(&blank, &pose.rod(2.2, (0.0, 5.0)), tol());
        let ring = ring.unwrap().body().unwrap().body.clone();
        let t = Instant::now();
        let want = 6.0 * area - 2.0 * (area - inside(2.2));
        let turned = topo::subtract(&bar, &ring, tol());
        if let Some(turned) = line("groove", turned, want, t) {
            let t = Instant::now();
            let cut = topo::subtract(&turned, &pose.rod(1.85, (1.4, 2.5)), tol());
            line(
                "groove and a window in it",
                cut,
                want - 1.1 * inside(1.85),
                t,
            );
            let t = Instant::now();
            let cut = topo::subtract(&turned, &pose.rod(1.85, (0.6, 3.5)), tol());
            line(
                "groove and a window past it",
                cut,
                want - 2.9 * inside(1.85),
                t,
            );
            let t = Instant::now();
            let cut = topo::subtract(&turned, &pose.rod(2.4, (0.5, 3.5)), tol());
            let want = 6.0 * area - 2.0 * area - inside(2.4);
            line("groove and a wider window past it", cut, want, t);
        }
    }
    // Close to something, in units of the tolerance.
    for by in [0.3, 0.9, 1.5, 3.0, 10.0, 30.0, 1.0e3, 1.0e4] {
        let gap = by * eps;
        if gap > 0.3 {
            continue;
        }
        let name = |what: &str| format!("near {what} by {by} eps");
        if on(&name("an end")) {
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(1.9, (gap, 2.0)), tol());
            line(
                &name("an end"),
                cut,
                6.0 * area - inside(1.9) * (2.0 - gap),
                t,
            );
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(1.9, (4.0, 6.0 - gap)), tol());
            line(
                &name("an end, the far"),
                cut,
                6.0 * area - inside(1.9) * (2.0 - gap),
                t,
            );
        }
        if on(&name("a window")) {
            let first = topo::subtract(&bar, &pose.rod(1.9, (1.0, 2.0)), tol());
            let first = first.unwrap().body().unwrap().body.clone();
            let t = Instant::now();
            let cut = topo::subtract(&first, &pose.rod(1.9, (2.0 + gap, 3.0)), tol());
            line(
                &name("a window"),
                cut,
                6.0 * area - inside(1.9) * (2.0 - gap),
                t,
            );
            let t = Instant::now();
            let cut = topo::subtract(&first, &pose.rod(2.0, (2.0 + gap, 3.0)), tol());
            let want = 6.0 * area - inside(1.9) - inside(2.0) * (1.0 - gap);
            line(&name("a window, wider"), cut, want, t);
            // Beside: the step between two radii is the strip.
            let t = Instant::now();
            let cut = topo::subtract(&first, &pose.rod(1.9 + gap, (1.5, 3.0)), tol());
            let want = 6.0 * area - 0.5 * inside(1.9) - inside(1.9 + gap) * 1.5;
            line(&name("a window, a hair wider"), cut, want, t);
        }
        if on(&name("a strut")) {
            // The corner is hypot(2.1, 1.75) off; the gap along the side.
            let half = 2.1 - gap;
            let r = half.hypot(1.75);
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(r, (1.0, 2.0)), tol());
            line(&name("a strut"), cut, 6.0 * area - inside(r), t);
        }
        if on(&name("a side")) {
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(1.75 + gap, (1.0, 2.0)), tol());
            line(&name("a side"), cut, 6.0 * area - inside(1.75 + gap), t);
        }
        if by > 10.0 && on(&name("a thin tool")) {
            let t = Instant::now();
            let cut = topo::subtract(&bar, &pose.rod(1.9, (1.0, 1.0 + gap)), tol());
            line(&name("a thin tool"), cut, 6.0 * area - inside(1.9) * gap, t);
        }
    }
    // Tools that are not square to the axis or round about it.
    if on("odd") {
        let t = Instant::now();
        let cone = pose.frustum((1.85, 2.0), (1.0, 3.0));
        line("odd: a frustum", topo::subtract(&bar, &cone, tol()), 0.0, t);
        let t = Instant::now();
        let cone = pose.frustum((0.5, 3.2), (1.0, 3.0));
        line(
            "odd: a steep frustum",
            topo::subtract(&bar, &cone, tol()),
            0.0,
            t,
        );
        let aside = Pose {
            o: pose.o + pose.u * (0.3 * MM),
            ..pose
        };
        let t = Instant::now();
        let drill = aside.rod(1.9, (1.0, 3.0));
        line(
            "odd: a drill aside",
            topo::subtract(&bar, &drill, tol()),
            0.0,
            t,
        );
        let across = Pose {
            o: pose.o + pose.w * (2.0 * MM),
            u: pose.v,
            v: pose.w,
            w: pose.u,
        };
        let t = Instant::now();
        let drill = across.rod(0.4, (-5.0, 5.0));
        line(
            "odd: a drill across",
            topo::subtract(&bar, &drill, tol()),
            0.0,
            t,
        );
        let t = Instant::now();
        let plate = across.twisted(
            &[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)],
            (40.0, 5.0),
        );
        line(
            "odd: a twisted bar across",
            topo::subtract(&bar, &plate, tol()),
            0.0,
            t,
        );
    }
}
