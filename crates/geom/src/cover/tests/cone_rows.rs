//! **A cone's surface and a piece beside a meridian line, in closed form.**
use super::super::{Around, Cover, MeridianLine, ParamWindow};
use super::{TAU, unit_at};
use crate::{Frame, Line};
use geom_core::{Point3, Vec3};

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
    let cone = Cover::cone_between(&beside, 2f64.atan(), along).unwrap();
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
/// off the axis stay to a rounding at every slope, a cone 1e-6 off a plane
/// and one 1e-6 off its axis among them.
///
/// *Breaks if* a rim's height is multiplied by the slope, or its radius
/// divided by it, or if a ruling from the apex, whose end rounds past it, is
/// read on both nappes.
#[test]
fn a_cones_surface_runs_between_its_boundarys_feet() {
    let apex = Point3::new(0.5, -1.0, 2.0);
    for nappe in [1.0, -1.0] {
        let frame = Frame::new(apex, Vec3::unit_z(), Vec3::unit_x());
        for slope in [1e-6_f64, 0.1, 1.0, 34.0, 1e4, 1e6] {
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
                    Cover::cone(&frame, slope.atan(), boundary)
                        .unwrap()
                        .range_about(&axis)
                };
                let label = format!("nappe {nappe}, slope {slope}, off {off}");
                let close = |(a, b): (f64, f64), (c, d): (f64, f64)| {
                    let slack = 1e-15 + 1e-14 * sin;
                    // A rim moved to the apex's height or past it stands on
                    // neither nappe: the cover then reaches the axis.
                    let c = if at(1.0).0 * nappe > 0.0 { c } else { 0.0 };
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
                    far <= 2.0 * sin + 1e-13,
                    "{label}: {far} from past the apex"
                );
                let cover = Cover::cone(&frame, slope.atan(), &sector).unwrap();
                let (lo, hi) = cover.range_along(apex, Vec3::unit_z() * nappe);
                assert!(
                    -1e-15 <= lo && hi <= 2.0 * cos + 1e-13,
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
        let cover = Cover::cone(&frame, 1f64.atan(), &Cover::points(points).unwrap()).unwrap();
        let (lo, hi) = cover.range_along(Point3::origin(), Vec3::unit_z());
        assert!(
            (lo + 1.0).abs() < 1e-15 && (hi - 1.0).abs() < 1e-15,
            "heights {lo} to {hi}"
        );
    }
}
