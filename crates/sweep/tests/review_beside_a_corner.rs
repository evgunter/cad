//! Review probes: bodies stood by a point and its outward normal, so that no
//! pose comes from the change's own generator.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::{
    ball_poled_z, brick, extruded, finished, lofted_cylinder, revolved_about_y, sketch_at,
    sketch_from_axes, turn_about,
};
use topo::{Body, Cell, ContactRecords, FaceKey, ValidationError, VertexKey};

fn tol() -> Tol {
    Tol::witness()
}
fn eps() -> f64 {
    tol().eps()
}

/// A small generator of its own.
struct Dice(u64);
impl Dice {
    fn unit(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn within(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    /// From 1 ε to 0.55·√ε, evenly in the logarithm, either way.
    fn step(&mut self) -> f64 {
        let (a, b) = (eps().ln(), (0.55 * eps().sqrt()).ln());
        let s = self.within(a, b).exp();
        if self.unit() < 0.5 { -s } else { s }
    }
}

type V = Vec3<f64>;
fn radial(a: f64) -> V {
    Vec3::new(a.cos(), a.sin(), 0.0)
}
fn moved(m: &Affine3<f64>, body: &Body<f64>) -> Body<f64> {
    topo::transform_rigid(body, &geom_core::test_support::rigid(m, tol())).unwrap()
}

/// `body` stood on the plane z = 1 at `at`, `sunk` into it, by its point `low`
/// whose outward normal is `n`.
fn stand(body: &Body<f64>, low: V, n: V, at: (f64, f64), sunk: f64) -> Body<f64> {
    let down = Vec3::new(0.0, 0.0, -1.0);
    let axis = n.cross(down);
    let turn = if axis.norm() < 1e-15 {
        assert!(n.z < 0.0);
        Affine3::translation(Vec3::new(0.0, 0.0, 0.0))
    } else {
        turn_about(
            [0.0; 3],
            [axis.x, axis.y, axis.z],
            axis.norm().atan2(n.dot(down)),
        )
    };
    let body = moved(&turn, body);
    let p = turn.transform_point(Point3::new(low.x, low.y, low.z));
    moved(
        &Affine3::translation(Point3::new(at.0, at.1, 1.0 - sunk) - p),
        &body,
    )
}

struct Out {
    ok: bool,
    asked: Vec<[Cell; 2]>,
    kinds: Vec<String>,
}

fn kind(both: &Body<f64>, x: topo::EntityId) -> String {
    match x {
        topo::EntityId::Face(f) => format!("{:?}", both.face_surface(f).unwrap().kind()),
        topo::EntityId::Solid(_) => "Solid".to_owned(),
        x => format!("{x:?}"),
    }
}

/// The gate with `held` on record, then with all that it asks for besides.
fn ask(both: &Body<f64>, held: &[[Cell; 2]]) -> Out {
    let mut asked = held.to_vec();
    loop {
        let records: ContactRecords = (asked.iter())
            .map(|&[x, y]| {
                let pair = topo::Contact::new(both, x, y).unwrap();
                topo::Cited::new(pair, topo::Cites::decided(0))
            })
            .collect();
        let found = topo::validate_pseudomanifold(both, &records, tol())
            .err()
            .unwrap_or_default();
        let more: Vec<_> = (found.iter())
            .filter_map(topo::census_contact_row)
            .map(|row| [row.cells[0], row.cells[1]])
            .filter(|c| !asked.contains(c))
            .collect();
        if more.is_empty() {
            let mut kinds: Vec<_> = (found.iter())
                .map(|e| match e {
                    ValidationError::CensusUndecidable { a, b, .. } => {
                        let mut p = [kind(both, *a), kind(both, *b)];
                        p.sort();
                        p.join("-")
                    }
                    e => format!("{e:?}").chars().take(60).collect(),
                })
                .collect();
            kinds.sort();
            return Out {
                ok: found.is_empty(),
                asked,
                kinds,
            };
        }
        asked.extend(more);
    }
}

fn slab() -> Body<f64> {
    brick::<f64>((-3.0, 7.0), (-3.0, 7.0), (0.0, 1.0), tol())
}
fn with(slab: &Body<f64>, body: &Body<f64>) -> Body<f64> {
    let mut both = slab.clone();
    topo::graft_disjoint_all_keyed(&mut both, body).unwrap();
    both
}
/// The planar faces at z = 1 that hold a point by `on`.
fn tops(both: &Body<f64>) -> Vec<FaceKey> {
    (both.faces())
        .filter(|&(f, _)| {
            matches!(both.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().z.abs() > 0.99999 && (frame.origin().z - 1.0).abs() < 1e-12)
        })
        .map(|(f, _)| f)
        .collect()
}
fn lowest(both: &Body<f64>, near: (f64, f64)) -> VertexKey {
    (both.vertex_points())
        .filter(|(_, p)| (p.x - near.0).hypot(p.y - near.1) < 0.12)
        .min_by(|a, b| (a.1.z - 1.0).abs().total_cmp(&(b.1.z - 1.0).abs()))
        .expect("a corner near the touch")
        .0
}
fn height(both: &Body<f64>, v: VertexKey) -> f64 {
    (both.vertex_points().find(|x| x.0 == v).unwrap().1.z - 1.0) / eps()
}

fn turned(outline: Vec<(f64, f64, f64)>) -> Body<f64> {
    turned_by(outline, Revolution::Full)
}
fn turned_by(outline: Vec<(f64, f64, f64)>, by: Revolution<f64>) -> Body<f64> {
    let o = outline
        .into_iter()
        .map(|(x, y, b)| (Point2::new(x, y), b))
        .collect();
    moved(
        &turn_about([0.0; 3], [1.0, 0.0, 0.0], FRAC_PI_2),
        &revolved_about_y(o, by, tol()),
    )
}
fn rod(r: f64, h: f64, seam: f64) -> Body<f64> {
    let (s, c) = seam.sin_cos();
    let circle = vec![
        (Point2::new(r * c, r * s), 1.0),
        (Point2::new(-r * c, -r * s), 1.0),
    ];
    extruded(sketch_at(0.0), vec![bulge_loop(circle)], h, tol())
}
/// The azimuth of the corner of a rim at z = 0.
fn seam_of(body: &Body<f64>, r: f64) -> f64 {
    let p = (body.vertex_points())
        .min_by(|a, b| {
            let off = |p: Point3<f64>| p.z.abs() + (p.x.hypot(p.y) - r).abs();
            off(a.1).total_cmp(&off(b.1))
        })
        .unwrap()
        .1;
    p.y.atan2(p.x)
}
/// The rim's normal at azimuth `a`, `lean` from its axis.
fn rim_normal(a: f64, lean: f64) -> V {
    radial(a) * lean.sin() + Vec3::new(0.0, 0.0, -lean.cos())
}

/// One pose of `shape`: what it is, the body, its low point and normal there.
fn pose(shape: &str, step: f64, d: &mut Dice) -> (String, Body<f64>, V, V) {
    match shape {
        "disc" | "cylinder" | "cone" | "loft" => {
            let r = if shape == "loft" {
                1.0
            } else {
                d.within(0.2, 0.9)
            };
            let h = if shape == "disc" {
                d.within(0.02, 0.1)
            } else {
                d.within(0.4, 1.0)
            };
            let lean = d.within(0.15, 1.1);
            let body = match shape {
                "loft" => lofted_cylinder(h, tol()),
                "cone" => turned(vec![
                    (0.0, 0.0, 0.0),
                    (r, 0.0, 0.0),
                    (0.6 * r, h, 0.0),
                    (0.0, h, 0.0),
                ]),
                _ => rod(r, h, d.within(-3.0, 3.0)),
            };
            let a = seam_of(&body, r) + step / r;
            (
                format!("r {r:.3} h {h:.3} lean {lean:.3}"),
                body,
                radial(a) * r,
                rim_normal(a, lean),
            )
        }
        "ball" => {
            let r = d.within(0.1, 0.9);
            let (t, a) = (step / r, d.within(-3.0, 3.0));
            let n = radial(a) * t.sin() - Vec3::new(0.0, 0.0, t.cos());
            (
                format!("r {r:.3} a {a:.3}"),
                ball_poled_z(r, Vec3::new(0.0, 0.0, 0.0), tol()),
                n * r,
                n,
            )
        }
        "ring" => {
            let big = d.within(0.3, 0.7);
            let small = big * d.within(0.1, 0.95);
            // The section's corner stands at the angle `from`, the lowest
            // point beside it round the section and along the ring.
            let from = -d.within(0.2, 1.3);
            let way = d.within(-PI, PI);
            let corner = |f: f64| (big + small * f.cos(), small * f.sin(), 1.0);
            let body = turned(vec![corner(from), corner(from + PI)]);
            let r = big + small * from.cos();
            let v = (body.vertex_points())
                .find(|(_, p)| (p.x.hypot(p.y) - r).abs() + (p.z - small * from.sin()).abs() < 1e-9)
                .unwrap()
                .1;
            let a = v.y.atan2(v.x) + step * way.cos() / r;
            let b = from + step * way.sin() / small;
            let n = radial(a) * b.cos() + Vec3::new(0.0, 0.0, b.sin());
            let what = format!("R {big:.3} r {small:.3} from {from:.3} way {way:.3}");
            (what, body, radial(a) * big + n * small, n)
        }
        _ => panic!("{shape}"),
    }
}

/// Claim 7: random poses, sound with what is asked for.
fn table(shape: &str, seed: u64, n: usize) {
    let mut d = Dice(seed);
    let mut bad = 0;
    for _ in 0..n {
        let step = d.step();
        let (what, body, low, normal) = pose(shape, step, &mut d);
        let at = (d.within(1.0, 3.0), d.within(1.0, 3.0));
        let body = stand(&body, low, normal, at, 0.0);
        let mut both = with(&slab(), &body);
        let v = lowest(&both, at);
        let h = height(&both, v);
        if d.unit() < 0.5 {
            // The whole, turned out of the axes.
            both = moved(
                &turn_about([0.3, 0.1, 0.2], [0.48, 0.64, 0.6], d.within(-2.0, 2.0)),
                &both,
            );
        }
        let out = ask(&both, &[]);
        let fine = out.ok && out.asked.len() == 1;
        bad += usize::from(!fine);
        println!(
            "table {shape} {what}: step {:.3e} eps, corner {h:.4} eps: ok {} asked {:?} {:?}",
            step / eps(),
            out.ok,
            out.asked.len(),
            out.kinds
        );
    }
    println!("TABLE {shape} eps {:e}: {bad} of {n} refused", eps());
}
macro_rules! tables { ($($t:ident $s:literal),*) => { $(#[test] fn $t() { table($s, 77, 10); })* } }
tables!(table_disc "disc", table_cylinder "cylinder", table_cone "cone", table_loft "loft", table_ball "ball", table_ring "ring");

/// Claim 6: each shape pushed in, its corner on record whatever is asked.
fn sunk(shape: &str) {
    let mut d = Dice(4242);
    let mut wrong = vec![];
    for depth in [0.5, 0.95, 2.0, 5.0, 9.0, 11.0, 20.0, 1000.0] {
        // The corner stands `up` ε over the plane; its step makes it.
        for up in [-0.9, 0.0, 0.9] {
            let probe = |s: f64, d: u64| pose(shape, s, &mut Dice(d));
            let seed = (d.unit() * 1e9) as u64;
            // Bisect the step on the corner's height.
            let stood = |s: f64| {
                let (what, body, low, n) = probe(s, seed);
                let both = with(&slab(), &stand(&body, low, n, (2.0, 2.0), depth * eps()));
                let v = lowest(&both, (2.0, 2.0));
                (what, height(&both, v), v, both)
            };
            let (mut lo, mut hi) = (0.0, 0.01);
            if -depth > up {
                continue;
            }
            for _ in 0..40 {
                let mid = 0.5 * (lo + hi);
                if stood(mid).1 < up {
                    lo = mid
                } else {
                    hi = mid
                }
            }
            let (what, h, v, both) = stood(hi);
            let top = tops(&both)[0];
            let corner = [Cell::Vertex(v), Cell::Face(top)];
            for (how, held) in [("asked", vec![]), ("held", vec![corner])] {
                let out = ask(&both, &held);
                println!(
                    "sunk {shape} {what} depth {depth} corner {h:.3} {how}: ok {} asked {} {:?}",
                    out.ok,
                    out.asked.len(),
                    out.kinds
                );
                if out.ok && depth > 1.0 {
                    wrong.push(format!("{shape} {what} {depth} {h} {how}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "SUNK AND OK: {wrong:#?}");
}
macro_rules! sinks { ($($t:ident $s:literal),*) => { $(#[test] fn $t() { sunk($s); })* } }
sinks!(sunk_disc "disc", sunk_cylinder "cylinder", sunk_cone "cone", sunk_loft "loft", sunk_ball "ball", sunk_ring "ring");

fn show(name: &str, both: &Body<f64>, held: &[[Cell; 2]]) -> bool {
    let out = ask(both, held);
    println!(
        "{name}: ok {} asked {:?} left {:?}",
        out.ok, out.asked, out.kinds
    );
    out.ok
}

/// A slab with a groove or a gap narrower than the band's patch, the ball's
/// pole over one side and its lowest point over the other, or over the groove.
#[test]
fn a_ball_across_a_groove() {
    let reach = (2.0 * 0.5 * eps()).sqrt();
    let part = |x0: f64, x1: f64| brick::<f64>((x0, x1), (0.0, 4.0), (0.0, 1.0), tol());
    for (sunk, apart) in [(0.0, 0.9), (0.5, 1.2), (0.9, 1.3), (2.0, 1.5), (20.0, 4.0)] {
        for wide in [0.1, 0.5, 0.8] {
            let (half, step) = (0.5 * wide * reach, apart * reach);
            if half * 2.0 < 12.0 * eps() {
                continue;
            }
            let grooved = {
                let o = [
                    (0.0, 0.0),
                    (4.0, 0.0),
                    (4.0, 1.0),
                    (2.0 + half, 1.0),
                    (2.0 + half, 0.5),
                    (2.0 - half, 0.5),
                    (2.0 - half, 1.0),
                    (0.0, 1.0),
                ];
                let plane = sketch_from_axes(
                    Point3::new(0.0, 4.0, 0.0),
                    Vec3::unit_x(),
                    Vec3::new(0.0, 0.0, 1.0),
                    tol(),
                );
                extruded(
                    plane,
                    vec![bulge_loop(
                        o.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec(),
                    )],
                    4.0,
                    tol(),
                )
            };
            let two = with(&part(0.0, 2.0 - half), &part(2.0 + half, 4.0));
            for (what, base) in [("groove", &grooved), ("two slabs", &two)] {
                // The lowest point past the far side, the pole `step` back.
                for (place, low_x) in [("beyond", 2.0 + half + 0.2 * reach), ("over it", 2.0)] {
                    let t = step / 0.5;
                    let n = Vec3::new(t.sin(), 0.0, -t.cos());
                    let ball = ball_poled_z(0.5, Vec3::new(0.0, 0.0, 0.0), tol());
                    let both = with(base, &stand(&ball, n * 0.5, n, (low_x, 2.0), sunk * eps()));
                    let v = lowest(&both, (low_x, 2.0));
                    let name = format!(
                        "{what} {wide} {place} sunk {sunk} pole {:.2}",
                        height(&both, v)
                    );
                    let ok = show(&name, &both, &[]);
                    let side: Vec<_> = tops(&both)
                        .into_iter()
                        .map(|f| [Cell::Vertex(v), Cell::Face(f)])
                        .collect();
                    for held in &side {
                        let ok2 = show(&format!("{name} held"), &both, &[*held]);
                        assert!(sunk < 1.5 || place == "over it" || !ok2, "{name}");
                    }
                    assert!(sunk < 1.5 || place == "over it" || !ok, "{name}");
                }
            }
        }
    }
}

/// A slab with a round hole, and a ball beside or over the hole's edge.
#[test]
fn a_ball_beside_a_hole() {
    let hole: Vec<_> = vec![(Point2::new(2.3, 2.0), 1.0), (Point2::new(1.7, 2.0), 1.0)];
    let outer =
        [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)].map(|(x, y)| (Point2::new(x, y), 0.0));
    let base = extruded(
        sketch_at(0.0),
        vec![bulge_loop(outer.to_vec()), bulge_loop(hole)],
        1.0,
        tol(),
    );
    let reach = (2.0 * 0.5 * eps()).sqrt();
    let ball = ball_poled_z(0.5, Vec3::new(0.0, 0.0, 0.0), tol());
    // The lowest point `out` from the edge at azimuth 0.5, the pole further.
    for out in [-1.3, -0.5, -0.1, 0.0, 0.1, 0.5, 2.0] {
        for back in [0.0, 0.8, 1.3] {
            for sunk in [0.0, 0.9, 5.0, 100.0] {
                let dir = radial(0.5);
                let t = back * reach / 0.5;
                let n = Vec3::new(-dir.x * t.sin(), -dir.y * t.sin(), -t.cos());
                let r = 0.3 + out * reach;
                let at = (2.0 + dir.x * r, 2.0 + dir.y * r);
                let both = with(&base, &stand(&ball, n * 0.5, n, at, sunk * eps()));
                let v = lowest(&both, at);
                let name = format!(
                    "hole out {out} back {back} sunk {sunk} pole {:.2}",
                    height(&both, v)
                );
                let ok = show(&name, &both, &[]);
                let held = [Cell::Vertex(v), Cell::Face(tops(&both)[0])];
                let ok2 = show(&format!("{name} held"), &both, &[held]);
                assert!(sunk < 2.0 || out < -0.01 || !(ok || ok2), "{name}");
            }
        }
    }
}

/// A ball whose wall is cut by a parallel beside its pole: a cap a few of the
/// patch wide, its boundary's corner, and the lowest point in either wall.
#[test]
fn a_ball_with_a_small_cap() {
    let r = 0.5;
    let reach = (2.0 * r * eps()).sqrt();
    let mut d = Dice(9);
    for cap in [0.4, 0.9, 1.5, 3.0] {
        let t: f64 = cap * reach / r;
        let o = vec![
            (0.0, -r, (t / 4.0).tan()),
            (r * t.sin(), -r * t.cos(), ((PI - t) / 4.0).tan()),
            (0.0, r, 0.0),
        ];
        let o: Vec<_> = o
            .into_iter()
            .map(|(x, y, b)| (Point2::new(x, y), b))
            .collect();
        let made = std::panic::catch_unwind(|| revolved_about_y(o, Revolution::Full, tol()));
        let Ok(ball) = made else {
            println!("cap {cap}: not built");
            continue;
        };
        let ball = moved(&turn_about([0.0; 3], [1.0, 0.0, 0.0], FRAC_PI_2), &ball);
        for _ in 0..12 {
            let (s, a) = (d.within(0.0, 2.0) * reach / r, d.within(-3.1, 3.1));
            let sunk = [0.0, 0.5, 0.9, 5.0][(d.unit() * 4.0) as usize];
            let n = radial(a) * s.sin() - Vec3::new(0.0, 0.0, s.cos());
            let both = with(&slab(), &stand(&ball, n * r, n, (2.0, 2.0), sunk * eps()));
            let hs: Vec<_> = both
                .vertex_points()
                .filter(|(_, p)| (p.x - 2.0).hypot(p.y - 2.0) < 0.02)
                .map(|(v, p)| format!("{v:?} {:.2}", (p.z - 1.0) / eps()))
                .collect();
            let name = format!(
                "cap {cap} low at {:.2} a {a:.2} sunk {sunk} {hs:?}",
                s * r / reach
            );
            let ok = show(&name, &both, &[]);
            let top = tops(&both)[0];
            let near: Vec<_> = both
                .vertex_points()
                .filter(|(_, p)| (p.x - 2.0).hypot(p.y - 2.0) < 0.02)
                .map(|(v, _)| [Cell::Vertex(v), Cell::Face(top)])
                .collect();
            for h in &near {
                assert!(
                    !(show(&format!("{name} held"), &both, &[*h]) && sunk > 1.5),
                    "{name}"
                );
            }
            assert!(sunk < 1.5 || !ok, "{name}");
        }
    }
}

/// Rings with a hole about to close and rings nearly level, touching and sunk.
#[test]
fn rings_at_the_ends_of_their_kind() {
    let small = 0.3;
    for over in [1e-1, 1e-3, 1e-6, 100.0 * eps(), 20.0 * eps()] {
        for rise in [0.5, 5.0, 22.0, 100.0, 1e4, 0.3 / eps()] {
            let big = small + over;
            let from = -FRAC_PI_2 + 0.2 * eps().sqrt();
            let corner = |f: f64| (big + small * f.cos(), small * f.sin(), 1.0);
            let made = std::panic::catch_unwind(|| turned(vec![corner(from), corner(from + PI)]));
            let Ok(ring) = made else {
                println!("ring over {over:e}: not built");
                break;
            };
            let v = (ring.vertex_points())
                .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
                .unwrap()
                .1;
            let lean = rise * eps() / (2.0 * big);
            for off in [0.0, 0.3, PI] {
                let a = v.y.atan2(v.x) + off;
                let n = rim_normal(a, lean);
                for sunk in [0.0, 0.9, 5.0, 100.0] {
                    let both = with(
                        &slab(),
                        &stand(
                            &ring,
                            radial(a) * big + n * small,
                            n,
                            (2.0, 2.0),
                            sunk * eps(),
                        ),
                    );
                    let v = (both.vertex_points())
                        .filter(|(_, p)| p.z > 1.0 - 1e-3 && (p.x - 2.0).hypot(p.y - 2.0) < 1.5)
                        .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
                        .unwrap()
                        .0;
                    let name = format!(
                        "ring over {over:e} rise {rise:e} off {off:.1} sunk {sunk} corner {:.2}",
                        height(&both, v)
                    );
                    let ok = show(&name, &both, &[]);
                    let ok2 = show(
                        &format!("{name} held"),
                        &both,
                        &[[Cell::Vertex(v), Cell::Face(tops(&both)[0])]],
                    );
                    assert!(sunk < 1.5 || !(ok || ok2), "{name}");
                }
            }
        }
    }
}

/// A rod and a frustum lying on their sides, the seam beside the lowest line.
#[test]
fn lying_on_a_line() {
    let r = 0.5;
    let reach = (2.0 * r * eps()).sqrt();
    let cone = turned(vec![
        (0.0, 0.0, 0.0),
        (r, 0.0, 0.0),
        (0.3, 0.8, 0.0),
        (0.0, 0.8, 0.0),
    ]);
    let slope = (0.2f64).atan2(0.8);
    for (what, body, tilt) in [("rod", rod(r, 0.8, 0.4), 0.0), ("cone", cone, slope)] {
        for past in [0.0, 1e-3, 0.3, 0.9, 1.5, 5.0, 100.0] {
            for sunk in [0.0, 5.0, 100.0] {
                let a = seam_of(&body, r) + past * reach / r;
                let n = radial(a) * f64::cos(tilt) + Vec3::new(0.0, 0.0, f64::sin(tilt));
                let both = with(
                    &slab(),
                    &stand(&body, radial(a) * r, n, (2.0, 2.0), sunk * eps()),
                );
                let v = lowest(&both, (2.0, 2.0));
                let top = tops(&both)[0];
                let name = format!(
                    "lying {what} past {past} sunk {sunk} corner {:.3}",
                    height(&both, v)
                );
                let ok = show(&name, &both, &[]);
                assert!(sunk < 1.5 || !ok, "{name}");
                // The corners alone, with no line on record.
                let near: Vec<_> = (both.vertex_points())
                    .filter(|(_, p)| {
                        (p.z - 1.0).abs() < 1.0 * eps()
                            && p.x.abs() < 6.9
                            && p.y.abs() < 6.9
                            && p.x > -2.9
                            && p.y > -2.9
                    })
                    .map(|(v, _)| [Cell::Vertex(v), Cell::Face(top)])
                    .collect();
                let records: ContactRecords = (near.iter())
                    .map(|&[x, y]| {
                        topo::Cited::new(
                            topo::Contact::new(&both, x, y).unwrap(),
                            topo::Cites::decided(0),
                        )
                    })
                    .collect();
                let alone = topo::validate_pseudomanifold(&both, &records, tol());
                println!("{name}: {} corners alone: ok {}", near.len(), alone.is_ok());
                assert!(alone.is_err(), "a line on nobody's record: {name}");
            }
        }
    }
}

/// A rod's end cut aslant, stood on the ellipse beside its corner.
#[test]
fn an_oblique_end() {
    let r = 0.5;
    for tilt in [0.3f64, 0.8, -0.5] {
        let cutter = {
            let b = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0), tol());
            moved(&turn_about([0.0; 3], [0.0, 1.0, 0.0], tilt), &b)
        };
        let rod = moved(
            &Affine3::translation(Vec3::new(0.0, 0.0, -1.5)),
            &rod(r, 3.0, 0.4),
        );
        let cut = topo::subtract(
            &finished("rod", rod, tol()),
            &finished("half", cutter, tol()),
            tol(),
        );
        let Ok(topo::BooleanResult::Body(cut)) = cut else {
            panic!("the cut")
        };
        let body = cut.body.into_body();
        // The ellipse at azimuth `a`: the wall's own point on the cut plane.
        let up = Vec3::new(tilt.sin(), 0.0, tilt.cos());
        let on = |a: f64| radial(a) * r - Vec3::new(0.0, 0.0, up.dot(radial(a)) * r / up.z);
        let v = (body.vertex_points())
            .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
            .unwrap()
            .1;
        for lean in [0.3, 0.8] {
            for step in [
                0.0,
                2.0 * eps(),
                100.0 * eps(),
                0.1 * eps().sqrt(),
                0.4 * eps().sqrt(),
                -0.4 * eps().sqrt(),
            ] {
                for sunk in [0.0, 5.0] {
                    let a = v.y.atan2(v.x) + step;
                    // Between the cut's normal and the wall's, across the rim.
                    let n = (radial(a) * f64::sin(lean) - up * f64::cos(lean)).normalize();
                    let both = with(&slab(), &stand(&body, on(a), n, (2.0, 2.0), sunk * eps()));
                    let k = lowest(&both, (2.0, 2.0));
                    let name = format!(
                        "oblique {tilt} lean {lean} step {:.1} sunk {sunk} corner {:.3}",
                        step / eps(),
                        height(&both, k)
                    );
                    let ok = show(&name, &both, &[]);
                    let ok2 = show(
                        &format!("{name} held"),
                        &both,
                        &[[Cell::Vertex(k), Cell::Face(tops(&both)[0])]],
                    );
                    assert!(sunk < 1.5 || !(ok || ok2), "{name}");
                }
            }
        }
    }
}

/// Discs hardly off level, the corner at the lowest point or beside it: what
/// the old rule and the new one say.
#[test]
fn hardly_off_level() {
    let r = 0.5;
    for lean in [
        5.0 * eps(),
        30.0 * eps(),
        1e3 * eps(),
        1e5 * eps(),
        1e-3,
        1e-2,
    ] {
        for step in [0.0, 1.0 * eps(), 0.01, 0.1, 0.5, 1.0] {
            for sunk in [0.0, 5.0] {
                let body = rod(r, 0.6, 0.4);
                let a = seam_of(&body, r) + step;
                let both = with(
                    &slab(),
                    &stand(
                        &body,
                        radial(a) * r,
                        rim_normal(a, lean),
                        (2.0, 2.0),
                        sunk * eps(),
                    ),
                );
                let name = format!("level lean {:.1} step {step:.2e} sunk {sunk}", lean / eps());
                let ok = show(&name, &both, &[]);
                assert!(sunk < 1.5 || !ok, "{name}");
            }
        }
    }
}

/// A wedge of a ball, its edge the ball's axis, the lowest point of the whole
/// ball outside the wedge, inside it, or on its side.
#[test]
fn a_wedge_of_a_ball() {
    let r = 0.5;
    let o = || vec![(0.0, -r, 1.0), (0.0, r, 0.0)];
    let reach = (2.0 * r * eps()).sqrt();
    for turn in [1.0, 2.5, 4.0] {
        let wedge = turned_by(o(), Revolution::Partial(turn));
        for a in [-3.0, -2.0, -1.0, -0.3, 0.0, 0.5, 1.0, 2.0, 3.0] {
            for s in [0.3, 0.9, 1.5] {
                for sunk in [0.0, 0.8, 5.0] {
                    let t: f64 = s * reach / r;
                    let n = radial(a) * t.sin() - Vec3::new(0.0, 0.0, t.cos());
                    let both = with(&slab(), &stand(&wedge, n * r, n, (2.0, 2.0), sunk * eps()));
                    let v = lowest(&both, (2.0, 2.0));
                    let h = height(&both, v);
                    let name = format!("wedge {turn} a {a} s {s} sunk {sunk} pole {h:.2}");
                    let ok = show(
                        &name,
                        &both,
                        &[[Cell::Vertex(v), Cell::Face(tops(&both)[0])]],
                    );
                    assert!(!(ok && h < -1.5), "{name}");
                }
            }
        }
    }
}

/// How the lean decides: the corner half an ε over the slab, however far
/// along the rim or the ring that puts it.
#[test]
fn a_corner_half_an_eps_up_at_any_lean() {
    for lean in [1e-7f64, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.03, 0.1, 0.3, 1.0] {
        for up in [0.05f64, 0.5] {
            let r = 0.5;
            let c = 1.0 - up * eps() / (r * lean.sin());
            if c < -0.9 {
                continue;
            }
            let a = c.acos();
            let body = rod(r, 0.6, 0.4);
            let at = seam_of(&body, r) + a;
            let both = with(
                &slab(),
                &stand(&body, radial(at) * r, rim_normal(at, lean), (2.0, 2.0), 0.0),
            );
            println!("-- rod lean {lean:e} up {up} along {:.2e} rad", a);
            show(
                &format!("ANY rod lean {lean:e} up {up} along {a:.2e}"),
                &both,
                &[],
            );
            let (big, small) = (0.5, 0.2);
            // Along the ring: the height goes by R·sin(lean).
            let ring = turned(vec![
                (big + small * lean.sin(), -small * lean.cos(), 1.0),
                (big - small * lean.sin(), small * lean.cos(), 1.0),
            ]);
            let v = ring
                .vertex_points()
                .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
                .unwrap()
                .1;
            let at = v.y.atan2(v.x) + a;
            let n = rim_normal(at, lean);
            let both = with(
                &slab(),
                &stand(&ring, radial(at) * big + n * small, n, (2.0, 2.0), 0.0),
            );
            println!("-- ring");
            show(
                &format!("ANY ring lean {lean:e} up {up} along {a:.2e}"),
                &both,
                &[],
            );
        }
    }
}

/// A ball bored along its axis by a hole narrower than the band's patch, its
/// wall a face of two rims, stood on a point beside the hole: the way from the
/// lowest point to the rim's corner crosses the hole or goes round it.
#[test]
fn a_ball_bored_beside_its_lowest_point() {
    let r: f64 = 0.5;
    let reach = (2.0 * r * eps()).sqrt();
    for wide in [0.15, 0.4, 0.8] {
        let a = wide * reach;
        let z = (r * r - a * a).sqrt();
        let arc = PI - 2.0 * (a / r).asin();
        let made =
            std::panic::catch_unwind(|| turned(vec![(a, -z, (arc / 4.0).tan()), (a, z, 0.0)]));
        let Ok(body) = made else {
            println!("bored {wide}: not built");
            continue;
        };
        let v = body
            .vertex_points()
            .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
            .unwrap()
            .1;
        for low in [0.0, 0.1, 0.5, 0.9, 1.3] {
            for round in [0.0, 1.5, PI] {
                for sunk in [0.0, 0.5, 5.0, 1000.0] {
                    let t: f64 = low * reach / r;
                    let n = radial(v.y.atan2(v.x) + round) * t.sin() - Vec3::new(0.0, 0.0, t.cos());
                    let both = with(&slab(), &stand(&body, n * r, n, (2.0, 2.0), sunk * eps()));
                    let c = lowest(&both, (2.0, 2.0));
                    let name = format!(
                        "bored {wide} low {low} round {round:.1} sunk {sunk} corner {:.2}",
                        height(&both, c)
                    );
                    let ok = show(&name, &both, &[]);
                    let ok2 = show(
                        &format!("{name} held"),
                        &both,
                        &[[Cell::Vertex(c), Cell::Face(tops(&both)[0])]],
                    );
                    assert!(sunk < 1.5 || low < wide || !(ok || ok2), "{name}");
                }
            }
        }
    }
}

/// A ring whose lowest point is beside the circle that parts its two walls and
/// a radian from that circle's one corner: the touch on record is an edge's.
#[test]
fn a_ring_beside_the_circle_of_two_walls() {
    let (big, small) = (0.5, 0.2);
    let from = -0.6f64;
    let corner = |f: f64| (big + small * f.cos(), small * f.sin(), 1.0);
    let ring = turned(vec![corner(from), corner(from + PI)]);
    let v = ring
        .vertex_points()
        .min_by(|a, b| a.1.z.total_cmp(&b.1.z))
        .unwrap()
        .1;
    let at = v.y.atan2(v.x) + 1.0;
    let reach = (2.0 * small * eps()).sqrt();
    for aside in [0.0, 1e-3, 0.3, 0.9, 1.2, 5.0, 100.0] {
        for side in [1.0, -1.0] {
            for sunk in [0.0, 0.5, 5.0, 1000.0] {
                let b = from + side * aside * reach / small;
                let n = radial(at) * b.cos() + Vec3::new(0.0, 0.0, b.sin());
                let both = with(
                    &slab(),
                    &stand(
                        &ring,
                        radial(at) * big + n * small,
                        n,
                        (2.0, 2.0),
                        sunk * eps(),
                    ),
                );
                let name = format!("parted aside {aside} side {side} sunk {sunk}");
                let ok = show(&name, &both, &[]);
                assert!(sunk < 1.5 || !ok, "{name}");
                // The circle's own touch on record, which nothing asks for.
                let low = |e: topo::EdgeKey| {
                    let c = both.edge(e).unwrap().certified().unwrap();
                    let (a, b) = c.params();
                    (0..=20_000)
                        .map(|i| c.carrier().eval(a + (b - a) * f64::from(i) / 20_000.0).z - 1.0)
                        .fold(f64::INFINITY, |m, z| m.min(z.abs()))
                };
                let top = tops(&both)[0];
                let near = both
                    .edges()
                    .map(|(e, _)| e)
                    .filter(|&e| {
                        let ends = <[_; 2]>::from(both.edge_vertices(e).unwrap());
                        ends[0] == ends[1] && low(e) < 1e-3
                    })
                    .min_by(|&a, &b| low(a).total_cmp(&low(b)))
                    .unwrap();
                let ok = show(
                    &format!("{name} circle held"),
                    &both,
                    &[[Cell::Edge(near), Cell::Face(top)]],
                );
                assert!(sunk < 1.5 || !ok, "{name}");
            }
        }
    }
}
