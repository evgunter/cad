//! Review probe: a joined edge's carried touch record.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]
use core::sync::atomic::Ordering::Relaxed;
use geom_core::{Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, finished, sketch_from_axes};
use topo::AtRestBody;
use topo::boolean::BooleanResult;

use crate::line_contact_support::circle;

fn tol() -> Tol {
    Tol::witness()
}

/// Unit rod about the y axis, its top line at z = 0.
fn rod(half: f64) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(0.0, -half, -1.0),
        Vec3::unit_z(),
        Vec3::unit_x(),
        tol(),
    );
    let c = circle((0.0, 0.0), 1.0, core::f64::consts::FRAC_PI_2);
    finished("rod", extruded(plane, vec![c], 2.0 * half, tol()), tol())
}

/// A square bar along x on its lowest edge, y = z = 0.
fn bar(x0: f64, x1: f64) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(x0, 0.0, 0.0),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    let p = |y, z| (Point2::new(y, z), 0.0);
    let l = bulge_loop(vec![p(0.0, 0.0), p(1.0, 1.0), p(0.0, 2.0), p(-1.0, 1.0)]);
    finished("bar", extruded(plane, vec![l], x1 - x0, tol()), tol())
}

type Got = Result<topo::BooleanBody<f64>, String>;

fn show(r: Result<BooleanResult<f64>, topo::BooleanError>) -> Got {
    match r {
        Ok(BooleanResult::Body(b)) => Ok(b),
        Ok(_) => Err("no body".into()),
        Err(e) => Err(format!("{e:?}").chars().take(900).collect()),
    }
}

fn tell(what: &str, r: &Got) {
    match r {
        Err(e) => println!("  {what}: REFUSED {e}"),
        Ok(b) => {
            let kinds: Vec<_> = b.contacts().kinds().collect();
            println!("  {what}: ok, records {kinds:?}");
            for k in b.contacts().edge_face() {
                let ends = <[_; 2]>::from(b.body.edge_vertices(k.0).unwrap()).map(|v| {
                    let (_, p) = b.body.vertex_points().find(|(w, _)| *w == v).unwrap();
                    (p.x, p.y, p.z)
                });
                println!("     ef {ends:?}");
            }
        }
    }
}

fn both(f: impl Fn()) {
    for old in [true, false] {
        topo::PROBE_OLD_ARM.store(old, Relaxed);
        println!("== {}", if old { "main's arm" } else { "the PR's" });
        f();
    }
}

/// A run's scale: a point `s` off the touch stands `0.1·zero` off the rod.
fn unit() -> f64 {
    (0.2 * Band::linear(tol()).unwrap().zero()).sqrt()
}

#[test]
fn joined_probe_union() {
    let s = unit();
    println!("eps {:e}, s {s:e}", tol().eps());
    both(|| {
        for (v, w) in [(0.5 * s, s), (-0.5 * s, s), (0.5 * s, 1.5), (-0.5 * s, 1.5)] {
            println!(" bars meet at {:.1}s, end at {:.3e}", v / s, w);
            let (left, right) = (bar(-1.5, v), bar(v, w));
            for (what, first, second) in [("left", &left, &right), ("right", &right, &left)] {
                let one = show(topo::union(&rod(2.0), first, tol()));
                tell(&format!("rod+{what}"), &one);
                if let Ok(one) = one {
                    let two = show(topo::union(&one.body, second, tol()));
                    tell(&format!("rod+{what}+other"), &two);
                }
            }
        }
        let whole = show(topo::union(&rod(2.0), &bar(-1.5, s), tol()));
        tell("rod+one bar ending at s", &whole);
    });
    panic!("red to show its output");
}

#[test]
fn joined_probe_cut() {
    let s = unit();
    both(|| {
        let whole = show(topo::union(&rod(2.0), &bar(-1.5, 1.5), tol()));
        tell("rod+bar", &whole);
        let Ok(whole) = whole else { return };
        let plane =
            topo::test_support::split_plane(Point3::new(s, 0.0, 0.0), Vec3::unit_x(), tol());
        match topo::split(&whole.body, &plane, tol()) {
            Ok(r) => println!("  split ok: {}", format!("{r:?}").len()),
            Err(e) => println!(
                "  split REFUSED {}",
                format!("{e:?}").chars().take(900).collect::<String>()
            ),
        }
        let block = |x: (f64, f64), z| {
            finished(
                "block",
                sweep::test_support::brick::<f64>(x, (-3.0, 3.0), z, tol()),
                tol(),
            )
        };
        let r = show(topo::subtract(
            &whole.body,
            &block((s, 4.0), (-4.0, 4.0)),
            tol(),
        ));
        tell("whole - block past s", &r);
        let r = show(topo::intersect(
            &whole.body,
            &block((-4.0, s), (-4.0, 4.0)),
            tol(),
        ));
        tell("whole * block to s", &r);
    });
    panic!("red to show its output");
}

/// A slab with its top at z = 1.
fn slab() -> AtRestBody<f64> {
    let b = sweep::test_support::brick::<f64>((-2.0, 2.0), (0.0, 4.0), (0.0, 1.0), tol());
    finished("slab", b, tol())
}

/// Half a unit disc's piece over arc offsets `a0..a1` from its lowest
/// point, standing on its tilted rim on the slab's top at x = 0, y = 2:
/// the arc, and straight up from its two ends to the centre's height.
fn piece(a0: f64, a1: f64) -> AtRestBody<f64> {
    let (r, up) = (0.5, Vec3::new(0.0, 0.6, 0.8));
    let centre = Point3::new(0.0, 2.0, 1.0) + up * r;
    let plane = sketch_from_axes(centre, Vec3::unit_x(), up, tol());
    let at = |a: f64| Point2::new(r * (a / r).sin(), -r * (a / r).cos());
    let (p, q) = (at(a0), at(a1));
    let bulge = ((a1 - a0) / r / 4.0).tan();
    let l = bulge_loop(vec![
        (p, bulge),
        (q, 0.0),
        (Point2::new(q.x, 0.0), 0.0),
        (Point2::new(p.x, 0.0), 0.0),
    ]);
    finished("piece", extruded(plane, vec![l], 0.25, tol()), tol())
}

/// Arc length from the touch at which the rim stands `0.1 zero` off.
fn arc_unit() -> f64 {
    (2.0 * 0.5 * 0.1 * Band::linear(tol()).unwrap().zero() / 0.8).sqrt()
}

#[test]
fn joined_probe_disc_union() {
    let s = arc_unit();
    println!("eps {:e}, s {s:e}", tol().eps());
    both(|| {
        for (v, w) in [
            (0.5 * s, s),
            (-0.5 * s, s),
            (-0.5 * s, 0.5 * s),
            (0.5 * s, 0.4),
            (-0.5 * s, 0.4),
        ] {
            println!(" pieces meet at {:.1}s, end at {:.3e}", v / s, w);
            let (left, right) = (piece(-0.4, v), piece(v, w));
            for (what, first, second) in [("left", &left, &right), ("right", &right, &left)] {
                let one = show(topo::union(&slab(), first, tol()));
                tell(&format!("slab+{what}"), &one);
                if let Ok(one) = one {
                    let two = show(topo::union(&one.body, second, tol()));
                    tell(&format!("slab+{what}+other"), &two);
                }
            }
        }
        let whole = show(topo::union(&slab(), &piece(-0.4, s), tol()));
        tell("slab+one piece ending at s", &whole);
    });
    panic!("red to show its output");
}

#[test]
fn joined_probe_disc_cut() {
    let s = arc_unit();
    both(|| {
        let whole = show(topo::union(&slab(), &piece(-0.4, 0.4), tol()));
        tell("slab+piece", &whole);
        let Ok(whole) = whole else { return };
        let plane =
            topo::test_support::split_plane(Point3::new(s, 0.0, 0.0), Vec3::unit_x(), tol());
        match topo::split(&whole.body, &plane, tol()) {
            Ok(r) => println!("  split ok: {}", format!("{r:?}").len()),
            Err(e) => println!(
                "  split REFUSED {}",
                format!("{e:?}").chars().take(900).collect::<String>()
            ),
        }
        let block = |x: (f64, f64), z| {
            let b = sweep::test_support::brick::<f64>(x, (-3.0, 6.0), z, tol());
            finished("block", b, tol())
        };
        for (what, r) in [
            (
                "whole - block past s",
                topo::subtract(&whole.body, &block((s, 4.0), (-4.0, 4.0)), tol()),
            ),
            (
                "whole * block to s",
                topo::intersect(&whole.body, &block((-4.0, s), (-4.0, 4.0)), tol()),
            ),
            (
                "whole - block past s above the slab",
                topo::subtract(&whole.body, &block((s, 4.0), (1.0, 4.0)), tol()),
            ),
        ] {
            tell(what, &show(r));
        }
    });
    panic!("red to show its output");
}

/// `piece(a0, 0.4)` cut off square at x = `w`, so its circle is a wide
/// arc's.
fn trimmed(a0: f64, w: f64) -> AtRestBody<f64> {
    let b = sweep::test_support::brick::<f64>((w, 4.0), (-3.0, 6.0), (-4.0, 4.0), tol());
    let cut = topo::subtract(&piece(a0, 0.4), &finished("tool", b, tol()), tol());
    show(cut).unwrap().body
}

#[test]
fn joined_probe_trimmed_union() {
    let s = arc_unit();
    println!("eps {:e}, s {s:e}", tol().eps());
    both(|| {
        for (v, w) in [(-0.9 * s, s), (-0.5 * s, s), (-0.5 * s, 0.5 * s)] {
            println!(" pieces meet at {:.1}s, end at {:.1}s", v / s, w / s);
            let (left, right) = (piece(-0.4, v), trimmed(v, w));
            tell("left+right", &show(topo::union(&left, &right, tol())));
            for (what, first, second) in [("left", &left, &right), ("right", &right, &left)] {
                let one = show(topo::union(&slab(), first, tol()));
                tell(&format!("slab+{what}"), &one);
                if let Ok(one) = one {
                    let two = show(topo::union(&one.body, second, tol()));
                    tell(&format!("slab+{what}+other"), &two);
                }
            }
        }
    });
    panic!("red to show its output");
}

/// The tilted disc's rim standing on a slab `[0, 4]²`, its lowest point
/// `at` along the horizontal `u` through `foot`, one seam `s` along `u`
/// past that point.
fn posed(
    foot: (f64, f64),
    u: Vec3<f64>,
    at: f64,
    s: f64,
) -> (topo::Body<f64>, Vec<topo::VertexKey>) {
    let side = Vec3::unit_z().cross(u);
    let up = side * 0.6 + Vec3::unit_z() * 0.8;
    let r = 0.5;
    let centre = Point3::new(foot.0, foot.1, 1.0) + u * at + up * r;
    let seam = -core::f64::consts::FRAC_PI_2 + s / r;
    let disc = extruded(
        sketch_from_axes(centre, u, up, tol()),
        vec![circle((0.0, 0.0), r, seam)],
        0.25,
        tol(),
    );
    let mut a = sweep::test_support::brick::<f64>((0.0, 4.0), (0.0, 4.0), (0.0, 1.0), tol());
    let own: Vec<_> = a.vertex_points().map(|(k, _)| k).collect();
    topo::graft_disjoint_all_keyed(&mut a, &disc).unwrap();
    let new = a
        .vertex_points()
        .map(|(k, _)| k)
        .filter(|k| !own.contains(k))
        .collect();
    (a, new)
}

fn asks(body: &topo::Body<f64>, pairs: &[topo::Contact]) -> Vec<topo::ValidationError> {
    let mut records = topo::ContactRecords::default();
    records.extend(
        pairs
            .iter()
            .map(|&c| topo::Cited::new(c, topo::Cites::decided(0))),
    );
    topo::validate_pseudomanifold(body, &records, tol())
        .err()
        .unwrap_or_default()
}

#[test]
fn joined_probe_ends() {
    use topo::{Cell, CensusContact as C, Contact, ValidationError as E};
    let s = arc_unit();
    let d = Vec3::new(1.0, 1.0, 0.0) * 0.5_f64.sqrt();
    let x = Vec3::unit_x();
    both(|| {
        for (what, foot, u, at, seam) in [
            ("over the corner, touch inside", (0.0, 0.0), d, 0.5 * s, -s),
            ("over the corner, touch outside", (0.0, 0.0), d, -0.5 * s, s),
            ("end on the boundary, touch inside", (0.0, 2.0), x, s, -s),
            ("end on the boundary, touch outside", (0.0, 2.0), x, -s, s),
            ("end on the corner, touch inside", (0.0, 0.0), d, s, -s),
        ] {
            let (body, _) = posed(foot, u, at, seam);
            let bare = asks(&body, &[]);
            let wants: Vec<Contact> = bare
                .iter()
                .filter_map(|e| match e {
                    E::UnrecordedContact { contact, .. } => {
                        let (p, q) = match *contact {
                            C::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                            C::VertexOnEdge { vertex, edge } => {
                                (Cell::Vertex(vertex), Cell::Edge(edge))
                            }
                            C::VertexOnFace { vertex, face } => {
                                (Cell::Vertex(vertex), Cell::Face(face))
                            }
                            C::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                            _ => return None,
                        };
                        Contact::new(&body, p, q).ok()
                    }
                    _ => None,
                })
                .collect();
            println!("  {what}: bare {} asks {wants:?}", bare.len());
            println!("     with them: {:?}", asks(&body, &wants));
        }
    });
    panic!("red to show its output");
}
