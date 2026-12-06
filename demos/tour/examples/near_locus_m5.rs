//! Measurement only: the prototype reader of a part's distance to the
//! other face as trimmed (`pncad::topo::clearance::part_distance_probe`)
//! on the (body, edge, face, stranger) rows of the file `M5_LIST`, in
//! the file's order, until `M5_SECONDS` have passed. One `M5` line each.
use pncad::geom_core::{Band, Tol};
use pncad::topo::clearance::part_distance_probe::{Part, boundary_then_point, part_to_face};

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a linear band");
    let budget: f64 = std::env::var("M5_SECONDS").map_or(3000.0, |s| s.parse().unwrap());
    let cap: usize = std::env::var("M5_CAP").map_or(2_000_000, |s| s.parse().unwrap());
    let list = std::fs::read_to_string(std::env::var("M5_LIST").expect("M5_LIST")).unwrap();
    let rows: Vec<Vec<String>> = list
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.split('\t').map(str::to_string).collect())
        .collect();
    let started = std::time::Instant::now();
    let work = std::env::temp_dir().join("near-locus-m5-store");
    std::fs::create_dir_all(&work).unwrap();
    let mut bodies = std::collections::BTreeMap::new();
    demo_tour::walk_tour(
        &mut |stop| {
            for sb in &stop.bodies {
                let name = format!("{}/{}", stop.name, sb.name);
                if rows.iter().any(|r| r[0] == name) {
                    bodies.insert(name, sb.body.clone());
                }
            }
        },
        &work,
        tol,
    );
    for r in &rows {
        if started.elapsed().as_secs_f64() > budget {
            println!("M5 STOPPED at the time budget");
            break;
        }
        let Some(body) = bodies.get(&r[0]) else { continue };
        let face = body.faces().map(|(k, _)| k).find(|k| format!("{k:?}") == r[2]);
        let edge = body.edges().map(|(k, _)| k).find(|k| format!("{k:?}") == r[3]);
        let vertex = body.vertex_points().map(|(k, _)| k).find(|k| format!("{k:?}") == r[3]);
        let part = match (edge, vertex) {
            (Some(e), _) => Part::Edge(e),
            (None, Some(v)) => Part::Vertex(v),
            _ => continue,
        };
        let Some(face) = face else { continue };
        if std::env::var("M6_READER").is_ok_and(|r| r == "b") {
            match boundary_then_point(body, part, face, band, cap) {
                Ok(x) => println!(
                    "M6B\t{}\t{}\tvs {}\tpart {}\ttrue {}\t{}\tboundary {:e}\tpairs {}\tplaced {}\tsurface {:?}\t{:.4}s",
                    r[0], r[1], r[2], r[3], r[4], x.verdict, x.boundary_lower, x.pairs, x.placed, x.surface, x.seconds
                ),
                Err(e) => println!("M6B\t{}\t{}\tvs {}\tpart {}\tno reading: {e}", r[0], r[1], r[2], r[3]),
            }
            continue;
        }
        match part_to_face(body, part, face, band, 60, cap) {
            Ok(x) => println!(
                "M5\t{}\t{}\tvs {}\tpart {}\ttrue {}\t{}\tlower {:e}\tupper {:e}\texhibit {:?}\tdepth {}/{}\tpairs {}\tcells {}/{}/{}\t{:.3}s",
                r[0], r[1], r[2], r[3], r[4], x.verdict, x.lower, x.upper, x.exhibit, x.depth_part, x.depth_face, x.pairs, x.inside, x.outside, x.undecided, x.seconds
            ),
            Err(e) => println!("M5\t{}\t{}\tvs {}\tpart {}\tno reading: {e}", r[0], r[1], r[2], r[3]),
        }
    }
    println!("M5 DONE {:.1}s", started.elapsed().as_secs_f64());
}
