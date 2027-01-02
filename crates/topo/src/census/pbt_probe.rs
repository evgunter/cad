#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use test_utils::fuzz;

fn unit(a: Vec3<f64>) -> Vec3<f64> {
    a.normalize()
}

struct Built {
    body: Body<f64>,
    face: FaceKey,
    corner: VertexKey,
    sides: Vec<EdgeKey>,
    edge: EdgeKey,
}

/// profile about (0,0) first corner; E through `at` along `along`
fn build(
    profile: &[(f64, f64)],
    h: f64,
    (from, to): (Point3<f64>, Point3<f64>),
    (b, c): (Vec3<f64>, Vec3<f64>),
    turn: impl Fn(Point3<f64>) -> Point3<f64> + Copy,
) -> Built {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let a = prism_ops(
        &mut body,
        profile,
        (-h, 0.0),
        |x, y, z| turn(Point3::new(x, y, z)),
        FaceGeometry::Certified,
        tol,
    );
    let u = to - from;
    let (b, c) = if u.cross(b).dot(c) > 0.0 {
        (b, c)
    } else {
        (c, b)
    };
    let other = prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| turn(from + u * x + b * y + c * z),
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let face = a.seed.face;
    let edge = other.chain[0].edge;
    let corner = a.struts[0].vertex;
    let sides = a.sides.iter().map(|s| s.edge).collect();
    Built {
        body,
        face,
        corner,
        sides,
        edge,
    }
}

fn census(b: &Built, records: &[(crate::Cell, crate::Cell)]) -> Result<(), Vec<ValidationError>> {
    let mut r = ContactRecords::default();
    for &(x, y) in records {
        r.push(crate::Cited::new(
            crate::Contact::of(x, y).unwrap(),
            crate::Cites::decided(0),
        ));
    }
    crate::validate_pseudomanifold(&b.body, &r, Tol::witness()).map(|_| ())
}

/// Whether the boundary's meeting takes a crossing the door refuses.
fn taken(b: &Built, band: Band) -> Option<bool> {
    let geo = snapshot(&b.body);
    let e = geo.edges.iter().find(|e| e.key == b.edge).unwrap();
    let f = geo.faces.iter().find(|f| f.key == b.face).unwrap();
    let r = [e.p0, e.p1].map(|p| geom::plane_offset(f.origin, f.normal, p));
    if r[0] * r[1] > 0.0 || r.iter().any(|r| r.abs() < band.escalate()) {
        return None;
    }
    let t = pierce_span(e, f, r, band, &mut Vec::<Indeterminate>::new())??;
    let q = e.p0 + e.dir.get() * (t * e.len);
    let mut no = PairFindings::stand_in();
    if contain(&b.body, f.plane(), q, band, &mut no).is_some() {
        return Some(false);
    }
    Some(meets_boundary_on_plane(&b.body, &geo, e, f, band, &mut no))
}

/// The touch analysis' reading of the one touch, whatever the gate does.
fn sides(body: &Body<f64>, site: TouchSite, band: Band) -> String {
    let geo = snapshot(body);
    let mut ties = Ties::default();
    if let TouchSite::VertexOnEdge(v, e) = site {
        ties.ve.push((v, e));
    }
    format!("{:?}", site.verdict(body, &geo, &ties, band))
}

#[test]

fn probe() {
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, kk) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("pierce_beside_touch_probe");
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    let n: usize = std::env::var("N").map_or(2000, |n| n.parse().unwrap());
    for _ in 0..n {
        let lg = |rng: &mut fuzz::Rng, lo: f64, hi: f64| 10f64.powf(rng.range(lo, hi));
        let at_side = rng.below(2) == 0;
        let delta = lg(&mut rng, -4.0, -0.02) * eps * if rng.below(2) == 0 { 1.0 } else { -1.0 };
        let g = rng.range(1.05, 0.98 * kk / eps) * eps;
        let sin = delta.abs() / g;
        let cos = (1.0 - sin * sin).sqrt();
        let short = rng.below(3) == 0;
        let len = |rng: &mut fuzz::Rng| {
            if short {
                lg(rng, -4.0, 0.3)
            } else {
                rng.range(0.3, 2.0)
            }
        };
        let open = rng.range(0.3, 2.9);
        let (la, lb) = (len(&mut rng), len(&mut rng));
        // corner sector from 0 to `open`
        let profile: Vec<(f64, f64)> =
            vec![(0.0, 0.0), (la, 0.0), (lb * open.cos(), lb * open.sin())];
        let h = len(&mut rng);
        let dives = rng.below(4) != 0;
        let (x, az) = if at_side {
            let x = la * rng.range(0.2, 0.8);
            (Point3::new(x, 0.0, 0.0), rng.range(0.1, 3.0))
        } else if dives {
            (Point3::origin(), open * rng.range(0.1, 0.9))
        } else {
            // both ways outside the corner
            (
                Point3::origin(),
                open + (std::f64::consts::PI - open) * rng.range(0.1, 0.9),
            )
        };
        let d = Vec3::new(az.cos() * cos, az.sin() * cos, -sin);
        let foot = x + Vec3::new(0.0, 0.0, delta);
        let (back, fwd) = (len(&mut rng), len(&mut rng));
        let ends = (foot + d * -back, foot + d * fwd);
        // wedge
        let side = unit(d.cross(Vec3::new(0.0, 0.0, 1.0)));
        let up = side.cross(d);
        let r1 = rng.range(0.1, 2.0);
        let r2 = r1 + rng.range(0.3, 2.5_f64.min(3.04 - r1).max(0.31));
        let ray = |r: f64, l: f64, lean: f64| (side * r.cos() + up * r.sin() + unit(d) * lean) * l;
        let (l1, l2) = (len(&mut rng), len(&mut rng));
        let (b, c) = (
            ray(r1, l1, rng.range(-0.5, 0.5)),
            ray(r2, l2, rng.range(-0.5, 0.5)),
        );
        let (a1, a2) = if rng.below(2) == 0 {
            (0.0, 0.0)
        } else {
            (rng.range(0.0, 6.0), rng.range(0.0, 6.0))
        };
        let turn = move |p: Point3<f64>| {
            let (c1, s1, c2, s2) = (a1.cos(), a1.sin(), a2.cos(), a2.sin());
            let (x1, z1) = (c1 * p.x - s1 * p.z, s1 * p.x + c1 * p.z);
            Point3::new(x1, c2 * p.y - s2 * z1, s2 * p.y + c2 * z1)
        };
        // depth of E in A
        let mut planes: Vec<(Point3<f64>, Vec3<f64>)> = vec![
            (Point3::origin(), Vec3::new(0.0, 0.0, 1.0)),
            (Point3::new(0.0, 0.0, -h), Vec3::new(0.0, 0.0, -1.0)),
        ];
        for i in 0..3 {
            let (p, q) = (profile[i], profile[(i + 1) % 3]);
            let n = unit(Vec3::new(q.1 - p.1, p.0 - q.0, 0.0));
            planes.push((Point3::new(p.0, p.1, 0.0), n));
        }
        let mut depth: f64 = f64::MIN;
        for i in 0..=4000 {
            // log-spaced along forward
            let s = fwd * 10f64.powf(-8.0 * (1.0 - f64::from(i) / 4000.0));
            let p = foot + d * s;
            let m = planes
                .iter()
                .map(|&(o, n)| (o - p).dot(n))
                .fold(f64::MAX, f64::min);
            depth = depth.max(m);
        }
        let made = std::panic::catch_unwind(|| build(&profile, h, ends, (b, c), turn));
        let Ok(made) = made else {
            *count.entry("unbuilt".into()).or_default() += 1;
            continue;
        };
        let t = taken(&made, band);
        {
            let site = if at_side {
                TouchSite::EdgeCross(made.sides[0], made.edge)
            } else {
                TouchSite::VertexOnEdge(made.corner, made.edge)
            };
            let deep = if depth > kk {
                "deep"
            } else if depth > eps {
                "gap"
            } else if depth > 0.0 {
                "thin"
            } else {
                "out"
            };
            let say = sides(&made.body, site, band);
            if deep == "deep" && !say.contains("Crossing") {
                eprintln!(
                    "SIDES {say} side={at_side} taken={t:?} depth/ε={:e} δ/ε={:e} sin={sin:e} la={la:e} lb={lb:e} open={open} h={h:e} back={back:e} fwd={fwd:e} l1={l1:e} l2={l2:e} r=({r1},{r2}) az={az}",
                    depth / eps,
                    delta / eps
                );
            }
            *count
                .entry(format!(
                    "SIDES {} {deep} short={short} taken={t:?}: {say}",
                    if at_side { "side" } else { "corner" }
                ))
                .or_default() += 1;
        }
        if std::env::var_os("SIDESONLY").is_some() {
            continue;
        }
        let (v, e) = (
            crate::Cell::Vertex(made.corner),
            crate::Cell::Edge(made.edge),
        );
        let rec = if at_side {
            (crate::Cell::Edge(made.sides[0]), e)
        } else {
            (v, e)
        };
        for (name, recs) in [("bare", vec![]), ("recorded", vec![rec])] {
            let got = census(&made, &recs);
            let kinds = match &got {
                Ok(()) => "PASS".to_string(),
                Err(es) => {
                    let mut k: Vec<String> = es
                        .iter()
                        .map(|e| {
                            let s = format!("{e:?}");
                            let s = s.split([' ', '{']).next().unwrap().to_string();
                            if let ValidationError::UnrecordedContact { contact, .. } = e {
                                let c = format!("{contact:?}");
                                format!("Unrec:{}", c.split([' ', '{']).next().unwrap())
                            } else {
                                s
                            }
                        })
                        .collect();
                    k.sort();
                    k.dedup();
                    k.join("+")
                }
            };
            let deep = if depth > kk {
                "deep"
            } else if depth > eps {
                "gap"
            } else if depth > 0.0 {
                "thin"
            } else {
                "out"
            };
            let key = format!(
                "{} {deep} taken={t:?} {name}: {}",
                if at_side { "side" } else { "corner" },
                if std::env::var("KINDS").is_ok() {
                    kinds.clone()
                } else if got.is_ok() {
                    "PASS".into()
                } else {
                    "refused".into()
                }
            );
            *count.entry(key).or_default() += 1;
            if got.is_ok() && depth > kk && shown < 12 {
                shown += 1;
                eprintln!(
                    "PASSES {name} side={at_side} taken={t:?} depth/ε={:e} δ/ε={:e} sin={sin:e} g/ε={} la={la:e} lb={lb:e} open={open} h={h:e} back={back:e} fwd={fwd:e} l1={l1:e} l2={l2:e} r=({r1},{r2}) az={az}",
                    depth / eps,
                    delta / eps,
                    g / eps
                );
            }
        }
    }
    for (k, n) in count {
        eprintln!("{n:6} {k}");
    }
    panic!("counted");
}

/// A triangular prism under `z = 0` and a frustum sunk into its top, whose
/// three edges run from `apex` through `through` (points near the top's
/// corners or sides), between the levels `low` and `high`.
fn sunk(
    tri: [(f64, f64); 3],
    h: f64,
    apex: Point3<f64>,
    through: [Point3<f64>; 3],
    (low, high): (f64, f64),
    turn: impl Fn(Point3<f64>) -> Point3<f64> + Copy,
) -> (
    Body<f64>,
    FaceKey,
    [VertexKey; 3],
    [EdgeKey; 3],
    [EdgeKey; 3],
    [FaceKey; 3],
) {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let a = prism_ops(
        &mut body,
        &tri,
        (-h, 0.0),
        |x, y, z| turn(Point3::new(x, y, z)),
        FaceGeometry::Certified,
        tol,
    );
    let at = |x: f64, y: f64, z: f64| {
        let p = through.iter().find(|p| p.x == x && p.y == y).unwrap();
        let level = if z == 0.0 { low } else { high };
        turn(apex + (*p - apex) * ((level - apex.z) / (p.z - apex.z)))
    };
    let b = prism_ops(
        &mut body,
        &through.map(|p| (p.x, p.y)),
        (0.0, 1.0),
        at,
        FaceGeometry::Certified,
        tol,
    );
    describe_as_intersections(&mut body, tol);
    let of = |i: usize| a.struts[i].vertex;
    (
        body,
        a.seed.face,
        [of(0), of(1), of(2)],
        [a.sides[0].edge, a.sides[1].edge, a.sides[2].edge],
        [b.struts[0].edge, b.struts[1].edge, b.struts[2].edge],
        [b.sides[0].face, b.sides[1].face, b.sides[2].face],
    )
}

#[test]

fn probe_sunk() {
    use crate::Cell;
    let band = Band::linear(Tol::witness()).unwrap();
    let (eps, kk) = (band.zero(), band.escalate());
    let mut rng = fuzz::start("pierce_beside_touch_sunk");
    let mut count = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = 0;
    let n: usize = std::env::var("N").map_or(1000, |n| n.parse().unwrap());
    for _ in 0..n {
        let lg = |rng: &mut fuzz::Rng, lo: f64, hi: f64| 10f64.powf(rng.range(lo, hi));
        let size = if rng.below(3) == 0 {
            lg(&mut rng, -3.0, 0.5)
        } else {
            1.0
        };
        let at_side = rng.below(2) == 0;
        let tri = [
            (0.0, 0.0),
            (size * rng.range(0.5, 1.5), 0.0),
            (size * rng.range(-0.2, 1.2), size * rng.range(0.5, 1.5)),
        ];
        // apex depth: from 30ε up
        let depth = lg(&mut rng, (30.0 * eps / size).log10(), 0.3) * size;
        let h = depth * rng.range(1.2, 3.0) + rng.range(0.0, 1.0) * size;
        let w = [
            rng.range(0.2, 1.0),
            rng.range(0.2, 1.0),
            rng.range(0.2, 1.0),
        ];
        let s: f64 = w.iter().sum();
        let c = (
            (0..3).map(|i| tri[i].0 * w[i]).sum::<f64>() / s,
            (0..3).map(|i| tri[i].1 * w[i]).sum::<f64>() / s,
        );
        let apex = Point3::new(c.0, c.1, -depth);
        let through = [0, 1, 2].map(|i| {
            let (p, q) = (tri[i], tri[(i + 1) % 3]);
            let t = if at_side { rng.range(0.3, 0.7) } else { 0.0 };
            let (x, y) = (p.0 + (q.0 - p.0) * t, p.1 + (q.1 - p.1) * t);
            let run = ((x - c.0).powi(2) + (y - c.1).powi(2)).sqrt();
            let sin = depth / (run * run + depth * depth).sqrt();
            let g = rng.range(1.05, 0.98 * kk / eps) * eps;
            let delta = (sin * g).min(0.98 * eps) * if rng.below(2) == 0 { 1.0 } else { -1.0 };
            Point3::new(
                x,
                y,
                if std::env::var_os("D0").is_some() {
                    0.0
                } else {
                    delta
                },
            )
        });
        let low = -depth * rng.range(0.1, 0.95);
        let high = depth * lg(&mut rng, -1.0, 1.0);
        if -low <= 1.5 * kk || high <= 1.5 * kk {
            *count.entry("shallow".into()).or_default() += 1;
            continue;
        }
        let (a1, a2) = if rng.below(2) == 0 {
            (0.0, 0.0)
        } else {
            (rng.range(0.0, 6.0), rng.range(0.0, 6.0))
        };
        let turn = move |p: Point3<f64>| {
            let (c1, s1, c2, s2) = (a1.cos(), a1.sin(), a2.cos(), a2.sin());
            let (x1, z1) = (c1 * p.x - s1 * p.z, s1 * p.x + c1 * p.z);
            Point3::new(x1, c2 * p.y - s2 * z1, s2 * p.y + c2 * z1)
        };
        let made = std::panic::catch_unwind(|| sunk(tri, h, apex, through, (low, high), turn));
        let Ok((body, face, vs, ts, es, fs)) = made else {
            *count.entry("unbuilt".into()).or_default() += 1;
            continue;
        };
        let mut took = 0;
        for i in 0..3 {
            let b = Built {
                body: body.clone(),
                face,
                corner: vs[i],
                sides: vec![],
                edge: es[i],
            };
            took += usize::from(taken(&b, band) == Some(true));
        }
        for i in 0..3 {
            let site = if at_side {
                TouchSite::EdgeCross(ts[i], es[i])
            } else {
                TouchSite::VertexOnEdge(vs[i], es[i])
            };
            *count
                .entry(format!(
                    "SIDES sunk {}: {}",
                    if at_side { "side" } else { "corner" },
                    sides(&body, site, band)
                ))
                .or_default() += 1;
        }
        let mut recs = Vec::new();
        for i in 0..3 {
            if at_side {
                recs.push((Cell::Edge(ts[i]), Cell::Edge(es[i])));
            } else {
                recs.push((Cell::Vertex(vs[i]), Cell::Edge(es[i])));
                recs.push((Cell::Edge(ts[i]), Cell::Face(fs[i])));
            }
        }
        let b = Built {
            body,
            face,
            corner: vs[0],
            sides: vec![],
            edge: es[0],
        };
        for (name, recs) in [
            ("bare", vec![]),
            (
                "touches",
                recs.iter()
                    .copied()
                    .filter(|r| !matches!(r.1, Cell::Face(_)))
                    .collect::<Vec<_>>(),
            ),
            ("all", recs),
        ] {
            let got = census(&b, &recs);
            let kinds = match &got {
                Ok(()) => "PASS".to_string(),
                Err(es) => {
                    let mut k: Vec<String> = es
                        .iter()
                        .map(|e| {
                            let s = format!("{e:?}");
                            let s = s.split([' ', '{']).next().unwrap().to_string();
                            if let ValidationError::UnrecordedContact { contact, .. } = e {
                                let c = format!("{contact:?}");
                                format!("Unrec:{}", c.split([' ', '{']).next().unwrap())
                            } else {
                                s
                            }
                        })
                        .collect();
                    k.sort();
                    k.dedup();
                    k.join("+")
                }
            };
            *count
                .entry(format!(
                    "{} took={took} {name}: {kinds}",
                    if at_side { "side" } else { "corner" }
                ))
                .or_default() += 1;
            let odd = !kinds.contains("TouchInterference")
                && !kinds.contains("Pierce")
                && !kinds.contains("InstanceInterference")
                && name == "all";
            if (got.is_ok() && shown < 2) || (odd && shown < 6) {
                shown += 1;
                eprintln!(
                    "{} {name} took={took} side={at_side} size={size:e} depth/ε={:e} low={low:e} high={high:e} h={h:e} θ~{:e}",
                    if got.is_ok() { "PASSES" } else { "ODD" },
                    depth / eps,
                    depth / size
                );
                if let Err(es) = &got {
                    for e in es {
                        let s = format!("{e:?}");
                        eprintln!("   {}", &s[..s.len().min(420)]);
                    }
                }
            }
        }
    }
    for (k, n) in count {
        eprintln!("{n:6} {k}");
    }
    panic!("counted");
}
