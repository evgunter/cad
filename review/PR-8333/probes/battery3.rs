
/// REVIEW PROBE (never merged): a battery of own bodies, logged.
#[test]
fn rv_battery_three() {
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            self.0 >> 33
        }
        fn unit(&mut self) -> f64 {
            (self.next() % 2_000_001) as f64 / 1_000_000.0 - 1.0
        }
        fn pick<const N: usize>(&mut self, xs: [f64; N]) -> f64 {
            xs[(self.next() % N as u64) as usize]
        }
    }
    let (zero, esc) = (band().zero(), band().escalate());
    let lifts = [0.0, 0.3 * zero, -1.3 * zero, 0.8 * esc, 1.2 * esc, -1.7 * esc, 4.0 * esc, -8.0 * esc, 3e-7, -3e-6, 3e-4];
    let scales = [3e-4, 3e-3, 0.05, 0.2, 0.8, 5.0, 60.0];
    let mut rng = Lcg(0x7ea5_e11a_0bb5_0009);
    let mut edge = |rng: &mut Lcg| -> [f64; 3] {
        let s = rng.pick(scales);
        let v = match rng.next() % 6 {
            0 => {
                // along an axis of the seat's frame, lifted a little off it
                let k = (rng.next() % 3) as usize;
                let sign = if rng.next() % 2 == 0 { 1.0 } else { -1.0 };
                let mut v = [0.0; 3];
                v[k] = sign;
                v[(k + 1 + (rng.next() % 2) as usize) % 3] = rng.pick(lifts) / s;
                v
            }
            1 => {
                // in the wall's tangent plane (no radial part), lifted
                [rng.pick(lifts) / s, rng.unit(), rng.unit()]
            }
            _ => [rng.unit(), rng.unit(), rng.unit()],
        };
        [v[0] * s, v[1] * s, v[2] * s]
    };
    let log = |what: String, f: &(dyn Fn() -> String + std::panic::RefUnwindSafe)| {
        let got = std::panic::catch_unwind(f).unwrap_or_else(|_| "PANIC".to_string());
        crate::link::rv_log("PB3", format!("{what}\t{got}"));
    };
    for at in [Seat::Corner, Seat::Arc, Seat::Wall] {
        for i in 0..500 {
            let edges = [edge(&mut rng), edge(&mut rng), edge(&mut rng)];
            for far in [0.0, 1e3] {
                let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
                log(format!("{at:?}\t{i}\t{far}\t{edges:?}"), &move || {
                    let (body, corner, ties) = seat(c, at, edges);
                    let geo = snapshot(&body);
                    let keys = touch_keys(&geo, &ties, &[corner]).expect("keys");
                    let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
                    format!("{:?}", self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band()))
                });
            }
        }
    }
    for i in 0..300 {
        let e = [edge(&mut rng), edge(&mut rng), edge(&mut rng)].map(|[x, y, z]| Vec3::new(x, y, z));
        for far in [0.0, 1e3] {
            let c = Point3::new(0.3 + far, 0.2 - 2.0 * far, 0.5 * far);
            log(format!("Thorn\t{i}\t{far}\t{e:?}"), &move || {
                let (body, corner, ties) = thorn_and_corner(c, e);
                let geo = snapshot(&body);
                let keys = touch_keys(&geo, &ties, &[corner]).expect("keys");
                let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
                format!("{:?}", self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band()))
            });
        }
    }
    for i in 0..200 {
        let e = [edge(&mut rng), edge(&mut rng), edge(&mut rng)].map(|[x, y, z]| Vec3::new(x, y, z));
        log(format!("Crease\t{i}\t0\t{e:?}"), &move || {
            let (body, corner) = crease_corner_and(e);
            let geo = snapshot(&body);
            let ties = Ties::default();
            let keys = touch_keys(&geo, &ties, &[corner]).expect("keys");
            let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
            format!("{:?}", self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band()))
        });
    }
}

/// REVIEW PROBE (never merged): a whole ball whose lone vertex stands
/// `gap` radians from the touch, a generated corner resting on it.
#[test]
fn rv_ball_family() {
    use crate::euler::FaceSurface;
    struct Lcg(u64);
    impl Lcg {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            self.0 >> 33
        }
        fn unit(&mut self) -> f64 {
            (self.next() % 2_000_001) as f64 / 1_000_000.0 - 1.0
        }
    }
    let tol = Tol::witness();
    let mut rng = Lcg(0xba11_0000_1234_5678);
    let tilts = [0.0, 1e-9, 1e-8, 3e-8, 5.6e-8, 1e-7, 3e-7, 1e-6, 1e-5, 1e-4, 1e-3, -1e-8, -1e-7, -1e-6, -1e-4];
    for gap in [3.0f64, 1.0, 1e-2, 1e-4] {
        for i in 0..240 {
            let len = [0.003, 0.03, 0.3, 3.0][(rng.next() % 4) as usize];
            let d = tilts[(rng.next() % tilts.len() as u64) as usize];
            let mut e = |rng: &mut Lcg| -> [f64; 3] {
                if rng.next() % 3 == 0 {
                    let a = rng.unit() * 3.1;
                    [d * len, len * a.cos(), len * a.sin()]
                } else {
                    let s = [0.01, 0.1, 0.3, 1.0][(rng.next() % 4) as usize];
                    [rng.unit().abs() * s + 1e-3 * s, rng.unit() * s, rng.unit() * s]
                }
            };
            let mut edges = [e(&mut rng), e(&mut rng), e(&mut rng)];
            if i % 2 == 0 {
                let a = rng.unit() * 3.1;
                edges[0] = [d * len, len * a.cos(), len * a.sin()];
            }
            let got = std::panic::catch_unwind(move || {
                let n = Vec3::new(0.6, 0.0, 0.8);
                let t = Vec3::unit_y();
                let w = n.cross(t);
                let mut body = Body::<f64>::new();
                let seed = body.mvfs(Point3::origin() + n * gap.cos() + w * gap.sin(), true).unwrap();
                let carrier = body.add_surface(geom::Surface::Sphere {
                    frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                    radius: geom::Radius::fixture(1.0, tol),
                });
                body.set_face_surface(seed.face, FaceSurface::Shared { key: carrier, sense: true }).unwrap();
                let p = Point3::origin() + n;
                let [mut a, mut b, c] = edges.map(|[x, y, z]| n * x + t * y + w * z);
                if a.cross(b).dot(c) < 0.0 {
                    std::mem::swap(&mut a, &mut b);
                }
                let part = mapped_cube::<f64>(move |u, v, q| p + a * u + b * v + c * q, tol);
                let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
                let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
                let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
                for sh in body.solids.remove(gone).unwrap().shells {
                    body.shells[sh].solid = keep;
                    body.solids[keep].shells.push(sh);
                }
                body.solid_provenance.remove(gone);
                let corner = body.vertices.keys().find(|&v| !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-9).unwrap();
                let ties = Ties { vf: vec![(corner, seed.face)], ..Ties::default() };
                let geo = snapshot(&body);
                let keys = touch_keys(&geo, &ties, &[corner]).expect("keys");
                let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
                format!("{:?}", self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band()))
            })
            .unwrap_or_else(|_| "PANIC".to_string());
            crate::link::rv_log("PBB", format!("Ball{gap:e}\t{i}\t0\t{edges:?}\t{got}"));
        }
    }
}
