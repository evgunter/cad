# Rows and probes for the fix pass of PR 9767

Working rows, given as they ran on the frozen head. Rename them for what they
pin, drop the printing, and lift what the fix list asks for.

## The row's cylinders with each sheet given its side

```rust
/// The row's cylinders, each sheet given the side its loop bounds
/// (`set_sheet_sense`), so each face holds its patch.
#[test]
#[ignore = "given probe"]
fn given_cylinders_sided() {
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

```


### `crates/topo/tests/given_fpd.rs` (add `#[path = "given_fpd.rs"] mod given_fpd;` to `tests/all.rs`)

```rust
//! the face-pair door's reading of the row's own
//! smallest cases and of a few bodies written naturally, base and head.
//! One `RPROBE` line per pose. Run at each ε with
//! `CAD_TOLERANCE_EPS=<e> cargo test -p topo --test all -- --ignored given_fpd --nocapture`.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr, clippy::unwrap_used)]

use geom_core::{Band, Point3, Tol};
use topo::boolean::carrier_pair_relation;
use topo::construction::Construct;
use topo::test_support::{CylFrame, cyl_wall_sheet, face_facing, finished, mapped_cube};

fn door<T: std::fmt::Debug, E: std::fmt::Debug, U: std::fmt::Debug>(
    r: &Result<Result<T, E>, U>,
) -> String {
    match r {
        Ok(Ok(rel)) => format!("{rel:?}"),
        Ok(Err(e)) => {
            let s = format!("{e:?}");
            let head: String = s.chars().take(60).collect();
            head.replace(char::is_whitespace, "")
        }
        Err(u) => format!("unread:{u:?}"),
    }
}

/// Row's case 1: two unit cubes stacked, the upper turned by θ = kε about
/// the line through the shared face's centre along x.
#[test]
#[ignore = "review probe"]
fn given_fpd_cubes() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 14.0, 15.0, 19.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let (s, c) = theta.sin_cos();
        let lower = finished("lower", mapped_cube(|x, y, z| Point3::new(x, y, z), tol), tol);
        let upper = finished(
            "upper",
            mapped_cube(
                move |x, y, z| {
                    let (dy, dz) = (y - 0.5, z);
                    Point3::new(x, 0.5 + c * dy - s * dz, 1.0 + s * dy + c * dz)
                },
                tol,
            ),
            tol,
        );
        let read = carrier_pair_relation(
            &lower,
            face_facing(&lower, 1.0),
            &upper,
            face_facing(&upper, -1.0),
            band,
        );
        let union = match topo::union(&lower, &upper, tol) {
            Ok(_) => "built".to_string(),
            Err(e) => format!("{:?}", e.kind()),
        };
        eprintln!("RPROBE cubes eps={:e} k={k} door={} union={union}", band.zero(), door(&read));
    }
}

/// Row's case 2: two unit cylinder walls of length 1, the second's axis
/// tilted by θ = kε.
#[test]
#[ignore = "review probe"]
fn given_fpd_cylinders() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for k in [0.5, 1.0, 1.5, 2.0, 3.0, 5.0, 10.0, 20.0, 30.0] {
        let theta = k * band.zero();
        let mut a = topo::Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = topo::Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        let read = carrier_pair_relation(&a, fa, &b, fb, band);
        eprintln!("RPROBE cylinders eps={:e} k={k} door={}", band.zero(), door(&read));
    }
}

/// A box `[0,1] × [0,w] × [-1,0]` whose top is a strip `w` wide, and a
/// second box hinged on the strip's `y = 0` edge, turned by `phi` about
/// x, its bottom the same strip turned. Natural-body probes: a sliver
/// pair (both strips a few band-widths wide, long), a tiny pair, and a
/// tiny strip beside a large face.
fn hinged(w1: f64, w2: f64, len: f64, phi: f64, tol: Tol) -> (topo::AtRestBody<f64>, topo::AtRestBody<f64>) {
    let lower = finished(
        "lower",
        mapped_cube(move |x, y, z| Point3::new(len * x, w1 * y, z - 1.0), tol),
        tol,
    );
    let (s, c) = phi.sin_cos();
    let upper = finished(
        "upper",
        mapped_cube(
            move |x, y, z| {
                let (yy, zz) = (w2 * y, z);
                Point3::new(len * x, c * yy - s * zz, s * yy + c * zz)
            },
            tol,
        ),
        tol,
    );
    (lower, upper)
}

#[test]
#[ignore = "review probe"]
fn given_fpd_natural() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let e = band.zero();
    let cases: [(&str, f64, f64, f64, f64); 11] = [
        ("sliver11e_45deg_len1", 11.0 * e, 11.0 * e, 1.0, 0.785),
        ("sliver13e_45deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.785),
        ("sliver20e_45deg_len1", 20.0 * e, 20.0 * e, 1.0, 0.785),
        ("sliver40e_45deg_len1", 40.0 * e, 40.0 * e, 1.0, 0.785),
        ("sliver13e_20deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.349),
        ("sliver13e_90deg_len1", 13.0 * e, 13.0 * e, 1.0, 1.5708),
        ("tiny13e_45deg", 13.0 * e, 13.0 * e, 13.0 * e, 0.785),
        ("tiny13e_beside_large_45deg", 1.0, 13.0 * e, 1.0, 0.785),
        ("chamfer13e_beside_top_135deg", 1.0, 13.0 * e, 1.0, 2.356),
        ("sliver13e_1deg_len1", 13.0 * e, 13.0 * e, 1.0, 0.01745),
        ("sliver13e_160deg_len1", 13.0 * e, 13.0 * e, 1.0, 2.79),
    ];

    for (name, w1, w2, len, phi) in cases {
        let (lower, upper) = hinged(w1, w2, len, phi, tol);
        let read = carrier_pair_relation(
            &lower,
            face_facing(&lower, 1.0),
            &upper,
            face_facing_any(&upper, phi),
            band,
        );
        let union = match topo::union(&lower, &upper, tol) {
            Ok(_) => "built".to_string(),
            Err(e) => format!("{:?}", e.kind()),
        };
        eprintln!("RPROBE natural eps={e:e} case={name} door={} union={union}", door(&read));
    }
}

/// The upper box's bottom face: the plane face whose outward normal is
/// nearest `(0, sin φ, -cos φ)`.
fn face_facing_any(body: &topo::Body<f64>, phi: f64) -> topo::FaceKey {
    let want = geom_core::Vec3::new(0.0, phi.sin(), -phi.cos());
    let score = |f| match topo::face_normal::face_carrier_desc(body, f) {
        Some(geom_brep::CarrierDesc::Plane(geom_brep::PlaneDesc { normal, .. })) => normal.dot(want),
        _ => -2.0,
    };
    body.faces()
        .map(|(k, _)| k)
        .max_by(|&a, &b| score(a).partial_cmp(&score(b)).unwrap())
        .unwrap()
}
```

### In-crate rows (appended to `crates/topo/src/boolean/node_probe_rows.rs`, which holds `bicylinder`)

```rust
// Every point minted inside a face lies in it,
// checked by a membership test of the probe's own, not the placement door.

fn given_band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// Ray-casting point-in-polygon, the probe's own.
fn given_in_polygon(poly: &[(f64, f64)], x: f64, y: f64) -> bool {
    let mut inside = false;
    let n = poly.len();
    for i in 0..n {
        let (x1, y1) = poly[i];
        let (x2, y2) = poly[(i + 1) % n];
        if (y1 > y) != (y2 > y) && x < (x2 - x1) * (y - y1) / (y2 - y1) + x1 {
            inside = !inside;
        }
    }
    inside
}

fn given_plane_top(profile: &[(f64, f64)]) {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::prism::<f64>(profile, 1.0, tol).body;
    let body = crate::test_support::finished("prism", body, tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::face_inside(&body, top, given_band());
    eprintln!("RINSIDE profile={profile:?} minted={}", inside.len());
    for p in &inside {
        let q = p.point();
        assert!((q.z - 1.0).abs() < 1e-12, "{q:?}");
        assert!(given_in_polygon(profile, q.x, q.y), "minted outside the face: {q:?}");
    }
}

#[test]
fn given_inside_points_of_non_convex_plane_faces_lie_in_them() {
    // L: the window's middle (1, 1) is the reflex vertex.
    given_plane_top(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0), (1.0, 2.0), (0.0, 2.0)]);
    // U: the window's middle (1.5, 1.5) is in the notch, outside the face.
    given_plane_top(&[
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 3.0),
        (2.0, 3.0),
        (2.0, 1.0),
        (1.0, 1.0),
        (1.0, 3.0),
        (0.0, 3.0),
    ]);
    // A thin comb-like zigzag: steps across edges land across narrow gaps.
    given_plane_top(&[
        (0.0, 0.0),
        (4.0, 0.0),
        (4.0, 2.0),
        (3.0, 2.0),
        (3.0, 0.05),
        (2.95, 0.05),
        (2.95, 2.0),
        (0.0, 2.0),
    ]);
}

#[test]
fn given_inside_points_of_a_holed_top_avoid_the_hole() {
    let tol = Tol::witness();
    let body = crate::test_support_fixtures::holed_block::<f64>(3.0, &[1.5], tol);
    let top = crate::test_support_fixtures::face_facing(&body, 1.0);
    let inside = crate::face_reach::face_inside(&body, top, given_band());
    eprintln!("RINSIDE holed_top minted={}", inside.len());
    for p in &inside {
        let q = p.point();
        assert!((q.z - 2.0).abs() < 1e-12, "{q:?}");
        assert!((0.0..=3.0).contains(&q.x) && (0.0..=2.0).contains(&q.y), "{q:?}");
        assert!(
            !((1.0..=2.0).contains(&q.x) && (0.5..=1.5).contains(&q.y)),
            "minted in the hole: {q:?}"
        );
    }
}

#[test]
fn given_inside_points_of_the_lunes_lie_inside_the_other_cylinder() {
    let tol = Tol::witness();
    let done = crate::test_support::finished("the bicylinder", bicylinder(true), tol);
    for (f, _) in done.faces() {
        let inside = crate::face_reach::face_inside(&done, f, given_band());
        eprintln!("RINSIDE lune {f:?} minted={}", inside.len());
        for p in &inside {
            let q = p.point();
            // The bicylinder is A ∩ B, A about z and B about y: a point of
            // it lies within both.
            let (ra, rb) = (q.x.hypot(q.y), q.x.hypot(q.z));
            assert!(ra <= 1.0 + 1e-9 && rb <= 1.0 + 1e-9, "{q:?}: {ra} {rb}");
            assert!((ra - 1.0).abs() < 1e-9 || (rb - 1.0).abs() < 1e-9, "on a wall: {q:?}");
        }
    }
}

#[test]
fn given_inside_points_of_a_wall_across_the_seam_lie_in_it() {
    let tol = Tol::witness();
    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0)] {
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (u0, u1),
            (-0.5, 0.5),
            tol,
        );
        let inside = crate::face_reach::face_inside(&a, fa, given_band());
        eprintln!("RINSIDE wall u=({u0},{u1}) minted={}", inside.len());
        for p in &inside {
            let q = p.point();
            let mut u = q.y.atan2(q.x);
            if u < u0 - 1e-12 {
                u += core::f64::consts::TAU;
            }
            assert!((q.x.hypot(q.y) - 1.0).abs() < 1e-9, "{q:?}");
            assert!((-0.5..=0.5).contains(&q.z), "{q:?}");
            assert!(u >= u0 - 1e-12 && u <= u1 + 1e-12, "minted off the wall: {q:?} at u {u}");
        }
    }
}

#[test]
fn given_debug_seam_wall() {
    let tol = Tol::witness();
    let band = given_band();
    for (u0, u1) in [(-0.3, 0.3), (0.2, 6.0), (-3.0, 3.0), (0.2, 0.8)] {
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a,
            crate::test_support_fixtures::CylFrame::canonical(1.0),
            (u0, u1),
            (-0.5, 0.5),
            tol,
        );
        let w = crate::face_reach::face_witnesses(&a, fa).unwrap();
        let az: Vec<_> = w.iter().map(|p| (p.y.atan2(p.x), p.z)).collect();
        eprintln!("RDBG u=({u0},{u1}) sense={:?} vertices(az,z)={az:?}", a.get_face(fa).unwrap().sense);
        for p in crate::face_reach::face_inside(&a, fa, band) {
            let q = p.point();
            eprintln!("RDBG   minted az={} z={} how={:?}", q.y.atan2(q.x), q.z, p.how());
        }
        for az in [0.0f64, 0.25, -0.25, 0.5, -0.5, 1.0, 3.0, -3.0] {
            let q = geom_core::Point3::new(az.cos(), az.sin(), 0.0);
            let got = crate::contain::inside_point(&a, fa, q, band).is_some();
            let placed = crate::contain::placement_unheld(&a, fa, q, band).map(|r| format!("{:?}", r.0));
            eprintln!("RDBG   probe az={az} minted={got} placement={placed:?}");
        }
    }
}

/// The row's own cylinder case (two half-turn walls of length 1, the
/// second's axis tilted by kε about y): where the door answers Two, is
/// its point a point of either wall (|u| ≤ π/2, |z| ≤ 0.5)?
#[test]
fn given_cylinder_two_stands_on_a_point_of_a_face() {
    let tol = Tol::witness();
    let band = given_band();
    let half = core::f64::consts::FRAC_PI_2;
    let mut bad = Vec::new();
    for k in [5.0, 6.0, 8.0, 10.0, 12.0, 15.0, 20.0] {
        let theta = k * band.zero();
        let mut a = crate::Body::<f64>::new();
        let fa = crate::test_support_fixtures::cyl_wall_sheet(
            &mut a, crate::test_support_fixtures::CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = crate::Body::<f64>::new();
        let fb = crate::test_support_fixtures::cyl_wall_sheet(
            &mut b, crate::test_support_fixtures::CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        let sense = a.get_face(fa).unwrap().sense;
        b.set_face_sense(fb, !sense).unwrap();
        // The exact largest stand-off of a point of either wall from the
        // other's carrier: θ·|z|·cos u ≤ 0.5·θ.
        let truth = 0.5 * theta;
        let read = crate::boolean::carrier_pair_decided(&a, fa, &b, fb, band);
        match &read {
            Ok(Ok(crate::boolean::PairVerdict::Two(two))) => {
                let q = two.point().point();
                let on_wall = q.z.abs() <= 0.5 + 1e-9 && q.x >= -1e-9;
                eprintln!(
                    "RCYL k={k} Two at {q:?} floor/eps={:.3} on_a_wall={on_wall} truth/eps={:.3} K={}",
                    two.floor() / band.zero(),
                    truth / band.zero(),
                    band.escalate() / band.zero()
                );
                if !on_wall {
                    bad.push((k, q));
                }
            }
            other => eprintln!("RCYL k={k} {}", format!("{other:?}").chars().take(80).collect::<String>()),
        }
    }
    assert!(bad.is_empty(), "Two proved at a point of neither wall: {bad:?}");
}

#[test]
fn given_sheet_validity_and_drum_inside() {
    let tol = Tol::witness();
    let band = given_band();
    let half = core::f64::consts::FRAC_PI_2;
    let mut a = crate::Body::<f64>::new();
    let fa = crate::test_support_fixtures::cyl_wall_sheet(
        &mut a, crate::test_support_fixtures::CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
    let faces: Vec<_> = a.faces().map(|(k, f)| (k, f.surface, f.sense)).collect();
    eprintln!("RSHEET wall={fa:?} faces={faces:?}");
    let at_rest = crate::finish(crate::Built::of(a.clone()), tol).map(|_| "finished");
    eprintln!("RSHEET finish={:?}", at_rest.map_err(|e| format!("{e:?}").chars().take(300).collect::<String>()));
    let errs = crate::validate::validate(&a);
    eprintln!("RSHEET validate={}", format!("{errs:?}").chars().take(400).collect::<String>());
    // The wall's region as the door reads it.
    let region = crate::face_reach::face_region(&a, fa, band).unwrap();
    let aabb = region.region().unwrap().held().aabb(0.0);
    eprintln!("RSHEET wall cover aabb={aabb:?}");
    for (k, _) in a.faces() {
        let pts: Vec<_> = crate::face_reach::face_inside(&a, k, band).iter().map(|p| p.point()).collect();
        eprintln!("RSHEET face {k:?} inside={pts:?}");
    }
    let drum = crate::test_support_fixtures::seamed_drum::<f64>(1.0, 2.0, tol);
    for (k, _) in drum.faces() {
        let pts: Vec<_> = crate::face_reach::face_inside(&drum, k, band).iter().map(|p| p.point()).collect();
        eprintln!("RSHEET drum face {k:?} inside={pts:?}");
    }
}
```

### A claim-level row for the tilt's width (`crates/geom-brep/src/claim/rows.rs`): green on head, red where the width is dropped

```rust
/// **a tilt's width widens its datum.** A
/// meridian circle of a torus (major 2, minor ½), the tube's circle in
/// the plane `y = 0`, against the same torus moved `20·ε` along its
/// axis: the circle's top and bottom stand `20·ε` off the moved tube, so
/// no claim that every point is Zero holds. The circle's own cover (a
/// disc) straddles zero, so only the tilt's range decides: red where it
/// drops its width (`datum ± rate·far`, here `[0, 0]`).
#[test]
fn given_a_torus_moved_past_the_band_proves_no_all_zero() {
    let eps = band().zero();
    let z = Vec3::new(0.0, 0.0, 1.0);
    let torus = |o: Point3<f64>| Surface::Torus {
        frame: frame(o, z),
        ring: geom::RingTorus::fixture(2.0, 0.5, Tol::witness()),
    };
    let (_, meridian) = circle(p(2.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), 0.5);
    let got = between(&meridian, &torus(Point3::origin()), &torus(p(0.0, 0.0, 20.0 * eps)));
    eprintln!("RCLAIM torus meridian moved 20eps: {}", format!("{got:?}").chars().take(60).collect::<String>());
    assert!(!matches!(got, Ok(All::Zero(_))), "the circle's top stands 20ε off: {got:?}");
}
```

