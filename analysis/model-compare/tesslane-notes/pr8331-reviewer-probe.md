REVIEWER lane, PR 8331 — the probe handed over as text, as asked (my final report is already in, two parts). Noted: the pin is withdrawn and a fix pass is on the join; I hold for your request to read its delta.

How it is used. Save the text below as a file outside the checkout and add one line before the last `}` of `crates/mesh/src/chords.rs` (inside `mod tests`): `include!("/abs/path/common.rs");`. Uncommitted. It compiles on base 23b86d3d7f and on head 45808492b7 alike (it reads `compute_chords`, `revolved`, `crate::tessellate`, `validate::check_mesh` only). Then, per tree:
`CAD_TOLERANCE_EPS=1e-12 RP_BODIES=<list> RP_DELTAS=<list> cargo nextest run --release -p mesh --lib --no-capture -E 'test(rp_mesh)'` (also `rp_counts` for per-edge chord counts; `RP_SKIP_OVER=12000` skips a cell whose busiest edge is denser, which the base needs).

The grid of the 144 cells at ε 1e-12:
RP_DELTAS=2e-1,1e-1,7e-2,5e-2,3e-2,2e-2,1e-2,5e-3,2e-3,1e-3,5e-4,2e-4
RP_BODIES=rod:1e-2:a-b,rod:1e-2:aub,rod:1e-2:b-a,rod:1e-2:a^b,rod:3e-2:a-b,rod:1e-3:a-b,rod:-0.05:a-b,tilt:1:1e-3:0:aub,beside:1e-3:aub,beside:1e-5:a-b,cone:1e-3:aub,thru:0.1:aub
On the head: 140 Ok, 4 `UnresolvedWinding` (rod:1e-2:a-b at 2e-1, 1e-1, 7e-2, 2e-2). The run takes about 9 minutes at that ε with the machine otherwise idle; launch it detached, it outlives a 600 s call under load. The ε 1e-9 grid (564 cells) is the same δ list over: tilt:1:{1e-2,1e-3,1e-4,1e-5,1e-6}:0:aub, tilt:1:1e-3:0:{a-b,a^b}, tilt:1:1e-5:0:a-b, tilt:1:1e-5:{3,8}:aub, tilt:1:1e-6:0:a^b, beside:{1e-3,1e-5,1e-7}:{aub,bua,a-b}, beside:1e-5:{b-a,a^b}, beside:1e-7:{b-a,a^b}, beside:1e-1:aub, tiny:1e-3:{aub,a-b,a^b}, rod:1e-2:{aub,a-b,b-a,a^b}, rod:1e-4:{aub,a-b}, rod:1e-6:{aub,a-b,b-a,a^b}, rod:-0.05:{aub,a-b,a^b}, cone:{1e-2,1e-3,1e-4,1e-5}:aub, cone:1e-5:{b-a,a^b}. Do not put cone:1e-6 in a list: the boolean panics there on both trees and takes the rest of the run with it.

The output line: `MESH|body|δ|Ok|verts|tris|secs|check <check_mesh>|open <directed edges without exactly one reverse>|dev/δ <worst of a 21-point sample per triangle against the body's analytic surfaces, 0 where none are given>|vol <divergence volume>`, or `MESH|body|δ|ERR <first 110 chars>`.

```rust
// Reviewer probe, both trees. include!'d at the end of chords::tests.
mod rp {
    use super::*;
    use profile::RawLoop;
    use geom_core::{Affine3, Point2, Vec3};
    use sweep::test_support::{ball_poled_y, finished};
    use topo::AtRestBody;

    pub(super) fn tol() -> geom_core::Tol {
        geom_core::Tol::witness()
    }

    fn placed(r: f64, turn: Affine3<f64>, c: Vec3<f64>) -> AtRestBody<f64> {
        let at = ball_poled_y(r, Vec3::new(0.0, 0.0, 0.0), tol());
        let at = topo::transform_rigid(&at, &geom_core::test_support::rigid(&turn, tol())).unwrap();
        let moved =
            topo::transform_rigid(&at, &geom_core::RigidMotion::translation(c).unwrap()).unwrap();
        finished("the ball", moved, tol())
    }

    fn toward(r: f64, dist: f64, dir: Vec3<f64>, spin: f64) -> AtRestBody<f64> {
        let dir = dir / dir.norm();
        let (o, z) = (geom_core::Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let across = z.cross(dir);
        let tilt = if across.norm() < 1e-12 {
            Affine3::identity()
        } else {
            Affine3::rotation_about_axis(o, across / across.norm(), z.dot(dir).acos())
        };
        placed(r, tilt * Affine3::rotation_about_axis(o, z, spin), dir * dist)
    }

    fn rod(r: f64, z0: f64, depth: f64, at: Vec3<f64>) -> AtRestBody<f64> {
        let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
        let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
        let profile = profile::Profile::new(plane, vec![lp.into()])
            .validate(tol())
            .unwrap();
        let raw = sweep::extrude(
            &profile,
            sweep::Extrusion::Distance {
                depth,
                side: sweep::ExtrudeSide::Along,
            },
            tol(),
        )
        .unwrap()
        .body
        .into_body();
        finished(
            "the rod",
            topo::transform_rigid(
                &raw,
                &geom_core::test_support::rigid(&Affine3::translation(at), tol()),
            )
            .unwrap(),
            tol(),
        )
    }

    fn op(a: &AtRestBody<f64>, b: &AtRestBody<f64>, op: &str) -> Result<Body<f64>, String> {
        let out = match op {
            "aub" => topo::union(a, b, tol()),
            "bua" => topo::union(b, a, tol()),
            "a-b" => topo::subtract(a, b, tol()),
            "b-a" => topo::subtract(b, a, tol()),
            "a^b" => topo::intersect(a, b, tol()),
            "b^a" => topo::intersect(b, a, tol()),
            _ => panic!("op {op}"),
        };
        match out {
            Ok(o) => match o.body() {
                Some(b) => Ok(b.body.clone().into_body()),
                None => Err("no body".into()),
            },
            Err(e) => Err(format!("{e:?}").chars().take(140).collect()),
        }
    }

    /// Analytic primitives of a body, for the distance sample.
    #[derive(Clone, Copy, Debug)]
    pub(super) enum Prim {
        Sphere(Vec3<f64>, f64),
        CylZ(f64, f64, f64),
        PlaneZ(f64),
    }

    pub(super) fn body(name: &str) -> (Result<Body<f64>, String>, Vec<Prim>) {
        let parts: Vec<&str> = name.split(':').collect();
        let f = |i: usize| parts[i].parse::<f64>().unwrap();
        match parts[0] {
            // tilt:R:d:spin16:op
            "tilt" => {
                let (r, d, spin) = (f(1), f(2), core::f64::consts::TAU * f(3) / 16.0);
                let s = 0.7 + d;
                let lean = Vec3::new(1.4 * (1.0 - s * s).sqrt(), 1.4 * s, 0.0);
                let unit = lean / lean.norm();
                let turn = Affine3::rotation_about_axis(geom_core::Point3::origin(), unit, spin);
                let a = placed(r, Affine3::identity(), Vec3::zero());
                let b = placed(r, turn, lean * r);
                (
                    op(&a, &b, parts[4]),
                    vec![Prim::Sphere(Vec3::zero(), r), Prim::Sphere(lean * r, r)],
                )
            }
            // tiltm:R:d:spin16:op  the tilted pair, both balls moved by one rigid motion
            "tiltm" => {
                let (r, d, spin) = (f(1), f(2), core::f64::consts::TAU * f(3) / 16.0);
                let s = 0.7 + d;
                let lean = Vec3::new(1.4 * (1.0 - s * s).sqrt(), 1.4 * s, 0.0);
                let unit = lean / lean.norm();
                let turn = Affine3::rotation_about_axis(geom_core::Point3::origin(), unit, spin);
                let axis = Vec3::new(1.0, 2.0, 3.0);
                let rig = Affine3::translation(Vec3::new(0.3, -0.2, 0.5))
                    * Affine3::rotation_about_axis(geom_core::Point3::origin(), axis / axis.norm(), 0.9);
                let mv = |b: AtRestBody<f64>| {
                    finished(
                        "moved",
                        topo::transform_rigid(&b, &geom_core::test_support::rigid(&rig, tol())).unwrap(),
                        tol(),
                    )
                };
                let a = mv(placed(r, Affine3::identity(), Vec3::zero()));
                let b = mv(placed(r, turn, lean * r));
                (op(&a, &b, parts[4]), vec![])
            }
            // thru:z0:op   a rod along z through the unit ball's centre, its section circles z0 from the y pole
            "thru" => {
                let z0 = f(1);
                let ball = placed(1.0, Affine3::identity(), Vec3::zero());
                let r = (1.0 - z0 * z0).sqrt();
                let rod = rod(r, -2.0, 4.0, Vec3::zero());
                (
                    op(&ball, &rod, parts[2]),
                    vec![
                        Prim::Sphere(Vec3::zero(), 1.0),
                        Prim::CylZ(0.0, 0.0, r),
                        Prim::PlaneZ(-2.0),
                        Prim::PlaneZ(2.0),
                    ],
                )
            }
            // beside:off:op   (r 0.01 ball on the unit ball, circle off from the pole)
            "beside" => {
                let r = 0.01f64;
                let a = (1.0 - r * r / 2.0).acos() + f(1);
                let dir = Vec3::new(0.0, a.cos(), a.sin());
                let small = toward(r, 1.0, dir, 0.0);
                let unit = placed(1.0, Affine3::identity(), Vec3::zero());
                (
                    op(&unit, &small, parts[2]),
                    vec![Prim::Sphere(Vec3::zero(), 1.0), Prim::Sphere(dir, r)],
                )
            }
            // tiny:r:op    (ball of radius r centred on the unit sphere at +z)
            "tiny" => {
                let r = f(1);
                let dir = Vec3::new(0.0, 0.0, 1.0);
                let small = toward(r, 1.0, dir, 0.0);
                let unit = placed(1.0, Affine3::identity(), Vec3::zero());
                (
                    op(&unit, &small, parts[2]),
                    vec![Prim::Sphere(Vec3::zero(), 1.0), Prim::Sphere(dir, r)],
                )
            }
            // rod:gap:op
            "rod" => {
                let gap = f(1);
                let ball = placed(0.3, Affine3::identity(), Vec3::zero());
                let y = 0.3 - gap - 0.1;
                let rod = rod(0.1, -1.0, 2.0, Vec3::new(0.0, y, 0.0));
                (
                    op(&ball, &rod, parts[2]),
                    vec![
                        Prim::Sphere(Vec3::zero(), 0.3),
                        Prim::CylZ(0.0, y, 0.1),
                        Prim::PlaneZ(-1.0),
                        Prim::PlaneZ(1.0),
                    ],
                )
            }
            // cone:d:op
            "cone" => {
                let d = f(1);
                let height = 1.2 / core::f64::consts::FRAC_PI_6.tan();
                let cone = finished(
                    "the cone",
                    revolved(profile::ProfileLoop::polygon([
                        Point2::new(0.0, 0.0),
                        Point2::new(1.2, 0.0),
                        Point2::new(0.0, height),
                    ])),
                    tol(),
                );
                let down = Vec3::new(1.2, -height, 0.0);
                let down = down / down.norm();
                let (c, s) = (0.7f64.cos(), 0.7f64.sin());
                let down = Vec3::new(down.x * c, down.y, -down.x * s);
                let centre = Vec3::new(0.0, height, 0.0) + down * (0.05 + d);
                let ball = placed(0.05, Affine3::identity(), centre);
                (op(&cone, &ball, parts[2]), vec![])
            }
            // donut:x:op   (donut major 2 minor .5 about y, a ball r .2 at (x, .13, .07))
            "donut" => {
                let x = f(1);
                let donut = finished(
                    "the donut",
                    revolved(profile::test_support::bulge_loop(vec![
                        (Point2::new(2.0, -0.5), 1.0),
                        (Point2::new(2.0, 0.5), 1.0),
                    ])),
                    tol(),
                );
                let ball = placed(0.2, Affine3::identity(), Vec3::new(x, 0.13, 0.07));
                (op(&donut, &ball, parts[2]), vec![])
            }
            _ => panic!("body {name}"),
        }
    }

    pub(super) fn env_list(key: &str, default: &str) -> Vec<String> {
        std::env::var(key)
            .unwrap_or_else(|_| default.to_string())
            .split(',')
            .map(str::to_string)
            .collect()
    }

    pub(super) fn chord_pass(b: &Body<f64>, delta: f64) -> Result<ChordPass, TessellateError> {
        let mut positions = Vec::new();
        let mut vids = HashMap::new();
        for (vk, p) in b.vertex_points() {
            #[allow(clippy::cast_possible_truncation)]
            vids.insert(vk, positions.len() as u32);
            positions.push(p);
        }
        let mut bounds = FaceBounds::new();
        let routes = crate::tessellate::Routes::witness(b);
        compute_chords(b, delta, &routes, &vids, &mut positions, &mut bounds)
    }

    fn short(e: &impl core::fmt::Debug) -> String {
        format!("{e:?}").chars().take(110).collect()
    }

    /// Per-edge chord counts, edge-arena order.
    #[test]
    fn rp_counts() {
        for name in env_list("RP_BODIES", "tilt:1:1e-3:0:aub") {
            let (b, _) = body(&name);
            let b = match b {
                Ok(b) => b,
                Err(e) => {
                    println!("BODYERR|{name}|{e}");
                    continue;
                }
            };
            for delta in env_list("RP_DELTAS", "1e-2") {
                let d: f64 = delta.parse().unwrap();
                let t = std::time::Instant::now();
                match chord_pass(&b, d) {
                    Ok(pass) => {
                        let counts: Vec<String> = b
                            .edges()
                            .map(|(ek, _)| (pass.ids[&ek].len() - 1).to_string())
                            .collect();
                        println!(
                            "EDGES|{name}|{delta}|{}|{:.3}s",
                            counts.join(" "),
                            t.elapsed().as_secs_f64()
                        );
                    }
                    Err(e) => println!("EDGES|{name}|{delta}|ERR {}", short(&e)),
                }
            }
        }
    }

    fn dev(p: geom_core::Point3<f64>, prims: &[Prim]) -> f64 {
        prims
            .iter()
            .map(|q| match *q {
                Prim::Sphere(c, r) => ((p - geom_core::Point3::origin() - c).norm() - r).abs(),
                Prim::CylZ(x, y, r) => ((p.x - x).hypot(p.y - y) - r).abs(),
                Prim::PlaneZ(z) => (p.z - z).abs(),
            })
            .fold(f64::INFINITY, f64::min)
    }

    /// The mesh through the public door, with my own checks.
    #[test]
    fn rp_mesh() {
        for name in env_list("RP_BODIES", "tilt:1:1e-3:0:aub") {
            let (b, prims) = body(&name);
            let b = match b {
                Ok(b) => b,
                Err(e) => {
                    println!("BODYERR|{name}|{e}");
                    continue;
                }
            };
            for delta in env_list("RP_DELTAS", "1e-2") {
                let d: f64 = delta.parse().unwrap();
                let over: usize = std::env::var("RP_SKIP_OVER").map_or(usize::MAX, |s| s.parse().unwrap());
                if let Ok(pass) = chord_pass(&b, d) {
                    let most = b.edges().map(|(ek, _)| pass.ids[&ek].len() - 1).max().unwrap_or(0);
                    if most > over {
                        println!("MESH|{name}|{delta}|SKIP max-edge {most}");
                        continue;
                    }
                }
                let t = std::time::Instant::now();
                let out = crate::tessellate(&b, d, tol());
                let secs = t.elapsed().as_secs_f64();
                match out {
                    Ok(m) => {
                        let check = crate::validate::check_mesh(&m);
                        // my own: every directed edge once, its reverse once
                        let mut dir: HashMap<(u32, u32), i32> = HashMap::new();
                        let (mut vol, mut worst, mut tris) = (0.0f64, 0.0f64, 0usize);
                        for patch in &m.patches {
                            for t in &patch.triangles {
                                tris += 1;
                                let [i, j, k] = [t[0], t[1], t[2]];
                                for (x, y) in [(i, j), (j, k), (k, i)] {
                                    *dir.entry((x, y)).or_default() += 1;
                                }
                                let (p, q, r) = (
                                    m.positions[i as usize],
                                    m.positions[j as usize],
                                    m.positions[k as usize],
                                );
                                let o = geom_core::Point3::origin();
                                vol += (p - o).dot((q - o).cross(r - o)) / 6.0;
                                if !prims.is_empty() {
                                    let n = 5;
                                    for a in 0..=n {
                                        for bb in 0..=(n - a) {
                                            let (wa, wb) =
                                                (f64::from(a) / f64::from(n), f64::from(bb) / f64::from(n));
                                            let s = o
                                                + (p - o) * (1.0 - wa - wb)
                                                + (q - o) * wa
                                                + (r - o) * wb;
                                            worst = worst.max(dev(s, &prims));
                                        }
                                    }
                                }
                            }
                        }
                        let open = dir
                            .iter()
                            .filter(|(k, c)| **c != 1 || dir.get(&(k.1, k.0)) != Some(&1))
                            .count();
                        println!(
                            "MESH|{name}|{delta}|Ok|verts {}|tris {tris}|{secs:.3}s|check {}|open {open}|dev/δ {:.3}|vol {vol:.9}",
                            m.positions.len(),
                            check.is_ok(),
                            worst / d
                        );
                    }
                    Err(e) => println!("MESH|{name}|{delta}|ERR {}|{secs:.3}s", short(&e)),
                }
            }
        }
    }
}
```
My build output is deleted and the checkout is clean at 45808492b7; the probe files are still in this session's scratchpad, so a read of the fix's delta needs a rebuild (about 9 minutes for `mesh` in release) and nothing else.
