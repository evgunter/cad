//! Measurement only: for the (body, edge, face) triples listed one per
//! line in the file `M3_LIST` (tab-separated, keys as `Debug` prints
//! them), each stranger of `face` beside `edge`, and its true distance to
//! the other face as a region (`WedgeReach::strangers_to_face`). One `M3`
//! line per stranger on stdout.
use pncad::geom_core::{Band, Tol};

fn main() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a linear band");
    let list = std::fs::read_to_string(std::env::var("M3_LIST").expect("M3_LIST")).unwrap();
    let want: Vec<(String, String, String)> = list
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[0].to_string(), f[1].to_string(), f[2].to_string())
        })
        .collect();
    let work = std::env::temp_dir().join("near-locus-m3-store");
    std::fs::create_dir_all(&work).unwrap();
    demo_tour::walk_tour(
        &mut |stop| {
            for sb in &stop.bodies {
                let name = format!("{}/{}", stop.name, sb.name);
                let mine: Vec<_> = want.iter().filter(|w| w.0 == name).collect();
                if mine.is_empty() {
                    continue;
                }
                let reach = pncad::topo::WedgeReach::for_runs(&sb.body);
                for (_, e, f) in mine {
                    let edge = sb.body.edges().map(|(k, _)| k).find(|k| format!("{k:?}") == *e);
                    let face = sb.body.faces().map(|(k, _)| k).find(|k| format!("{k:?}") == *f);
                    let (Some(edge), Some(face)) = (edge, face) else {
                        println!("M3 {name}\t{e}\t{f}\tMISSING");
                        continue;
                    };
                    let other = pncad::topo::edge_faces(&sb.body, edge)
                        .into_iter()
                        .find(|&g| g != face)
                        .unwrap_or(face);
                    let kind = sb.body.face_surface(other).map(|s| format!("{:?}", s.kind())).unwrap_or_default();
                    for (s, d, at, how) in reach.strangers_to_face(edge, face, band) {
                        println!("M3 {name}\t{e}\t{f}\t{other:?}\t{kind}\t{s}\t{d:e}\t{at:?}\t{how}");
                    }
                }
            }
        },
        &work,
        tol,
    );
    println!("M3 DONE");
}
