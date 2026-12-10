//! Review probes for PR 8924 (the band-edge certificate). Not for merging.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use topo::test_support::prism_z;
use topo::{Body, FaceKey, MergeCoplanarError};

fn tol() -> Tol {
    Tol::witness()
}

fn wall(y: &[f64]) -> (Body<f64>, Vec<FaceKey>) {
    let eps = tol().eps();
    let n = y.len() - 1;
    let mut profile: Vec<(f64, f64)> = y
        .iter()
        .enumerate()
        .map(|(i, &y)| (i as f64, y * eps))
        .collect();
    profile.push((n as f64, 1.0));
    profile.push((0.0, 1.0));
    let prism = prism_z::<f64>(&profile, 0.0, 1.0, tol());
    let mut strips = prism.side_faces;
    strips.truncate(n);
    (prism.body, strips)
}

fn outcome(y: &[f64]) -> String {
    let (mut body, _) = wall(y);
    match body.merge_coplanar_faces(tol()) {
        Ok(_) => match topo::validate_geometric(&body, tol()) {
            Ok(_) => "merged".to_owned(),
            Err(e) => format!("merged-tier3-red: {e:?}"),
        },
        Err(MergeCoplanarError::ClassUnheld { refusal }) => format!(
            "ClassUnheld {:?}",
            core::mem::discriminant(&refusal.reading)
        )
        .replace("Discriminant", ""),
        Err(e @ MergeCoplanarError::OneRecordUncertified { .. }) => {
            format!("OneRecordUncertified: {e:?}")
        }
        Err(e) => format!(
            "other: {}",
            format!("{e:?}").chars().take(160).collect::<String>()
        ),
    }
}

/// Probe A: the knife edge on an edge between two MOVED faces. That edge
/// is restated `Chart{kept}` at rest (`attach.rs` collapsed), so the gate
/// certifies it by the chart arm's `pcurve_map_residual`
/// (`|C(t) - S(P(t))|`), which the class reading does not take. A tilted
/// kept record (the first strip's, slope `s` ε per unit) puts rounding
/// in `S(P(t))`; the interior vertex at x = 3 stands `d` ε off it.
#[test]
fn probe_a_collapsed_edge_at_the_band_edge() {
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut defects = Vec::new();
    for &s in &[0.0, 0.5, 0.3, 0.7, 0.123, 1.9, 7.3] {
        for k in 0..60 {
            let d = 1.0 - 2e-7 * f64::from(k) + 1e-8;
            let shape = [0.0, 0.0, -0.25, -0.75, -1.0, -0.75, -0.25, 0.0, 0.0];
            let y: Vec<f64> = shape
                .iter()
                .enumerate()
                .map(|(i, &o)| s * i as f64 + d * o)
                .collect();
            let o = outcome(&y);
            let key = o.split(':').next().unwrap().to_owned();
            *tally.entry(key).or_default() += 1;
            if o.starts_with("OneRecordUncertified") || o.starts_with("merged-tier3") {
                defects.push(format!("s={s} d={d:.12}: {o}"));
            }
        }
    }
    eprintln!("probe A tally: {tally:#?}");
    for d in defects.iter().take(10) {
        eprintln!("{d}");
    }
    assert!(
        defects.is_empty(),
        "{} kernel-defect outcomes",
        defects.len()
    );
}

/// Probe A2: the same with the knife edge on the far vertex but the edge
/// x=4 collapsed (two interior moved strips at the band edge).
#[test]
fn probe_a2_interior_crest_at_the_band_edge() {
    let mut tally: std::collections::BTreeMap<String, usize> = Default::default();
    let mut defects = Vec::new();
    for &s in &[0.5, 0.3, 0.123, 3.7] {
        for k in 0..60 {
            let d = 1.0 - 2e-7 * f64::from(k) + 1e-8;
            // vertices 3 and 4 both at d off: a level strip at the band edge.
            let shape = [0.0, 0.0, -0.25, -0.75, -1.0, -1.0, -0.75, -0.25, 0.0, 0.0];
            let y: Vec<f64> = shape
                .iter()
                .enumerate()
                .map(|(i, &o)| s * i as f64 + d * o)
                .collect();
            let o = outcome(&y);
            let key = o.split(':').next().unwrap().to_owned();
            *tally.entry(key).or_default() += 1;
            if o.starts_with("OneRecordUncertified") || o.starts_with("merged-tier3") {
                defects.push(format!("s={s} d={d:.12}: {o}"));
            }
        }
    }
    eprintln!("probe A2 tally: {tally:#?}");
    for d in defects.iter().take(10) {
        eprintln!("{d}");
    }
    assert!(
        defects.is_empty(),
        "{} kernel-defect outcomes",
        defects.len()
    );
}

/// Claim 3: the half-dome grid, re-run (t = 2..8 x delta), at the run's ε.
#[test]
fn probe_half_dome_grid() {
    let mut bad = Vec::new();
    for t in 2..=8usize {
        for &delta in &[0.05, 0.1, 0.2, 0.25, 0.5] {
            let mut y = vec![0.0, 0.0];
            for k in 1..=t {
                let last = *y.last().unwrap();
                y.push(last - delta * k as f64);
            }
            let o = outcome(&y);
            eprintln!(
                "half_dome({t}, {delta}) eps={}: {}",
                tol().eps(),
                o.chars().take(200).collect::<String>()
            );
            if o.starts_with("OneRecordUncertified") || o.starts_with("merged-tier3") {
                bad.push((t, delta));
            }
        }
    }
    assert!(bad.is_empty(), "{bad:?}");
}
