//! Review probe: pairs of trims of one wall whose shared cells are known
//! by construction, over the kinds of surface that wrap.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

#[path = "common/mod.rs"]
mod common;
#[path = "a_loop_round_its_wall_bounds_no_chart_region.rs"]
mod a_loop_round_its_wall_bounds_no_chart_region;

/// The row as it stands on the base, without the branch's allowance.
#[path = "offc_r1_base_copy.rs"]
mod offc_r1_base_copy;

use std::collections::BTreeMap;

use geom::Surface;
use geom_core::{Band, Point2, Tol};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};
use topo::{
    AtRestBody, Body, BooleanResult, CarrierPremise, ChartOverlap, ChartRegionError, FaceKey,
    chart_region_overlap, glued_pair_overlap, intersect, subtract,
};

type B = AtRestBody<f64>;

fn tol() -> Tol {
    Tol::witness()
}

std::thread_local!(static UP_Z: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

/// A box, `y` its extent along the wall's axis.
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
    let (y, z) = if UP_Z.get() { (z, y) } else { (y, z) };
    finished("box", brick::<f64>(x, y, z, tol()), tol())
}

fn got(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Option<B> {
    match r {
        Ok(BooleanResult::Body(b)) => Some(b.body),
        _ => None,
    }
}

const W: f64 = 5.0;

/// The box over quadrant `q` (0: x>0 z>0, 1: x<0 z>0, 2: x<0 z<0,
/// 3: x>0 z<0).
fn quad(q: usize, y: (f64, f64)) -> B {
    let (x, z) = match q % 4 {
        0 => ((0.0, W), (0.0, W)),
        1 => ((-W, 0.0), (0.0, W)),
        2 => ((-W, 0.0), (-W, 0.0)),
        _ => ((0.0, W), (-W, 0.0)),
    };
    bx(x, y, z)
}

/// The box over quadrants `q`, `q + 1`.
fn half(q: usize, y: (f64, f64)) -> B {
    let (x, z) = match q % 4 {
        0 => ((-W, W), (0.0, W)),
        1 => ((-W, 0.0), (-W, W)),
        2 => ((-W, W), (-W, 0.0)),
        _ => ((0.0, W), (-W, W)),
    };
    bx(x, y, z)
}

/// Bits: `4 * level + quadrant`, ten levels.
fn cells(s: usize, k: usize, (l0, l1): (usize, usize)) -> u64 {
    let mut m = 0;
    for l in l0..l1 {
        for i in 0..k {
            m |= 1 << (4 * l + (s + i) % 4);
        }
    }
    m
}

struct Trim {
    name: String,
    body: B,
    mask: u64,
}

fn yy((l0, l1): (usize, usize)) -> (f64, f64) {
    let at = |l: usize| match l {
        0 => -W,
        10 => W,
        l => l as f64 / 10.0,
    };
    (at(l0), at(l1))
}

fn sector(shape: &B, s: usize, k: usize, l: (usize, usize)) -> Option<B> {
    let y = yy(l);
    match k {
        1 => got(intersect(shape, &quad(s, y), tol())),
        2 => got(intersect(shape, &half(s, y), tol())),
        3 => {
            let slab = got(intersect(shape, &bx((-W, W), y, (-W, W)), tol()))?;
            got(subtract(&slab, &quad(s + 3, (-W, W)), tol()))
        }
        _ => {
            if l == (0, 10) {
                return Some(shape.clone());
            }
            got(intersect(shape, &bx((-W, W), y, (-W, W)), tol()))
        }
    }
}

fn trims(shape: &B, few: bool) -> Vec<Trim> {
    let mut out = Vec::new();
    let mut lost = 0;
    let mut put = |name: String, body: Option<B>, mask: u64| match body {
        Some(body) => out.push(Trim { name, body, mask }),
        None => lost += 1,
    };
    for l in [(0, 10), (2, 6), (4, 8)] {
        for k in 1..=4 {
            for s in 0..(if k == 4 { 1 } else { 4 }) {
                put(format!("sector s{s} k{k} {l:?}"), sector(shape, s, k, l), cells(s, k, l));
            }
        }
    }
    // Steps cut from the top, the bottom, or both.
    let full = cells(0, 4, (0, 10));
    for q in 0..4 {
        for (l, what) in [((6, 10), "top"), ((0, 3), "bottom")] {
            let c = got(subtract(shape, &quad(q, yy(l)), tol()));
            put(format!("{what} step q{q}"), c, full & !cells(q, 1, l));
            let c = got(subtract(shape, &half(q, yy(l)), tol()));
            put(format!("{what} step half{q}"), c, full & !cells(q, 2, l));
        }
        for q2 in 0..4 {
            if few && q2 != q && q2 != (q + 1) % 4 {
                continue;
            }
            let c = got(subtract(shape, &quad(q, yy((6, 10))), tol()))
                .and_then(|c| got(subtract(&c, &quad(q2, yy((0, 3))), tol())));
            put(
                format!("steps top q{q} bottom q{q2}"),
                c,
                full & !cells(q, 1, (6, 10)) & !cells(q2, 1, (0, 3)),
            );
        }
        // A window.
        let c = got(subtract(shape, &quad(q, yy((4, 6))), tol()));
        put(format!("window q{q}"), c, full & !cells(q, 1, (4, 6)));
        let c = got(subtract(shape, &half(q, yy((4, 6))), tol()));
        put(format!("window half{q}"), c, full & !cells(q, 2, (4, 6)));
        // A window in a band that has a step.
        let c = got(subtract(shape, &quad(q, yy((4, 6))), tol()))
            .and_then(|c| got(subtract(&c, &quad(q + 2, yy((8, 10))), tol())));
        put(
            format!("window q{q} step q{}", (q + 2) % 4),
            c,
            full & !cells(q, 1, (4, 6)) & !cells(q + 2, 1, (8, 10)),
        );
    }
    println!("  trims {} lost {lost}", out.len());
    out
}

fn walls(body: &Body<f64>, want: &Surface<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            body.face_surface(f)
                .is_ok_and(|s| format!("{s:?}") == format!("{want:?}"))
        })
        .collect()
}

fn class(r: &Result<ChartOverlap, ChartRegionError>) -> String {
    match r {
        Ok(o) => format!("{o:?}"),
        Err(e) => {
            let s = format!("{e:?}");
            s.split([' ', '(', '{']).next().unwrap().to_owned()
        }
    }
}

fn study(name: &str, shape: &B, wall: &Surface<f64>) -> (usize, usize) {
    println!("== {name}");
    let band = Band::linear(tol()).unwrap();
    let trims = trims(shape, true);
    let faces: Vec<_> = trims.iter().map(|t| walls(&t.body, wall)).collect();
    let mut split = BTreeMap::new();
    for f in &faces {
        *split.entry(f.len()).or_insert(0) += 1;
    }
    println!("  wall faces per trim: {split:?}");
    let mut table: BTreeMap<(bool, String), usize> = BTreeMap::new();
    let (mut bad_empty, mut bad_area) = (0, 0);
    for (i, a) in trims.iter().enumerate() {
        for (j, b) in trims.iter().enumerate() {
            if faces[i].is_empty() || faces[j].is_empty() {
                continue;
            }
            let share = a.mask & b.mask != 0;
            let mut reads = Vec::new();
            for &fa in &faces[i] {
                for &fb in &faces[j] {
                    let r = glued_pair_overlap(
                        &a.body, fa, &b.body, fb, CarrierPremise::Decided, band,
                    );
                    let c = chart_region_overlap(&a.body, fa, &b.body, fb, band);
                    if let (Ok(r), Ok(c)) = (&r, &c)
                        && r != c
                    {
                        println!("  !! doors differ {} | {}: {r:?} {c:?}", a.name, b.name);
                    }
                    reads.push(r);
                }
            }
            let area = reads.contains(&Ok(ChartOverlap::PositiveArea));
            let apart = reads.iter().all(|r| *r == Ok(ChartOverlap::Empty));
            let said = if area {
                "PositiveArea".to_owned()
            } else if apart {
                "Empty".to_owned()
            } else {
                class(reads.iter().find(|r| r.is_err()).unwrap())
            };
            if share && apart {
                bad_empty += 1;
                if bad_empty <= 6 {
                    println!("  WRONG Empty: {} | {}", a.name, b.name);
                }
            }
            if !share && area {
                bad_area += 1;
                if bad_area <= 6 {
                    println!("  WRONG PositiveArea: {} | {}", a.name, b.name);
                }
            }
            *table.entry((share, said)).or_insert(0) += 1;
        }
    }
    for ((share, said), n) in table {
        println!("  share {share:5} {said:16} {n}");
    }
    println!("  wrong Empty {bad_empty}, wrong PositiveArea {bad_area}");
    (bad_empty, bad_area)
}

fn revolved(verts: Vec<(Point2<f64>, f64)>) -> B {
    finished("revolve", revolved_about_y(verts, Revolution::Full, tol()), tol())
}

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn solid(r0: f64, r1: f64, bulge: f64) -> B {
    revolved(vec![(p(0.0, 0.0), 0.0), (p(r0, 0.0), bulge), (p(r1, 1.0), 0.0), (p(0.0, 1.0), 0.0)])
}

fn wall_of(b: &B) -> Surface<f64> {
    b.faces()
        .map(|(f, _)| b.face_surface(f).unwrap().clone())
        .find(|s| !matches!(s, Surface::Plane { .. }))
        .unwrap()
}

fn run(name: &str, shape: &B) {
    let wall = wall_of(shape);
    let (e, _) = study(&format!("{name}: {:?}", wall.kind()), shape, &wall);
    assert_eq!(e, 0, "{name}: pairs that share an area read apart");
}

#[test]
fn a_cylinder_with_a_seam() {
    run("cylinder", &solid(1.0, 1.0, 0.0));
}
#[test]
fn a_cone_with_a_seam() {
    run("cone", &solid(1.0, 0.5, 0.0));
}
#[test]
fn a_torus_belly_with_a_seam() {
    let c = p(0.8, 0.5);
    let (lo, hi) = (p(1.0, 0.0), p(1.0, 1.0));
    run("torus", &solid(1.0, 1.0, common::bulge(lo, hi, c)));
}
#[test]
fn a_sphere_zone_with_a_seam() {
    let c = p(0.0, 0.5);
    let (lo, hi) = (p(1.0, 0.0), p(1.0, 1.0));
    run("sphere", &solid(1.0, 1.0, common::bulge(lo, hi, c)));
}

fn up_z(name: &str, shape: Body<f64>) {
    UP_Z.set(true);
    run(name, &finished("shape", shape, tol()));
}
#[test]
fn b_cylinder_with_no_seam() {
    up_z("drum", topo::test_support::seamless_drum::<f64>(1.0, 1.0, tol()));
}
#[test]
fn b_cone_with_no_seam() {
    let (mut b, _) = topo::test_support::seamless_cone_band_on((-1.0, 1.0), 0.0, 1.0, tol());
    topo::mint_pcurves(&mut b, tol()).unwrap();
    up_z("cone band", b);
}
#[test]
fn b_cone_with_its_apex() {
    up_z("cone cap", topo::test_support::cone_cap(0.7, 0.95, tol()).0);
}
#[test]
fn b_sphere_with_its_pole() {
    up_z("sphere cap", topo::test_support::sphere_cap(0.95, tol()).0);
}
#[test]
fn b_closed_spline_wall() {
    let wall = topo::test_support::barrel(1.0, 0.0);
    up_z("barrel", topo::test_support::barrel_solid(&wall, (0.25, 0.75), tol()));
}

/// Trims whose cuts no other family shares: octants from `from` (its
/// parity is the family's), levels in twentieths.
mod apart_cuts {
    use super::*;
    use crate::common::cavity::{prism, rod};

    type Mask = [u32; 8];

    fn mask(s: usize, k: usize, (l0, l1): (u32, u32)) -> Mask {
        let mut m = [0; 8];
        for i in 0..k {
            for l in l0..l1 {
                m[(s + i) % 8] |= 1 << l;
            }
        }
        m
    }
    fn both(a: &Mask, f: impl Fn(u32, u32) -> u32, b: &Mask) -> Mask {
        std::array::from_fn(|i| f(a[i], b[i]))
    }
    fn wedge(s: usize, k: usize, (l0, l1): (u32, u32)) -> B {
        let z = |l: u32| match l {
            0 => -5.0,
            20 => 5.0,
            l => f64::from(l) / 20.0,
        };
        let at = |i: usize| {
            let t = (i as f64) * std::f64::consts::FRAC_PI_4;
            p(6.0 * t.cos(), 6.0 * t.sin())
        };
        let mut poly: Vec<_> = (s..=s + k).map(at).collect();
        match k {
            8 => drop(poly.pop()),
            4 => {}
            _ => poly.push(p(0.0, 0.0)),
        }
        finished("wedge", prism(&poly, z(l0), z(l1)), tol())
    }
    struct Cut {
        name: String,
        body: B,
        mask: Mask,
    }
    fn family(shape: &B, odd: usize) -> Vec<Cut> {
        let o = odd as u32;
        let mut out = Vec::new();
        let mut lost = 0;
        let slab = (odd == 1)
            .then(|| got(intersect(shape, &wedge(0, 8, (1, 19)), tol())))
            .flatten();
        let (base, (lo, hi)) = match slab {
            Some(slab) => (slab, (1, 19)),
            None => (shape.clone(), (0, 20)),
        };
        let full = mask(0, 8, (lo, hi));
        let mut put = |name: String, body: Option<B>, mask: Mask| match body {
            Some(body) => out.push(Cut { name, body, mask }),
            None => lost += 1,
        };
        put("whole".into(), Some(base.clone()), full);
        for q in 0..4 {
            let s = 2 * q + odd;
            for k in [2, 4, 6] {
                for l in [(4 + o, 12 + o), (lo, hi)] {
                    put(
                        format!("sector {s}+{k} {l:?}"),
                        got(intersect(&base, &wedge(s, k, l), tol())),
                        both(&full, |a, b| a & b, &mask(s, k, l)),
                    );
                }
            }
            for k in [2, 4] {
                for l in [(6 + o, 10 + o), (12 + o, 20), (0, 8 - o)] {
                    let m = both(&full, |a, b| a & !b, &mask(s, k, l));
                    let one = got(subtract(&base, &wedge(s, k, l), tol()));
                    put(format!("less {s}+{k} {l:?}"), one.clone(), m);
                    if l != (0, 8 - o) {
                        let t = (s + 2) % 8;
                        let two = one.and_then(|b| {
                            got(subtract(&b, &wedge(t, 2, (0, 4 + o)), tol()))
                        });
                        let m = both(&m, |a, b| a & !b, &mask(t, 2, (0, 4 + o)));
                        put(format!("less {s}+{k} {l:?} and {t}+2 low"), two, m);
                    }
                }
            }
        }
        println!("  family {odd}: {} lost {lost}", out.len());
        out
    }
    pub fn compare(name: &str, shape: Body<f64>, halves: bool) {
        println!("== {name}");
        let shape = finished("shape", shape, tol());
        let wall = wall_of(&shape);
        let band = Band::linear(tol()).unwrap();
        let (fa, fb) = (family(&shape, 0), family(&shape, 1));
        let faces = |c: &Cut| -> Vec<(FaceKey, Mask)> {
            super::walls_like(&c.body, &wall)
                .into_iter()
                .map(|f| {
                    (f, c.mask)
                })
                .collect()
        };
        let (xa, xb): (Vec<_>, Vec<_>) =
            (fa.iter().map(faces).collect(), fb.iter().map(faces).collect());
        let mut table: BTreeMap<(bool, String), usize> = BTreeMap::new();
        let mut bad = 0;
        for (a, xa) in fa.iter().zip(&xa) {
            assert!(halves || xa.len() < 2, "{} has {} walls", a.name, xa.len());
            for (b, xb) in fb.iter().zip(&xb) {
                let share = both(&a.mask, |a, b| a & b, &b.mask) != [0; 8];
                for swap in [false, true] {
                    let mut reads = Vec::new();
                    for (f, _) in xa {
                        for (g, _) in xb {
                            let (x, y) = ((&a.body, *f), (&b.body, *g));
                            let (x, y) = if swap { (y, x) } else { (x, y) };
                            reads.push(glued_pair_overlap(
                                x.0, x.1, y.0, y.1, CarrierPremise::Decided, band,
                            ));
                        }
                    }
                    let area = reads.contains(&Ok(ChartOverlap::PositiveArea));
                    let apart = reads.iter().all(|r| *r == Ok(ChartOverlap::Empty));
                    let said = if area {
                        "PositiveArea".to_owned()
                    } else if apart {
                        "Empty".to_owned()
                    } else {
                        class(reads.iter().find(|r| r.is_err()).unwrap())
                    };
                    if share && apart || !share && area {
                        bad += 1;
                        if bad <= 5 {
                            println!("  WRONG {said}: {} | {}", a.name, b.name);
                        }
                    }
                    *table.entry((share, said)).or_insert(0) += 1;
                }
            }
        }
        for ((share, said), n) in table {
            println!("  share {share:5} {said:16} {n}");
        }
        println!("  wrong {bad}");
        assert_eq!(bad, 0, "{name}");
    }
    /// Plugs in sockets whose walls lie on one record with opposed senses:
    /// what the at-rest census says of the two walls' pair.
    fn one_record(name: &str, shape: Body<f64>) {
        use topo::construction::{Construct, Rechart, Redescription};
        println!("== {name}");
        let shape = finished("shape", shape, tol());
        let wall = wall_of(&shape);
        let band = Band::linear(tol()).unwrap();
        let less = |s: usize, k: usize, l: (u32, u32)| got(subtract(&shape, &wedge(s, k, l), tol()));
        let full = mask(0, 8, (0, 20));
        let minus = |m: &Mask| both(&full, |a, b| a & !b, m);
        let and = |a: &Mask, b: &Mask| both(a, |a, b| a & b, b);
        let mut plugs = vec![("whole".to_owned(), Some(shape.clone()), full)];
        for (s, k, l) in [(0, 2, (12, 20)), (4, 4, (12, 20)), (2, 2, (0, 8)), (0, 4, (6, 10))] {
            plugs.push((format!("less {s}+{k} {l:?}"), less(s, k, l), minus(&mask(s, k, l))));
        }
        let two = less(2, 2, (12, 20)).and_then(|b| got(subtract(&b, &wedge(2, 2, (0, 8)), tol())));
        let m = and(&minus(&mask(2, 2, (12, 20))), &minus(&mask(2, 2, (0, 8))));
        plugs.push(("two steps".into(), two, m));
        for s in [0, 2, 4, 6] {
            let l = (4, 16);
            let b = got(intersect(&shape, &wedge(s, 2, l), tol()));
            plugs.push((format!("sector {s}+2"), b, mask(s, 2, l)));
        }
        let mut sockets = Vec::new();
        for (s, k, l) in [
            (0, 8, (5, 9)), (0, 8, (0, 20)), (1, 2, (9, 11)), (3, 2, (9, 11)), (5, 2, (9, 11)),
            (7, 2, (9, 11)), (1, 4, (9, 15)), (5, 6, (9, 15)), (3, 2, (17, 19)),
        ] {
            let b = got(subtract(&wedge(s, k, l), &shape, tol()));
            sockets.push((format!("socket {s}+{k} {l:?}"), b, mask(s, k, l)));
        }
        let mut table: BTreeMap<String, usize> = BTreeMap::new();
        for (pn, plug, pm) in &plugs {
            for (sn, socket, sm) in &sockets {
                let (Some(plug), Some(socket)) = (plug, socket) else {
                    *table.entry("not built".into()).or_insert(0) += 1;
                    continue;
                };
                let mut body: Body<f64> = (**plug).clone();
                topo::graft_disjoint(&mut body, socket).unwrap();
                let on = super::walls_like(&body, &wall);
                let [a, b] = on[..] else {
                    *table.entry(format!("{} walls", on.len())).or_insert(0) += 1;
                    continue;
                };
                let key = body.get_face(a).unwrap().surface;
                let sense = body.get_face(b).unwrap().sense;
                let chart = Rechart::shared(key, b, sense);
                let specs = Redescription::keeping_curves(
                    body.carried_redescriptions(std::slice::from_ref(&chart)).unwrap(),
                );
                body.set_face_surfaces_describing(vec![chart], &specs, tol()).unwrap();
                topo::mint_pcurves(&mut body, tol()).unwrap();
                let share = and(pm, sm) != [0; 8];
                let door = class(&chart_region_overlap(&body, a, &body, b, band));
                let found = topo::validate_pseudomanifold(&body, &topo::ContactRecords::default(), tol())
                    .err()
                    .unwrap_or_default();
                let of_pair: Vec<String> = found
                    .iter()
                    .filter(|f| {
                        let t = format!("{f:?}");
                        t.contains(&format!("{a:?}")) && t.contains(&format!("{b:?}"))
                    })
                    .map(|f| {
                        let t = format!("{f:?}");
                        if t.contains("ConformalPatch") {
                            "conformal".into()
                        } else {
                            t.split([' ', '{', '(']).next().unwrap().to_owned()
                        }
                    })
                    .collect();
                let said = format!(
                    "share {share:5} door {door:16} said of the pair {of_pair:?}{}",
                    if found.is_empty() { " BODY PASSES" } else { "" }
                );
                if share && of_pair.is_empty() {
                    let groups: BTreeMap<_, u32> = body.solids().map(|(s, _)| s).zip(0..).collect();
                    let rec = topo::record_at_rest(
                        &body,
                        &topo::ContactRecords::default(),
                        |r| topo::validate_pseudomanifold(&body, r, tol()).err().unwrap_or_default(),
                        &|s| groups.get(&s).copied(),
                    );
                    println!(
                        "  walls {a:?} {b:?}: recorded {} ({} face-face), left {:?}",
                        rec.records.rows().len(),
                        rec.records.face_face().count(),
                        rec.findings
                            .iter()
                            .map(|f| format!("{f:?}").chars().take(130).collect::<String>())
                            .collect::<Vec<_>>()
                    );
                }
                if share && of_pair.is_empty() || share && found.is_empty() {
                    println!("  SILENT: {pn} | {sn}: door {door}, findings {}", found.len());
                }
                *table.entry(said).or_insert(0) += 1;
            }
        }
        for (k, n) in table {
            println!("  {n:3} {k}");
        }
    }
    #[test]
    fn e_drum_on_one_record() {
        one_record("drum", topo::test_support::seamless_drum::<f64>(1.0, 1.0, tol()));
    }
    #[test]
    fn e_cone_on_one_record() {
        let (mut b, _) = topo::test_support::seamless_cone_band_on((-1.0, 1.0), 0.0, 1.0, tol());
        topo::mint_pcurves(&mut b, tol()).unwrap();
        one_record("cone band", b);
    }
    #[test]
    fn c_drum_with_no_seam() {
        compare("drum", topo::test_support::seamless_drum::<f64>(1.0, 1.0, tol()), false);
    }
    #[test]
    fn c_rod_in_two_halves() {
        compare("rod", rod(p(0.0, 0.0), 1.0, 0.0, 1.0), true);
    }
    #[test]
    fn c_cone_with_no_seam() {
        let (mut b, _) = topo::test_support::seamless_cone_band_on((-1.0, 1.0), 0.0, 1.0, tol());
        topo::mint_pcurves(&mut b, tol()).unwrap();
        compare("cone band", b, false);
    }
}

fn walls_like(body: &Body<f64>, want: &Surface<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(f, _)| f)
        .filter(|&f| body.face_surface(f).is_ok_and(|s| s.kind() == want.kind()))
        .collect()
}

/// A cone's quadrant plug in a block's cone socket, their two walls on one
/// surface record, asked of the at-rest census as an assembly is.
#[test]
fn d_a_cone_plug_in_its_socket_at_rest() {
    use topo::construction::{Construct, Rechart};
    let shape = solid(1.0, 0.5, 0.0);
    let band = Band::linear(tol()).unwrap();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (s, k) in [(0, 1), (1, 1), (2, 1), (3, 1), (3, 2)] {
        for (s2, k2) in [(0, 2), (1, 2), (2, 2), (3, 2)] {
            let (Some(plug), Some(outer)) = (
                sector(&shape, s, k, (0, 10)),
                got(subtract(&half(s2, (0.2, 0.6)), &shape, tol())),
            ) else {
                continue;
            };
            assert_eq!(k2, 2);
            let share = cells(s, k, (2, 6)) & cells(s2, k2, (2, 6)) != 0;
            let mut both: Body<f64> = (*plug).clone();
            topo::graft_disjoint(&mut both, &outer).unwrap();
            let cones: Vec<_> = both
                .faces()
                .map(|(f, _)| f)
                .filter(|&f| matches!(both.face_surface(f), Ok(Surface::Cone { .. })))
                .collect();
            let [a, b] = cones[..] else { panic!("two walls: {}", cones.len()) };
            let key = both.get_face(a).unwrap().surface;
            let sense = both.get_face(b).unwrap().sense;
            let chart = Rechart::shared(key, b, sense);
            let specs = topo::construction::Redescription::keeping_curves(
                both.carried_redescriptions(std::slice::from_ref(&chart)).unwrap(),
            );
            both.set_face_surfaces_describing(vec![chart], &specs, tol()).unwrap();
            topo::mint_pcurves(&mut both, tol()).unwrap();
            let door = chart_region_overlap(&both, a, &both, b, band);
            let groups: BTreeMap<_, u32> = both.solids().map(|(s, _)| s).zip(0..).collect();
            let recorded = topo::record_at_rest(
                &both,
                &topo::ContactRecords::default(),
                |r| topo::validate_pseudomanifold(&both, r, tol()).err().unwrap_or_default(),
                &|s| groups.get(&s).copied(),
            );
            let left: Vec<String> = recorded
                .findings
                .iter()
                .map(|f| format!("{f:?}").chars().take(170).collect())
                .collect();
            let face_face = recorded.records.face_face().count();
            println!(
                "plug {s}+{k} socket {s2}+2: share {share} door {} | records {} face-face {face_face} | findings {left:?}",
                class(&door),
                recorded.records.rows().len(),
            );
            *tally
                .entry(format!("share {share} door {} face-face {face_face} findings {}", class(&door), left.len()))
                .or_insert(0) += 1;
        }
    }
    for (k, n) in tally {
        println!("  {n:3} {k}");
    }
}

/// A whole ring torus about y: two halves of its tube.
#[test]
fn a2_whole_torus() {
    let ring = revolved(vec![(p(2.5, 0.5), 1.0), (p(1.5, 0.5), 1.0)]);
    run("whole torus", &ring);
}

/// A gate over a stepped plug beside a pad with the matching hollow, and
/// the operations that read their contact: a cut of the pair, and a union.
#[test]
fn g_what_the_operations_say_of_the_stepped_pair() {
    use topo::{Contact, Cell, Cited, Cites, ContactRecords};
    let drum = finished("drum", topo::test_support::seamless_drum::<f64>(1.0, 1.0, tol()), tol());
    UP_Z.set(true);
    let halves = finished("rod", common::cavity::rod(p(0.0, 0.0), 1.0, 0.0, 1.0), tol());
    for (name, rod) in [("no seam", &drum), ("halves", &halves)] {
        let top = got(subtract(rod, &bx((-2.0, 0.0), (0.7, 3.0), (0.0, 2.0)), tol())).unwrap();
        let plug = got(subtract(&top, &bx((-2.0, 0.0), (-3.0, 0.3), (0.0, 2.0)), tol())).unwrap();
        let pad = got(subtract(&bx((-0.2, 0.2), (0.45, 0.55), (-2.0, -0.5)), &drum, tol())).unwrap();
        let first = |r: String| r.chars().take(420).collect::<String>();
        println!("== {name}");
        match topo::union(&plug, &pad, tol()) {
            Ok(BooleanResult::Body(b)) => println!(
                "  union: {} solids, contacts {}",
                b.body.solids().count(),
                b.contacts().rows().len()
            ),
            other => println!("  union: {}", first(format!("{other:?}"))),
        }
        for (what, r) in [
            ("plug less pad", subtract(&plug, &pad, tol())),
            ("pad less plug", subtract(&pad, &plug, tol())),
            ("plug and pad", intersect(&plug, &pad, tol())),
        ] {
            match r {
                Ok(BooleanResult::Body(b)) => println!(
                    "  {what}: a body, {} faces, contacts {}",
                    b.body.faces().count(),
                    b.contacts().rows().len()
                ),
                other => println!("  {what}: {}", first(format!("{other:?}"))),
            }
        }
        // The two at rest beside each other, the contact stated.
        let mut both: Body<f64> = (*plug).clone();
        topo::graft_disjoint(&mut both, &pad).unwrap();
        let walls: Vec<_> = both
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(both.face_surface(f), Ok(Surface::Cylinder { .. })))
            .collect();
        let hollow = *walls.last().unwrap();
        for &w in &walls[..walls.len() - 1] {
            let c = Contact::new(&both, Cell::Face(w), Cell::Face(hollow)).unwrap();
            let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
            let found = topo::validate_pseudomanifold(&both, &rec, tol()).err().unwrap_or_default();
            println!("  record on {w:?}: {} findings, first {}", found.len(), first(format!("{:?}", found.first())));
        }
    }
}
#[test]
fn a3_ball_with_its_poles() {
    let ball = revolved(vec![(p(0.0, 0.0), 1.0), (p(0.0, 1.0), 0.0)]);
    run("ball", &ball);
}
#[test]
fn a4_cone_to_its_apex() {
    let cone = revolved(vec![(p(0.0, 0.0), 0.0), (p(1.0, 0.0), 0.0), (p(0.0, 1.0), 0.0)]);
    run("apex cone", &cone);
}

/// A whole ring in its matching cavity, every wall of both on one record,
/// so that no face on another record is within reach: the only reader of
/// the contact is the one-record arm. The tube's circle is split at
/// `split` (turns), the seam stands at `turn` (turns) about the axis.
mod ring_in_its_cavity {
    use super::*;
    use geom_core::{Point3, RigidMotion, Vec3};
    use topo::construction::{Construct, Rechart, Redescription};
    use topo::{Built, Cell, Cited, Cites, Contact, ContactRecords};

    fn ring(split: f64, parts: usize, turn: f64) -> B {
        let tau = std::f64::consts::TAU;
        let bulge = (tau / parts as f64 / 4.0).tan();
        let verts = (0..parts)
            .map(|i| {
                let t = tau * (split + i as f64 / parts as f64);
                (p(2.0 + 0.5 * t.cos(), 0.5 * t.sin()), bulge)
            })
            .collect();
        let ring = revolved(verts);
        if turn == 0.0 {
            return ring;
        }
        let by = RigidMotion::rotation_about_normalized_axis(
            Point3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), tau * turn,
        ).unwrap();
        finished("turned", topo::transform_rigid(&ring, &by).unwrap(), tol())
    }
    /// The middle of a wall face's arc of the tube, in turns: off its seam edge.
    fn mid_of(body: &Body<f64>, f: FaceKey) -> f64 {
        let turn = |q: Point3<f64>| {
            (q.y.atan2(q.x.hypot(q.z) - 2.0) / std::f64::consts::TAU).rem_euclid(1.0)
        };
        let mut seams = Vec::new();
        for (_, he) in body.half_edges() {
            if body.get_loop(he.parent_loop).unwrap().face != f {
                continue;
            }
            let c = body.stored_curve(he.edge).unwrap();
            let (t0, t1) = c.params();
            let at = |s: f64| c.carrier().eval(t0 + s * (t1 - t0));
            let (a, m) = (turn(at(0.0)), turn(at(0.5)));
            let d = (a - m).rem_euclid(1.0);
            if d.min(1.0 - d) > 1e-6 {
                seams.push(m);
            }
        }
        assert_eq!(seams.len(), 2, "a seam each way: {seams:?}");
        let d = (seams[0] - seams[1]).rem_euclid(1.0);
        assert!(d.min(1.0 - d) < 1e-9);
        seams[0]
    }
    fn names(f: &[topo::ValidationError]) -> String {
        let mut n: BTreeMap<String, u32> = BTreeMap::new();
        for f in f {
            *n.entry(format!("{f:?}").split([' ', '{', '(']).next().unwrap().to_owned()).or_insert(0) += 1;
        }
        format!("{n:?}")
    }
    #[test]
    fn h_ring() {
        let band = Band::linear(tol()).unwrap();
        let block = bx((-6.0, 6.0), (-4.0, 4.0), (-6.0, 6.0));
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        let mut shown = 0;
        for (parts, other) in [(2, 2), (2, 3), (3, 2), (3, 3)] {
            for split in [0.0, 0.25, 0.4] {
                for split2 in [0.0, 0.1, 0.25, 0.5, 0.6, 0.75] {
                    for (turn, turn2) in [(0.0, 0.0), (0.0, 0.3), (0.3, 0.0), (0.0, 0.5), (0.5, 0.0), (0.7, 0.2)] {
                        let plug = ring(split, parts, turn);
                        let Some(outer) = got(subtract(&block, &ring(split2, other, turn2), tol())) else {
                            *tally.entry("no cavity".into()).or_insert(0) += 1;
                            continue;
                        };
                        let mut both: Body<f64> = (*plug).clone();
                        topo::graft_disjoint(&mut both, &outer).unwrap();
                        let on: Vec<_> = both.faces().map(|(f, _)| f)
                            .filter(|&f| matches!(both.face_surface(f), Ok(Surface::Torus { .. })))
                            .collect();
                        let (mine, theirs) = on.split_at(plug.faces().count());
                        let key = both.get_face(mine[0]).unwrap().surface;
                        let charts: Vec<_> = on[1..].iter()
                            .map(|&f| Rechart::shared(key, f, both.get_face(f).unwrap().sense))
                            .collect();
                        let specs = match both.carried_redescriptions(&charts) {
                            Ok(s) => Redescription::keeping_curves(s),
                            Err(e) => {
                                *tally.entry(format!("no carry {}", class_of(&e))).or_insert(0) += 1;
                                continue;
                            }
                        };
                        if let Err(e) = both.set_face_surfaces_describing(charts, &specs, tol()) {
                            *tally.entry(format!("no rechart {}", class_of(&e))).or_insert(0) += 1;
                            continue;
                        }
                        if let Err(e) = topo::mint_pcurves(&mut both, tol()) {
                            *tally.entry(format!("no mint {}", class_of(&e))).or_insert(0) += 1;
                            continue;
                        }
                        let mid = |f| mid_of(&both, f);
                        let reach = 0.5 / parts as f64 + 0.5 / other as f64 - 1e-6;
                        let (mut right, mut wrong, mut unread) = (0, Vec::new(), 0);
                        for &a in mine {
                            for &b in theirs {
                                let d = (mid(a) - mid(b)).rem_euclid(1.0);
                                let share = d.min(1.0 - d) < reach;
                                match (share, chart_region_overlap(&both, a, &both, b, band)) {
                                    (true, Ok(ChartOverlap::Empty)) => wrong.push((a, b)),
                                    (true, Ok(_)) => right += 1,
                                    (true, Err(_)) => unread += 1,
                                    (false, Ok(ChartOverlap::PositiveArea)) => panic!("wrong area"),
                                    (false, _) => {}
                                }
                            }
                        }
                        // A true record of a pair the door reads apart.
                        let stated: Vec<String> = wrong.iter().take(1).map(|&(a, b)| {
                            let c = Contact::new(&both, Cell::Face(a), Cell::Face(b)).unwrap();
                            let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
                            topo::finish(Built::of(both.clone()).recording(rec), tol())
                                .err().map_or("passes".into(), |f| names(&f))
                        }).collect();
                        let groups: BTreeMap<_, u32> = both.solids().map(|(s, _)| s).zip(0..).collect();
                        let rec = topo::record_at_rest(
                            &both, &ContactRecords::default(),
                            |r| topo::validate_pseudomanifold(&both, r, tol()).err().unwrap_or_default(),
                            &|s| groups.get(&s).copied(),
                        );
                        if shown < 2 {
                            for f in rec.findings.iter().filter(|f| format!("{f:?}").starts_with("CensusUnd")) {
                                println!("  UNDECIDABLE {f:?}");
                            }
                        }
                        if shown < 2 || rec.findings.is_empty() && !wrong.is_empty() && shown < 8 {
                            shown += 1;
                            println!("  parts {parts}/{other} split {split}/{split2} turn {turn}/{turn2} wrong {}: left {:?}", wrong.len(),
                                rec.findings.iter().map(|f| format!("{f:?}").chars().take(300).collect::<String>()).collect::<Vec<_>>());
                        }
                        let n = rec.records.face_face().count();
                        *tally.entry(format!(
                            "pairs sharing: right {right} wrong Empty {} unread {unread} | true record at finish {stated:?} | at rest: {n} face records, left {}",
                            wrong.len(), if rec.findings.is_empty() { "NOTHING".into() } else { names(&rec.findings) },
                        )).or_insert(0) += 1;
                    }
                }
            }
        }
        for (k, n) in tally {
            println!("  {n:3} {k}");
        }
    }
    /// The union that fills the cavity: a block of six faces, or a refusal.
    #[test]
    fn h_glue() {
        let block = bx((-6.0, 6.0), (-4.0, 4.0), (-6.0, 6.0));
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        for (parts, other) in [(2, 2), (2, 3), (3, 3)] {
            for (split, split2) in [(0.0, 0.0), (0.0, 0.25), (0.25, 0.6), (0.4, 0.1)] {
                for (turn, turn2) in [(0.0, 0.0), (0.0, 0.3), (0.3, 0.0), (0.7, 0.2)] {
                    let plug = ring(split, parts, turn);
                    let outer = got(subtract(&block, &ring(split2, other, turn2), tol())).unwrap();
                    let said = match topo::union(&outer, &plug, tol()) {
                        Ok(BooleanResult::Body(b)) => format!(
                            "a body: {} solids {} faces, {} contacts",
                            b.body.solids().count(), b.body.faces().count(), b.contacts().rows().len(),
                        ),
                        other => format!("{other:?}").chars().take(200).collect(),
                    };
                    *tally.entry(said).or_insert(0) += 1;
                }
            }
        }
        for (k, n) in tally {
            println!("  {n:3} {k}");
        }
    }
    fn class_of(e: &impl std::fmt::Debug) -> String {
        format!("{e:?}").chars().take(90).collect()
    }
}

/// The closed spline wall, cut at two generators, against itself cut at two
/// others: which faces share is read off the cuts.
#[test]
fn b2_closed_spline_walls_cut_apart() {
    let wall = topo::test_support::barrel(1.0, 0.0);
    let band = Band::linear(tol()).unwrap();
    let cuts = [(0.25, 0.75), (0.1, 0.6), (0.3, 0.5), (0.4, 0.9), (0.05, 0.45)];
    let solids: Vec<_> = cuts.iter()
        .map(|&c| topo::test_support::barrel_solid(&wall, c, tol()))
        .collect();
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for (i, a) in solids.iter().enumerate() {
        for (j, b) in solids.iter().enumerate() {
            let of = |s: &Body<f64>| -> Vec<FaceKey> {
                s.faces().map(|(f, _)| f)
                    .filter(|&f| matches!(s.face_surface(f), Ok(Surface::Nurbs(_)))).collect()
            };
            let mut row = Vec::new();
            for f in of(a) {
                for g in of(b) {
                    let r = glued_pair_overlap(a, f, b, g, CarrierPremise::Decided, band);
                    row.push(class(&r));
                }
            }
            *tally.entry(format!("same cuts {} {row:?}", i == j)).or_insert(0) += 1;
            if row.iter().all(|r| r == "Empty") {
                println!("  WRONG: {:?} {:?}", cuts[i], cuts[j]);
            }
        }
    }
    for (k, n) in tally {
        println!("  {n:3} {k}");
    }
}
