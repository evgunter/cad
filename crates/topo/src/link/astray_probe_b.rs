//! Review probe b: two random corners at one point, each edge read off its
//! two faces' normals, which are off the true ones, against the same link
//! with every edge and normal true.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
use super::*;
use geom_core::Tol;

type V = Vec3<f64>;
struct Rng(u64);
impl Rng {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn s(&mut self) -> f64 {
        2.0 * self.u() - 1.0
    }
    fn unit(&mut self) -> V {
        loop {
            let v = V::new(self.s(), self.s(), self.s());
            let n = v.norm();
            if n > 0.1 && n < 1.0 {
                return v / n;
            }
        }
    }
}
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn plane(p: Point3<f64>, n: V) -> geom::Surface<f64> {
    let s = if n.x.abs() < 0.8 {
        V::unit_x()
    } else {
        V::unit_y()
    };
    geom::Surface::Plane {
        frame: geom::Frame::new(p, n, n.cross(s).normalize()),
    }
}

/// The corner over `ring`, face `k` between rays `k`, `k + 1`; every face's
/// normal turned by up to `lean`, every edge read off the two turned normals.
fn corner(
    r: &mut Rng,
    ring: &[V],
    inside: bool,
    keys: &[EdgeKey],
    lean: f64,
    exact_planes: bool,
) -> Option<Vec<FaceSector<f64, Dir<f64>>>> {
    let n = ring.len();
    let axis = ring.iter().fold(V::zero(), |s, &v| s + v.normalize());
    let normals: Vec<V> = (0..n)
        .map(|k| {
            let m = ring[k].cross(ring[(k + 1) % n]).normalize();
            (m + r.unit() * (lean * r.u())).normalize()
        })
        .collect();
    let bare: Vec<V> = (0..n)
        .map(|k| ring[k].cross(ring[(k + 1) % n]).normalize())
        .collect();
    let edge = |i: usize| {
        let (a, b) = (normals[(i + n - 1) % n], normals[i]);
        let c = a.cross(b);
        let sin = c.norm();
        let d = c.normalize().turned_toward(ring[i]) * ring[i].norm();
        (d, sin)
    };
    let mut out = vec![];
    for k in 0..n {
        let (a, b) = (k, (k + 1) % n);
        let m = if exact_planes { bare[k] } else { normals[k] };
        let (m, i, j) = if (m.dot(axis) < 0.0) == inside {
            (m, a, b)
        } else {
            (-m, b, a)
        };
        let ray = |i: usize| {
            let (d, sin) = edge(i);
            let d = Dir::row(d);
            let d = if lean > 0.0 {
                d.astray(
                    m,
                    Some(Error::Across {
                        turn: 4.0 * lean / sin,
                        lean: 2.0 * lean,
                    }),
                )
            } else {
                d
            };
            d.on_edge(EdgeWay {
                edge: keys[i],
                way: Way::Out,
            })
        };
        let bound = |i: usize| Bound {
            edge: keys[i],
            line: lean == 0.0,
            circle: false,
            bend: V::zero(),
        };
        let fan = TangentFan::Corner {
            d0: ray(i),
            d1: ray(j),
            bounds: [bound(i), bound(j)],
            spur: false,
        };
        match FaceSector::tangent(
            plane(Point3::origin(), m),
            geom_brep::FaceSense::ALONG,
            m,
            Point3::origin(),
            fan,
            band(),
        ) {
            Ok(TangentPiece::Sector(s)) => out.push(s),
            _ => return None,
        }
    }
    Some(out)
}

#[test]
fn astray_against_exact() {
    let eps = Tol::witness().eps();
    let mut r = Rng(std::env::var("SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(4242));
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    let keys: Vec<EdgeKey> = (0..8).map(|_| keys.insert(())).collect();
    let mut tally = std::collections::BTreeMap::new();
    let mut shown = 0;
    for _ in 0..120_000 {
        let lean = eps * (1e6_f64).powf(r.u()) * 0.1;
        let n = 3 + (r.u() * 2.0) as usize;
        let ring_of = |r: &mut Rng, n: usize| -> Vec<V> {
            let axis = r.unit();
            let x = axis.cross(r.unit()).normalize();
            let y = axis.cross(x);
            let open = 0.2 + 2.0 * r.u();
            (0..n)
                .map(|k| {
                    let a = 6.283185307 * (k as f64 + 0.35 * r.s()) / n as f64;
                    (axis + (x * a.cos() + y * a.sin()) * open * (0.6 + 0.8 * r.u()))
                        * (0.3 + 2.0 * r.u())
                })
                .collect()
        };
        let a = ring_of(&mut r, n);
        let mut b = ring_of(&mut r, 3);
        // One or two of b's rays put near a's rays or planes, by about the error.
        let near = lean * (10.0_f64).powf(3.0 * r.u() - 1.0);
        for i in 0..(1 + (r.u() * 2.0) as usize) {
            let k = (r.u() * n as f64) as usize;
            let (p, q) = (a[k].normalize(), a[(k + 1) % n].normalize());
            let l = b[i].norm();
            let on = match (r.u() * 3.0) as usize {
                0 => p,
                1 => (p * r.u() + q * r.u()).normalize(),
                _ => (p * r.s() + q * r.s()).normalize(),
            };
            b[i] = (on + r.unit() * near).normalize() * l;
        }
        let (ia, ib) = (r.u() < 0.6, r.u() < 0.6);
        let read = |r: &mut Rng, lean: f64, lean_b: f64, pl: bool| {
            let (Some(x), Some(y)) = (
                corner(r, &a, ia, &keys[..n], lean, pl),
                corner(r, &b, ib, &keys[n..n + 3], lean_b, pl),
            ) else {
                return None;
            };
            let link = Link::of(Point3::origin(), x.into_iter().chain(y).collect()).ok()?;
            Some(rest::one_material_tangent(&link, band()))
        };
        let Some(exact) = read(&mut r, 0.0, 0.0, true) else {
            continue;
        };
        let planes = r.u() < 0.5;
        let lb = if r.u() < 0.5 { 0.0 } else { lean };
        let Some(got) = read(&mut r, lean, lb, planes) else {
            continue;
        };
        let kind = |v: &TouchVerdict| match v {
            TouchVerdict::Rest(_) => "rest",
            TouchVerdict::Crossing => "cross",
            TouchVerdict::Unread(_) => "unread",
        };
        let pair = (kind(&exact), kind(&got));
        let key = (planes, lb > 0.0, pair);
        *tally.entry(key).or_insert(0) += 1;
        if (pair == ("rest", "cross") || pair == ("cross", "rest")) && shown < 400 {
            shown += 1;
            println!(
                "FLIP {key:?} lean {:.2}eps near {:.2}eps lb {lb:e}",
                lean / eps,
                near / eps
            );
        }
    }
    println!("eps {eps:e}: (planes exact, both astray, (exact, read)) {tally:?}");
    panic!("report");
}
