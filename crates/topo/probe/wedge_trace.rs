//! MEASUREMENT ONLY (embed/wedge-trace): the sector sliver's `∩` in poses.
//! `WT_POSES=0,3` `WT_DIPS=20,25,500` `WT_SCALARS=f64,Interval` select rows.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Interval, Point3, Tol, Vec3};
use topo::test_support as common;
use topo::{AtRestBody, BooleanResult, intersect, validate_geometric};

pub const POSES: [((f64, f64, f64), f64, &str); 9] = [
    ((0.0, 0.0, 1.0), 0.0, "z 0"),
    ((0.0, 0.0, 1.0), 0.3, "z 0.3"),
    ((0.0, 0.0, 1.0), 1.1, "z 1.1"),
    ((1.0, 0.0, 0.0), 0.7, "x 0.7"),
    ((1.0, 2.0, 3.0), 0.9, "(1,2,3) 0.9"),
    ((0.0, 1.0, 0.0), 2.0, "y 2.0"),
    ((3.0, -1.0, 2.0), -1.3, "(3,-1,2) -1.3"),
    ((1.0, 1.0, 0.0), 0.5, "(1,1,0) 0.5"),
    ((2.0, -3.0, 1.0), 2.5, "(2,-3,1) 2.5"),
];

fn rot(ax: (f64, f64, f64), th: f64) -> impl Fn(Vec3<f64>) -> Vec3<f64> + Copy {
    let n = (ax.0 * ax.0 + ax.1 * ax.1 + ax.2 * ax.2).sqrt();
    let k = Vec3::new(ax.0 / n, ax.1 / n, ax.2 / n);
    let (c, s) = (th.cos(), th.sin());
    move |v: Vec3<f64>| {
        if th == 0.0 {
            return v;
        }
        v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
    }
}

fn at(e: [[f64; 3]; 3], u: f64, v: f64, w: f64) -> Vec3<f64> {
    let [a, b, c] = e;
    Vec3::new(
        u * a[0] + v * b[0] + w * c[0],
        u * a[1] + v * b[1] + w * c[1],
        u * a[2] + v * b[2] + w * c[2],
    )
}

fn env_list(k: &str, d: &str) -> Vec<String> {
    std::env::var(k)
        .unwrap_or_else(|_| d.to_owned())
        .split(',')
        .map(str::to_owned)
        .collect()
}

fn row<T>(pose: usize, dip_eps: f64, scalar: &str, brick_block: bool) -> String
where
    T: Decide
        + geom_core::Bounds
        + geom_core::CertifiedBounds
        + geom_core::Certifies
        + topo::AtRestPolicy<Finished = AtRestBody<T>>
        + topo::props::CertifiedPolicy
        + geom_brep::ScalarLanes,
{
    let tol = Tol::witness();
    let (ax, th, name) = POSES[pose];
    let r = rot(ax, th);
    let dip = dip_eps * tol.eps();
    let e = [[10.0, 1.0, -dip], [0.2e-3, 1e-3, 0.0], [0.0, 0.0, 1e-3]];
    let corner = Vec3::new(5.0, 5.0, 0.0);
    let lift = |p: Vec3<f64>| Point3::new(p.x, p.y, p.z).map(T::from_f64);
    let block = if brick_block {
        common::finished("block", common::brick::<T>((0.0, 20.0), (0.0, 20.0), (-20.0, 0.0), tol), tol)
    } else {
        common::finished(
            "block",
            common::mapped_cube(
                move |u, v, w| lift(r(Vec3::new(20.0 * u, 20.0 * v, 20.0 * w - 20.0))),
                tol,
            ),
            tol,
        )
    };
    let wedge = common::finished(
        "wedge",
        common::mapped_cube(move |u, v, w| lift(r(at(e, u, v, w) + corner)), tol),
        tol,
    );
    let head = format!(
        "ROW pose=[{name}]{} dip={dip_eps}e scalar={scalar}",
        if brick_block { " brick" } else { "" }
    );
    let t0 = std::time::Instant::now();
    let meet = match intersect(&block, &wedge, tol) {
        Ok(BooleanResult::Body(b)) => b.body.clone().into_body(),
        Ok(other) => return format!("{head} | boolean: no body {other:?}"),
        Err(e) => {
            return format!(
                "{head} | boolean ESCALATES: {}",
                e.render(geom_brep::recourse::Reading::Build)
            );
        }
    };
    let tier3 = match validate_geometric(&meet, tol) {
        Ok(()) => "ok".to_owned(),
        Err(v) => format!("{v:?}"),
    };
    let geometric = match topo::geometric(&meet, tol) {
        Ok(g) => g,
        Err(v) => return format!("{head} | tier3={tier3} | geometric() refuses {v:?}"),
    };
    let faces: Vec<_> = meet.faces().map(|(k, _)| k).collect();
    let nfaces = faces.len();
    let report = topo::clearance::embedded(
        &geometric,
        faces,
        Band::linear(tol).unwrap(),
        topo::clearance::Budgets {
            max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    let r = &report.receipt;
    let verdict = format!("{:?}", report.verdict);
    format!(
        "{head} | faces={nfaces} tier3={tier3} | {} | cand={} disch={} viol={} within={} refused={} splits={} cert={} | {:.2}s",
        if verdict.len() > 600 { &verdict[..600] } else { &verdict },
        r.candidates,
        r.discharged,
        r.violated,
        r.within,
        r.refused,
        r.splits,
        r.certified,
        t0.elapsed().as_secs_f64()
    )
}

#[test]
fn wedge_trace_table() {
    let poses = env_list("WT_POSES", "0,1,2,3,4,5,6,7,8");
    let dips = env_list("WT_DIPS", "500,25,20");
    let scalars = env_list("WT_SCALARS", "f64,Interval");
    let brick = std::env::var("WT_BRICK").is_ok();
    for p in &poses {
        let p: usize = p.parse().unwrap();
        for d in &dips {
            let d: f64 = d.parse().unwrap();
            for s in &scalars {
                let line = std::panic::catch_unwind(|| match s.as_str() {
                    "f64" => row::<f64>(p, d, "f64", brick),
                    _ => row::<Interval>(p, d, "Interval", brick),
                })
                .unwrap_or_else(|e| {
                    format!(
                        "ROW pose={p} dip={d} scalar={s} | PANIC {:?}",
                        e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                    )
                });
                println!("{line}");
            }
        }
    }
}
