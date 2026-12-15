//! Reviewer probes for the chord's lens (PR 9312). Prints one line per
//! (body, δ); compared between trees by the reviewer.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use geom_core::{Point2, Point3, RigidMotion, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};

type Body = topo::AtRestBody<f64>;

fn plate(loops: Vec<ProfileLoop<f64>>) -> Result<Body, String> {
    let vp = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .map_err(|e| format!("validate {e:?}"))?;
    let extrusion = sweep::Extrusion::Distance {
        depth: 0.1,
        side: sweep::ExtrudeSide::Along,
    };
    Ok(sweep::extrude(&vp, extrusion, Tol::witness())
        .map_err(|e| format!("extrude {e:?}"))?
        .body)
}
fn disc() -> ProfileLoop<f64> {
    bulge_loop(vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)])
}
fn hole(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![(Point2::new(cx + r, cy), -1.0), (Point2::new(cx - r, cy), -1.0)])
}
fn polar(r: f64, deg: f64) -> (f64, f64) {
    let a = deg.to_radians();
    (r * a.cos(), r * a.sin())
}
/// A clockwise polygon (a hole).
fn poly_hole(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(pts.iter().rev().map(|&(x, y)| Point2::new(x, y)))
}
fn square_hole(c: (f64, f64), h: f64) -> ProfileLoop<f64> {
    poly_hole(&[(c.0 - h, c.1 - h), (c.0 + h, c.1 - h), (c.0 + h, c.1 + h), (c.0 - h, c.1 + h)])
}

fn variant(e: &mesh::TessellateError) -> String {
    let s = format!("{e:?}");
    s.split(|c: char| c == ' ' || c == '{' || c == '(').next().unwrap().to_string()
}

/// One line for `body` at `delta`: OK (with counts), WRONG (why), or ERR.
fn read(family: &str, name: &str, body: &Body, delta: f64, centres: &[(f64, f64)], volume: bool) {
    let line = match mesh::tessellate(body, delta, Tol::witness()) {
        Err(e) => format!("ERR {}", variant(&e)),
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            let mut bad = Vec::new();
            if let Err(e) = mesh::validate::check_mesh(&m) {
                bad.push(format!("check_mesh {e:?}").chars().take(60).collect::<String>());
            }
            for &(cx, cy) in centres {
                let covering = m
                    .patches
                    .iter()
                    .flat_map(|p| &p.triangles)
                    .filter(|t| {
                        let [a, b, c] = t.map(|i| m.positions[i as usize]);
                        if (a.z - b.z).abs() > 1e-12 || (a.z - c.z).abs() > 1e-12 {
                            return false;
                        }
                        let side = |p: Point3<f64>, q: Point3<f64>| {
                            (q.x - p.x) * (cy - p.y) - (q.y - p.y) * (cx - p.x)
                        };
                        let s = [side(a, b), side(b, c), side(c, a)];
                        s.iter().all(|&x| x > 0.0) || s.iter().all(|&x| x < 0.0)
                    })
                    .count();
                if covering > 0 {
                    bad.push(format!("hole@({cx:.3},{cy:.3}) covered by {covering}"));
                }
            }
            if volume {
                let props = topo::test_support::pinned_volume(name, body, Tol::witness());
                if let Err(e) =
                    mesh::validate::check_volume(&m, props.volume, props.surface_area, delta)
                {
                    bad.push(format!("check_volume {e:?}").chars().take(60).collect::<String>());
                }
            }
            if bad.is_empty() {
                format!("OK tris={tris} pos={}", m.positions.len())
            } else {
                format!("WRONG tris={tris} {}", bad.join("; "))
            }
        }
    };
    println!("PROBE|{family}|{name}|{delta}|{line}");
}

const DELTAS: [f64; 4] = [1e9, 0.1, 0.03, 0.01];

fn plates(family: &str, name: &str, loops: Vec<ProfileLoop<f64>>, centres: &[(f64, f64)]) {
    match plate(loops) {
        Err(e) => println!("PROBE|{family}|{name}|-|NOBODY {}", e.chars().take(80).collect::<String>()),
        Ok(body) => {
            for delta in DELTAS {
                read(family, name, &body, delta, centres, false);
            }
        }
    }
}

#[test]
fn probe_a_disc_hole_scan() {
    for rh in [0.01, 0.003] {
        for az in [22.5, 12.0, 3.0, 0.5, 44.0] {
            for r in [0.90, 0.915, 0.92, 0.925, 0.93, 0.94, 0.95, 0.96, 0.97, 0.98, 0.985, 0.99, 0.995] {
                if r + rh > 0.9985 {
                    continue;
                }
                let c = polar(r, az);
                plates("A", &format!("rh{rh}-az{az}-r{r}"), vec![disc(), hole(c.0, c.1, rh)], &[c]);
            }
        }
    }
}

#[test]
fn probe_b_polygon_holes() {
    for az in [22.5, 12.0, 3.0, 44.0] {
        for r in [0.91, 0.925, 0.93, 0.95, 0.97, 0.99, 0.995] {
            let c = polar(r, az);
            plates("B-square", &format!("az{az}-r{r}"), vec![disc(), square_hole(c, 0.002)], &[c]);
        }
    }
    // A triangle with one vertex poking into the lens.
    for tip in [0.92, 0.93, 0.95, 0.98, 0.995] {
        let pts = [polar(0.85, 20.0), polar(tip, 22.5), polar(0.85, 25.0)];
        let c = polar(0.86, 22.5);
        plates("B-tri", &format!("tip{tip}"), vec![disc(), poly_hole(&pts)], &[c]);
        let pts = [polar(0.85, 8.0), polar(tip, 10.0), polar(0.85, 12.0)];
        let c = polar(0.86, 10.0);
        plates("B-tri10", &format!("tip{tip}"), vec![disc(), poly_hole(&pts)], &[c]);
    }
    // A radial slot.
    for tip in [0.93, 0.97, 0.995] {
        for az in [22.5f64, 15.0] {
            let a = az.to_radians();
            let (dx, dy) = (-a.sin() * 0.002, a.cos() * 0.002);
            let (p, q) = (polar(0.5, az), polar(tip, az));
            let pts = [(p.0 - dx, p.1 - dy), (q.0 - dx, q.1 - dy), (q.0 + dx, q.1 + dy), (p.0 + dx, p.1 + dy)];
            plates("B-slot", &format!("az{az}-tip{tip}"), vec![disc(), poly_hole(&pts)], &[polar(0.7, az)]);
        }
    }
}

#[test]
fn probe_c_many_in_one_lens() {
    let two = [polar(0.99, 22.5), polar(0.99, 12.0)];
    plates(
        "C",
        "two",
        vec![disc(), hole(two[0].0, two[0].1, 0.004), hole(two[1].0, two[1].1, 0.004)],
        &two,
    );
    for (name, r, n, step) in [("saw12", 0.99, 12usize, 3.25), ("saw24", 0.995, 24, 1.7), ("saw40-r0.998", 0.998, 40, 1.05)] {
        let cs: Vec<_> = (0..n).map(|i| polar(r, 2.0 + step * i as f64)).collect();
        let mut loops = vec![disc()];
        loops.extend(cs.iter().map(|&c| square_hole(c, 0.0008)));
        plates("C", name, loops, &cs);
    }
    // Many holes, round ones, hugging the rim all the way round.
    let cs: Vec<_> = (0..60).map(|i| polar(0.99, 6.0 * i as f64 + 1.0)).collect();
    let mut loops = vec![disc()];
    loops.extend(cs.iter().map(|&c| hole(c.0, c.1, 0.004)));
    plates("C", "round60", loops, &cs);
}

#[test]
fn probe_e_thin_rings() {
    for rin in [0.9, 0.93, 0.95, 0.97, 0.99, 0.995] {
        plates("E-conc", &format!("rin{rin}"), vec![disc(), hole(0.0, 0.0, rin)], &[]);
    }
    for (cx, rin) in [(0.08, 0.9), (0.09, 0.9), (0.095, 0.9), (0.3, 0.69), (0.5, 0.49), (0.5, 0.495)] {
        plates("E-ecc", &format!("cx{cx}-rin{rin}"), vec![disc(), hole(cx, 0.0, rin)], &[]);
    }
}

fn validated(loops: Vec<ProfileLoop<f64>>) -> profile::ValidatedProfile<f64> {
    Profile::new(SketchPlane::xy(), loops).validate(Tol::witness()).expect("validates")
}
fn turned(pts: &[(f64, f64)]) -> Body {
    let lp = ProfileLoop::polygon(pts.iter().map(|&(x, y)| Point2::new(x, y)));
    let axis = sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    sweep::revolve(&validated(vec![lp]), axis, sweep::Revolution::Full, Tol::witness())
        .expect("revolves")
        .body
}

#[test]
fn probe_f_frusta() {
    let deltas: Vec<f64> = (0..24).map(|i| 0.3 * (0.003f64 / 0.3).powf(i as f64 / 23.0)).collect();
    for h in [0.002, 0.01, 0.0231, 0.05, 0.1, 0.3] {
        let body = turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, h), (1.0, 0.5), (0.5, 0.5)]);
        for &delta in &deltas {
            read("F-frustum", &format!("h{h}"), &body, delta, &[], true);
        }
    }
    for w in [0.01, 0.05, 0.2] {
        // narrow cone bands at several widths and a steep angle
        let body = turned(&[(0.5, 0.0), (1.0 - w, 0.0), (1.0, w), (1.0, 0.5 + w), (0.5, 0.5 + w)]);
        for &delta in &deltas {
            read("F-band45", &format!("w{w}"), &body, delta, &[], true);
        }
    }
    let ring = turned(&[(0.5, 0.0), (0.95, 0.0), (0.95, 0.3), (1.0, 0.3), (1.0, 0.5), (0.5, 0.5)]);
    for &delta in &deltas {
        read("F-ring", "shoulder", &ring, delta, &[], true);
    }
    // a cone to its apex, and one cut just short of it
    for top in [0.0, 0.001, 0.02] {
        let body = if top == 0.0 {
            turned(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)])
        } else {
            turned(&[(0.0, 0.0), (1.0, 0.0), (top, 1.0 - top), (0.0, 1.0 - top)])
        };
        for &delta in &deltas {
            read("F-apex", &format!("top{top}"), &body, delta, &[], true);
        }
    }
}

fn axis() -> Vec3<f64> {
    let s = 1.0 / 3f64.sqrt();
    Vec3::new(s, s, s)
}
fn across() -> Vec3<f64> {
    Vec3::new(core::f64::consts::FRAC_1_SQRT_2, -core::f64::consts::FRAC_1_SQRT_2, 0.0)
}
fn tilted_revolve_loop(profile: ProfileLoop<f64>) -> Body {
    let frame = RigidMotion::squared(Point3::origin(), across().cross(axis()), across());
    let vp = Profile::new(SketchPlane::from_frame(frame), vec![profile])
        .validate(Tol::witness())
        .expect("the profile validates");
    let rev_axis = sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    sweep::revolve(&vp, rev_axis, sweep::Revolution::Full, Tol::witness())
        .expect("the profile revolves")
        .body
}
fn tilted_revolve(corners: &[(f64, f64)]) -> Body {
    tilted_revolve_loop(ProfileLoop::polygon(corners.iter().map(|&(x, y)| Point2::new(x, y))))
}
fn less(body: Body, x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Result<Body, String> {
    let cutter = sweep::test_support::brick::<f64>(x, y, z, Tol::witness());
    let fin = |what, b| topo::test_support::finished(what, b, Tol::witness());
    Ok(topo::boolean_op_with(
        topo::BooleanOp::Subtract,
        &fin("the body", body),
        &fin("the cutter", topo::test_support::finished("the body", cutter, Tol::witness())),
        topo::SweepStrategy::Realized,
        Tol::witness(),
    )
    .map_err(|e| format!("boolean {e:?}"))?
    .body()
    .ok_or("empty")?
    .body
    .clone())
}
fn pocketed(body: Body, c: Point3<f64>) -> Result<Body, String> {
    let h = 0.002;
    less(body, (c.x - h, c.x + h), (c.y - h, c.y + h), (c.z - h, c.z + h))
}
fn polyline(body: &Body, on: impl Fn(&Point3<f64>) -> bool) -> Vec<Point3<f64>> {
    let m = mesh::tessellate(body, 1e9, Tol::witness()).expect("the body meshes at δ 1e9");
    m.boundaries
        .iter()
        .map(|b| b.points.iter().map(|&i| m.positions[i as usize]).collect::<Vec<_>>())
        .find(|pts| pts.len() > 2 && pts.iter().all(&on))
        .expect("the rim's polyline")
}
fn height(p: Point3<f64>) -> f64 {
    (p - Point3::origin()).dot(axis())
}
fn at_radius(m: Point3<f64>, r: f64) -> Point3<f64> {
    let on_axis = Point3::origin() + axis() * height(m);
    let out = m - on_axis;
    on_axis + out * (r / out.norm())
}
fn reads(family: &str, name: &str, body: Result<Body, String>) {
    match body {
        Err(e) => println!("PROBE|{family}|{name}|-|NOBODY {}", e.chars().take(80).collect::<String>()),
        Ok(body) => {
            for delta in [1e9, 1.0, 0.1, 0.03, 0.01] {
                read(family, name, &body, delta, &[], true);
            }
        }
    }
}

#[test]
fn probe_g_oblique_cylinder() {
    let z0 = 1.5 / 3f64.sqrt();
    let cylinder = tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.5, 3.0), (0.0, 3.0)]);
    let cut = less(cylinder, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0)).expect("cut");
    let rim = polyline(&cut, |p| p.z == z0);
    println!("PROBE|G|rim-points|1e9|{}", rim.len());
    let centre = Point3::origin() + axis() * (z0 / axis().z);
    for (j, w) in rim.windows(2).enumerate() {
        let m = w[0] + (w[1] - w[0]) * 0.5;
        // On the wall: under (or over) the chord's middle, at fractions of
        // its axial offset from the rim, and just under the rim.
        let wall = at_radius(m, 0.5);
        let depth = (z0 - wall.z) / axis().z;
        println!("PROBE|G|chord{j}-axial-depth|1e9|{depth:.5}");
        for f in [0.5, 1.5, 4.0] {
            if depth > 0.012 {
                reads("G-wall", &format!("chord{j}-f{f}"), pocketed(cut.clone(), wall + axis() * ((1.0 - f) * depth)));
            }
        }
        // just under the rim at this azimuth, whichever way the lens runs
        let on_rim = wall + axis() * depth;
        reads("G-wall-under-rim", &format!("chord{j}-0.006"), pocketed(cut.clone(), on_rim - axis() * 0.006));
        reads("G-wall-under-rim", &format!("chord{j}-0.02"), pocketed(cut.clone(), on_rim - axis() * 0.02));
        // On the cap: between the chord's middle and the ellipse.
        let s = 0.5 / (m - (Point3::origin() + axis() * height(m))).norm();
        let e = centre + (m - centre) * s;
        for f in [0.25f64, 0.5, 0.8] {
            if (e - m).norm() * f.min(1.0 - f) > 0.004 {
                reads("G-cap", &format!("chord{j}-f{f}"), pocketed(cut.clone(), m + (e - m) * f));
            }
        }
    }
}

#[test]
fn probe_h_cone_pockets() {
    let cone = tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.0, 1.5)]);
    let rim = polyline(&cone, |p| height(*p).abs() < 1e-9);
    let apex = Point3::origin() + axis() * 1.5;
    let slant = (0.5f64 * 0.5 + 1.5 * 1.5).sqrt();
    for frac in [0.5, 0.2, 0.05] {
        let on_rim = at_radius(rim[0] + (rim[1] - rim[0]) * frac, 0.5);
        for t in [0.004, 0.008, 0.012, 0.02, 0.04, 0.1] {
            reads("H-cone", &format!("frac{frac}-t{t}"), pocketed(cone.clone(), on_rim + (apex - on_rim) * (t / slant)));
        }
    }
}

#[test]
fn probe_i_sphere_neighbour() {
    let z0 = 0.3;
    let ball = tilted_revolve_loop(bulge_loop(vec![(Point2::new(0.0, 1.0), 0.0), (Point2::new(0.0, -1.0), 1.0)]));
    let cut = less(ball, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0)).expect("cut");
    let rim = polyline(&cut, |p| (p.z - z0).abs() < 1e-9);
    println!("PROBE|I|rim-points|1e9|{}", rim.len());
    let c = Point3::new(0.0, 0.0, z0);
    let rr = (1.0f64 - z0 * z0).sqrt();
    let mut by_len: Vec<_> = rim.windows(2).map(|w| ((w[1] - w[0]).norm(), w[0] + (w[1] - w[0]) * 0.5)).collect();
    by_len.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (k, &(len, m)) in by_len.iter().take(3).enumerate() {
        let e = c + (m - c) * (rr / (m - c).norm());
        println!("PROBE|I|chord{k}|1e9|len {len:.4} sag {:.4}", (e - m).norm());
        for f in [0.3, 0.5, 0.75] {
            reads("I-cap", &format!("chord{k}-f{f}"), pocketed(cut.clone(), m + (e - m) * f));
        }
    }
}

#[test]
fn probe_j_determinism() {
    let c = polar(0.97, 22.5);
    let two = [polar(0.99, 22.5), polar(0.99, 12.0)];
    let bodies = [
        plate(vec![disc(), hole(c.0, c.1, 0.01)]).unwrap(),
        plate(vec![disc(), hole(two[0].0, two[0].1, 0.004), hole(two[1].0, two[1].1, 0.004)]).unwrap(),
        turned(&[(0.5, 0.0), (0.95, 0.0), (1.0, 0.01), (1.0, 0.5), (0.5, 0.5)]),
    ];
    for (k, body) in bodies.iter().enumerate() {
        for delta in [1e9, 0.0728] {
            let at = |threads: usize| {
                rayon::ThreadPoolBuilder::new().num_threads(threads).build().unwrap().install(|| {
                    mesh::tessellate(body, delta, Tol::witness()).map(|m| {
                        (
                            m.positions.iter().flat_map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect::<Vec<_>>(),
                            m.patches.iter().map(|p| p.triangles.clone()).collect::<Vec<_>>(),
                        )
                    })
                })
            };
            let (a, b, c4) = (at(1), at(1), at(4));
            let same = match (&a, &b, &c4) {
                (Ok(a), Ok(b), Ok(c)) => a == b && a == c,
                (Err(_), Err(_), Err(_)) => true,
                _ => false,
            };
            println!("PROBE|J|body{k}|{delta}|same-bits-1-1-4-threads {same} ok {}", a.is_ok());
            assert!(same);
        }
    }
}

#[test]
fn probe_l_cost() {
    let square = |s: f64| {
        ProfileLoop::polygon([
            Point2::new(-s, -s),
            Point2::new(s, -s),
            Point2::new(s, s),
            Point2::new(-s, s),
        ])
    };
    for n in [10usize, 20] {
        let mut loops = vec![square(n as f64)];
        for i in 0..n {
            for j in 0..n {
                loops.push(hole(-(n as f64) + 1.0 + 2.0 * i as f64, -(n as f64) + 1.0 + 2.0 * j as f64, 0.5));
            }
        }
        let body = plate(loops).unwrap();
        for delta in [1e9, 0.01, 0.001] {
            let mut best = f64::MAX;
            let mut tris = 0;
            for _ in 0..3 {
                let t = std::time::Instant::now();
                let m = mesh::tessellate(&body, delta, Tol::witness()).expect("meshes");
                best = best.min(t.elapsed().as_secs_f64());
                tris = m.patches.iter().map(|p| p.triangles.len()).sum();
            }
            println!("PROBE|L|plate-{}-holes|{delta}|best-of-3 {best:.4}s tris={tris}", n * n);
        }
    }
    // a long cylinder with many rims: a stack of collars
    let mut pts = vec![(0.3, 0.0)];
    let k = 60;
    for i in 0..k {
        let y = i as f64 * 0.2;
        let r = if i % 2 == 0 { 1.0 } else { 0.9 };
        pts.push((r, y));
        pts.push((r, y + 0.2));
    }
    pts.push((0.3, k as f64 * 0.2));
    let body = turned(&pts);
    for delta in [1e9, 0.01, 0.001] {
        let mut best = f64::MAX;
        let mut tris = 0;
        for _ in 0..3 {
            let t = std::time::Instant::now();
            let m = mesh::tessellate(&body, delta, Tol::witness()).expect("meshes");
            best = best.min(t.elapsed().as_secs_f64());
            tris = m.patches.iter().map(|p| p.triangles.len()).sum();
        }
        println!("PROBE|L|collars-{k}|{delta}|best-of-3 {best:.4}s tris={tris}");
    }
}

// ---------------------------------------------------------------- batch 2

#[test]
fn probe_m_on_the_chord() {
    let on = 22.5f64.to_radians().cos();
    for (k, tip) in [on - 1e-9, on - 1e-12, on, on + 1e-12, on + 1e-9, on + 1e-6].into_iter().enumerate() {
        let pts = [polar(0.85, 20.0), polar(tip, 22.5), polar(0.85, 25.0)];
        plates("M-tip-on-chord", &format!("k{k}"), vec![disc(), poly_hole(&pts)], &[polar(0.86, 22.5)]);
        // off the middle of the chord: the point of the chord at azimuth 10°
        let r10 = on / (12.5f64.to_radians().cos());
        let tip10 = r10 + (tip - on);
        let pts = [polar(0.85, 8.0), polar(tip10, 10.0), polar(0.85, 12.0)];
        plates("M-tip-on-chord10", &format!("k{k}"), vec![disc(), poly_hole(&pts)], &[polar(0.86, 10.0)]);
    }
}

#[test]
fn probe_n_slanted_coins() {
    let cylinder = || tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.5, 3.0), (0.0, 3.0)]);
    let z0 = 1.5 / 3f64.sqrt();
    for t in [0.3, 0.1, 0.03, 0.01, 0.004] {
        let body = less(cylinder(), (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0))
            .and_then(|b| less(b, (-5.0, 5.0), (-5.0, 5.0), (-5.0, z0 - t)));
        reads("N-coin", &format!("t{t}"), body);
    }
    for gap in [0.3, 0.05, 0.01, 0.002] {
        let z = (0.5 * 2f64.sqrt() + gap) / 3f64.sqrt();
        reads("N-near-touch", &format!("gap{gap}"), less(cylinder(), (-5.0, 5.0), (-5.0, 5.0), (z, 5.0)));
    }
    // the same on a cone: oblique cuts of a cone, one near its rim
    let cone = || tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.0, 1.5)]);
    for z in [0.3, 0.45, 0.6] {
        reads("N-cone-oblique", &format!("z{z}"), less(cone(), (-5.0, 5.0), (-5.0, 5.0), (z, 5.0)));
        let body = less(cone(), (-5.0, 5.0), (-5.0, 5.0), (z, 5.0))
            .and_then(|b| less(b, (-5.0, 5.0), (-5.0, 5.0), (-5.0, z - 0.02)));
        reads("N-cone-coin", &format!("z{z}"), body);
    }
}

#[test]
fn probe_o_torus_neighbour() {
    // a rounded puck about y: top plane y = 0.4, its rim a circle of
    // radius 0.9 shared with a torus face
    let lp = bulge_loop(vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(0.9, 0.0), (core::f64::consts::FRAC_PI_8).tan()),
        (Point2::new(1.0, 0.1), 0.0),
        (Point2::new(1.0, 0.3), (core::f64::consts::FRAC_PI_8).tan()),
        (Point2::new(0.9, 0.4), 0.0),
        (Point2::new(0.0, 0.4), 0.0),
    ]);
    let axis = sweep::RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let puck = match Profile::new(SketchPlane::xy(), vec![lp]).validate(Tol::witness()) {
        Err(e) => {
            println!("PROBE|O|puck|-|NOBODY validate {e:?}");
            return;
        }
        Ok(vp) => match sweep::revolve(&vp, axis, sweep::Revolution::Full, Tol::witness()) {
            Err(e) => {
                println!("PROBE|O|puck|-|NOBODY revolve {e:?}");
                return;
            }
            Ok(r) => r.body,
        },
    };
    reads("O-puck", "plain", Ok(puck.clone()));
    let rim = polyline(&puck, |p| (p.y - 0.4).abs() < 1e-9 && ((p.x * p.x + p.z * p.z).sqrt() - 0.9).abs() < 1e-6);
    println!("PROBE|O|rim-points|1e9|{}", rim.len());
    let c = Point3::new(0.0, 0.4, 0.0);
    for (k, w) in rim.windows(2).enumerate().take(3) {
        let m = w[0] + (w[1] - w[0]) * 0.5;
        let e = c + (m - c) * (0.9 / (m - c).norm());
        for f in [0.3f64, 0.6] {
            if (e - m).norm() * f.min(1.0 - f) > 0.004 {
                reads("O-puck-top", &format!("chord{k}-f{f}"), pocketed(puck.clone(), m + (e - m) * f));
            }
        }
    }
}

#[test]
fn probe_p_sphere_face_pockets() {
    let z0 = 0.3;
    let ball = tilted_revolve_loop(bulge_loop(vec![(Point2::new(0.0, 1.0), 0.0), (Point2::new(0.0, -1.0), 1.0)]));
    let cut = less(ball, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0)).expect("cut");
    let rim = polyline(&cut, |p| (p.z - z0).abs() < 1e-9);
    let (e1, e2) = (across(), axis().cross(across()));
    let chart = |p: Point3<f64>| {
        let v = p - Point3::origin();
        (v.dot(e2).atan2(v.dot(e1)), height(p).asin())
    };
    let at = |u: f64, v: f64| Point3::origin() + (e1 * u.cos() + e2 * u.sin()) * v.cos() + axis() * v.sin();
    for (j, w) in rim.windows(2).enumerate() {
        let ((ua, va), (ub, vb)) = (chart(w[0]), chart(w[1]));
        let ub = ua + (ub - ua + core::f64::consts::PI).rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI;
        let (u, v) = (0.5 * (ua + ub), 0.5 * (va + vb));
        if at(u, v).z >= z0 - 0.01 {
            continue;
        }
        let (mut lo, mut hi) = (v, 1.5 * v.signum());
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            if at(u, m).z < z0 { lo = m } else { hi = m }
        }
        for f in [0.25, 0.5, 0.75, -0.5, -2.0] {
            reads("P-sphere", &format!("chord{j}-f{f}"), pocketed(cut.clone(), at(u, v + f * (lo - v))));
        }
    }
}

#[test]
fn probe_q_tee() {
    let big = turned(&[(0.0, -2.0), (1.0, -2.0), (1.0, 2.0), (0.0, 2.0)]);
    let small = tilted_revolve(&[(0.0, -4.0), (0.4, -4.0), (0.4, 4.0), (0.0, 4.0)]);
    let fin = |what, b| topo::test_support::finished(what, b, Tol::witness());
    let tee = match topo::subtract(&fin("big", big), &fin("small", small), Tol::witness()) {
        Err(e) => {
            println!("PROBE|Q|tee|-|NOBODY {}", format!("{e:?}").chars().take(100).collect::<String>());
            return;
        }
        Ok(r) => r.body().expect("a body").body.clone(),
    };
    reads("Q-tee", "plain", Ok(tee.clone()));
    let off_axis = |p: Point3<f64>| {
        let v = p - Point3::origin();
        (v - axis() * v.dot(axis())).norm()
    };
    let m = match mesh::tessellate(&tee, 1e9, Tol::witness()) {
        Ok(m) => m,
        Err(_) => return,
    };
    let mut n = 0;
    for b in &m.boundaries {
        let pts: Vec<_> = b.points.iter().map(|&i| m.positions[i as usize]).collect();
        let on_both = |p: &Point3<f64>| ((p.x * p.x + p.z * p.z).sqrt() - 1.0).abs() < 1e-6 && (off_axis(*p) - 0.4).abs() < 1e-6;
        if pts.len() < 3 || !pts.iter().all(on_both) {
            continue;
        }
        for w in pts.windows(2) {
            let mid = w[0] + (w[1] - w[0]) * 0.5;
            let r = (mid.x * mid.x + mid.z * mid.z).sqrt();
            let wall = Point3::new(mid.x / r, mid.y, mid.z / r);
            let clear = off_axis(wall) - 0.4;
            if clear > 0.006 && n < 8 {
                n += 1;
                println!("PROBE|Q|pocket{n}-clear|1e9|{clear:.4}");
                reads("Q-tee-pocket", &format!("p{n}"), pocketed(tee.clone(), wall));
            }
        }
    }
    println!("PROBE|Q|pockets|1e9|{n}");
}

/// Pockets on an obliquely cut cylinder's wall at 1 to 3 sagittas from
/// the rim's arc, under three places of each chord: the gap between the
/// read's sagitta condition and the cull's box.
#[test]
fn probe_r_sagitta_gap() {
    let z0 = 1.5 / 3f64.sqrt();
    let cylinder = tilted_revolve(&[(0.0, 0.0), (0.5, 0.0), (0.5, 3.0), (0.0, 3.0)]);
    let cut = less(cylinder, (-5.0, 5.0), (-5.0, 5.0), (z0, 5.0)).expect("cut");
    let rim = polyline(&cut, |p| p.z == z0);
    for (j, w) in rim.windows(2).enumerate() {
        for frac in [0.5, 0.25, 0.75] {
            let m = w[0] + (w[1] - w[0]) * frac;
            let wall = at_radius(m, 0.5);
            let e = wall + axis() * ((z0 - wall.z) / axis().z);
            let mid = w[0] + (w[1] - w[0]) * 0.5;
            let wmid = at_radius(mid, 0.5);
            let sag = (wmid + axis() * ((z0 - wmid.z) / axis().z) - mid).norm();
            for k in [1.05, 1.3, 1.7, 2.2, 3.0] {
                let c = e - axis() * (k * sag).max(0.004);
                match pocketed(cut.clone(), c) {
                    Err(_) => println!("PROBE|R|chord{j}-frac{frac}-k{k}|-|NOBODY"),
                    Ok(body) => {
                        for delta in [1e9, 0.1] {
                            read("R", &format!("chord{j}-frac{frac}-k{k}"), &body, delta, &[], true);
                        }
                    }
                }
            }
        }
    }
}
