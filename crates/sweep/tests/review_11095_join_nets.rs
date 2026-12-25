//! Review probes: a join between two spline nets of one locus.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom_core::{Band, Point2, Point3, Tol};
use profile::{ProfileLoop, RawLoop, SketchPlane};
use sweep::test_support::{brick, finished, loft_body_construction};
use topo::construction::Construct;
use topo::{AtRestBody, Body, EdgeKey};

fn certified(body: &Body<f64>, e: EdgeKey) -> &geom_brep::EdgeCurve<f64> {
    body.get_curve_geom(body.get_edge(e).unwrap().curve)
        .and_then(topo::CurveGeom::certified)
        .unwrap()
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol), tol)
}

fn loft(w: [f64; 3], tol: Tol) -> Body<f64> {
    let square = |s: f64| {
        vec![ProfileLoop::polygon(
            [(-s, -s), (s, -s), (s, s), (-s, s)].map(|(x, y)| Point2::new(x, y)),
        )]
    };
    let places = [-1.0, 0.0, 1.0].map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, z)));
    loft_body_construction::<f64>(&w.map(square), &places, &sweep::LoftMatch::InOrder, 2, tol)
        .expect("the loft builds")
        .body
}

fn dump(what: &str, body: &Body<f64>) {
    println!(
        "{what}: f{} e{} v{}",
        body.faces().count(),
        body.edges().count(),
        body.vertices().count()
    );
    for (e, _) in body.edges() {
        let c = certified(body, e);
        if let geom::Curve3::Nurbs(n) = c.stored_carrier() {
            println!("   {e:?} net {:?} over {:?}", n.domain(), c.params());
        }
    }
}

fn less(
    what: &str,
    body: &AtRestBody<f64>,
    tool: &AtRestBody<f64>,
    tol: Tol,
) -> Option<AtRestBody<f64>> {
    match topo::subtract(body, tool, tol) {
        Ok(cut) => {
            let got = finished(what, (*cut.body().unwrap().body).clone(), tol);
            dump(what, &got);
            Some(got)
        }
        Err(e) => {
            println!("{what}: REFUSED {e:?}");
            None
        }
    }
}

fn vol(what: &str, b: &AtRestBody<f64>, tol: Tol) {
    match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => println!("{what}: {:?}", m.enclosure),
        Err(e) => println!("{what}: volume {e:?}"),
    }
}

/// A frustum about `y` notched to a plane on its side, then cut there.
#[test]
fn probe_cone_notched_and_cut() {
    let tol = Tol::witness();
    let p = Point2::new;
    let cone = || {
        finished(
            "frustum",
            sweep::test_support::revolved_about_y(
                vec![
                    (p(0.0, 0.0), 0.0),
                    (p(2.0, 0.0), 0.0),
                    (p(1.0, 2.0), 0.0),
                    (p(0.0, 2.0), 0.0),
                ],
                sweep::Revolution::Full,
                tol,
            ),
            tol,
        )
    };
    for c in [0.5, 0.71] {
        let side = block((c, 5.0), (-5.0, 5.0), (-5.0, 5.0), tol);
        let want = less("cone cut", &cone(), &side, tol);
        if let Some(w) = &want {
            vol("want", w, tol);
        }
        for y in [(0.4, 0.9), (-1.0, 0.9), (1.2, 3.0)] {
            let notch = block((c, 5.0), y, (-5.0, 5.0), tol);
            let Some(n) = less(&format!("cone {c} notched {y:?}"), &cone(), &notch, tol) else {
                continue;
            };
            if let Some(g) = less(&format!("cone {c} notched {y:?} cut"), &n, &side, tol) {
                vol("got", &g, tol);
            }
        }
    }
}

/// Barrels notched in several places, by a sloped plane as well.
#[test]
fn probe_barrel_notched_many() {
    let tol = Tol::witness();
    for w in [[1.0, 1.2, 1.0], [1.0, 0.8, 1.0], [1.0, 1.1, 1.3]] {
        for z in [0.11, -0.37] {
            for x in [(-0.3, 0.2), (-2.0, 0.2), (0.1, 0.3)] {
                for flat in [true, false] {
                    let above = |z: f64| block((-5.0, 5.0), (-5.0, 5.0), (z, 2.0), tol);
                    let whole = finished("barrel", loft(w, tol), tol);
                    let short = if flat {
                        less("short", &whole, &above(0.31), tol).unwrap()
                    } else {
                        whole.clone()
                    };
                    let what = format!("{w:?} z{z} x{x:?} flat {flat}");
                    let notch = block(x, (0.4, 1.9), (z, 1.9), tol);
                    let Some(n) = less(&format!("{what} notch"), &short, &notch, tol) else {
                        continue;
                    };
                    if let Some(g) = less(&format!("{what} CUT"), &n, &above(z), tol) {
                        println!(
                            "RESULT {what}: {} {} {}",
                            g.faces().count(),
                            g.edges().count(),
                            g.vertices().count()
                        );
                    }
                }
            }
        }
    }
}

/// The disc's top quarter split in two, each child on its own piece of the
/// net: `[a0, a1]` of it for the first and `[b0, b1]` for the second.
fn two_nets(first: (f64, f64), second: (f64, f64), doubled: [bool; 2]) -> String {
    let tol = Tol::witness();
    let mut body = sweep::test_support::disc_of_arcs(4, 1.0, 1.0, tol);
    let top = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (s, t) = body.edge_vertices(e).unwrap();
            let z = |v| body.get_point(body.get_vertex(v).unwrap().point).unwrap().z;
            z(s) == 1.0 && z(t) == 1.0
        })
        .unwrap();
    let (s, t) = body.edge_vertices(top).unwrap();
    let p = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
    let (p0, p1) = (p(s), p(t));
    let centre = Point3::new(0.0, 0.0, 1.0);
    let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let net = geom::NurbsCurve3::new(
        kv,
        vec![p0, centre + (p0 - centre) + (p1 - centre), p1],
        vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
    )
    .unwrap();
    let restate =
        |body: &mut Body<f64>, e: EdgeKey, net: geom::NurbsCurve3<f64>, a: f64, b: f64| {
            let geom_brep::EdgeDescription::Intersection { pair, .. } =
                *certified(body, e).description()
            else {
                panic!()
            };
            let carrier = geom::Curve3::Nurbs(Arc::new(net));
            let witness = carrier.mid_point(a, b);
            let spec = topo::EdgeCurveSpec {
                description: geom_brep::EdgeDescriptionSpec::Intersection {
                    pair,
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                carrier,
                param_start: a,
                param_end: b,
            };
            body.set_edge_curve(e, spec, tol).unwrap();
        };
    restate(&mut body, top, net.clone(), 0.0, 1.0);
    let split = body.split_edge(top, 0.37, tol).unwrap();
    let cut = |(lo, hi): (f64, f64)| {
        let mut n = net.clone();
        if lo > 0.0 {
            n = n.split_at(lo).unwrap().1;
        }
        if hi < 1.0 {
            n = n.split_at(hi).unwrap().0;
        }
        n
    };
    // The same locus with the knot 0.37 written to full multiplicity: a
    // crease by the knot structure alone.
    let double = |n: geom::NurbsCurve3<f64>| {
        let (lo, hi) = n.knot_values().domain();
        let (l, r) = n.split_at(0.37).unwrap();
        let kv =
            geom_core::spline::KnotVector::clamped(vec![lo, lo, lo, 0.37, 0.37, hi, hi, hi], 2)
                .unwrap();
        let points = [l.control(), &r.control()[1..]].concat();
        let scale = l.weights()[2] / r.weights()[0];
        let weights = l
            .weights()
            .iter()
            .copied()
            .chain(r.weights()[1..].iter().map(|w| w * scale))
            .collect();
        geom::NurbsCurve3::new(kv, points, weights).unwrap()
    };
    let nets = [first, second].map(cut);
    let [n1, n2] = nets;
    let n1 = if doubled[0] { double(n1) } else { n1 };
    let n2 = if doubled[1] { double(n2) } else { n2 };
    restate(&mut body, top, n1, 0.0, 0.37);
    restate(&mut body, split.new_edge, n2, 0.37, 1.0);
    let band = Band::linear(tol).unwrap();
    if doubled != [false; 2] {
        println!("before: {:?}", topo::validate_geometric(&body, tol));
    }
    match body.join_edges(band, tol) {
        Ok(j) if j.is_empty() => "left unjoined".to_string(),
        Ok(j) => {
            let c = certified(&body, j[0].kept);
            format!(
                "joined {} kept first {} over {:?} creases {:?} valid {:?}",
                j.len(),
                j[0].kept == top,
                c.params(),
                match c.carrier() {
                    geom::Curve3::Nurbs(n) => n.knot_values().crease_values(),
                    _ => vec![],
                },
                topo::validate_geometric(&body, tol)
            )
        }
        Err(e) => format!("REFUSED {e:?}"),
    }
}

#[test]
fn probe_which_net_reaches() {
    for (a, b) in [
        ((0.0, 1.0), (0.0, 1.0)),
        ((0.0, 1.0), (0.2, 1.0)),
        ((0.0, 0.6), (0.0, 1.0)),
        ((0.0, 0.6), (0.2, 1.0)),
        ((0.0, 0.37), (0.2, 1.0)),
        ((0.0, 1.0), (0.37, 1.0)),
        ((0.0, 0.999_999_999_9), (0.37, 1.0)),
        ((0.0, 0.999_999), (0.37, 1.0)),
    ] {
        println!("{a:?} | {b:?}: {}", two_nets(a, b, [false; 2]));
    }
}

/// A tube's closed outer rim on one clamped net, parted at `cuts`, a middle
/// piece on the net opened elsewhere (`shift`): walks that run past the end.
fn on_a_clamped_loop(cuts: (f64, f64), restated: usize, reopen: f64) -> String {
    let tol = Tol::witness();
    let p = Point2::new;
    let mut body = sweep::test_support::revolved_about_y(
        vec![
            (p(0.5, 0.0), 0.0),
            (p(1.0, 0.0), 0.0),
            (p(1.0, 1.0), 0.0),
            (p(0.5, 1.0), 0.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    let rim = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| match certified(&body, e).carrier() {
            geom::Curve3::Circle(c) => c.radius() == 1.0 && c.frame().origin().y == 1.0,
            _ => false,
        })
        .unwrap();
    // The circle as one rational span of degree 6 (the fixture of
    // `a_split_edge_joins_back_on_its_carrier`), opened at angle `turn`.
    let c = certified(&body, rim).clone();
    let (t0, _) = c.params();
    let geom::Curve3::Circle(circle) = c.carrier().clone() else {
        panic!()
    };
    let net_from = |turn: f64| {
        let at_open = c.carrier().ders1(t0 + turn);
        let centre = circle.frame().origin();
        let (u, v) = (
            at_open.0 - centre,
            at_open.1 / at_open.1.norm() * circle.radius(),
        );
        let at = |x: f64, y: f64| centre + u * (-x) + v * (-y);
        let kv = geom_core::spline::KnotVector::clamped([vec![0.0; 7], vec![1.0; 7]].concat(), 6)
            .unwrap();
        geom::NurbsCurve3::new(
            kv,
            vec![
                at(-1.0, 0.0),
                at(-1.0, -2.0),
                at(1.0, -1.5),
                at(21.0 / 11.0, 0.0),
                at(1.0, 1.5),
                at(-1.0, 2.0),
                at(-1.0, 0.0),
            ],
            vec![
                1.0,
                2.0 / 3.0,
                16.0 / 15.0,
                1.1,
                16.0 / 15.0,
                2.0 / 3.0,
                1.0,
            ],
        )
        .unwrap()
    };
    let restate =
        |body: &mut Body<f64>, e: EdgeKey, net: geom::NurbsCurve3<f64>, (a, b): (f64, f64)| {
            let geom_brep::EdgeDescription::Intersection { pair, .. } =
                *certified(body, e).description()
            else {
                panic!()
            };
            let carrier = geom::Curve3::Nurbs(Arc::new(net));
            let witness = carrier.mid_point(a, b);
            body.set_edge_curve(
                e,
                topo::EdgeCurveSpec {
                    description: geom_brep::EdgeDescriptionSpec::Intersection {
                        pair,
                        selector: geom_brep::CurveSelector::Witness(witness),
                    },
                    carrier,
                    param_start: a,
                    param_end: b,
                },
                tol,
            )
        };
    restate(&mut body, rim, net_from(0.0), (0.0, 1.0)).unwrap();
    let first = body.split_edge(rim, cuts.0, tol).unwrap();
    let second = body.split_edge(first.new_edge, cuts.1, tol).unwrap();
    let pieces = [rim, first.new_edge, second.new_edge];
    let e = pieces[restated];
    let old = certified(&body, e).clone();
    let (a, b) = old.params();
    let (pa, pb) = (old.carrier().eval(a), old.carrier().eval(b));
    let net = net_from(reopen);
    let carrier = geom::Curve3::Nurbs(Arc::new(net.clone()));
    let band = Band::linear(tol).unwrap();
    let foot = |q| carrier.foot(q, 0.5, band).seed();
    let (na, nb) = (foot(pa), foot(pb));
    if let Err(why) = restate(&mut body, e, net, (na, nb)) {
        return format!(
            "not restated over ({na}, {nb}): {:.150}",
            format!("{why:?}")
        );
    }
    let joined = body.join_edges(band, tol);
    let rest = format!(
        "{:.200}",
        format!("{:?}", topo::validate_geometric(&body, tol))
    );
    let spans: Vec<_> = body
        .edges()
        .filter(|(e, _)| matches!(certified(&body, *e).carrier(), geom::Curve3::Nurbs(_)))
        .map(|(e, _)| {
            let c = certified(&body, e);
            (e, c.params())
        })
        .collect();
    format!(
        "{:.400}\n    spans {spans:?} rest {rest}",
        format!("{joined:?}")
    )
}

/// One net, the other, or both ending short by an amount off, in and past
/// the band (the rim's speed at its ends is √2 per unit parameter).
#[test]
fn probe_nets_short_by_an_amount_in_the_band() {
    let eps = Tol::witness().eps();
    let at = |k: f64| k * eps / 2f64.sqrt();
    for k in [0.0, 0.5, 2.0, 5.0, 9.0, 20.0] {
        for j in [0.0, 0.5, 5.0, 20.0, 1e6] {
            let (a, b) = ((0.0, 1.0 - at(k)), (at(j), 1.0));
            println!(
                "first {k} eps short, second {j}: {:.260}",
                two_nets(a, b, [false; 2])
            );
        }
    }
}

/// A net creased at the vertex beside one that is not and does not reach.
#[test]
fn probe_a_creased_net_that_reaches() {
    for (a, b, doubled) in [
        ((0.0, 1.0), (0.2, 1.0), [true, false]),
        ((0.0, 1.0), (0.0, 1.0), [true, false]),
        ((0.0, 0.6), (0.0, 1.0), [false, true]),
        ((0.0, 1.0), (0.0, 1.0), [false, true]),
        ((0.0, 1.0), (0.0, 1.0), [true, true]),
    ] {
        println!("{a:?} {b:?} {doubled:?}: {}", two_nets(a, b, doubled));
    }
}

#[test]
fn probe_walks_round_a_clamped_loop() {
    for cuts in [(0.3, 0.7), (0.1, 0.5), (0.5, 0.9), (0.45, 0.55)] {
        for restated in 0..3 {
            for reopen in [0.5, 2.0, 3.1, 4.5, 6.0] {
                println!(
                    "{cuts:?} piece {restated} opened at {reopen}: {}",
                    on_a_clamped_loop(cuts, restated, reopen)
                );
            }
        }
    }
}
