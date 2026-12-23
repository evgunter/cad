//! PROBE (not product code; copied into a scratch checkout's
//! `crates/topo/tests/` with `mod fpd_probe;` added to `tests/all.rs`):
//! the face-pair door's reading, base or head, of the classes the spec
//! names as newly refusing, swept in θ = k·ε at the run's ε. Prints one
//! `PROBE` line per pose. Run:
//! `CAD_TOLERANCE_EPS=<e> cargo nextest run -p topo --test all --run-ignored only -E 'test(/fpd_probe/)' --no-capture`

#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr)]

use geom_core::{Band, Point3, Tol};
use topo::construction::Construct;
use topo::boolean::carrier_pair_relation;
use topo::test_support::{CylFrame, cyl_wall_sheet, face_facing, finished, mapped_cube};

const KS: [f64; 16] = [
    0.5, 1.0, 1.5, 2.0, 2.5, 3.0, 5.0, 10.0, 13.0, 14.0, 15.0, 17.0, 19.0, 20.0, 21.0, 30.0,
];

fn door<T: std::fmt::Debug, E: std::fmt::Debug, U: std::fmt::Debug>(r: &Result<Result<T, E>, U>) -> String {
    match r {
        Ok(Ok(rel)) => format!("{rel:?}"),
        Ok(Err(e)) => {
            let s = format!("{e:?}");
            s.split_whitespace().next().unwrap_or("?").to_string()
        }
        Err(u) => format!("unread:{u:?}"),
    }
}

/// Two unit cubes stacked, the upper turned by θ about the line through
/// the shared face's centre along x.
#[test]
#[ignore = "a probe: run with --run-ignored only"]
fn fpd_probe_stacked_cubes_turned() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    for k in KS {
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
        eprintln!(
            "PROBE cubes eps={:e} k={k} door={} union={union}",
            band.zero(),
            door(&read)
        );
    }
}

/// Two unit-radius cylinder walls of length 1, a half turn wide, the
/// second's axis tilted by θ about y through the walls' middle.
#[test]
#[ignore = "a probe: run with --run-ignored only"]
fn fpd_probe_coaxial_tilted_cylinders() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let half = core::f64::consts::FRAC_PI_2;
    for k in KS {
        let theta = k * band.zero();
        let mut a = topo::Body::<f64>::new();
        let fa = cyl_wall_sheet(&mut a, CylFrame::canonical(1.0), (-half, half), (-0.5, 0.5), tol);
        let mut b = topo::Body::<f64>::new();
        let fb = cyl_wall_sheet(&mut b, CylFrame::tilted(1.0, theta), (-half, half), (-0.5, 0.5), tol);
        // Each sheet sided by its loop, so each face holds its own patch.
        topo::test_support::set_sheet_sense(&mut a, fa, geom_brep::FaceSense::ALONG, tol);
        topo::test_support::set_sheet_sense(&mut b, fb, !geom_brep::FaceSense::ALONG, tol);
        let read = carrier_pair_relation(&a, fa, &b, fb, band);
        eprintln!(
            "PROBE cylinders eps={:e} k={k} door={}",
            band.zero(),
            door(&read)
        );
    }
}

/// The carrier clone a face claim takes: the size of one surface.
#[test]
#[ignore = "probe"]
fn fpd_probe_surface_size() {
    eprintln!(
        "PROBE size surface_f64={} surface_interval={}",
        core::mem::size_of::<geom::Surface<f64>>(),
        core::mem::size_of::<geom::Surface<geom_core::Interval>>()
    );
}
