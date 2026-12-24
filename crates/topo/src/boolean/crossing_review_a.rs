//! **A spline that barely dips through a cylinder** (review A of PR
//! 10277): the depth at which the sweep reads two crossings, and what it
//! records of them. The dips on a plane, on a circle's plane and on a
//! spline face are `crossed_end_rows`' own.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::curved_lane_spline_rows::spline_sheet;
use crate::boolean::{BooleanError, Cell, GluedPairs, Operand};
use crate::test_support_fixtures::seamless_drum;
use geom_core::{Band, Point3, Tol, Vec3};

/// The spline `(t − ½, 1 − dip, 4t(1 − t) − ½)` against the unit drum over
/// heights `[0, 1]`: in the plane `dip` inside the wall's tangent plane at
/// azimuth `π/2`, so inside the wall between its two crossings, at
/// `x = ±√(2·dip − dip²)`, and `dip` deep at `t = ½`. The sheet's chord
/// runs below the drum. Each vertex of the sheet the sweep put on the
/// drum, with whether a margin decided it there.
fn dipped(dip: f64) -> Result<Vec<(f64, bool)>, BooleanError> {
    let y = 1.0 - dip;
    let control = [
        Point3::new(-0.5, y, -0.5),
        Point3::new(0.0, y, 1.5),
        Point3::new(0.5, y, -0.5),
    ];
    let (mut x, _, _) = spline_sheet(control, [1.0; 3], Vec3::new(0.0, -1.0, 0.0));
    let mut drum = seamless_drum(1.0, 1.0, Tol::witness());
    let a = x.clone();
    let mut acc = super::ContactAcc::default();
    super::sweep_direction(
        (&mut x, &crate::sector_shape::SlitTips::of(&a)),
        &mut drum,
        Operand::A,
        &GluedPairs::default(),
        &mut acc,
        Band::linear(Tol::witness()).unwrap(),
        super::SweepStrategy::Realized,
        &super::SweepKnobs::default(),
        None,
        &mut Vec::new(),
        &crate::separating::OperandAxes::new(),
        Tol::witness(),
    )?;
    let (_, rows) = acc.finish()?;
    Ok(rows
        .iter()
        .map(|row| {
            let (Operand::A, Cell::Vertex(w)) = row.cells[0] else {
                panic!("the sweep places a vertex of the sheet: {row:?}");
            };
            let p = x.resolve_vertex_point(w, crate::live::Proven);
            (p.x, row.margin.is_some())
        })
        .collect())
}

/// **A dip the band cannot tell from a touch refuses, and a deeper one is
/// two crossings that no margin decides**: the sweep never answers a dip
/// with one crossing, and never passes a shallow one in silence.
#[test]
fn a_spline_barely_dipping_through_a_cylinder_is_two_crossings_or_a_refusal() {
    let zero = Band::linear(Tol::witness()).unwrap().zero();
    let mut read = 0;
    for k in [
        0.0, 0.3, 0.9, 1.5, 3.0, 9.0, 12.0, 20.0, 1e2, 1e3, 1e4, 1e5, 1e6,
    ] {
        let dip = k * zero;
        let half = (2.0 * dip - dip * dip).sqrt();
        // The spline is over the drum's base only where `x² ≤ 1/8`. A dip
        // this deep, which a wide band asks for, enters through the base.
        if half * half >= 0.125 {
            continue;
        }
        match dipped(dip) {
            Err(e) => {
                assert!(k < 1e6, "a millimetre-scale dip is read: {e:?}");
            }
            Ok(mut got) => {
                got.sort_by(|a, b| a.0.total_cmp(&b.0));
                assert!(k > 9.0, "{k} zeros deep, inside the band: {got:?}");
                assert_eq!(got.len(), 2, "{k} zeros deep: {got:?}");
                for ((x, decided), want) in got.into_iter().zip([-half, half]) {
                    assert!(!decided, "{k} zeros deep, a crossing took a margin at {x}");
                    // The root is placed to the band off the wall, so along
                    // it to the band over the slope there.
                    assert!((x - want).abs() < 10.0 * zero / half, "{k}: {x} for {want}");
                }
                read += 1;
            }
        }
    }
    assert!(read > 0, "some dip is read as its two crossings");
}
