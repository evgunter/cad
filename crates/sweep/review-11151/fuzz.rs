//! Random pieces about the fill of many hosts, each answer of the blend of
//! the `⊔` against an oracle: points in the solid of the host blended alone
//! and out of the host as it was are the material the blend adds, and points
//! of that in the other piece as blended alone are a true overlap. Where a
//! certain overlap is said and no sample shows one, the volume of the two
//! solids' intersection, before and after, decides.
use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Affine3, Band, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::blend::build::{Blended, fillet_edges};
use sweep::blend::BlendError;
use sweep::chamfer::chamfer_edges;
use sweep::test_support::{at_rest, brick, corners, cylinder_of_arcs_at, finished, prism_at, realized};
use topo::boolean::BooleanOp;
use topo::{AtRestBody, Body, EdgeKey, SolidContainment, SolidKey};

use crate::band_mixed_corner as mix;

pub type V = [f64; 3];

pub fn tol() -> Tol {
    Tol::witness()
}
pub fn band() -> Band {
    Band::linear(tol()).unwrap()
}

pub struct Rng(pub u64);
impl Rng {
    pub fn u(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.u()
    }
    pub fn n(&mut self, n: usize) -> usize {
        (self.u() * n as f64) as usize
    }
    pub fn log(&mut self, a: f64, b: f64) -> f64 {
        (self.r(a.ln(), b.ln())).exp()
    }
}

/// A solid, what of it is blended, and points of what its blend adds.
pub struct Piece {
    pub what: String,
    pub body: AtRestBody<f64>,
    pub edges: Vec<EdgeKey>,
    /// It blended alone.
    pub alone: Option<AtRestBody<f64>>,
    pub fill: Vec<V>,
}

pub fn run(b: &AtRestBody<f64>, e: &[EdgeKey], round: bool, r: f64) -> Result<Blended<f64>, BlendError> {
    if round { fillet_edges(b, e, r, tol()) } else { chamfer_edges(b, e, r, tol()) }.map_err(|e| e.error)
}

pub fn one(b: &Body<f64>) -> SolidKey {
    b.solids().next().unwrap().0
}

pub fn inside(b: &Body<f64>, s: SolidKey, p: V) -> Option<bool> {
    match topo::point_in_solid_of(b, s, Point3::new(p[0], p[1], p[2]), band(), tol()) {
        Ok(SolidContainment::In) => Some(true),
        Ok(SolidContainment::Out) => Some(false),
        _ => None,
    }
}

pub fn ends(b: &Body<f64>, e: EdgeKey) -> [V; 2] {
    let (s, t) = b.edge_vertices(e).unwrap();
    [s, t].map(|v| b.get_point(b.get_vertex(v).unwrap().point).unwrap().to_array())
}

pub fn box_of(b: &Body<f64>) -> (V, V) {
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for (_, v) in b.vertices() {
        let p = b.get_point(v.point).unwrap().to_array();
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (lo, hi)
}

/// Points of what `alone` holds and `before` does not, near `edges`.
pub fn fill_points(rng: &mut Rng, before: &Body<f64>, edges: &[EdgeKey], alone: &Body<f64>, r: f64, want: usize) -> Vec<V> {
    let (sb, sa) = (one(before), one(alone));
    let segs: Vec<[V; 2]> = edges.iter().map(|&e| ends(before, e)).collect();
    let curved: Vec<_> = edges.iter().map(|&e| {
        let ed = before.get_edge(e).unwrap();
        let c = before.get_curve_geom(ed.curve).unwrap().certified().unwrap();
        let (t0, t1) = c.params();
        (Some(c.carrier().clone()), t0, t1)
    }).collect();
    let mut out = Vec::new();
    let mut tries = 0;
    while out.len() < want && tries < want * 60 {
        tries += 1;
        let k = rng.n(segs.len());
        // Half of the points about the edges' ends, where the corners are.
        let mut t = rng.u();
        if rng.u() < 0.5 {
            let near = rng.r(0.0, 0.25);
            t = if rng.u() < 0.5 { near } else { 1.0 - near };
        }
        let at: V = match &curved[k].0 {
            Some(c) => c.eval(curved[k].1 + (curved[k].2 - curved[k].1) * t).to_array(),
            None => core::array::from_fn(|i| segs[k][0][i] + (segs[k][1][i] - segs[k][0][i]) * t),
        };
        let p: V = core::array::from_fn(|i| at[i] + rng.r(-1.0, 1.0) * r);
        if inside(alone, sa, p) == Some(true) && inside(before, sb, p) == Some(false) {
            out.push(p);
        }
    }
    out
}

pub fn piece(rng: &mut Rng, what: String, body: Body<f64>, edges: Vec<EdgeKey>, round: bool, r: f64, want: usize) -> Result<Piece, String> {
    let body = at_rest(&body, tol());
    if edges.is_empty() {
        return Ok(Piece { what, body, edges, alone: None, fill: Vec::new() });
    }
    let alone = run(&body, &edges, round, r).map_err(|e| format!("{what}: alone refuses {e:?}"))?.body;
    let fill = fill_points(rng, &body, &edges, &alone, r, want);
    Ok(Piece { what, body, edges, alone: Some(alone), fill })
}

pub fn moved(b: &Body<f64>, m: &RigidMotion<f64>) -> Body<f64> {
    topo::transform_rigid(b, m).unwrap()
}

pub fn motion(rng: &mut Rng, turned: usize, to: V) -> RigidMotion<f64> {
    let (axis, angle) = match turned {
        0 => (Vec3::new(0.0, 0.0, 1.0), 0.0),
        1 => (Vec3::new(0.0, 0.0, 1.0), rng.r(0.0, 6.28)),
        _ => (
            Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0)).normalize(),
            rng.r(0.0, 6.28),
        ),
    };
    let turn = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle);
    let turn = geom_core::test_support::rigid(&turn, tol());
    let slide = RigidMotion::translation(Vec3::new(to[0], to[1], to[2])).unwrap();
    slide.compose(turn).unwrap()
}

pub const HOSTS: usize = 17;

fn near(p: V, q: V) -> bool {
    (0..3).all(|k| (p[k] - q[k]).abs() < 1e-9)
}

/// Every edge whose both ends satisfy `on`.
pub fn edges_on(b: &Body<f64>, on: impl Fn(V) -> bool) -> Vec<EdgeKey> {
    let mut v: Vec<_> = topo::query::all_edges(b).into_iter().filter(|&e| ends(b, e).into_iter().all(&on)).collect();
    v.sort_unstable();
    v
}

fn ring(outline: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    prism_at(corners(outline), z.0, z.1 - z.0, tol())
}

/// The host `h`, about the origin, and its blended edges.
pub fn host(rng: &mut Rng, h: usize, r: f64) -> (String, Body<f64>, Vec<EdgeKey>) {
    let o = (0.0, 0.0, 0.0);
    match h {
        // The L's crease alone, short to long.
        0 => {
            let l = rng.r(0.3, 2.0);
            let b = mix::l_prism::<f64>(l);
            let e = vec![mix::edge(&b, o, (0.0, 0.0, l))];
            (format!("L {l:.3}"), b, e)
        }
        // The flush mixed corner.
        1 => {
            let l = rng.r(0.13, 1.0);
            let b = mix::l_prism::<f64>(l);
            let e = mix::l_corner(&b, l).to_vec();
            (format!("flush {l:.3}"), b, e)
        }
        2 => {
            let phi = rng.r(0.9, 2.3);
            let (b, e) = mix::flush_at::<f64>(phi);
            (format!("flush at {phi:.3}"), b, e.to_vec())
        }
        3 => {
            let phi = rng.r(0.9, 2.3);
            let (b, e) = mix::inset_at::<f64>(phi);
            (format!("inset at {phi:.3}"), b, e.to_vec())
        }
        // The crease with one of the pair: a mixed turn.
        4 => {
            let l = rng.r(0.3, 2.0);
            let b = mix::l_prism::<f64>(l);
            let mut e = mix::l_corner(&b, l).to_vec();
            e.remove(1 + rng.n(2));
            (format!("mixed turn {l:.3}"), b, e)
        }
        // The two base edges of a boss: a turn, both concave.
        5 => {
            let phi = rng.r(0.9, 2.3);
            let (b, e) = mix::inset_at::<f64>(phi);
            (format!("two base edges at {phi:.3}"), b, e[1..].to_vec())
        }
        // An oblique notch's three edges.
        6 | 7 => {
            let c = Vec3::new(0.0, 0.0, 0.0);
            let _ = c;
            let s = rng.r(-0.5, 0.5);
            let base = ring(&[(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)], (-1.0, 1.0));
            let tool = ring(&[(0.0, 0.0), (2.0, 2.0 * s), (2.0 + 2.0 * s, 2.0 + 2.0 * s), (2.0 * s, 2.0)], (0.0, 2.0));
            let b = realized(BooleanOp::Subtract, &base, &tool, tol());
            let at = mix::at(&b, o);
            let e = if h == 6 { at } else { vec![at[rng.n(3)]] };
            (format!("notch skew {s:.3} of {}", e.len()), b, e)
        }
        // A pocket's floor and walls, or its floor alone.
        8 | 9 => {
            let l = rng.r(0.35, 0.7);
            let base = brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
            let tool = brick((-l, l), (-0.6, 0.6), (0.0, 2.0), tol());
            let b = realized(BooleanOp::Subtract, &base, &tool, tol());
            let c = |p: V| (p[0].abs() - l).abs() < 1e-9 && (p[1].abs() - 0.6).abs() < 1e-9;
            let e = if h == 8 {
                edges_on(&b, |p| c(p))
                    .into_iter()
                    .filter(|&e| ends(&b, e).iter().any(|p| p[2].abs() < 1e-9))
                    .collect()
            } else {
                edges_on(&b, |p| c(p) && p[2].abs() < 1e-9)
            };
            (format!("pocket {l:.3} of {}", e.len()), b, e)
        }
        // A sealed cavity's twelve.
        10 => {
            let b = realized(
                BooleanOp::Subtract,
                &brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol()),
                &brick((-0.6, 0.6), (-0.6, 0.6), (-0.6, 0.6), tol()),
                tol(),
            );
            let e = edges_on(&b, |p| p.iter().all(|c| (c.abs() - 0.6).abs() < 1e-9));
            ("cavity".into(), b, e)
        }
        // A post's round foot.
        11 => {
            let plate = brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), tol());
            let post = cylinder_of_arcs_at(2, 0.4, Point2::new(0.0, 0.0), -0.5, 1.5, tol());
            let b = realized(BooleanOp::Union, &plate, &post, tol());
            let e = edges_on(&b, |p| p[2].abs() < 1e-9 && (p[0].hypot(p[1]) - 0.4).abs() < 1e-9);
            ("post".into(), b, e)
        }
        // A round pocket's floor.
        12 => {
            let base = brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 1.0), tol());
            let tool = cylinder_of_arcs_at(2, 0.6, Point2::new(0.0, 0.0), 0.0, 2.0, tol());
            let b = realized(BooleanOp::Subtract, &base, &tool, tol());
            let e = edges_on(&b, |p| p[2].abs() < 1e-9 && (p[0].hypot(p[1]) - 0.6).abs() < 1e-9);
            ("round pocket".into(), b, e)
        }
        // A stadium boss's foot: lines and arcs, one chain.
        13 => {
            let plate = brick((-1.0, 1.0), (-1.0, 1.0), (-1.0, 0.0), tol());
            let w = 0.3;
            let outline = vec![
                (Point2::new(-0.3, -w), 0.0),
                (Point2::new(0.3, -w), 1.0),
                (Point2::new(0.3, w), 0.0),
                (Point2::new(-0.3, w), 1.0),
            ];
            let boss = prism_at(outline, -0.5, 1.5, tol());
            let b = realized(BooleanOp::Union, &plate, &boss, tol());
            let e = edges_on(&b, |p| p[2].abs() < 1e-9 && p[0].abs() < 0.9 && p[1].abs() < 0.9);
            ("stadium".into(), b, e)
        }
        // The L, its crease and every edge of one end cap.
        14 => {
            let l = rng.r(0.4, 2.0);
            let b = mix::l_prism::<f64>(l);
            let mut e = edges_on(&b, |p| p[2].abs() < 1e-9);
            e.push(mix::edge(&b, o, (0.0, 0.0, l)));
            (format!("cap and crease {l:.3}"), b, e)
        }
        // A step's crease that a slanted cut ends.
        15 => {
            let t = rng.r(-0.6, 0.6);
            let b = mix::l_prism::<f64>(2.0);
            let knife = moved(
                &brick((-5.0, 5.0), (-5.0, 5.0), (0.0, 5.0), tol()),
                &{
                    let turn = Affine3::rotation_about_axis(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), 0.0).normalize(),
                        t,
                    );
                    RigidMotion::translation(Vec3::new(0.0, 0.0, 1.0)).unwrap().compose(geom_core::test_support::rigid(&turn, tol())).unwrap()
                },
            );
            let b = realized(BooleanOp::Subtract, &b, &knife, tol());
            let e = edges_on(&b, |p| p[0].abs() < 1e-9 && p[1].abs() < 1e-9);
            (format!("L cut at {t:.3}"), b, e)
        }
        // A U: two creases of one floor, two chains.
        _ => {
            let w = r + rng.r(0.0, 0.3) + r;
            let b = ring(
                &[(-0.5, -0.5), (w + 0.5, -0.5), (w + 0.5, 0.7), (w, 0.7), (w, 0.0), (0.0, 0.0), (0.0, 0.7), (-0.5, 0.7)],
                (0.0, 1.0),
            );
            let e = [0.0, w].iter().map(|&x| mix::edge(&b, (x, 0.0, 0.0), (x, 0.0, 1.0))).collect();
            (format!("U {w:.3}"), b, e)
        }
    }
}

/// Another piece, unblended or with a convex edge or two blended, placed
/// about `at`, a point of a fill.
pub fn other(rng: &mut Rng, at: V, round: bool, r: f64) -> Result<Piece, String> {
    let small = rng.u() < 0.35;
    let (a, b) = if small { (0.002, 0.03) } else { (0.01, 1.2) };
    let size: V = core::array::from_fn(|_| rng.log(a, b));
    let kind = rng.n(8);
    let (what, body) = match kind {
        0 | 1 | 2 | 3 => (
            "box",
            brick((-size[0], size[0]), (-size[1], size[1]), (-size[2], size[2]), tol()),
        ),
        4 => {
            let (w, h) = (size[0].max(0.02), size[1].max(0.02));
            let (x, y) = (w * rng.r(0.1, 0.95), h * rng.r(0.1, 0.95));
            let outer = brick((-w, w), (-h, h), (-size[2], size[2]), tol());
            let hole = brick((-x, x), (-y, y), (-size[2] - 1.0, size[2] + 1.0), tol());
            ("frame", realized(BooleanOp::Subtract, &outer, &hole, tol()))
        }
        5 => {
            // A notched plate, not convex.
            let (w, h) = (size[0].max(0.02), size[1].max(0.02));
            let (x, y) = (w * rng.r(0.1, 0.9), h * rng.r(-0.9, 0.5));
            ("notched", ring(&[(-w, -h), (w, -h), (w, h), (x, h), (x, y), (-x, y), (-x, h), (-w, h)], (-size[2], size[2])))
        }
        6 => ("rod", cylinder_of_arcs_at(2, size[0].max(0.004), Point2::new(0.0, 0.0), -size[2], 2.0 * size[2], tol())),
        _ => ("wedge", ring(&[(-size[0], 0.0), (size[0], -size[1] * 0.7), (size[0] * 0.3, size[1])], (-size[2], size[2]))),
    };
    // Its middle, a corner of its box or a place on its side at the point,
    // give or take.
    let anchor: V = match rng.n(4) {
        0 => [0.0; 3],
        1 => core::array::from_fn(|k| if rng.u() < 0.5 { size[k] } else { -size[k] }),
        2 => {
            let k = rng.n(3);
            core::array::from_fn(|i| if i == k { size[i] } else { size[i] * rng.r(-0.9, 0.9) })
        }
        _ => core::array::from_fn(|i| size[i] * rng.r(-1.0, 1.0)),
    };
    let slack = [0.0, 1e-3, 0.02, 0.1][rng.n(4)];
    let to: V = core::array::from_fn(|k| at[k] + rng.r(-1.0, 1.0) * slack);
    let turned = rng.n(3);
    let m = motion(rng, turned, to);
    let body = moved(&moved(&body, &RigidMotion::translation(Vec3::new(-anchor[0], -anchor[1], -anchor[2])).unwrap()), &m);
    let mut edges = Vec::new();
    if what == "box" && rng.u() < 0.35 && size.iter().all(|&s| s > r * 1.05) {
        let all = topo::query::all_edges(&body);
        edges.push(all[rng.n(all.len())]);
    }
    let what = format!("{what} {size:.4?} to {to:.4?} turned {turned} blended {}", edges.len());
    piece(rng, what, body, edges, round, r, 0)
}

/// What is said of each ordered pair of pieces: whether for certain.
pub type Said = BTreeMap<(usize, usize), bool>;

pub fn join(pieces: &[&Piece]) -> Result<(AtRestBody<f64>, Vec<EdgeKey>, Vec<SolidKey>), String> {
    let mut a = topo::Assembled::<f64>::new();
    let mut edges = Vec::new();
    let mut solids = Vec::new();
    for p in pieces {
        let keys = a.graft_finished(&p.body, None, tol()).map_err(|e| format!("graft {e:?}"))?;
        edges.extend(p.edges.iter().map(|&e| keys.edge(e).unwrap()));
        solids.push(keys.solids()[0]);
    }
    let done = topo::finish_assembled(a, tol()).map_err(|e| format!("join {:?}", e.as_slice()))?;
    Ok((done.body, edges, solids))
}

pub fn blend_all(pieces: &[&Piece], round: bool, r: f64) -> Result<(Said, Blended<f64>), String> {
    let (body, edges, solids) = join(pieces)?;
    let out = run(&body, &edges, round, r).map_err(|e| format!("REFUSED {e:?}"))?;
    // Which piece each solid of the result is, by the faces that stay.
    let mut of = BTreeMap::new();
    for (i, &s) in solids.iter().enumerate() {
        for f in body.faces_of_solid(s).unwrap() {
            if let Some(now) = out.body.solid_of_face(f) {
                of.insert(now, i);
            }
        }
    }
    let mut said = Said::new();
    let pair = |p: &topo::AddedPair| {
        let o = |f| of[&out.body.solid_of_face(f).expect("a face of the result")];
        (o(p.added), o(p.reached))
    };
    for p in &out.made.overlaps {
        if said.insert(pair(p), true).is_some() {
            return Err(format!("TWICE {p:?}"));
        }
    }
    for p in &out.made.undecided {
        if said.insert(pair(p), false).is_some() {
            return Err(format!("TWICE {p:?}"));
        }
    }
    Ok((said, out))
}

fn now(p: &Piece) -> &AtRestBody<f64> {
    p.alone.as_ref().unwrap_or(&p.body)
}

/// The volume two solids share, or `None` where the boolean refuses.
pub fn shared(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Option<f64> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let out = topo::boolean::boolean_op_with(BooleanOp::Intersect, a, b, topo::boolean::SweepStrategy::Realized, tol()).ok()?;
        Some(match out.body() {
            None => 0.0,
            Some(b) => topo::test_support::pinned_volume("shared", &b.body, tol()).volume,
        })
    }))
    .ok()
    .flatten()
}

/// Whether the fill of `p` truly overlaps `q` as the request leaves it, by
/// samples: `Some(true)` a sampled point, `None` no sample.
pub fn truth(p: &Piece, q: &Piece) -> Option<V> {
    let qb = now(q);
    let (lo, hi) = box_of(qb);
    // A round piece's box is wider than its vertices'.
    let pad = 1.3;
    let s = one(qb);
    p.fill
        .iter()
        .copied()
        .filter(|x| (0..3).all(|k| x[k] > lo[k] - pad && x[k] < hi[k] + pad))
        .find(|&x| inside(qb, s, x) == Some(true))
}

/// Points of `q`, sampled, in what `p`'s blend added: for a certain overlap
/// that no fill point shows.
pub fn deep(rng: &mut Rng, p: &Piece, q: &Piece, n: usize) -> Option<V> {
    let (pb, qb) = (now(p), now(q));
    let ((a, b), (c, d)) = (box_of(pb), box_of(qb));
    let lo: V = core::array::from_fn(|k| a[k].max(c[k] - 0.02));
    let hi: V = core::array::from_fn(|k| b[k].min(d[k] + 0.02));
    for _ in 0..n {
        let x: V = core::array::from_fn(|k| rng.r(lo[k], hi[k].max(lo[k])));
        if inside(qb, one(qb), x) == Some(true) && inside(pb, one(pb), x) == Some(true) && inside(&p.body, one(&p.body), x) == Some(false) {
            return Some(x);
        }
    }
    None
}

fn env(name: &str, or: u64) -> u64 {
    std::env::var(name).ok().and_then(|s| s.parse().ok()).unwrap_or(or)
}

#[derive(Default, Debug)]
struct Tally {
    scenes: u32,
    pairs: u32,
    /// Truly overlapping: certain, undecided, silent.
    over: [u32; 3],
    /// No sample overlapping: certain and proved by more samples or volume,
    /// certain and unproved, undecided, silent.
    free: [u32; 4],
    refused: u32,
    unjoined: u32,
}

#[test]
fn random_pieces_about_the_fill_of_many_hosts() {
    let (n, seed) = (env("PROBE_N", 40), env("PROBE_SEED", 1));
    let only = env("PROBE_HOST", 999) as usize;
    let mut bad: Vec<String> = Vec::new();
    for h in (0..HOSTS).filter(|&h| only == 999 || h == only) {
        for round in [true, false] {
            let t0 = std::time::Instant::now();
            let mut tally = Tally::default();
            let mut kept: Option<Piece> = None;
            let r = 0.1;
            for k in 0..n {
                let mut rng = Rng(seed.wrapping_mul(1_000_003) ^ (k * 7919 + 31 * h as u64 + u64::from(round)));
                if k % 8 == 0 || kept.is_none() {
                    let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let (what, b, e) = host(&mut rng, h, r);
                        piece(&mut rng, what, b, e, round, r, 400)
                    }));
                    kept = match made {
                        Ok(Ok(p)) => Some(p),
                        Ok(Err(why)) => {
                            if k == 0 { println!("HOST {h} round {round}: {}", &why[..why.len().min(300)]); }
                            None
                        }
                        Err(_) => None,
                    };
                }
                let Some(p) = &kept else { continue };
                if p.fill.is_empty() { println!("HOST {h}: no fill"); break }
                let mut pieces = Vec::new();
                for _ in 0..1 + rng.n(3) {
                    let at = p.fill[rng.n(p.fill.len())];
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| other(&mut rng, at, round, r))) {
                        Ok(Ok(q)) => pieces.push(q),
                        _ => {}
                    }
                }
                if pieces.is_empty() { continue }
                let mut all = vec![p];
                all.extend(pieces.iter());
                tally.scenes += 1;
                let here = || format!("seed {seed} host {h} {} round {round} k {k}: {:?}", p.what, pieces.iter().map(|q| &q.what).collect::<Vec<_>>());
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| blend_all(&all, round, r)));
                let said = match got {
                    Err(_) => { bad.push(format!("PANIC {}", here())); continue }
                    Ok(Err(why)) if why.starts_with("REFUSED") => {
                        tally.refused += 1;
                        bad.push(format!("{} {}", &why[..why.len().min(400)], here()));
                        continue;
                    }
                    Ok(Err(why)) if why.starts_with("TWICE") => { bad.push(format!("{why} {}", here())); continue }
                    Ok(Err(_)) => { tally.unjoined += 1; continue }
                    Ok(Ok((said, _))) => said,
                };
                for &(a, _) in said.keys() {
                    if a != 0 { bad.push(format!("OF ANOTHER {said:?} {}", here())); }
                }
                for (j, q) in pieces.iter().enumerate() {
                    tally.pairs += 1;
                    let told = said.get(&(0, j + 1)).copied();
                    let seen = truth(p, q);
                    match (seen, told) {
                        (Some(_), Some(true)) => tally.over[0] += 1,
                        (Some(_), Some(false)) => tally.over[1] += 1,
                        (Some(x), None) => {
                            tally.over[2] += 1;
                            bad.push(format!("SILENT at {x:?} piece {j}: {}", here()));
                        }
                        (None, Some(true)) => {
                            let mut proved = deep(&mut rng, p, q, 1500).is_some();
                            let mut why = String::new();
                            if !proved {
                                let (now_, was) = (shared(now(p), now(q)), shared(&p.body, now(q)));
                                why = format!("{now_:?} {was:?}");
                                proved = matches!((now_, was), (Some(a), Some(b)) if a - b > 0.0);
                            }
                            if proved { tally.free[0] += 1 } else {
                                tally.free[1] += 1;
                                bad.push(format!("CERTAIN UNPROVED volumes {why} piece {j}: {}", here()));
                            }
                        }
                        (None, Some(false)) => tally.free[2] += 1,
                        (None, None) => {
                            tally.free[3] += 1;
                            if let Some(x) = deep(&mut rng, p, q, 300) {
                                bad.push(format!("SILENT(2) at {x:?} piece {j}: {}", here()));
                            }
                        }
                    }
                }
            }
            println!("HOST {h} round {round}: {tally:?} in {:.1} s", t0.elapsed().as_secs_f64());
        }
    }
    for b in &bad { println!("BAD {b}"); }
    println!("{} bad", bad.len());
    assert!(bad.iter().all(|b| b.starts_with("REFUSED")), "{} bad", bad.len());
}

/// One scene of the row above again (`PROBE_SEED`, `PROBE_HOST`,
/// `PROBE_ROUND`, `PROBE_K`), with what the oracle holds of each pair.
#[test]
fn one_scene_again() {
    let (seed, h) = (env("PROBE_SEED", 1), env("PROBE_HOST", 7) as usize);
    let (round, k) = (env("PROBE_ROUND", 1) == 1, env("PROBE_K", 2));
    let r = 0.1;
    let rng_at = |k: u64| Rng(seed.wrapping_mul(1_000_003) ^ (k * 7919 + 31 * h as u64 + u64::from(round)));
    // The host is made at the last multiple of 8 that made one.
    let mut p = None;
    let mut rng = rng_at(k);
    for j in (0..=k).rev().filter(|j| j % 8 == 0) {
        let mut at = rng_at(j);
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (what, b, e) = host(&mut at, h, r);
            piece(&mut at, what, b, e, round, r, 400)
        }));
        if let Ok(Ok(made)) = made {
            p = Some(made);
            if j == k { rng = at; }
            break;
        }
    }
    let p = p.unwrap();
    let mut pieces = Vec::new();
    for _ in 0..1 + rng.n(3) {
        let at = p.fill[rng.n(p.fill.len())];
        if let Ok(Ok(q)) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| other(&mut rng, at, round, r))) {
            pieces.push(q);
        }
    }
    println!("SCENE {} : {:?}", p.what, pieces.iter().map(|q| &q.what).collect::<Vec<_>>());
    for &e in &p.edges { println!("  crease {:?}", ends(&p.body, e)); }
    for (j, q) in pieces.iter().enumerate() {
        println!("  piece {j}, corners:");
        for (_, v) in now(q).vertices() { println!("    {:?}", now(q).get_point(v.point).unwrap().to_array()); }
        let more = fill_points(&mut rng, &p.body, &p.edges, now(&p), r, 20000);
        let hit: Vec<_> = more.iter().filter(|&&x| inside(now(q), one(now(q)), x) == Some(true)).collect();
        println!("    {} of {} fill points in it, as {:?}", hit.len(), more.len(), hit.first());
        println!("    shared after {:?} before {:?}", shared(now(&p), now(q)), shared(&p.body, now(q)));
        let mut all = vec![&p, q];
        println!("    alone with it: {:?}", blend_all(&all, round, r).map(|s| s.0));
        all.truncate(1);
    }
    let mut all = vec![&p];
    all.extend(pieces.iter());
    println!("  all: {:?}", blend_all(&all, round, r).map(|s| s.0));
}

/// Plain pieces beside an L's crease, their overlap with the fill known in
/// closed form: boxes square to the L, and slabs and wedges upright on it.
/// Every one of positive depth is said, and none of the others.
#[test]
fn plain_pieces_beside_a_crease_are_said() {
    let mut rng = Rng(7);
    let r = 0.5;
    let b = mix::l_prism::<f64>(1.0);
    let e = vec![mix::edge(&b, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0))];
    let mut bad = Vec::new();
    let mut n = [0; 2];
    for round in [true, false] {
        let p = piece(&mut rng, "L".into(), b.clone(), e.clone(), round, r, 0).unwrap();
        let mut each = |what: String, outline: &[(f64, f64)], z: (f64, f64), square: Option<[f64; 6]>| {
            // How far the outline comes in: the least of `x + y` over its part
            // with `x, y >= 0`, read on a grid of its own.
            let bodies = match square {
                Some([a, b, c, d, e, f]) => vec![("extruded", ring(outline, z)), ("brick", brick((a, b), (c, d), (e, f), tol()))],
                None => vec![("extruded", ring(outline, z))],
            };
            let inside = |x: f64, y: f64| {
                let k = outline.len();
                (0..k).all(|i| {
                    let (a, b) = (outline[i], outline[(i + 1) % k]);
                    (b.0 - a.0) * (y - a.1) - (b.1 - a.1) * (x - a.0) > 1e-3
                })
            };
            let g = 100;
            let mut over = false;
            for i in 0..g {
                for j in 0..g {
                    let (x, y) = (r * (i as f64 + 0.5) / g as f64, r * (j as f64 + 0.5) / g as f64);
                    let fill = if round { (r - x).hypot(r - y) > r + 1e-3 } else { x + y < r - 1e-3 };
                    over |= fill && inside(x, y);
                }
            }
            let over = over && z.0 < 1.0 - 1e-9 && z.1 > 1e-9;
            for (how, body) in bodies {
                let q = Piece { what: what.clone(), body: at_rest(&body, tol()), edges: vec![], alone: None, fill: vec![] };
                match blend_all(&[&p, &q], round, r) {
                    Ok((said, _)) => {
                        n[usize::from(over)] += 1;
                        if over && said.is_empty() {
                            let v = (shared(now(&p), &q.body), shared(&p.body, &q.body));
                            bad.push(format!("SILENT {how} {what} round {round}: volumes {v:?}"));
                        }
                    }
                    Err(why) => println!("{how} {what} round {round}: {}", &why[..why.len().min(160)]),
                }
            }
        };
        for z in [(0.25, 0.75), (-0.5, 0.5), (0.5, 1.5), (-0.5, 1.5)] {
            for x in [(-0.5, 0.05), (-0.5, 0.2), (-0.5, 1.5), (0.05, 0.2), (0.05, 1.5), (0.2, 1.5)] {
                for y in [(-0.5, 0.05), (-0.5, 0.2), (-0.5, 1.5), (0.05, 0.2), (0.05, 1.5), (0.2, 1.5)] {
                    let o = [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
                    each(format!("box {x:?} {y:?} {z:?}"), &o, z, Some([x.0, x.1, y.0, y.1, z.0, z.1]));
                }
            }
            for (a, w) in [(0.1, 0.05), (0.1, 0.8), (-0.3, 0.6), (0.3, 0.8)] {
                for l in [0.2, 1.0] {
                    for turn in [15f64, 30.0, 45.0, 60.0] {
                        let (c, s) = (turn.to_radians().cos(), turn.to_radians().sin());
                        // A slab whose near side is `a` along `(1,1)/√2` from the crease.
                        let at = (a / 2f64.sqrt(), a / 2f64.sqrt());
                        let o = [(0.0, -l), (w, -l), (w, l), (0.0, l)].map(|(u, v): (f64, f64)| (at.0 + u * c - v * s, at.1 + u * s + v * c));
                        each(format!("slab {a} {w} {l} turned {turn} {z:?}: {o:.3?}"), &o, z, None);
                    }
                }
            }
        }
    }
    for b in &bad { println!("BAD {b}"); }
    println!("{} silent; {} overlapping scenes, {} clear", bad.len(), n[1], n[0]);
    assert!(bad.is_empty());
}

/// A tall slab across the crease, through both legs as the suite's own
/// "across the corner" scene is, and through the fill between them: running
/// far past the L on one side, and far below it. The overlap that the fill
/// makes is new, whichever corner the outline starts at.
#[test]
fn a_tall_slab_across_the_corner_is_said() {
    let mut rng = Rng(7);
    let b = mix::l_prism::<f64>(1.0);
    let e = vec![mix::edge(&b, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0))];
    let mut bad = Vec::new();
    for round in [true, false] {
        let p = piece(&mut rng, "L".into(), b.clone(), e.clone(), round, 0.5, 0).unwrap();
        for (lo, hi) in [(-0.6, 0.6), (-0.6, 3.0), (-3.0, 0.6)] {
            for z in [(0.25, 0.75), (-0.5, 1.5), (-3.0, 1.2), (-0.2, 4.0)] {
                for first in 0..4 {
                    let s = 0.5f64.sqrt();
                    let o: Vec<(f64, f64)> = [(lo, 0.15), (lo, 0.1), (hi, 0.1), (hi, 0.15)].map(|(u, n): (f64, f64)| ((n - u) * s, (n + u) * s)).to_vec();
                    let o: Vec<_> = (0..4).map(|k| o[(k + first) % 4]).collect();
                    let area = |o: &[(f64, f64)]| (0..4).map(|k| o[k].0 * o[(k + 1) % 4].1 - o[k].1 * o[(k + 1) % 4].0).sum::<f64>();
                    let o = if area(&o) < 0.0 { o.into_iter().rev().collect() } else { o };
                    let q = Piece { what: String::new(), body: at_rest(&ring(&o, z), tol()), edges: vec![], alone: None, fill: vec![] };
                    let (said, _) = blend_all(&[&p, &q], round, 0.5).unwrap();
                    if said.get(&(0, 1)) != Some(&true) {
                        bad.push(format!("round {round} u ({lo}, {hi}) z {z:?} outline {o:.3?}: {said:?}, shared after {:?} before {:?}", shared(now(&p), &q.body), shared(&p.body, &q.body)));
                    }
                }
            }
        }
    }
    for b in &bad { println!("BAD {b}"); }
    assert!(bad.is_empty(), "{} of 96 unsaid", bad.len());
}

/// A large turned box that stands clear of the L and that its fill runs
/// into: silent ones, with no overlap of the two before.
#[test]
fn a_turned_box_clear_of_the_l_is_said() {
    let mut rng = Rng(env("PROBE_SEED", 1));
    let b = mix::l_prism::<f64>(1.0);
    let e = vec![mix::edge(&b, (0.0, 0.0, 0.0), (0.0, 0.0, 1.0))];
    let (mut bad, mut over) = (Vec::new(), 0);
    for round in [false, true] {
        let p = piece(&mut rng, "L".into(), b.clone(), e.clone(), round, 0.5, 4000).unwrap();
        for k in 0..env("PROBE_N", 4000) {
            let l = 1.0;
            // The box above a plane through the fill, its outward side down.
            let x = p.fill[rng.n(p.fill.len())];
            let n = Vec3::new(rng.r(0.1, 1.0), rng.r(0.1, 1.0), rng.r(0.05, 1.0)).normalize();
            let any = Vec3::new(rng.r(-1.0, 1.0), rng.r(-1.0, 1.0), rng.r(-1.0, 1.0));
            let u = n.cross(any).normalize();
            let v = n.cross(u);
            let (a, c) = (rng.r(0.0, 2.0 * l), rng.r(0.0, 2.0 * l));
            let at = Vec3::new(x[0], x[1], x[2]) - u * a - v * c;
            // Which of the box's axes the plane's normal is.
            let cols = match rng.n(3) { 0 => [u, v, n], 1 => [n, u, v], _ => [v, n, u] };
            let q = brick((0.0, 2.0 * l), (0.0, 2.0 * l), (0.0, 2.0 * l), tol());
            let q = if k % 2 == 0 { q } else { ring(&[(0.0, 0.0), (2.0 * l, 0.0), (2.0 * l, 2.0 * l), (0.0, 2.0 * l)], (0.0, 2.0 * l)) };
            let map = Affine3::from_parts(geom_core::Mat3::from_cols(cols[0], cols[1], cols[2]), at);
            let Ok(m) = geom_core::test_support::admitted(&map, tol()) else { continue };
            let q = at_rest(&moved(&q, &m), tol());
            // Clear of the L by separation: sampled corners are not enough, so
            // the boolean says it, on the scenes that are silent alone.
            let q = Piece { what: String::new(), body: q, edges: vec![], alone: None, fill: vec![] };
            if truth(&p, &q).is_none() { continue }
            over += 1;
            let Ok((said, _)) = blend_all(&[&p, &q], round, 0.5) else { continue };
            if said.is_empty() {
                let (after, before) = (shared(now(&p), &q.body), shared(&p.body, &q.body));
                if before == Some(0.0) {
                    bad.push(format!("round {round} {} columns {:.4?} at {at:.4?}: shared after {after:?} before {before:?}", if k % 2 == 0 { "brick" } else { "extruded" }, cols));
                }
            }
        }
    }
    for b in &bad { println!("BAD {b}"); }
    println!("{} silent of {over} overlapping", bad.len());
    assert!(bad.is_empty());
}

/// Small cubes all through what a turn of two concave base edges adds, its
/// mitre too, at plan angles sharp and blunt: each is wholly in the added
/// material, by all 8 corners read in the piece blended alone and out of it
/// before, and each is to be said.
#[test]
fn small_cubes_in_a_turns_mitre_are_said() {
    let mut bad = Vec::new();
    for phi in [0.95, 1.024, 1.3, 1.5707963267948966, 2.0] {
        for round in [false, true] {
            let mut rng = Rng(11);
            let (b, e) = mix::inset_at::<f64>(phi);
            let Ok(p) = piece(&mut rng, "turn".into(), b, e[1..].to_vec(), round, 0.1, 4000) else {
                println!("phi {phi} round {round}: not built alone");
                continue;
            };
            let (mut n, mut silent, mut far) = (0, 0, Vec::new());
            for x in p.fill.iter().step_by(env("PROBE_STEP", 60) as usize) {
                let h = 0.002;
                let c = [-h, h];
                let all = c.iter().all(|a| c.iter().all(|b| c.iter().all(|d| {
                    let at = Point3::new(x[0] + a, x[1] + b, x[2] + d);
                    topo::point_in_solid(now(&p), at, band(), tol()) == Ok(topo::SolidContainment::In)
                        && topo::point_in_solid(&p.body, at, band(), tol()) == Ok(topo::SolidContainment::Out)
                })));
                if !all { continue }
                let q = at_rest(&brick::<f64>((x[0] - h, x[0] + h), (x[1] - h, x[1] + h), (x[2] - h, x[2] + h), tol()), tol());
                let q = Piece { what: String::new(), body: q, edges: vec![], alone: None, fill: vec![] };
                let Ok((said, _)) = blend_all(&[&p, &q], round, 0.1) else { continue };
                n += 1;
                if said.is_empty() { silent += 1; far.push(*x); }
            }
            println!("phi {phi} round {round}: {silent} silent of {n}; {:.3?}", far.first());
            if silent > 0 { bad.push((phi, round, silent, n)); }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
