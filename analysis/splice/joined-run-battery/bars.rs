//! The bar family: a triangular bar whose ridge starts in band of a wedge's
//! top, beside the wedge's corner, and runs over its sides to where the
//! ridge's line crosses the top's plane or past them. Each operation is held
//! to the volume that clipping the two convex bodies by half-spaces gives.
use super::*;
use crate::test_support_fixtures as fixtures;
use geom_core::{Tol, Vec3};

type V = Vec3<f64>;

/// A fixed sequence of numbers.
struct Draw(u64);
impl Draw {
    fn between(&mut self, a: f64, b: f64) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        a + (b - a) * ((x >> 11) as f64 / (1u64 << 53) as f64)
    }
    fn high(&mut self) -> f64 {
        [0.5, -0.5][(self.between(0.0, 2.0) as usize).min(1)]
    }
}

/// The volume of the set `n·x <= c` over the planes `(n, c)`.
fn hull_volume(planes: &[(V, f64)]) -> f64 {
    let mut volume = 0.0;
    for (i, &(n, c)) in planes.iter().enumerate() {
        let aside = if n.x.abs() < 0.9 {
            Vec3::new(1.0, 0.0, 0.0)
        } else {
            Vec3::new(0.0, 1.0, 0.0)
        };
        let u = n.cross(aside).normalize();
        let v = n.cross(u);
        let o = n * c;
        let mut face = vec![
            o + u * 9. + v * 9.,
            o - u * 9. + v * 9.,
            o - u * 9. - v * 9.,
            o + u * 9. - v * 9.,
        ];
        for (_, &(m, e)) in planes.iter().enumerate().filter(|&(j, _)| j != i) {
            let in_by = |q: V| e - m.dot(q);
            let mut kept = vec![];
            for k in 0..face.len() {
                let (q, r) = (face[k], face[(k + 1) % face.len()]);
                let (a, b) = (in_by(q), in_by(r));
                if a >= 0.0 {
                    kept.push(q);
                }
                if (a > 0.0 && b < 0.0) || (a < 0.0 && b > 0.0) {
                    kept.push(q + (r - q) * (a / (a - b)));
                }
            }
            face = kept;
        }
        let mut twice = Vec3::new(0.0, 0.0, 0.0);
        for k in 1..face.len().max(1) - usize::from(!face.is_empty()) {
            twice = twice + (face[k] - face[0]).cross(face[k + 1] - face[0]);
        }
        volume += twice.dot(n).abs() / 2.0 * c / 3.0;
    }
    volume
}

/// The plane through three points with `inside` behind it.
fn wall(q: [V; 3], inside: V) -> (V, f64) {
    let n = (q[1] - q[0]).cross(q[2] - q[0]).normalize();
    let c = n.dot(q[0]);
    if n.dot(inside) > c { (-n, -c) } else { (n, c) }
}

/// `BARS_SEED` draws the poses, `BARS_NEAR` is how far the ridge may pass the
/// corner, in zero bands, and `BARS_CUBIC` states the bar's long edges as
/// cubics.
#[test]
fn bars() {
    let var = |name: &str, or: f64| std::env::var(name).map_or(or, |s| s.parse::<f64>().unwrap());
    let near = var("BARS_NEAR", 60.0);
    let mut draw = Draw(var("BARS_SEED", 3.0) as u64);
    let cubic = std::env::var("BARS_CUBIC").is_ok();
    let poses: Vec<[f64; 9]> = (0..1250)
        .map(|_| {
            [
                draw.between(-3.1, 3.1),
                draw.between(30., 260.),
                draw.between(0.1, 1.4),
                draw.between(-near, near),
                draw.high(),
                draw.between(-3.1, 3.1),
                draw.between(0.4, 2.5),
                draw.between(0.3, 2.8),
                draw.between(-3.1, 3.1),
            ]
        })
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
                    && let Some(&pose) = poses.get(i)
                {
                    one(i, pose, cubic);
                }
            });
        }
    });
}

/// One bar and wedge, all four operations. The ridge heads `heading`, its
/// line crosses the top's plane `root` zero bands along, and it passes the
/// corner `passes` of that along, `off` to the right.
fn one(i: usize, [heading, root, passes, off, high, sec, wid, w, a]: [f64; 9], cubic: bool) {
    let tol = Tol::witness();
    let zero = Band::linear(tol).unwrap().zero();
    let at = |turn: f64, r: f64| (r * turn.cos(), r * turn.sin());
    let ahead = Vec3::new(heading.cos(), heading.sin(), 0.0);
    let left = Vec3::new(-heading.sin(), heading.cos(), 0.0);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let e = (ahead - up * (high / root)).normalize();
    let aside = e.cross(left);
    let start = ahead * (-passes * root * zero) - left * (off * zero) + up * (0.5 + high * zero);
    let bar = [(0.0, 0.0), at(sec, 0.2), at(sec + wid, 0.2)];
    let wedge = [(0.0, 0.0), at(a, 0.6), at(a + w, 0.6)];
    let on_bar = |(u, v): (f64, f64), t: f64| start + left * u + aside * v + e * t;
    let on_wedge = |(x, y): (f64, f64), z: f64| Vec3::new(x, y, z);

    let mut body = Body::<f64>::new();
    let place = |u, v, t| Point3::origin() + on_bar((u, v), t);
    let faces = fixtures::FaceGeometry::Certified;
    fixtures::prism_ops(&mut body, &bar, (0.0, 0.31), place, faces, tol);
    fixtures::describe_as_intersections(&mut body, tol);
    if cubic {
        super::planar_lane_rows::state_as_cubics(&mut body, e);
    }
    let other = fixtures::prism_z::<f64>(&wedge, -0.5, 0.5, tol).body;
    let finish = |b| crate::finish(crate::Built::of(b), tol).unwrap();
    let (x, y) = (finish(body), finish(other));

    let middle = |c: [(f64, f64); 3]| {
        let of = |f: fn(&(f64, f64)) -> f64| c.iter().map(f).sum::<f64>() / 3.0;
        (of(|p| p.0), of(|p| p.1))
    };
    let mut ours: Vec<_> = (0..3)
        .map(|k| {
            let (p, q) = (bar[k], bar[(k + 1) % 3]);
            let of = [on_bar(p, 0.0), on_bar(q, 0.0), on_bar(p, 0.31)];
            wall(of, on_bar(middle(bar), 0.15))
        })
        .collect();
    ours.extend([(-e, -e.dot(start)), (e, e.dot(start) + 0.31)]);
    let mut theirs: Vec<_> = (0..3)
        .map(|k| {
            let (p, q) = (wedge[k], wedge[(k + 1) % 3]);
            let of = [on_wedge(p, -0.5), on_wedge(q, -0.5), on_wedge(p, 0.5)];
            wall(of, on_wedge(middle(wedge), 0.0))
        })
        .collect();
    theirs.extend([(up, 0.5), (-up, 0.5)]);
    let (vx, vy) = (hull_volume(&ours), hull_volume(&theirs));
    ours.extend(theirs);
    let common = hull_volume(&ours);

    for (op, got, owed) in [
        ("A+B", crate::union(&x, &y, tol), vx + vy - common),
        ("A-B", crate::subtract(&x, &y, tol), vx - common),
        ("B-A", crate::subtract(&y, &x, tol), vy - common),
        ("A.B", crate::intersect(&x, &y, tol), common),
    ] {
        let said = match got {
            Ok(got) => {
                let v = got.body().map_or(0.0, |got| {
                    let to = crate::test_support::resolution(1e-6);
                    let read = crate::mass_properties(&got.body, tol, to).unwrap();
                    read.met().unwrap().volume
                });
                if (v - owed).abs() < 1e-5 {
                    "right".to_owned()
                } else {
                    format!("WRONG {v}, owed {owed}")
                }
            }
            Err(e) => format!(
                "refused {}",
                format!("{e:?}").chars().take(400).collect::<String>()
            ),
        };
        println!(
            "BAT bar{i} {root:.1} {:.1} {off:.1} {high} {op}: {said}",
            passes * root
        );
    }
}
