//! **The lane's honesty pads** (module docs): a pcurve off its carrier,
//! inside its envelope, which the map residual pays for; and carriers off
//! the wall. On a wall whose face is the region its images bound, the
//! elliptic one, the carriers' `A⃗` the chart term reads is not the face's,
//! and the miss grows with the lever from the point the flux is about
//! ([`chart_term_pad`]). The round cylinder's face holds the strip out to
//! its carriers, so there `A⃗` is its own, and nothing is padded.

use super::*;
use crate::props::quad::run::{FaceCutBounds, LaneStop};

/// Accepts the round the lane stops refining at, or one whose flux
/// width is at most twice `face`'s chart-term pad plus `slack`: the pads
/// are no round's to remove, so a row whose pads pass the reporting
/// target reads to its floor.
fn to_pad(
    face: &RotationalFaceQ,
    slack: f64,
) -> impl FnMut(&FaceCutBounds, LaneStop) -> Result<bool, PropsError> {
    let pad = pad_of(face);
    move |b, stop| Ok(stop == LaneStop::Floor || b.flux.width() <= 2.0 * pad + slack)
}

/// `face`'s chart-term pad, read as the lane reads it.
fn pad_of(face: &RotationalFaceQ) -> f64 {
    let entries: Vec<Vec<EdgeEntry>> = face
        .loops
        .iter()
        .map(|edges| {
            edges
                .iter()
                .map(|e| edge_entry(e, face.chart, None).unwrap())
                .collect()
        })
        .collect();
    chart_term_pad(face, &entries, Band::linear(Tol::witness()).unwrap())
}

/// A rectangle `u ∈ [0, θ]`, `v ∈ [0, h]` of the unit cylinder on `chart`,
/// the round one's or an elliptic one's of equal semi-axes (frame: the axis
/// `z`, the chart origin at the frame's) whose bottom rim's carrier is
/// the circle of radius `R = 1 + δ` and whose rulings' carriers are the
/// lines from `R·(cos u, sin u, 0)` to `(cos u, sin u, h)`: each carrier's
/// radial projection is its edge of the rectangle exactly, and each is
/// within `δ` of it (`env = 1.01·δ`). The top rim is on the cylinder. The
/// flux is about the point `lever` below the chart origin
/// on the axis, its chart term the carriers' `A⃗`, as the lane assembles
/// it. Returns the face, the rectangle's own flux `θ·h` (its vector area
/// has no axial part, so the lever adds nothing), and what the strip out to
/// the carriers adds: its own axial vector area at the lever, for its flux
/// about the chart's origin is `½∮v·(ρ² − 1) du`, zero on the bottom rim's
/// level, on a ruling and on the wall.
fn off_surface_face(
    chart: RotationalChartQ,
    delta: f64,
    lever: f64,
) -> (RotationalFaceQ, f64, f64) {
    let (theta, h) = (1.0_f64, 1.0_f64);
    let r_big = 1.0 + delta;
    let env = pt(delta * 1.01);
    let (c, s) = (theta.cos(), theta.sin());
    let rim = |r: f64, v: f64, env: Interval, forward: bool| {
        EdgeTermQ::Projected(ProjectedEdgeQ {
            carrier: FramedQ::Conic {
                centre: [Interval::zero(), Interval::zero(), pt(v)],
                a: [pt(r), Interval::zero(), Interval::zero()],
                b: [Interval::zero(), pt(r), Interval::zero()],
                cuts: vec![0.0, theta],
            },
            v_off: Interval::zero(),
            v_sign: 1.0,
            forward,
            ends: [(pt(0.0), pt(v)), (pt(theta), pt(v))],
            env,
        })
    };
    let ruling = |u: f64, (c, s): (f64, f64), forward: bool| {
        EdgeTermQ::Projected(ProjectedEdgeQ {
            carrier: FramedQ::Line {
                point: [pt(r_big * c), pt(r_big * s), Interval::zero()],
                dir: [pt(-delta * c), pt(-delta * s), pt(h)],
                cuts: vec![0.0, 1.0],
            },
            v_off: Interval::zero(),
            v_sign: 1.0,
            forward,
            ends: [(pt(u), pt(0.0)), (pt(u), pt(h))],
            env,
        })
    };
    // The carriers' vector area's axial part, `½(R² − 1)·θ`: the bottom
    // arc's `½R²θ`, the top's `−½θ`, the lines' none.
    let va_z = 0.5 * delta * (2.0 + delta) * theta;
    let line_length = (delta * delta + h * h).sqrt();
    let ribbon = (env * pt(r_big * theta + 2.0 * line_length)).hi();
    let loops = vec![vec![
        rim(r_big, 0.0, env, true),
        ruling(theta, (c, s), true),
        rim(1.0, h, Interval::zero(), false),
        ruling(0.0, (1.0, 0.0), false),
    ]];
    // The round wall's chart term is taken from its terms' level.
    let up = match chart {
        RotationalChartQ::Cylinder { .. } => level_anchor(&loops).unwrap(),
        _ => 0.0,
    };
    let face = with_its_strip(RotationalFaceQ {
        chart,
        chart_term: ChartTermQ {
            closed: (pt(lever) + pt(up)) * pt(va_z),
            lever: [Interval::zero(), Interval::zero(), pt(lever) + pt(up)],
            rationals: Vec::new(),
            spirics: Vec::new(),
            ribbon,
        },
        loops,
    });
    (face, theta * h, lever * va_z)
}

/// The round unit cylinder, and the elliptic one of semi-axes one.
fn unit_walls() -> [RotationalChartQ; 2] {
    let radius = pt(1.0);
    [
        RotationalChartQ::Cylinder { radius },
        RotationalChartQ::EllipticCylinder { semi: [radius; 2] },
    ]
}

/// **A round cylinder's face holds the strip out to its carriers**
/// (`[geom-brep.face-anchored.strip]`): the face of [`off_surface_face`]
/// reads its region's flux and its strip's at every `(δ, lever)`, no wider
/// a thousand metres out than at its own origin, since its vector area is
/// its carriers' own.
#[test]
fn a_round_cylinders_face_holds_the_strip_out_to_its_carriers() {
    let band = Band::linear(Tol::witness()).unwrap();
    let [round, _] = unit_walls();
    for delta in [1e-9, 1e-6] {
        for lever in [0.0, 1.0, 10.0, 1e3] {
            let (face, region, strip) = off_surface_face(round, delta, lever);
            assert_eq!(pad_of(&face), 0.0);
            let got = met(rotational_cut_face_rounds::<f64>(
                &face,
                band,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                &mut to_pad(&face, 1e-11),
            ))
            .unwrap();
            let what = format!("δ {delta:e}, lever {lever:e}");
            encloses(got.flux, region + strip, &what);
            // The map residual alone: `3/2·length·env`, on either side.
            assert!(got.flux.width() <= 12.0 * delta, "{what}: {:?}", got.flux);
        }
    }
}

/// **A carrier off an elliptic wall is padded at its lever**: the face of
/// [`off_surface_face`] misses its own region's flux by `lever·δ·θ`,
/// which the map-residual pad (`r·length·env`) stops covering once the
/// lever passes `r`; the chart-term pad holds it at every `(δ, lever)`.
#[test]
fn the_chart_term_of_an_off_surface_carrier_is_padded() {
    let band = Band::linear(Tol::witness()).unwrap();
    let [_, elliptic] = unit_walls();
    for delta in [1e-9, 1e-6] {
        for lever in [0.0, 1.0, 10.0, 1e3] {
            let (face, truth, _) = off_surface_face(elliptic, delta, lever);
            let got = met(rotational_cut_face_rounds::<f64>(
                &face,
                band,
                RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
                &mut to_pad(&face, 1e-11),
            ))
            .unwrap();
            encloses(got.flux, truth, &format!("δ {delta:e}, lever {lever:e}"));
        }
    }
}

/// **The chart-term pad is what holds it**: at `δ = 1e-6` a thousand
/// metres out, the miss `lever·δ·θ` passes the enclosure's half-width
/// less the pad, so with the pad removed the truth escapes.
#[test]
fn without_the_chart_term_pad_an_off_surface_carrier_escapes() {
    let band = Band::linear(Tol::witness()).unwrap();
    let [_, elliptic] = unit_walls();
    let (face, truth, _) = off_surface_face(elliptic, 1e-6, 1e3);
    let got = met(rotational_cut_face_rounds::<f64>(
        &face,
        band,
        RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        &mut to_pad(&face, 1e-11),
    ))
    .unwrap();
    let pad = pad_of(&face);
    let miss = (mid(got.flux) - truth).abs();
    eprintln!(
        "miss {miss:e}, half-width {:e}, pad {pad:e}",
        0.5 * got.flux.width()
    );
    assert!(
        miss > 0.5 * got.flux.width() - pad,
        "the miss {miss:e} is inside the enclosure without its pad {pad:e}: {:?}",
        got.flux
    );
}

/// The rim `v = vc` over `us` as a rational quadratic on the cylinder of
/// radius `r·(1 + delta)` about the same axis: a carrier `r·delta` off
/// the wall everywhere, whose radial projection is the exact rim.
fn rim_off(chart: Chart, vc: f64, us: (f64, f64), delta: f64) -> NurbsCurve3<f64> {
    rim_net(
        Chart {
            r: chart.r * (1.0 + delta),
            ..chart
        },
        vc,
        us,
        1,
    )
}

/// The rectangle on the chart at `o`, about the world origin, its bottom
/// rim's carrier `r·delta` off the wall ([`rim_off`]), its chart term
/// built as `quad_lane::cut_face_lane` builds it: the closed part the
/// other edges' exact `A⃗` (the rectangle's less its exact bottom rim's,
/// [`face`]), the off carrier's read by the lane. The truth is the exact
/// rectangle, the carrier's image being the exact rim, and the strip out to
/// the carrier. The strip's vector area is axial, `½(ρ² − r²)·Δu`, the two
/// segments at the rim's vertices taking its other part back, and its flux
/// about the axis is that times the rim's level.
fn far_face_off_wall(delta: f64, o: Point3<f64>) -> (RotationalFaceQ, f64) {
    let chart = Chart::tilted(o, 0.8);
    let about = Point3::origin();
    let (us, vs) = ((0.3, 1.4), (0.2, 1.1));
    let (region, _, va) = rectangle_truth(chart, us, vs, about, 1.0);
    let grown = chart.r * chart.r * delta * (2.0 + delta);
    let strip = 0.5 * grown * (us.1 - us.0) * (vs.0 + (o - about).dot(chart.axis));
    // The segments from the left ruling's end to the rim and from the rim's
    // end to the right one, about the chart's origin.
    let joins = (chart.axis.cross(chart.radial(us.0)) - chart.axis.cross(chart.radial(us.1)))
        * (0.5 * vs.0 * chart.r * delta);
    let va = va + joins;
    let mut loops = [rectangle(chart, us, vs, &[0])];
    loops[0][0].swap = Some(rim_off(chart, vs.0, us, delta));
    let (_, swapped) = face(chart, &loops, va, about, Deck::AsMinted);
    (swapped, region + strip)
}

/// The far face's run at `delta` and `o`, its truth inside it.
fn far_face_holds(delta: f64, o: Point3<f64>, label: &str) {
    let (face, truth) = far_face_off_wall(delta, o);
    let band = Band::linear(Tol::witness()).unwrap();
    let got = met(rotational_cut_face_rounds::<f64>(
        &face,
        band,
        RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        &mut to_pad(&face, 1e-9),
    ))
    .unwrap();
    encloses(got.flux, truth, label);
}

/// **A rim carrier on the wall holds the closed form a thousand metres
/// out**, built as the lane assembles it: the control for
/// [`a_carrier_off_the_wall_holds_far_out`].
#[test]
fn a_carrier_on_the_wall_holds_far_out() {
    far_face_holds(0.0, Point3::new(1e3, -1e3, 5e2), "on the wall, far out");
}

/// How far off the wall the off-wall rows set their rim's carrier, as a
/// share of the chart's radius `0.8`: half of ε in metres (`5e-10` at ε
/// `1e-9`), inside the band the image mints in at every ε row.
fn off_the_wall() -> f64 {
    0.5 * Tol::witness().eps() / 0.8
}

/// **A rim carrier half of ε off the wall ([`off_the_wall`]) holds near
/// the chart's own origin**, where the lever is short.
#[test]
fn a_carrier_off_the_wall_holds_near_the_origin() {
    far_face_holds(
        off_the_wall(),
        Point3::new(0.4, -0.2, 0.3),
        "off the wall, near",
    );
}

/// **A rim carrier half of ε off the wall ([`off_the_wall`], `5e-10` m at
/// ε `1e-9`, its envelope says so) holds a thousand metres out**: the
/// chart term reads the carrier's
/// `A⃗` at the lever `|o − c| ≈ 1.5e3`, which is the face's own with its
/// strip's.
#[test]
fn a_carrier_off_the_wall_holds_far_out() {
    far_face_holds(
        off_the_wall(),
        Point3::new(1e3, -1e3, 5e2),
        "off the wall, far out",
    );
}

/// **A pcurve off its carrier is paid for by the map residual**: the
/// rectangle's bottom rim read at the level `v₀ + δ`, its envelope
/// `1.01·δ`, while the face (its carriers' and its truth) is the
/// rectangle at `v₀`. The region term misses `r²·Δu·δ`, which only the
/// residual pad (`r·length·env`) pays; about the chart's own origin the
/// chart term's lever is zero.
#[test]
fn a_pcurve_off_its_carrier_is_paid_for_by_the_map_residual() {
    let chart = Chart::tilted(Point3::new(0.4, -0.2, 0.3), 0.8);
    let (us, vs) = ((0.3, 1.4), (0.2, 1.1));
    let (flux, area, _) = rectangle_truth(chart, us, vs, chart.o, 1.0);
    let band = Band::linear(Tol::witness()).unwrap();
    for delta in [1e-7, 1e-5] {
        let mut loops: Vec<EdgeTermQ> = rectangle(chart, us, vs, &[])
            .into_iter()
            .map(|e| EdgeTermQ::Harmonic(e.harmonic))
            .collect();
        if let EdgeTermQ::Harmonic(bottom) = &mut loops[0] {
            bottom.v.c0 = pt(vs.0 + delta);
            bottom.env = pt(1.01 * delta);
        }
        let face = with_its_strip(RotationalFaceQ {
            chart: RotationalChartQ::Cylinder {
                radius: pt(chart.r),
            },
            chart_term: ChartTermQ {
                closed: Interval::zero(),
                lever: [Interval::zero(); 3],
                rationals: Vec::new(),
                spirics: Vec::new(),
                ribbon: 0.0,
            },
            loops: vec![loops],
        });
        let got = met(rotational_cut_face_rounds::<f64>(
            &face,
            band,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            &mut to_pad(&face, 1e-11),
        ))
        .unwrap();
        encloses(got.flux, flux, &format!("δ {delta:e}: flux"));
        encloses(got.area, area, &format!("δ {delta:e}: area"));
    }
}
