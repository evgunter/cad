//! Probe: a link read with edges known within an error against the exact materials.
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::unwrap_used,
    clippy::print_stdout,
    clippy::many_single_char_names,
    clippy::type_complexity
)]
use super::*;
use geom_core::Tol;
use test_utils::fuzz::{self, Rng};
type V = Vec3<f64>;
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn unit(r: &mut Rng) -> V {
    loop {
        let w = V::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
        let n = w.norm();
        if n > 0.1 && n < 1.0 {
            return w / n;
        }
    }
}
fn edges(n: usize) -> Vec<EdgeKey> {
    let mut keys = slotmap::SlotMap::<EdgeKey, ()>::with_key();
    (0..n).map(|_| keys.insert(())).collect()
}
fn plane(p: Point3<f64>, n: V) -> geom::Surface<f64> {
    let side = if n.z.abs() < 0.9 {
        V::unit_z()
    } else {
        V::unit_x()
    };
    geom::Surface::Plane {
        frame: geom::Frame::new(p, n, n.cross(side).normalize()),
    }
}
/// Outward unit normals of a convex cone's faces (ring counterclockwise or not).
fn normals(ring: &[V]) -> Vec<V> {
    let c = ring.iter().fold(V::zero(), |s, &x| s + x);
    (0..ring.len())
        .map(|i| {
            let m = ring[i].cross(ring[(i + 1) % ring.len()]).normalize();
            if m.dot(c) < 0.0 { m } else { -m }
        })
        .collect()
}
/// How deep two convex cones overlap, as a sine over the best parting plane (negative where apart).
fn depth(a: &[V], b: &[V]) -> f64 {
    let mut cand = normals(a);
    cand.extend(normals(b).into_iter().map(|m| -m));
    for &x in a {
        for &y in b {
            let c = x.cross(y);
            let n = c.norm();
            if n > 1e-12 {
                cand.push(c / n);
                cand.push(-c / n);
            }
        }
    }
    let best = cand
        .into_iter()
        .map(|n| {
            // b on the far side of n, a behind.
            let lo_b = b
                .iter()
                .map(|y| n.dot(y.normalize()))
                .fold(f64::INFINITY, f64::min);
            let hi_a = a
                .iter()
                .map(|x| n.dot(x.normalize()))
                .fold(f64::NEG_INFINITY, f64::max);
            lo_b.min(-hi_a)
        })
        .fold(f64::NEG_INFINITY, f64::max);
    -best
}
/// How far `b` stands out of the convex cone `a` (negative where inside).
fn outside(a: &[V], b: &[V]) -> f64 {
    normals(a)
        .into_iter()
        .flat_map(|m| b.iter().map(move |y| m.dot(y.normalize())))
        .fold(f64::NEG_INFINITY, f64::max)
}
struct Told {
    pieces: Vec<TangentPiece<f64>>,
}
/// The cone's faces; ray `i` read off its own by up to `err[i]`, `how` its error's kind.
fn cone(
    r: &mut Rng,
    p: Point3<f64>,
    ring: &[V],
    solid: bool,
    keys: &[EdgeKey],
    err: &[Option<f64>],
    within: bool,
) -> Result<Told, TouchUnread> {
    let n = ring.len();
    let ms = normals(ring);
    let c = ring.iter().fold(V::zero(), |s, &x| s + x);
    let read: Vec<V> = (0..n)
        .map(|i| match err[i] {
            None => ring[i],
            Some(e) => {
                let u = ring[i].normalize();
                let q = u.cross(unit(r)).normalize();
                let e = if r.below(2) == 0 { e } else { e * r.unit() };
                (u + q * (e * 0.999)).normalize() * ring[i].norm()
            }
        })
        .collect();
    let mut pieces = Vec::new();
    for i in 0..n {
        let (a, b) = (i, (i + 1) % n);
        let ccw = ring[a].cross(ring[b]).dot(c) > 0.0;
        let m = if solid { ms[i] } else { -ms[i] };
        let m_true = ring[a].cross(ring[b]).normalize();
        let (a, b) = if (m_true.dot(m) > 0.0) {
            (a, b)
        } else {
            (b, a)
        };
        let _ = ccw;
        let ray = |i: usize| {
            let d = Dir::row(read[i]);
            let e = err[i].map(|e| {
                if within {
                    DirError::Within {
                        area: 0.0,
                        length: e * ring[i].norm(),
                    }
                } else {
                    DirError::Across { turn: e, lean: e }
                }
            });
            let d = d.erring(e).held_to(m);
            d.on_edge(EdgeWay {
                edge: keys[i],
                way: Way::Out,
            })
        };
        let bend = |i: usize| Bound {
            edge: keys[i],
            line: false,
            circle: false,
            bend: if err[i].is_some() {
                None
            } else {
                Some(V::zero())
            },
        };
        let fan = TangentFan::Corner {
            d0: ray(a),
            d1: ray(b),
            bounds: [bend(a), bend(b)],
            spur: false,
        };
        pieces.push(FaceSector::tangent(
            plane(p, m),
            geom_brep::FaceSense::ALONG,
            m,
            p,
            fan,
            band(),
        )?);
    }
    Ok(Told { pieces })
}
fn ring(r: &mut Rng, axis: V) -> Vec<V> {
    let n = 3 + r.below(2);
    let s = axis.cross(unit(r)).normalize();
    let t = axis.cross(s);
    let open = r.range(0.2, 1.3);
    (0..n)
        .map(|i| {
            let x = core::f64::consts::TAU * (i as f64 + r.range(-0.2, 0.2)) / n as f64;
            ((axis * open.cos()) + (s * x.cos() + t * x.sin()) * open.sin()) * r.range(0.5, 2.0)
        })
        .collect()
}
fn turn(w: V, k: V, x: f64) -> V {
    w * x.cos() + k.cross(w) * x.sin() + k * (k.dot(w) * (1.0 - x.cos()))
}

#[test]
fn review_a_links_within_their_errors() {
    let (seed, eps) = (fuzz::seed(), Tol::witness().eps());
    let mut r = Rng::from_seed(seed);
    let n = 60_000 * fuzz::effort() as usize;
    let (mut rest, mut cross, mut unread) = ([0usize; 2], [0usize; 2], 0usize);
    let mut bad = Vec::new();
    for i in 0..n {
        let k = edges(8);
        let ax = unit(&mut r);
        let a = ring(&mut r, ax);
        let bx = unit(&mut r);
        let mut b = ring(&mut r, bx);
        // three materials: two solids, two voids, a solid in a void.
        let kind = r.below(3);
        // turn b until it is near the boundary: bisect on a random turn.
        let at = |b: &[V]| {
            if kind == 2 {
                outside(&a, b)
            } else {
                depth(&a, b)
            }
        };
        if kind == 2 {
            b = b
                .iter()
                .map(|w| ax * w.norm() + (*w - bx * bx.dot(*w)) * 0.3)
                .collect();
        } else {
            let ax2 = -ax; // start apart
            let q = bx.cross(ax2);
            let ang = q.norm().atan2(bx.dot(ax2));
            if q.norm() > 1e-6 {
                let q = q.normalize();
                b = b.iter().map(|w| turn(*w, q, ang)).collect();
            }
        }
        let axis = unit(&mut r);
        let (mut lo, mut hi) = (0.0, 0.0);
        let mut found = false;
        if at(&b) >= 0.0 {
            continue;
        }
        for s in 1..60 {
            let x = s as f64 * 0.05;
            let c: Vec<V> = b.iter().map(|w| turn(*w, axis, x)).collect();
            if at(&c) > 0.0 {
                hi = x;
                lo = x - 0.05;
                found = true;
                break;
            }
        }
        if !found {
            continue;
        }
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            let c: Vec<V> = b.iter().map(|w| turn(*w, axis, mid)).collect();
            if at(&c) > 0.0 { hi = mid } else { lo = mid }
        }
        let nudge = r.log_uniform(0.1, 1e6) * eps * if r.below(2) == 0 { 1.0 } else { -1.0 };
        let b: Vec<V> = b.iter().map(|w| turn(*w, axis, lo + nudge)).collect();
        let truth = at(&b);
        let draw = |r: &mut Rng, m: usize| -> Vec<Option<f64>> {
            (0..m)
                .map(|_| (r.below(2) == 0).then(|| r.log_uniform(0.1, 1e6) * eps))
                .collect()
        };
        let (ea, eb) = (draw(&mut r, a.len()), draw(&mut r, b.len()));
        let within = r.below(2) == 0;
        let p = Point3::origin();
        let (sa, sb) = match kind {
            0 => (true, true),
            1 => (false, false),
            _ => (false, true),
        };
        let got = (|| {
            let x = cone(&mut r, p, &a, sa, &k[..4], &ea, within)?;
            let y = cone(&mut r, p, &b, sb, &k[4..], &eb, within)?;
            Ok::<_, TouchUnread>(x.pieces.into_iter().chain(y.pieces).collect::<Vec<_>>())
        })();
        let verdict = match got.and_then(|s| Link::of_tangent(p, s)) {
            Ok(l) => rest::one_material_tangent(&l, band()),
            Err(why) => TouchVerdict::Unread(why),
        };
        let astray = ea.iter().chain(&eb).any(|e| e.is_some());
        // `within` leaves the ray's rise off its planes uncharged, as its premise says it has none.
        match verdict {
            TouchVerdict::Rest(_) => {
                rest[usize::from(astray)] += 1;
                if truth * 2.0 > 2.0 * eps + 1e-14 {
                    bad.push(format!(
                        "#{i} REST deep {truth:e} kind {kind} within {within} ea {ea:?} eb {eb:?}"
                    ));
                }
            }
            TouchVerdict::Crossing => {
                cross[usize::from(astray)] += 1;
                if truth < 0.0 {
                    bad.push(format!("#{i} CROSSING apart {truth:e} kind {kind} within {within} ea {ea:?} eb {eb:?}"));
                }
            }
            TouchVerdict::Unread(_) => unread += 1,
        }
    }
    println!(
        "seed {seed:#x} eps {eps:e}: rest {rest:?} crossing {cross:?} [exact, astray] unread {unread} bad {}",
        bad.len()
    );
    for b in bad.iter().take(12) {
        println!("  {b}");
    }
    assert!(bad.is_empty());
}

/// Lenses between two bent sheets: the verdict within an error against the exact one.
#[test]
fn review_a_lenses_within_their_errors() {
    let (seed, eps) = (fuzz::seed(), Tol::witness().eps());
    let mut r = Rng::from_seed(seed ^ 7);
    let n = 40_000 * fuzz::effort() as usize;
    let p = Point3::origin();
    let x = V::unit_x();
    let on = |a: f64| V::new(0.0, a.cos(), a.sin());
    let cyl = |axis: V, rad: f64, behind: f64| geom::Surface::Cylinder {
        frame: geom::Frame::new(p - x * (rad * behind), axis, x),
        radius: geom::Radius::fixture(rad, Tol::witness()),
    };
    let mut tally = std::collections::BTreeMap::<(String, String), usize>::new();
    let mut bad = Vec::new();
    for i in 0..n {
        let (r1, r2) = (r.log_uniform(0.1, 100.0), r.log_uniform(0.1, 100.0));
        let (t1, t2) = (r.range(0.0, 3.14), r.range(0.0, 3.14));
        let (b1, b2) = (
            if r.below(4) == 0 { -1.0 } else { 1.0 },
            if r.below(4) == 0 { -1.0 } else { 1.0 },
        );
        let (s1, s2) = (cyl(on(t1), r1, b1), cyl(on(t2), r2, b2));
        // height of sheet along +x at unit u: -b (1-(u.axis)^2)/R
        let q = |a: f64| -b2 * (a - t2).sin().powi(2) / r2 + b1 * (a - t1).sin().powi(2) / r1;
        let mut nulls = Vec::new();
        for k in 0..720 {
            let at = |k: f64| core::f64::consts::TAU * (k + 0.37) / 720.0;
            let (mut lo, mut hi) = (at(k as f64), at(k as f64 + 1.0));
            if q(lo) * q(hi) < 0.0 {
                for _ in 0..70 {
                    let m = 0.5 * (lo + hi);
                    if q(m) * q(lo) <= 0.0 { hi = m } else { lo = m }
                }
                nulls.push(0.5 * (lo + hi));
            }
        }
        if nulls.len() != 4 {
            continue;
        }
        let k = edges(4);
        let len: Vec<f64> = (0..4)
            .map(|_| r.log_uniform(0.05, 1.0) * r1.min(r2))
            .collect();
        let err = r.log_uniform(1e-1, 1e9) * eps;
        if err > 0.9 {
            continue;
        }
        let off: Vec<f64> = (0..4).map(|_| r.range(-1.0, 1.0) * err).collect();
        let faces = |i: usize,
                     first_out: bool,
                     e: Option<f64>|
         -> Result<Vec<TangentPiece<f64>>, TouchUnread> {
            let j = (i + 1) % 4;
            let ray = |m: V, i: usize| {
                let (d, er) = match e {
                    None => (on(nulls[i]), 0.0),
                    Some(e) => (on(nulls[i] + off[i]), e),
                };
                let er = DirError::Within {
                    area: 0.0,
                    length: er * len[i],
                };
                Dir::row(d * len[i])
                    .erring(Some(er))
                    .held_to(m)
                    .on_edge(EdgeWay {
                        edge: k[i],
                        way: Way::Out,
                    })
            };
            let bend = |i: usize| Bound {
                edge: k[i],
                line: false,
                circle: false,
                bend: None,
            };
            let face = |s: &geom::Surface<f64>, behind: f64, m: V, a: usize, b: usize| {
                // ccw about m; nulls rise ccw about +x.
                let (a, b) = if m.x > 0.0 { (a, b) } else { (b, a) };
                let fan = TangentFan::Corner {
                    d0: ray(m, a),
                    d1: ray(m, b),
                    bounds: [bend(a), bend(b)],
                    spur: false,
                };
                FaceSector::tangent(
                    s.clone(),
                    geom_brep::FaceSense::of_same_sense(m.x * behind > 0.0),
                    m,
                    p,
                    fan,
                    band(),
                )
            };
            let m = if first_out { x } else { -x };
            Ok(vec![face(&s1, b1, m, i, j)?, face(&s2, b2, -m, i, j)?])
        };
        let (o1, o2) = (r.below(2) == 0, r.below(2) == 0);
        let two = r.below(3) > 0;
        let wall = r.below(2) == 0;
        let up = r.below(2) == 0;
        let build = |e: Option<f64>| {
            let got = (|| {
                let mut v = faces(0, o1, e)?;
                if two {
                    v.extend(faces(2, o2, e)?);
                }
                if wall && !two {
                    let mid = 0.5 * (nulls[0] + nulls[1]);
                    let m = if up { on(mid) } else { -on(mid) };
                    let fan = TangentFan::Inside {
                        reach: geom_brep::LeverBounds::Exact(
                            geom_core::test_support::fixture_lever(1.0),
                        ),
                        frame: [m.cross(x).normalize(), x, m],
                    };
                    v.push(FaceSector::tangent(
                        plane(p, m),
                        geom_brep::FaceSense::ALONG,
                        m,
                        p,
                        fan,
                        band(),
                    )?);
                }
                Link::of_tangent(p, v)
            })();
            match got {
                Ok(l) => rest::one_material_tangent(&l, band()),
                Err(why) => TouchVerdict::Unread(why),
            }
        };
        let (exact, got) = (build(None), build(Some(err)));
        let name = |t: &TouchVerdict| match t {
            TouchVerdict::Rest(_) => "rest".to_string(),
            TouchVerdict::Crossing => "crossing".to_string(),
            TouchVerdict::Unread(_) => "unread".to_string(),
        };
        // The truth by the form over each wedge.
        let sg = |i: usize| {
            q(nulls[i]
                + 1e-3
                + 0.5 * ((nulls[(i + 1) % 4] - nulls[i]).rem_euclid(core::f64::consts::TAU)))
        };
        // void where sheet 2 stands beyond sheet 1 along the first's outward normal.
        let void = |i: usize, out: bool| (sg(i) > 0.0) == out;
        let truth = if two {
            void(0, o1) == void(2, o2)
        } else if wall {
            void(0, o1) == !up
        } else {
            true
        };
        *tally.entry((name(&exact), name(&got))).or_default() += 1;
        if matches!(got, TouchVerdict::Rest(_)) && !truth {
            bad.push(format!(
                "#{i} RESTS wrongly err {err:e} exact {exact:?} two {two} wall {wall}"
            ));
        }
        if matches!(got, TouchVerdict::Crossing) && truth {
            bad.push(format!("#{i} CROSSES wrongly err {err:e} exact {exact:?} two {two} wall {wall} r {r1:e} {r2:e} nulls {nulls:?}"));
        }
    }
    println!(
        "seed {seed:#x} eps {eps:e}: (exact, within its error) {tally:?} bad {}",
        bad.len()
    );
    for b in bad.iter().take(12) {
        println!("  {b}");
    }
    assert!(bad.is_empty());
}
