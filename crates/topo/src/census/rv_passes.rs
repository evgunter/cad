//! A review's oracle for a face's cone at a point its boundary passes often,
//! from the angles alone.
use super::*;
use crate::euler::MevSite;
use geom_core::Tol;

struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 = (self.0)
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
}

/// Stretches held, counterclockwise in degrees, and the struts inside them.
#[derive(Clone, Debug)]
struct Held {
    on: Vec<(f64, f64)>,
    struts: Vec<f64>,
}

fn struts(r: &mut R, on: &[(f64, f64)]) -> Vec<f64> {
    let mut out = Vec::new();
    for &(lo, hi) in on {
        if hi - lo > 1.0 {
            for _ in 0..[0, 0, 1, 2][r.n(4)] {
                out.push(lo + (hi - lo) * (0.1 + 0.8 * r.f()));
            }
        }
    }
    out
}

fn random(r: &mut R, near: &[f64], hair: f64) -> Held {
    let n = 1 + r.n(5);
    loop {
        let mut at: Vec<f64> = (0..2 * n)
            .map(|_| match r.n(5) {
                0 if !near.is_empty() => near[r.n(near.len())],
                1 if !near.is_empty() => {
                    near[r.n(near.len())] + hair * [-30.0, 30.0, 300.0, -300.0, 0.1, -0.1][r.n(6)]
                }
                2 => 15.0 * r.n(24) as f64,
                _ => 360.0 * r.f(),
            })
            .map(|a| a.rem_euclid(360.0))
            .collect();
        at.sort_by(f64::total_cmp);
        let gap = |i: usize| (at[(i + 1) % (2 * n)] - at[i]).rem_euclid(360.0);
        if at.windows(2).any(|w| w[0] >= w[1]) || (0..2 * n).any(|i| gap(i) < 20.0 * hair) {
            continue;
        }
        let odd = r.n(2);
        let on: Vec<_> = (0..n)
            .map(|k| {
                let i = (2 * k + odd) % (2 * n);
                (at[i], at[i] + gap(i))
            })
            .collect();
        let struts = struts(r, &on);
        return Held { on, struts };
    }
}

/// A shape that shares nothing with `x`: stretches of its gaps, whose ends
/// are often the gaps' own, or a hair inside.
fn beside(r: &mut R, x: &Held, hair: f64) -> Held {
    loop {
        let mut on = Vec::new();
        for (i, s) in x.on.iter().enumerate() {
            let next = x.on[(i + 1) % x.on.len()].0;
            let wide = (next - s.1).rem_euclid(360.0);
            if wide < 100.0 * hair || r.n(4) == 0 {
                continue;
            }
            let inset = |r: &mut R| match r.n(4) {
                0 | 1 => 0.0,
                2 => 30.0 * hair,
                _ => 0.3 * wide * r.f(),
            };
            let (lo, hi) = (s.1 + inset(r), s.1 + wide - inset(r));
            if r.n(3) == 0 && hi - lo > 1.0 {
                let (a, b) = (lo + 0.4 * (hi - lo), lo + 0.6 * (hi - lo));
                on.extend([(lo, a), (b, hi)]);
            } else if hi - lo > 20.0 * hair {
                on.push((lo, hi));
            }
        }
        if !on.is_empty() {
            let struts = struts(r, &on);
            return Held { on, struts };
        }
    }
}

/// The widest stretch of `x` and `y` in common.
fn common(x: &Held, y: &Held) -> f64 {
    let mut most = 0.0_f64;
    for a in &x.on {
        for b in &y.on {
            for turn in [-1080.0, -720.0, -360.0, 0.0, 360.0, 720.0, 1080.0] {
                most = most.max(a.1.min(b.1 + turn) - a.0.max(b.0 + turn));
            }
        }
    }
    most
}

fn draw(r: &mut R, hair: f64) -> (Held, Held) {
    let x = random(r, &[], hair);
    let ends = x.on.iter().flat_map(|s| [s.0, s.1]);
    let near: Vec<f64> = ends.chain(x.struts.iter().copied()).collect();
    let y = if r.n(2) == 0 {
        beside(r, &x, hair)
    } else {
        random(r, &near, hair)
    };
    if r.n(2) == 0 { (x, y) } else { (y, x) }
}

fn word(said: Option<bool>, wide: f64) -> &'static str {
    match said {
        Some(false) if wide > 1.01 => "WRONG none",
        Some(true) if wide < 0.99 => "WRONG some",
        Some(false) => "none",
        Some(true) => "some",
        None if wide > 20.0 => "unread, though wide",
        None if wide < 0.5 => "unread, though none",
        None => "unread, in band",
    }
}

fn seed() -> R {
    R(std::env::var("RV_SEED").map_or(11, |s| s.parse().unwrap()) * 7907)
}
fn count(n: usize) -> usize {
    std::env::var("RV_N").map_or(n, |s| s.parse().unwrap())
}

/// The bounds alone, as lines: no fixture stands between.
#[test]
fn rv_bounds_against_the_angles() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let body = Body::<f64>::new();
    let geo = snapshot(&body);
    let reach = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
    let hair = band.zero().to_degrees();
    let ray = |deg: f64| {
        let (sin, cos) = deg.to_radians().sin_cos();
        let dir = UnitVec3::squared(Vec3::new(cos, sin, 0.0));
        Ray {
            side: crate::validate::WedgeSide::along(dir, reach),
            runs: Runs::Line(Point3::new(0.0, 0.0, 0.0), dir),
            ahead: true,
        }
    };
    let cone = |h: &Held, r: &mut R| {
        let mut from: Vec<_> = h.on.iter().map(|s| ray(s.0)).collect();
        let mut to: Vec<_> = h.on.iter().map(|s| ray(s.1)).collect();
        for list in [&mut from, &mut to] {
            for i in (1..list.len()).rev() {
                list.swap(i, r.n(i + 1));
            }
        }
        Cone::Sectors { from, to }
    };
    let mut r = seed();
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();
    for k in 0..count(6_000) {
        let (x, y) = draw(&mut r, hair);
        let leaving = RayReader {
            body: &body,
            geo: &geo,
            axis: Vec3::new(0.0, 0.0, 1.0),
            angles: Angles::Asked,
            band,
            escalated: core::cell::Cell::default(),
        };
        let (cx, cy) = (cone(&x, &mut r), cone(&y, &mut r));
        let wide = common(&x, &y) / hair;
        for (a, b) in [(&cx, &cy), (&cy, &cx)] {
            let mut errs = Vec::<Indeterminate>::new();
            let said = a.some_sector(|p| b.some_sector(|q| leaving.corners_meet(p, q, &mut errs)));
            let word = word(said.ok(), wide);
            *tally.entry(word).or_default() += 1;
            if word.starts_with("WRONG") {
                println!("{word} {k} wide {wide}: {x:?} {y:?}");
            }
        }
    }
    println!("BOUNDS {tally:?}");
    assert!(!tally.keys().any(|w| w.starts_with("WRONG")));
}

/// `h` as a prism's outline, its passes of the origin made one point, and its
/// struts grown into the top (or the foot) from there: petals, or one outline
/// with a notch for each gap but one.
fn standing(
    h: &Held,
    z: (f64, f64),
    top: bool,
    notched: bool,
    tol: Tol,
) -> (Body<f64>, FaceKey, VertexKey, Vec<VertexKey>) {
    let o = (0.0, 0.0);
    let out = |deg: f64, r: f64| (r * deg.to_radians().cos(), r * deg.to_radians().sin());
    let round = |lo: f64, hi: f64| {
        let n = ((hi - lo) / 50.0).ceil().max(1.0);
        (0..=n as usize).map(move |i| out(lo + (hi - lo) * i as f64 / n, 1.0))
    };
    let mut ring = vec![o];
    let n = h.on.len();
    if notched && n > 1 {
        let first = h.on[0].0;
        let last = first + (h.on[n - 1].1 - first).rem_euclid(360.0);
        ring.extend(round(first, last));
        for i in 0..n - 1 {
            ring.extend([o, out(h.on[i + 1].0, 0.4), out(h.on[i].1, 0.4)]);
        }
    } else {
        for (i, s) in h.on.iter().enumerate() {
            if i > 0 {
                ring.push(o);
            }
            ring.extend(round(s.0, s.1));
        }
    }
    let prism = crate::test_support_fixtures::prism_z::<f64>(&ring, z.0, z.1, tol);
    let mut body = prism.body;
    let at: Vec<usize> = (0..ring.len()).filter(|&i| ring[i] == o).collect();
    for vs in [&prism.bottom, &prism.top] {
        let keep = body.get_vertex(vs[at[0]]).unwrap().point;
        for &i in &at[1..] {
            let gone = body.get_vertex(vs[i]).unwrap().point;
            body.vertices.get_mut(vs[i]).unwrap().point = keep;
            body.points.remove(gone);
        }
    }
    let (face, tip, height) = if top {
        (prism.top_face, prism.top[at[0]], z.1)
    } else {
        (prism.bottom_face, prism.bottom[at[0]], z.0)
    };
    let mut tips = Vec::new();
    for &s in &h.struts {
        let he = (body.proven_face(face).half_edges().iter().copied())
            .find(|&he| body.half_edges.get(he).unwrap().start == tip)
            .unwrap();
        let (x, y) = out(s, 0.3);
        let site = MevSite::Fan { he1: he, he2: he };
        let grown = body.mev_line(site, Point3::new(x, y, height), tol).unwrap();
        tips.push(grown.vertex);
    }
    (body, face, tip, tips)
}

/// Whole faces of bodies, struts among their edges, through `face_cone` and
/// `cones_meet`, and a line through the point against each.
#[test]
fn rv_faces_against_the_angles() {
    use FaceContainment::OnVertex;
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let hair = band.zero().to_degrees() / 0.3;
    let mut r = seed();
    let mut tally = std::collections::BTreeMap::<&str, usize>::new();
    let begun = std::time::Instant::now();
    for k in 0..count(1_500) {
        if begun.elapsed().as_secs() > 80 {
            println!("STOPPED at {k}");
            break;
        }
        let (x, y) = draw(&mut r, hair);
        let same = r.n(2) == 0;
        let (nx, ny) = (r.n(2) == 0, r.n(2) == 0);
        let made = std::panic::catch_unwind(|| {
            let (mut body, fx, vx, tips) = standing(&x, (0.0, 1.0), true, nx, tol);
            let z = if same { (0.0, 1.0) } else { (1.0, 2.0) };
            let (other, fy, vy, _) = standing(&y, z, same, ny, tol);
            let keys = crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
            let on_y = (keys.face(fy).unwrap(), OnVertex(keys.vertex(vy).unwrap()));
            (body, (fx, OnVertex(vx)), on_y, tips)
        });
        let Ok((body, on_x, on_y, tips)) = made else {
            *tally.entry("no fixture").or_default() += 1;
            continue;
        };
        let geo = snapshot(&body);
        let q = Point3::new(0.0, 0.0, 1.0);
        let facing = if same { Facing::Same } else { Facing::Opposite };
        let wide = common(&x, &y) / hair;
        for pair in [[on_x, on_y], [on_y, on_x]] {
            let axis = crate::face_normal::face_outward_normal(&body, pair[0].0).unwrap();
            let mut read = PairFindings::stand_in();
            let at = (q, Angles::Asked);
            let said = cones_meet(&body, &geo, pair, at, axis.vec(), facing, band, &mut read);
            let word = word(said.ok(), wide);
            *tally.entry(word).or_default() += 1;
            if word.starts_with("WRONG") || word.contains("though") {
                println!("{word} {k} wide {wide} {facing:?}: {x:?} {y:?}");
            }
        }
        for tip in tips {
            let p = geo.vmap[&tip];
            let full = matches!(
                face_cone(&body, &geo, on_x.0, OnVertex(tip), p, band),
                Ok(Cone::Full)
            );
            *tally
                .entry(if full { "tip full" } else { "WRONG tip" })
                .or_default() += 1;
        }
        // Lines: along each strut, along a bound, and anywhere.
        let Ok(cone) = face_cone(&body, &geo, on_x.0, on_x.1, q, band) else {
            *tally.entry("WRONG no cone").or_default() += 1;
            continue;
        };
        let mut lines = x.struts.clone();
        lines.extend([x.on[0].0, x.on[0].1, 360.0 * r.f()]);
        for d in lines {
            let (sin, cos) = d.to_radians().sin_cos();
            let line = UnitVec3::squared(Vec3::new(cos, sin, 0.0));
            let said = cone.some_sector(|w| {
                let leaving = RayReader {
                    body: &body,
                    geo: &geo,
                    axis: Vec3::new(0.0, 0.0, 1.0),
                    angles: Angles::Asked,
                    band,
                    escalated: core::cell::Cell::default(),
                };
                let d = Ray {
                    side: crate::validate::WedgeSide::along_side(
                        line,
                        w.from.side.reach().unplaced(),
                    ),
                    runs: Runs::Line(q, line),
                    ahead: true,
                };
                leaving.holds(w, d, &mut PairFindings::stand_in())
            });
            let deep = (x.on.iter())
                .flat_map(|s| {
                    [-720.0, -360.0, 0.0, 360.0, 720.0].map(|t| (d + t - s.0).min(s.1 - d - t))
                })
                .fold(f64::NEG_INFINITY, f64::max)
                / hair;
            let word = match said {
                Ok(false) if deep > 5.0 => "WRONG line out",
                Ok(true) if deep < -0.01 => "WRONG line in",
                Ok(true) => "line in",
                Ok(false) => "line out",
                Err(_) => "line unread",
            };
            *tally.entry(word).or_default() += 1;
            if word.starts_with("WRONG") {
                println!("{word} {k} d {d} deep {deep}: {x:?}");
            }
        }
    }
    println!("FACES {tally:?} in {:?}", begun.elapsed());
    assert!(!tally.keys().any(|w| w.starts_with("WRONG")));
}

/// A drum lies against a slab's side along its own seam, and then along
/// another line of its wall: is the touch where that line ends on the rim in
/// the closure of what the two share?
#[test]
fn rv_a_line_contact_along_a_seam_reaches_the_seams_end() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut wrong = 0;
    for turn in [0.0_f64, 1.0] {
        let (sin, cos) = turn.sin_cos();
        let (run, into) = ((-sin, cos), (cos, sin));
        let at = |t: f64, d: f64| (cos + run.0 * t + into.0 * d, sin + run.1 * t + into.1 * d);
        let section = [at(-1.0, 0.0), at(-1.0, 0.5), at(1.0, 0.5), at(1.0, 0.0)];
        let mut body = crate::test_support_fixtures::prism_z::<f64>(&section, -0.5, 2.0, tol).body;
        let slab: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
        let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 1.0, tol);
        crate::instance::graft_disjoint(&mut body, &drum).unwrap();
        let geo = snapshot(&body);
        let q = Point3::new(cos, sin, 0.0);
        let wall = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| matches!(body.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .unwrap();
        let side = slab
            .into_iter()
            .find(|&f| {
                let n = crate::face_normal::face_outward_normal(&body, f)
                    .unwrap()
                    .vec();
                (n.x + cos).abs() + (n.y + sin).abs() < 1e-9
            })
            .unwrap();
        for pair in [(wall, side), (side, wall)] {
            let cells = (EntityId::Face(pair.0), EntityId::Face(pair.1));
            let mut errors = PairFindings::of(cells.0, cells.1);
            let read =
                in_overlap_closure(&body, &geo, pair, cells, Spot::Corner(q), band, &mut errors);
            println!("SEAM turn {turn}: {read:?} {errors:?}");
            wrong += usize::from(read != Some(true));
        }
    }
    assert_eq!(wrong, 0, "readings that miss the end of the contact line");
}
