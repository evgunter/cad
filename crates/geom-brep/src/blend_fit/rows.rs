//! Rows of the blend's fit and certificate, on bands built from two
//! supports.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;
use std::time::Instant;

use geom::{BlendDescription, BlendForm, BlendSupport, NormalSide, Surface};
use geom_core::{Point3, Tol, Vec3};

use super::spine::{Band, Guide};
use super::{SpineStretch, StretchEnd, fit_to};

const X: Vec3<f64> = Vec3 {
    x: 1.0,
    y: 0.0,
    z: 0.0,
};
const Z: Vec3<f64> = Vec3 {
    x: 0.0,
    y: 0.0,
    z: 1.0,
};

fn cylinder(axis: Vec3<f64>, u_ref: Vec3<f64>, radius: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, u_ref),
        radius: geom::Radius::fixture(radius, Tol::witness()),
    }
}

/// Two cylinders about `z` and `x`, blended all round where they cross
/// on the side `x > 0`.
fn crossing(
    form: BlendForm,
    (big, small): (f64, f64),
    sides: [NormalSide; 2],
    length: f64,
) -> (BlendDescription<f64>, SpineStretch<f64>) {
    let sign = |s: NormalSide| if s == NormalSide::Along { 1.0 } else { -1.0 };
    let at = |k: usize| match form {
        BlendForm::Ball => sign(sides[k]) * length,
        BlendForm::Chamfer => 0.0,
    };
    let start = Point3::new(big + at(0), 0.0, small + at(1));
    let description = BlendDescription {
        form,
        supports: [
            BlendSupport {
                surface: cylinder(Z, X, big),
                side: sides[0],
            },
            BlendSupport {
                surface: cylinder(X, Z, small),
                side: sides[1],
            },
        ],
        length,
        witness: start,
    };
    let stretch = SpineStretch {
        start,
        along: Vec3::new(0.0, 1.0, 0.0),
        end: StretchEnd::Closes,
    };
    (description, stretch)
}

#[test]
fn costs() {
    use NormalSide::{Against, Along};
    for (name, (d, s)) in [
        (
            "tee ball",
            crossing(BlendForm::Ball, (0.010, 0.006), [Along, Along], 0.001),
        ),
        (
            "hole ball",
            crossing(BlendForm::Ball, (0.010, 0.003), [Against, Along], 0.0005),
        ),
        (
            "hole chamfer",
            crossing(BlendForm::Chamfer, (0.010, 0.003), [Against, Along], 0.0005),
        ),
        (
            "tee chamfer",
            crossing(BlendForm::Chamfer, (0.010, 0.006), [Along, Along], 0.001),
        ),
    ] {
        let band = Band::of(&d).unwrap();
        let guide = Guide::follow(&band, &s).unwrap();
        for n in [16usize, 32, 64, 128] {
            let params: Vec<f64> = (0..=n).map(|k| k as f64 / n as f64).collect();
            let fit = guide.fit(&band, &params).unwrap();
            let r = super::certificate::measure(&band, &fit).unwrap();
            eprintln!("{name} n={n} {:?} {:?}", r.unproved, r.certificate);
        }
        for eps in [1e-6, 1e-9, 1e-12] {
            let t = Instant::now();
            let fit = fit_to(&d, &s, eps);
            eprintln!(
                "{name} eps={eps:e} {:?} {:?}",
                t.elapsed(),
                fit.map(|f| f.knots_u_f64_interim().control_count())
            );
        }
    }
    let _ = Arc::new(0);
}
