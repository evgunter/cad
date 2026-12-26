//! Review probe for PR 11671: a covered edge's touch read off the glued
//! locus over boxes, against its members, the face ending among the places
//! the touch slides over; through the arm that asks first, and alone.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::print_stdout, clippy::panic)]

use super::{ContactAcc, CurvedEvent};
use crate::boolean::{BooleanError, CoverSide, GluedPairs, Operand, tagged};
use crate::props::AtRestPolicy;
use crate::test_support_fixtures::{
    CylFrame, CylKey, cyl_wall_sheet, cyl_wall_sheet_tilted, set_sheet_sense,
};
use crate::{Body, EdgeKey, FaceKey};
use geom_core::{Affine3, Band, Bounds, Decide, Interval, Point3, Sign, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

#[allow(clippy::type_complexity)]
fn kissing<T: Decide + AtRestPolicy>(
    p: T,
    slope: f64,
    top: f64,
) -> ((Body<T>, EdgeKey), (Body<T>, FaceKey), GluedPairs<T>) {
    let tol = Tol::witness();
    let (mid, half) = (0.6_f64, 0.3_f64);
    let tilt = slope / 0.2_f64.sin();
    let low = -tilt * (0.2_f64.cos() - half.cos());
    let mut a = Body::<T>::new();
    let (inner, _) = cyl_wall_sheet_tilted(
        &mut a,
        CylFrame::canonical(1.0),
        CylKey::OnSeed,
        (mid - half, mid + half),
        (low, 0.3 * slope),
        tilt,
        tol,
    );
    crate::pcurves::mint_pcurves(&mut a, tol).unwrap();
    set_sheet_sense(&mut a, inner, geom_brep::FaceSense::ALONG, tol);
    let edge = a
        .edges()
        .map(|(e, _)| e)
        .find(|&e| {
            let curve = a.proven_edge(e).certified().unwrap();
            matches!(curve.carrier(), geom::Curve3::Ellipse(_))
        })
        .unwrap();
    let mut round = Body::<T>::new();
    let outer = cyl_wall_sheet(&mut round, CylFrame::canonical(2.0), (0.1, 0.8), (-50.0, top), tol);
    set_sheet_sense(&mut round, outer, geom_brep::FaceSense::AGAINST, tol);
    let at = T::from_f64(0.4) + p;
    let by = Affine3::translation(Vec3::new(-at.cos(), -at.sin(), T::zero()));
    let by = geom_core::test_support::rigid(&by, tol);
    let b = crate::transform_rigid(&round, &by).unwrap();
    let mut glue = GluedPairs::default();
    glue.one_sided.insert(
        (tagged(Operand::A, inner), tagged(Operand::B, outer)),
        CoverSide::Off(Sign::Negative),
    );
    let locus = geom::Line {
        origin: Point3::new(at.cos(), at.sin(), T::zero()),
        dir: geom_core::UnitVec3::exact_z(),
    };
    glue.verified
        .loci
        .insert((inner, outer), crate::rim_wedge::Locus::Line(locus));
    ((a, edge), (b, outer), glue)
}

fn class<T: Decide>(event: &Result<Option<CurvedEvent<T>>, BooleanError>) -> String {
    match event {
        Ok(Some(CurvedEvent::Pierce { at, .. })) => match at {
            super::StandsOn::In(_) => "in".into(),
            super::StandsOn::OnEdge(..) => "on an edge".into(),
            _ => "on a vertex".into(),
        },
        Ok(Some(CurvedEvent::None)) => "none".into(),
        Ok(Some(CurvedEvent::Deferred)) => "deferred".into(),
        Ok(Some(_)) => "another event".into(),
        Ok(None) => "unread".into(),
        Err(_) => "refused".into(),
    }
}

/// The answer, by its class, through the arm or alone, and whether anything
/// was left open.
// bounds: driver — a review probe, calls curved_face_arm, which carries the bound
fn read<T: Decide + Bounds + AtRestPolicy>(p: T, slope: f64, top: f64, alone: bool) -> (String, bool) {
    let ((a, edge), (mut b, face), glue) = kissing(p, slope, top);
    let bracket = geom_core::k_stats::Bracket::open();
    let got = if alone {
        super::touch_on_glued_locus((&a, Operand::A, edge), (&b, face), &glue, band())
    } else {
        super::curved_face_arm(
            &a,
            &mut b,
            Operand::A,
            a.proven_edge(edge),
            face,
            &glue,
            &mut ContactAcc::default(),
            band(),
            Tol::witness(),
        )
        .and_then(|event| {
            super::settled_on_locus(event, (&a, Operand::A, edge), (&b, face), &glue, band())
        })
        .map(Some)
    };
    let log = bracket.finish();
    (class(&got), !log.escalations.is_empty())
}

#[test]
fn rv_a_touch_on_the_locus_against_members() {
    let e = band().escalate();
    for alone in [false, true] {
        let (mut right, mut wrong, mut open, mut unread) = (0, 0, 0, 0);
        // Answered beside a reading left open, and a member answers otherwise.
        let mut open_and_off = 0;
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
                let over = read(Interval::from_bounds(-half, half), slope, top, alone);
                if over.1 {
                    open += 1;
                    if !["unread", "refused", "deferred"].contains(&&*over.0) {
                        let one = |m: f64| read::<f64>(m * half, slope, top, alone).0 == over.0;
                        if ![-1.0, -0.5, 0.0, 0.5, 1.0].into_iter().all(one) {
                            open_and_off += 1;
                        }
                    }
                    continue;
                }
                if ["unread", "refused", "deferred"].contains(&&*over.0) {
                    unread += 1;
                    continue;
                }
                let members = [-1.0, -0.5, 0.0, 0.5, 1.0].map(|m| read::<f64>(m * half, slope, top, alone));
                if members.iter().all(|m| m.0 == over.0) {
                    right += 1;
                } else {
                    wrong += 1;
                    if wrong < 5 {
                        println!("    ±{half:e} reach {reach} at {at}: {over:?}, members {members:?}");
                    }
                }
            }
        }
        println!("alone {alone}: right {right}, wrong {wrong}, open {open}, unread or refused {unread}, open and a member otherwise {open_and_off}");
    }
}
