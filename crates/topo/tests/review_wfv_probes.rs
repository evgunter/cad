//! Review probes for PR 7931 (whole-face verdicts). Diagnostic rows: each
//! prints what the public doors return so the base and the head can be
//! compared; none asserts. Run with `--nocapture` and grep `PROBE`.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Band, Point3, Tol, Vec3};
use topo::splitting::{SplitPart, split};
use topo::test_support::{face_facing, finished, mapped_cube, prism, split_plane};

fn part(p: &SplitPart<f64>) -> String {
    match p.body() {
        None => "Empty".into(),
        Some(b) => {
            let b: &topo::Body<f64> = b;
            format!("Body(faces {})", b.faces().count())
        }
    }
}

fn split_says(body: &topo::Body<f64>, origin: Point3<f64>, normal: Vec3<f64>, tol: Tol) -> String {
    let operand = finished("the operand", body.clone(), tol);
    let plane = split_plane(origin, normal.normalize(), tol);
    match split(&operand, &plane, tol) {
        Ok(r) => format!("Ok(above {}, below {})", part(&r.above), part(&r.below)),
        Err(e) => {
            let s = format!("{e:?}");
            format!("Err({})", &s[..s.len().min(220)])
        }
    }
}

/// P2: a diamond prism's top face read from its corner vertex, the plane
/// turned about the y axis through that vertex by `c·ε` per unit.
#[test]
fn probe_diamond_tilt_window() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    let profile = [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)];
    let body = prism::<f64>(&profile, 1.0, tol).body;
    for c in [
        3.0, 4.0, 4.3, 4.4, 4.5, 4.6, 4.7, 4.8, 4.9, 4.95, 5.0, 5.05, 5.2, 5.6, 6.0, 8.0,
    ] {
        for sign in [1.0, -1.0] {
            let s = sign * c * eps;
            let got = split_says(
                &body,
                Point3::new(1.0, 0.0, 1.0),
                Vec3::new(-s, 0.0, 1.0),
                tol,
            );
            println!("PROBE diamond eps={eps:e} c={} : {got}", sign * c);
        }
    }
}

/// P3: a slab whose top is `len` along a side bent in at its middle vertex
/// and `deep` deep, against a plane hinged on the side through that
/// vertex and turned `k·ε` per unit of depth.
fn slab(len: f64, deep: f64, tol: Tol) -> topo::Body<f64> {
    let bend = 0.01;
    let profile = [
        (0.0, 0.0),
        (len / 2.0, bend),
        (len, 0.0),
        (len, deep),
        (0.0, deep),
    ];
    prism::<f64>(&profile, 1.0, tol).body
}

#[test]
fn probe_hinged_slabs() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    for (name, len, deep) in [("strip 100x1", 100.0, 1.0), ("deep 2x100", 2.0, 100.0)] {
        let body = slab(len, deep, tol);
        for k in [0.0, 0.05, -0.05, 0.5, -0.5, 2.0, -2.0] {
            let theta = k * eps;
            let got = split_says(
                &body,
                Point3::new(len / 2.0, 0.01, 1.0),
                Vec3::new(0.0, -theta, 1.0),
                tol,
            );
            println!("PROBE slab {name} eps={eps:e} k={k} : {got}");
        }
    }
}

/// P4: a long tool resting on the strip's top, its bottom turned `k·ε` per
/// unit of depth about the strip's side: within `0.4ε` of the top over
/// the tool.
#[test]
fn probe_strip_and_tool() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let body = slab(100.0, 1.0, tol);
    for k in [0.0, 0.5, -0.5] {
        let theta = k * eps;
        let corner = Point3::new(10.0, 0.2, 1.0 + theta * (0.2 - 0.01));
        let tool = mapped_cube(
            move |u, v, w| {
                corner
                    + Vec3::new(80.0, 0.0, 0.0) * u
                    + Vec3::new(0.0, 0.6, theta * 0.6) * v
                    + Vec3::new(0.0, 0.0, 1.0) * w
            },
            tol,
        );
        let slab = finished("the strip", body.clone(), tol);
        let tool = finished("the tool", tool, tol);
        let door = topo::boolean::carrier_pair_decided(
            &slab,
            face_facing(&slab, 1.0),
            &tool,
            face_facing(&tool, -1.0),
            band,
        );
        println!("PROBE strip+tool eps={eps:e} k={k} door: {door:?}");
        for (op, out) in [
            ("strip ∪ tool", topo::union(&slab, &tool, tol).map(|_| ())),
            ("tool ∪ strip", topo::union(&tool, &slab, tol).map(|_| ())),
            (
                "strip ∖ tool",
                topo::subtract(&slab, &tool, tol).map(|_| ()),
            ),
        ] {
            let s = format!("{out:?}");
            println!(
                "PROBE strip+tool eps={eps:e} k={k} {op}: {}",
                &s[..s.len().min(220)]
            );
        }
    }
}
