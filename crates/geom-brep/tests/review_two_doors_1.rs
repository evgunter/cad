//! Review probes for the two-doors unit (PR 9104): what the blanket
//! named reads (`geom_core::scalar_map::Reads`) admit beside the two
//! doors.
//!
//! `Reads` is implemented for every record with a map, so each of its
//! reads (`read_brackets`, `point_values`, `bracket_middles`,
//! `lower_ends`, `certified_points`) is a way to a record at `f64` or at
//! `Interval`, whatever the record is.

use geom_brep::curve_face::{Along, Proposal};
use geom_brep::half_angle::{Bisected, Located};
use geom_core::scalar_map::{Included, Reads};
use geom_core::{Dual64, Interval, Point3, UnitVec3, Vec3};

/// A searched root's proposal at `f64`, read at `Interval`: the pair
/// `Proposal`'s own compile-fail pins exclude for the two doors
/// (`curve_face::cross`, "no other scalar's proposal reaches one").
fn a_proposal_widened(p: &Proposal<f64>) -> Proposal<Interval> {
    p.read_brackets()
}

/// An enclosure's proposal read at `f64`, by three reads.
fn a_proposal_narrowed(p: &Proposal<Interval>) -> [Proposal<f64>; 3] {
    [p.lower_ends(), p.bracket_middles(), p.point_values()]
}

/// A dual's proposal at `f64` by a read that is not the projection.
fn a_dual_proposal_read(p: &Proposal<Dual64>) -> Proposal<f64> {
    p.point_values()
}

/// The proof types a proposal holds, each "made only by a walk".
fn the_proofs_widened(
    a: &Along<f64>,
    b: &Bisected<f64>,
    l: &Located<f64>,
) -> (Along<Interval>, Bisected<Interval>, Located<Interval>) {
    (a.read_brackets(), b.read_brackets(), l.read_brackets())
}

/// **PROBE, green at the reviewed head, which is the defect**: a named
/// read carries a searched proposal and its proof types to another
/// scalar. This row compiles only while the reads admit them; when the
/// reads are closed to proof types it stops compiling and its four
/// functions become compile-fail pins.
#[test]
fn probe_a_named_read_carries_a_searched_proposal_to_another_scalar() {
    let _: fn(&Proposal<f64>) -> Proposal<Interval> = a_proposal_widened;
    let _: fn(&Proposal<Interval>) -> [Proposal<f64>; 3] = a_proposal_narrowed;
    let _: fn(&Proposal<Dual64>) -> Proposal<f64> = a_dual_proposal_read;
    let _ = the_proofs_widened;
}

/// **A direction at `Interval` has its middles**: `bracket_middles` is
/// "each number's bracket's middle" for every record with a map. Red at
/// the reviewed head: a direction's walk across witness kinds into `f64`
/// has no read, fails a debug assertion ("no read carries a direction
/// into a lane") and answers poison in a release build.
#[test]
fn a_direction_at_interval_reads_its_middles() {
    let d = UnitVec3::<f64>::exact_x().included::<Interval>();
    let middles = d.bracket_middles().get();
    assert_eq!((middles.x, middles.y, middles.z), (1.0, 0.0, 0.0));
}

/// **A line at `Interval` has its point values**. Red at the reviewed
/// head, as the row above.
#[test]
fn a_line_at_interval_reads_its_point_values() {
    let line =
        geom::Curve3::line(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x()).included::<Interval>();
    let read: geom::Curve3<f64> = line.point_values();
    let p = read.eval_at(0.5);
    assert_eq!((p.x, p.y, p.z), (0.5, 0.0, 0.0));
}

/// **A frame at `Interval` has its lower ends**. Red at the reviewed
/// head: a frame's walk across witness kinds into `f64` fails a debug
/// assertion ("no read carries a frame into a lane").
#[test]
fn a_frame_at_interval_reads_its_lower_ends() {
    let frame = geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
    .included::<Interval>();
    let read: geom::Frame<f64> = frame.lower_ends();
    assert!(read.axis().z.is_finite(), "the frame read is no poison");
}

/// **An approximating surface's projection keeps its description**: the
/// intent's distance and its base's net on the value channel bit for
/// bit, beside the fit that `geom`'s `approx_walks_as_its_payload`
/// evaluates. The target earns its certificate against this
/// description, so a projection that moved it would be certified as
/// another surface. Red with the walk dropping or moving `d`, or
/// walking the fit in the base's place.
#[test]
fn an_approximating_surfaces_projection_keeps_its_description() {
    use geom::{
        ApproxSurface, ApproxWindow, NurbsSurface, Surface, SurfaceDescription, SurfaceSpec,
    };
    use geom_core::KnotVector;
    use geom_core::scalar_map::MapScalar;
    use std::sync::Arc;
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let sheet = |z: f64| {
        NurbsSurface::new(
            knots(),
            knots(),
            vec![
                Point3::new(0.0, 0.0, z),
                Point3::new(0.0, 1.0, z),
                Point3::new(1.0, 0.0, z),
                Point3::new(1.0, 1.0, z + 0.125),
            ],
            vec![1.0; 4],
        )
        .unwrap()
    };
    let (base, fit) = (sheet(0.0), sheet(0.25));
    let source = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Offset {
            base: Arc::new(base.clone()),
            d: 0.25,
        },
        window: ApproxWindow::of(&fit),
        fit: fit.clone(),
    })));
    let dual: Surface<Dual64> =
        source.fixture_at(geom_core::lift::Stated(|x: f64| Dual64::new(x, 3.0)));
    let Surface::Approx(image) = dual.projected() else {
        panic!("an approximating surface projects to one");
    };
    let bits = |net: &NurbsSurface<f64>| -> Vec<u64> {
        net.control()
            .iter()
            .flat_map(|p| [p.x, p.y, p.z])
            .map(f64::to_bits)
            .collect()
    };
    let SurfaceDescription::Offset {
        base: image_base,
        d,
    } = image.description();
    assert_eq!(d.to_bits(), 0.25f64.to_bits(), "the intent's distance");
    assert_eq!(bits(image_base), bits(&base), "the intent's base");
    assert_eq!(bits(image.fit()), bits(&fit), "the fit");
    assert_eq!(image.window(), ApproxWindow::of(&fit), "the window");
}

/// **A wide number has no certified point**: `certified_points` reads
/// it NaN and `certified_points_whole` answers `None`, while the points
/// beside it are read. `geom_brep`'s chart-arm and window readers refuse
/// on that NaN. Red with the read answering a wide value's lower end
/// (a narrowing read that decides), which no row of `geom-core`, `geom`
/// or `geom-brep`'s per-PR set saw.
#[test]
fn a_wide_number_has_no_certified_point() {
    use geom_core::Real;
    let wide = Point3::new(
        Interval::from_bounds(1.0, 2.0),
        Interval::from_f64(0.5),
        Interval::from_f64(-3.0),
    );
    let read = wide.certified_points();
    assert!(
        read.x.is_nan(),
        "a wide coordinate reads NaN, got {}",
        read.x
    );
    assert_eq!((read.y, read.z), (0.5, -3.0), "the points beside it");
    assert!(wide.certified_points_whole().is_none(), "not whole");
}
