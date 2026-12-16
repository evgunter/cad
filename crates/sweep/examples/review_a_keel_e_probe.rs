//! MEASUREMENT ONLY (review A of PR 9461, ported from PR 9408 review A): the verdict door on every
//! built result of the near-tangent poses whose door asks moved, and
//! every face's plane and loops dumped as JSON for an outside check.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../tests/common/differential.rs"]
#[allow(dead_code, unreachable_pub)]
mod differential;

use differential::{nt_cube, nt_prisms};
use geom_core::{Band, Point3, Tol};
use topo::entity::LoopBoundary;
use topo::{AtRestBody, Body, BooleanError, BooleanResult};

fn pt(p: Point3<f64>) -> String {
    format!("[{:?},{:?},{:?}]", p.x, p.y, p.z)
}

fn face_geo(body: &Body<f64>, f: topo::FaceKey) -> Option<String> {
    let (origin, normal) = match body.face_surface(f).ok()? {
        geom::Surface::Plane { frame, .. } => (frame.origin(), frame.axis()),
        _ => return None,
    };
    let mut loops = Vec::new();
    for (lk, _, _) in body.face(f)?.loops() {
        let LoopBoundary::Cycle { first } = body.get_loop(lk)?.boundary else {
            continue;
        };
        let ring: Vec<String> = body
            .loop_cycle(first)?
            .into_iter()
            .filter_map(|he| {
                let h = body.get_half_edge(he)?;
                let v = h.start;
                let k = body.get_vertex(v)?.point;
                Some(format!(
                    "{{\"v\":\"{v:?}\",\"e\":\"{:?}\",\"p\":{}}}",
                    h.edge,
                    pt(*body.get_point(k)?)
                ))
            })
            .collect();
        loops.push(format!("[{}]", ring.join(",")));
    }
    Some(format!(
        "{{\"key\":\"{f:?}\",\"origin\":{},\"normal\":[{:?},{:?},{:?}],\"loops\":[{}]}}",
        pt(origin),
        normal.x,
        normal.y,
        normal.z,
        loops.join(",")
    ))
}

type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, BooleanError>;

fn main() {
    let tol = Tol::witness();
    let poses: [(&str, usize, f64, f64); 7] = [
        ("Ltop", 2, 13.0, -1e-9),
        ("Lbot", 2, 9.0, 1e-9),
        ("Lmirror", 2, 9.0, -1e-9),
        ("asym", 2, 13.0, -1e-9),
        ("Lmirror", 0, 12.0, -1e-9),
        ("Ltop", 0, 12.0, -1e-9),
        ("Ltop", 0, 12.0, 1e-9),
    ];
    let prisms = nt_prisms();
    for (name, edge, a, d) in poses {
        let pr = prisms.iter().find(|p| p.name == name).unwrap();
        let body = pr.body(tol);
        let cube = nt_cube(pr.v, pr.near_normal(edge, a, d), tol);
        let ops: [(&str, Op, bool); 6] = [
            ("prism ∪ cube", topo::union, false),
            ("cube ∪ prism", topo::union, true),
            ("prism ∩ cube", topo::intersect, false),
            ("cube ∩ prism", topo::intersect, true),
            ("prism ∖ cube", topo::subtract, false),
            ("cube ∖ prism", topo::subtract, true),
        ];
        for (op, f, swap) in ops {
            let tag = format!("{name} e{edge} a{a} d{d:e} {op}");
            let r = if swap { f(&cube, &body, tol) } else { f(&body, &cube, tol) };
            let bb = match &r {
                Ok(res) => res.body(),
                Err(e) => {
                    println!("RUN {tag} | refused {}", format!("{e:?}").chars().take(100).collect::<String>());
                    continue;
                }
            };
            let Some(bb) = bb else {
                println!("RUN {tag} | empty");
                continue;
            };
            let geometric = topo::geometric(&bb.body, tol).expect("tier 3");
            let report = topo::clearance::embedded(
                &geometric,
                bb.body.faces().map(|(k, _)| k).collect(),
                Band::linear(tol).expect("a linear band"),
                topo::clearance::Budgets {
                    max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: 1 << 16,
                },
            );
            println!("RUN {tag} | {:?}", report.verdict);
            let faces: Vec<String> = bb
                .body
                .faces()
                .filter_map(|(k, _)| face_geo(&bb.body, k))
                .collect();
            println!("FACES {{\"tag\":\"{tag}\",\"faces\":[{}]}}", faces.join(","));
        }
    }
}
