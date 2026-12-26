//! Review probe for PR 11671: `edge_on_tangent_line` over boxes against its
//! members, for shapes other than a wall in a wall, and
//! `shared_interior_witness` over boxes whose two outlines cross at a slant.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout, clippy::panic)]

use geom_core::{Affine3, Interval, Tol, Vec3};

use super::point::{Read, edge_on_tangent_line};
use super::*;
use crate::Body;
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    CylFrame, CylKey, cyl_wall_sheet, cyl_wall_sheet_tilted, prism_z, set_sheet_sense,
};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// What the wall of radius `r` is tangent to along its ruling at `0.4 + p`.
///
/// `Plane` is not in the drive: over a box the turn that stands the block up
/// is not admitted as a rigid motion (`test_support::rigid`).
#[allow(dead_code)]
#[derive(Clone, Copy, Debug)]
enum Beside {
    /// A wall round it, its end square, or leaning.
    Round(f64),
    /// A wall beside it, its end square.
    Next(f64),
    /// A plane face, its top edge leaning by the angle.
    Plane(f64),
}

/// The reading of the wall's steep rim against the face beside it, the face
/// ending at the height `top` on the line, and whether it left anything open.
fn read<T: AtRestPolicy>(
    p: T,
    (r, slope): (f64, f64),
    (beside, top): (Beside, f64),
) -> (Option<Read>, bool) {
    let tol = Tol::witness();
    let (mid, half) = (0.6_f64, 0.3_f64);
    let tilt = slope / (r * 0.2_f64.sin());
    let low = -tilt * r * (0.2_f64.cos() - half.cos());
    let mut body = Body::<T>::new();
    let (inner, _) = cyl_wall_sheet_tilted(
        &mut body,
        CylFrame::canonical(r),
        CylKey::OnSeed,
        (mid - half, mid + half),
        (low, 0.3 * slope),
        tilt,
        tol,
    );
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    set_sheet_sense(&mut body, inner, geom_brep::FaceSense::ALONG, tol);
    let edge = body
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let curve = body.proven_edge(e).certified().unwrap();
            matches!(curve.carrier(), geom::Curve3::Ellipse(_))
        })
        .unwrap();
    let at = T::from_f64(0.4) + p;
    let shift = |by: f64| {
        let by = T::from_f64(by);
        Affine3::translation(Vec3::new(at.cos() * by, at.sin() * by, T::zero()))
    };
    let (other, face, by) = match beside {
        Beside::Round(big) => {
            let mut round = Body::<T>::new();
            let frame = CylFrame::canonical(big);
            let outer = cyl_wall_sheet(&mut round, frame, (0.1, 0.8), (-50.0, top), tol);
            set_sheet_sense(&mut round, outer, geom_brep::FaceSense::AGAINST, tol);
            (round, outer, shift(r - big))
        }
        Beside::Next(big) => {
            let mut round = Body::<T>::new();
            let frame = CylFrame::canonical(big);
            let pi = core::f64::consts::PI;
            let outer = cyl_wall_sheet(&mut round, frame, (pi + 0.1, pi + 0.8), (-50.0, top), tol);
            set_sheet_sense(&mut round, outer, geom_brep::FaceSense::ALONG, tol);
            (round, outer, shift(r + big))
        }
        Beside::Plane(lean) => {
            // The side x = r, its top edge through (r, 0, top) and leaning.
            let block = prism_z::<T>(
                &[(-50.0, -0.4), (top + 0.4 * lean, -0.4), (top - 0.4 * lean, 0.4), (-50.0, 0.4)],
                r,
                r + 1.0,
                tol,
            );
            // (x, y, z) to (z, y, x), turned the right way round: (z, −y, x).
            let o = T::zero();
            let one = T::one();
            let stand = Affine3 {
                linear: geom_core::Mat3::from_cols(
                    Vec3::new(o, o, one),
                    Vec3::new(o, -one, o),
                    Vec3::new(one, o, o),
                ),
                translation: Vec3::new(o, o, o),
            };
            let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), at);
            let face = block.bottom_face;
            (block.body, face, turn * stand)
        }
    };
    let by = geom_core::test_support::rigid(&by, tol);
    let other = crate::transform_rigid(&other, &by).unwrap();
    let keys = crate::graft_disjoint_all_keyed(&mut body, &other).unwrap();
    let face = keys.face(face).unwrap();
    let mut errors = PairFindings::of(EntityId::Edge(edge), EntityId::Face(face));
    let bracket = geom_core::k_stats::Bracket::open();
    let read = edge_on_tangent_line(&body, edge, (inner, face), band(), &mut errors);
    (read, !bracket.finish().escalations.is_empty())
}

#[test]
fn rv_edge_on_tangent_line_against_members() {
    let e = band().escalate();
    println!("shape: closed right / closed wrong / open / none / member open where the box is closed");
    for beside in [
        Beside::Round(2.0),
        Beside::Round(1.05),
        Beside::Next(2.0),
        Beside::Next(0.5),
    ] {
        for r in [1.0, 0.25] {
            let (mut right, mut wrong, mut open, mut none, mut member_open) = (0, 0, 0, 0, 0);
            let mut worst = Vec::new();
            for (half, reach) in [
            (1e-10, 3.0),
            (3e-11, 6.0),
            (1e-10, 12.0),
            (1e-10, 0.5),
            (3e-10, 3.0),
            (3e-10, 0.5),
            (1e-11, 1.0),
            (1e-10, 30.0),
        ] {
                let slope = reach * e / half;
                for at in [
                -20.0, -10.0, -6.0, -3.0, -2.0, -1.5, -1.0, -0.5, -0.25, 0.0, 0.25, 0.5, 1.0, 1.5,
                2.0, 3.0, 6.0, 10.0, 20.0,
            ] {
                    let top = at * reach * e;
                    let over = read(Interval::from_bounds(-half, half), (r, slope), (beside, top));
                    let (Some(answer), false) = over else {
                        if over.0.is_none() {
                            none += 1;
                        } else {
                            open += 1;
                        }
                        continue;
                    };
                    if answer == Read::Pushed {
                        open += 1;
                        continue;
                    }
                    let members = [-1.0, -0.5, 0.0, 0.5, 1.0]
                        .map(|m| read::<f64>(m * half, (r, slope), (beside, top)));
                    if members.iter().all(|&m| m == over) {
                        right += 1;
                    } else if members.iter().any(|m| m.0 != over.0 && !m.1 && m.0 != Some(Read::Pushed)) {
                        wrong += 1;
                        worst.push((half, reach, at, over, members));
                    } else {
                        member_open += 1;
                    }
                }
            }
            println!("{beside:?} r {r}: {right} / {wrong} / {open} / {none} / {member_open}");
            for w in worst.iter().take(3) {
                println!("    wrong: {w:?}");
            }
        }
    }
}

/// A block's top and a second block's bottom on it, the second turned by
/// `slant` about its corner, which stands `past` beyond the first's edge.
fn on_top<T: AtRestPolicy>(p: T, slant: f64, past: f64) -> (Option<bool>, bool) {
    let tol = Tol::witness();
    let block = prism_z::<T>(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)], 0.0, 1.0, tol);
    let (mut body, top) = (block.body, block.top_face);
    // A long triangle with its sharp corner at the origin, pointing up at y.
    let wedge = prism_z::<T>(
        &[(0.0, 0.0), (3.0 * slant, -3.0), (6.0 * slant, -3.0)],
        1.0,
        2.0,
        tol,
    );
    let t = T::from_f64;
    let by = Affine3::translation(Vec3::new(t(2.0), p + t(past), T::zero()));
    let by = geom_core::test_support::rigid(&by, tol);
    let moved = crate::transform_rigid(&wedge.body, &by).unwrap();
    let keys = crate::graft_disjoint_all_keyed(&mut body, &moved).unwrap();
    let bottom = keys.face(wedge.bottom_face).unwrap();
    let geo = snapshot(&body);
    let bracket = geom_core::k_stats::Bracket::open();
    let read = shared_interior_witness(&body, &geo, top, bottom, Facing::Opposite, band());
    let open = !bracket.finish().escalations.is_empty();
    let read = match read {
        Ok(_) => Some(true),
        Err(NoPlace::NoneFound) => Some(false),
        Err(NoPlace::Unread(_)) => None,
    };
    (read, open)
}

#[test]
fn rv_a_witness_at_a_slanted_crossing_against_members() {
    let e = band().escalate();
    let (mut right, mut wrong, mut open) = (0, 0, 0);
    for slant in [1.0, 0.1, 0.01] {
        for half in [0.05, 0.3, 1.0, 3.0, 12.0] {
            for past in [-30.0, -12.0, -3.0, -1.2, 0.0, 0.05, 0.5, 1.2, 1.5, 3.0, 5.0, 14.0, 30.0] {
                let over = on_top(Interval::from_bounds(-half * e, half * e), slant, past * e);
                let Some(answer) = over.0 else {
                    open += 1;
                    continue;
                };
                let members =
                    [-1.0, -0.5, 0.0, 0.5, 1.0].map(|m| on_top::<f64>(m * half * e, slant, past * e));
                if over.1 {
                    open += 1;
                } else if members.iter().all(|m| m.0 == Some(answer)) {
                    right += 1;
                } else {
                    wrong += 1;
                    println!("slant {slant} half {half} past {past}: {over:?}, members {members:?}");
                }
            }
        }
    }
    println!("witness: right {right}, wrong {wrong}, open {open}");
}
