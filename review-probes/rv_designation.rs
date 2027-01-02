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
    use topo::test_support::*;
    let pose = Pose::skew();
    let oblong = [(-2.1, -1.75), (2.1, -1.75), (2.1, 1.75), (-2.1, 1.75)];
    let bar = pose.twisted(&oblong, (-10.0, 6.0));
    let make = |r: f64, a: f64, b: f64| {
        topo::subtract(&bar, &pose.rod(r, (a, b)), tol())
            .unwrap()
            .body()
            .unwrap()
            .body
            .clone()
    };
    let say = |what: &str, body: &topo::Body<f64>| {
        let m = measure_unvalidated(body, tol(), pinned_resolution(tol()));
        let m = match m {
            Ok(m) => format!(
                "{:.6e}",
                m.met().unwrap().enclosure().volume.unwrap().pair().0
            ),
            Err(e) => format!("{e}"),
        };
        let v = match topo::validate_geometric(body, tol()) {
            Ok(()) => "ok".into(),
            Err(e) => format!("{e:?}").chars().take(500).collect::<String>(),
        };
        println!("{what}: measured {m}; tier3 {v}");
    };
    let good = make(1.9, 1.0, 2.0);
    say("good", &good);
    let holed: Vec<_> = good
        .faces()
        .filter(|(f, x)| !x.rings.is_empty() && good.face_surface(*f).unwrap().screw().is_some())
        .map(|(f, _)| f)
        .collect();
    let mut b = good.clone().into_body();
    rv_swap_outer(&mut b, holed[0]);
    say("outer and ring swapped", &b);
    println!(
        "  tier2 {:?}",
        topo::validate_closed(&b)
            .map_err(|e| format!("{e:?}").chars().take(300).collect::<String>())
    );
    let mut b = good.clone().into_body();
    rv_move_ring(&mut b, holed[0], holed[1]);
    say("a ring given to the other wall", &b);
    for (what, body, gap) in [
        ("end", make(1.9, 1.0e-3, 2.0), 1.0e-6),
        (
            "strut",
            make((2.1_f64 - 1.0e-3).hypot(1.75), 1.0, 2.0),
            1.0e-6,
        ),
        (
            "window",
            {
                let first = make(1.9, 1.0, 2.0);
                topo::subtract(&first, &pose.rod(1.9, (2.001, 3.0)), tol())
                    .unwrap()
                    .body()
                    .unwrap()
                    .body
                    .clone()
            },
            1.0e-6,
        ),
    ] {
        say(what, &body);
        for z in [0.05, 0.2, 2.0, 100.0] {
            let band = geom_core::Band::new(gap * z, gap * z * 10.0).unwrap();
            println!(
                "  {what}, gap of 1e-6 at a band from {:e}: {}",
                gap * z,
                rv_region(&body, band).chars().take(330).collect::<String>()
            );
        }
    }
}
