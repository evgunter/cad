//! Which bodies that cross themselves pass the at-rest doors: a blind hole's
//! end (or a cavity's) moved out through a wall of its own solid by
//! `replace_face_offset`, each asked of tier 3, tier 3', the finish, the
//! assembly's gate and the embedding question.
//!
//! `cargo run -p sweep --example pierced_wall_probe -- [filter] [--trace]`
//! (`CAD_TOLERANCE_EPS` picks the row). Measured in
//! `work/censusread/tier-3-prime-passes-a-blind-holes-end-that-stands-through-a-blends-cylinder-wall.md`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use std::panic::{AssertUnwindSafe, catch_unwind};
use sweep::Revolution;
use sweep::test_support as fx;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::test_support as fx_topo;
use topo::{AtRestBody, Body, ContactRecords, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn word<E: core::fmt::Debug>(r: Result<(), Vec<E>>) -> String {
    match r {
        Ok(()) => "Ok".into(),
        Err(e) => {
            let s = format!("{:?}", e[0]);
            format!("{}x {}", e.len(), s.chars().take(110).collect::<String>())
        }
    }
}

fn report(name: &str, body: &Body<f64>) {
    let t = tol();
    // A finish completes the chart rows that the move left out, which the
    // pure doors ask for.
    let fin = topo::finish(topo::Built::of(body.clone()), t);
    let whole = fin.as_ref().ok().map(|x| Body::clone(x));
    let body = whole.as_ref().unwrap_or(body);
    if std::env::args().any(|a| a == "--trace") {
        trace(body);
    }
    let g = word(topo::validate_geometric(body, t));
    let p = word(topo::validate_pseudomanifold(
        body,
        &ContactRecords::default(),
        t,
    ));
    let f = match &fin {
        Ok(_) => "Ok".to_string(),
        Err(e) => word::<topo::ValidationError>(Err(e.as_slice().to_vec())),
    };
    let asm = fin.ok().map_or("-".to_string(), |x| {
        let mut a = topo::Assembled::<f64>::new();
        a.graft_finished(&x, None, t).unwrap();
        let far = fx::finished(
            "far",
            fx::brick::<f64>((50., 51.), (50., 51.), (50., 51.), t),
            t,
        );
        a.graft_finished(&far, None, t).unwrap();
        match topo::finish_assembled(a, t) {
            Ok(c) => {
                let s = format!("{:?}", c.findings);
                if c.findings.is_empty() {
                    "Ok".into()
                } else {
                    s.chars().take(110).collect()
                }
            }
            Err(e) => format!("Err {:?}", e.as_slice()[0]),
        }
    });
    let e = topo::geometric(body, t).map_or("-".to_string(), |geo| {
        let clock = std::time::Instant::now();
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let r = embedded(
            &geo,
            faces,
            Band::linear(t).unwrap(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: 65_536,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        let s = clock.elapsed().as_secs_f64();
        let said: String = match r.verdict {
            Embedding::Embedded => "EMBEDDED".into(),
            Embedding::Crosses(at) => {
                let s = format!("{at:?}").replace('\n', " ");
                format!("crosses {}", s.chars().take(220).collect::<String>())
            }
            Embedding::Refused(x) => {
                let s = format!("{x:?}");
                format!("refused {}", s.chars().take(90).collect::<String>())
            }
        };
        format!("{said} ({s:.1} s)")
    });
    println!("{name} | {g} | {p} | {f} | {asm} | {e}");
}

/// Every pair of cells that the census reads on `body` with no box filter,
/// by sweep, and those of them that name a face off a plane.
fn trace(body: &Body<f64>) {
    let (errors, trace) = topo::census_traces(
        body,
        &ContactRecords::default(),
        Band::linear(tol()).unwrap(),
        tol(),
        Some(topo::RegionLane::certified()),
        topo::CensusStrategy::Idealized,
    );
    println!("  census: {} findings", errors.len());
    for (sweep, pairs) in trace.sweeps() {
        let curved = |e: &topo::EntityId| {
            matches!(e, topo::EntityId::Face(f)
                if !matches!(body.face_surface(*f), Ok(geom::Surface::Plane { .. })))
        };
        let on = pairs
            .examined()
            .iter()
            .filter(|(a, b)| curved(a) || curved(b))
            .count();
        println!(
            "  {sweep}: {} pairs, {on} with a curved face",
            pairs.examined().len()
        );
    }
}

/// The plane face of `body` whose every vertex answers `at`.
fn face_where(body: &Body<f64>, at: impl Fn(Point3<f64>) -> bool) -> FaceKey {
    let hits: Vec<FaceKey> = body
        .faces()
        .filter(|(_, f)| {
            let topo::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary
            else {
                return false;
            };
            body.loop_cycle(first).unwrap().iter().all(|&he| {
                let v = body.get_half_edge(he).unwrap().start;
                at(*body.get_point(body.get_vertex(v).unwrap().point).unwrap())
            })
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(hits.len(), 1, "one end face: {hits:?}");
    hits[0]
}

#[derive(Clone, Copy)]
enum Bit {
    Square,
    Round,
}

fn drill(bit: Bit, (x, z): (f64, f64), h: f64, (y0, y1): (f64, f64)) -> Body<f64> {
    match bit {
        Bit::Square => fx::brick((x - h, x + h), (y0, y1), (z - h, z + h), tol()),
        Bit::Round => {
            // (x, y, z) -> (x, z, -y)
            let rod = fx::cylinder_of_arcs_at(2, h, Point2::new(x, -z), y0, y1 - y0, tol());
            let turn = Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1., 0., 0.),
                -core::f64::consts::FRAC_PI_2,
            );
            let rod: AtRestBody<f64> = fx::finished("rod", rod, tol());
            topo::transform_rigid(&rod, &geom_core::test_support::rigid(&turn, tol())).unwrap()
        }
    }
}

/// `base` less a drill from below to `y1`, its end then moved to `to`.
fn pierced(
    base: &Body<f64>,
    bit: Bit,
    at: (f64, f64),
    h: f64,
    (y0, y1): (f64, f64),
    to: f64,
) -> Result<Body<f64>, String> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut cut = fx::realized(
            topo::BooleanOp::Subtract,
            base,
            &drill(bit, at, h, (y0, y1)),
            tol(),
        );
        let end = face_where(&cut, |p| (p.y - y1).abs() < 1e-9);
        let geom::Surface::Plane { frame, .. } = cut.face_surface(end).unwrap() else {
            panic!("a plane end")
        };
        let d = (to - y1) * frame.axis().y.signum();
        topo::replace_face_offset(&mut cut, end, d, tol(), geom_core::WorkAllowance::ONE)
            .map_err(|e| format!("{e:?}").chars().take(160).collect::<String>())?;
        Ok(cut)
    }))
    .unwrap_or_else(|_| Err("panicked".into()))
}

/// `base`, whose floor is `z = 0`, with a square hole from its floor at
/// `y = 0.3` to a flat end at height 0.5 and `y = reach`.
fn leaning(base: &Body<f64>, reach: f64, h: f64) -> Body<f64> {
    use topo::construction::{Construct as _, FaceSurface, MefSite, MevSite};
    let mut body = base.clone();
    let old: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    let drawn: Vec<topo::EdgeKey> = body.edges().map(|(k, _)| k).collect();
    let floor = face_where(&body, |p| p.z.abs() < 1e-9);
    let outer = body.get_face(floor).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("a floor with a boundary")
    };
    // Counter-clockwise seen from below.
    let ring = |y: f64, z: f64| {
        [(-h, -h), (-h, h), (h, h), (h, -h)].map(|(a, b)| Point3::new(a, y + b, z))
    };
    let (rim, end) = (ring(0.3, 0.0), ring(reach, 0.5));
    let planted = fx_topo::plant_ring_face(&mut body, first, &rim, tol());
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let ups: Vec<_> = end
        .iter()
        .enumerate()
        .map(|(i, &p)| {
            let at = planted
                .rim
                .get(i)
                .map_or(planted.membrane.he_minus, |m| m.he_plus);
            body.mev_line(fan(at), p, tol()).unwrap()
        })
        .collect();
    for i in 0..4 {
        let he2 = if i < 3 {
            ups[i + 1].he_minus
        } else {
            body.find_half_edge(planted.membrane.face, ups[0].vertex, ups[1].vertex)
                .unwrap()
        };
        body.mef_chord(
            MefSite::Chords {
                he1: ups[i].he_minus,
                he2,
            },
            tol(),
        )
        .unwrap();
    }
    let new: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|k| !old.contains(k))
        .collect();
    for f in new {
        let outer = body.get_face(f).unwrap().outer;
        let corners: Vec<Point3<f64>> = body
            .loop_vertices(outer)
            .unwrap()
            .into_iter()
            .map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap())
            .collect();
        let surface = fx_topo::plane(&corners, tol());
        body.set_face_surface(
            f,
            FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    }
    let new: Vec<topo::EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|k| !drawn.contains(k))
        .collect();
    for e in new {
        let [a, b] = <[_; 2]>::from(topo::readback::edge_sides(&body, e).unwrap().surfaces());
        let (u, v) = body.edge_vertices(e).unwrap();
        let at = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (p, q) = (at(u), at(v));
        let mut spec = geom_brep::EdgeCurveSpec::line_between(p, q);
        spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(a, b),
            selector: geom_brep::CurveSelector::Witness(p.lerp(q, 0.5)),
        };
        body.set_edge_curve(e, spec, tol()).unwrap();
    }
    body
}

fn rev(v: &[(f64, f64, f64)]) -> Body<f64> {
    fx::revolved_about_y(
        v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(),
        Revolution::Full,
        tol(),
    )
}
fn ext(v: &[(f64, f64, f64)]) -> Body<f64> {
    fx::prism(
        v.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect(),
        2.0,
        tol(),
    )
}

type Case = (&'static str, Body<f64>, Box<dyn Fn(f64) -> f64>, bool);

fn main() {
    let filter = std::env::args().nth(1).unwrap_or_default();
    std::panic::set_hook(Box::new(|i| {
        eprintln!(
            "  panic: {}",
            i.to_string()
                .chars()
                .take(300)
                .collect::<String>()
                .replace('\n', " ")
        )
    }));
    let b = (core::f64::consts::PI / 8.0).tan();
    let r = 0.5;
    let cases: Vec<Case> = vec![
        (
            "plane (chamfer)",
            ext(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, 0.),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x| 2.5 - x),
            false,
        ),
        (
            "cylinder convex",
            ext(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, b),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x: f64| 0.5 + (r * r - (x - 1.5) * (x - 1.5)).sqrt()),
            false,
        ),
        (
            "cylinder concave",
            ext(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, -b),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x: f64| 1.0 - (r * r - (x - 2.0) * (x - 2.0)).sqrt()),
            false,
        ),
        (
            "cone",
            rev(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, 0.),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x| 2.5 - x),
            true,
        ),
        (
            "sphere convex",
            rev(&[(0., 0., 0.), (2., 0., b), (0., 2., 0.)]),
            Box::new(move |x: f64| (4.0 - x * x).sqrt()),
            true,
        ),
        (
            "torus convex",
            rev(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, b),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x: f64| 0.5 + (r * r - (x - 1.5) * (x - 1.5)).sqrt()),
            true,
        ),
        (
            "torus concave",
            rev(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 0.5, -b),
                (1.5, 1., 0.),
                (0., 1., 0.),
            ]),
            Box::new(move |x: f64| 1.0 - (r * r - (x - 2.0) * (x - 2.0)).sqrt()),
            true,
        ),
        (
            "sphere concave (bowl)",
            rev(&[
                (0., 0., 0.),
                (2., 0., 0.),
                (2., 2., 0.),
                (1.5, 2., -b),
                (0., 0.5, 0.),
            ]),
            Box::new(move |x: f64| 2.0 - (2.25 - x * x).sqrt()),
            true,
        ),
    ];
    println!("case | tier 3 | tier 3' | finish | assembly | embedding question");
    for (name, base, wall, turned) in &cases {
        // hole centre's radius, azimuth, bit, half width, end's height over the wall at its centre
        let mut rows: Vec<(f64, f64, Bit, f64, f64, &str)> = Vec::new();
        let x0 = if name.contains("bowl") { 1.0 } else { 1.8 };
        for (h, over) in [
            (0.001, 0.002),
            (0.001, 0.033),
            (0.01, 0.033),
            (0.05, 0.04),
            (0.05, 0.3),
            (0.05, 2.0),
            (0.125, 0.1),
            (0.125, 0.5),
        ] {
            rows.push((x0, 0.7, Bit::Square, h, over, "middle"));
        }
        rows.push((x0, 0.7, Bit::Round, 0.05, 0.3, "middle"));
        rows.push((x0, 0.7, Bit::Round, 0.05, 0.04, "middle"));
        rows.push((x0, 0.0, Bit::Square, 0.05, 0.3, "over the seam"));
        rows.push((x0, 0.06, Bit::Square, 0.05, 0.3, "near the seam"));
        rows.push((1.4985, 0.7, Bit::Square, 0.05, 0.3, "over the rim"));
        rows.push((1.9, 0.7, Bit::Square, 0.05, -0.02, "one side"));
        rows.push((x0, 0.7, Bit::Square, 0.05, -0.25, "inside"));
        for (x, az, bit, h, over, place) in rows {
            let at = if *turned {
                (x * az.cos(), x * az.sin())
            } else {
                (x, 1.0 + az)
            };
            let bw = if matches!(bit, Bit::Square) {
                "square"
            } else {
                "round"
            };
            let label = format!("{name}, {bw} {} across, end {over} over, {place}", 2.0 * h);
            if !label.contains(&filter) {
                continue;
            }
            let w = wall(x);
            // The oracle: how far the end stands over the wall, over its own
            // footprint, from the wall's height alone.
            let (mut lo, mut hi) = (f64::MAX, f64::MIN);
            for i in 0..=40 {
                for j in 0..=40 {
                    let (p, q) = (h * f64::from(i - 20) / 20.0, h * f64::from(j - 20) / 20.0);
                    if matches!(bit, Bit::Round) && p.hypot(q) > h {
                        continue;
                    }
                    let x = if *turned {
                        (at.0 + p).hypot(at.1 + q)
                    } else {
                        at.0 + p
                    };
                    let out = if x < 1.5 && !name.contains("sphere") {
                        w + over - 1.0
                    } else {
                        w + over - wall(x)
                    };
                    lo = lo.min(out);
                    hi = hi.max(out);
                }
            }
            let truth = if lo > hi {
                "unjudged"
            } else if hi < 0.0 {
                "sound"
            } else {
                "CROSSES"
            };
            let label = format!("{label}, {truth} [{lo:.3}, {hi:.3}]");
            match pierced(base, bit, at, h, (-0.5, 0.2), w + over) {
                Ok(body) => report(&label, &body),
                Err(e) => println!("{label} | not built: {e}"),
            }
        }
    }
    // A leaning square hole from the floor out through a side wall, by Euler
    // operators: a spline wall takes no Boolean here.
    let barrel = topo::test_support::barrel(1.0, 0.0);
    let barrel = topo::test_support::barrel_solid(&barrel, (0.0, 0.5), tol());
    let rod = fx::cylinder_of_arcs_at(2, 1.0, Point2::new(0., 0.), 0., 1., tol());
    for (name, base) in [("spline barrel", barrel), ("cylinder rod", rod)] {
        let label = format!("{name}, no hole");
        if label.contains(&filter) {
            report(&label, &base);
        }
        for (reach, h) in [
            (0.6, 0.05),
            (1.2, 0.001),
            (1.2, 0.05),
            (1.6, 0.05),
            (1.6, 0.2),
        ] {
            let label = format!(
                "{name}, a leaning square hole {} across, end at r = {reach}",
                2.0 * h
            );
            if !label.contains(&filter) {
                continue;
            }
            match catch_unwind(AssertUnwindSafe(|| leaning(&base, reach, h))) {
                Ok(body) => report(&label, &body),
                Err(_) => println!("{label} | not built"),
            }
        }
    }
    // Two solids: a peg through the wall of a plate, no hole.
    for (name, base, wall, turned) in &cases {
        let label = format!("{name}, a second solid's square peg through it");
        if !label.contains(&filter) {
            continue;
        }
        let x = if name.contains("bowl") { 1.0 } else { 1.8 };
        let w = wall(x);
        let mut two = base.clone();
        let (px, pz) = if *turned {
            (x * 0.7f64.cos(), x * 0.7f64.sin())
        } else {
            (x, 1.0)
        };
        let peg = fx::brick(
            (px - 0.05, px + 0.05),
            (w * 0.5, w + 1.0),
            (pz - 0.05, pz + 0.05),
            tol(),
        );
        topo::graft_disjoint(&mut two, &peg).unwrap();
        report(&label, &two);
    }
}
