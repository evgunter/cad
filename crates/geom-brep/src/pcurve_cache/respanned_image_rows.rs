//! **A spline edge's chart image is placed over each piece of a split**
//! (C4, [`EdgeCurveSpec::placed`]): one loop on each round wall, cut
//! where its pieces' middles lie in other turns than its own, certifies on
//! both pieces, and an image that misses is still refused as one that does.

use core::f64::consts::{FRAC_PI_2, TAU};
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Decide, Dual, Interval, Point3, Real, Vec3};

use super::placement_rows::{cone_ellipse, villarceau};
use super::spline_door_rows::{band, edge_f64, edge_interval};
use super::{ANGLE_WINDOW_START, Pcurve, own_interval};
use crate::{CertifyError, EdgeCurveSpec, EdgeDescriptionSpec, StatedCurve, SurfaceKey};

type Walls<T> = slotmap::SlotMap<SurfaceKey, Surface<T>>;
type Door<T> = fn(EdgeCurveSpec<T>, (Point3<T>, Point3<T>), &Walls<T>) -> Result<(), CertifyError>;

/// The loop `centre + a·cos + b·sin` as an exact net of four quarters over
/// `[0, 4]`, begun `from` round.
fn net(centre: Point3<f64>, a: Vec3<f64>, b: Vec3<f64>, from: f64) -> Curve3<f64> {
    let half = core::f64::consts::FRAC_1_SQRT_2;
    let at = |i: u32| {
        let (s, c) = (from + f64::from(i) * FRAC_PI_2 / 2.0).sin_cos();
        let reach = if i.is_multiple_of(2) { 1.0 } else { 1.0 / half };
        centre + a * (c * reach) + b * (s * reach)
    };
    let knots = [0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 4].map(f64::from).to_vec();
    let weight = |i: u32| if i.is_multiple_of(2) { 1.0 } else { half };
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, 2).unwrap(),
        (0..9).map(at).collect(),
        (0..9).map(weight).collect(),
    );
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// A conic's net, begun `from` round.
fn net_of(conic: &Curve3<f64>, from: f64) -> Curve3<f64> {
    let (p, q) = (conic.eval(0.0), conic.eval(core::f64::consts::PI));
    let centre = p + (q - p) * 0.5;
    net(centre, p - centre, conic.eval(FRAC_PI_2) - centre, from)
}

/// A loop round each wall that has an angle.
fn loops(from: f64) -> [(&'static str, Surface<f64>, Curve3<f64>); 4] {
    let tol = geom_core::Tol::witness();
    let o = Point3::origin();
    let up = geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x());
    let (cone, section) = cone_ellipse();
    let (torus, circle) = villarceau(0.7, 1.0, 0.3);
    let (s, c) = 0.6_f64.sin_cos();
    [
        (
            "cylinder",
            Surface::Cylinder {
                frame: up,
                radius: geom::Radius::fixture(1.0, tol),
            },
            net(o, Vec3::new(1.0, 0.0, 0.4), Vec3::unit_y(), from),
        ),
        ("cone", cone, net_of(&section, from)),
        (
            "sphere",
            Surface::Sphere {
                frame: up,
                radius: geom::Radius::fixture(1.0, tol),
            },
            net(o, Vec3::new(c, 0.0, -s), Vec3::unit_y(), from),
        ),
        ("torus", torus, net_of(&circle, from)),
    ]
}

/// The edge over `span` of `carrier`, its image stated.
fn stated<T: Real>(
    key: SurfaceKey,
    carrier: &Curve3<T>,
    span: (T, T),
    image: Pcurve<T>,
) -> EdgeCurveSpec<T> {
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: StatedCurve::new(carrier.clone()),
        param_start: span.0,
        param_end: span.1,
    }
}

fn image_of<T: Real>(spec: &EdgeCurveSpec<T>) -> &Pcurve<T> {
    let EdgeDescriptionSpec::Chart {
        image: Some(image), ..
    } = &spec.description
    else {
        panic!("a chart image stays one")
    };
    image
}

/// Each loop of `on` that `begun` starts, its edge cut at each place, and each
/// piece cut again: every piece certifies by `door` on its own image. The
/// parent's image refuses some piece, so the row reaches what the placement
/// is for.
fn cut_everywhere<T: Decide>(
    on: &str,
    begun: &[f64],
    lift: impl Fn(f64) -> T + Copy,
    door: Door<T>,
) {
    let mut turned = 0;
    for &from in begun {
        let (_, wall, carrier) = loops(from).into_iter().find(|(n, ..)| *n == on).unwrap();
        let mut walls = Walls::with_key();
        let key = walls.insert(wall.fixture_at(geom_core::lift::Stated(&lift)));
        let carrier = carrier.fixture_at(geom_core::lift::Stated(lift));
        let certify = |spec: EdgeCurveSpec<T>| {
            let ends = (carrier.eval(spec.param_start), carrier.eval(spec.param_end));
            door(spec, ends, &walls)
        };
        let whole = (0.05, 3.95);
        let (start, end) = (lift(whole.0), lift(whole.1));
        let parent = super::chart_pcurve_over(&carrier, start, end, &walls[key], band())
            .unwrap_or_else(|e| panic!("{on}: {e:?}"));
        let mut pieces = vec![(whole, parent)];
        for cuts in [vec![0.7, 1.6, 2.9], vec![0.35, 1.2, 2.2, 3.4]] {
            let mut next = Vec::new();
            for (span, image) in pieces {
                for &t in cuts.iter().filter(|&&t| span.0 < t && t < span.1) {
                    for child in [(span.0, t), (t, span.1)] {
                        let what = format!("{on} from {from}, {span:?} cut to {child:?}");
                        let over = (lift(child.0), lift(child.1));
                        let raw = stated(key, &carrier, over, image.clone());
                        let placed = raw
                            .clone()
                            .placed(|k| walls.get(k), band())
                            .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                        match certify(raw) {
                            Ok(()) => {}
                            Err(CertifyError::StatedImageMissed { .. }) => turned += 1,
                            Err(e) => panic!("{what}, as cut: {e:?}"),
                        }
                        let own = image_of(&placed).clone();
                        certify(placed).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                        next.push((child, own));
                    }
                }
            }
            pieces = next;
        }
    }
    assert!(turned > 0, "{on}: the parent's image refuses no piece");
}

/// **Every piece certifies on its own image**, on each wall, cut once and
/// again.
mod each_piece_of_a_split_spline_edge_certifies {
    use super::*;

    const BEGUN: [f64; 2] = [0.0, 2.5];

    #[test]
    fn on_a_cylinder() {
        cut_everywhere("cylinder", &BEGUN, |x| x, edge_f64);
    }

    #[test]
    fn on_a_cone() {
        cut_everywhere("cone", &BEGUN, |x| x, edge_f64);
    }

    #[test]
    fn on_a_sphere() {
        cut_everywhere("sphere", &BEGUN, |x| x, edge_f64);
    }

    #[test]
    fn on_a_torus() {
        cut_everywhere("torus", &BEGUN, |x| x, edge_f64);
    }

    #[test]
    fn on_every_round_wall_over_boxes() {
        for (on, ..) in loops(2.5) {
            cut_everywhere(on, &[2.5], Interval::from_f64, edge_interval);
        }
    }
}

/// **An elliptic cylinder's spline is refused in words**: the general lane
/// has no arm for the kind
/// (`work/lathe/a-general-curve-on-an-elliptic-cylinder-has-no-lane.md`), so
/// no edge there certifies on a projected image, and one stated is not
/// placed.
#[test]
fn a_spline_on_an_elliptic_cylinder_is_not_placed() {
    let (_, round, along) = loops(2.5).into_iter().next().unwrap();
    let image = super::chart_pcurve_over(&along, 0.05, 3.95, &round, band()).unwrap();
    let Surface::Cylinder { frame, .. } = round else {
        panic!("the first loop is a cylinder's")
    };
    let mut walls = Walls::with_key();
    let key = walls.insert(Surface::EllipticCylinder {
        frame,
        section: geom::SectionAxes::fixture(1.0, 2.0, geom_core::Tol::witness()),
    });
    let carrier = net(
        Point3::origin(),
        Vec3::new(1.0, 0.0, 0.4),
        Vec3::unit_y() * 2.0,
        2.5,
    );
    let refused = stated(key, &carrier, (0.05, 1.3), image)
        .placed(|k| walls.get(k), band())
        .unwrap_err();
    let words = refused.to_string();
    assert!(words.contains("elliptic cylinder"), "{words}: {refused:?}");
}

/// **A piece's image is its parent's, whole turns on**, and those turns
/// alone: point for point over the piece, in each angle, with a length
/// unmoved. At a dual the image is the one its base names.
#[test]
fn a_pieces_image_is_its_parents_whole_turns_on() {
    for (name, wall, carrier) in loops(2.5) {
        let mut walls = Walls::with_key();
        let key = walls.insert(wall);
        let wall = &walls[key];
        let parent = super::chart_pcurve_over(&carrier, 0.05, 3.95, wall, band()).unwrap();
        let mut moved = false;
        for span in [(0.05, 0.9), (0.9, 3.95), (0.05, 2.7), (2.7, 3.95)] {
            let spec = stated(key, &carrier, span, parent.clone());
            let placed = spec.placed(|k| walls.get(k), band()).unwrap();
            let own = image_of(&placed);
            let turns = |t: f64| {
                let (a, b) = (own.eval(t), parent.eval(t));
                [(a.x - b.x) / TAU, (a.y - b.y) / TAU]
            };
            let middle = f64::midpoint(span.0, span.1);
            let whole = turns(middle).map(f64::round);
            moved |= whole != [0.0; 2];
            if !matches!(wall, Surface::Torus { .. }) {
                assert_eq!(whole[1], 0.0, "{name}: a length or a latitude moved");
            }
            for i in 0..=16 {
                let t = span.0 + (span.1 - span.0) * f64::from(i) / 16.0;
                let off = turns(t);
                assert!(
                    (0..2).all(|k| (off[k] - whole[k]).abs() < 1e-12),
                    "{name} {span:?} at {t}: {off:?} against {whole:?}"
                );
            }
            let u = own.eval(middle).x;
            assert!(
                (ANGLE_WINDOW_START..=ANGLE_WINDOW_START + TAU).contains(&u),
                "{name} {span:?}: {u}"
            );
            let d = <Dual<f64> as Real>::from_f64;
            let mut dual = Walls::with_key();
            let there = dual.insert(wall.fixture_at(geom_core::lift::Stated(&d)));
            let along = carrier.fixture_at(geom_core::lift::Stated(d));
            let image =
                super::chart_pcurve_over(&along, d(0.05), d(3.95), &dual[there], band()).unwrap();
            let at_dual = stated(there, &along, (d(span.0), d(span.1)), image)
                .placed(|k| dual.get(k), band())
                .unwrap();
            let got = image_of(&at_dual).eval(d(middle));
            let want = own.eval(middle);
            assert!(
                (got.x.value - want.x)
                    .abs()
                    .max((got.y.value - want.y).abs())
                    < 1e-12,
                "{name} {span:?}: {got:?} against {want:?}"
            );
        }
        assert!(moved, "{name}: some piece stands in another turn");
    }
}

/// **An image that misses is refused as missing**, a quarter turn off, and a
/// hair past the band along the wall's length: the certificate gives nothing
/// away. A whole turn off, which no door that cuts an edge states now, it is
/// a copy and no image of the edge.
#[test]
fn an_image_that_misses_is_refused_on_every_round_wall() {
    let past = 8.0 * band().k() * band().zero();
    for (name, wall, carrier) in loops(0.0) {
        let mut walls = Walls::with_key();
        let key = walls.insert(wall);
        let span = (0.05, 1.3);
        let ends = (carrier.eval(span.0), carrier.eval(span.1));
        let own = super::chart_pcurve_over(&carrier, span.0, span.1, &walls[key], band()).unwrap();
        let read = |du: f64, dv: f64| {
            let image = own.translate(du, dv).unwrap();
            edge_f64(stated(key, &carrier, span, image), ends, &walls)
        };
        assert!(read(0.0, 0.0).is_ok(), "{name}");
        for (du, dv) in [(FRAC_PI_2, 0.0), (0.0, past), (TAU + 0.01, 0.0), (TAU, 0.0)] {
            assert!(
                matches!(read(du, dv), Err(CertifyError::StatedImageMissed { .. })),
                "{name} off by ({du}, {dv}): {:?}",
                read(du, dv)
            );
        }
    }
}

/// **A loop with no start is placed on the view its certificate reads**: an
/// edge on a periodic cubic round a cylinder, cut, certifies on both pieces,
/// where the whole's image, drawn on the whole's view, is neither's.
#[test]
fn a_loops_pieces_are_placed_on_their_own_views() {
    // An interpolant's miss is `h⁴/384` of the radius, a tenth of the band.
    let step = (38.4 * band().zero()).powf(0.25);
    let n = (TAU / step).ceil();
    let points: Vec<_> = (0..n as u32)
        .map(|i| {
            let (s, c) = (TAU * f64::from(i) / n).sin_cos();
            Point3::new(c, s, 0.3 * c)
        })
        .collect();
    let ring = geom::PeriodicNurbs3::interpolate(&points).unwrap();
    let carrier = Curve3::Periodic(Arc::new(ring));
    let (_, wall, _) = loops(0.0).into_iter().next().unwrap();
    let mut walls = Walls::with_key();
    let key = walls.insert(wall);
    let (start, turn) = (own_interval(&carrier).0, carrier.period().unwrap().length());
    let whole = (start + 0.1 * turn, start + 0.98 * turn);
    let at = |s: f64| whole.0 + s * (whole.1 - whole.0);
    let certify = |spec: EdgeCurveSpec<f64>| {
        let ends = (carrier.eval(spec.param_start), carrier.eval(spec.param_end));
        edge_f64(spec, ends, &walls)
    };
    let view = crate::certify::reading_of(&carrier, whole)
        .unwrap()
        .unwrap();
    let parent = super::chart_pcurve_over(&view, whole.0, whole.1, &walls[key], band()).unwrap();
    certify(stated(key, &carrier, whole, parent.clone())).unwrap();
    for span in [(whole.0, at(0.2)), (at(0.2), whole.1), (at(0.8), whole.1)] {
        let cut = stated(key, &carrier, span, parent.clone());
        assert!(certify(cut.clone()).is_err(), "{span:?} as cut");
        let placed = cut.placed(|k| walls.get(k), band()).unwrap();
        certify(placed).unwrap_or_else(|e| panic!("{span:?}: {e:?}"));
    }
}
