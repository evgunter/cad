//! **Two solids' shared edges restated on splines of the same points**:
//! the fixtures of the rows that join or read a germ along a spline edge
//! of both solids. Test vocabulary (`topo::test_support`).

#![allow(clippy::expect_used, clippy::panic)]

use super::levers::JoinedOperands;
use super::{
    BooleanError, BooleanOp, BooleanReduction, Glue, SweepStrategy,
    boolean_reduce_declared_strategy, glue, join,
};
use crate::face_boxes::Indexed;
use crate::{Body, EdgeKey};
use geom_core::{Band, Tol};

impl JoinedOperands {
    /// **The join of `op` with every edge its germs run along on both solids
    /// restated on a rational spline of the same points** ([`on_splines`]),
    /// its speeds at the two ends in the ratio `skew²`; `None` joins on the
    /// operands' own carriers.
    ///
    /// # Errors
    ///
    /// The reduction's refusal.
    pub fn on_splines(
        op: BooleanOp,
        a: &Body<f64>,
        b: &Body<f64>,
        skew: Option<f64>,
        tol: Tol,
    ) -> Result<SplineJoin, BooleanError> {
        let (mut red, restated) = on_splines(op, a, b, skew, tol)?;
        red.enter_join_surgery();
        let band = Band::linear(tol)?;
        let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
        let joined = join::bool_connect(&mut red, a, b, join::UncutLoops::Possible, band, tol);
        red.leave_join_surgery(joined.is_ok());
        Ok(SplineJoin {
            restated,
            polygons: joined.map(|done| done.completed.len()),
            clones: [red.a, red.b],
        })
    }
}

/// [`JoinedOperands::on_splines`]' product.
#[derive(Debug)]
pub struct SplineJoin {
    /// The edges the join's germs run along on both solids, A's then B's.
    pub restated: [usize; 2],
    /// The polygons the join completed, or its refusal.
    pub polygons: Result<usize, BooleanError>,
    /// The two clones as the join leaves them, A's then B's.
    pub clones: [Body<f64>; 2],
}

/// **The reduction of `op`, its pairs glued as the operation decides
/// them, with every edge its germs run along on both solids restated by
/// [`spline_of`] at `skew`** (`None` leaves the carriers), and how many
/// such edges A and B hold. The reduction reads the operands' own
/// carriers.
pub(super) fn on_splines(
    op: BooleanOp,
    a: &Body<f64>,
    b: &Body<f64>,
    skew: Option<f64>,
    tol: Tol,
) -> Result<(BooleanReduction<f64>, [usize; 2]), BooleanError> {
    let none = Glue::none();
    let band = Band::linear(tol)?;
    let (a, b) = (&Indexed::fresh(a, band), &Indexed::fresh(b, band));
    let decls = &*glue::decided_glue(a, b, &none, band)?;
    let mut red = boolean_reduce_declared_strategy(
        op,
        a,
        b,
        decls,
        SweepStrategy::Realized,
        super::InFaceLines::Whole,
        tol,
    )?;
    let along = join::edges_of_both(&red)?;
    let restated = along.each_ref().map(Vec::len);
    let Some(skew) = skew else {
        return Ok((red, restated));
    };
    red.enter_join_surgery();
    restate(&mut red.a, &along[0], skew, tol);
    restate(&mut red.b, &along[1], skew, tol);
    red.leave_join_surgery(true);
    Ok((red, restated))
}

/// Restates `edges` of `body` by [`spline_of`] at `skew`.
pub(super) fn restate(body: &mut Body<f64>, edges: &[EdgeKey], skew: f64, tol: Tol) {
    for &edge in edges {
        let own = body
            .proven_edge(edge)
            .certified()
            .expect("a germ's edge is certified")
            .restated_spec();
        // The rows beside it are stated over the pace it gives up.
        let beside: Vec<_> = crate::edge_faces(body, edge)
            .iter()
            .flat_map(|&f| body.proven_face(f).cycles())
            .flat_map(|(_, cycle)| cycle)
            .collect();
        body.drop_rows(beside);
        body.set_edge_curve(edge, spline_of(own, skew), tol)
            .expect("the same points certify on either carrier");
    }
}

/// `own`, a line, a circle's arc of a quarter turn at most or a whole
/// circle, on the one Bézier span holding the same points over the same
/// interval. Weight `i` carries the factor `skewⁱ`: one curve at every
/// `skew`, whose pace is wild at a large one.
fn spline_of(own: geom_brep::EdgeCurveSpec<f64>, skew: f64) -> geom_brep::EdgeCurveSpec<f64> {
    let (t0, t1) = (own.param_start, own.param_end);
    let half = (t1 - t0) / 2.0;
    let ((p0, d0), (p1, _)) = (own.carrier.ders1(t0), own.carrier.ders1(t1));
    let (sin, cos) = geom_core::Real::sin_cos(half);
    let (points, weights) = match *own.carrier {
        geom::Curve3::Line(_) => (vec![p0, p0.mid(p1), p1], vec![1.0; 3]),
        geom::Curve3::Circle(_) if half < 0.8 => {
            (vec![p0, p0 + d0 * (sin / cos), p1], vec![1.0, cos, 1.0])
        }
        // A whole circle as one quintic span of positive weights, `a`
        // along its start's tangent and `b` outward through its start.
        geom::Curve3::Circle(_) if half > 3.1 => {
            let centre = p0.mid(own.carrier.eval(t0 + half));
            let at = |a: f64, b: f64| centre + d0 * a + (p0 - centre) * b;
            let net = [
                (0.0, 1.0),
                (4.0, 1.0),
                (2.0, -3.0),
                (-2.0, -3.0),
                (-4.0, 1.0),
            ];
            let mut points: Vec<_> = net.iter().map(|&(a, b)| at(a, b)).collect();
            points.push(p1);
            (points, vec![5.0, 1.0, 1.0, 1.0, 1.0, 5.0])
        }
        ref other => panic!("no fixture spline of {other:?}"),
    };
    let n = points.len();
    let knots = [vec![t0; n], vec![t1; n]].concat();
    let weights = weights
        .iter()
        .zip(0i32..)
        .map(|(w, i)| w * skew.powi(i))
        .collect();
    let net = geom::NurbsCurve3::new(
        geom_core::spline::KnotVector::clamped(knots, n - 1).expect("one Bézier span"),
        points,
        weights,
    )
    .expect("a point and a positive weight each");
    let carrier = geom::Curve3::Nurbs(std::sync::Arc::new(net));
    // A pair's witness is the carrier's own middle, which `skew` moves.
    let description = match own.description {
        geom_brep::EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(_),
        } => geom_brep::EdgeDescriptionSpec::Intersection {
            pair,
            selector: geom_brep::CurveSelector::Witness(carrier.eval(t0 + half)),
        },
        other => other,
    };
    geom_brep::EdgeCurveSpec {
        description,
        carrier: geom_brep::StatedCurve::new(carrier),
        ..own
    }
}
