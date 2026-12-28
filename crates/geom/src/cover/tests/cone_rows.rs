//! **A cone's surface and a piece beside a meridian line, in closed form.**
use super::super::{Around, Cover, CoverSpan, MeridianLine, ParamWindow, Rulings};
use super::{TAU, across, ipt, iv, ivec, point, unit, unit_at};
use crate::{ConeSlope, Conic as _, Ellipse, Frame, Line};
use core::f64::consts::PI;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, Real as _, Vec3};
use test_utils::fuzz;

/// The line of slope `slope` about the `z` axis.
fn line(slope: f64) -> Around<f64> {
    let axis = Line {
        origin: Point3::origin(),
        dir: unit_at(Vec3::unit_z()),
    };
    Around::Meridian(MeridianLine::of_slope(axis, slope))
}

fn near((a, b): (f64, f64), (c, d): (f64, f64), what: &str) {
    assert!(
        (a - c).abs() < 1e-14 && (b - d).abs() < 1e-14,
        "{what}: ({a}, {b}), not ({c}, {d})"
    );
}

/// **A piece whose axis is not the line's reads how far it is shifted and
/// how far it is tilted**: a wall and a cone about an axis 0.3 beside the
/// line's, and a thin wall about one square to it through its origin, whose
/// top and bottom stand on the line's axis, 0.5 along it, and whose side
/// stands 0.5 off it.
///
/// *Breaks if* the shift between the axes, or any of the three terms of
/// their tilt, is dropped.
#[test]
fn a_piece_beside_the_lines_axis_reads_its_shift_and_its_tilt() {
    let beside = Frame::new(Point3::new(0.3, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
    let up = |h: f64| beside.origin() + Vec3::unit_z() * h;
    // Radius in [0.7, 1.3] at every height of [0, 1].
    let within = Cover::segment(up(0.0), up(1.0)).unwrap();
    let wall = Cover::wall(&beside, 1.0, &within).unwrap();
    let expected = (0.7 * 0.8 - 0.6, 1.3 * 0.8);
    near(wall.range_about(&line(0.75)), expected, "a wall");
    // Radius 2h -+ 0.3 over the heights [1, 2].
    let along = ParamWindow::new(5f64.sqrt(), 2.0 * 5f64.sqrt());
    let cone = Cover::cone_between(&beside, ConeSlope::fixture(2.0), along).unwrap();
    let expected = (1.7 * 0.8 - 0.6, 4.3 * 0.8 - 1.2);
    near(cone.range_about(&line(0.75)), expected, "a cone");
    let square = Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_y());
    let thin = Cover::segment(Point3::new(-0.01, 0.0, 0.0), Point3::new(0.01, 0.0, 0.0)).unwrap();
    let wall = Cover::wall(&square, 0.5, &thin).unwrap();
    let (lo, hi) = wall.range_about(&line(0.75));
    assert!(
        lo <= -0.3 && 0.5 <= hi + 1e-15,
        "a wall square to the line: ({lo}, {hi})"
    );
}

/// **A cone's surface runs between its boundary's feet**: the points of two
/// rims, a ruling and the apex, each moved `d` off the cone square to it,
/// have their feet where they had them, so the cover's nearest and farthest
/// off the axis stay to a rounding at every slope, a cone 1e-7 off a plane
/// and one 1e-7 off its axis among them.
///
/// *Breaks if* a rim's height is multiplied by the slope, or its radius
/// divided by it, or if a ruling from the apex, whose end rounds past it, is
/// read on both nappes.
#[test]
fn a_cones_surface_runs_between_its_boundarys_feet() {
    let apex = Point3::new(0.5, -1.0, 2.0);
    for nappe in [1.0, -1.0] {
        let frame = Frame::new(apex, Vec3::unit_z(), Vec3::unit_x());
        for slope in [1e-7_f64, 1e-6, 0.1, 1.0, 34.0, 1e4, 1e6, 1e7] {
            for off in [0.0, 1e-9, -1e-9, 1e-6, -1e-6] {
                let cos = 1.0 / (1.0 + slope * slope).sqrt();
                let sin = slope * cos;
                // Height and radius of the point `s` along a ruling, moved.
                let at = |s: f64| (nappe * (s * cos - off * sin), s * sin + off * cos);
                let rim = |s: f64| {
                    let (h, rho) = at(s);
                    let circle =
                        Frame::new(apex + Vec3::unit_z() * h, Vec3::unit_z(), Vec3::unit_x());
                    Cover::arc(&circle, (rho, rho), ParamWindow::new(0.0, TAU)).unwrap()
                };
                let on = |s: f64| {
                    let (h, rho) = at(s);
                    apex + Vec3::unit_z() * h + Vec3::unit_x() * rho
                };
                let axis = Around::Line(Line {
                    origin: apex,
                    dir: unit_at(Vec3::unit_z()),
                });
                let read = |boundary: &Cover<f64>| {
                    Cover::cone(&frame, ConeSlope::fixture(slope), boundary)
                        .unwrap()
                        .range_about(&axis)
                };
                let label = format!("nappe {nappe}, slope {slope}, off {off}");
                let close = |(a, b): (f64, f64), (c, d): (f64, f64)| {
                    // The rims' heights over the apex, on their nappe. A rim
                    // across the apex's height has its foot on the other
                    // nappe, as near; between a rim on each the cover
                    // reaches the axis.
                    let (one, two) = (at(1.0).0 * nappe, at(2.0).0 * nappe);
                    let c = if one * two > 0.0 { c } else { 0.0 };
                    let across = 2.0 * off.abs() * sin * cos;
                    let across = if one <= 0.0 { across } else { 0.0 };
                    let slack = 1e-15 + 1e-14 * sin + across;
                    assert!(
                        (a - c).abs() <= slack && (b - d).abs() <= slack,
                        "{label}: ({a}, {b}), not ({c}, {d})"
                    );
                };
                let band = rim(1.0).hull(rim(2.0));
                close(read(&band), (sin, 2.0 * sin));
                let ruling = Cover::segment(on(1.0), on(2.0)).unwrap();
                close(read(&ruling), (sin, 2.0 * sin));
                let sector = Cover::segment(apex, on(2.0)).unwrap();
                close(read(&sector), (0.0, 2.0 * sin));
                let past = apex - Vec3::unit_z() * (nappe * 1e-16);
                let sector = Cover::segment(past, on(2.0)).unwrap();
                let (_, far) = read(&sector);
                assert!(
                    far <= 2.0 * sin + 1e-12,
                    "{label}: {far} from past the apex"
                );
                let cover = Cover::cone(&frame, ConeSlope::fixture(slope), &sector).unwrap();
                let (lo, hi) = cover.range_along(apex, Vec3::unit_z() * nappe);
                // A point moved past the axis has its foot on the ruling
                // across it.
                let across = 2.0 * off.abs() * sin;
                assert!(
                    -1e-15 - across <= lo && hi <= 2.0 * cos + across + 1e-12,
                    "{label}: heights {lo} to {hi}"
                );
            }
        }
    }
}

/// **A box whose points stand on both sides of the apex is read on both
/// nappes**, and one at the apex's own height too.
///
/// *Breaks if* the nappe is guessed where the height does not decide it.
#[test]
fn a_boundary_about_the_apex_is_read_on_both_nappes() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let p = Point3::new;
    for points in [
        vec![p(1.0, 0.0, 1.0), p(-1.0, 0.0, -1.0)],
        vec![p(2.0, 0.0, 0.0)],
    ] {
        let cover = Cover::cone(
            &frame,
            ConeSlope::fixture(1.0),
            &Cover::points(points).unwrap(),
        )
        .unwrap();
        let (lo, hi) = cover.range_along(Point3::origin(), Vec3::unit_z());
        assert!(
            (lo + 1.0).abs() < 1e-15 && (hi - 1.0).abs() < 1e-15,
            "heights {lo} to {hi}"
        );
    }
}

/// **A cone cut askew runs from its rim's least radius to its greatest**, at
/// every slope, however far the cut leans toward the rulings, and with the
/// rim held at its centre or at its lowest point: the radii are `1/(1 + e)`
/// and `1/(1 − e)` for a lean `e` times the ruling's. The half of the rim
/// above its middle runs from the middle's radius, 1. A rim moved 1e-6 along
/// the axis or across it is off the cone, and the bound still comes no
/// farther from the axis than its nearest foot.
///
/// *Breaks if* the rim's distance off the axis is bounded with no regard to
/// the cone it lies on, or if how far it stands off the cone is dropped.
#[test]
fn a_cone_cut_askew_runs_from_its_rims_least_radius() {
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let axis = Around::Line(Line {
        origin: Point3::origin(),
        dir: unit_at(Vec3::unit_z()),
    });
    let size = geom_core::Size::fixture;
    for slope in [1e-3f64, 0.3, 1.0, 3.0, 1e3] {
        let (sin, cos) = ConeSlope::fixture(slope).sin_cos();
        for e in [0.1, 0.5, 0.9] {
            let lean = e / slope;
            let n = (1.0 + lean * lean).sqrt();
            let (x1, x2) = (1.0 / (1.0 - e), -1.0 / (1.0 + e));
            let on = |x: f64| Point3::new(x, 0.0, lean * x + 1.0 / slope);
            let xc = 0.5 * (x1 + x2);
            let (a, b) = (
                0.5 * (x1 - x2) * n,
                ((1.0 + e * xc).powi(2) - xc * xc).sqrt(),
            );
            // Toward the lowest point, which both are held from.
            let toward = Vec3::new(-1.0 / n, 0.0, -lean / n);
            let normal = Vec3::new(-lean / n, 0.0, 1.0 / n);
            for by in [
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::unit_z() * 1e-6,
                Vec3::unit_z() * -1e-6,
                Vec3::unit_x() * 1e-6,
                Vec3::unit_x() * -1e-6,
            ] {
                let centred =
                    Ellipse::new(Frame::new(on(xc) + by, normal, toward), size(a), size(b));
                let anchored = Ellipse::anchored(on(x2) + by, normal, toward, size(a), size(b));
                for (held, rim) in [("centre", centred), ("lowest", anchored)] {
                    // The rim whole, and its part above its middle.
                    let half = ParamWindow::new(0.5 * PI, 1.5 * PI);
                    for (part, span, least) in [
                        ("whole", CoverSpan::Whole, 1.0 / (1.0 + e)),
                        ("upper", half.into(), 1.0 + e * xc),
                    ] {
                        let label = format!("slope {slope}, e {e}, by {by:?}, {held}, {part}");
                        let boundary = rim.cover_over(span).unwrap();
                        let cover =
                            Cover::cone(&frame, ConeSlope::fixture(slope), &boundary).unwrap();
                        let (near, far) = cover.range_about(&axis);
                        if by.norm() == 0.0 {
                            let slack = 1e-11 / (1.0 - e);
                            assert!((near - least).abs() < slack, "{label}: least {near}");
                            assert!(far >= x1 - slack, "{label}: greatest {far}");
                            if held == "centre" {
                                assert!((far - x1).abs() < slack, "{label}: greatest {far}");
                            }
                        }
                        let (t0, t1) = span.ends();
                        for i in 0..=64 {
                            let p = rim.point_at(t0 + (t1 - t0) * f64::from(i) / 64.0);
                            let foot = (p.z * cos + p.x.hypot(p.y) * sin) * sin;
                            assert!(
                                near <= foot + 1e-13 && foot <= far + 1e-13,
                                "{label}: a foot {foot} off the axis, in [{near}, {far}]"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// **A steep cone's rim reads no farther off the axis than it comes**, to a
/// rounding of its own size, against its points as enclosed at `Interval`:
/// rims cut askew of cones of slope 1e2 to 1e9, wherever the cone stands and
/// points, held at their centre or at their lowest point.
///
/// *Breaks if* the rim's height is multiplied by the slope with its rounding
/// uncharged.
#[test]
fn a_steep_cones_rim_reads_no_farther_off_the_axis_than_it_comes() {
    let mut r = fuzz::start("cover::cone_rows::steep_rim");
    let size = |x: f64| geom_core::Size::new(x).unwrap();
    for case in 0..fuzz::scaled(400) {
        let slope = 10f64.powf(r.range(2.0, 9.0));
        let away = [1e-3, 1.0, 10.0][case % 3];
        let axis = unit(&mut r);
        let u = across(axis, &mut r);
        let frame = Frame::new(point(&mut r, away), axis, u);
        // The rim leans `e` of the way to the rulings, its least radius `r0`.
        let (e, r0) = (r.range(0.0, 0.8), r.range(0.1, 1.0));
        let lean = e / slope;
        let n = (1.0 + lean * lean).sqrt();
        let (x1, x2) = (r0 * (1.0 + e) / (1.0 - e), -r0);
        let xc = 0.5 * (x1 + x2);
        let centre = frame.origin() + u * xc + axis * (lean * xc + r0 * (1.0 + e) / slope);
        let toward = u * (-1.0 / n) - axis * (lean / n);
        let normal = u * (-lean / n) + axis * (1.0 / n);
        let (a, b) = (0.5 * (x1 - x2) * n, r0 * ((1.0 + e) / (1.0 - e)).sqrt());
        let rim = if r.unit() < 0.5 {
            Ellipse::new(Frame::new(centre, normal, toward), size(a), size(b))
        } else {
            Ellipse::anchored(centre + toward * a, normal, toward, size(a), size(b))
        };
        let rulings = Rulings::of(&frame, ConeSlope::fixture(slope));
        let line = rulings.axis;
        let heights = rim
            .cover_over(CoverSpan::Whole)
            .unwrap()
            .range_along(line.origin, line.dir.get());
        let near = rulings.least_off(&rim.position(), CoverSpan::Whole, heights);
        let lifted = match crate::Curve3::Ellipse(rim)
            .fixture_at(geom_core::lift::Stated(Interval::from_f64))
        {
            crate::Curve3::Ellipse(rim) => rim,
            _ => unreachable!(),
        };
        let d = ivec(line.dir.get());
        // The end the rim is held toward, its lowest, is the nearest.
        let least = (0..=16)
            .map(|i| {
                let p = lifted.point_at(iv(TAU * f64::from(i) / 16.0));
                ((p - ipt(line.origin)).cross(d).norm() / d.norm()).hi()
            })
            .fold(f64::INFINITY, f64::min);
        // The least of the squares is rounded at the rim's and the
        // apex's size.
        assert!(
            near - least <= 4e-15 * (1.0 + away + a),
            "case {case}, slope {slope:e}: {near} past {least} by {:e}; {}",
            near - least,
            fuzz::replay()
        );
    }
}
