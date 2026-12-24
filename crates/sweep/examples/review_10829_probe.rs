//! REVIEW PROBE of PR 10829: `review_10829_probe <roots|cups|near|prisms|time> [..]`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::pedantic, clippy::all)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use std::collections::BTreeMap;
use std::sync::atomic::Ordering::Relaxed;

use geom::{Curve3, Surface};
use geom_core::{Affine3, Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::SketchPlane;
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, prism_at, prism_on};
use topo::{AtRestBody, EdgeKey, FaceKey};

fn mode(m: u8) {
    topo::REVIEW_MODE.store(m, Relaxed);
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.next()
    }
    fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.within(a.ln(), b.ln())).exp()
    }
    fn sign(&mut self) -> f64 {
        if self.next() < 0.5 { -1.0 } else { 1.0 }
    }
    fn unit(&mut self) -> Vec3<f64> {
        loop {
            let v = Vec3::new(self.within(-1., 1.), self.within(-1., 1.), self.within(-1., 1.));
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}

// ------------------------------------------------------------------ roots

/// The signed distance to the surface, written here and not read off the
/// kernel: in its own frame (`z` the axis).
#[derive(Clone, Copy, Debug)]
enum Kind {
    Plane,
    Cylinder(f64),
    Cone(f64),
    Sphere(f64),
    Torus(f64, f64),
}

fn dist(kind: Kind, o: Point3<f64>, z: Vec3<f64>, p: Point3<f64>) -> f64 {
    let w = p - o;
    let h = w.dot(z);
    let rho = (w - z * h).norm();
    match kind {
        Kind::Plane => h,
        Kind::Cylinder(r) => rho - r,
        Kind::Cone(a) => rho * a.cos() - h.abs() * a.sin(),
        Kind::Sphere(r) => w.norm() - r,
        Kind::Torus(big, r) => (rho - big).hypot(h) - r,
    }
}

fn roots(n: usize, seed: u64) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = Rng(seed);
    #[derive(Default, Debug)]
    struct Row {
        asked: usize,
        same: usize,
        turned: usize,
        lost_deep: usize,
        no_second: usize,
        noroot_to_graze: usize,
        other: usize,
        worst_dip: f64,
        worst_shift: f64,
    }
    let mut rows: BTreeMap<String, Row> = BTreeMap::new();
    let mut shown = 0;
    for _ in 0..n {
        let scale = [0.004, 0.04, 1.0, 30.0][(rng.next() * 4.0) as usize];
        let (z, o) = (rng.unit(), Point3::new(rng.within(-1., 1.), rng.within(-1., 1.), 0.3));
        let x = z.cross(rng.unit()).normalize();
        let y = z.cross(x);
        let a = rng.within(0.0, TAU);
        let out = x * a.cos() + y * a.sin();
        // A point of the surface and its normal there.
        let (kind, name, p, nrm) = match (rng.next() * 5.0) as usize {
            0 => (Kind::Plane, "plane", o + x * scale * rng.next(), z),
            1 => {
                let r = scale;
                let h = scale * rng.within(-1., 1.);
                (Kind::Cylinder(r), "cylinder", o + out * r + z * h, out)
            }
            2 => {
                let al = rng.within(0.1, 1.4);
                let s = scale * rng.within(0.5, 2.0);
                let p = o + z * (s * al.cos()) + out * (s * al.sin());
                (Kind::Cone(al), "cone", p, out * al.cos() - z * al.sin())
            }
            3 => {
                let e = rng.within(-1.2, 1.2);
                let m = out * e.cos() + z * e.sin();
                (Kind::Sphere(scale), "sphere", o + m * scale, m)
            }
            _ => {
                let r = scale * rng.within(0.1, 0.7);
                let e = rng.within(0.0, TAU);
                let m = out * e.cos() + z * e.sin();
                (Kind::Torus(scale, r), "torus", o + out * scale + m * r, m)
            }
        };
        let frame = geom::Frame::new(o, z, x);
        let surface = match kind {
            Kind::Plane => Surface::Plane { frame },
            Kind::Cylinder(r) => Surface::Cylinder {
                frame,
                radius: geom::Radius::fixture(r, tol),
            },
            Kind::Cone(al) => Surface::Cone {
                frame,
                half_angle: geom::HalfAngle::fixture(al),
            },
            Kind::Sphere(r) => Surface::Sphere {
                frame,
                radius: geom::Radius::fixture(r, tol),
            },
            Kind::Torus(big, r) => Surface::Torus {
                frame,
                ring: geom::RingTorus::fixture(big, r, tol),
            },
        };
        // A carrier through `p + nrm·lift`, leaning `lean` out of the
        // tangent plane there.
        let lean = if rng.next() < 0.3 { 0.0 } else { rng.log(1e-7, 1.0) * rng.sign() };
        let lift = if rng.next() < 0.2 { 0.0 } else { rng.log(1e-3 * eps, 1e4 * eps) * rng.sign() };
        let along = nrm.cross(rng.unit()).normalize();
        let d = (along * lean.cos() + nrm * lean.sin()).normalize();
        let q = p + nrm * lift;
        let size = scale * rng.log(0.05, 5.0);
        let (carrier, cname, at) = match (rng.next() * 3.0) as usize {
            0 => (
                Curve3::Line(geom::Line { origin: q, dir: UnitVec3::squared(d) }),
                "line",
                0.0,
            ),
            which => {
                // The centre off `q` across `d`; sometimes in the plane
                // that holds the surface's normal, and now and then in a
                // coordinate plane of the surface's own.
                let c = if rng.next() < 0.6 { nrm * rng.sign() } else { rng.unit() };
                let c = (c - d * c.dot(d)).normalize();
                if which == 1 {
                    (
                        Curve3::Circle(geom::Circle::new(
                            geom::Frame::new(q + c * size, c.cross(d) * -1.0, c * -1.0),
                            geom_core::Size::fixture(size),
                        )),
                        "circle",
                        0.0,
                    )
                } else {
                    let b = size * rng.within(0.3, 0.99);
                    (
                        Curve3::Ellipse(geom::Ellipse::new(
                            geom::Frame::new(q + c * size, c.cross(d) * -1.0, c * -1.0),
                            geom_core::Size::fixture(size),
                            geom_core::Size::fixture(b),
                        )),
                        "ellipse",
                        0.0,
                    )
                }
            }
        };
        let is_line = cname == "line";
        let unit = if is_line { size } else { 1.0 };
        let sd = at + unit * rng.within(-0.6, 0.6) * rng.log(1e-3, 1.0);
        let half = unit * rng.log(0.05, 1.0);
        let span = (sd - half, sd + half);
        let ask = |m| {
            mode(m);
            topo::root_along(&surface, &carrier, sd, (&carrier, span), band)
        };
        let (was, is) = (ask(1), ask(0));
        let row = rows.entry(format!("{cname:8}{name}")).or_default();
        row.asked += 1;
        let text = |r: &Result<Result<f64, topo::CornerVerdict<f64>>, _>| match r {
            Ok(Ok(t)) => format!("root {t:?}"),
            Ok(Err(v)) => format!("{v:?}").chars().take(12).collect::<String>(),
            Err(_) => "escalated".to_owned(),
        };
        match (&was, &is) {
            (Ok(Ok(t)), Ok(Err(topo::CornerVerdict::Graze { .. }))) => {
                row.turned += 1;
                let f = |t: f64| dist(kind, o, z, carrier.eval(t));
                // The nearer sign change either way, and how deep it goes.
                let reach = if is_line { 40.0 * size } else { PI };
                let (mut dip, mut far) = (f64::INFINITY, 0.0);
                for side in [-1.0, 1.0] {
                    let (mut deep, mut s) = (0.0_f64, 1e-9 * unit);
                    let first = f(t + side * 1e-7 * unit).signum();
                    let mut last = 0.0;
                    let mut found = false;
                    while s < reach {
                        let v = f(t + side * s);
                        if s > 1e-7 * unit && v.signum() != first && v.abs() > 1e-15 * scale {
                            found = true;
                            break;
                        }
                        deep = deep.max(v.abs());
                        last = s;
                        s *= 1.02;
                    }
                    if found && deep < dip {
                        dip = deep;
                        far = carrier.eval(*t).distance(carrier.eval(t + side * last / 2.0));
                    }
                }
                if !dip.is_finite() {
                    // One root only within reach: how deep both ways?
                    let both = [-1.0, 1.0].map(|s| {
                        (1..200).map(|k| f(t + s * reach * k as f64 / 200.0).abs()).fold(0.0, f64::max)
                    });
                    let near = [-1.0, 1.0].map(|s| f(t + s * 0.01 * unit));
                    // A tangency within rounding has no sign change at all.
                    if near[0].signum() != near[1].signum() {
                        row.no_second += 1;
                        println!("LOST {cname} {name} {kind:?} lean {lean:e} lift {lift:e} size {size} t {t} both {both:?} near {near:?}");
                    }
                } else {
                    row.worst_dip = row.worst_dip.max(dip / eps);
                    row.worst_shift = row.worst_shift.max(far);
                    if dip > 1.5 * eps {
                        row.lost_deep += 1;
                        if shown < 20 {
                            shown += 1;
                            println!("DEEP {cname} {name} {kind:?} dip {dip:e} lean {lean:e} lift {lift:e}");
                        }
                    }
                }
            }
            (Ok(Err(topo::CornerVerdict::NoRoot)), Ok(Err(topo::CornerVerdict::Graze { .. }))) => {
                row.noroot_to_graze += 1;
            }
            _ if text(&was) == text(&is) => row.same += 1,
            _ => {
                row.other += 1;
                println!("OTHER {cname} {name}: {} -> {}", text(&was), text(&is));
            }
        }
    }
    mode(0);
    for (k, r) in rows {
        println!("{k:18} {r:?}");
    }
}

// ------------------------------------------------------------------ bodies

fn vsub(a: Point3<f64>, b: Point3<f64>) -> Vec3<f64> {
    a - b
}

/// The distance from `p` to a triangle.
fn to_triangle(p: Point3<f64>, [a, b, c]: [Point3<f64>; 3]) -> f64 {
    let (ab, ac, ap) = (vsub(b, a), vsub(c, a), vsub(p, a));
    let n = ab.cross(ac);
    let nn = n.norm_squared();
    if nn > 0.0 {
        let g = ab.cross(ap).dot(n) / nn;
        let bt = ap.cross(ac).dot(n) / nn;
        if g >= 0.0 && bt >= 0.0 && g + bt <= 1.0 {
            return ap.dot(n).abs() / nn.sqrt();
        }
    }
    let seg = |a: Point3<f64>, b: Point3<f64>| {
        let d = vsub(b, a);
        let l = d.norm_squared();
        let t = if l > 0.0 { (vsub(p, a).dot(d) / l).clamp(0.0, 1.0) } else { 0.0 };
        p.distance(a + d * t)
    };
    seg(a, b).min(seg(b, c)).min(seg(c, a))
}

fn mesh_volume(m: &mesh::Mesh) -> f64 {
    let o = m.positions[0];
    m.patches
        .iter()
        .flat_map(|p| p.triangles.iter())
        .map(|t| {
            let [a, b, c] = t.map(|i| vsub(m.positions[i as usize], o));
            a.dot(b.cross(c)) / 6.0
        })
        .sum()
}

/// Shell and check: valid, closed mesh, the mesh's volume beside the
/// measured one, every cavity vertex `t` from the kept faces, and the
/// closed form where one is stated.
fn check(
    body: &AtRestBody<f64>,
    t: f64,
    open: &[FaceKey],
    size: f64,
    want: Option<f64>,
) -> Result<String, String> {
    let tol = Tol::witness();
    let out = topo::shell_open(body, t, open, tol, geom_core::WorkAllowance::ONE)
        .map_err(|e| format!("REFUSED {e}"))?
        .body;
    topo::validate_geometric(&out, tol).map_err(|e| format!("INVALID {e:?}"))?;
    let chord = 2e-4 * size;
    let inner = mesh::tessellate(&out, chord, tol).map_err(|e| format!("MESHREF {e:?}"))?;
    mesh::validate::check_mesh(&inner).map_err(|e| format!("MESHBAD {e:?}"))?;
    let outer = mesh::tessellate(body, chord, tol).map_err(|e| format!("MESHREF0 {e:?}"))?;
    let kept: Vec<[Point3<f64>; 3]> = outer
        .patches
        .iter()
        .filter(|p| !open.contains(&p.face))
        .flat_map(|p| p.triangles.iter())
        .map(|t| t.map(|i| outer.positions[i as usize]))
        .collect();
    let mut worst = 0.0_f64;
    let mut cavity = 0;
    let step = (inner.positions.len() / 1500).max(1);
    for &p in inner.positions.iter().step_by(step) {
        let d = kept.iter().map(|&k| to_triangle(p, k)).fold(f64::INFINITY, f64::min);
        if d > 0.5 * t {
            cavity += 1;
            worst = worst.max((d - t).abs());
        }
    }
    if cavity == 0 {
        return Err("NO CAVITY".into());
    }
    if worst > 4.0 * chord.min(0.1 * t) {
        return Err(format!("CAVITY OFF by {worst:e} of wall {t:e}"));
    }
    let props = topo::mass_properties(&out, tol, topo::test_support::pinned_resolution(tol))
        .map_err(|e| format!("MASS {e:?}"))?
        .enclosure;
    let by_mesh = mesh_volume(&inner);
    let area: f64 = size * size * 12.0;
    if (by_mesh - props.volume).abs() > area * chord {
        return Err(format!("MESHVOL {by_mesh} props {}", props.volume));
    }
    if let Some(want) = want {
        let off = (props.volume - want).abs();
        if off > 1e-10 * size.powi(3) + props.volume_pad {
            return Err(format!("VOLUME {} want {want} pad {}", props.volume, props.volume_pad));
        }
        return Ok(format!("ok off {:.1e} rel", off / want));
    }
    Ok("ok".into())
}

fn moved(body: AtRestBody<f64>, pose: usize) -> AtRestBody<f64> {
    let tol = Tol::witness();
    if pose == 0 {
        return body;
    }
    let far = if pose == 2 { 10.0 } else { 0.0 };
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0), 0.7);
    let shift = Affine3::translation(Vec3::new(0.6 * far, -0.64 * far, 0.48 * far));
    let rigid = geom_core::test_support::rigid(&(shift * turn), tol);
    body.moved_by(&topo::Isometry::Proper(rigid), tol).expect("it moves")
}

#[derive(Clone, Copy, Debug)]
struct Cup {
    long: f64,
    /// Drafts of the walls at -x, +x, -y, +y, degrees.
    draft: [f64; 4],
    /// Radii of the corners at (-,-), (+,-), (+,+), (-,+), in fifteenths of
    /// the length.
    round: [f64; 4],
    floor: Option<f64>,
}

impl Cup {
    fn lean(self) -> [f64; 4] {
        self.draft.map(|d| d.to_radians().tan())
    }
    fn high(self) -> f64 {
        self.long / 2.0
    }
    fn body(self) -> Result<AtRestBody<f64>, String> {
        let tol = Tol::witness();
        let (a, b, h) = (self.long / 2.0, self.long / 3.0, self.high());
        let [l0, l1, l2, l3] = self.lean();
        let reach = 2.0 * self.long;
        let slab = |s: Vec<[f64; 2]>, f| {
            let s = s.iter().map(|&[u, v]| (Point2::new(u, v), 0.0)).collect();
            finished("a slab", prism_on(SketchPlane::from_frame(f), s, 2.0 * reach, tol), tol)
        };
        let across = slab(
            vec![[-b, 0.0], [b, 0.0], [b + h * l3, h], [-b - h * l2, h]],
            RigidMotion::axes_yz(Point3::new(-reach, 0.0, 0.0)),
        );
        let mut turned: Vec<[f64; 2]> = vec![[0.0, -a], [0.0, a], [h, a + h * l1], [h, -a - h * l0]];
        turned.reverse();
        let along = slab(turned, RigidMotion::axes_zx(Point3::new(0.0, -reach, 0.0)));
        let topo::BooleanResult::Body(sharp) =
            topo::intersect(&across, &along, tol).map_err(|e| format!("BUILD {e}"))?
        else {
            return Err("BUILD".into());
        };
        let mut body = sharp.body;
        let foot = [[-a, -b], [a, -b], [a, b], [-a, b]];
        let mut done: Vec<f64> = Vec::new();
        if self.floor == Some(1.0) && self.draft != [0.0; 4] {
            // Every wall edge and floor edge that has a round, in one call.
            let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
            let edges: Vec<EdgeKey> = body
                .edges()
                .map(|(k, _)| k)
                .filter(|&e| {
                    let (p, q) = body.edge_vertices(e).unwrap();
                    let (p, q) = (at(p), at(q));
                    let low = if p.z < q.z { p } else { q };
                    let flat = p.z.abs() < 1e-9 * h && q.z.abs() < 1e-9 * h;
                    let corner = |i: usize, p: Point3<f64>| {
                        (p.x - foot[i][0]).hypot(p.y - foot[i][1]) < 1e-6 * h
                    };
                    if flat {
                        // A floor edge is rounded where both its corners are.
                        (0..4).all(|i| self.round[i] > 0.0 || !(corner(i, p) || corner(i, q)))
                    } else {
                        (p.z - q.z).abs() > 0.5 * h
                            && (0..4).any(|i| self.round[i] > 0.0 && corner(i, low))
                    }
                })
                .collect();
            let out = fillet_edges(&body, &edges, self.long / 15.0, tol)
                .map_err(|e| format!("BUILD all {e}"))?;
            return Ok(finished("the cup", topo::Body::clone(&out.body), tol));
        }
        for r in self.round {
            if r == 0.0 || done.contains(&r) {
                continue;
            }
            done.push(r);
            let edges: Vec<EdgeKey> = body
                .edges()
                .map(|(k, _)| k)
                .filter(|&e| {
                    let (p, q) = body.edge_vertices(e).unwrap();
                    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
                    let (p, q) = (at(p), at(q));
                    let low = if p.z < q.z { p } else { q };
                    (p.z - q.z).abs() > 0.5 * h
                        && (0..4).any(|i| {
                            self.round[i] == r
                                && (low.x - foot[i][0]).hypot(low.y - foot[i][1]) < 1e-6 * h
                        })
                })
                .collect();
            let out = fillet_edges(&body, &edges, r * self.long / 15.0, tol)
                .map_err(|e| format!("BUILD fillet {r}: {e}"))?;
            body = finished("the cup", topo::Body::clone(&out.body), tol);
        }
        if let Some(f) = self.floor {
            let edges: Vec<EdgeKey> = body
                .edges()
                .map(|(k, _)| k)
                .filter(|&e| {
                    let (p, q) = body.edge_vertices(e).unwrap();
                    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
                    at(p).z.abs() < 1e-9 * h && at(q).z.abs() < 1e-9 * h
                })
                .collect();
            let out = fillet_edges(&body, &edges, f * self.long / 15.0, tol)
                .map_err(|e| format!("BUILD floor {f}: {e}"))?;
            body = finished("the cup", topo::Body::clone(&out.body), tol);
        }
        Ok(body)
    }
    /// Walls moved in by `t`, from `z0` to the top.
    fn volume(self, t: f64, z0: f64) -> f64 {
        let l = self.lean();
        let side = |x: f64| (1.0 + x * x).sqrt();
        let (a, b) = (self.long / 2.0, self.long / 3.0);
        let wide = |z: f64| 2.0 * a + z * (l[0] + l[1]) - t * (side(l[0]) + side(l[1]));
        let deep = |z: f64| 2.0 * b + z * (l[2] + l[3]) - t * (side(l[2]) + side(l[3]));
        let area = |z: f64| wide(z) * deep(z);
        let (h, z1) = (self.high() - z0, self.high());
        let whole = h / 6.0 * (area(z0) + 4.0 * area(0.5 * (z0 + z1)) + area(z1));
        let taken: f64 = [(0, 2), (1, 2), (1, 3), (0, 3)]
            .iter()
            .enumerate()
            .map(|(i, &(p, q))| {
                if self.round[i] == 0.0 {
                    return 0.0;
                }
                let r = self.round[i] * self.long / 15.0 - t;
                let turn = (l[p] * l[q] / (side(l[p]) * side(l[q]))).acos();
                let edge = (1.0 + l[p] * l[p] + l[q] * l[q]).sqrt();
                r * r * ((turn / 2.0).tan() - turn / 2.0) * edge * h
            })
            .sum();
        whole - taken
    }
}

fn flat_at_top(body: &topo::Body<f64>, high: f64) -> FaceKey {
    body.faces()
        .map(|(k, _)| k)
        .find(|&f| {
            matches!(body.face_surface(f), Ok(Surface::Plane { frame, .. })
                if (frame.origin().z - high).abs() < 1e-6 * high && frame.axis().z.abs() > 0.999)
        })
        .expect("a flat top")
}

fn report(tally: &mut BTreeMap<String, usize>, modes: &[u8], label: &str, run: impl Fn() -> Result<String, String>) {
    let mut line = String::new();
    let trace = std::env::var_os("TRACE").is_some();
    let mut classes = Vec::new();
    for &m in modes {
        mode(m);
        topo::REVIEW_LOG_ON.store(trace && m == 0, Relaxed);
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&run))
            .unwrap_or_else(|e| {
                Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default()))
            });
        let text = match &got {
            Ok(s) => s.clone(),
            Err(s) => s.clone(),
        };
        classes.push(text.split(' ').next().unwrap_or("").to_owned());
        line += &format!(" | m{m}: {}", text.chars().take(170).collect::<String>().replace('\n', " "));
    }
    mode(0);
    topo::REVIEW_LOG_ON.store(false, Relaxed);
    if trace {
        let mut seen: BTreeMap<String, usize> = BTreeMap::new();
        for l in topo::REVIEW_LOG.lock().unwrap().drain(..) {
            *seen.entry(l).or_default() += 1;
        }
        for (l, n) in seen {
            println!("    {n} {l}");
        }
    }
    *tally.entry(classes.join(" / ")).or_default() += 1;
    println!("{label}{line}");
}

fn cups(modes: &[u8], which: &str) {
    let mut tally = BTreeMap::new();
    let drafts = [
        [2.0, 2.0, 2.0, 2.0],
        [2.0, 7.0, 3.0, 12.0],
        [-3.0, 5.0, -1.0, 8.0],
        [-5.0, -5.0, -9.0, -2.0],
        [0.0, 10.0, 0.0, 0.0],
        [0.01, 0.5, 0.02, 1.0],
        [30.0, 25.0, 40.0, 30.0],
    ];
    let rounds: &[[f64; 4]] = if which == "floor" {
        &[[1.0; 4], [1.0, 0.0, 1.0, 1.0], [1.0, 0.0, 0.0, 0.0]]
    } else if which == "part" {
        &[[1.0, 0.0, 0.0, 0.0], [1.0, 0.0, 2.0, 0.0], [0.0, 1.0, 1.0, 0.0]]
    } else if which == "torus" {
        &[[2.0; 4], [1.0, 1.7, 0.6, 2.5], [2.0, 0.0, 0.0, 2.0]]
    } else {
        &[[1.0; 4], [1.0, 1.7, 0.6, 2.5]]
    };
    let longs: &[f64] = if which == "quick" { &[0.06, 2.0] } else { &[0.001, 0.06, 2.0, 60.0] };
    let floors: &[Option<f64>] = if which == "floor" {
        &[Some(1.0)]
    } else if which == "torus" {
        &[Some(0.5), Some(0.3)]
    } else {
        &[None]
    };
    for &floor in floors {
        for &long in longs {
            for draft in drafts {
                let draft = if which == "torus" { [0.0; 4] } else { draft };
                if which == "torus" && draft != drafts[0].map(|_| 0.0) {
                    continue;
                }
                for &round in rounds {
                    let cup = Cup { long, draft, round, floor };
                    mode(0);
                    let made = std::panic::catch_unwind(|| cup.body());
                    let body = match made {
                        Ok(Ok(b)) => b,
                        Ok(Err(e)) => {
                            println!("{long} {draft:?} {round:?} {floor:?}: {}", e.chars().take(150).collect::<String>());
                            *tally.entry("BUILD".into()).or_default() += 1;
                            continue;
                        }
                        Err(_) => {
                            *tally.entry("BUILD PANIC".into()).or_default() += 1;
                            println!("{long} {draft:?} {round:?} {floor:?}: build panic");
                            continue;
                        }
                    };
                    let top = flat_at_top(&body, cup.high());
                    for pose in [0, 1, 2] {
                        let body = moved(body.clone(), pose);
                        // Thin, middling, near the least radius, past the least radius.
                        let least = round.iter().copied().filter(|r| *r > 0.0).fold(f64::MAX, f64::min).min(floor.unwrap_or(9.0));
                        for f in [0.02, 0.5, 0.97] {
                            for open in [true, false] {
                                if !open && f != 0.5 {
                                    continue;
                                }
                                let t = f * least * long / 15.0;
                                let want = floor.is_none().then(|| {
                                    let v = cup.volume(0.0, 0.0);
                                    if open {
                                        v - cup.volume(t, t)
                                    } else {
                                        // The cavity stops `t` short of the top.
                                        let short = Cup { ..cup };
                                        v - (short.volume(t, t) - top_slice(short, t))
                                    }
                                });
                                let opened: Vec<FaceKey> = if open { vec![top] } else { vec![] };
                                report(
                                    &mut tally,
                                    modes,
                                    &format!("{long} {draft:?} {round:?} {floor:?} pose {pose} t {f} open {open}"),
                                    || check(&body, t, &opened, long, want),
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    println!("TALLY {tally:#?}");
}

/// The cavity's slice within `t` of the top.
fn top_slice(cup: Cup, t: f64) -> f64 {
    cup.volume(t, cup.high() - t)
}

/// A box with one corner an arc that misses tangency with both its
/// neighbours by `th`, its floor level or tilted.
fn near(modes: &[u8]) {
    let tol = Tol::witness();
    let mut tally = BTreeMap::new();
    for (a, r) in [(0.1, 0.04), (0.1, 0.004), (10.0, 4.0), (1.0, 0.5)] {
        for dip in [0.0, 0.01, 0.1, 0.5, 0.9, 1.5, 3.0, 8.0, 15.0, 30.0, 100.0, 1e4] {
            for sign in [1.0, -1.0] {
                if dip == 0.0 && sign < 0.0 {
                    continue;
                }
                let eps = Band::linear(tol).unwrap().zero();
                let th = sign * (2.0 * dip * eps / r).sqrt();
                let b = 0.8 * a;
                let h = 0.6 * a;
                let turn = FRAC_PI_2 - 2.0 * th;
                let big = (r * core::f64::consts::SQRT_2 / 2.0) / (turn / 2.0).sin();
                // The arc's centre, on the corner's diagonal.
                let mid = Point2::new(a - r / 2.0, b - r / 2.0);
                let back = big * (turn / 2.0).cos() / core::f64::consts::SQRT_2;
                let c = Point2::new(mid.x - back, mid.y - back);
                let verts = vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(a, 0.0), 0.0),
                    (Point2::new(a, b - r), (turn / 4.0).tan()),
                    (Point2::new(a - r, b), 0.0),
                    (Point2::new(0.0, b), 0.0),
                ];
                // The section's area moved in by `t`.
                let area = |t: f64| {
                    let rr = big - t;
                    let ac = (a - t - c.x) / rr;
                    let bc = (b - t - c.y) / rr;
                    // Where the moved lines meet the moved circle.
                    let y = c.y + rr * (1.0 - ac * ac).max(0.0).sqrt() * (a + 0.0 - 0.0).signum()
                        * if b - r - c.y >= 0.0 { 1.0 } else { -1.0 };
                    let x = c.x + rr * (1.0 - bc * bc).max(0.0).sqrt()
                        * if a - r - c.x >= 0.0 { 1.0 } else { -1.0 };
                    let (p, q) = ([a - t, y], [x, b - t]);
                    let poly = [[t, t], [a - t, t], p, q, [t, b - t]];
                    let twice: f64 = (0..5)
                        .map(|i| {
                            let (u, v) = (poly[i], poly[(i + 1) % 5]);
                            u[0] * v[1] - u[1] * v[0]
                        })
                        .sum();
                    let chord = (p[0] - q[0]).hypot(p[1] - q[1]);
                    let half = (chord / 2.0 / rr).asin();
                    0.5 * twice + rr * rr * (half - half.sin() * half.cos())
                };
                for tilt in [false, true] {
                    let made = std::panic::catch_unwind(|| {
                        let straight = finished("near", prism_at(verts.clone(), 0.0, h, tol), tol);
                        if !tilt {
                            return Ok(straight);
                        }
                        // Cut by a leaning floor.
                        let f = geom_core::test_support::rigid(
                            &(Affine3::translation(Vec3::new(0.0, 0.0, 0.25 * a))
                                * Affine3::rotation_about_axis(
                                    Point3::origin(),
                                    Vec3::new(1.0, -0.6, 0.0),
                                    0.13,
                                )
                                * Affine3::translation(Vec3::new(-3.0 * a, -3.0 * a, 0.0))),
                            tol,
                        );
                        let sq = [(0.0, 0.0), (6.0 * a, 0.0), (6.0 * a, 6.0 * a), (0.0, 6.0 * a)]
                            .map(|(x, y)| (Point2::new(x, y), 0.0))
                            .to_vec();
                        let slab = finished("slab", prism_on(SketchPlane::from_frame(f), sq, 9.0 * a, tol), tol);
                        match topo::intersect(&straight, &slab, tol) {
                            Ok(topo::BooleanResult::Body(b)) => Ok(b.body),
                            Ok(_) => Err("empty".to_owned()),
                            Err(e) => Err(e.to_string()),
                        }
                    });
                    let body = match made {
                        Ok(Ok(b)) => b,
                        Ok(Err(e)) => {
                            println!("a {a} r {r} dip {dip} {sign} tilt {tilt}: BUILD {e}");
                            continue;
                        }
                        Err(_) => {
                            println!("a {a} r {r} dip {dip} {sign} tilt {tilt}: BUILD PANIC");
                            continue;
                        }
                    };
                    let top = flat_at_top(&body, h);
                    for t in [0.1 * r, 0.6 * r] {
                        for open in [true, false] {
                            let want = (!tilt).then(|| {
                                area(0.0) * h - area(t) * if open { h - t } else { h - 2.0 * t }
                            });
                            let opened: Vec<FaceKey> = if open { vec![top] } else { vec![] };
                            report(
                                &mut tally,
                                modes,
                                &format!("a {a} r {r} dip {dip} {sign} tilt {tilt} t {:.2}r open {open}", t / r),
                                || check(&body, t, &opened, a, want),
                            );
                        }
                    }
                }
            }
        }
    }
    println!("TALLY {tally:#?}");
}

/// A box whose upright corner edge is bitten by a level cylinder, shelled
/// at the wall where the moved edge dips into the moved bite by `dip` eps:
/// each cavity corner there has all three of its edges near a touch.
fn bite(modes: &[u8]) {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let mut tally = BTreeMap::new();
    for size in [0.01, 0.1, 1.0, 10.0] {
        for (r, s) in [(0.4, 0.02), (1.0, 0.01), (0.2, 0.05)] {
            let (r, s) = (r * size, s * size);
            let sq = [(0.0, 0.0), (size, 0.0), (size, size), (0.0, size)]
                .map(|(x, y)| (Point2::new(x, y), 0.0))
                .to_vec();
            let block = finished("block", prism_at(sq, 0.0, size, tol), tol);
            // The bite's axis runs along (1, -1, 0), `r - s` outside the edge.
            let out = -(r - s) / core::f64::consts::SQRT_2;
            let dir = Vec3::new(1.0, -1.0, 0.0) / core::f64::consts::SQRT_2;
            let start = Point3::new(out, out, 0.5 * size) + dir * (-3.0 * size);
            let turn = Affine3::translation(start - Point3::origin())
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 1.0, 0.0), FRAC_PI_2);
            let turn = {
                let z = turn.transform_vec(Vec3::unit_z());
                if z.dot(dir) > 0.0 {
                    turn
                } else {
                    Affine3::translation(start - Point3::origin())
                        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 1.0, 0.0), -FRAC_PI_2)
                }
            };
            let circle = vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
            let rod = finished(
                "rod",
                prism_on(
                    SketchPlane::from_frame(geom_core::test_support::rigid(&turn, tol)),
                    circle,
                    6.0 * size,
                    tol,
                ),
                tol,
            );
            let body = match topo::subtract(&block, &rod, tol) {
                Ok(topo::BooleanResult::Body(b)) => b.body,
                other => {
                    println!("size {size} r {r}: BUILD {:?}", other.map(|_| ()).map_err(|e| e.to_string()));
                    continue;
                }
            };
            let k = core::f64::consts::SQRT_2 - 1.0;
            for dip in [-10.0, 0.0, 0.01, 0.1, 0.5, 0.9, 1.5, 5.0, 12.0, 30.0, 100.0, 1e4] {
                let t = (s - dip * eps) / k;
                report(&mut tally, modes, &format!("size {size} r {r} s {s} dip {dip} t {t:.6}"), || {
                    check(&body, t, &[], size, None)
                });
            }
        }
    }
    println!("TALLY {tally:#?}");
}

fn time() {
    let _ = std::panic::take_hook();
    use std::time::Instant;
    let tol = Tol::witness();
    let sq = |w: f64, d: f64| {
        [(0.0, 0.0), (w, 0.0), (w, d), (0.0, d)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec()
    };
    let plain = finished("box", prism_at(sq(0.1, 0.08), 0.0, 0.06, tol), tol);
    let edges: Vec<EdgeKey> = plain
        .edges()
        .map(|(k, _)| k)
        .filter(|&e| {
            let (p, q) = plain.edge_vertices(e).unwrap();
            let at = |v| plain.vertex_points().find(|(k, _)| *k == v).unwrap().1;
            !(at(p).z > 0.05 && at(q).z > 0.05)
        })
        .collect();
    let rounded = finished(
        "rounded",
        topo::Body::clone(&fillet_edges(&plain, &edges, 0.01, tol).unwrap().body),
        tol,
    );
    let circle = |r: f64| vec![(Point2::new(r, 0.0), 1.0), (Point2::new(-r, 0.0), 1.0)];
    let run = finished(
        "run",
        prism_on(
            SketchPlane::from_frame(RigidMotion::axes_yz(Point3::new(-0.2, 0.0, 0.0))),
            circle(0.05),
            0.4,
            tol,
        ),
        tol,
    );
    let branch = finished("branch", prism_at(circle(0.03), 0.0, 0.15, tol), tol);
    let tee = match topo::union(&run, &branch, tol) {
        Ok(topo::BooleanResult::Body(b)) => Some(b.body),
        other => {
            println!("tee: {:?}", other.map(|_| ()).map_err(|e| e.to_string()));
            None
        }
    };
    let cup = Cup { long: 0.06, draft: [5.0; 4], round: [1.0; 4], floor: Some(1.0) }.body().unwrap();
    let mut bodies = vec![("box", plain, 0.06), ("rounded box", rounded, 0.06), ("cup", cup, 0.03)];
    if let Some(tee) = tee {
        bodies.push(("tee", tee, 0.15));
    }
    for (name, body, high) in bodies {
        let top = flat_at_top(&body, high);
        let mut mins = [f64::MAX; 2];
        let mut sums = [0.0; 2];
        let n = 15;
        for _ in 0..n {
            for m in [0u8, 1] {
                mode(m);
                let at = Instant::now();
                let got = topo::shell_open(&body, 0.001, &[top], tol, geom_core::WorkAllowance::ONE);
                let took = at.elapsed().as_secs_f64() * 1e3;
                if let Err(e) = got {
                    println!("{name} m{m}: {e}");
                }
                mins[m as usize] = mins[m as usize].min(took);
                sums[m as usize] += took / n as f64;
            }
        }
        println!("{name}: here min {:.2} mean {:.2} ms, main min {:.2} mean {:.2} ms", mins[0], sums[0], mins[1], sums[1]);
    }
}

/// The bodies the import probe writes and reads back.
pub fn import_bodies() -> Vec<(String, AtRestBody<f64>)> {
    let tol = Tol::witness();
    let mut out = Vec::new();
    for long in [0.06, 2.0, 60.0] {
        for draft in [[2.0; 4], [2.0, 7.0, 3.0, 12.0], [-5.0, -5.0, -9.0, -2.0]] {
            for floor in [None, Some(1.0)] {
                for round in [[1.0; 4], [1.0, 0.0, 1.0, 1.0]] {
                    let cup = Cup { long, draft, round, floor };
                    if let Ok(Ok(b)) = std::panic::catch_unwind(|| cup.body()) {
                        out.push((format!("{cup:?}"), b));
                    }
                }
            }
        }
    }
    for (a, r) in [(0.1, 0.04), (0.1, 0.004), (10.0, 4.0)] {
        for dip in [0.0, 0.01, 0.1, 0.5, 0.9, 1.5, 12.0, 30.0, 100.0, 1e4] {
            for sign in [1.0, -1.0] {
                let th: f64 = sign * (2.0_f64 * dip * 1e-9 / r).sqrt();
                let verts = vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(a, 0.0), 0.0),
                    (Point2::new(a, 0.8 * a - r), ((FRAC_PI_2 - 2.0 * th) / 4.0).tan()),
                    (Point2::new(a - r, 0.8 * a), 0.0),
                    (Point2::new(0.0, 0.8 * a), 0.0),
                ];
                if let Ok(b) = std::panic::catch_unwind(|| {
                    finished("near", prism_at(verts, 0.0, 0.6 * a, tol), tol)
                }) {
                    out.push((format!("near a {a} r {r} dip {dip} {sign}"), b));
                }
            }
        }
    }
    out
}

/// The switch, for the import probe.
pub fn set_mode(m: u8) {
    mode(m);
}

#[allow(dead_code)]
fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let args: Vec<String> = std::env::args().collect();
    let arg = |i: usize| args.get(i).map_or("", String::as_str);
    let modes: Vec<u8> = match arg(2) {
        "" => vec![1, 0],
        s => s.bytes().map(|b| b - b'0').collect(),
    };
    match arg(1) {
        "roots" => roots(arg(2).parse().unwrap(), arg(3).parse().unwrap()),
        "cups" => cups(&modes, arg(3)),
        "near" => near(&modes),
        "bite" => bite(&modes),
        "time" => time(),
        other => panic!("{other}?"),
    }
}
