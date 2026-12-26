//! Recheck probe: solids with spline edges that touch themselves at a corner or inside an edge.
#![allow(
    non_snake_case,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    clippy::type_complexity
)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::RawLoop;
use sweep::test_support::{
    brick, corners, finished, loft_prism, revolved_about_y, stacked_at, swept_elbow,
};
use topo::{AtRestBody, Body, BooleanError, BooleanResult};
type Res = Result<BooleanResult<f64>, BooleanError>;
fn tol() -> Tol {
    Tol::witness()
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("brick", brick::<f64>(x, y, z, tol()), tol())
}
fn loft(x: (f64, f64), y: (f64, f64), z: [f64; 3], sway: f64) -> AtRestBody<f64> {
    let s: Vec<sweep::Section> = [0.0, sway, 0.0]
        .into_iter()
        .map(|d| {
            vec![RawLoop::polygon(
                [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
                    .map(|(x, y)| Point2::new(x + d, y + d * 0.5)),
            )]
        })
        .collect();
    let b = sweep::loft_body::<f64>(&s, &stacked_at(&z), &sweep::LoftMatch::InOrder, 2, tol());
    finished("loft", b.unwrap().body.into_body(), tol())
}
fn rod(r: f64, h: f64) -> AtRestBody<f64> {
    finished(
        "rod",
        revolved_about_y(
            corners(&[(0.0, -h), (r, -h), (r, h), (0.0, h)]),
            sweep::Revolution::Full,
            tol(),
        ),
        tol(),
    )
}
fn moved(b: &AtRestBody<f64>, m: &Affine3<f64>) -> AtRestBody<f64> {
    let m = geom_core::test_support::rigid(m, tol());
    finished("moved", topo::transform_rigid(b, &m).unwrap(), tol())
}
fn splines(b: &Body<f64>) -> usize {
    b.edges()
        .filter(|(e, _)| {
            b.edge(*e).unwrap().certified().is_some_and(|c| {
                matches!(
                    c.carrier(),
                    geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_)
                )
            })
        })
        .count()
}
fn short<X: core::fmt::Debug>(x: &X) -> String {
    let s = format!("{x:?}");
    s.chars().take(330).collect()
}
fn say(what: &str, got: Res) -> Option<topo::BooleanBody<f64>> {
    match got {
        Ok(BooleanResult::Body(b)) => {
            let t = topo::validate_pseudomanifold(&b.body, b.contacts(), tol());
            println!(
                "[ra] {what} | solids {} splines {} touch {} | {}",
                b.body.solids().count(),
                splines(&b.body),
                !b.contacts().is_empty(),
                t.map_or_else(|e| short(&e), |_| "PASS".into())
            );
            Some(b)
        }
        Ok(_) => {
            println!("[ra] {what} | empty");
            None
        }
        Err(e) => {
            println!(
                "[ra] {what} | REFUSED {}",
                short(&e).chars().take(150).collect::<String>()
            );
            None
        }
    }
}
/// `s` turned to stand on each of its corners with a spline edge at the origin, all else above.
fn standing(s: &AtRestBody<f64>, most: usize) -> Vec<AtRestBody<f64>> {
    let mut out = Vec::new();
    let mut all = Vec::new();
    for (e, _) in s.edges() {
        let c = s.edge(e).unwrap().certified().unwrap();
        let (a, b) = c.params();
        for k in 0..=40 {
            all.push(c.carrier().eval(a + (b - a) * f64::from(k) / 40.0));
        }
    }
    for (v, _) in s.vertices() {
        let p = *s.get_point(s.get_vertex(v).unwrap().point).unwrap();
        let mut dirs = Vec::new();
        let mut any = false;
        for (e, _) in s.edges() {
            let (a, b) = s.edge_vertices(e).unwrap();
            if a != v && b != v {
                continue;
            }
            let c = s.edge(e).unwrap().certified().unwrap();
            any |= matches!(
                c.carrier(),
                geom::Curve3::Nurbs(_) | geom::Curve3::Periodic(_)
            );
            let (t0, t1) = c.params();
            let q = c.carrier().eval(if a == v {
                t0 + 1e-3 * (t1 - t0)
            } else {
                t1 - 1e-3 * (t1 - t0)
            });
            dirs.push((q - p).normalize());
        }
        if !any || dirs.len() < 3 {
            continue;
        }
        let up = dirs.iter().fold(Vec3::zero(), |x, &y| x + y).normalize();
        let up = (up + dirs[0] * 0.07 + dirs[1] * 0.03).normalize();
        if dirs.iter().any(|d| d.dot(up) < 0.05)
            || all
                .iter()
                .any(|q| (*q - p).norm() > 1e-6 && (*q - p).dot(up) < 1e-4)
        {
            continue;
        }
        let z = Vec3::unit_z();
        let ax = up.cross(z);
        let m = Affine3::rotation_about_axis(p, ax.normalize(), ax.norm().atan2(up.dot(z)));
        let m = Affine3::translation(Point3::origin() - p) * m;
        out.push(moved(s, &m));
        if out.len() == most {
            break;
        }
    }
    out
}
fn poses(name: &str, s: &AtRestBody<f64>, most: usize) {
    for (k, t) in standing(s, most).iter().enumerate() {
        let hi = t
            .edges()
            .flat_map(|(e, _)| {
                let c = t.edge(e).unwrap().certified().unwrap();
                let (a, b) = c.params();
                let c = c.carrier().clone();
                (0..=20).map(move |k| c.eval(a + (b - a) * f64::from(k) / 20.0).z)
            })
            .fold(0.0, f64::max);
        let block = bx((-6.0, 6.0), (-6.0, 6.0), (0.0, 0.6 * hi));
        let cut = say(
            &format!("{name} #{k} sub"),
            topo::subtract(&block, t, tol()),
        );
        if let Some(cut) = cut {
            // split through the touch, and beside it
            for (w, x) in [("through", 0.0), ("beside", -5.0)] {
                let plane = topo::test_support::split_plane(
                    Point3::new(x, 0.0, 0.0),
                    Vec3::new(1.0, 0.013, 0.0),
                    tol(),
                );
                match topo::split(&cut.body, &plane, tol()) {
                    Ok(r) => {
                        for (side, part) in [("above", &r.above), ("below", &r.below)] {
                            say_part(&format!("{name} #{k} split {w} {side}"), part)
                        }
                    }
                    Err(e) => println!(
                        "[ra] {name} #{k} split {w} | REFUSED {}",
                        short(&e).chars().take(150).collect::<String>()
                    ),
                }
            }
        }
        // on a slab, joined over the top
        let slab = bx((-6.0, 6.0), (-6.0, 6.0), (-0.5, 0.0));
        let post = bx((-5.8, -5.0), (-5.8, -5.0), (-0.3, 1.2 * hi));
        let arm = bx((-5.9, 5.0), (-5.9, 5.0), (0.8 * hi, 1.3 * hi));
        let hook = (|| {
            Some(match topo::union(&slab, &post, tol()).ok()? {
                BooleanResult::Body(b) => match topo::union(&b.body, &arm, tol()).ok()? {
                    BooleanResult::Body(b) => b,
                    _ => return None,
                },
                _ => return None,
            })
        })();
        if let Some(h) = hook {
            say(
                &format!("{name} #{k} union"),
                topo::union(&h.body, t, tol()),
            );
        }
    }
}
fn say_part(what: &str, part: &topo::SplitPart<f64>) {
    if let topo::SplitPart::Body(b) = part {
        let records = topo::FinishedBody::records(b);
        let t = topo::validate_pseudomanifold(b, records, tol());
        println!(
            "[ra] {what} | solids {} splines {} | {}",
            b.solids().count(),
            splines(b),
            t.map_or_else(|e| short(&e), |_| "PASS".into())
        );
    }
}
fn lofts() {
    poses(
        "sway loft",
        &loft((-0.5, 0.5), (-0.4, 0.4), [0.0, 1.0, 2.0], 0.2),
        2,
    );
    poses("loft prism", &finished("p", loft_prism(tol()), tol()), 2);
}
fn elbow() {
    poses("elbow", &finished("elbow", swept_elbow(tol()), tol()), 2);
}
fn crossed_rods() {
    let a = rod(1.0, 2.0);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 1.2);
    let b = moved(
        &rod(0.7, 3.0),
        &(Affine3::translation(Vec3::new(0.0, 0.0, 0.15)) * turn),
    );
    for (n, r) in [
        ("rods meet", topo::intersect(&a, &b, tol())),
        ("rod less rod", topo::subtract(&a, &b, tol())),
    ] {
        if let Some(m) = say(n, r) {
            let half = bx((-0.1, 4.0), (-4.0, 4.0), (0.05, 4.0));
            if let Some(q) = say(
                &format!("{n}, a corner"),
                topo::intersect(&m.body, &half, tol()),
            ) {
                poses(n, &q.body, 3);
            }
        }
    }
}
fn blends_and_shells() {
    let b = bx((0.0, 1.0), (0.0, 1.2), (0.0, 0.9));
    let one = b.edges().map(|(e, _)| e).next().unwrap();
    let f = sweep::blend::fillet_edges(&b, &[one], 0.25, tol())
        .map_err(|e| e.error)
        .unwrap();
    let f = finished("filleted", f.body.into_body(), tol());
    // cut across the round so its rims are splines or ellipses
    let r = moved(
        &rod(0.3, 3.0),
        &(Affine3::translation(Vec3::new(0.35, 0.5, 0.2))
            * Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1.0, 0.3, 0.5).normalize(),
                0.9,
            )),
    );
    if let Some(c) = say("filleted less a rod", topo::subtract(&f, &r, tol())) {
        poses("filleted less a rod", &c.body, 3);
    }
    match topo::shell(&f, 0.08, tol(), geom_core::WorkAllowance::ONE) {
        Ok(s) => {
            let s = finished("shelled", s.body.into_body(), tol());
            if let Some(c) = say("shelled less a rod", topo::subtract(&s, &r, tol())) {
                poses("shelled less a rod", &c.body, 3);
            }
        }
        Err(e) => println!("[ra] shell | REFUSED {}", short(&e)),
    }
}
fn inside_an_edge() {
    for sway in [-0.1, -0.3] {
        let block = bx((-3.0, 3.0), (-3.0, 3.0), (-1.0, 3.0));
        let l = loft((0.0, 1.0), (0.0, 1.0), [0.0, 1.0, 2.0], sway);
        let Some(one) = say("a loft's cavity", topo::subtract(&block, &l, tol())) else {
            continue;
        };
        for (n, z) in [
            ("edge on edge", (0.7, 1.3)),
            ("corner on edge", (1.0, 1.3)),
            ("corner under edge", (0.6, 1.0)),
        ] {
            let b = bx((-1.0, sway), (-1.0, 0.5 * sway), z);
            say(
                &format!("{n}, sway {sway}"),
                topo::subtract(&one.body, &b, tol()),
            );
        }
        let hold = bx((-1.0, 1.0), (-1.0, 1.0), (1.8, 2.5));
        for (n, z) in [("edge on edge", (0.7, 1.9)), ("corner on edge", (1.0, 1.9))] {
            let b = bx((-1.0, sway), (-1.0, 0.5 * sway), z);
            if let Some(h) = say("hook", topo::union(&hold, &b, tol())) {
                say(
                    &format!("union {n}, sway {sway}"),
                    topo::union(&h.body, &l, tol()),
                );
            }
        }
    }
}

/// A loft standing on the middle of its bulged spline edge: a touch inside an edge.
fn standing_inside_an_edge() {
    let l = loft((-0.5, 0.5), (-0.4, 0.4), [0.0, 1.0, 2.0], 0.2);
    for (k, lean) in [0.0, 0.15, -0.2].into_iter().enumerate() {
        // the edge at (0.5, 0.4), whose middle is out by (0.2, 0.1)
        let up = -Vec3::new(1.0 + lean, 0.9 - lean, 0.0).normalize();
        let mut at = Point3::origin();
        let mut low = f64::INFINITY;
        for (e, _) in l.edges() {
            let c = l.edge(e).unwrap().certified().unwrap();
            let (a, b) = c.params();
            for i in 0..=20000 {
                let p = c.carrier().eval(a + (b - a) * f64::from(i) / 20000.0);
                let h = (p - Point3::origin()).dot(up);
                if h < low {
                    low = h;
                    at = p;
                }
            }
        }
        let z = Vec3::unit_z();
        let ax = up.cross(z);
        let m = Affine3::translation(Point3::origin() - at)
            * Affine3::rotation_about_axis(at, ax.normalize(), ax.norm().atan2(up.dot(z)));
        let t = moved(&l, &m);
        let block = bx((-6.0, 6.0), (-6.0, 6.0), (0.0, 0.6));
        say(
            &format!("inside edge #{k} sub"),
            topo::subtract(&block, &t, tol()),
        );
        let deep = bx((-6.0, 6.0), (-6.0, 6.0), (0.0, 6.0));
        say(
            &format!("inside edge #{k} sub, a cavity"),
            topo::subtract(&deep, &t, tol()),
        );
    }
}

/// A box whose rising edges leave the bottom square to it and bend by `bend·z²`.
fn curling(x: (f64, f64), y: (f64, f64), z: [f64; 2], bend: f64) -> AtRestBody<f64> {
    let h = z[1] - z[0];
    let s: Vec<sweep::Section> = [0.0, 0.25, 1.0]
        .into_iter()
        .map(|t| {
            let d = bend * t * h * h;
            vec![RawLoop::polygon(
                [(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]
                    .map(|(x, y)| Point2::new(x + d, y + d)),
            )]
        })
        .collect();
    let b = sweep::loft_body::<f64>(
        &s,
        &stacked_at(&[z[0], z[0] + 0.5 * h, z[1]]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    );
    finished("curling", b.unwrap().body.into_body(), tol())
}
fn curls() {
    for (na, nb) in [
        (-0.2, 0.0),
        (0.0, 0.0),
        (-0.2, 0.1),
        (-0.2, -0.05),
        (0.0, 0.2),
    ] {
        for (top, zlo) in [(1.0, 0.0), (3.0, 0.0), (3.0, 0.3)] {
            let block = bx((-3.0, 3.0), (-3.0, 3.0), (-1.0, top));
            let a = curling((-1.0, 0.0), (-1.0, 0.0), [0.0, 1.5], na);
            let b = curling((0.0, 1.0), (0.0, 1.0), [zlo, zlo + 1.5], nb);
            let Some(one) = say("one", topo::subtract(&block, &a, tol())) else {
                continue;
            };
            say(
                &format!("curl {na} {nb} top {top} from {zlo}"),
                topo::subtract(&one.body, &b, tol()),
            );
        }
        // two solids' worth, joined below
        let a = curling((-1.0, 0.0), (-1.0, 0.0), [0.0, 1.5], na);
        let b = curling((0.0, 1.0), (0.0, 1.0), [0.0, 1.5], nb);
        let foot = |lo: f64| bx((lo, lo + 0.5), (lo, lo + 0.5), (-1.0, 0.2));
        let base = bx((-0.9, 0.9), (-0.9, 0.9), (-1.0, -0.5));
        let mut all = Some(base);
        for part in [foot(-0.8), foot(0.3), a, b] {
            all = all
                .and_then(|x| match topo::union(&x, &part, tol()) {
                    Ok(BooleanResult::Body(b)) => Some(b),
                    Err(e) => {
                        println!("[ra] stand REFUSED {}", short(&e));
                        None
                    }
                    _ => None,
                })
                .map(|x| {
                    let t = topo::validate_pseudomanifold(&x.body, x.contacts(), tol());
                    println!(
                        "[ra] union curl {na} {nb} touch {} {}",
                        !x.contacts().is_empty(),
                        t.map_or_else(|e| short(&e), |_| "PASS".into())
                    );
                    x.body
                });
        }
    }
}
#[test]
fn curls_mt_none() {
    curls();
    panic!("DONE");
}
#[test]
fn lofts_mt_none() {
    lofts();
    panic!("DONE");
}
#[test]
fn elbow_mt_none() {
    elbow();
    panic!("DONE");
}
#[test]
fn crossed_rods_mt_none() {
    crossed_rods();
    panic!("DONE");
}
#[test]
fn blends_and_shells_mt_none() {
    blends_and_shells();
    panic!("DONE");
}
#[test]
fn inside_an_edge_mt_none() {
    inside_an_edge();
    panic!("DONE");
}
#[test]
fn standing_inside_an_edge_mt_none() {
    standing_inside_an_edge();
    panic!("DONE");
}
#[test]
fn curls_mt_R2D() {
    curls();
    panic!("DONE");
}
#[test]
fn lofts_mt_R2D() {
    lofts();
    panic!("DONE");
}
#[test]
fn elbow_mt_R2D() {
    elbow();
    panic!("DONE");
}
#[test]
fn crossed_rods_mt_R2D() {
    crossed_rods();
    panic!("DONE");
}
#[test]
fn blends_and_shells_mt_R2D() {
    blends_and_shells();
    panic!("DONE");
}
#[test]
fn inside_an_edge_mt_R2D() {
    inside_an_edge();
    panic!("DONE");
}
#[test]
fn standing_inside_an_edge_mt_R2D() {
    standing_inside_an_edge();
    panic!("DONE");
}
#[test]
fn curls_mt_R2T() {
    curls();
    panic!("DONE");
}
#[test]
fn lofts_mt_R2T() {
    lofts();
    panic!("DONE");
}
#[test]
fn elbow_mt_R2T() {
    elbow();
    panic!("DONE");
}
#[test]
fn crossed_rods_mt_R2T() {
    crossed_rods();
    panic!("DONE");
}
#[test]
fn blends_and_shells_mt_R2T() {
    blends_and_shells();
    panic!("DONE");
}
#[test]
fn inside_an_edge_mt_R2T() {
    inside_an_edge();
    panic!("DONE");
}
#[test]
fn standing_inside_an_edge_mt_R2T() {
    standing_inside_an_edge();
    panic!("DONE");
}
#[test]
fn curls_mt_R3() {
    curls();
    panic!("DONE");
}
#[test]
fn lofts_mt_R3() {
    lofts();
    panic!("DONE");
}
#[test]
fn elbow_mt_R3() {
    elbow();
    panic!("DONE");
}
#[test]
fn crossed_rods_mt_R3() {
    crossed_rods();
    panic!("DONE");
}
#[test]
fn blends_and_shells_mt_R3() {
    blends_and_shells();
    panic!("DONE");
}
#[test]
fn inside_an_edge_mt_R3() {
    inside_an_edge();
    panic!("DONE");
}
#[test]
fn standing_inside_an_edge_mt_R3() {
    standing_inside_an_edge();
    panic!("DONE");
}
#[test]
fn curls_mt_R3P() {
    curls();
    panic!("DONE");
}
#[test]
fn lofts_mt_R3P() {
    lofts();
    panic!("DONE");
}
#[test]
fn elbow_mt_R3P() {
    elbow();
    panic!("DONE");
}
#[test]
fn crossed_rods_mt_R3P() {
    crossed_rods();
    panic!("DONE");
}
#[test]
fn blends_and_shells_mt_R3P() {
    blends_and_shells();
    panic!("DONE");
}
#[test]
fn inside_an_edge_mt_R3P() {
    inside_an_edge();
    panic!("DONE");
}
#[test]
fn standing_inside_an_edge_mt_R3P() {
    standing_inside_an_edge();
    panic!("DONE");
}
