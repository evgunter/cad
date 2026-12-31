//! **An edge off its spline wall ends as its incidence read, whichever
//! lane refuses it** (D3, D4 ¶1 (iv)). The spline lanes read a carrier
//! against a spline wall through an image of it, by upper bounds, and
//! their own refusals end as a limit of the kernel ("loosen the
//! tolerance"). The edge door reads the carrier's distance from the wall
//! where a lane refuses: past the band the edge is off its wall, the
//! kernel's defect at a build and the damaged file at the import door,
//! whatever the file's coincidence distance; in band it ends in the lever
//! that moves the geometry.
//!
//! Each row states one edge on a pair with a spline wall, its carrier a
//! distance `off` outside the wall and on the pair's other surface, so the
//! wall alone refuses it. Every lane of the door has a row: the plane pair
//! (`Intersection`), a cylinder's pair, two spline walls', `OnPair` over a
//! net and over an arc, with the wall's image derived and stated, and a
//! shared row. Read at `f64` and at `Interval`, with the wall's key the
//! lower of the pair's and the higher.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::shared::fixture::{kv1, quarter_cylinder_wall, segment, transverse_plane};
use crate::shared::surf::table;
use crate::shared::tol::{band, eps};
use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::recourse::{INCIDENCE_UNSHOWN, Reading};
use geom_brep::{
    CertCheck, CertifyError, CurveSelector, EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec,
    IncidenceRead, NurbsLane, Pcurve, PcurveCache, PlaneNurbsRefusal, RowRefusal, SharedRow,
    SplineChartRead, SsiLimb, StatedImage, Structural, SurfaceKey, SurfaceMiss, SurfacePair,
    pick_arc_rim,
};
use geom_core::lift::Embed;
use geom_core::{
    CertifiedBounds, Certifies, Decide, FileCoincidence, Interval, Point3, Real, Vec3,
};

const QUARTER: f64 = core::f64::consts::FRAC_PI_2;

/// The unit quarter cylinder `x² + y² = 1`, `z ∈ [0, 1]`.
fn wall() -> Surface<f64> {
    Surface::Nurbs(Arc::new(quarter_cylinder_wall()))
}

/// The plane through the origin with normal `n`.
fn plane(n: Vec3<f64>, u: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), n, u),
    }
}

/// The wall's ruling at 45°, moved `off` out along its radius.
fn slant(off: f64) -> Curve3<f64> {
    let r = (1.0 + off) * core::f64::consts::FRAC_1_SQRT_2;
    let at = |z| Point3::new(r, r, z);
    Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))))
}

/// The wall's ruling at `y = 0`, moved `off` out along `x`.
fn ruling(off: f64) -> Curve3<f64> {
    let at = |z| Point3::new(1.0 + off, 0.0, z);
    Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))))
}

/// The wall's rim at `z = 0`, its radius `off` more than the wall's.
fn rim(off: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0 + off),
        Vec3::unit_x(),
    )
}

/// The flat patch over the unit square, its corners `p`'s.
fn flat(p: impl Fn(f64, f64) -> Point3<f64>) -> Surface<f64> {
    let control = vec![p(0.0, 0.0), p(0.0, 1.0), p(1.0, 0.0), p(1.0, 1.0)];
    let net = NurbsSurface::new(kv1(), kv1(), control, vec![1.0; 4]).unwrap();
    Surface::Nurbs(Arc::new(net))
}

/// The quarter annulus `r ∈ [1, 2]` in `z = 0`: its `v = 0` row is the
/// wall's rim.
fn annulus() -> Surface<f64> {
    let wall = quarter_cylinder_wall();
    let net = wall.map_points_indexed(|i, p| {
        let r = if i % 2 == 0 { 1.0 } else { 2.0 };
        Point3::new(r * p.x, r * p.y, 0.0)
    });
    Surface::Nurbs(Arc::new(net))
}

/// How an edge is stated on its pair.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Form {
    /// The pair's crossing, picked by a witness point.
    Crossing,
    /// On both, the wall's image derived.
    OnPair,
    /// On both, the wall's image stated: the true rim's.
    OnPairStated,
    /// One row of both walls' charts: the true rim's.
    SharedRow,
}

/// Which surface of a pair has the lower key, and is so read first.
const ORDERS: [Order; 2] = [Order::Stated, Order::Swapped];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Order {
    Stated,
    Swapped,
}

/// The pair's keys, in the order it is stated, and their lookup.
fn keyed<T: Decide>(
    [a, b]: [Surface<T>; 2],
    order: Order,
) -> (
    [SurfaceKey; 2],
    impl Fn(SurfaceKey) -> Result<Surface<T>, SurfaceMiss>,
) {
    let (keys, lookup) = table(match order {
        Order::Stated => vec![a, b],
        Order::Swapped => vec![b, a],
    });
    let keys = match order {
        Order::Stated => [keys[0], keys[1]],
        Order::Swapped => [keys[1], keys[0]],
    };
    (keys, lookup)
}

/// `carrier` over `[0, end]`, stated as `form` on `pair`, whose second
/// surface is [`wall`], through the edge door at `T`.
fn door<T: Certifies + CertifiedBounds>(
    (form, order): (Form, Order),
    pair: [Surface<f64>; 2],
    carrier: &Curve3<f64>,
    end: f64,
) -> Result<EdgeCurve<T>, CertifyError> {
    let f = T::from_f64;
    let pair = pair.map(|s| s.fixture_at(Embed));
    let carrier: Curve3<T> = carrier.fixture_at(Embed);
    let row = |s: &Surface<T>| {
        pick_arc_rim(&rim(0.0).fixture_at(Embed), (f(0.0), f(end)), s, band())
            .expect("the pick decides")
            .expect("the rim is a row of the wall")
    };
    let (keys, lookup) = keyed(pair.clone(), order);
    let named = SurfacePair::new(keys[0], keys[1]);
    let crossing = |selector| EdgeDescriptionSpec::Intersection {
        pair: named,
        selector,
    };
    let (mid, ends) = (f(0.5 * end), [f(0.0), f(end)].map(|t| carrier.eval(t)));
    let description = match form {
        Form::Crossing => crossing(CurveSelector::Witness(carrier.eval(mid))),
        Form::OnPair | Form::OnPairStated => EdgeDescriptionSpec::on_pair(named),
        Form::SharedRow => crossing(CurveSelector::Structural(Structural::SharedRow(
            SharedRow::new(named, (keys[0], row(&pair[0])), (keys[1], row(&pair[1])))
                .expect("two rows make a shared row"),
        ))),
    };
    let stated = (form == Form::OnPairStated).then(|| StatedImage {
        surface: keys[1],
        pcurve: row(&pair[1]),
    });
    EdgeCurve::certify_stated(
        EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: f(0.0),
            param_end: f(end),
        },
        ends[0],
        ends[1],
        lookup,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(f(1.0))),
        band(),
        NurbsLane::certified(),
        stated.as_ref(),
    )
}

/// The lanes: a name, the form, the other surface at a carrier `off` the
/// wall, the carrier and its end.
type Lane = (
    &'static str,
    Form,
    fn(f64) -> Surface<f64>,
    fn(f64) -> Curve3<f64>,
    f64,
);

const LANES: [Lane; 7] = [
    (
        "a plane's crossing",
        Form::Crossing,
        |_| transverse_plane(),
        ruling,
        1.0,
    ),
    // The cylinder of radius 1/2 whose axis stands beside the ruling, which
    // it crosses the wall along squarely.
    ("a cylinder's crossing", Form::Crossing, beside, ruling, 1.0),
    (
        "two spline walls' crossing",
        Form::Crossing,
        |_| fin(),
        slant,
        1.0,
    ),
    (
        "a net on a pair",
        Form::OnPair,
        |_| transverse_plane(),
        ruling,
        1.0,
    ),
    ("an arc on a pair", Form::OnPair, |_| cap(), rim, QUARTER),
    (
        "a stated arc on a pair",
        Form::OnPairStated,
        |_| cap(),
        rim,
        QUARTER,
    ),
    ("a shared row", Form::SharedRow, |_| annulus(), rim, QUARTER),
];

fn cap() -> Surface<f64> {
    plane(Vec3::new(0.0, 0.0, -1.0), Vec3::unit_x())
}

/// The flat patch through the `z` axis at 45°, `r ∈ [1/2, 3/2]`, past the
/// wall's ends in `z`.
fn fin() -> Surface<f64> {
    flat(|a, b| {
        let r = (0.5 + a) * core::f64::consts::FRAC_1_SQRT_2;
        Point3::new(r, r, 3.0 * b - 1.0)
    })
}

fn beside(off: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(1.0 + off, 0.5, 0.0),
            Vec3::unit_z(),
            Vec3::unit_x(),
        ),
        radius: geom::Radius::fixture_at(0.5, geom_core::Tol::witness()),
    }
}

/// What the door's refusal reads and how it ends, at each door.
fn ends_as_its_read(what: &str, refusal: &CertifyError, in_band: bool) {
    match refusal.incidence_read() {
        Some(IncidenceRead::Undecided(_)) if in_band => {}
        Some(IncidenceRead::Off(_)) if !in_band => {}
        _ => panic!("{what}: {refusal:?}"),
    }
    assert_eq!(
        refusal.decision().map(|(check, _)| check),
        Some(CertCheck::ChartIncidence),
        "{what}"
    );
    let build = refusal.ending(Reading::Build).unwrap();
    let rest = refusal.ending(Reading::AtRest).unwrap();
    let import = |eps_in| refusal.ending(FileCoincidence::new(eps_in)).unwrap();
    if in_band {
        for text in [&build, &rest] {
            assert!(text.contains(INCIDENCE_UNSHOWN.lever), "{what}: {text}");
            assert!(!text.contains("loosen"), "{what}: {text}");
        }
    } else {
        assert_eq!(build, geom_core::KERNEL_DEFECT_ENDING, "{what}");
        assert_eq!(rest, geom_core::KERNEL_OR_FILE_DEFECT_ENDING, "{what}");
        // A coincidence distance under the miss and one past it.
        for eps_in in [2.0 * eps(), 10.0] {
            assert_eq!(import(eps_in), geom_core::DAMAGED_FILE_ENDING, "{what}");
        }
    }
}

fn every_lane<T: Certifies + CertifiedBounds>() {
    let b = band();
    for ((what, form, other, carrier, end), order) in LANES
        .into_iter()
        .flat_map(|lane| ORDERS.map(|order| (lane, order)))
    {
        let at = |off: f64| door::<T>((form, order), [other(off), wall()], &carrier(off), end);
        at(0.0).unwrap_or_else(|e| panic!("{what}: on its wall it certifies: {e:?}"));
        for (off, in_band) in [
            (0.5 * (b.zero() + b.escalate()), true),
            (1.01 * b.escalate(), false),
            (1e3 * eps(), false),
            (0.1, false),
        ] {
            let what = format!("{what}, {order:?}, {off:e} off, at {}", T::NAME);
            let refusal = at(off).expect_err(&what);
            ends_as_its_read(&what, &refusal, in_band);
        }
    }
}

#[test]
fn an_edge_off_its_spline_wall_ends_as_its_incidence_read_at_f64() {
    every_lane::<f64>();
}

#[test]
fn an_edge_off_its_spline_wall_ends_as_its_incidence_read_at_interval() {
    every_lane::<Interval>();
}

/// A distance in the band, between its zero and its escalation.
fn in_band() -> f64 {
    let b = band();
    0.5 * (b.zero() + b.escalate())
}

/// **A miss of the plane ends the edge, though the carrier is in band of
/// the wall**: a ruling a millimetre beside the plane, by the limb that
/// measured it, and a rim half a metre above it, whose limb speaks of the
/// wall, by the plane's incidence read.
#[test]
fn a_wall_in_band_does_not_hide_a_miss_of_the_plane() {
    let (side, out) = (1e-3_f64, in_band());
    let x = (1.0 - side * side).sqrt() + out;
    let at = |z| Point3::new(x, side, z);
    let beside = Curve3::Nurbs(Arc::new(segment(at(0.0), at(1.0))));
    let above = Curve3::circle(
        Point3::new(0.0, 0.0, 0.5),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0 + out),
        Vec3::unit_x(),
    );
    for order in ORDERS {
        let crossing = (Form::Crossing, order);
        let refusal = door::<f64>(crossing, [transverse_plane(), wall()], &beside, 1.0)
            .expect_err("the ruling is off the plane");
        assert!(
            matches!(
                refusal,
                CertifyError::PlaneNurbs(PlaneNurbsRefusal::Limb {
                    limb: SsiLimb::OnLocus,
                    ..
                })
            ),
            "{order:?}: {refusal:?}"
        );
        let on_pair = (Form::OnPair, order);
        let refusal = door::<f64>(on_pair, [cap(), wall()], &above, QUARTER)
            .expect_err("the rim is off the plane");
        ends_as_its_read(&format!("{order:?}"), &refusal, false);
    }
}

/// **A partner that does not show the edge off does not end it**: a short arc
/// in band of the wall, along a ruling of a cone from a ninth of its length
/// past the apex, and 0.9 `ε` off it at its far end. Its circle is far off that
/// cone over the turn. The bound of the arc is past the band and shows
/// nothing, since it divides the far end's form by the near end's lever. The
/// edge ends as the wall reads it, and not as off its partner.
#[test]
fn a_partner_whose_bound_is_loose_does_not_hide_a_wall_in_band() {
    let out = in_band();
    // Its normal there stands at 45° to the wall's, so its arc's rise off
    // the ruling, `t²/2`, is off the cone by that over `√2`.
    let end = (1.8 * core::f64::consts::SQRT_2 * eps()).sqrt();
    let diagonal = core::f64::consts::FRAC_1_SQRT_2;
    let cone = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            Point3::new(1.0 + out, -end / 9.0, 0.0),
            Vec3::new(-0.5, diagonal, 0.5),
            Vec3::new(diagonal, 0.0, diagonal),
        ),
        geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
    ));
    let read = geom_brep::read_incidence(&rim(out), 0.0, end, &cone, band());
    let read = read.expect_err("the bound is loose");
    assert!(
        matches!(IncidenceRead::of(&read), Some(IncidenceRead::Undecided(_))),
        "{read:?}"
    );
    for order in ORDERS {
        let crossing = (Form::Crossing, order);
        let refusal = door::<f64>(crossing, [cone.clone(), wall()], &rim(out), end)
            .expect_err("the arc is in band of the wall");
        ends_as_its_read(&format!("{order:?}"), &refusal, true);
    }
}

/// **A net that leaves the wall only past the edge's end is on the wall
/// where the edge is**, and the lane, which proves over the whole net, says
/// so of the net.
#[test]
fn a_net_off_its_wall_past_the_edge_keeps_the_lanes_refusal() {
    let knots = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
    let bent = vec![
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.5),
        Point3::new(1.1, 0.0, 1.0),
    ];
    let bent = Curve3::Nurbs(Arc::new(
        NurbsCurve3::new(knots, bent, vec![1.0; 3]).unwrap(),
    ));
    for order in ORDERS {
        let on_plane = [transverse_plane(), wall()];
        let refusal = door::<f64>((Form::Crossing, order), on_plane, &bent, 0.5)
            .expect_err("the lane proves over the whole net");
        assert!(refusal.incidence_read().is_none(), "{refusal:?}");
    }
}

/// `carrier` over the quarter turn, a shared row of `pair` by `images`.
fn shared(
    pair: [Surface<f64>; 2],
    images: [Pcurve<f64>; 2],
    carrier: &Curve3<f64>,
    order: Order,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let (keys, lookup) = keyed(pair, order);
    let named = SurfacePair::new(keys[0], keys[1]);
    let [a, b] = images;
    let row = SharedRow::new(named, (keys[0], a), (keys[1], b)).expect("two rows");
    EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: named,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            },
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: 0.0,
            param_end: QUARTER,
        },
        carrier.eval(0.0),
        carrier.eval(QUARTER),
        lookup,
        geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
        band(),
        NurbsLane::certified(),
    )
}

/// `spline`'s net moved by `by`.
fn moved(spline: &Surface<f64>, by: Vec3<f64>) -> Surface<f64> {
    let net = spline.spline_chart().expect("a spline wall");
    Surface::Nurbs(Arc::new(net.map_points_indexed(|_, p| p + by)))
}

/// `wall`'s row image of `carrier` over the quarter turn.
fn row(carrier: &Curve3<f64>, wall: &Surface<f64>) -> Pcurve<f64> {
    pick_arc_rim(carrier, (0.0, QUARTER), wall, band())
        .expect("the pick decides")
        .expect("a row of the wall")
}

/// **A shared row is judged by both its walls, whichever is read first.**
/// The first wall states a wrong image, its far row, a metre from the rim:
/// that ends the edge where the second wall holds the rim or has it in
/// band, and the second wall's miss ends it where the rim is off that one.
#[test]
fn a_wall_that_refuses_its_image_does_not_hide_the_other_walls_miss() {
    let far = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_z(),
        geom_core::Size::fixture(2.0),
        Vec3::unit_x(),
    );
    let images = || [row(&far, &annulus()), row(&rim(0.0), &wall())];
    let away = moved(&wall(), Vec3::new(0.0, 0.0, 0.1));
    for order in ORDERS {
        let got = |second: &Surface<f64>, off| {
            shared([annulus(), second.clone()], images(), &rim(off), order)
                .expect_err("the first wall's image is wrong")
        };
        for off in [0.0, in_band()] {
            let refusal = got(&wall(), off);
            assert!(
                matches!(
                    refusal,
                    CertifyError::Row {
                        refusal: RowRefusal::Image(Some(_)),
                        ..
                    }
                ),
                "{order:?}, {off:e} off: {refusal:?}"
            );
        }
        ends_as_its_read(&format!("{order:?}"), &got(&away, 0.0), false);
    }
}

/// **Two analytic walls are judged alike**: a cylinder the rim is in band of
/// does not hide a sphere it is off.
#[test]
fn an_analytic_wall_in_band_does_not_hide_the_other_walls_miss() {
    let frame = |z| geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    let tol = geom_core::Tol::witness();
    let cylinder = Surface::Cylinder {
        frame: frame(0.0),
        radius: geom::Radius::fixture(1.0, tol),
    };
    let lean = 0.8_f64;
    let sphere = |down: f64| Surface::Sphere {
        frame: frame(-lean.tan() - down),
        radius: geom::Radius::fixture(1.0 / lean.cos(), tol),
    };
    let walls = [cylinder.clone(), sphere(0.0)];
    let (keys, _) = table(walls.to_vec());
    let pair = SurfacePair::new(keys[0], keys[1]);
    let stated = geom_brep::analytic_shared_row(
        pair,
        [(keys[0], &walls[0]), (keys[1], &walls[1])],
        &rim(0.0),
        (0.0, QUARTER),
        band(),
    );
    let Some(CurveSelector::Structural(Structural::SharedRow(both))) = stated else {
        panic!("the rim is a row of both");
    };
    let images = || [0, 1].map(|i| both.image_on(pair, keys[i]).unwrap().clone());
    for order in ORDERS {
        let got = |down, off| {
            shared([cylinder.clone(), sphere(down)], images(), &rim(off), order)
                .expect_err("off its walls")
        };
        ends_as_its_read(&format!("in band, {order:?}"), &got(0.0, in_band()), true);
        ends_as_its_read(&format!("off, {order:?}"), &got(0.1, in_band()), false);
    }
}

/// How many readings of a carrier against a spline chart `work` leaves
/// undecided on its record.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, test: the record a door leaves is what the row reads"
)]
fn undecided_reads<R>(work: impl FnOnce() -> R) -> usize {
    use SplineChartRead as Read;
    use geom_core::decision::Names as _;
    let names = [Read::Hull, Read::Foot, Read::Straddle].map(|read| read.predicate());
    let (_, record) = geom_core::k_stats::detached(work);
    let escalations = &record.recorded().escalations;
    escalations
        .iter()
        .filter(|e| names.contains(&e.source.predicate))
        .count()
}

/// **The reads that name a refusal leave none of their escalations on the
/// node's record**, where a subdivision takes an escalation for the reason
/// the node did not decide. What the door leaves is what the refusing lane
/// read itself: nothing for a lane through a derived image, an arc's exact
/// image's own incidence read, and a shared row's up to the first wall that
/// refuses.
#[test]
fn a_read_that_names_a_refusal_leaves_no_escalation() {
    let f = <Interval as Real>::from_f64;
    for (what, form, other, carrier, end) in LANES {
        // The order is the shared row's alone: its walls are read in turn.
        let orders = match form {
            Form::SharedRow => &ORDERS[..],
            _ => &ORDERS[..1],
        };
        for (off, &order) in [in_band(), 0.1]
            .into_iter()
            .flat_map(|off| orders.iter().map(move |order| (off, order)))
        {
            let door = undecided_reads(|| {
                door::<Interval>((form, order), [other(off), wall()], &carrier(off), end)
                    .expect_err(what)
            });
            let lifted: Curve3<Interval> = carrier(off).fixture_at(Embed);
            let [other, wall] =
                [other(off), wall()].map(|s| -> Surface<Interval> { s.fixture_at(Embed) });
            let span = (f(0.0), f(end));
            let row = |wall| {
                pick_arc_rim(&rim(0.0).fixture_at(Embed), span, wall, band())
                    .expect("the pick decides")
                    .expect("a row of the wall")
            };
            let lane = undecided_reads(|| match form {
                Form::Crossing => {}
                Form::OnPair | Form::OnPairStated => {
                    let stated = (form == Form::OnPairStated).then(|| row(&wall));
                    geom_brep::plane_nurbs_incidence(
                        &lifted,
                        span,
                        &other,
                        &wall,
                        stated.as_ref(),
                        band(),
                    )
                    .map(drop)
                    .expect_err(what);
                }
                Form::SharedRow => {
                    let walls = match order {
                        Order::Stated => [&other, &wall],
                        Order::Swapped => [&wall, &other],
                    };
                    let _ = walls.into_iter().try_for_each(|wall| {
                        PcurveCache::certify(row(wall), span.0, span.1, &lifted, wall, band())
                            .map(drop)
                    });
                }
            });
            assert_eq!(door, lane, "{what}, {order:?}, {off:e} off");
        }
    }
}
