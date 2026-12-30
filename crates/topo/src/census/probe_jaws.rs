#![allow(warnings, clippy::all)]
use super::*;
use crate::construction::{Rechart, Redescription};
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, StatedCurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Tol};
use std::sync::Arc;
type P = Point3<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn envf(k: &str, d: f64) -> f64 {
    getv(k).ok().and_then(|x| x.parse().ok()).unwrap_or(d)
}
fn w() -> f64 {
    envf("W", 0.01)
}
fn len() -> f64 {
    envf("LEN", 1e5) * tol().eps()
}
/// t(1-t)(1-2t) as quartic blossom
fn bulge(t: [f64; 4]) -> f64 {
    let f = |a: f64, b: f64, c: f64| (a + b + c) / 3.0 - (a * b + b * c + c * a) + 2.0 * a * b * c;
    (f(t[0], t[1], t[2]) + f(t[0], t[1], t[3]) + f(t[0], t[2], t[3]) + f(t[1], t[2], t[3])) / 4.0
}
fn row(i: usize, a: f64) -> f64 {
    let at: [f64; 4] = core::array::from_fn(|j| if j < i { 1.0 } else { 0.0 });
    if getv("HUMP").is_err() {
        return if i == 2 {
            1.5 * a / 6.0 * tol().eps()
        } else {
            0.0
        };
    }
    a * tol().eps() * bulge(at)
}
fn ends(p: usize) -> KnotVector {
    KnotVector::clamped([vec![0.0; p + 1], vec![1.0; p + 1]].concat(), p).unwrap()
}
/// b's upper wall: y = -W z + C hump(t) z(1-z) + ripple at z = 0
fn wall(c: f64, a: f64) -> Surface<f64> {
    let mut net = Vec::new();
    for i in 0..5 {
        let at: [f64; 4] = core::array::from_fn(|j| if j < i { 1.0 } else { 0.0 });
        for (z, inside) in [(0.0, 0.0), (0.5, 0.5), (1.0, 0.0)] {
            let r = if z == 0.0 { row(i, a) } else { 0.0 };
            net.push(P::new(
                len() * i as f64 / 4.0,
                r - w() * z + c * bulge(at) * inside,
                z,
            ));
        }
    }
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ends(4), ends(2), net, vec![1.0; 15]).unwrap(),
    ))
}
/// the angle of b's upper wall off the plane y = W z: 2W at both ends, zero at T1 and T2, negative between; mixed `lift` with 2W
fn theta(at: [f64; 4], lift: f64) -> f64 {
    let (a, b) = (envf("T1", 0.27), envf("T2", 0.36));
    let (r0, r1) = (2.0 * w() / (a * b), 2.0 * w() / ((1.0 - a) * (1.0 - b)));
    let d = r1 - r0;
    // (t² − (a+b)t + ab)(r0 + d t)
    let c = [a * b * r0, a * b * d - (a + b) * r0, r0 - (a + b) * d, d];
    let e1 = at.iter().sum::<f64>();
    let (mut e2, mut e3) = (0.0, 0.0);
    for i in 0..4 {
        for j in 0..i {
            e2 += at[i] * at[j];
            for k in 0..j {
                e3 += at[i] * at[j] * at[k];
            }
        }
    }
    let v = c[0] + c[1] * e1 / 4.0 + c[2] * e2 / 6.0 + c[3] * e3 / 4.0;
    (1.0 - lift) * v + lift * 2.0 * w()
}
fn beta() -> f64 {
    envf("BETA", 0.5)
}
fn wa() -> f64 {
    w() * (1.0 + 2.0 * beta())
}
fn wall2(side: f64, lift: f64, a: f64) -> Surface<f64> {
    let mut net = Vec::new();
    for i in 0..5 {
        let at: [f64; 4] = core::array::from_fn(|j| if j < i { 1.0 } else { 0.0 });
        let th = theta(at, lift);
        for z in [0.0, 0.5, 1.0] {
            let y = if side < 0.0 {
                [row(i, a), -th / 2.0, -2.0 * w()]
            } else {
                [0.0, beta() * th / 2.0, 2.0 * beta() * w()]
            };
            net.push(P::new(len() * i as f64 / 4.0, y[(2.0 * z) as usize], z));
        }
    }
    Surface::Nurbs(Arc::new(
        NurbsSurface::new(ends(4), ends(2), net, vec![1.0; 15]).unwrap(),
    ))
}
fn two() -> bool {
    getv("ONEWALL").is_err()
}
fn jaws(c: f64, a: f64) -> (Body<f64>, Vec<(crate::Cell, crate::Cell)>) {
    let g = -envf("GAP", if two() { 0.97 } else { 0.5 }) * w();
    let outline = if two() {
        [
            (0.0, 0.0),
            (envf("GAP", 0.1) * w(), -1.0),
            (1.0, -1.0),
            (1.0, 2.0),
            (-1.0, 2.0),
            (-1.0, -1.0),
            (0.0, -1.0),
            (0.0, 0.0),
            (-2.0 * w(), 1.0),
            (2.0 * beta() * w(), 1.0),
        ]
    } else {
        [
            (0.0, 0.0),
            (g, -1.0),
            (1.0, -1.0),
            (1.0, 2.0),
            (-1.0, 2.0),
            (-1.0, -1.0),
            (-w(), -1.0),
            (0.0, 0.0),
            (-w(), 1.0),
            (w(), 1.0),
        ]
    };
    let mut body = Body::<f64>::new();
    prism_ops(
        &mut body,
        &outline,
        (0.0, len()),
        |y, z, x| P::new(x, y, z),
        FaceGeometry::Certified,
        tol(),
    );
    describe_as_intersections(&mut body, tol());
    let at = |body: &Body<f64>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let on_axis = |body: &Body<f64>, v: VertexKey| at(body, v).y == 0.0 && at(body, v).z == 0.0;
    let tips: Vec<_> = body
        .vertices()
        .map(|(v, _)| v)
        .filter(|&v| on_axis(&body, v))
        .collect();
    let keels: Vec<_> = body
        .edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            on_axis(&body, a) && on_axis(&body, b)
        })
        .collect();
    let mut pairs = vec![(crate::Cell::Edge(keels[0]), crate::Cell::Edge(keels[1]))];
    for (i, &p) in tips.iter().enumerate() {
        for &q in &tips[i + 1..] {
            if at(&body, p).x == at(&body, q).x {
                pairs.push((crate::Cell::Vertex(p), crate::Cell::Vertex(q)));
            }
        }
    }
    let normal = |body: &Body<f64>, f| {
        crate::face_normal::face_outward_normal(body, f)
            .unwrap()
            .vec()
    };
    let straight = |n: usize, rip: f64| {
        let poles = (0..=n)
            .map(|i| {
                P::new(
                    len() * i as f64 / n as f64,
                    if n == 4 { row(i, rip) } else { 0.0 },
                    0.0,
                )
            })
            .collect();
        Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(ends(n), poles, vec![1.0; n + 1]).unwrap(),
        ))
    };
    let spec = |description, curve: &Curve3<f64>| EdgeCurveSpec {
        description,
        carrier: StatedCurve::new(curve.clone()),
        param_start: 0.0,
        param_end: 1.0,
    };
    for &e in &keels {
        let (f, g) = crate::readback::edge_sides(&body, e).unwrap().faces();
        let (nf, ng) = (normal(&body, f), normal(&body, g));
        let (from, to) = body.edge_vertices(e).unwrap();
        let fwd = at(&body, from).x < at(&body, to).x;
        println!("keel {e:?} fwd {fwd} normals {nf:?} {ng:?}");
        assert!(fwd);
        let surface = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
        if nf.y < 0.0 && !two() {
            // the jaw a: two planes, a spline that is their line
            let c = straight(2, 0.0);
            let d = EdgeDescriptionSpec::Intersection {
                pair: geom_brep::SurfacePair::new(surface(&body, f), surface(&body, g)),
                selector: geom_brep::CurveSelector::Witness(c.eval(0.5)),
            };
            body.set_edge_curve(e, spec(d, &c), tol()).unwrap();
            continue;
        }
        let high = |f: FaceKey| {
            let l = body
                .get_loop(body.get_face(f).unwrap().outer)
                .unwrap()
                .boundary
                .clone();
            let first = match l {
                crate::entity::LoopBoundary::Cycle { first } => first,
                _ => panic!(),
            };
            body.loop_cycle(first)
                .unwrap()
                .into_iter()
                .any(|he| at(&body, body.get_half_edge(he).unwrap().start).z > 0.5)
        };
        let (up, down) = if high(f) { (f, g) } else { (g, f) };
        let bottom = surface(&body, down);
        let first = match body
            .get_loop(body.get_face(up).unwrap().outer)
            .unwrap()
            .boundary
        {
            crate::entity::LoopBoundary::Cycle { first } => first,
            _ => panic!(),
        };
        let side = if nf.y < 0.0 { 1.0 } else { -1.0 };
        let curve = if side > 0.0 && getv("APARTKEELS").is_ok() {
            straight(2, 0.0)
        } else {
            straight(4, a)
        };
        let describing: Vec<_> = body
            .loop_cycle(first)
            .unwrap()
            .into_iter()
            .map(|he| {
                let e1 = body.get_half_edge(he).unwrap().edge;
                let (f, g) = crate::readback::edge_sides(&body, e1).unwrap().faces();
                let other = surface(&body, if f == up { g } else { f });
                (
                    e1,
                    if e1 == e {
                        Redescription::TakesCurve(spec(EdgeDescriptionSpec::chart(bottom), &curve))
                    } else {
                        Redescription::KeepsCurve(EdgeDescriptionSpec::chart(other))
                    },
                )
            })
            .collect();
        // du x dv = x cross z = -y; outward is +y
        body.lifting_rechart_refusals_for_tests(|b| {
            b.set_face_surfaces_describing(
                vec![if two() {
                    Rechart::new(
                        wall2(side, c, a),
                        up,
                        if side < 0.0 {
                            FaceSense::ALONG.reversed()
                        } else {
                            FaceSense::ALONG
                        },
                    )
                } else {
                    Rechart::new(wall(c, a), up, FaceSense::ALONG.reversed())
                }],
                &describing,
                tol(),
            )
        })
        .unwrap();
        let chart = surface(&body, up);
        let image = NurbsCurve2::new(
            ends(1),
            vec![Point2::new(0.0, 0.0), Point2::new(1.0, 0.0)],
            vec![1.0; 2],
        )
        .unwrap();
        let d =
            EdgeDescriptionSpec::chart_image(chart, geom_brep::Pcurve::General(Arc::new(image)));
        body.set_edge_curve(e, spec(d, &curve), tol()).unwrap();
    }
    crate::pcurves::mint_pcurves(&mut body, tol()).unwrap();
    (body, pairs)
}
fn say(what: &str, body: &Body<f64>, touches: Vec<(crate::Cell, crate::Cell)>) {
    use crate::props::AtRestPolicy as _;
    let records = crate::test_support::records(body, touches);
    let t3 = crate::validate_geometric(body, tol());
    let read = crate::validate_pseudomanifold(body, &records, tol());
    let band = Band::linear(tol()).unwrap();
    let gate = super::confirm_only(body, &records, band, f64::region_lane());
    let cut = |s: String| s.chars().take(420).collect::<String>();
    println!(
        "## {what}: tier3 {} | census {} | gate refused {} no_lane {}",
        cut(format!("{:?}", t3.map(|_| ()))),
        cut(format!("{:?}", read.map(|_| "PASS"))),
        cut(format!("{:?}", gate.refused)),
        cut(format!("{:?}", gate.no_lane))
    );
    if let Some((a, b)) = records.edge_edge().next() {
        let meet = super::RecordConfirm::of(body, band, f64::region_lane())
            .edges_meet(a, b)
            .map(|r| match r.meeting {
                super::EdgesMeeting::Nowhere => "nowhere",
                super::EdgesMeeting::Along { .. } => "ALONG a run",
                _ => "at a point",
            })
            .map_err(|_| "unread");
        println!("   the two keels meet: {}", cut(format!("{meet:?}")));
    }
    if let Some(run) = records.edge_edge().next() {
        println!(
            "   base's proof: {}",
            cut(format!(
                "{:?}",
                super::run_sheets_old::keep_apart(
                    body,
                    run,
                    super::run_sheets_old::Run::Together,
                    band
                )
            ))
        );
    }
    let mut it = records.edge_edge();
    if let Some(run) = it.next() {
        for most in [16384, 65536] {
            let r = super::run_sheets_old::keep_apart_within(
                body,
                run,
                super::run_sheets_old::Run::Together,
                band,
                most,
            );
            println!("   OLD within {most}: {}", cut(format!("{r:?}")));
            let r = super::run_sheets::keep_apart_within(
                body,
                run,
                super::run_sheets::Run::Together,
                band,
                most,
            );
            println!("   proof within {most}: {}", cut(format!("{r:?}")));
        }
    }
}
#[test]
fn probe_jaws() {
    let c = 2.0 * w() / 0.07;
    let at_top = c * 0.09622504 - 2.0 * w();
    let z = 0.5 * at_top / (at_top + 2.0 * w());
    println!(
        "W {} C {c} length {:e} deepest overlap about {:e} m = {:.0} eps",
        w(),
        len(),
        z * (at_top - (at_top + 2.0 * w()) * z),
        z * (at_top - (at_top + 2.0 * w()) * z) / tol().eps()
    );
    let th = (0..=400)
        .map(|i| theta([i as f64 / 400.0; 4], 0.0))
        .fold(f64::INFINITY, f64::min);
    if two() {
        println!(
            "TWO WALLS: W {} length {:.3e}, least angle {th:.3e} at most {:.1} eps deep",
            w(),
            len(),
            th * th * (1.0 + beta()) / (8.0 * w() + 4.0 * th.abs()) / tol().eps()
        );
    }
    for (what, c, a) in [
        ("sound, straight", 0.3 * c, 0.0),
        ("sound, rippled", 0.3 * c, 4.0),
        ("OVERLAPS, straight", c, 0.0),
        ("OVERLAPS, rippled .38 eps", c, 4.0),
        ("OVERLAPS, rippled .1 eps", c, 1.0),
    ] {
        let c = if two() {
            if what.starts_with("sound") { 0.5 } else { 0.0 }
        } else {
            c
        };
        if !what.contains(&getv("ONLY").unwrap_or_default()) {
            continue;
        }
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let (b, t) = jaws(c, a);
            say(what, &b, t)
        }));
        if r.is_err() {
            println!("## {what}: PANIC");
        }
    }
}

thread_local! { static VARS: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default(); }
fn getv(k: &str) -> Result<String, ()> {
    VARS.with(|v| v.borrow().get(k).cloned())
        .or_else(|| std::env::var(k).ok())
        .ok_or(())
}
fn setv(k: &str, v: &str) {
    VARS.with(|m| m.borrow_mut().insert(k.into(), v.into()));
}
#[test]
fn grid_0() {
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".003");
    setv("LEN", "5e3");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.003 LEN=5e3 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".003");
    setv("LEN", "1e5");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.003 LEN=1e5 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".01");
    setv("LEN", "5e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.01 LEN=5e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".02");
    setv("LEN", "2e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.02 LEN=2e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".03");
    setv("LEN", "1e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.03 LEN=1e4 GAP=.02 BETA=.25");
    probe_jaws();
    panic!("show");
}
#[test]
fn grid_1() {
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".003");
    setv("LEN", "1e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.003 LEN=1e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".01");
    setv("LEN", "5e3");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.01 LEN=5e3 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".01");
    setv("LEN", "1e5");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.01 LEN=1e5 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".02");
    setv("LEN", "5e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.02 LEN=5e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".03");
    setv("LEN", "2e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.03 LEN=2e4 GAP=.02 BETA=.25");
    probe_jaws();
    panic!("show");
}
#[test]
fn grid_2() {
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".003");
    setv("LEN", "2e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.003 LEN=2e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".01");
    setv("LEN", "1e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.01 LEN=1e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".02");
    setv("LEN", "5e3");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.02 LEN=5e3 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".02");
    setv("LEN", "1e5");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.02 LEN=1e5 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".03");
    setv("LEN", "5e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.03 LEN=5e4 GAP=.02 BETA=.25");
    probe_jaws();
    panic!("show");
}
#[test]
fn grid_3() {
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".003");
    setv("LEN", "5e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.003 LEN=5e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".01");
    setv("LEN", "2e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.01 LEN=2e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".02");
    setv("LEN", "1e4");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.02 LEN=1e4 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".03");
    setv("LEN", "5e3");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.03 LEN=5e3 GAP=.02 BETA=.25");
    probe_jaws();
    setv("HUMP", "1");
    setv("T1", ".27");
    setv("T2", ".36");
    setv("W", ".03");
    setv("LEN", "1e5");
    setv("GAP", ".02");
    setv("BETA", ".25");
    println!("== HUMP=1 T1=.27 T2=.36 W=.03 LEN=1e5 GAP=.02 BETA=.25");
    probe_jaws();
    panic!("show");
}
