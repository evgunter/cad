//! A review probe: what the census finds of two solids at rest, by shape,
//! with the time that it takes. Run on two trees and compare.
#![allow(unused_imports, dead_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::{PI, TAU};
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use std::collections::BTreeMap;
use sweep::test_support::{extruded, sketch_at};
use topo::{Assembled, Body, Cell, Cited, Cites, Contact, ContactRecords, ValidationError};

type L = Vec<(f64, f64, f64)>;
fn tol() -> Tol {
    Tol::witness()
}
fn lp(l: &L) -> ProfileLoop<f64> {
    bulge_loop(l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect())
}
fn solid(loops: &[L], z0: f64, h: f64) -> Body<f64> {
    extruded(sketch_at(z0), loops.iter().map(lp).collect(), h, tol())
}
fn rect(x0: f64, y0: f64, x1: f64, y1: f64) -> L {
    vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)]
}
/// A circle of three arcs, from azimuth `a`.
fn circ(x: f64, y: f64, r: f64, a: f64) -> L {
    let b = (TAU / 12.0).tan();
    (0..3)
        .map(|i| {
            let t = a + TAU * f64::from(i) / 3.0;
            (x + r * t.cos(), y + r * t.sin(), b)
        })
        .collect()
}
/// `n` teeth of four sides each.
fn gear(x: f64, y: f64, r: f64, n: usize, a: f64) -> L {
    (0..4 * n)
        .map(|i| {
            let t = a + TAU * i as f64 / (4 * n) as f64;
            let q = if i % 4 < 2 { r } else { 0.9 * r };
            (x + q * t.cos(), y + q * t.sin(), 0.0)
        })
        .collect()
}
fn round_rect(w: f64, d: f64, r: f64) -> L {
    let b = (PI / 8.0).tan();
    vec![
        (r, 0.0, 0.0),
        (w - r, 0.0, b),
        (w, r, 0.0),
        (w, d - r, b),
        (w - r, d, 0.0),
        (r, d, b),
        (0.0, d - r, 0.0),
        (0.0, r, b),
    ]
}
/// A comb along x: `n` teeth down from a spine.
fn comb(n: usize) -> L {
    let mut l = vec![];
    for i in 0..n {
        let x = i as f64;
        l.push((x, 0.0, 0.0));
        l.push((x + 0.3, 0.0, 0.0));
        if i + 1 < n {
            l.push((x + 0.3, 9.0, 0.0));
            l.push((x + 1.0, 9.0, 0.0));
        }
    }
    l.push((n as f64 - 0.7, 10.0, 0.0));
    l.push((0.0, 10.0, 0.0));
    l
}
fn turned(l: &L, about: (f64, f64), a: f64) -> L {
    l.iter()
        .map(|&(x, y, b)| {
            let (dx, dy) = (x - about.0, y - about.1);
            (
                about.0 + dx * a.cos() - dy * a.sin(),
                about.1 + dx * a.sin() + dy * a.cos(),
                b,
            )
        })
        .collect()
}
fn name(e: &ValidationError) -> String {
    let s = format!("{e:?}");
    let take = |s: &str| {
        s.chars()
            .take_while(|c| c.is_alphanumeric())
            .collect::<String>()
    };
    let k = take(&s);
    let sub = s
        .split_once("contact: ")
        .or_else(|| s.split_once("reason: "))
        .or_else(|| s.split_once("ChartRegion("))
        .map(|(_, r)| take(r))
        .unwrap_or_default();
    format!("{k}/{sub}")
}
fn kinds<'a>(es: impl IntoIterator<Item = &'a ValidationError>) -> BTreeMap<String, usize> {
    let mut m = BTreeMap::new();
    for e in es {
        *m.entry(name(e)).or_insert(0) += 1;
    }
    m
}
/// The seat's two faces and the foot's corners on the other's plane, recorded.
fn main() {
    let step = solid(
        &[vec![
            (0.0, 0.0, 0.0),
            (4.0, 0.0, 0.0),
            (4.0, 1.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 2.0, 0.0),
            (0.0, 2.0, 0.0),
        ]],
        0.0,
        4.0,
    );
    let post = |l: L| {
        let b = solid(&[l], 1.0, 0.5);
        let m = Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            -PI / 2.0,
        );
        topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap()
    };
    for (what, l) in [
        ("sunk 0.2", circ(1.3, -2.0, 0.5, 0.0)),
        ("sunk 0.2 turned", circ(1.3, -2.0, 0.5, PI)),
        ("sunk 0.01", circ(1.49, -2.0, 0.5, 0.0)),
        ("tangent", circ(1.5, -2.0, 0.5, 0.0)),
        ("clear", circ(2.5, -2.0, 0.5, 0.0)),
        ("square sunk 0.2", rect(0.8, -2.5, 1.8, -1.5)),
    ] {
        let mut body = step.clone();
        let tread = body
            .faces()
            .find(|&(f, _)| {
                matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
            if (frame.origin().y - 1.0).abs() < 1e-9 && frame.axis().y.abs() > 0.5)
            })
            .unwrap()
            .0;
        topo::graft_disjoint_all_keyed(&mut body, &post(l)).unwrap();
        let foot = body
            .faces()
            .find(|&(f, _)| {
                f != tread
                    && matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
            if (frame.origin().y - 1.0).abs() < 1e-9 && frame.axis().y.abs() > 0.5)
            })
            .unwrap()
            .0;
        let of =
            |cells: Vec<(Cell, Cell)>| {
                let mut r = ContactRecords::default();
                r.extend(cells.into_iter().map(|(a, b)| {
                    Cited::new(Contact::new(&body, a, b).unwrap(), Cites::decided(0))
                }));
                r
            };
        let gate = |r: &ContactRecords| {
            topo::validate_pseudomanifold(&body, r, tol())
                .err()
                .unwrap_or_default()
        };
        println!(
            "{what}: nothing recorded {:?}",
            kinds(&gate(&ContactRecords::default()))
        );
        let pair = vec![(Cell::Face(tread), Cell::Face(foot))];
        println!("  pair {:?}", kinds(&gate(&of(pair.clone()))));
        let joints: Vec<_> = body
            .vertex_points()
            .filter(|(_, p)| (p.y - 1.0).abs() < 1e-9 && p.x > 1.0 + 1e-6 && p.x < 3.9)
            .map(|(v, _)| (Cell::Vertex(v), Cell::Face(tread)))
            .collect();
        let left = gate(&of(joints.clone()));
        println!("  {} joints {:?}", joints.len(), kinds(&left));
        let left = gate(&of([pair, joints].concat()));
        println!("  pair and joints {:?}", kinds(&left));
        // And every touch it then names, until it names no more.
        let mut r = ContactRecords::default();
        for pass in 0..4 {
            let left = gate(&r);
            let new: Vec<_> = left
                .iter()
                .filter_map(topo::census_contact_row)
                .map(|row| row.cells)
                .collect();
            println!("  every touch named, pass {pass}: {:?}", kinds(&left));
            if new.is_empty() {
                break;
            }
            r.extend(
                new.into_iter()
                    .filter_map(|[a, b]| Contact::new(&body, a, b).ok())
                    .map(|c| Cited::new(c, Cites::decided(0))),
            );
        }
    }
}
