//! Review B probes for node-corner (PR 8052): `clearance::embedded` on
//! node bodies the PR did not ask, and on grafted pairs that cross near a
//! node, which must never read `Embedded`.

use crate::common::germ_pair::{cyl, spin};
use geom_core::{Affine3, Point3, Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult};

const H: f64 = 4.0;
const PHI: f64 = 0.4;

fn pair(theta: f64, r: f64) -> (Body<f64>, Body<f64>) {
    let a = spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), PHI);
    let b = spin(
        &spin(&cyl(r, H), Vec3::new(0.0, 0.0, 1.0), PHI),
        Vec3::new(1.0, 0.0, 0.0),
        theta,
    );
    (a, b)
}

fn moved(b: &Body<f64>, m: &Affine3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &geom_core::test_support::rigid(m, Tol::witness())).unwrap()
}

fn ask(body: &Body<f64>) -> String {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
    };
    let Ok(of) = topo::geometric(body, tol) else {
        return "tier3-refuses".into();
    };
    let report = topo::clearance::embedded(&of, body.faces().map(|(k, _)| k).collect(), band, budgets);
    match report.verdict {
        topo::clearance::Embedding::Embedded => "Embedded".into(),
        topo::clearance::Embedding::Crosses(_) => "Crosses".into(),
        topo::clearance::Embedding::Refused(r) => format!("Refused({r:?})").chars().take(160).collect(),
    }
}

fn op(i: usize, a: &Body<f64>, b: &Body<f64>) -> Body<f64> {
    let tol = Tol::witness();
    let (a, b) = (finished("A", a.clone(), tol), finished("B", b.clone(), tol));
    let r = match i {
        0 => topo::intersect(&a, &b, tol),
        1 => topo::union(&a, &b, tol),
        _ => topo::subtract(&a, &b, tol),
    };
    let Ok(BooleanResult::Body(out)) = r else {
        panic!("op {i}: {r:?}")
    };
    (*out.body).clone()
}

/// Node bodies the PR did not ask, at poses of its own choosing: never
/// `Crosses` (each is a built solid).
#[test]
fn review_b_node_bodies_not_asked() {
    let mut lines = Vec::new();
    let mut bad = Vec::new();
    for (deg, r) in [(73.0_f64, 1.3), (100.0, 0.8), (90.0, 1.7), (47.0, 0.9)] {
        let (a, b) = pair(deg.to_radians(), r);
        for (i, name) in [(0, "∩"), (1, "∪"), (2, "∖")] {
            let got = ask(&op(i, &a, &b));
            if got == "Crosses" {
                bad.push(format!("{deg}° r {r} {name}"));
            }
            lines.push(format!("{deg}° r {r} {name}: {got}"));
        }
    }
    eprintln!("REVIEWB {lines:#?}");
    assert!(bad.is_empty(), "{bad:?}");
}

/// The Steinmetz solid and the union, each grafted with a copy turned a
/// little about an axis through a node (so the copy's faces cross the
/// body's near that node and share the node point), or shifted a little:
/// never `Embedded`.
#[test]
fn review_b_crossing_copies_near_a_node_never_embed() {
    let mut lines = Vec::new();
    let mut bad = Vec::new();
    for (deg, r) in [(90.0_f64, 1.0), (60.0, 1.0)] {
        let (a, b) = pair(deg.to_radians(), r);
        for (i, name) in [(0, "∩"), (1, "∪")] {
            let body = op(i, &a, &b);
            let node = Point3::new(r, 0.0, 0.0);
            for (kind, m) in [
                (
                    "turn 0.05 about node",
                    Affine3::rotation_about_axis(node, Vec3::new(0.3, 0.5, 0.8).normalize(), 0.05),
                ),
                (
                    "turn 0.01 about node",
                    Affine3::rotation_about_axis(node, Vec3::new(0.0, 1.0, 0.0), 0.01),
                ),
                (
                    "shift 0.02",
                    Affine3::from_parts(
                        Affine3::<f64>::identity().linear,
                        Vec3::new(0.0, 0.02, 0.013),
                    ),
                ),
            ] {
                let mut both = body.clone();
                let copy = moved(&body, &m);
                let got = match topo::graft_disjoint(&mut both, &copy) {
                    Ok(_) => ask(&both),
                    Err(e) => format!("graft refused {e:?}"),
                };
                if got == "Embedded" {
                    bad.push(format!("{deg}° {name} {kind}"));
                }
                lines.push(format!("{deg}° {name} {kind}: {got}"));
            }
        }
    }
    eprintln!("REVIEWB {lines:#?}");
    assert!(bad.is_empty(), "false Embedded: {bad:?}");
}
