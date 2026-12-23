//! REVIEW PROBE (PR 9767), common to base and head: prints `PROBE` lines.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr, unused)]

use crate::boolean::carrier_pair_relation;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, face_facing, mapped_cube, prism_z, brick};
use crate::{Body, ContactRecords};
use geom_core::{Band, Point3, Tol};

const KS: [f64; 14] = [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 9.0, 10.0, 14.0, 15.0, 19.0, 20.0, 21.0, 30.0];

fn head(s: String) -> String {
    let cut = s.find(|c| c == '{' || c == '(').unwrap_or(s.len());
    s[..cut].trim().to_string()
}
fn door<T: std::fmt::Debug, E: std::fmt::Debug, U: std::fmt::Debug>(r: &Result<Result<T, E>, U>) -> String {
    match r {
        Ok(Ok(rel)) => format!("{rel:?}"),
        Ok(Err(e)) => { let s = format!("{e:?}"); let h = head(s.clone());
            let m = if s.contains("Unread(") {"/Unread"} else if s.contains("Unreadable(") {"/Unreadable"} else {""};
            let rel = ["SameOriented","SameOpposite","Distinct"].iter().find(|r| s.contains(**r)).copied().unwrap_or("");
            let rung = ["Parallel","Orientation"].iter().find(|r| s.contains(**r)).copied().unwrap_or("");
            format!("{h}{m}:{rel}{rung}") }
        Err(u) => format!("unread:{u:?}"),
    }
}
fn fin(body: impl FnOnce() -> Body<f64>, tol: Tol) -> String {
    let body = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(body)) { Ok(b) => b, Err(p) => return format!("UNBUILT {}", p.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(110).collect::<String>()) };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::finish(crate::Built::of(body), tol))) {
        Ok(Ok(_)) => "finished".into(),
        Ok(Err(e)) => { let s = format!("{e:?}"); let mut names: Vec<String> = Vec::new();
            for key in ["PairInsideUnknown","MergeUndecidedAtRest","Unmerged","NeighbourCoincidence","Narrow","Escalated","CoplanarNeighbours","InvalidInput","Sliver","Degenerate","ZeroArea","ShortEdge","Undecid"] { if s.contains(key) { names.push(key.into()); } }
            format!("ERR[{}] {}", names.join(","), &s[..s.len().min(160)]) }
        Err(p) => format!("PANIC {}", p.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(160).collect::<String>()),
    }
}
fn boolean<F: crate::FinishedBody>(op: &str, a: &F, b: &F, tol: Tol) -> String where F::Scalar: geom_core::Decide + geom_core::Bounds {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op { "union" => crate::union(a, b, tol), "subtract" => crate::subtract(a, b, tol), _ => crate::intersect(a, b, tol) }));
    match r { Ok(Ok(_)) => "built".into(), Ok(Err(e)) => { let s = format!("{:?}", e); format!("ERR {}", &s[..s.len().min(140)]) }, Err(p) => format!("PANIC {}", p.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(160).collect::<String>()) }
}

#[test]
#[ignore = "review probe"]
fn rp_cubes() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for k in KS {
        let theta = k * band.zero();
        let (s, c) = theta.sin_cos();
        let lower = crate::test_support::finished("lower", mapped_cube(|x, y, z| Point3::new(x, y, z), tol), tol);
        let upper = crate::test_support::finished("upper", mapped_cube(move |x, y, z| { let (dy, dz) = (y - 0.5, z); Point3::new(x, 0.5 + c * dy - s * dz, 1.0 + s * dy + c * dz) }, tol), tol);
        let read = carrier_pair_relation(&lower, face_facing(&lower, 1.0), &upper, face_facing(&upper, -1.0), band);
        let rev = carrier_pair_relation(&upper, face_facing(&upper, -1.0), &lower, face_facing(&lower, 1.0), band);
        eprintln!("PROBE cubes eps={:e} k={k} door={} rev={} union={} sub={}", band.zero(), door(&read), door(&rev), boolean("union", &lower, &upper, tol), boolean("subtract", &lower, &upper, tol));
    }
}

#[test]
#[ignore = "review probe"]
fn rp_cylinders() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for k in KS {
        let theta = k * band.zero();
        let mut a = Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = carrier_pair_relation(&a, fa, &b, fb, band);
        let rev = carrier_pair_relation(&b, fb, &a, fa, band);
        eprintln!("PROBE cylinders eps={:e} k={k} door={} rev={}", band.zero(), door(&read), door(&rev));
    }
}

/// A needle w × t × len, a thin plate, a sliver.
#[test]
#[ignore = "review probe"]
fn rp_thin_bricks() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    for len in [1.0, 100.0] {
        for (w, t) in [(0.5, 0.5), (3.0, 3.0), (5.0, 5.0), (9.0, 9.0), (12.0, 12.0), (15.0, 15.0), (25.0, 25.0), (60.0, 60.0), (5.0, 1e9), (12.0, 1e9), (25.0, 1e9), (5.0, 30.0), (12.0, 30.0)] {
            let body = || brick::<f64>((0.0, len), (0.0, w * e), (0.0, (t * e).min(1.0)), tol);
            eprintln!("PROBE needle eps={e:e} len={len} w={w}eps t={t}eps finish={}", fin(body, tol));
        }
    }
}

/// A brick with a chamfer of leg c along one long edge.
#[test]
#[ignore = "review probe"]
fn rp_chamfer() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    for len in [1.0, 100.0] {
        for c in [3.0, 8.0, 12.0, 20.0, 50.0, 1e6] {
            let c = c * e;
            let body = || prism_z::<f64>(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0 - c), (2.0 - c, 1.0), (0.0, 1.0)], 0.0, len, tol).body;
            eprintln!("PROBE chamfer eps={e:e} len={len} c={:e} finish={}", c, fin(body, tol));
        }
    }
}

/// A prism whose top is two strips meeting at a ridge lifted d.
#[test]
#[ignore = "review probe"]
fn rp_ridge() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    for len in [1.0, 100.0] {
        for d in [0.2, 0.45, 0.6, 1.5, 3.0, 6.0, 9.5, 11.0, 15.0, 30.0, 100.0, 1000.0] {
            let d = d * e;
            let body = || prism_z::<f64>(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0 + d), (0.0, 1.0)], 0.0, len, tol).body;
            eprintln!("PROBE ridge eps={e:e} len={len} d={:e} finish={}", d, fin(body, tol));
        }
    }
}

/// A tiny facet beside large faces: a corner cut off a ridge by a small step.
#[test]
#[ignore = "review probe"]
fn rp_tiny_beside_large() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    for s in [3.0, 8.0, 12.0, 30.0, 300.0] {
        for slope in [1e-3, 1e-1, 1.0] {
            let s = s * e;
            // a short segment of length s rising at `slope` from the top's corner.
            let body = || prism_z::<f64>(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (s, 1.0), (0.0, 1.0 + s * slope)], 0.0, 1.0, tol).body;
            eprintln!("PROBE tiny eps={e:e} s={:e} slope={slope} finish={}", s, fin(body, tol));
        }
    }
}

/// The census's bracket and a block on its wall, the block's face turned or offset.
#[test]
#[ignore = "review probe"]
fn rp_census() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e0 = band.zero();
    for mode in ["turn", "offset", "tilt_z"] {
        for k in [0.0, 0.3, 0.9, 1.5, 3.2, 6.0, 9.0, 12.0, 30.0, -0.3, -0.9, -1.5, -3.2, -6.0, -9.0, -12.0, -30.0] {
            let e = k * e0;
            let (p, a, b, c) = match mode {
                "turn" => ([1.0, 1.2, 0.0], [1.5, 0.0, 0.0], [e, 1.8, 0.0], [0.0, 0.0, 1.0]),
                "offset" => ([1.0 + e, 1.2, 0.0], [1.5, 0.0, 0.0], [0.0, 1.8, 0.0], [0.0, 0.0, 1.0]),
                _ => ([1.0, 1.2, 0.0], [1.5, 0.0, 0.0], [0.0, 1.8, 0.0], [e, 0.0, 1.0]),
            };
            let mut body = prism_z::<f64>(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)], 0.0, 1.0, tol).body;
            let part = mapped_cube::<f64>(move |u, v, w| Point3::new(p[0] + u * a[0] + v * b[0] + w * c[0], p[1] + u * a[1] + v * b[1] + w * c[1], p[2] + u * a[2] + v * b[2] + w * c[2]), tol);
            crate::instance::graft_disjoint(&mut body, &part).unwrap();
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| crate::validate_pseudomanifold(&body, &ContactRecords::default(), tol)));
            let out = match r {
                Ok(Ok(_)) => "VALID".to_string(),
                Ok(Err(errs)) => { let mut v: Vec<String> = errs.iter().map(|x| { let s = format!("{x:?}"); let mut h = head(s.clone()); for key in ["MayOverlap","ThinInBand","Overlap","Rest","Crossing"] { if s.contains(key) { h.push('+'); h.push_str(key); } } h }).collect(); v.sort(); let mut c: Vec<(String, usize)> = Vec::new(); for x in v { if let Some(l) = c.last_mut() { if l.0 == x { l.1 += 1; continue; } } c.push((x, 1)); } format!("{c:?}") }
                Err(p) => format!("PANIC {}", p.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(160).collect::<String>()),
            };
            eprintln!("PROBE census eps={e0:e} mode={mode} k={k} -> {out}");
        }
    }
}

/// The row's cylinders, each sheet given the side its loop bounds
/// (`set_sheet_sense`), so each face holds its patch.
#[test]
#[ignore = "review probe"]
fn rp_cylinders_sided() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for (len, name) in [(0.5, "len1"), (5.0, "len10")] {
        for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 9.0, 10.0, 14.0, 15.0, 19.0, 20.0, 21.0, 30.0, 100.0] {
            let theta = k * band.zero();
            let mut a = Body::<f64>::new();
            let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-len, len), tol);
            crate::test_support_fixtures::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
            let mut b = Body::<f64>::new();
            let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-len, len), tol);
            crate::test_support_fixtures::set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol);
            let read = carrier_pair_relation(&a, fa, &b, fb, band);
            let rev = carrier_pair_relation(&b, fb, &a, fa, band);
            eprintln!("PROBE cylsided {name} eps={:e} k={k} door={} rev={}", band.zero(), door(&read), door(&rev));
        }
    }
}

#[test]
#[ignore = "review probe"]
fn rp_census_detail() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e0 = band.zero();
    for k in [0.0, 0.5, 0.9, 0.99] {
        let e = k * e0;
        let (p, a, b, c) = ([1.0, 1.2, 0.0], [1.5, 0.0, 0.0], [e, 1.8, 0.0], [0.0, 0.0, 1.0]);
        let mut body = prism_z::<f64>(&[(0.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0, 1.0), (1.0, 3.0), (0.0, 3.0)], 0.0, 1.0, tol).body;
        let part = mapped_cube::<f64>(move |u, v, w| Point3::new(p[0] + u * a[0] + v * b[0] + w * c[0], p[1] + u * a[1] + v * b[1] + w * c[1], p[2] + u * a[2] + v * b[2] + w * c[2]), tol);
        crate::instance::graft_disjoint(&mut body, &part).unwrap();
        for (f, _) in body.faces() {
            if let Some(d) = crate::face_normal::face_plane(&body, f) {
                let d: String = format!("{d:?}").chars().take(260).collect();
                eprintln!("PROBE detail k={k} face {f:?} {d}");
            }
        }
        match crate::validate_pseudomanifold(&body, &ContactRecords::default(), tol) {
            Ok(_) => eprintln!("PROBE detail k={k} VALID"),
            Err(errs) => for x in errs.iter() {
                let d: String = format!("{x:?}").chars().take(700).collect();
                eprintln!("PROBE detail k={k} FINDING {d}");
            },
        }
    }
}
