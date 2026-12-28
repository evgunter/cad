//! Scratch of a review of PR 12004.
use super::*;
use crate::Cell::{Edge, Face, Vertex};

type V3 = [f64; 3];

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fam {
    /// Rod and a part, both material: asked directly.
    Rod,
    /// Brick less the drum less the part: finished.
    Cav,
    /// Rod less a part inside it: finished.
    InRod,
    /// Brick less the drum, a part in the void: asked directly.
    Bore,
}

#[derive(Clone, Debug)]
struct Case {
    fam: Fam,
    seamed: bool,
    r: f64,
    phi: f64,
    z: [f64; 2],
    /// Radial offsets of the two ends.
    d: [f64; 2],
    /// Azimuth lean of the far end.
    a: f64,
    legs: [V3; 2],
    beside: Vec<Part>,
    pose: bool,
}

fn eps() -> f64 {
    tol().eps()
}

fn part_of(c: &Case) -> Part {
    let at = |phi: f64, r: f64, z: f64| [r * phi.cos(), r * phi.sin(), z];
    let p0 = at(c.phi, c.r + c.d[0], c.z[0]);
    let p1 = at(c.phi + c.a, c.r + c.d[1], c.z[1]);
    let (s, k) = (c.phi + 0.5 * c.a).sin_cos();
    let t = |[o, w, u]: V3| [o * k - w * s, o * s + w * k, u];
    let a = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let (b, l) = (t(c.legs[0]), t(c.legs[1]));
    if det(a, b, l) < 0.0 { (p0, a, l, b) } else { (p0, a, b, l) }
}

fn det(a: V3, b: V3, l: V3) -> f64 {
    a[0] * (b[1] * l[2] - b[2] * l[1]) - a[1] * (b[0] * l[2] - b[2] * l[0])
        + a[2] * (b[0] * l[1] - b[1] * l[0])
}

/// How deep the part goes past the wall: the two materials' overlap where
/// both stand off, or how far the inside part leaves the cylinder.
fn depth(c: &Case) -> f64 {
    let (o, a, b, l) = part_of(c);
    let p = |u: f64, v: f64, w: f64| -> V3 {
        core::array::from_fn(|i| o[i] + u * a[i] + v * b[i] + w * l[i])
    };
    if matches!(c.fam, Fam::InRod | Fam::Bore) {
        let mut m = f64::NEG_INFINITY;
        for k in 0..8 {
            let q = p(f64::from(k & 1), f64::from(k >> 1 & 1), f64::from(k >> 2));
            m = m.max(q[0].hypot(q[1]) - c.r).max(-q[2]).max(q[2] - 1.0);
        }
        return m;
    }
    let f = |q: V3| (c.r - q[0].hypot(q[1])).min(q[2]).min(1.0 - q[2]);
    fn best(g: &mut dyn FnMut(f64) -> f64, n: u32) -> f64 {
        let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
        let mut m = g(0.0).max(g(1.0));
        for _ in 0..n {
            let (x, y) = (lo + (hi - lo) * 0.382, hi - (hi - lo) * 0.382);
            let (gx, gy) = (g(x), g(y));
            m = m.max(gx).max(gy);
            if gx < gy { lo = x } else { hi = y }
        }
        m
    }
    best(&mut |v| best(&mut |w| best(&mut |u| f(p(u, v, w)), 40), 40), 40)
}

struct Built {
    body: Body<f64>,
    wall: crate::FaceKey,
    e: crate::EdgeKey,
    v: [VertexKey; 2],
    rims: [crate::EdgeKey; 2],
    rim_v: [VertexKey; 2],
    seam: Option<crate::EdgeKey>,
}

fn build(c: &Case) -> Built {
    let drum = || {
        if c.seamed {
            crate::test_support_fixtures::seamed_drum::<f64>(c.r, 1.0, tol())
        } else {
            crate::test_support_fixtures::seamless_drum::<f64>(c.r, 1.0, tol())
        }
    };
    let turned = |b: Body<f64>| b.revert().expect("turns inside out");
    let l = 4.0 * c.r + 3.0;
    let mut body = if matches!(c.fam, Fam::Rod | Fam::InRod) {
        drum()
    } else {
        let mut b =
            crate::test_support_fixtures::brick::<f64>((-l, l), (-l, l), (-3.0, 4.0), tol());
        graft_into_the_solid(&mut b, &turned(drum()), [c.r, 0.0, 0.0]);
        b
    };
    let part = part_of(c);
    let shell = |p: Part| {
        let b = part_body(p);
        if matches!(c.fam, Fam::Cav | Fam::InRod) { turned(b) } else { b }
    };
    let before: Vec<VertexKey> = body.vertices.keys().collect();
    let v0 = graft_into_the_solid(&mut body, &shell(part), part.0);
    let (o, a) = (part.0, part.1);
    let end = Point3::new(o[0] + a[0], o[1] + a[1], o[2] + a[2]);
    let v1 = body
        .vertex_points()
        .find(|(v, p)| !before.contains(v) && p.equals_exactly(end))
        .map(|(v, _)| v)
        .expect("far end");
    for &q in &c.beside {
        graft_into_the_solid(&mut body, &shell(q), q.0);
    }
    let wall = drum_wall(&body);
    let mut rims: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| !crate::census::ties_edge_is_line(&body, e))
        .map(|e| (place(&body, crate::query::edge_ends(&body, e).0).z, e))
        .collect();
    rims.sort_by(|x, y| x.0.total_cmp(&y.0));
    let rims = [rims[0].1, rims[1].1];
    let rim_v = rims.map(|e| crate::query::edge_ends(&body, e).0);
    let seam = c.seamed.then(|| edge_between(&body, rim_v[0], rim_v[1]));
    let e = edge_between(&body, v0, v1);
    if c.pose {
        let turn = geom_core::RigidMotion::rotation_about_axis(
            Point3::new(0.2, 0.1, -0.3),
            geom_core::UnitVec3::squared(geom_core::Vec3::new(1.0, 2.0, 3.0)),
            1.1,
        )
        .expect("a turn");
        body = crate::transform_rigid(&body, &turn).expect("maps");
        crate::finish::complete_in_place(&mut body, tol()).expect("completes");
    }
    Built { body, wall, e, v: [v0, v1], rims, rim_v, seam }
}

fn pairs(c: &Case, b: &Built) -> Vec<(crate::Cell, crate::Cell)> {
    let mut out = vec![(Edge(b.e), Face(b.wall))];
    let at_vertex = c.phi == 0.0 && c.a == 0.0;
    for k in 0..2 {
        let z = c.z[k];
        let (inside, on) = (z > 0.0 && z < 1.0, z == 0.0 || z == 1.0);
        let rim = usize::from(if k == 0 { z >= 1.0 } else { z > 0.0 });
        out.push(if inside {
            (Vertex(b.v[k]), Face(b.wall))
        } else if on {
            if at_vertex {
                (Vertex(b.v[k]), Vertex(b.rim_v[rim]))
            } else {
                (Vertex(b.v[k]), Edge(b.rims[rim]))
            }
        } else if at_vertex {
            (Vertex(b.rim_v[rim]), Edge(b.e))
        } else {
            (Edge(b.e), Edge(b.rims[rim]))
        });
    }
    out
}

fn short(s: String, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `PASS`, or why not.
fn gate(c: &Case, b: &Built, recs: &[(crate::Cell, crate::Cell)]) -> String {
    let records = decided(recs);
    if matches!(c.fam, Fam::Cav | Fam::InRod) {
        return match refinished(&b.body, records) {
            Ok(_) => "PASS".into(),
            Err(e) => {
                let all: Vec<String> =
                    e.as_slice().iter().map(|f| short(format!("{f:?}"), 170)).collect();
                format!("REFUSED {}: {}", all.len(), all.join(" || "))
            }
        };
    }
    let confirm = crate::census::confirm_only(&b.body, &records, band(), None);
    let amiss = confirm.refused.len() + confirm.no_lane.len();
    let t = crate::census::self_ties(&b.body, &records, false, band());
    let unread: Vec<_> = t.unread.iter().map(|u| u.2).collect();
    let sides: Vec<String> = t.sides.iter().map(|s| short(format!("{s:?}"), 90)).collect();
    let clear = amiss == 0 && unread.is_empty() && sides.is_empty();
    // The gate asks the question of a body whose ties are read.
    let q = (clear || std::env::var("R12004_Q").is_ok() && t.ties.slits.len() == 1 && unread.is_empty()).then(|| verdict_tied(&b.body, t.ties));
    if clear && matches!(q, Some(Embedding::Embedded)) {
        return "PASS".into();
    }
    let amiss = format!("{amiss} {}", short(confirm.refused.iter().map(|r| short(format!("{r:?}"), 400)).collect::<Vec<_>>().join(" || "), 900));
    format!(
        "REFUSED amiss={amiss} unread={unread:?} sides={} q={}",
        short(sides.join(" || "), 200),
        short(format!("{q:?}"), 150)
    )
}

fn run(name: &str, c: &Case) {
    let t = std::time::Instant::now();
    let d = depth(c) / eps();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let b = build(c);
        let recs = pairs(c, &b);
        gate(c, &b, &recs)
    }))
    .unwrap_or_else(|_| "PANIC".into());
    let crossing = d > 3.0 || !c.beside.is_empty() && !name.contains("good");
    let flag = match (crossing, got == "PASS") {
        (true, true) => "**WRONG**",
        (true, false) => "ok-refused",
        (false, true) => "ok-pass",
        (false, false) => "good?refused",
    };
    println!(
        "R {flag} {name} depth={d:.3e}eps {:.1}s {:?} seam={} r={} phi={} z={:?} d={:?} a={:e} legs={:?} pose={} n={} :: {got}",
        t.elapsed().as_secs_f64(), c.fam, c.seamed, c.r, c.phi, c.z,
        c.d.map(|x| x / eps()), c.a, c.legs, c.pose, c.beside.len()
    );
}

fn base(fam: Fam) -> Case {
    let out = if matches!(fam, Fam::Rod | Fam::Cav) { 0.3 } else { -0.3 };
    Case {
        fam, seamed: false, r: 1.0, phi: 0.7, z: [0.3, 0.7], d: [0.0; 2], a: 0.0,
        legs: [[out, -0.1, 0.0], [out, 0.1, 0.0]], beside: vec![], pose: false,
    }
}

const ALL: [Fam; 2] = [Fam::Rod, Fam::Bore];

/// A block through the wall at `phi`, `h` high from `z`, `w` round.
fn through(r: f64, phi: f64, (z, h): (f64, f64), w: f64) -> Part {
    let (s, k) = phi.sin_cos();
    (
        [0.9 * r * k, 0.9 * r * s, z],
        [0.2 * r * k, 0.2 * r * s, 0.0],
        [-w * s, w * k, 0.0],
        [0.0, 0.0, h],
    )
}

/// 1 and 2: leaning round by up to what the confirm holds, and off the wall.
#[test]
fn r12004_lean() {
    let e = eps();
    for fam in ALL {
        for r in [1.0, 0.05] {
            // The ends `+ε` out and the middle `−ε` in: half-width √(4Rε).
            let w = 2.0 * (4.0 * r * e).sqrt() / r;
            for (d, a) in [
                ([0.0, 0.0], 0.5 * w * core::f64::consts::FRAC_1_SQRT_2),
                ([0.9 * e, 0.9 * e], 0.93 * w),
                ([0.9 * e, 0.9 * e], -0.93 * w),
                ([0.9 * e, -0.9 * e], 0.5 * w),
                ([-0.9 * e, -0.9 * e], 0.0),
                ([0.9 * e, 0.9 * e], 1.3 * w),
                ([0.0, 0.0], 20.0 * w),
            ] {
                let mut c = base(fam);
                c.r = r;
                c.d = d;
                c.a = a;
                c.legs = c.legs.map(|l| l.map(|x| x * r));
                run("lean", &c);
                for k in [0.3, 0.6, 0.8] {
                    let mut c = c.clone();
                    c.a *= k;
                    run("lean", &c);
                    c.beside = vec![through(r, 0.7 + c.a.max(0.0) + 3.0 * w, (0.45, 0.1), 0.01 * r)];
                    run("lean-block", &c);
                }
                c.pose = true;
                run("lean", &c);
                c.pose = false;
                // A block beside, a hair past the lean.
                if !matches!(fam, Fam::Bore) {
                    c.beside = vec![through(r, 0.7 + a.max(0.0) + 3.0 * w, (0.45, 0.1), 0.01 * r)];
                    run("lean-block", &c);
                }
            }
        }
    }
}

/// 3: ends.
#[test]
fn r12004_ends() {
    for (seamed, phi) in [(false, 0.7), (true, 0.7), (false, 0.0), (false, 1e-7), (false, 0.3e-9),
        (true, core::f64::consts::PI), (false, core::f64::consts::PI), (true, 1e-7), (true, -3.0)] {
        for z in [[0.3, 0.7], [0.3, 1.0], [0.3, 1.4], [0.0, 1.0], [-0.4, 1.4], [-0.4, 0.5], [0.0, 0.5]] {
            for fam in [Fam::Rod] {
                let mut c = base(fam);
                (c.seamed, c.phi, c.z) = (seamed, phi, z);
                // Square to nothing: no face in a cap's plane.
                c.legs = [[0.3, -0.2, -0.05], [0.3, 0.2, 0.08]];
                run("ends", &c);
            }
        }
    }
}

/// 5: each record left out, and false ones, by name.
#[test]
fn r12004_records() {
    for fam in ALL {
        for z in [[0.3, 0.7], [0.3, 1.0], [0.3, 1.4], [0.0, 1.0], [-0.4, 1.4]] {
            if matches!(fam, Fam::InRod | Fam::Bore) && z != [0.3, 0.7] { continue }
            let mut c = base(fam);
            c.z = z;
            c.legs = c.legs.map(|[o, w, _]| [o, w, 0.05]);
            let b = build(&c);
            let all = pairs(&c, &b);
            println!("R records {fam:?} {z:?} full :: {}", gate(&c, &b, &all));
            for k in 0..all.len() {
                let mut some = all.clone();
                some.remove(k);
                println!("R records {fam:?} {z:?} without {k} :: {}", gate(&c, &b, &some));
            }
            println!("R records {fam:?} {z:?} none :: {}", gate(&c, &b, &[]));
            // The edge recorded on the neighbour in place of the wall, or too.
            let cap = b.body.faces().map(|(f, _)| f)
                .find(|&f| f != b.wall && crate::census::bounds_face(&b.body, b.rims[1], f))
                .expect("a cap");
            let mut cap_for = all.clone();
            cap_for[0] = (Edge(b.e), Face(cap));
            println!("R records {fam:?} {z:?} cap-for-wall :: {}", gate(&c, &b, &cap_for));
            let mut cap_too = all.clone();
            cap_too.push((Edge(b.e), Face(cap)));
            println!("R records {fam:?} {z:?} cap-too :: {}", gate(&c, &b, &cap_too));
            for k in 0..2 {
                let mut on_rim = all.clone();
                on_rim[1 + k] = (Vertex(b.v[k]), Edge(b.rims[k]));
                println!("R records {fam:?} {z:?} end{k}-on-rim :: {}", gate(&c, &b, &on_rim));
                on_rim[1 + k] = (Edge(b.e), Edge(b.rims[k]));
                println!("R records {fam:?} {z:?} end{k}-meets-rim :: {}", gate(&c, &b, &on_rim));
            }
            // A true slit elsewhere, recorded for a body whose edge stands off.
            for off in [3.0, 1e3, 1e6] {
                for s in [1.0, -1.0] {
                    let mut far = c.clone();
                    far.d = [s * off * eps(); 2];
                    let f = build(&far);
                    println!("R records {fam:?} {z:?} off {} depth={:.1e} :: {}", s * off,
                        depth(&far) / eps(), gate(&far, &f, &pairs(&far, &f)));
                }
            }
        }
    }
}

/// 3: a crossing named by a meeting with an edge that is not the rim's.
#[test]
fn r12004_wrong_meeting() {
    let mut c = base(Fam::Rod);
    c.z = [0.3, 1.4];
    let (s, k) = c.phi.sin_cos();
    let t = |[o, w, u]: V3| [o * k - w * s, o * s + w * k, u];
    let from = t([1.0, -0.2, 1.0]);
    let q = (from, t([0.0, 0.4, 0.0]), t([-0.3, 0.0, 0.2]), t([-0.2, 0.0, 0.4]));
    c.beside = vec![q];
    let b = build(&c);
    let to = Point3::new(q.0[0] + q.1[0], q.0[1] + q.1[1], q.0[2] + q.1[2]);
    let at = |p: Point3<f64>| b.body.vertex_points().find(|(_, x)| x.equals_exactly(p)).map(|(v, _)| v).expect("v");
    let h = edge_between(&b.body, at(Point3::from_array(q.0)), at(to));
    let own = [(Edge(b.e), Face(b.wall)), (Vertex(b.v[0]), Face(b.wall))];
    for (what, more) in [
        ("e-top", vec![(Edge(b.e), Edge(b.rims[1]))]),
        ("e-h", vec![(Edge(b.e), Edge(h))]),
        ("e-h h-top", vec![(Edge(b.e), Edge(h)), (Edge(h), Edge(b.rims[1]))]),
        ("all", vec![(Edge(b.e), Edge(h)), (Edge(h), Edge(b.rims[1])), (Edge(b.e), Edge(b.rims[1]))]),
    ] {
        let recs: Vec<_> = own.iter().copied().chain(more).collect();
        let t = crate::census::self_ties(&b.body, &decided(&recs), false, band());
        println!("R wrong-meeting {what}: slits={:?} meetings={:?} :: {}", t.ties.slits,
            t.ties.meetings.iter().map(|m| m.edges).collect::<Vec<_>>(), gate(&c, &b, &recs));
    }
}

/// 6: blocks beside, at an end, behind.
#[test]
fn r12004_blocks() {
    for fam in [Fam::Rod, Fam::Bore] {
        for z in [[0.3, 0.7], [0.3, 1.0], [0.3, 1.4]] {
            if fam == Fam::Bore && z != [0.3, 0.7] { continue }
            for pose in [false, true] {
                let mut c = base(fam);
                (c.z, c.pose) = (z, pose);
                c.legs = c.legs.map(|[o, w, _]| [o, w, 0.05]);
                for (what, q) in [
                    ("beside-1e-2", through(1.0, 0.71, (0.4, 0.1), 0.01)),
                    ("beside-1e-5", through(1.0, 0.70001, (0.4, 0.1), 0.01)),
                    ("across", through(1.0, 0.695, (0.4, 0.1), 0.01)),
                    ("past-end-1e-3", through(1.0, 0.695, (0.701, 0.1), 0.01)),
                    ("past-end-1e-6", through(1.0, 0.695, (0.700_001, 0.1), 0.01)),
                    ("at-end", through(1.0, 0.7, (0.7, 0.1), 0.01)),
                    ("at-low-end", through(1.0, 0.7, (0.2, 0.1), 0.01)),
                    ("straddles-end", through(1.0, 0.69, (0.65, 0.1), 0.02)),
                ] {
                    c.beside = vec![q];
                    run(what, &c);
                }
            }
        }
    }
    // A thin wall behind the slit: good.
    for t in [1e-2, 1e-4, 1e-6] {
        for fam in [Fam::Rod] {
            let mut c = base(fam);
            let (s, k) = c.phi.sin_cos();
            // A cavity behind the slit cannot be in a cavity: behind the part.
            let o = 1.0 + 0.3 + t;
            c.legs = [[0.3, -0.1, 0.0], [0.0, 0.2, 0.0]];
            c.legs[0] = [0.3, 0.0, 0.0];
            c.beside = vec![([o * k, o * s, 0.2], [0.2 * k, 0.2 * s, 0.0], [-0.1 * s, 0.1 * k, 0.0], [0.0, 0.0, 0.5])];
            run("good-thin", &c);
        }
        let mut c = base(Fam::Rod);
        let (s, k) = c.phi.sin_cos();
        let o = 1.0 - 0.05 - t;
        let b = build(&c);
        let mut body = b.body.clone();
        let q: Part = ([o * k + 0.025 * s, o * s - 0.025 * k, 0.4], [(1.0 - t) * k - o * k, (1.0 - t) * s - o * s, 0.0], [-0.0005 * s, 0.0005 * k, 0.0], [0.0, 0.0, 0.1]);
        graft_into_the_solid(&mut body, &part_body(q).revert().expect("turns"), q.0);
        c.beside.clear();
        let b2 = Built { body, ..b };
        println!("R thin-behind {t:e} :: {}", gate(&c, &b2, &pairs(&c, &b2)));
    }
}

struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[((self.f() * xs.len() as f64) as usize).min(xs.len() - 1)]
    }
    fn sign(&mut self) -> f64 {
        if self.f() < 0.5 { 1.0 } else { -1.0 }
    }
}

/// 4 and 6: random legs, near tangent and chords among them.
#[test]
fn r12004_fuzz() {
    let get = |k: &str, d: u64| std::env::var(k).ok().and_then(|s| s.parse().ok()).unwrap_or(d);
    let (seed, secs) = (get("R12004_SEED", 1), get("R12004_SECS", 780));
    let mut g = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..20 { g.f(); }
    let start = std::time::Instant::now();
    let e = eps();
    while start.elapsed().as_secs() < secs {
        let fam = g.pick(&ALL);
        let inside = matches!(fam, Fam::InRod | Fam::Bore);
        let mut c = base(fam);
        c.r = g.pick(&[1.0, 1.0, 0.1, 5.0]);
        c.seamed = g.f() < 0.3;
        c.pose = g.f() < 0.3;
        c.phi = g.pick(&[0.7, 0.001, 3.141, -2.0, 1.3]);
        c.z = if inside { [0.3, 0.7] } else { g.pick(&[[0.3, 0.7], [0.3, 1.0], [0.3, 1.4], [0.0, 1.0]]) };
        if c.z == [0.3, 0.7] || c.z == [0.3, 1.4] {
            c.a = g.pick(&[0.0, 0.0, 0.5, 0.9, -0.9]) * e / c.r;
            c.d = [g.pick(&[0.0, 0.0, 0.4, -0.4, 0.9]) * e, g.pick(&[0.0, 0.0, 0.4, -0.4, 0.9]) * e];
        }
        let out = if inside { -1.0 } else { 1.0 };
        let len = c.r * g.pick(&[0.05, 0.3, 0.6]);
        let mut leg = |g: &mut Rng, way: f64| {
            // The lean off the tangent plane: plain, or within a few of tangent.
            let th = match (g.f() * 5.0) as u32 {
                0 | 1 => 0.1 + 1.3 * g.f(),
                2 => 0.02 * g.f(),
                3 => g.sign() * g.pick(&[0.0, 1.0, 5.0, 12.0, 100.0, 1e4]) * e / len,
                _ => {
                    // Along the chord through the wall again `t` round.
                    let t = g.pick(&[0.02, 0.1, 0.4]);
                    -0.5 * t * out * g.sign()
                }
            };
            let up = g.pick(&[0.0, 0.1, -0.1]) * len;
            [out * len * th.sin(), way * len * th.cos(), if c.z[1] < 1.0 { up } else { -up.abs() }]
        };
        // One leg each way round, or both on one side.
        c.legs = if g.f() < 0.8 {
            [leg(&mut g, -1.0), leg(&mut g, 1.0)]
        } else {
            [leg(&mut g, 1.0), [out * len, 0.2 * len, 0.0]]
        };
        if inside { for l in &mut c.legs { l[2] = l[2].clamp(-0.2, 0.2); } }
        // A right-handed part, so that its shell bounds from inside.
        let (_, a, b, l) = part_of(&c);
        let det = det(a, b, l);
        if det.abs() < 1e-6 * c.r * c.r { continue }
        if g.f() < 0.25 {
            let at = c.phi + g.sign() * g.pick(&[0.0, 1e-6, 1e-4, 0.01]);
            let z = g.pick(&[0.4, 0.65, c.z[1].min(0.9) + 1e-6]);
            c.beside = vec![through(c.r, at, (z, 0.05), 0.01 * c.r)];
        }
        run("fuzz", &c);
    }
}

/// Slits at halves of the wall's turn, and flat legs across the rim.
#[test]
fn r12004_halves() {
    use core::f64::consts::PI;
    for (up, zs) in [(0.05, vec![[0.3, 1.4], [0.3, 1.0], [0.25, 0.5]]), (0.0, vec![[0.3, 1.4], [0.5, 1.3]])] {
        for z in zs {
            for seamed in [true, false] {
                for phi in [0.7, PI / 4.0, PI / 2.0, 0.75 * PI, PI, -PI / 2.0, 3.0, 3.2] {
                    let mut c = base(Fam::Rod);
                    (c.seamed, c.phi, c.z) = (seamed, phi, z);
                    c.legs = [[0.3, -0.2, -up], [0.3, 0.2, 1.6 * up]];
                    run("halves", &c);
                }
            }
        }
    }
}

/// The body with no record of the edge on the wall, asked of the question.
#[test]
fn r12004_unrecorded_question() {
    let c = base(Fam::Rod);
    let b = build(&c);
    let recs = &pairs(&c, &b)[1..];
    let t = crate::census::self_ties(&b.body, &decided(recs), false, band());
    println!("R unrecorded :: {:?}", verdict_tied(&b.body, t.ties));
}

/// The two ends off the wall by parts of ε, and a small lean round.
#[test]
fn r12004_offs() {
    let e = eps();
    for fam in ALL {
        for z in [[0.5, 0.8], [0.5, 1.3]] {
            if fam == Fam::Bore && z[1] > 1.0 { continue }
            for d in [[0.0, 0.0], [0.0, 0.5], [0.0, -0.5], [0.5, 0.0], [0.5, 0.5], [0.9, -0.9], [0.05, -0.05]] {
                for k in [0.0, 1e-3, 1e-2, 1e-1] {
                    let mut c = base(fam);
                    (c.z, c.d, c.a) = (z, d.map(|x| x * e), k * (2.0 * e).sqrt());
                    run("offs", &c);
                }
            }
        }
    }
}

/// Where a slit across the rim is refused at half a turn on a seamed wall.
#[test]
fn r12004_half_turn() {
    use core::f64::consts::PI;
    for (r, phi, z) in [
        (1.0, PI, [0.3, 1.4]), (1.0, PI, [-0.4, 0.6]), (1.0, PI, [0.2, 1.2]), (2.0, PI, [0.3, 1.4]), (0.3, PI, [0.3, 1.4]),
        (1.0, PI + 1e-12, [0.3, 1.4]), (1.0, PI - 1e-12, [0.3, 1.4]), (1.0, PI + 1e-6, [0.3, 1.4]),
        (1.0, PI - 1e-6, [0.3, 1.4]), (1.0, PI + 1e-3, [0.3, 1.4]), (1.0, PI - 1e-3, [0.3, 1.4]),
        (1.0, PI, [0.3, 0.9]), (1.0, PI, [0.0, 1.0]),
    ] {
        for pose in [false, true] {
            let mut c = base(Fam::Rod);
            (c.seamed, c.r, c.phi, c.z, c.pose) = (true, r, phi, z, pose);
            c.legs = [[0.3, -0.2, -0.05], [0.3, 0.2, 0.08]];
            run("half-turn", &c);
        }
    }
}

#[test]
fn r12004_small_lean() {
    let e = eps();
    for d in [0.0, 0.5] {
        for k in [0.1, 0.5, 0.9, 1.5, 3.0, 9.0, 11.0, 20.0, 1e3, 1e4] {
            let mut c = base(Fam::Rod);
            (c.d, c.a) = ([d * e; 2], k * e);
            run("small", &c);
        }
    }
}
