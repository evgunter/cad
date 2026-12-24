//! Review rows for the two-doors unit (PR 9104): what the named reads
//! (`geom_core::scalar_map::Reads`) admit beside the two doors.
//!
//! `Reads` is opt-in per record: geometry names itself, and no proof
//! type or certificate-bearing record does. A record holding a direction
//! or a frame has its brackets read, and an `f64` shadow only at a point
//! scalar.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]

use geom_core::scalar_map::{Included, Reads};
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point3, UnitVec3, Vec3};

// The probe `probe_a_named_read_carries_a_searched_proposal_to_another_scalar`
// is now compile-fail pins on `Proposal`'s map (`curve_face::cross`): no
// proof type opts in to the named reads.
//
// The three rows that read a direction, a line and a frame at `Interval`
// into `f64` (`a_direction_at_interval_reads_its_middles`,
// `a_line_at_interval_reads_its_point_values`,
// `a_frame_at_interval_reads_its_lower_ends`) are compile-fail pins too
// (`geom_core::scalar_map::Reads`, `geom`'s `scalar_lift`): a record that
// holds a direction or a frame has no `f64` shadow read. The rows below
// pin the read it has, at a point scalar only.

/// **A direction, a line and a frame at `Interval` have no `f64` shadow,
/// and say so**: the point-scalar read refuses, typed, where the
/// shadow read does not compile; their brackets are read.
#[test]
fn a_direction_a_line_and_a_frame_at_interval_refuse_a_shadow() {
    let d = UnitVec3::<f64>::exact_x().included::<Interval>();
    assert!(d.lower_ends_at_a_point().is_none(), "a direction");
    assert!(d.certified_points_at_a_point().is_none(), "a direction");
    assert_eq!(d.read_brackets().get().x.lo(), 1.0, "its brackets");
    let line =
        geom::Curve3::line(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x()).included::<Interval>();
    assert!(line.lower_ends_at_a_point().is_none(), "a line");
    assert!(
        line.stated_lower_ends().is_none(),
        "a line's stated carrier"
    );
    let frame = geom::Frame::new(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
    .included::<Interval>();
    assert!(frame.lower_ends_at_a_point().is_none(), "a frame");
}

/// **At a point scalar the same reads answer the record itself**, bit
/// for bit: a line at `f64` and at a dual.
#[test]
fn a_line_at_a_point_scalar_reads_itself() {
    let line = geom::Curve3::line(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x());
    let read = line.lower_ends_at_a_point().expect("a point scalar");
    let p = read.eval_at(0.5);
    assert_eq!((p.x, p.y, p.z), (0.5, 0.0, 0.0));
    let stated = line.stated_lower_ends().expect("a stated line");
    assert_eq!(stated.eval_at(0.5).x, 0.5);
    let dual: geom::Curve3<geom_core::Dual64> =
        line.fixture_at(geom_core::lift::Stated(|x: f64| {
            geom_core::Dual64::new(x, 1.0)
        }));
    let read = dual.lower_ends_at_a_point().expect("a point scalar");
    assert_eq!(read.eval_at(0.5).x, 0.5);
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
    use geom_core::scalar_map::MapScalar;
    use geom_core::{Dual64, KnotVector};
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
    } = image.description()
    else {
        panic!("an offset describes this surface")
    };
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

/// A record of this crate's own that holds three proof types and opts in
/// to the named reads.
#[derive(geom_core::MapScalar)]
struct Wrapped<T: geom_core::Real>(
    geom_brep::half_angle::Bisected<T>,
    geom_brep::half_angle::Located<T>,
    geom_brep::curve_face::Along<T>,
);

impl<T: geom_core::Real> Reads<T> for Wrapped<T> {}

/// The proofs of a wrapper at `f64`, at `Interval`.
fn the_wrapped_proofs_widened(w: &Wrapped<f64>) -> Wrapped<Interval> {
    w.read_brackets()
}

/// **PROBE, green at the delta's head, which is what is left open**:
/// `Reads` is opt-in per record but asks nothing of a record's fields,
/// and the proof types keep the map the projection needs. So a record
/// outside `geom-brep` that holds a `Bisected`, a `Located` and an
/// `Along` derives the map, names itself to `Reads`, and its bracket
/// read hands back each proof at `Interval`. It stops compiling when a
/// derived record's read asks each field for the read too, the bound
/// `work/boxfinish/a-wrapper-record-carries-a-proof-type-through-the-named-reads.md`
/// asks for. Kept as a pin of today's behaviour: when it stops
/// compiling, its three functions become `compile_fail` pins.
#[test]
fn probe_a_wrapper_carries_a_proof_type_through_the_bracket_read() {
    let _: fn(&Wrapped<f64>) -> Wrapped<Interval> = the_wrapped_proofs_widened;
}
