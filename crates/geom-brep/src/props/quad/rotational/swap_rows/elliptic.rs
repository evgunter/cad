//! **The elliptic wall's arm** ([`RotationalChartQ::EllipticCylinder`]):
//! faces bounded by curves that no closed form reads, against dense sums of
//! `∮(v − v₀)·w du` in the eccentric anomaly, and the pads at the section's
//! sharp and flat ends.
//!
//! Every carrier here is written on the wall's round image of radius one:
//! the point at `(u, v)` is `(cos u, sin u, v)`, whatever the semi-axes.

use super::*;
use crate::props::quad::LaneEnd;
use crate::props::rational_rim::rational_edge_q_split;
use test_utils::fuzz;

type Semi = [f64; 2];

fn face_of(semi: Semi, edges: Vec<EdgeTermQ>) -> RotationalFaceQ {
    RotationalFaceQ {
        chart: RotationalChartQ::EllipticCylinder { semi: semi.map(pt) },
        chart_term: ChartTermQ {
            closed: Interval::zero(),
            lever: [Interval::zero(); 3],
            rationals: Vec::new(),
            spirics: Vec::new(),
            ribbon: 0.0,
        },
        loops: vec![edges],
    }
}

fn measured(face: &RotationalFaceQ) -> FaceCutBounds {
    met(rotational_cut_face_rounds::<f64>(
        face,
        Band::linear(Tol::witness()).unwrap(),
        RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        &mut to_target(1e-9),
    ))
    .unwrap()
}

/// The section's speed at the anomaly `u`.
fn speed([a, b]: Semi, u: f64) -> f64 {
    (a * u.sin()).hypot(b * u.cos())
}

/// The plane section `v = c + k·cos u` from `ua` to `ub`, as the conic it
/// is; a rim at `k = 0`.
fn section((c, k): (f64, f64), (ua, ub): (f64, f64), forward: bool, env: f64) -> EdgeTermQ {
    EdgeTermQ::Projected(ProjectedEdgeQ {
        carrier: FramedQ::Conic {
            centre: [0.0, 0.0, c].map(pt),
            a: [1.0, 0.0, k].map(pt),
            b: [0.0, 1.0, 0.0].map(pt),
            cuts: vec![ua, 0.5 * (ua + ub), ub],
        },
        v_off: Interval::zero(),
        v_sign: 1.0,
        forward,
        ends: [ua, ub].map(|u| (pt(u), pt(c + k * u.cos()))),
        env: pt(env),
    })
}

fn ruling(at: f64, vs: (f64, f64), forward: bool, env: f64) -> EdgeTermQ {
    EdgeTermQ::Harmonic(TrimEdgeQ {
        env: pt(env),
        ..harmonic(chan(at, 0.0), chan(0.0, 1.0), vs, forward)
    })
}

/// A rational cubic whose controls stand off the wall, so that its image is
/// its projection, from `(us.0, vs.0)` to `(us.1, vs.1)`.
fn spline(g: &mut fuzz::Rng, us: (f64, f64), vs: (f64, f64)) -> NurbsCurve3<f64> {
    let control = (0..4)
        .map(|i| {
            let s = f64::from(i) / 3.0;
            let u = us.0 + (us.1 - us.0) * s;
            let (out, up) = match i {
                0 | 3 => (1.0, 0.0),
                _ => (g.range(0.9, 1.3), g.range(-0.3, 0.3)),
            };
            Point3::new(out * u.cos(), out * u.sin(), vs.0 + (vs.1 - vs.0) * s + up)
        })
        .collect();
    let weights = (0..4).map(|_| g.range(0.6, 1.6)).collect();
    net(
        vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
        3,
        control,
        weights,
    )
}

/// `∫(v − v₀)·[1, w] du` along `curve`'s projection, by Simpson's rule on
/// the anomaly's own differences.
fn dense(curve: &NurbsCurve3<f64>, semi: Semi, v0: f64) -> [f64; 2] {
    let n = 4096_u32;
    let at = |i: u32, half: f64| {
        let p = curve.eval((f64::from(i) + half) / f64::from(n));
        (p.y.atan2(p.x), p.z - v0)
    };
    let mut sums = [0.0; 2];
    for i in 0..n {
        let ends = [at(i, 0.0), at(i, 0.5), at(i, 1.0)];
        let turn = |a: f64, b: f64| {
            let d = b - a;
            d - (d / core::f64::consts::TAU).round() * core::f64::consts::TAU
        };
        let (h0, h1) = (turn(ends[0].0, ends[1].0), turn(ends[1].0, ends[2].0));
        // `u′` at the step's three nodes, from the parabola through them.
        let rates = [3.0 * h0 - h1, h0 + h1, 3.0 * h1 - h0];
        for (k, c) in [1.0, 4.0, 1.0].into_iter().enumerate() {
            let (u, up) = ends[k];
            let term = c / 6.0 * rates[k] * up;
            sums[0] += term;
            sums[1] += term * speed(semi, u);
        }
    }
    sums
}

/// **A face under a spline's projection holds its flux and its area**: a
/// rim, a ruling and a rational cubic whose controls stand off the wall,
/// over random spans of every quarter, semi-axes 1 to 50 apart with either
/// the longer, read by either traversal; its side is the one its loops
/// wind, and the entered face measures alike.
///
/// Mutants: the speed's semi-axes exchanged, or its divisor dropped, fail
/// the area; `a·b` read as the greater squared fails the flux.
#[test]
fn a_face_under_a_splines_projection_holds_its_flux_and_area() {
    let mut g = fuzz::start("props::quad::elliptic_wall_spline");
    for case in 0..fuzz::scaled(24) {
        let ratio = [1.0, 1.7, 6.0, 50.0][g.below(4)];
        let size = g.range(0.3, 3.0);
        let semi = if g.below(2) == 0 {
            [size * ratio, size]
        } else {
            [size, size * ratio]
        };
        let u0 = g.range(-3.1, 3.1);
        let us = (u0, u0 + g.range(0.3, 1.8));
        let vs = (g.range(-0.5, 0.5), g.range(1.0, 2.0));
        let v0 = vs.0 - 1.0;
        let curve = spline(&mut g, us, (vs.0, vs.1));
        let top = |forward| {
            EdgeTermQ::Projected(ProjectedEdgeQ {
                carrier: FramedQ::Net(
                    rational_edge_q_split(
                        &geom_core::scalar_map::Reads::read_brackets(&curve),
                        (pt(0.0), pt(1.0)),
                        true,
                        Point3::origin(),
                        &[],
                    )
                    .unwrap(),
                ),
                v_off: Interval::zero(),
                v_sign: 1.0,
                forward,
                ends: [(pt(us.0), pt(vs.0)), (pt(us.1), pt(vs.1))],
                env: Interval::zero(),
            })
        };
        let mut edges = vec![
            section((v0, 0.0), us, true, 0.0),
            ruling(us.1, (v0, vs.1), true, 0.0),
            top(false),
            ruling(us.0, (v0, vs.0), false, 0.0),
        ];
        let [flux, area] = dense(&curve, semi, v0);
        let flux = semi[0] * semi[1] * flux;
        let what = format!("case {case}: {semi:?} over {us:?}, {}", fuzz::replay());
        let got = measured(&face_of(semi, edges.clone()));
        encloses(got.flux, flux, &format!("{what}: flux"));
        encloses(got.area, area, &format!("{what}: area"));
        // The other way round: each edge back, in the other order.
        let back = {
            edges = vec![
                ruling(us.0, (v0, vs.0), true, 0.0),
                top(true),
                ruling(us.1, (v0, vs.1), false, 0.0),
                section((v0, 0.0), us, false, 0.0),
            ];
            edges
        };
        let face = face_of(semi, back);
        let got = measured(&face);
        encloses(got.flux, -flux, &format!("{what}: flux, back"));
        encloses(got.area, area, &format!("{what}: area, back"));
        let unplaced =
            UnplacedFaceQ::assembled(face.chart, Vec::new(), Vec::new(), 0.0, face.loops);
        let band = Band::linear(Tol::witness()).unwrap();
        let (side, entered) = rotational_material_sign::<f64>(unplaced, [false; 2], band);
        assert_eq!(
            side,
            Ok(crate::props::MaterialSign::Encoded(
                geom_core::Sign::Negative
            )),
            "{what}: side"
        );
        let place = ChartPlaceQ {
            closed: Interval::zero(),
            lever: [Interval::zero(); 3],
        };
        let entered = met(entered.unwrap().rounds::<f64>(
            true,
            place,
            band,
            RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
            &mut to_target(1e-9),
        ))
        .unwrap();
        assert_eq!(
            (entered.flux.lo(), entered.flux.hi()),
            (got.flux.lo(), got.flux.hi()),
            "{what}: entered"
        );
    }
}

/// **A band all round the wall**, from a rim to a slant cut: its flux is
/// `2π·a·b·h` and its area the section's length times `h`, for the cut's
/// slope moves as much up on one side as down on the other.
#[test]
fn a_band_round_the_wall_is_its_section_times_its_height() {
    let tau = core::f64::consts::TAU;
    for semi in [[2.0, 1.25], [0.3, 3.0], [1.0, 1.0]] {
        let (h, k) = (1.5, 0.4);
        let mut face = face_of(semi, vec![section((0.0, 0.0), (0.0, tau), true, 0.0)]);
        face.loops
            .push(vec![section((h, k), (0.0, tau), false, 0.0)]);
        let got = measured(&face);
        let n = 1024;
        let length: f64 = (0..n)
            .map(|i| speed(semi, tau * f64::from(i) / f64::from(n)))
            .sum::<f64>()
            * tau
            / f64::from(n);
        encloses(got.flux, tau * semi[0] * semi[1] * h, "the band's flux");
        encloses(got.area, length * h, "the band's area");
    }
}

/// **The flux pad reads the wall's farthest reach**: a face whose image
/// stands `e` over its true rim, within its envelope `e`, holds the flux of
/// the true one. At the sharp end the section runs slowest, so the area
/// that the image gains is least there while the flux density is the
/// longer semi-axis: the pad is met there to a share of `δ²`, and a pad
/// read at the shorter semi-axis falls short by their ratio.
#[test]
fn an_image_off_its_rim_at_the_sharp_end_is_padded_by_the_longer_semi_axis() {
    let (half, e) = (0.02, 1e-4);
    for (semi, mid) in [
        ([4.0, 0.5], 0.0),
        ([0.5, 4.0], core::f64::consts::FRAC_PI_2),
    ] {
        let us = (mid - half, mid + half);
        // The levels' ends stand `e` over the rulings', which the closure
        // takes on the envelopes.
        let edges = vec![
            section((0.0, 0.0), us, true, 0.0),
            ruling(us.1, (0.0, 1.0), true, 0.0),
            section((1.0 + e, 0.0), us, false, e),
            ruling(us.0, (0.0, 1.0), false, 0.0),
        ];
        // The pads are all its width, so no round meets a target.
        let got = rotational_cut_face_rounds::<f64>(
            &face_of(semi, edges),
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::at(0),
            &mut to_target(1e-9),
        )
        .unwrap()
        .bounds;
        encloses(
            got.flux,
            semi[0] * semi[1] * 2.0 * half,
            "the true rim's flux",
        );
    }
}

/// **A connector's area is read at any speed the section takes**: a tall
/// face across an end of the section, where it runs fastest or slowest, its
/// top four rims whose images each stop short of their vertices within
/// their envelopes. The chain leaves the gaps open at a height far over the
/// anchor, and only the connectors close them.
#[test]
fn a_tall_faces_short_images_hold_its_area_at_either_end_of_the_section() {
    let (height, half, short) = (100.0, 0.2, 1e-4);
    for semi in [[0.5_f64, 4.0], [4.0, 0.5]] {
        let env = short * semi[0].max(semi[1]);
        let mut edges = vec![
            section((0.0, 0.0), (-half, half), true, 0.0),
            ruling(half, (0.0, height), true, 0.0),
        ];
        for k in 0..4 {
            let end = half - half * 0.5 * f64::from(k);
            let us = (end - half * 0.5 + short, end - short);
            edges.push(section((height, 0.0), us, false, env));
        }
        edges.push(ruling(-half, (0.0, height), false, 0.0));
        let got = rotational_cut_face_rounds::<f64>(
            &face_of(semi, edges),
            Band::linear(Tol::witness()).unwrap(),
            RoundWindow::at(1),
            &mut to_target(1e-9),
        )
        .unwrap()
        .bounds;
        let n = 1000_u32;
        let step = 2.0 * half / f64::from(n);
        let length: f64 = (0..n)
            .map(|i| speed(semi, -half + step * (f64::from(i) + 0.5)) * step)
            .sum();
        encloses(got.area, length * height, "the tall face's area");
        encloses(
            got.flux,
            semi[0] * semi[1] * 2.0 * half * height,
            "the tall face's flux",
        );
    }
}

/// **A slender section's sharp end is read in short pieces, and the area
/// narrows where the flux has nothing to lose**: a rectangle across the
/// sharp end of a section 50 to 1. Its rims' flux is exact in any piece, so
/// only the area's own remainder says that a later round is worth running.
///
/// Mutants: a piece fitted by its turn alone reads the rim as a round
/// wall's; the area's remainder unread stops the lane at round 0.
#[test]
fn a_sharp_end_is_read_in_pieces_of_its_own_and_its_area_narrows() {
    let us = (-0.15, 0.15);
    let rims = |semi: Semi| {
        face_of(
            semi,
            vec![
                section((0.0, 0.0), us, true, 0.0),
                ruling(us.1, (0.0, 1.0), true, 0.0),
                section((1.0, 0.0), us, false, 0.0),
                ruling(us.0, (0.0, 1.0), false, 0.0),
            ],
        )
    };
    let pieces = |semi: Semi| {
        let face = rims(semi);
        let EdgeTermQ::Projected(rim) = &face.loops[0][0] else {
            panic!("a rim is projected")
        };
        span_schedule(rim, face.chart).0
    };
    assert_eq!(pieces([1.0, 1.0]), [1, 1], "a circle's, by its turn");
    assert_eq!(pieces([1.0, 50.0]), [1, 1], "by the flat side");
    assert!(
        pieces([50.0, 1.0]).iter().all(|&n| n >= 8),
        "by the sharp end: {:?}",
        pieces([50.0, 1.0])
    );
    // The junctions' corners, which no round narrows.
    let corners = 200.0 * Tol::witness().get().eps.powi(2);
    let got = rotational_cut_face_rounds::<f64>(
        &rims([50.0, 1.0]),
        Band::linear(Tol::witness()).unwrap(),
        RoundWindow::schedule(crate::props::quad::KERNEL_QUESTION_WORK),
        &mut |b: &FaceCutBounds, _| Ok(b.area.width() <= 1e-12 + corners),
    )
    .unwrap();
    assert!(
        matches!(got.end, LaneEnd::Accepted(_)) && got.rounds > 1,
        "{got:?}"
    );
}

/// **A harmonic image that is no ruling refuses** on this wall: its area
/// reads the section's speed along the edge, which the harmonic rule does
/// not.
#[test]
fn a_harmonic_image_that_is_no_ruling_refuses() {
    let rim = EdgeTermQ::Harmonic(harmonic(chan(0.0, 1.0), chan(0.0, 0.0), (0.0, 1.0), true));
    let got = rotational_cut_face_rounds::<f64>(
        &face_of([2.0, 1.0], vec![rim]),
        Band::linear(Tol::witness()).unwrap(),
        RoundWindow::at(0),
        &mut to_target(1e-9),
    );
    assert!(
        matches!(&got, Err(PropsError::QuadratureUnsupported { what })
            if what.contains("no ruling")),
        "{got:?}"
    );
}

/// **A plane section is handed over as the conic it is on the round image**,
/// its pad the stored image's times the ratio of the semi-axes: the lane reads
/// the foot along the axis's ray, which on a slender wall may be that much
/// farther than the nearest. Off an elliptic cylinder, or for a line, there is
/// none.
///
/// Mutant: the pad handed on as it came.
#[test]
fn a_sections_pad_is_the_rays() {
    let tol = Tol::witness();
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let section = geom::SectionAxes::fixture(5.0, 0.5, tol);
    let wall = geom::Surface::EllipticCylinder { frame, section };
    let round = geom::Surface::Cylinder {
        frame,
        radius: geom::Radius::fixture(5.0, tol),
    };
    let rim = geom::Curve3::Ellipse(section.ellipse(&frame));
    let ruling = geom::Curve3::line(wall.eval(0.3, 0.0), geom_core::UnitVec3::exact_z());
    let ends = [(pt(0.0), pt(0.0)), (pt(4.0), pt(0.0))];
    let of = |on: &geom::Surface<f64>, curve: &geom::Curve3<f64>| {
        ProjectedEdgeQ::of_section((on, curve), (0.0, 4.0), true, ends, pt(1e-3), pt)
    };
    let edge = of(&wall, &rim).unwrap();
    assert!((edge.env.hi() - 1e-2).abs() < 1e-15, "{:?}", edge.env);
    let FramedQ::Conic { a, b, cuts, .. } = &edge.carrier else {
        panic!("{:?}", edge.carrier)
    };
    assert!((a[0].hi() - 5.0).abs() < 1e-14 && (b[1].hi() - 5.0).abs() < 1e-14);
    assert_eq!((cuts.len(), cuts[0], cuts[cuts.len() - 1]), (4, 0.0, 4.0));
    assert!(of(&round, &rim).is_none() && of(&wall, &ruling).is_none());
}
