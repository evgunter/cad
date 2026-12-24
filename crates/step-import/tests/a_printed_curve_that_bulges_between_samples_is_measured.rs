//! **A printed curve is certified on its built carrier over the whole
//! trim, and the ledger's move is a bound on it** (`[import]`, D7 step 2;
//! `crates/step-import/src/stand_off.rs`). The rim here is a tilted plane's
//! ellipse on a cylinder, printed as a cubic spline that runs off the
//! cylinder by a bulge which vanishes at the edge's ends, quarters and
//! middle, as an interpolated rim does at its own interpolation points:
//! no reading at those stations sees it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::Tol;
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};

/// The rim's spline spans: its own error on the ellipse is under 1e-7 m,
/// so a bulge stands clear of it.
const SPANS: u32 = 64;

/// The point of the rim `angle` round the unit cylinder, `bulge` off it in
/// the tilted plane, whose height falls by `tan 0.3` along `x`.
fn rim(angle: f64, bulge: f64) -> [f64; 3] {
    let (x, y) = ((1.0 + bulge) * angle.cos(), (1.0 + bulge) * angle.sin());
    [x, y, 1.25 - 0.3_f64.tan() * x]
}

/// The cut cylinder fixture with edge `#41`'s ellipse, the half of the
/// rim from `x = −1` through `y = −1` to `x = 1`, printed as a cubic spline
/// that bulges off the cylinder by up to `off`.
fn bulging_rim(off: f64) -> String {
    let src = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../step-export/tests/fixtures/cut_cylinder.step"
    ))
    .expect("the cut cylinder fixture reads");
    let at = |f: f64| rim(PI * (1.0 + f), off * (4.0 * PI * f).sin().powi(2));
    let h = 1.0 / f64::from(SPANS);
    let arm = |f: f64, sign: f64| {
        let (p, a, b) = (at(f), at(f + 1e-5), at(f - 1e-5));
        core::array::from_fn(|k| p[k] + sign * (a[k] - b[k]) / 2e-5 * h / 3.0)
    };
    // C¹ on double knots: each station's two arms, and the two ends.
    let mut control: Vec<[f64; 3]> = vec![[-1.0, 0.0, 1.559_336_249_609_623_2]];
    let mut knots = Vec::new();
    for k in 0..=SPANS {
        let f = h * f64::from(k);
        if k > 0 {
            control.push(arm(f, -1.0));
        }
        if k < SPANS {
            control.push(arm(f, 1.0));
        }
        knots.push(format!("{f:?}"));
    }
    control.push([1.0, 0.0, 0.940_663_750_390_376_8]);
    let ids: Vec<String> = (0..control.len())
        .map(|k| format!("#{}", 1000 + k))
        .collect();
    let points: String = control
        .iter()
        .zip(&ids)
        .map(|([x, y, z], id)| format!("{id} = CARTESIAN_POINT('', ({x:?}, {y:?}, {z:?}));\n"))
        .collect();
    let mults: Vec<&str> = (0..=SPANS)
        .map(|k| if k == 0 || k == SPANS { "4" } else { "2" })
        .collect();
    let ellipse = "#40 = ELLIPSE('', #39, 1.0467516015380856, 1.0);\n";
    assert!(src.contains(ellipse), "edge #41's ellipse is #40");
    src.replace(
        ellipse,
        &format!(
            "{points}#40 = B_SPLINE_CURVE_WITH_KNOTS('', 3, ({}), .UNSPECIFIED., .F., .F., ({}), \
             ({}), .UNSPECIFIED.);\n",
            ids.join(", "),
            mults.join(", "),
            knots.join(", ")
        ),
    )
}

fn import(off: f64, eps_in: f64) -> Result<StepImport, step_import::StepImportError> {
    let options = ImportOptions {
        eps_in: Some(eps_in),
        ..ImportOptions::default()
    };
    import_step(&bulging_rim(off), &options, Tol::witness())
}

/// Edge `#41`'s `CarrierBuilt` move.
fn moved(off: f64, eps_in: f64) -> f64 {
    let Ok(StepImport::Solid { normalizations, .. }) = import(off, eps_in) else {
        panic!("a rim {off:e} m off its cylinder imports at {eps_in:e} m");
    };
    let moves: Vec<f64> = normalizations
        .iter()
        .filter(|n| n.face == 41)
        .filter_map(|n| match n.kind {
            NormalizationKind::CarrierBuilt { moved_by } => Some(moved_by),
            _ => None,
        })
        .collect();
    let [moved] = moves.as_slice() else {
        panic!("the ledger reports edge #41's built carrier once: {moves:?}");
    };
    *moved
}

/// Past the file's uncertainty the bulge refuses the file at the edge.
/// Red on a reading of the ends, the quarters and the middle, which are on
/// the ellipse.
#[test]
fn a_bulge_past_the_files_uncertainty_refuses() {
    let Err(err) = import(4e-5, 2e-6) else {
        panic!("a rim 4e-5 m off its cylinder is no description within 2e-6 m");
    };
    let message = err.to_string();
    assert!(
        message.contains("#41") && message.contains("(step_import::Reading::EdgeOnDescription)"),
        "refused at the edge's description: {message}"
    );
}

/// Within the file's uncertainty the rim imports on its ellipse, and the
/// ledger's move is a bound on the bulge, near it.
#[test]
fn a_bulge_within_the_files_uncertainty_is_reported() {
    let (off, eps_in) = (4e-5, 1e-4);
    let moved = moved(off, eps_in);
    // The bulge runs along the cylinder's normal, aslant to the ellipse's
    // by no more than the plane's tilt of 0.3.
    assert!(
        moved >= off * 0.3_f64.cos() && moved <= off + eps_in / 32.0,
        "the move bounds the bulge: {moved:e} for {off:e}"
    );
}

/// A rim with no bulge moves by its own spline's error and the reading's
/// resolution, not by the file's uncertainty.
#[test]
fn a_rim_on_its_cylinder_reports_no_bulge() {
    let eps_in = 1e-5;
    let moved = moved(0.0, eps_in);
    assert!(moved <= eps_in / 16.0, "nothing to report: {moved:e}");
}
