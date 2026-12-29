//! Bodies of the review's own: struts cut by hand at and beside their folds.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom_brep::{ChangeKind, EdgeEnd};
use geom_core::{Band, Point2, Tol};
use sweep::Section;
use sweep::test_support::{loft_body_unparted, stacked_at};
use topo::construction::Construct;
use topo::{EdgeKey, ValidationError as V};

fn rng(seed: &mut u64) -> f64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed >> 11) as f64 / (1_u64 << 53) as f64
}
fn poly(at: &[(f64, f64)]) -> Section {
    vec![profile::test_support::bulge_loop(
        at.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect(),
    )]
}
fn circle(n: usize, r: f64, phase: f64) -> Section {
    let step = core::f64::consts::TAU / n as f64;
    vec![profile::test_support::bulge_loop(
        (0..n)
            .map(|k| {
                let a = phase.to_radians() + step * k as f64;
                (Point2::new(r * a.cos(), r * a.sin()), (step / 4.0).tan())
            })
            .collect(),
    )]
}
fn said(errors: &[V]) -> String {
    let mut out: Vec<String> = errors
        .iter()
        .map(|e| match e {
            V::TurnFolds { kind, .. } => format!("TurnFolds-{kind:?}"),
            V::EdgeTurnFolds { kind, .. } => format!("EdgeTurnFolds-{kind:?}"),
            V::TurnUndecidedAtRest { .. } => "TurnUndecided".into(),
            other => format!("{other:?}")
                .split([' ', '('])
                .next()
                .unwrap()
                .into(),
        })
        .collect();
    out.sort();
    out.dedup();
    if out.is_empty() {
        "PASSED".into()
    } else {
        out.join("+")
    }
}

/// Every strut of a loft cut at once `off` (metres) from each change that
/// was read on it whole, and what tier 3 says of the body, with every other
/// strut's edge left as it is.
fn table(what: &str, sections: &[Section], zs: &[f64], degree: usize, offs: &[f64], _one: bool) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let built = match loft_body_unparted::<f64>(sections, &stacked_at(zs), degree, tol) {
        Ok(b) => b,
        Err(e) => {
            println!("ZZ {what}: no build {e}");
            return;
        }
    };
    let struts: Vec<EdgeKey> = built
        .seam_edges
        .iter()
        .flatten()
        .flatten()
        .filter_map(|s| s.own().map(|r| r.first()))
        .collect();
    let mut found = Vec::new();
    for &strut in &struts {
        let walk = topo::edge_wedge_walk(&built.body, strut, band).unwrap();
        let reach = topo::edge_wedge_reach(&built.body, strut, band).unwrap();
        match walk.changes(reach.bounds(), band) {
            None => {}
            Some(Err(e)) => {
                println!("ZZ {what}: undecided on the whole edge {:?}", e.rung());
                return;
            }
            Some(Ok(c)) => found.push((strut, c)),
        }
    }
    let kinds: Vec<Vec<ChangeKind>> = found
        .iter()
        .map(|(_, c)| c.iter().map(|c| c.kind).collect())
        .collect();
    println!("ZZ {what}: {kinds:?}");
    if kinds.iter().all(Vec::is_empty) {
        return;
    }
    for &off in offs {
        let mut body = built.body.clone();
        let mut row = String::new();
        let mut failed = false;
        for (strut, changes) in &found {
            let mut last = *strut;
            for change in changes {
                let (t0, t1, long) = {
                    let view = built.body.edge(*strut).unwrap();
                    let curve = view.certified().unwrap();
                    let (t0, t1) = curve.params();
                    (
                        t0,
                        t1,
                        (curve.carrier().eval(t1) - curve.carrier().eval(t0)).norm(),
                    )
                };
                let t = change.t + (t1 - t0) * off / long;
                if t <= t0 || t >= t1 {
                    failed = true;
                    continue;
                }
                match body.split_edge(last, t, tol) {
                    Err(e) => {
                        failed = true;
                        row += &format!(
                            " nosplit {}",
                            format!("{e:?}").split([' ', '(']).next().unwrap()
                        );
                    }
                    Ok(made) => {
                        if off == 0.0 {
                            for (edge, end) in
                                [(last, EdgeEnd::Finish), (made.new_edge, EdgeEnd::Start)]
                            {
                                let walk = topo::edge_wedge_walk(&body, edge, band).unwrap();
                                let reach = topo::edge_wedge_reach(&body, edge, band).unwrap();
                                let class = match topo::edge_wedge(&body, edge, band) {
                                    Some(geom_brep::WedgeVerdict::InBand(e)) => {
                                        format!("InBand-{:?}", e.rung())
                                    }
                                    v => format!("{v:?}")
                                        .split([' ', '{'])
                                        .next()
                                        .unwrap()
                                        .to_owned(),
                                };
                                row += &format!(
                                    " <{class} {:?} {:?}>",
                                    walk.turn_beside(end, reach.bounds(), band),
                                    walk.stands_at(end, reach.bounds(), band)
                                        .map(|r| r.map_err(|e| e.rung()))
                                );
                            }
                        }
                        last = made.new_edge;
                    }
                }
            }
        }
        let all = topo::validate_geometric(&body, tol)
            .err()
            .unwrap_or_default();
        println!(
            "ZZ    {off:e}{} {} {row}",
            if failed { " (not all cut)" } else { "" },
            said(&all)
        );
    }
}

fn eps() -> f64 {
    Band::linear(Tol::witness()).unwrap().zero()
}

#[test]
fn zz_rectangles_and_circles() {
    let e = eps();
    let offs = [
        0.0,
        2.0 * e,
        -2.0 * e,
        1e2 * e,
        -1e2 * e,
        1e-4,
        -1e-4,
        1e-2,
        -1e-2,
        0.3,
        -0.3,
    ];
    let rect = poly(&[(-17.0, -9.0), (17.0, -9.0), (17.0, 9.0), (-17.0, 9.0)]);
    for phase in [10.0, 30.0, 70.0, -60.0] {
        let c = circle(4, 5.0, phase);
        table(
            &format!("rect under circle {phase}"),
            &[rect.clone(), c.clone()],
            &[0.0, 7.0],
            1,
            &offs,
            true,
        );
        table(
            &format!("circle {phase} under rect"),
            &[c, rect.clone()],
            &[0.0, 7.0],
            1,
            &offs,
            true,
        );
    }
}

/// The end beside a small section is where an arm is short, so where an
/// edge most easily has no class.
#[test]
fn zz_small_circles() {
    let e = eps();
    let rect = poly(&[(-17.0, -9.0), (17.0, -9.0), (17.0, 9.0), (-17.0, 9.0)]);
    for r in [1.0, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7] {
        if r < 100.0 * e {
            continue;
        }
        for phase in [30.0, 80.0] {
            let c = circle(4, r, phase);
            table(
                &format!("rect under circle r {r:e} {phase}"),
                &[rect.clone(), c.clone()],
                &[0.0, 7.0],
                1,
                &[0.0, 1e2 * e, -1e2 * e],
                true,
            );
            table(
                &format!("circle r {r:e} {phase} under rect"),
                &[c, rect.clone()],
                &[0.0, 7.0],
                1,
                &[0.0, 1e2 * e, -1e2 * e],
                true,
            );
        }
    }
}

#[test]
fn zz_three_sections() {
    let e = eps();
    let offs = [0.0, 1e2 * e, -1e2 * e, 1e-2, -1e-2];
    let rect = |s: f64| {
        poly(&[
            (-17.0 * s, -9.0 * s),
            (17.0 * s, -9.0 * s),
            (17.0 * s, 9.0 * s),
            (-17.0 * s, 9.0 * s),
        ])
    };
    for degree in [1, 2] {
        for phase in [20.0, 45.0, -30.0] {
            table(
                &format!("three, degree {degree}, {phase}"),
                &[rect(1.0), circle(4, 5.0, phase), rect(0.6)],
                &[0.0, 6.0, 13.0],
                degree,
                &offs,
                false,
            );
        }
    }
}

/// Random polygons: ruled walls between lines.
#[test]
fn zz_stars() {
    let e = eps();
    let mut seed = 0xD1B5_4A32_D192_ED03_u64;
    for case in 0..30 {
        let n = 3 + case % 4;
        let mut star = |spin: f64| {
            let step = core::f64::consts::TAU / n as f64;
            let at: Vec<(f64, f64)> = (0..n)
                .map(|k| {
                    let a = spin + step * (k as f64 + 0.6 * rng(&mut seed) - 0.3);
                    let r = 0.3 + 0.7 * rng(&mut seed);
                    (10.0 * r * a.cos(), 10.0 * r * a.sin())
                })
                .collect();
            poly(&at)
        };
        let (a, b) = (star(0.0), star(0.3 + 0.045 * case as f64));
        table(
            &format!("star {case}"),
            &[a, b],
            &[0.0, 7.0],
            1,
            &[0.0, 1e2 * e, -1e2 * e],
            false,
        );
    }
}
