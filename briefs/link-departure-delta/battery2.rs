
/// REVIEW PROBE (never merged): a battery of own bodies, logged.
#[test]
fn rv_battery_two() {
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
    let lifts = [0.0, 0.7 * zero, -1.1 * zero, 2.0 * zero, 0.6 * esc, -0.95 * esc, 1.05 * esc, 1.5 * esc, -2.0 * esc, 10.0 * esc, -1e-5, 1e-4];
    let scales = [1e-4, 0.01, 0.1, 0.5, 1.0, 10.0, 30.0];
    let mut rng = Lcg(0x0bad_c0de_7777_0003);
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
        crate::link::rv_log("PB2", format!("{what}\t{got}"));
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
