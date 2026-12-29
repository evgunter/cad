//! Probes for the review of PR 12068. Each prints what it measured.
#![allow(clippy::all, clippy::pedantic, missing_docs, dead_code)]

use geom_core::{Point2, Tol, WorkAllowance};
use std::collections::BTreeMap;
use sweep::Revolution;
use sweep::blend::fillet_edges;
use sweep::test_support::{block, finished, prism, revolved_about_y};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, ShellError};

fn p(x: f64, y: f64) -> Point2<f64> {
    Point2::new(x, y)
}

fn kind(b: &Body<f64>, f: FaceKey) -> String {
    match b.face_surface(f) {
        Ok(s) => format!("{s:?}").split([' ', '(', '{']).next().unwrap().to_owned(),
        Err(_) => "?".into(),
    }
}

/// The edges of `b` whose two ends satisfy `take`.
fn edges_where(b: &Body<f64>, take: impl Fn([[f64; 3]; 2]) -> bool) -> Vec<EdgeKey> {
    b.edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let at = |v| b.vertex_points().find(|(k, _)| *k == v).unwrap().1;
            let (s, e) = b.edge_vertices(k).unwrap();
            let (s, e) = (at(s), at(e));
            take([[s.x, s.y, s.z], [e.x, e.y, e.z]])
        })
        .collect()
}

fn bodies(tol: Tol) -> Vec<(String, AtRestBody<f64>, f64)> {
    let mut out: Vec<(String, AtRestBody<f64>, f64)> = Vec::new();
    let mut put = |name: String, b: Body<f64>, scale: f64| {
        out.push((name.clone(), finished("probe", b, tol), scale));
    };
    let sharp = finished("block", block::<f64>(0.06, 0.04, 0.03, tol), tol);
    let all: Vec<EdgeKey> = sharp.edges().map(|(k, _)| k).collect();
    for (what, n) in [("all", 12usize), ("one", 1)] {
        let r = 0.004;
        if let Ok(b) = fillet_edges(&sharp, &all[..n], r, tol) {
            put(format!("box rounded {what} r=.004"), Body::clone(&b.body), 0.03);
        }
    }
    put("box".into(), block::<f64>(0.06, 0.04, 0.03, tol), 0.03);
    for sag in [0.02, 0.05, 0.1, 0.3, 0.7, 1.0] {
        put(
            format!("bar chord sag {sag}"),
            prism(vec![(p(-1.0, 0.0), sag), (p(1.0, 0.0), 0.0)], 1.0, tol),
            1.0,
        );
    }
    // A slot: two flats tangent to two half rounds.
    put(
        "stadium".into(),
        prism(
            vec![(p(-1.0, -0.5), 0.0), (p(1.0, -0.5), 1.0), (p(1.0, 0.5), 0.0), (p(-1.0, 0.5), 1.0)],
            1.0,
            tol,
        ),
        1.0,
    );
    // Wedges of a leaning wall.
    for deg in [2.0f64, 5.0, 10.0, 20.0, 45.0, 70.0] {
        let h = 2.0 * deg.to_radians().tan();
        put(
            format!("wedge {deg}"),
            prism(vec![(p(0.0, 0.0), 0.0), (p(2.0, 0.0), 0.0), (p(2.0, h), 0.0)], 1.0, tol),
            h.min(1.0),
        );
    }
    // Turned bodies: narrowing neck, dome on a rod, frustums, half ball.
    let full = Revolution::Full;
    put(
        "tangent dome on a rod".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.0), (p(0.5, 1.0), (std::f64::consts::FRAC_PI_8).tan()), (p(0.0, 1.5), 0.0)],
            full, tol),
        0.5,
    );
    for lean in [-0.3, -0.1, 0.1, 0.3] {
        put(
            format!("frustum top r {}", 0.5 + lean),
            revolved_about_y(
                vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.0), (p(0.5 + lean, 1.0), 0.0), (p(0.0, 1.0), 0.0)],
                full, tol),
            0.5,
        );
    }
    put(
        "half ball".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), (std::f64::consts::FRAC_PI_8).tan()), (p(0.0, 0.5), 0.0)],
            full, tol),
        0.5,
    );
    put(
        "shallow cap".into(),
        revolved_about_y(
            vec![(p(0.0, 0.0), 0.0), (p(0.5, 0.0), 0.1), (p(0.0, 0.1), 0.0)],
            full, tol),
        0.1,
    );
    out
}

fn volume(b: &AtRestBody<f64>, tol: Tol) -> f64 {
    match topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol)) {
        Ok(m) => m.enclosure.volume,
        Err(_) => f64::NAN,
    }
}


fn open_flat(b: &AtRestBody<f64>, t: f64, faces: &[FaceKey], tol: Tol) -> Result<topo::Shelled<f64>, String> {
    let open = topo::Opening::of_list(faces.to_vec(), topo::OpeningMode::Flat).unwrap();
    topo::shell_open(b, t, &open, tol, WorkAllowance::ONE).map_err(|e| match e {
        ShellError::NoFlatEnd { face, error, .. } => format!("[NOFLATEND] {}", ShellError::Face { face, error }),
        e => e.to_string(),
    })
}

fn hash(s: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    h.finish()
}

/// One line a case: the volume and a hash of the whole answer's `Debug`,
/// or the refusal, with `NoFlatEnd` put back into the words it stands for.
#[test]
fn compare() {
    let tol = Tol::witness();
    for (name, body, scale) in bodies(tol) {
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let mut picks: Vec<Vec<FaceKey>> = faces.iter().map(|&f| vec![f]).collect();
        if faces.len() < 8 {
            for i in 0..faces.len() { for j in 0..i { picks.push(vec![faces[j], faces[i]]); } }
        }
        for pick in &picks {
            for frac in [0.05, 0.13, 0.3, 0.8] {
                let t = scale * frac;
                let said = match open_flat(&body, t, pick, tol) {
                    Ok(s) => {
                        let b = volume(&s.body, tol);
                        format!("OPENS {b:.12} {:016x}", hash(&format!("{s:?}")))
                    }
                    Err(e) => e,
                };
                println!("CMP {name} | {pick:?} | {t:.4} | {said}");
            }
        }
    }
}
