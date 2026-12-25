//! Review probe: pairs of trims of one wall whose shared cells are known
//! by construction, over the kinds of surface that wrap.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

#[path = "common/mod.rs"]
mod common;
#[path = "a_loop_round_its_wall_bounds_no_chart_region.rs"]
mod a_loop_round_its_wall_bounds_no_chart_region;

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

fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> B {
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
    let c = p(0.4, 0.5);
    let (lo, hi) = (p(1.0, 0.0), p(1.0, 1.0));
    run("torus", &solid(1.0, 1.0, common::bulge(lo, hi, c)));
}
#[test]
fn a_sphere_zone_with_a_seam() {
    let c = p(0.0, 0.5);
    let (lo, hi) = (p(1.0, 0.0), p(1.0, 1.0));
    run("sphere", &solid(1.0, 1.0, common::bulge(lo, hi, c)));
}
