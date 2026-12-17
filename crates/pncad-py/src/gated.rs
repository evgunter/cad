//! **The gate-then-measure door's order** (`Body.validate_geometric_measured`,
//! which `Body.mass_properties` is): outside the `python` feature so the
//! crate's own tests reach it.

use pncad::tolerance::Tol;
use pncad::topo;

/// **Why [`gated_measurement`] answered no measurement.**
#[derive(Debug)]
#[cfg_attr(not(feature = "python"), allow(dead_code))]
pub(crate) enum GatedRefusal {
    /// Tier 3 refused the body.
    Gate(Vec<topo::ValidationError>),
    /// The measurement refused, its budget included.
    Measure(topo::MassPropsError),
}

/// **Tier 3, then `question` continued from its certificate**
/// (`Body.validate_geometric_measured`): the budget is refused before the
/// gate reads anything, so a budget under one reading is the answer
/// whatever the body.
#[cfg_attr(not(feature = "python"), allow(dead_code))]
pub(crate) fn gated_measurement(
    body: &topo::Body<f64>,
    question: topo::Question<f64>,
    tol: Tol,
) -> Result<topo::MassMeasurement<f64>, GatedRefusal> {
    question.budget.checked().map_err(GatedRefusal::Measure)?;
    topo::validate_geometric_certificate(body, tol)
        .map_err(GatedRefusal::Gate)?
        .measure(question)
        .map_err(GatedRefusal::Measure)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use pncad::prelude::*;

    use super::{GatedRefusal, gated_measurement};

    /// **A budget under one reading is refused before the gate**: an
    /// inside-out plate, which tier 3 refuses, asked within half a
    /// reading answers the budget refusal, not the gate's; asked within
    /// a reading, the gate's.
    #[test]
    fn the_budget_is_refused_before_the_gate_reads_the_body() {
        let tol = Tol::witness();
        let rect: ClosedLoop<f64> = Open
            .at(p2(0.0, 0.0))
            .line_to(p2(2.0, 0.0), tol)
            .and_then(|l| l.line_to(p2(2.0, 1.0), tol))
            .and_then(|l| l.line_to(p2(0.0, 1.0), tol))
            .and_then(|l| l.line_to(Start, tol))
            .expect("the rectangle closes");
        let profile =
            validated(SketchPlane::<f64>::xy(), vec![rect.into()], tol).expect("it validates");
        let plate = extrude(
            &profile,
            Extrusion::Distance {
                depth: real(0.5),
                side: ExtrudeSide::Along,
            },
            tol,
        )
        .expect("the plate extrudes")
        .body;
        let inside_out = plate.into_body().revert().expect("the plate reverts");
        let ask = |k: f64| {
            Settle::<f64>::Resolution(Length::from_meters(1e-6)).within(Budget::readings(k))
        };
        assert!(
            matches!(
                gated_measurement(&inside_out, ask(0.5), tol),
                Err(GatedRefusal::Measure(MassPropsError::Budget { readings })) if readings == 0.5
            ),
            "half a reading is refused before the gate reads the body"
        );
        assert!(
            matches!(
                gated_measurement(&inside_out, ask(1.0), tol),
                Err(GatedRefusal::Gate(failures)) if !failures.is_empty()
            ),
            "a reading's budget reaches the gate, which refuses the inside-out plate"
        );
    }
}
