//! REVIEW PROBE 12187: a cone or a frustum with one or two slanted bites, shelled.
//! `bodies SEED COUNT` prints a line per body and wall. The reference grows
//! each convex bite by the wall, shrinks the cone, and integrates chords.
use geom_core::{Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::{Revolution, RevolveAxis, revolve};
struct Rng(u64);
impl Rng {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn u(&mut self) -> f64 {
        (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
}
type V = [f64; 3];
fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// A bite: where both `n·p ≥ c`.
struct Bite {
    root: V,
    along: V,
    dirs: [V; 2],
    ns: [(V, f64); 2],
}
fn bite(r: &mut Rng, side: f64, h: f64, r0: f64, k: u64) -> Bite {
    let norm = |v: V| {
        let l = dot(v, v).sqrt();
        [v[0] / l, v[1] / l, v[2] / l]
    };
    let cross = |a: V, b: V| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let tilt = if k % 3 == 0 { 0.0 } else { r.r(-0.4, 0.4) };
    // the root runs near z (k even) or near y (k odd: a bite down past the axis)
    let along = if k % 2 == 0 {
        norm([tilt * 0.5, tilt, 1.0])
    } else {
        norm([tilt * 0.4, 1.0, tilt])
    };
    let root = [
        side * r.r(-0.1, 0.4) * r0,
        r.r(0.2, 0.7) * h,
        r.r(-0.3, 0.3) * r0,
    ];
    let e1 = norm(cross(
        along,
        if k % 2 == 0 {
            [0.0, 1.0, 0.0]
        } else {
            [0.0, 0.0, 1.0]
        },
    ));
    let e2 = cross(along, e1);
    let out = if side * e1[0] > 0.0 {
        0.0f64
    } else {
        std::f64::consts::PI
    };
    let half = r.r(0.4, 1.3);
    let mid = out + r.r(-0.4, 0.4);
    let d = |a: f64| -> V { std::array::from_fn(|i| e1[i] * a.cos() + e2[i] * a.sin()) };
    let dirs = [d(mid - half), d(mid + half)];
    let nn = [
        d(mid - half + std::f64::consts::FRAC_PI_2),
        d(mid + half - std::f64::consts::FRAC_PI_2),
    ];
    Bite {
        root,
        along,
        dirs,
        ns: [(nn[0], dot(nn[0], root)), (nn[1], dot(nn[1], root))],
    }
}
/// Volume of (cone moved by t) less grown bites, and the bites' own overlap in it.
fn deep(r0: f64, r1: f64, h: f64, bites: &[Bite], t: f64, ny: usize, nx: usize) -> (f64, f64) {
    let k = (r0 - r1) / h;
    let top = if r1 > 0.0 {
        h - t
    } else {
        ((r0 - t * k.hypot(1.0)) / k).min(h)
    };
    let (mut vol, mut lap) = (0.0, 0.0);
    let dy = (top - t) / ny as f64;
    if dy <= 0.0 {
        return (0.0, 0.0);
    }
    for iy in 0..ny {
        let y = t + (iy as f64 + 0.5) * dy;
        let rad = r0 - k * y - t * k.hypot(1.0);
        if rad <= 0.0 {
            continue;
        }
        for ix in 0..nx {
            // x = rad sin a, so the chord's square root is smooth
            let da = std::f64::consts::PI / nx as f64;
            let a = -std::f64::consts::FRAC_PI_2 + (ix as f64 + 0.5) * da;
            let (x, z) = (rad * a.sin(), rad * a.cos());
            let dx = rad * a.cos() * da;
            let cut: Vec<(f64, f64)> = bites
                .iter()
                .map(|b| {
                    let (mut lo, mut hi) = (-z, z);
                    for (n, c) in b.ns {
                        let rest = c - t - n[0] * x - n[1] * y;
                        if n[2].abs() < 1e-14 {
                            if rest > 0.0 {
                                hi = lo;
                            }
                        } else if n[2] > 0.0 {
                            lo = lo.max(rest / n[2]);
                        } else {
                            hi = hi.min(rest / n[2]);
                        }
                    }
                    (lo, hi.max(lo))
                })
                .collect();
            let mut len = 2.0 * z - cut.iter().map(|c| c.1 - c.0).sum::<f64>();
            if let [p, q] = cut[..] {
                let l = (p.1.min(q.1) - p.0.max(q.0)).max(0.0);
                len += l;
                lap += l * dx * dy;
            }
            vol += len * dx * dy;
        }
    }
    (vol, lap)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (seed, count): (u64, u64) = (a[1].parse().unwrap(), a[2].parse().unwrap());
    let vols = a.get(3).is_none_or(|v| v != "novol");
    let tol = Tol::witness();
    std::panic::set_hook(Box::new(|_| {}));
    let mut spent = std::time::Duration::ZERO;
    for i in 0..count {
        if a.get(5)
            .is_some_and(|l| !l.split(',').any(|j| j == i.to_string()))
        {
            continue;
        }
        let mut r = Rng(seed.wrapping_mul(1_000_003).wrapping_add(i));
        let (r0, h) = (r.r(0.15, 1.2), r.r(0.8, 1.5));
        let r1 = if r.n() % 3 == 0 {
            r0 * r.r(0.2, 0.7)
        } else {
            0.0
        };
        let n = 1 + (r.n() % 3).min(1);
        let bites: Vec<Bite> = (0..n)
            .map(|j| {
                let k = r.n();
                bite(&mut r, if j == 0 { 1.0 } else { -1.0 }, h, r0, k)
            })
            .collect();
        let made = std::panic::catch_unwind(|| {
            let mut m = vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(r0, 0.0), 0.0)];
            if r1 > 0.0 {
                m.push((Point2::new(r1, h), 0.0));
            }
            m.push((Point2::new(0.0, h), 0.0));
            let p = Profile::new(SketchPlane::xy(), vec![bulge_loop(m)])
                .validate(tol)
                .unwrap();
            let c = revolve(
                &p,
                RevolveAxis {
                    origin: Point2::new(0.0, 0.0),
                    dir: Vec2::new(0.0, 1.0),
                },
                Revolution::Full,
                tol,
            )
            .unwrap()
            .body
            .into_body();
            let mut body = sweep::test_support::finished("cone", c, tol);
            for b in &bites {
                let v = |a: V| Vec3::new(a[0], a[1], a[2]);
                let o = Point3::new(b.root[0], b.root[1], b.root[2]) - v(b.along) * 6.0;
                let (u, w) = (v(b.dirs[0]), v(b.dirs[1]));
                let plane = sweep::test_support::sketch_from_axes(o, u, w, tol);
                let c = u.dot(w);
                let s = (1.0 - c * c).sqrt();
                let prism = sweep::test_support::prism_on(
                    plane,
                    vec![
                        (Point2::new(0.0, 0.0), 0.0),
                        (Point2::new(9.0, 0.0), 0.0),
                        (Point2::new(9.0 * c, 9.0 * s), 0.0),
                    ],
                    12.0,
                    tol,
                );
                let tool = sweep::test_support::finished("tool", prism, tol);
                match topo::subtract(&body, &tool, tol) {
                    Ok(topo::BooleanResult::Body(b)) => body = b.body,
                    _ => panic!("no body"),
                }
            }
            body
        });
        let Ok(body) = made else {
            println!("{i} unmade");
            continue;
        };
        let grid: usize = a.get(4).map_or(600, |v| v.parse().unwrap());
        let (whole, lap0) = if vols {
            deep(r0, r1, h, &bites, 0.0, grid, grid)
        } else {
            (0.0, 0.0)
        };
        for f in [0.002, 0.01, 0.03, 0.06, 0.1, 0.15] {
            let t = f * r0;
            let s = std::time::Instant::now();
            let got = std::panic::catch_unwind(|| {
                topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE)
            });
            spent += s.elapsed();
            let word = match &got {
                Err(_) => "PANIC".into(),
                Ok(Ok(_)) => "built".to_string(),
                Ok(Err(topo::ShellError::OffsetsCross { .. })) => "OffsetsCross".into(),
                Ok(Err(topo::ShellError::Escalated { source })) => {
                    format!("Escalated {:?}", source.predicate)
                }
                Ok(Err(topo::ShellError::Face { error, .. })) => {
                    let s = format!("{error:?}");
                    format!(
                        "Face {}",
                        s.chars()
                            .take_while(|c| c.is_alphanumeric())
                            .collect::<String>()
                    )
                }
                Ok(Err(e)) => {
                    let s = format!("{e:?}");
                    s.chars().take_while(|c| c.is_alphanumeric()).collect()
                }
            };
            let mut more = String::new();
            if vols && (word == "built" || word == "OffsetsCross" || word.starts_with("Esc")) {
                let (v, lap) = deep(r0, r1, h, &bites, t, grid, grid);
                let want = whole - v;
                if let Ok(Ok(s)) = &got {
                    let m = topo::test_support::pinned_volume("hollow", &s.body, tol);
                    more = format!(
                        " vol {:.8} want {want:.8} rel {:.1e} lap {lap:.2e} was {lap0:.2e}{}",
                        m.volume,
                        (m.volume - want) / want,
                        if (m.volume - want).abs() > 2e-4 * whole || (lap > 1e-7 && lap0 == 0.0) {
                            " WRONG?"
                        } else {
                            ""
                        }
                    );
                } else {
                    more = format!(" lap {lap:.2e}");
                }
            }
            println!("{i} {f} {word}{more}");
        }
    }
    eprintln!("shell time {spent:?}");
}
