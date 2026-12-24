//! **An edge's class, at the doors that move its carrier.** A strip `w`
//! wide beside a unit wall, turned off it by 500·ε, parts from it by
//! `500·ε·w` whatever the doors do to the faces beside the two. The doors
//! that write the crease on a moved carrier read its faces' runs off the
//! boundary that has not moved yet.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_brep::{Dihedral, EdgeDescription, Station};
use geom_core::{Band, Point3, Tol, Vec3};
use topo::construction::Construct as _;
use topo::test_support::{Prism, prism, split_plane};
use topo::{Body, ChartMove, EdgeKey, FaceKey};

const HEIGHT: f64 = 3.0;

/// The wall, the strip and the room behind them; the crease is over the
/// outline's second corner.
fn walls(width: f64, tol: Tol) -> Prism<f64> {
    let rise = width * 500.0 * tol.eps();
    let outline = [
        (-1.0, 0.0),
        (0.0, 0.0),
        (width, rise),
        (width, 1.0),
        (-1.0, 1.0),
    ];
    prism::<f64>(&outline, HEIGHT, tol)
}

/// `walls`, its smooth crease described where it rests.
fn at_rest(width: f64, tol: Tol) -> (Body<f64>, EdgeKey, Prism<f64>) {
    let p = walls(width, tol);
    let mut body = p.body.clone();
    let crease = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [(p.bottom[1], p.top[1]), (p.top[1], p.bottom[1])].contains(&(a, b))
        })
        .unwrap();
    if matches!(kind(&body, crease).as_str(), "Scaffold") {
        body.describe_at_rest(crease, tol).unwrap();
    }
    topo::validate_geometric(&body, tol).expect("the walls stand at rest");
    (body, crease, p)
}

fn kind(body: &Body<f64>, edge: EdgeKey) -> String {
    let geom = body.get_curve_geom(body.get_edge(edge).unwrap().curve).unwrap();
    match geom.certified().unwrap().description() {
        EdgeDescription::Intersection { .. } => "Intersection",
        EdgeDescription::TangentIntersection { .. } => "TangentIntersection",
        EdgeDescription::OnPair { .. } => "OnPair",
        EdgeDescription::Chart(_) => "Chart",
        EdgeDescription::Scaffold(_) => "Scaffold",
    }
    .into()
}

/// The class tier 3 reads the stored edge under.
fn rest_class(body: &Body<f64>, edge: EdgeKey, tol: Tol) -> String {
    let band = Band::linear(tol).unwrap();
    let curve = body.get_curve_geom(body.get_edge(edge).unwrap().curve).unwrap();
    let curve = curve.certified().unwrap();
    let (t0, t1) = curve.params();
    let [a, b] = topo::edge_faces(body, edge).map(|f| body.face_surface(f).unwrap());
    let reach = topo::edge_wedge_reach(body, edge, band).unwrap();
    let station = Station::on(curve.carrier(), geom::mid_param(t0, t1));
    match geom_brep::classify_dihedral_at(a, b, station, reach.bounds(), band) {
        Ok(Dihedral::Tangent(_)) => "smooth".into(),
        Ok(Dihedral::Corner(_)) => "corner".into(),
        Err(e) => format!("in band {:?}", e.diag().predicate),
    }
}

/// Every face moved out by `d`, each its own chart.
fn all_faces(body: &Body<f64>, d: f64) -> Vec<ChartMove<f64>> {
    let faces: Vec<FaceKey> = body.faces().map(|(f, _)| f).collect();
    let mut seen = Vec::new();
    let mut moves: Vec<ChartMove<f64>> = Vec::new();
    for f in faces {
        let s = body.get_face(f).unwrap().surface;
        if let Some(k) = seen.iter().position(|&x| x == s) {
            moves[k].faces.push(f);
        } else {
            seen.push(s);
            moves.push(ChartMove { faces: vec![f], distance: d });
        }
    }
    moves
}

#[test]
fn probe_offsets() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for width in [1e-3, 1.0] {
        for d in [0.0, 1e-4, 0.01, 0.1, 0.5, -0.01, -0.1] {
            // Together.
            let (mut body, crease, _) = at_rest(width, tol);
            let moves = all_faces(&body, d);
            let got = topo::offset_planes_together(&mut body, &moves, band, tol);
            report(&format!("together all w={width} d={d}"), &body, crease, got.map(|_| ()), tol);
            // The two faces of the crease alone move; the far wall holds.
            let (mut body, crease, _) = at_rest(width, tol);
            let mut moves = all_faces(&body, 0.0);
            let pair = topo::edge_faces(&body, crease);
            for m in &mut moves {
                if m.faces.iter().any(|f| pair.contains(f)) {
                    m.distance = d;
                }
            }
            let got = topo::offset_planes_together(&mut body, &moves, band, tol);
            report(&format!("together pair w={width} d={d}"), &body, crease, got.map(|_| ()), tol);
            // The far wall of the strip alone.
            let (mut body, crease, p) = at_rest(width, tol);
            let far = p.side_faces[2];
            let got = topo::replace_face_offset(&mut body, far, d, tol);
            report(&format!("far wall w={width} d={d}"), &body, crease, got.map(|_| ()), tol);
        }
    }
}

fn report<E: std::fmt::Debug>(
    what: &str,
    body: &Body<f64>,
    crease: EdgeKey,
    got: Result<(), E>,
    tol: Tol,
) {
    match got {
        Ok(()) if body.get_edge(crease).is_none() => println!("{what}: joined away"),
        Ok(()) => {
            let rest = topo::validate_geometric(body, tol);
            println!(
                "{what}: stored {} rest {} valid {}",
                kind(body, crease),
                rest_class(body, crease, tol),
                match rest {
                    Ok(_) => "yes".to_string(),
                    Err(e) => format!("NO {}", &format!("{e:?}")[..300.min(format!("{e:?}").len())]),
                }
            );
        }
        Err(e) => {
            let e = format!("{e:?}");
            println!("{what}: refused {}", &e[..260.min(e.len())]);
        }
    }
}
#[test]
fn unused_imports_hold() {
    let _ = (Point3::<f64>::origin(), Vec3::<f64>::unit_x());
    let _ = split_plane::<f64>;
}

/// The stored creases on the axis of `body`, each with its class at rest.
fn creases(body: &Body<f64>, tol: Tol) -> String {
    let on_axis = |p: Point3<f64>| p.x.hypot(p.y) < 1e-9;
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            [a, b]
                .iter()
                .all(|&v| on_axis(*body.get_point(body.get_vertex(v).unwrap().point).unwrap()))
        })
        .map(|e| format!("{}/{}", kind(body, e), rest_class(body, e, tol)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn cut<E: std::fmt::Debug>(e: &E) -> String {
    format!("{e:?}").chars().take(330).collect()
}

/// A corner's strip cut down to where it is no corner, and a smooth one
/// widened to where it is one.
#[test]
fn probe_trims_and_widens() {
    let tol = Tol::witness();
    for keep in [0.5, 0.1, 0.03, 0.01, 5e-3, 1.9e-3, 1e-3, 1e-4] {
        let (body, _, _) = at_rest(1.0, tol);
        let body = topo::finish(topo::Built::of(body), tol).unwrap();
        let plane = split_plane(Point3::new(keep, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), tol);
        match topo::split(&body, &plane, tol) {
            Ok(c) => {
                let topo::SplitPart::Body(half) = c.below else { panic!() };
                println!(
                    "split keeps {keep}: {} valid {:?}",
                    creases(&half, tol),
                    topo::validate_geometric(&half, tol).map_err(|e| cut(&e)).err()
                );
            }
            Err(e) => println!("split keeps {keep}: REFUSED {}", cut(&e)),
        }
        let knife = topo::test_support::brick::<f64>((keep, 2.0), (-1.0, 2.0), (-1.0, 4.0), tol);
        let knife = topo::finish(topo::Built::of(knife), tol).unwrap();
        match topo::subtract(&body, &knife, tol) {
            Ok(b) => println!("subtract keeps {keep}: {}", creases(&b.body().unwrap().body, tol)),
            Err(e) => println!("subtract keeps {keep}: REFUSED {}", cut(&e)),
        }
        // Back again: the narrow piece and the rest of the strip.
        if (1.9e-3..=0.02).contains(&keep) {
            continue; // the narrow piece is itself in band
        }
        let narrow = topo::finish(topo::Built::of(at_rest(keep, tol).0), tol).unwrap();
        let t = 500.0 * tol.eps();
        let rest = prism::<f64>(&[(keep, keep * t), (1.0, t), (1.0, 1.0), (keep, 1.0)], HEIGHT, tol);
        let rest = topo::finish(topo::Built::of(rest.body), tol).unwrap();
        for (o, r) in [("narrow∪rest", topo::union(&narrow, &rest, tol)), ("rest∪narrow", topo::union(&rest, &narrow, tol))] {
            match r {
                Ok(b) => println!("{o} {keep}: {}", creases(&b.body().unwrap().body, tol)),
                Err(e) => println!("{o} {keep}: REFUSED {}", cut(&e)),
            }
        }
    }
}
