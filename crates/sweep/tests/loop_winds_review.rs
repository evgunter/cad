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

/// **A torus face that is all of a torus but one patch**, its one loop the
/// patch's four arcs, against patches elsewhere, inside the hole and across
/// its edge.
mod rest_of_a_torus {
    use super::*;
    use geom_brep::{EdgeCurveSpec, FaceSense};
    use geom_core::{Point3, Vec3};
    use std::f64::consts::{PI, TAU};
    use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart, Redescription};
    use topo::{Built, Cell, Cited, Cites, Contact, ContactRecords};

    const BIG: f64 = 2.0;
    const R: f64 = 0.5;

    #[derive(Clone, Copy, Debug)]
    struct Patch {
        u: (f64, f64),
        v: (f64, f64),
    }

    fn torus() -> Surface<f64> {
        Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            ring: geom::RingTorus::fixture(BIG, R, tol()),
        }
    }
    fn at(u: f64, v: f64) -> Point3<f64> {
        torus().eval(u, v)
    }
    fn radial(u: f64) -> Vec3<f64> {
        Vec3::new(u.cos(), u.sin(), 0.0)
    }
    fn parallel(v: f64, (a, b): (f64, f64)) -> EdgeCurveSpec<f64> {
        let c = geom::Curve3::circle(
            Point3::new(0.0, 0.0, R * v.sin()),
            Vec3::unit_z() * (b - a).signum(),
            geom_core::Size::fixture(BIG + R * v.cos()),
            Vec3::unit_x(),
        );
        forward(c, a, b)
    }
    /// An arc from `a` to `b`, on the circle turned over where it runs back.
    fn forward(c: geom::Curve3<f64>, a: f64, b: f64) -> EdgeCurveSpec<f64> {
        let s = (b - a).signum();
        EdgeCurveSpec::arc_of_circle(c, s * a, s * b).unwrap()
    }
    fn meridian(u: f64, (a, b): (f64, f64)) -> EdgeCurveSpec<f64> {
        let r = radial(u);
        let c = geom::Curve3::circle(
            Point3::origin() + r * BIG, r.cross(Vec3::unit_z()) * (b - a).signum(),
            geom_core::Size::fixture(R), r,
        );
        forward(c, a, b)
    }
    /// The patch and the rest, two faces of one body: `(body, patch, rest)`,
    /// with the patch loop's halves from `(u0, v0)` counter-clockwise.
    fn cut_torus(p: Patch) -> (Body<f64>, FaceKey, FaceKey, [topo::HalfEdgeKey; 4]) {
        let ((u0, u1), (v0, v1)) = (p.u, p.v);
        let mut b = Body::<f64>::new();
        let seed = b.mvfs(at(u0, v0), FaceSense::ALONG).unwrap();
        b.set_face_surface(
            seed.face,
            FaceSurface::New { surface: torus(), sense: FaceSense::ALONG },
        ).unwrap();
        let e1 = b.mev(MevSite::Lone { r#loop: seed.r#loop }, at(u1, v0), parallel(v0, (u0, u1)), tol()).unwrap();
        let e2 = b.mev(MevSite::Fan { he1: e1.he_minus, he2: e1.he_minus }, at(u1, v1), meridian(u1, (v0, v1)), tol()).unwrap();
        let e3 = b.mev(MevSite::Fan { he1: e2.he_minus, he2: e2.he_minus }, at(u0, v1), parallel(v1, (u1, u0)), tol()).unwrap();
        let e4 = b.mef(
            MefSite::Chords { he1: e3.he_minus, he2: e1.he_plus },
            meridian(u0, (v1, v0)), FaceSurface::Inherit, tol(),
        ).unwrap();
        (b, seed.face, e4.face, [e1.he_plus, e2.he_plus, e3.he_plus, e4.he_plus])
    }
    fn minted(p: Patch) -> (Body<f64>, FaceKey, FaceKey) {
        let (mut b, patch, rest, _) = cut_torus(p);
        topo::mint_pcurves(&mut b, tol()).unwrap();
        (b, patch, rest)
    }

    /// Where a loop runs in the chart: the area it bounds signed by its run,
    /// `None` where it winds, and whether it walks an edge twice (a seam).
    fn run_of(b: &Body<f64>, l: topo::LoopKey) -> (Option<f64>, bool) {
        let first = b.half_edges().find(|(_, h)| h.parent_loop == l).unwrap().0;
        let cycle = b.loop_cycle(first).unwrap();
        let mut edges: Vec<_> = cycle.iter().map(|&h| b.get_half_edge(h).unwrap().edge).collect();
        edges.sort();
        let seam = edges.windows(2).any(|w| w[0] == w[1]);
        let mut pts: Vec<(f64, f64)> = Vec::new();
        for &h in &cycle {
            let e = b.get_half_edge(h).unwrap().edge;
            let c = b.stored_curve(e).unwrap();
            let (t0, t1) = c.params();
            let fwd = b.get_edge(e).unwrap().he_plus == h;
            for k in 0..64 {
                let s = f64::from(k) / 64.0;
                let s = if fwd { s } else { 1.0 - s };
                let q = c.carrier().eval(t0 + s * (t1 - t0));
                pts.push((q.y.atan2(q.x), q.z.atan2(q.x.hypot(q.y) - BIG)));
            }
        }
        let near = |a: f64, b: f64| b - ((b - a) / TAU).round() * TAU;
        let mut walk = vec![pts[0]];
        for &q in pts.iter().skip(1).chain([&pts[0]]) {
            let l = *walk.last().unwrap();
            walk.push((near(l.0, q.0), near(l.1, q.1)));
        }
        let (a, z) = (walk[0], *walk.last().unwrap());
        let shuts = (a.0 - z.0).abs() + (a.1 - z.1).abs() < 1e-6;
        let area = walk.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>() / 2.0;
        (shuts.then_some(area), seam)
    }
    /// What a torus face's loops say of it.
    fn shape(b: &Body<f64>, f: FaceKey) -> String {
        let face = b.get_face(f).unwrap();
        let along = face.sense == FaceSense::ALONG;
        let say = |l| {
            let (a, seam) = run_of(b, l);
            let turn = match a {
                None => "winds",
                Some(a) if a.abs() < 1e-9 => "no area",
                Some(a) if (a > 0.0) == along => "bounds its disc",
                Some(_) => "bounds the rest",
            };
            format!("{turn}{}", if seam { " with a seam" } else { "" })
        };
        format!("outer {}, rings {:?}", say(face.outer), face.rings.iter().map(|&l| say(l)).collect::<Vec<_>>())
    }

    fn placed(rng: &mut test_utils::fuzz::Rng, wide: (f64, f64), clear: bool) -> Patch {
        let (du, dv) = (rng.range(wide.0, wide.1), rng.range(wide.0, wide.1));
        let mut one = |d: f64| {
            if clear {
                let a = rng.range(0.05, TAU - 0.05 - d);
                (a, a + d)
            } else {
                let a = rng.range(-PI, PI);
                (a, a + d)
            }
        };
        Patch { u: one(du), v: one(dv) }
    }
    /// Do two arcs of a circle share more than their ends; is `b` inside `a`?
    fn arcs(a: (f64, f64), b: (f64, f64)) -> (bool, bool) {
        let (ma, mb) = ((a.0 + a.1) / 2.0, (b.0 + b.1) / 2.0);
        let d = (mb - ma).rem_euclid(TAU);
        let d = d.min(TAU - d);
        let (ha, hb) = ((a.1 - a.0) / 2.0, (b.1 - b.0) / 2.0);
        (d < ha + hb - 1e-3, d + hb < ha - 1e-3)
    }
    /// Where patch `q` lies against the hole `p`.
    fn pose(p: Patch, q: Patch) -> Option<&'static str> {
        let ((mu, iu), (mv, iv)) = (arcs(p.u, q.u), arcs(p.v, q.v));
        let gap = |a: (f64, f64), b: (f64, f64)| {
            let d = ((b.0 + b.1 - a.0 - a.1) / 2.0).rem_euclid(TAU);
            d.min(TAU - d) - (a.1 - a.0 + b.1 - b.0) / 2.0
        };
        if gap(p.u, q.u).max(gap(p.v, q.v)) > 1e-3 {
            Some("elsewhere")
        } else if iu && iv {
            Some("inside")
        } else if mu && mv {
            Some("across")
        } else {
            None
        }
    }
    fn within(p: Patch, rng: &mut test_utils::fuzz::Rng) -> Patch {
        let mut one = |(a, b): (f64, f64)| {
            let w = b - a;
            let x = a + w * rng.range(0.05, 0.45);
            (x, x + w * rng.range(0.1, 0.45))
        };
        Patch { u: one(p.u), v: one(p.v) }
    }
    fn overt(p: Patch, rng: &mut test_utils::fuzz::Rng) -> Patch {
        let (du, dv) = (p.u.1 - p.u.0, p.v.1 - p.v.0);
        let (a, b) = (rng.range(0.2, 0.8) * du, rng.range(0.2, 0.8) * dv);
        Patch { u: (p.u.0 + a, p.u.1 + a), v: (p.v.0 + b, p.v.1 + b) }
    }

    /// Two torus patches' faces in one body, on one record, senses opposed.
    fn on_one(a: &(Body<f64>, FaceKey, FaceKey), b: &(Body<f64>, FaceKey, FaceKey), fa: FaceKey, fb: FaceKey)
        -> (Body<f64>, FaceKey, FaceKey)
    {
        let mut both = a.0.clone();
        topo::graft_disjoint(&mut both, &b.0).unwrap();
        let faces: Vec<_> = both.faces().map(|(f, _)| f).collect();
        let n = a.0.faces().count();
        let place = |body: &Body<f64>, f: FaceKey| body.faces().position(|(k, _)| k == f).unwrap();
        let (ga, gb) = (faces[place(&a.0, fa)], faces[n + place(&b.0, fb)]);
        let key = both.get_face(ga).unwrap().surface;
        let charts: Vec<_> = faces[n..].iter()
            .filter(|&&f| matches!(both.face_surface(f), Ok(Surface::Torus { .. })))
            .map(|&f| Rechart::shared(key, f, both.get_face(f).unwrap().sense)).collect();
        let specs = Redescription::keeping_curves(both.carried_redescriptions(&charts).unwrap());
        both.set_face_surfaces_describing(charts, &specs, tol()).unwrap();
        topo::mint_pcurves(&mut both, tol()).unwrap();
        (both, ga, gb)
    }

    #[test]
    fn c_the_rest_against_patches() {
        let band = Band::linear(tol()).unwrap();
        let mut rng = test_utils::fuzz::start("rest_of_a_torus");
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        let mut checked = false;
        for clear in [true, false] {
            for case in 0..600 {
                let p = placed(&mut rng, (0.3, 2.4), clear);
                let q = match case % 3 {
                    0 => placed(&mut rng, (0.2, 1.5), clear),
                    1 => within(p, &mut rng),
                    _ => overt(p, &mut rng),
                };
                let Some(pose) = pose(p, q) else { continue };
                let (a, b) = (minted(p), minted(q));
                if !checked {
                    checked = true;
                    println!("  the patch: {} | the rest: {}", shape(&a.0, a.1), shape(&a.0, a.2));
                }
                let split = if clear { "clear of the cut" } else { "anywhere" };
                let mut put = |k: String| *t.entry(format!("{split:16} {k}")).or_insert(0) += 1;
                let r = chart_region_overlap(&a.0, a.2, &b.0, b.1, band);
                put(format!("two bodies: rest | patch {pose:9} -> {}", class(&r)));
                let hole = chart_region_overlap(&a.0, a.1, &b.0, b.1, band);
                put(format!("the rest reads as its hole does: {}", class(&r) == class(&hole)));
                let r = chart_region_overlap(&b.0, b.1, &a.0, a.2, band);
                put(format!("two bodies, swapped: patch {pose:9} | rest -> {}", class(&r)));
                let r = chart_region_overlap(&a.0, a.1, &b.0, b.1, band);
                put(format!("two bodies: control, hole's patch | patch {pose:9} -> {}", class(&r)));
                let r = chart_region_overlap(&a.0, a.2, &b.0, b.2, band);
                put(format!("two bodies: rest | rest ({pose:9}) -> {}", class(&r)));
                if case < 150 {
                    let (one, fa, fb) = on_one(&a, &b, a.2, b.1);
                    let r = chart_region_overlap(&one, fa, &one, fb, band);
                    put(format!("one body: rest | patch {pose:9} -> {}", class(&r)));
                }
            }
        }
        for (k, n) in t {
            println!("  {n:4} {k}");
        }
    }

    /// The donut less a notch between two meridian planes and above a third
    /// across them, by hand: its torus face's one loop is the notch's rim.
    fn notched(u: (f64, f64), v0: f64) -> (Body<f64>, FaceKey) {
        let p = Patch { u, v: (v0, PI - v0) };
        let (mut b, bottom, rest, he) = cut_torus(p);
        let chord = |b: &mut Body<f64>, he1, he2, x, y| {
            b.mef(MefSite::Chords { he1, he2 }, EdgeCurveSpec::line_between(x, y), FaceSurface::Inherit, tol())
                .unwrap_or_else(|e| panic!("chord: {e:?}")).face
        };
        let near = chord(&mut b, he[3], he[0], at(u.0, PI - v0), at(u.0, v0));
        let far = chord(&mut b, he[1], he[2], at(u.1, v0), at(u.1, PI - v0));
        let tang = |u: f64| Vec3::unit_z().cross(radial(u));
        let plane = |o, n, x| FaceSurface::New {
            surface: Surface::Plane { frame: geom::Frame::new(o, n, x) },
            sense: FaceSense::ALONG,
        };
        let z = Vec3::unit_z();
        for (f, s) in [
            (near, plane(at(u.0, v0), tang(u.0), radial(u.0))),
            (far, plane(at(u.1, v0), -tang(u.1), radial(u.1))),
            (bottom, plane(at(u.0, v0), z, Vec3::unit_x())),
        ] {
            b.set_face_surface_unvouched_for_tests(f, s).unwrap();
        }
        let edges: Vec<_> = b.edges().map(|(e, _)| e).collect();
        for e in edges {
            if let Err(why) = b.describe_at_rest(e, tol()) {
                println!("  describe {e:?}: {}", format!("{why:?}").chars().take(160).collect::<String>());
            }
        }
        topo::mint_pcurves(&mut b, tol()).unwrap();
        (b, rest)
    }
    fn say(f: &[topo::ValidationError]) -> String {
        f.iter().map(|f| format!("{f:?}").chars().take(230).collect::<String>()).collect::<Vec<_>>().join("\n      ")
    }
    fn turned(b: Body<f64>) -> B {
        finished("piece", b, tol())
    }
    /// A pad on the donut: a sector of a ring's block over `q`, less the donut.
    fn pad(donut: &B, u: (f64, f64)) -> B {
        let (lo, hi) = (R * 0.6, R * 1.6);
        let block = finished("wedge", common::cavity::prism(&sector_poly(u), lo, hi), tol());
        got(subtract(&block, donut, tol())).expect("a pad")
    }
    fn one_face_donut() -> B {
        use geom_core::{Arc2, Vec2};
        use profile::{Profile, RawLoop, Segment, SketchPlane};
        let circle = RawLoop::new([(p(BIG + R, 0.0), Segment::Arc(Arc2 {
            centre: p(BIG, 0.0), radius: R, sweep: TAU,
        }))]);
        let section = Profile::new(SketchPlane::xy(), vec![circle]).validate(tol()).unwrap();
        let axis = sweep::RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
        let whole = sweep::revolve(&section, axis, Revolution::Full, tol()).unwrap();
        let up = geom_core::RigidMotion::rotation_about_normalized_axis(
            Point3::origin(), Vec3::unit_x(), PI / 2.0).unwrap();
        turned(topo::transform_rigid(&whole.body, &up).unwrap())
    }
    fn tori(b: &Body<f64>) -> Vec<FaceKey> {
        b.faces().map(|(f, _)| f)
            .filter(|&f| matches!(b.face_surface(f), Ok(Surface::Torus { .. }))).collect()
    }

    /// The finished body, and what it is told of a pad at rest on it.
    #[test]
    fn c2_the_notched_donut_at_rest() {
        let band = Band::linear(tol()).unwrap();
        let donut = one_face_donut();
        println!("whole: {}", tori(&donut).iter().map(|&f| shape(&donut, f)).collect::<Vec<_>>().join("; "));
        let (b, rest) = notched((0.4, 1.3), 0.9);
        println!("by hand: {}", shape(&b, rest));
        match topo::finish(Built::of(b.clone()), tol()) {
            Ok(_) => println!("  finishes"),
            Err(e) => { println!("  refused (the torus face is {rest:?}):\n      {}", say(&e)); }
        }
        {
            let mut c = b.clone();
            c.set_face_sense(rest, FaceSense::AGAINST).unwrap();
            match topo::finish(Built::of(c.clone()), tol()) {
                Ok(h) => {
                    let v = topo::test_support::measure_unvalidated(&h, tol(), topo::test_support::pinned_resolution(tol()));
                    let whole = 2.0 * PI * PI * BIG * R * R;
                    println!("  the torus face's sense turned AGAINST: FINISHES; the donut holds {whole}, this measures {}",
                        format!("{v:?}").chars().take(400).collect::<String>());
                }
                Err(e) => println!("  the torus face's sense turned AGAINST:\n      {}", say(&e)),
            }
            // The sound body through the operations, which take a finished
            // body: as cut, its torus face keeps its seams.
        }
        let hand = b;
        for (what, u) in [("elsewhere", (2.0, 2.6)), ("across", (1.0, 1.7)), ("inside", (0.6, 1.1))] {
            let pad = pad(&donut, u);
            let hollow = tori(&pad)[0];
            println!("pad {what}: {}", shape(&pad, hollow));
            
            told(&hand, rest, &pad, hollow);
        }
        // The same notch, cut.
        for (name, whole) in [("one face", one_face_donut()), ("two faces", two_face_donut())] {
            let tool = finished("notch", common::cavity::prism(&sector_poly((0.4, 1.3)), 0.9_f64.sin() * R, 2.0), tol());
            let cut = got(subtract(&whole, &tool, tol())).unwrap();
            let faces = tori(&cut);
            println!("cut from {name}: {}", faces.iter().map(|&f| shape(&cut, f)).collect::<Vec<_>>().join("; "));
            for (what, u) in [("elsewhere", (2.0, 2.6)), ("across", (1.0, 1.7)), ("inside", (0.6, 1.1))] {
                let pad = pad(&whole, u);
                let mut said = Vec::new();
                for &h in &tori(&pad) {
                    for &f in &faces {
                        said.push(class(&glued_pair_overlap(&cut, f, &pad, h, CarrierPremise::Decided, band)));
                    }
                }
                println!("  pad {what}: {said:?}");
            }
        }
    }
    fn sector_poly(u: (f64, f64)) -> Vec<Point2<f64>> {
        let c = |r: f64, u: f64| p(r * u.cos(), r * u.sin());
        vec![c(1.0, u.0), c(4.5, u.0), c(4.5, u.1), c(1.0, u.1)]
    }
    fn two_face_donut() -> B {
        let ring = revolved(vec![(p(BIG + R, 0.0), 1.0), (p(BIG - R, 0.0), 1.0)]);
        let up = geom_core::RigidMotion::rotation_about_normalized_axis(
            Point3::origin(), Vec3::unit_x(), PI / 2.0).unwrap();
        turned(topo::transform_rigid(&ring, &up).unwrap())
    }
    /// The at-rest census of the pair, and the finish of its true record.
    fn told(a: &Body<f64>, fa: FaceKey, b: &B, fb: FaceKey) {
        let (one, x, y) = on_one(&(a.clone(), fa, fa), &((**b).clone(), fb, fb), fa, fb);
        let found = topo::validate_pseudomanifold(&one, &ContactRecords::default(), tol()).err().unwrap_or_default();
        let both: Vec<_> = found.iter().map(|f| format!("{f:?}"))
            .filter(|t| t.contains(&format!("{x:?}")) && t.contains(&format!("{y:?}")))
            .map(|t| t.chars().take(200).collect::<String>()).collect();
        let band = Band::linear(tol()).unwrap();
        println!("  door, on one record: {}", class(&chart_region_overlap(&one, x, &one, y, band)));
        println!("  census: {} findings, of the pair {both:?}", found.len());
        let c = Contact::new(&one, Cell::Face(x), Cell::Face(y)).unwrap();
        let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
        match topo::finish(Built::of(one).recording(rec), tol()) {
            Ok(_) => println!("  a record of the pair: finishes"),
            Err(e) => println!("  a record of the pair: {}", say(&e)),
        }
    }

    /// A donut whose boundary is a patch and the rest of its torus, finished:
    /// what each check says of the two faces.
    #[test]
    fn c4_a_donut_in_two_faces_at_the_gate() {
        let mut rng = test_utils::fuzz::start("rest_at_the_gate");
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for case in 0..120 {
            let p = placed(&mut rng, (0.3, 2.4), case % 2 == 0);
            let (b, patch, rest) = minted(p);
            for (what, body) in [("as built", b.clone()), ("the rest's sense turned back", {
                let mut c = b.clone();
                let s = c.get_face(rest).unwrap().sense;
                c.set_face_sense(rest, if s == FaceSense::ALONG { FaceSense::AGAINST } else { FaceSense::ALONG }).unwrap();
                c
            })] {
                let said = match topo::finish(Built::of(body), tol()) {
                    Ok(_) => "finishes".to_owned(),
                    Err(e) => e.iter().map(|f| {
                        let t = format!("{f:?}");
                        let on = if t.contains(&format!("{rest:?}")) { "rest" } else if t.contains(&format!("{patch:?}")) { "patch" } else { "-" };
                        format!("{} on {on}", t.split([' ', '{', '(']).next().unwrap())
                    }).collect::<Vec<_>>().join(", "),
                };
                *t.entry(format!("{what}: {said}")).or_insert(0) += 1;
            }
        }
        for (k, n) in t {
            println!("  {n:4} {k}");
        }
    }

    /// The same gate over holes of six sides (an L in the chart).
    #[test]
    fn c5_an_l_shaped_hole_at_the_gate() {
        let band = Band::linear(tol()).unwrap();
        let mut rng = test_utils::fuzz::start("rest_l");
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        for _ in 0..60 {
            let p = placed(&mut rng, (0.6, 2.4), true);
            let (um, vm) = (p.u.0 + rng.range(0.3, 0.7) * (p.u.1 - p.u.0), p.v.0 + rng.range(0.3, 0.7) * (p.v.1 - p.v.0));
            let c = [(p.u.0, p.v.0), (p.u.1, p.v.0), (p.u.1, vm), (um, vm), (um, p.v.1), (p.u.0, p.v.1)];
            let arc = |a: (f64, f64), b: (f64, f64)| if a.1 == b.1 { parallel(a.1, (a.0, b.0)) } else { meridian(a.0, (a.1, b.1)) };
            let mut b = Body::<f64>::new();
            let seed = b.mvfs(at(c[0].0, c[0].1), FaceSense::ALONG).unwrap();
            b.set_face_surface(seed.face, FaceSurface::New { surface: torus(), sense: FaceSense::ALONG }).unwrap();
            let first = b.mev(MevSite::Lone { r#loop: seed.r#loop }, at(c[1].0, c[1].1), arc(c[0], c[1]), tol()).unwrap();
            let mut last = first.he_minus;
            for i in 1..5 {
                last = b.mev(MevSite::Fan { he1: last, he2: last }, at(c[i + 1].0, c[i + 1].1), arc(c[i], c[i + 1]), tol()).unwrap().he_minus;
            }
            let rest = b.mef(MefSite::Chords { he1: last, he2: first.he_plus }, arc(c[5], c[0]), FaceSurface::Inherit, tol()).unwrap().face;
            topo::mint_pcurves(&mut b, tol()).unwrap();
            assert_eq!(shape(&b, rest), "outer bounds the rest, rings []");
            let q = Patch { u: (p.u.1 + 0.05, p.u.1 + 0.3), v: p.v };
            let far = minted(q);
            *t.entry(format!("door: rest | patch beside the hole -> {}", class(&chart_region_overlap(&b, rest, &far.0, far.1, band)))).or_insert(0) += 1;
            let said = topo::finish(Built::of(b), tol()).err().unwrap();
            let on = said.iter().any(|f| format!("{f:?}") == format!("CurvedSenseInverted {{ face: {rest:?} }}"));
            *t.entry(format!("gate says the rest is inverted: {on}")).or_insert(0) += 1;
        }
        for (k, n) in t {
            println!("  {n:4} {k}");
        }
    }

    /// The finished donut a cut notches, its torus face the whole chart square
    /// with the notch a ring, against pads all round it: read by the door,
    /// and the true record of the pair by the finish.
    #[test]
    fn c7_the_cut_donut_against_pads_all_round() {
        let band = Band::linear(tol()).unwrap();
        let hole = (0.4, 1.3);
        for (name, whole) in [("one face", one_face_donut()), ("two faces", two_face_donut())] {
            let tool = finished("notch", common::cavity::prism(&sector_poly(hole), 0.9_f64.sin() * R, 2.0), tol());
            let cut = got(subtract(&whole, &tool, tol())).unwrap();
            let mut t: BTreeMap<String, usize> = BTreeMap::new();
            for body in [&whole, &cut] {
                let what = if core::ptr::eq(body, &whole) { "whole" } else { "notched" };
                for i in 0..24 {
                    let u = (0.03 + f64::from(i) * TAU / 24.0, 0.03 + f64::from(i) * TAU / 24.0 + 0.2);
                    let pose = if what == "whole" || u.0 > hole.1 || u.1 < hole.0 { "sharing" }
                        else if u.0 > hole.0 && u.1 < hole.1 { "in the hole or beside" } else { "across" };
                    let pad = pad(&whole, u);
                    let hollow = tori(&pad);
                    assert_eq!(hollow.len(), if name == "one face" { 1 } else { hollow.len() });
                    let mut said: Vec<(String, FaceKey, FaceKey)> = Vec::new();
                    for &h in &hollow {
                        for f in tori(body) {
                            said.push((class(&glued_pair_overlap(body, f, &pad, h, CarrierPremise::Decided, band)), f, h));
                        }
                    }
                    let row: Vec<_> = said.iter().map(|(s, ..)| s.as_str()).collect();
                    let mut told = String::new();
                    if pose == "sharing" && row.len() == 1 {
                        let (_, f, h) = &said[0];
                        let mut both: Body<f64> = (**body).clone();
                        topo::graft_disjoint(&mut both, &pad).unwrap();
                        let key = |f: FaceKey, of: &Body<f64>, past: usize| {
                            let at = of.faces().position(|(k, _)| k == f).unwrap() + past;
                            both.faces().nth(at).unwrap().0
                        };
                        let (x, y) = (key(*f, body, 0), key(*h, &pad, body.faces().count()));
                        let c = Contact::new(&both, Cell::Face(x), Cell::Face(y)).unwrap();
                        let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
                        told = match topo::finish(Built::of(both).recording(rec), tol()) {
                            Ok(_) => " | its true record: finishes".into(),
                            Err(e) => format!(" | its true record: {}", format!("{:?}", e.iter().next()).chars().take(200).collect::<String>()),
                        };
                    }
                    *t.entry(format!("{what:8} pad {pose:22} {row:?}{told}")).or_insert(0) += 1;
                    if i % 8 == 0 {
                        let span = |b: &Body<f64>, f: FaceKey| {
                            let lift = b.loop_lift(b.get_face(f).unwrap().outer).unwrap();
                            let pts: Vec<_> = (0..lift.rows().len()).map(|r| lift.joint_point(r)).collect();
                            let ends = |g: fn(&Point2<f64>) -> f64| {
                                let v: Vec<f64> = pts.iter().map(g).collect();
                                (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max))
                            };
                            format!("u {:.2?} v {:.2?}", ends(|p| p.x), ends(|p| p.y))
                        };
                        for &(ref s, f, h) in &said {
                            println!("  {name} {what}: {s}: the donut's face {} | the pad's {}", span(body, f), span(&pad, h));
                        }
                    }
                }
            }
            println!("== {name}");
            for (k, n) in t {
                println!("  {n:3} {k}");
            }
        }
    }

    /// A record of the pad's hollow and the donut's tube, true (the pad at
    /// rest) and false (the pad lifted, and the hollow against no wall of it),
    /// by the finish and by the whole at-rest gate.
    #[test]
    fn c8_a_true_and_a_false_record_on_a_donut() {
        let band = Band::linear(tol()).unwrap();
        let hole = (0.4, 1.3);
        let whole = one_face_donut();
        let tool = finished("notch", common::cavity::prism(&sector_poly(hole), 0.9_f64.sin() * R, 2.0), tol());
        let cut = got(subtract(&whole, &tool, tol())).unwrap();
        for (name, body) in [("whole", &whole), ("notched", &cut), ("two faces", &two_face_donut())] {
            for lift in [0.0, 1.0e-3, 0.5, 5.0] {
                let pad = pad(&whole, (2.0, 2.2));
                let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, lift)).unwrap();
                let pad = topo::transform_rigid(&pad, &up).unwrap();
                let mut both: Body<f64> = (**body).clone();
                topo::graft_disjoint(&mut both, &pad).unwrap();
                let on = tori(&both);
                let (&y, xs) = on.split_last().unwrap();
                for &x in xs {
                    let door = class(&glued_pair_overlap(&both, x, &both, y, CarrierPremise::Decided, band));
                    let c = Contact::new(&both, Cell::Face(x), Cell::Face(y)).unwrap();
                    let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
                    let gate = topo::validate_pseudomanifold(&both, &rec, tol()).err().unwrap_or_default();
                    let of = |e: &topo::ValidationError| format!("{e:?}").chars().take(110).collect::<String>();
                    let fin = match topo::finish(Built::of(both.clone()).recording(rec), tol()) {
                        Ok(_) => "FINISHES".to_owned(),
                        Err(e) => e.iter().map(of).collect::<Vec<_>>().join(" + "),
                    };
                    println!("  {name:9} {x:?}/{y:?} lifted {lift}: faces {} door {door} | finish: {fin} | gate {:?}", both.faces().count(), gate.iter().map(of).collect::<Vec<_>>());
                }
            }
        }
    }

    /// The branch's own donut row in every pose of notch and pad: which poses
    /// draw the two more than a period apart.
    #[test]
    fn c9_a_notched_donut_under_quadrant_pads() {
        let band = Band::linear(tol()).unwrap();
        let quad = |q: usize, z: (f64, f64)| {
            let (x, y) = [((0.0, 4.0), (0.0, 4.0)), ((-4.0, 0.0), (0.0, 4.0)), ((-4.0, 0.0), (-4.0, 0.0)), ((0.0, 4.0), (-4.0, 0.0))][q];
            finished("block", brick::<f64>(x, y, z, tol()), tol())
        };
        let whole = {
            use geom_core::{Arc2, Vec2};
            use profile::{Profile, RawLoop, Segment, SketchPlane};
            let circle = RawLoop::new([(p(2.5, 0.0), Segment::Arc(Arc2 { centre: p(2.0, 0.0), radius: 0.5, sweep: TAU }))]);
            let section = Profile::new(SketchPlane::xy(), vec![circle]).validate(tol()).unwrap();
            let axis = sweep::RevolveAxis { origin: p(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
            let ring = sweep::revolve(&section, axis, Revolution::Full, tol()).unwrap();
            let up = geom_core::RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_x(), PI / 2.0).unwrap();
            finished("donut", topo::transform_rigid(&ring.body, &up).unwrap(), tol())
        };
        let span = |b: &Body<f64>, f: FaceKey| {
            let lift = b.loop_lift(b.get_face(f).unwrap().outer).unwrap();
            let pts: Vec<_> = (0..lift.rows().len()).map(|r| lift.joint_point(r)).collect();
            let ends = |g: fn(&Point2<f64>) -> f64| {
                let v: Vec<f64> = pts.iter().map(g).collect();
                (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max))
            };
            format!("u {:.2?} v {:.2?}", ends(|p| p.x), ends(|p| p.y))
        };
        for (side, notch_z, pad_z) in [("top", (0.4, 2.0), (0.3, 0.8)), ("bottom", (-2.0, -0.4), (-0.8, -0.3))] {
            for n in 0..4 {
                let cut = got(subtract(&whole, &quad(n, notch_z), tol())).unwrap();
                for q in (0..4).filter(|&q| q != n) {
                    let pad = got(subtract(&quad(q, pad_z), &whole, tol())).unwrap();
                    let (d, h) = (tori(&cut), tori(&pad));
                    let r = glued_pair_overlap(&cut, d[0], &pad, h[0], CarrierPremise::Decided, band);
                    println!("  {side} notch q{n} pad q{q} ({}/{} walls): {} | donut {} | pad {}",
                        d.len(), h.len(), class(&r), span(&cut, d[0]), span(&pad, h[0]));
                }
            }
        }
    }

    /// Records on a donut that are false or true by construction, by the
    /// finish: the tube against every face of a pad at rest, lifted or
    /// elsewhere, and the hollows of two pads on one torus that do not touch.
    #[test]
    fn c10_which_false_records_the_finish_takes() {
        let whole = one_face_donut();
        let fin = |both: &Body<f64>, x: FaceKey, y: FaceKey| {
            let c = Contact::new(both, Cell::Face(x), Cell::Face(y)).unwrap();
            let rec = ContactRecords::from_iter(vec![Cited::new(c, Cites::decided(0))]);
            match topo::finish(Built::of(both.clone()).recording(rec), tol()) {
                Ok(_) => "FINISHES".to_owned(),
                Err(e) => e.iter().map(|e| format!("{e:?}").chars().take(100).collect::<String>())
                    .collect::<Vec<_>>().join(" + "),
            }
        };
        let hole = (0.4, 1.3);
        let tool = finished("notch", common::cavity::prism(&sector_poly(hole), 0.9_f64.sin() * R, 2.0), tol());
        let cut = got(subtract(&whole, &tool, tol())).unwrap();
        for (name, donut) in [("whole", &whole), ("notched", &cut)] {
            for lift in [0.0, 1.0e-6, 1.0e-3, 1.0e-2, 0.1, 0.5] {
                let up = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, lift)).unwrap();
                let pad = topo::transform_rigid(&pad(&whole, (2.0, 2.2)), &up).unwrap();
                let mut both: Body<f64> = (**donut).clone();
                let had: std::collections::BTreeSet<_> = both.faces().map(|(f, _)| f).collect();
                topo::graft_disjoint(&mut both, &pad).unwrap();
                let tube = tori(&both)[0];
                for (f, _) in both.faces().filter(|(f, _)| !had.contains(f)) {
                    let kind = both.face_surface(f).unwrap().kind();
                    println!("  {name} pad lifted {lift}: tube | pad's {kind:?} {f:?}: {}", fin(&both, tube, f));
                }
            }
        }
        // One torus, no touch: a pad in the notch against the notched tube,
        // and two pads on the whole donut far apart, or side by side.
        let mut both: Body<f64> = (*cut).clone();
        topo::graft_disjoint(&mut both, &pad(&whole, (0.7, 0.9))).unwrap();
        let on = tori(&both);
        println!("  pad in the notch, over the hole: tube | hollow: {}", fin(&both, on[0], on[1]));
        for u in [(4.0, 4.2), (2.21, 2.4)] {
            let mut both: Body<f64> = (*whole).clone();
            topo::graft_disjoint(&mut both, &pad(&whole, (2.0, 2.2))).unwrap();
            topo::graft_disjoint(&mut both, &pad(&whole, u)).unwrap();
            let on = tori(&both);
            println!("  two pads, second over {u:?}: hollow | hollow: {}", fin(&both, on[1], on[2]));
        }
    }

    /// Which torus faces the operations hand out: random boxes, sectors,
    /// balls and donuts cut from, met with and joined to a donut.
    #[test]
    fn c3_what_the_operations_hand_out() {
        let mut rng = test_utils::fuzz::start("rest_handed_out");
        let mut t: BTreeMap<String, usize> = BTreeMap::new();
        let from = std::time::Instant::now();
        for whole in [one_face_donut(), two_face_donut()] {
            let half = from.elapsed();
            let kind: usize = std::env::var("KIND").map_or(1, |k| k.parse().unwrap());
            for case in 0..400 {
                if (from.elapsed() - half).as_secs() > 130 {
                    println!("  {case} tools");
                    break;
                }
                let c = (rng.range(-PI, PI), rng.range(-PI, PI));
                let q = at(c.0, c.1);
                let w = [rng.range(0.1, 0.6), rng.range(0.1, 0.6), rng.range(0.1, 0.6)];
                let tool = match kind {
                    0 => finished("b", brick::<f64>((q.x - w[0], q.x + w[0]), (q.y - w[1], q.y + w[1]), (q.z - w[2], q.z + w[2]), tol()), tol()),
                    1 => {
                        let u = (c.0, c.0 + 2.0 * w[0]);
                        let z = R * rng.range(-0.8, 0.8);
                        finished("s", common::cavity::prism(&sector_poly(u), z, z + 2.0), tol())
                    }
                    2 => finished("ball", sweep::test_support::ball_poled_z(w[0], q - Point3::origin(), tol()), tol()),
                    // A far slab: one plane meets the donut in one oval.
                    _ => {
                        let x = BIG + R * rng.range(-0.6, 0.9);
                        let b = brick::<f64>((x, 6.0), (-6.0, 6.0), (-6.0, 6.0), tol());
                        let turn = geom_core::RigidMotion::rotation_about_normalized_axis(Point3::origin(), Vec3::unit_z(), c.0).unwrap();
                        finished("slab", topo::transform_rigid(&b, &turn).unwrap(), tol())
                    }
                };
                let ops: &[&str] = if kind == 1 { &["less", "met with", "joined to"] } else { &["less"] };
                for &op in ops {
                    let r = match op {
                        "less" => subtract(&whole, &tool, tol()),
                        "met with" => intersect(&whole, &tool, tol()),
                        _ => topo::union(&whole, &tool, tol()),
                    };
                    let Some(b) = got(r) else {
                        *t.entry(format!("{op}: no body")).or_insert(0) += 1;
                        continue;
                    };
                    for f in tori(&b) {
                        *t.entry(format!("{op}: {}", shape(&b, f))).or_insert(0) += 1;
                    }
                }
            }
        }
        for (k, n) in t {
            println!("  {n:4} {k}");
        }
    }
}

/// Closed spline walls whose every edge is an iso line of the chart, two
/// solids of one net on one record: the poses that can reach the seam gate
/// on a spline. Which faces share is read off their spans round the wall.
#[test]
fn b3_closed_spline_walls_of_iso_lines() {
    use topo::construction::{Construct, Rechart, Redescription};
    let wall = topo::test_support::barrel(1.0, 0.0);
    let band = Band::linear(tol()).unwrap();
    for axis in [geom_brep::ssi::ChartAxis::U, geom_brep::ssi::ChartAxis::V] {
        let mut tally: BTreeMap<String, usize> = BTreeMap::new();
        let cuts = [(0.25, 0.75), (0.1, 0.6), (0.3, 0.5), (0.4, 0.9), (0.05, 0.45), (0.6, 0.95)];
        for &c in &cuts {
            for &d in &cuts {
                let build = |c| topo::test_support::barrel_solid_split_on_the_seam(&wall, axis, c, tol());
                let mut both = build(c);
                topo::graft_disjoint(&mut both, &build(d)).unwrap();
                let on: Vec<_> = both.faces().map(|(f, _)| f)
                    .filter(|&f| matches!(both.face_surface(f), Ok(Surface::Nurbs(_)))).collect();
                let (mine, theirs) = on.split_at(on.len() / 2);
                let key = both.get_face(mine[0]).unwrap().surface;
                let charts: Vec<_> = on.iter().filter(|&&f| both.get_face(f).unwrap().surface != key)
                    .map(|&f| Rechart::shared(key, f, both.get_face(f).unwrap().sense)).collect();
                let specs = Redescription::keeping_curves(both.carried_redescriptions(&charts).unwrap());
                if let Err(e) = both.set_face_surfaces_describing(charts, &specs, tol()) {
                    *tally.entry(format!("not on one record: {}", class_of(&e))).or_insert(0) += 1;
                    continue;
                }
                if let Err(e) = topo::mint_pcurves(&mut both, tol()) {
                    *tally.entry(format!("not minted: {}", class_of(&e))).or_insert(0) += 1;
                    continue;
                }
                let span = |f: FaceKey| {
                    let lift = both.loop_lift(both.get_face(f).unwrap().outer).unwrap();
                    let v: Vec<f64> = (0..lift.rows().len()).map(|r| lift.joint_point(r))
                        .map(|p| if axis == geom_brep::ssi::ChartAxis::U { p.x } else { p.y }).collect();
                    (v.iter().copied().fold(f64::MAX, f64::min), v.iter().copied().fold(f64::MIN, f64::max))
                };
                for &f in mine {
                    for &g in theirs {
                        let (s, t) = (span(f), span(g));
                        let meet = |k: f64| s.1.min(t.1 + k) - s.0.max(t.0 + k) > 1e-6;
                        let drawn = meet(0.0);
                        let share = [-2.0, -1.0, 0.0, 1.0, 2.0].into_iter().any(meet);
                        let r = chart_region_overlap(&both, f, &both, g, band);
                        let hull = s.1.max(t.1) - s.0.min(t.0);
                        if share && r == Ok(ChartOverlap::Empty) {
                            println!("  WRONG Empty {s:?} {t:?}");
                        }
                        *tally.entry(format!(
                            "share {share:5} where drawn {drawn:5} hull over a period {:5} -> {}",
                            hull > 1.0 + 1e-9, class(&r)
                        )).or_insert(0) += 1;
                    }
                }
            }
        }
        println!("== closed in {axis:?}");
        for (k, n) in tally {
            println!("  {n:3} {k}");
        }
    }
}

fn class_of(e: &impl std::fmt::Debug) -> String {
    format!("{e:?}").chars().take(160).collect()
}
