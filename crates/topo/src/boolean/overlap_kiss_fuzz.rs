//! **A face hugging a disc's arc, read by [`super::overlap`] against the
//! truth**: a chain of lines and arcs whose joints and middles stand within a
//! few bands of the arc, closed over a far point outside the disc or inside.

#![allow(clippy::unwrap_used, clippy::print_stderr, clippy::type_complexity)]

use core::f64::consts::PI;
use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::curve_pair::Span;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Band, Point3, Tol};

use super::overlap::{OverlapRefusal, overlap};
use crate::body::Body;
use crate::census::arc_interiors::frame;
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};

type P2 = (f64, f64);

/// An edge from the point before it to `to`, by the signed bulge left of its
/// way (`None` a line).
#[derive(Clone, Copy, Debug)]
enum Seg {
    Line(P2),
    /// About the centre, over the angles from the first to the second.
    Arc(P2, f64, f64, f64),
}

fn at(p: P2) -> Point3<f64> {
    let (c, _, u, v) = frame();
    c + u * p.0 + v * p.1
}

fn arc_end(c: P2, r: f64, t: f64) -> P2 {
    (c.0 + r * t.cos(), c.1 + r * t.sin())
}

/// The arc from `a` to `b` whose middle stands `s` to the right of the chord.
fn bulged(a: P2, b: P2, s: f64) -> Seg {
    let d = (b.0 - a.0, b.1 - a.1);
    let l = d.0.hypot(d.1);
    let r = (l * l / 4.0 + s * s) / (2.0 * s.abs());
    if s == 0.0 || r > 200.0 {
        return Seg::Line(b);
    }
    let right = (d.1 / l * s.signum(), -d.0 / l * s.signum());
    let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let c = (m.0 + right.0 * (s.abs() - r), m.1 + right.1 * (s.abs() - r));
    let t0 = (a.1 - c.1).atan2(a.0 - c.0);
    let mut t1 = (b.1 - c.1).atan2(b.0 - c.0);
    if s > 0.0 {
        while t1 < t0 {
            t1 += 2.0 * PI;
        }
    } else {
        while t1 > t0 {
            t1 -= 2.0 * PI;
        }
    }
    Seg::Arc(c, r, t0, t1)
}

/// The face counterclockwise about the frame's normal along `segs` from
/// `first`, closed by a line. `None` where a door refuses the body.
fn face(first: P2, segs: &[Seg]) -> Option<(Body<f64>, FaceKey)> {
    let (origin, n, u, _) = frame();
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(first), FaceSense::ALONG).unwrap();
    // Added with the first edge described on it: no surface stands alone.
    let mut plane = None;
    let mut on_plane = |body: &mut Body<f64>| {
        *plane.get_or_insert_with(|| {
            body.add_surface(Surface::Plane {
                frame: geom::Frame::new(origin, n, u),
            })
        })
    };
    let mut here = at(first);
    let mut ends = None;
    for seg in segs {
        let (to, spec) = match *seg {
            Seg::Line(p) => (at(p), EdgeCurveSpec::line_between(here, at(p))),
            Seg::Arc(c, r, t0, t1) => {
                let back = t1 < t0;
                let (axis, t0, t1) = if back { (-n, -t0, -t1) } else { (n, t0, t1) };
                let carrier = Curve3::circle(at(c), axis, geom_core::Size::fixture(r), u);
                let plane = on_plane(&mut body);
                let wall = body.add_surface(Surface::Cylinder {
                    frame: geom::Frame::new(at(c), n, u),
                    radius: geom::Radius::fixture(r, tol),
                });
                let middle = carrier.eval(0.5 * (t0 + t1));
                let spec = EdgeCurveSpec {
                    description: EdgeDescriptionSpec::Intersection {
                        pair: SurfacePair::new(wall, plane),
                        selector: geom_brep::CurveSelector::Witness(middle),
                    },
                    param_start: t0,
                    param_end: t1,
                    carrier: carrier.clone(),
                };
                (carrier.eval(t1), spec)
            }
        };
        let site = match ends {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some((_, last)) => MevSite::Fan {
                he1: last,
                he2: last,
            },
        };
        let e = body.mev(site, to, spec, tol).ok()?;
        ends = Some((ends.map_or(e.he_plus, |(from, _)| from), e.he_minus));
        here = to;
    }
    let (from, last) = ends?;
    let plane = on_plane(&mut body);
    let face = body
        .mef(
            MefSite::Chords {
                he1: last,
                he2: from,
            },
            EdgeCurveSpec::line_between(here, at(first)),
            FaceSurface::Shared {
                key: plane,
                sense: FaceSense::AGAINST,
            },
            tol,
        )
        .ok()?
        .face;
    Some((body, face))
}

struct Rng(u64);
impl Rng {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn pick<T: Copy>(&mut self, of: &[T]) -> T {
        of[((self.unit() * of.len() as f64) as usize).min(of.len() - 1)]
    }
    /// Log-uniform.
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        lo * (hi / lo).powf(self.unit())
    }
}

/// How far into the unit disc the chain reaches.
fn depth(first: P2, segs: &[Seg]) -> f64 {
    let mut a = first;
    let mut most = f64::MIN;
    for s in segs {
        for k in 0..=400 {
            let t = f64::from(k) / 400.0;
            let p = match *s {
                Seg::Line(b) => (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t),
                Seg::Arc(c, r, t0, t1) => arc_end(c, r, t0 + (t1 - t0) * t),
            };
            most = most.max(1.0 - p.0.hypot(p.1));
        }
        a = match *s {
            Seg::Line(b) => b,
            Seg::Arc(c, r, _, t1) => arc_end(c, r, t1),
        };
    }
    most
}

fn word(r: &Result<bool, OverlapRefusal>) -> &'static str {
    match r {
        Ok(true) => "yes",
        Ok(false) => "no",
        Err(OverlapRefusal::Placement(_)) => "place",
        Err(OverlapRefusal::Meeting(_)) => "meet",
        Err(OverlapRefusal::Corner(_)) => "corner",
        Err(OverlapRefusal::Unread(_)) => "unread",
        Err(_) => "abort",
    }
}

/// The whole disc on one closed edge, its seam at the angle `seam`.
fn whole_disc(seam: f64) -> (Body<f64>, FaceKey) {
    let (c, n, u, v) = frame();
    let tol = Tol::witness();
    let way = u * seam.cos() + v * seam.sin();
    for axis in [n, -n] {
        let carrier = Curve3::circle(c, axis, geom_core::Size::fixture(1.0), way);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(carrier.eval(0.0), FaceSense::ALONG).unwrap();
        let plane = body.add_surface(Surface::Plane {
            frame: geom::Frame::new(c, n, u),
        });
        let spec = EdgeCurveSpec::arc_of_circle(carrier, 0.0, 2.0 * PI).unwrap();
        let site = MefSite::Lone {
            r#loop: seed.r#loop,
        };
        let surface = FaceSurface::Shared {
            key: plane,
            sense: FaceSense::AGAINST,
        };
        let made = body.mef(site, spec, surface, tol).unwrap();
        // The disc lies left of the half that runs clockwise about `n`.
        let plus = body.face_of_half_edge(made.he_plus) == Some(made.face);
        if plus == (axis.dot(n) < 0.0) {
            return (body, made.face);
        }
    }
    unreachable!("one of the two ways round holds the disc")
}

/// The half disc, its arc cut at the angles `cuts`.
fn disc(mut cuts: Vec<f64>) -> (Body<f64>, FaceKey) {
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|a, b| *a - *b < 1e-7);
    cuts.push(PI);
    let mut from = 0.0;
    let mut segs = Vec::new();
    for t in cuts {
        segs.push(Seg::Arc((0.0, 0.0), 1.0, from, t));
        from = t;
    }
    face((1.0, 0.0), &segs).unwrap()
}

fn hugging(rng: &mut Rng, outer: bool, eps: f64) -> (Vec<f64>, P2, Vec<Seg>) {
    let reach = (2.0 * eps).sqrt();
    let offs = [
        0.0, 0.0, 0.0, 0.5, -0.5, 3.0, -3.0, 8.0, -8.0, 15.0, -15.0, 30.0, -30.0, 60.0,
    ];
    let mut th = 1.3 + 0.3 * rng.unit();
    let n = 2 + (rng.unit() * 4.0) as usize;
    let mut pts = Vec::new();
    for _ in 0..n {
        let d = rng.pick(&offs) * eps;
        pts.push((th, d));
        th += rng.log(0.2 * reach, 0.2);
    }
    let cuts = (0..(rng.unit() * 3.0) as usize)
        .map(|_| {
            let (t, _) = rng.pick(&pts);
            t + rng.pick(&[0.0, 0.0, 1.0, -1.0]) * rng.log(0.1 * reach, 0.05)
        })
        .collect();
    let sign = if outer { 1.0 } else { -1.0 };
    if outer {
        pts.reverse();
    }
    let place = |(t, d): P2| ((1.0 + sign * d) * t.cos(), (1.0 + sign * d) * t.sin());
    let mut segs = Vec::new();
    for w in pts.windows(2) {
        let (a, b) = (place(w[0]), place(w[1]));
        let phi = w[1].0 - w[0].0;
        // Outward of the disc is left of an outer chain's way and right of an
        // inner one's.
        let flat = phi * phi / 8.0;
        let s = match (rng.unit() * 4.0) as usize {
            0 => 0.0,
            1 => {
                let mid = rng.pick(&offs) * eps * sign;
                (flat + mid - 0.5 * sign * (w[0].1 + w[1].1)) * -sign
            }
            2 => (flat + rng.log(0.1, 3.0) * flat) * -sign,
            _ => rng.log(1.0, 30.0) * flat * sign,
        };
        segs.push(bulged(a, b, s));
    }
    segs.push(Seg::Line(if outer { (0.0, 3.0) } else { (0.0, 0.3) }));
    (cuts, place(pts[0]), segs)
}

/// Lobes on the arc, one off it and one touching beside the window it leaves.
fn lobes(rng: &mut Rng, outer: bool, eps: f64, band: Band) -> (Vec<f64>, P2, Vec<Seg>) {
    let sign = if outer { 1.0 } else { -1.0 };
    let r0 = rng.pick(&[0.005, 0.02, 0.05]);
    let r1 = rng.pick(&[0.005, 0.02, 0.05]);
    let gap = rng.pick(&[2.5, 3.0, 5.0, 8.0]) * eps;
    let lobe = |r: f64, th: f64, g: f64| {
        let d = 1.0 + sign * (r + g);
        (
            (d * th.cos(), d * th.sin()),
            if outer { th + PI } else { th },
        )
    };
    let half = 0.2;
    let make = |touch: f64, cut: &[f64]| {
        let mut segs = Vec::new();
        let (c0, m0) = lobe(r0, 0.5 * PI, gap);
        let (c1, m1) = lobe(r1, touch, 0.0);
        let mut near = Vec::new();
        let mut from = m1 - half;
        for &k in cut {
            near.push(Seg::Arc(c1, r1, from, m1 + k));
            from = m1 + k;
        }
        near.push(Seg::Arc(c1, r1, from, m1 + half));
        let off = Seg::Arc(c0, r0, m0 - half, m0 + half);
        // Outer the far one (left) comes first, inner the near one (right).
        let first = if outer {
            segs.push(off);
            segs.push(Seg::Line(arc_end(c1, r1, m1 - half)));
            segs.extend(near);
            arc_end(c0, r0, m0 - half)
        } else {
            segs.extend(near);
            segs.push(Seg::Line(arc_end(c0, r0, m0 - half)));
            segs.push(off);
            arc_end(c1, r1, m1 - half)
        };
        segs.push(Seg::Line(if outer { (0.0, 3.0) } else { (0.0, 0.3) }));
        (first, segs)
    };
    let (c, n, u, _) = frame();
    let whole = Curve3::circle(c, n, geom_core::Size::fixture(1.0), u);
    let span = Span::new(&whole, (0.0, PI));
    let (c0, m0) = lobe(r0, 0.5 * PI, gap);
    let off = Curve3::circle(at(c0), n, geom_core::Size::fixture(r0), u);
    let edge = Span::new(&off, (m0 - half, m0 + half));
    let start = off.eval(m0 - half);
    let read = geom_brep::curve_face::located(&span, &[(start, edge)], &[], band);
    let window = read.undecided()[0].window.0;
    let bend = 1.0 / r1 + sign;
    let arc = (2.0 * eps / bend).sqrt();
    let touch = window - rng.unit() * 3.0 * arc;
    let mut cut: Vec<f64> = (0..(rng.unit() * 3.0) as usize)
        .map(|_| (rng.unit() * 6.0 - 3.0) * arc / r1)
        .collect();
    cut.sort_by(f64::total_cmp);
    let cuts = (0..(rng.unit() * 2.0) as usize)
        .map(|_| touch + (rng.unit() * 6.0 - 3.0) * arc)
        .collect();
    let (first, segs) = make(touch, &cut);
    (cuts, first, segs)
}

/// **No kiss reads as shared area, and no shared area as none**, both ways
/// round, over chains that hug the arc and lobes beside an unread window's
/// end, the disc's edge whole, cut or closed. `KISS_FUZZ` sets the count.
#[test]
fn no_kiss_reads_as_shared_area_and_no_shared_area_as_none() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let count: u64 = std::env::var("KISS_FUZZ").map_or(150, |n| n.parse().unwrap());
    let mut tally: BTreeMap<_, u64> = BTreeMap::new();
    for seed in 1..=count {
        let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let _ = (rng.unit(), rng.unit());
        let outer = rng.unit() < 0.6;
        let (cuts, first, segs) = if rng.unit() < 0.4 {
            lobes(&mut rng, outer, eps, band)
        } else {
            hugging(&mut rng, outer, eps)
        };
        let Some((y, fy)) = face(first, &segs) else {
            continue;
        };
        let closed = rng.unit() < 0.3;
        let (x, fx) = match cuts.first() {
            Some(&seam) if closed => whole_disc(seam),
            _ => disc(cuts.clone()),
        };
        let deep = if outer { depth(first, &segs) } else { 1.0 };
        for (a, b) in [((&x, fx), (&y, fy)), ((&y, fy), (&x, fx))] {
            let read = overlap(a, b, band);
            let what = format!("seed {seed}, {:.3e}ε deep: {read:?}", deep / eps);
            // Between, the lens is in the band and may read either way.
            if deep < 1e-3 * eps {
                assert!(!matches!(read, Ok(true)), "a kiss, {what}");
            } else if deep > 20.0 * eps {
                assert!(!matches!(read, Ok(false)), "shared area, {what}");
            }
            *tally.entry((outer, word(&read))).or_default() += 1;
        }
    }
    eprintln!("{tally:?}");
    assert!(tally.contains_key(&(true, "yes")) && tally.contains_key(&(true, "no")));
}
