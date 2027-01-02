//! **A seamless spline tube's wall reads its side, and a flip of it is
//! refused at check 6.** The wall is a net closed in one channel (a
//! rounded square swept straight up, round it in `u` or in `v`), between
//! a floor rim and a roof rim that
//! each run once round it, with no seam: one face whose two loops each
//! wind the chart's closed channel, built through public Euler doors
//! alone, as `a_seamless_pipe_cut_by_an_oblique_plane_measures` builds
//! its cylinder (no constructor states a seamless band). Its loops bound
//! no chart polygon, so check 6 reads the wall's side at a point
//! between the two rims (`topo::spline_trim::chart_side`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, Pcurve};
use geom_core::lift::Embed;
use geom_core::spline::KnotVector;
use geom_core::{CertifiedBounds, Decide, Interval, Point3, Real, Sign, Tol, Vec3};
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite, Rechart};
use topo::validate::{ValidationError, validate_closed, validate_geometric};
use topo::{AtRestPolicy, Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// Which channel of the wall's net runs round the tube.
#[derive(Clone, Copy, Debug)]
enum Round {
    /// `u` round it counterclockwise about `+z`, `v` up it.
    U,
    /// `u` up it, `v` round it clockwise about `+z`.
    V,
}

/// The wall: a rounded square of half-side 1 swept from `z = 0` to
/// `z = h`, one channel once round it over `[0, 1]` and the other up it
/// over `[0, 1]` (`round`), so that `S_u × S_v` points out either way.
/// Its first and last rows round it coincide and their legs are parallel
/// and equal, so it is closed and smooth in that channel, with no crease
/// (each interior knot is single on a quadratic).
fn wall(h: f64, round: Round) -> NurbsSurface<f64> {
    let about =
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
    let up = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let ring = [
        (1.0, 0.0),
        (1.0, 1.0),
        (-1.0, 1.0),
        (-1.0, -1.0),
        (1.0, -1.0),
        (1.0, 0.0),
    ];
    match round {
        Round::U => {
            let control = ring
                .iter()
                .flat_map(|&(x, y)| [0.0, h].map(|z| Point3::new(x, y, z)))
                .collect();
            NurbsSurface::new(about, up, control, vec![1.0; 12]).unwrap()
        }
        Round::V => {
            let control = [0.0, h]
                .iter()
                .flat_map(|&z| ring.iter().map(move |&(x, y)| Point3::new(x, -y, z)))
                .collect();
            NurbsSurface::new(up, about, control, vec![1.0; 12]).unwrap()
        }
    }
}

/// `wall`, its roof drawn to the one point `(0, 0, h)`.
fn pointed(h: f64, round: Round) -> NurbsSurface<f64> {
    let tube = wall(h, round);
    let control = (tube.control().iter())
        .map(|p| {
            if p.z > 0.0 {
                Point3::new(0.0, 0.0, h)
            } else {
                *p
            }
        })
        .collect();
    NurbsSurface::new(
        tube.knot_values_u().clone(),
        tube.knot_values_v().clone(),
        control,
        tube.weights().to_vec(),
    )
    .unwrap()
}

/// A rim, stated as its image on the wall: the floor at the wall's foot runs
/// counterclockwise about `+z`, a `roof` at its share of the way up clockwise.
/// Each is the wall's row or column round it, reversed where it runs the other
/// way (on its symmetric knots, `t ↦ 1 − t`); the wall is ruled up, so one part
/// way is that share between its two ends.
fn rim<T: Real>(
    key: topo::SurfaceKey,
    net: &NurbsSurface<f64>,
    round: Round,
    roof: Option<f64>,
) -> EdgeCurveSpec<T> {
    let share = roof.unwrap_or(0.0);
    let (ends, reversed) = match round {
        Round::U => (
            [false, true].map(|top| geom_brep::boundary_iso_v(net, top).unwrap()),
            roof.is_some(),
        ),
        Round::V => (
            [false, true].map(|top| geom_brep::boundary_iso_u(net, top).unwrap()),
            roof.is_none(),
        ),
    };
    let mut control: Vec<_> = (ends[0].control().iter().zip(ends[1].control()))
        .map(|(&foot, &top)| foot + (top - foot) * share)
        .collect();
    if reversed {
        control.reverse();
    }
    let weights = vec![1.0; control.len()];
    let curve = geom::NurbsCurve3::new(ends[0].knot_values().clone(), control, weights).unwrap();
    let f = T::from_f64;
    let level = f(share);
    let along = if reversed {
        (f(1.0), f(0.0))
    } else {
        (f(0.0), f(1.0))
    };
    let image = match round {
        Round::U => Pcurve::iso_row(level, along, (T::zero(), T::one())),
        Round::V => Pcurve::iso_column(level, along, (T::zero(), T::one())),
    };
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(curve)).fixture_at(Embed)),
        param_start: T::zero(),
        param_end: T::one(),
    }
}

/// The tube `h` tall at the scalar `T`, its wall round in `round`,
/// closed by plane caps, and its wall.
fn tube<T: Decide + AtRestPolicy>(h: f64, round: Round) -> (Body<T>, FaceKey) {
    between(&wall(h, round), round, 1.0, Point3::new(1.0, 0.0, h))
}

/// The wall `net` from its foot to the share `top` of the way up it, where its
/// rim starts at `start`, closed by plane caps, and its wall.
fn between<T: Decide + AtRestPolicy>(
    net: &NurbsSurface<f64>,
    round: Round,
    top: f64,
    start: Point3<f64>,
) -> (Body<T>, FaceKey) {
    let h = start.z;
    let p = |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    let mut body = Body::<T>::new();
    let seed = body
        .mvfs(p(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net.clone())).fixture_at(Embed),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(key, net, round, None),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan {
                he1: floor.he_plus,
                he2: floor.he_plus,
            },
            start.map(T::from_f64),
            tol(),
        )
        .unwrap();
    let roof = body
        .mef(
            MefSite::Chords {
                he1: strut.he_minus,
                he2: strut.he_minus,
            },
            rim(key, net, round, Some(top)),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    let plane = |z: f64, n: f64| Surface::Plane {
        frame: geom::Frame::new(
            p(0.0, 0.0, z),
            Vec3::new(T::zero(), T::zero(), T::from_f64(n)),
            Vec3::unit_x().map(T::from_f64),
        ),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -1.0), floor.face, geom_brep::FaceSense::ALONG),
            Rechart::new(plane(h, 1.0), roof.face, geom_brep::FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, seed.face)
}

/// **The honest wall reads `Positive` and passes check 6; its bit
/// flipped, it is refused there by name**, with its net round the tube
/// in `u` and in `v`. The tube's two rims each wind the wall's closed
/// channel, so its loops bound no chart polygon: the side is read
/// at a point of the band between them.
///
/// The honest tube is refused today at check 7, and only there: each of
/// its rims winds the closed channel, and the spline flux lane reads only
/// loops that close on the chart
/// (`work/quad/a-spline-face-whose-loops-wind-its-chart-has-no-volume-lane.md`).
/// The row pins that finding as present, so it goes red, to be re-pinned as
/// `Ok`, when that lane reads one.
///
/// *Breaks if* a closed-channel spline wall goes unread at check 6
/// again (the flip passes it), the reading takes the honest wall
/// against its bit on either channel, or a winding chain is closed onto
/// its start moved the wrong way.
#[test]
fn a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    for round in [Round::U, Round::V] {
        row(&format!("f64, round in {round:?}"), tube::<f64>(2.0, round));
    }
}

/// [`a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6`]
/// at `Interval`.
#[test]
fn at_interval_a_seamless_spline_tubes_wall_reads_its_side_and_a_flip_is_refused_at_check_6() {
    for round in [Round::U, Round::V] {
        row(
            &format!("Interval, round in {round:?}"),
            tube::<Interval>(2.0, round),
        );
    }
}

/// **A band of a wall that comes to a point is clear of the point**: the wall
/// drawn to a point, up to a roof half way. Its loops go round the chart one
/// each way, so round the side that is the point not at all, and check 6 finds
/// neither the point in the wall nor its place unread. Its flip is refused for
/// its sense alone.
///
/// *Breaks if* a chart that closes along its collapsed side is taken to hold
/// the point.
#[test]
fn a_band_of_a_pointed_wall_is_clear_of_the_point() {
    band::<f64>("f64");
}

/// [`a_band_of_a_pointed_wall_is_clear_of_the_point`] at `Interval`.
#[test]
fn at_interval_a_band_of_a_pointed_wall_is_clear_of_the_point() {
    band::<Interval>("Interval");
}

fn band<T: Decide + topo::CertifiedPolicy<Finished = topo::AtRestBody<T>> + CertifiedBounds>(
    scalar: &str,
) {
    for round in [Round::U, Round::V] {
        let net = pointed(2.0, round);
        let start = Point3::new(0.5, 0.0, 1.0);
        let body = between::<T>(&net, round, 0.5, start);
        let points = geom_brep::chart_singularity::singular_points(&Surface::Nurbs(Arc::new(net)));
        assert_eq!(points.len(), 1, "{round:?}: its chart has the point");
        row(&format!("a band, {scalar}, round in {round:?}"), body);
    }
}

/// **At a dual the wall reads the side that it reads at the dual's base**,
/// so check 6 does not refuse a sound body for the scalar it is carried at.
///
/// *Breaks if* a tangent keeps a row from lifting or a bracket from closing.
#[test]
fn at_a_dual_a_seamless_spline_tubes_wall_reads_its_side() {
    for round in [Round::U, Round::V] {
        let (body, wall) = tube::<geom_core::Dual64>(2.0, round);
        assert_eq!(
            topo::test_support::spline_chart_side(&body, wall, tol()),
            Ok(Sign::Positive),
            "{round:?}"
        );
    }
}

/// **A cup whose one loop winds its wall is refused at check 6**: the tube
/// with its roof drawn to a point. Its one loop bounds nothing on the chart:
/// the point would close it, and no vertex stands there for the loop to turn
/// at. No sound body is lost by it: the point is a chart singularity that the
/// wall holds with no vertex there, and that is refused as well.
/// Under the other bit the wall is what its one loop leaves off the point, so
/// the point is not said to be in it, nor to be off it.
///
/// *Breaks if* a face whose windings do not sum to zero passes check 6, or
/// the cup's point stops refusing.
#[test]
fn a_cup_whose_loop_winds_its_wall_reads_no_side_and_refuses() {
    use geom_brep::chart_singularity::{Singularity, SplineSideUnread, Undecided};
    let (body, wall) = cup(None);
    assert_eq!(validate_closed(&body), Ok(()), "tiers 1 and 2");
    let point = Singularity::Side(geom_brep::ChartSide {
        fixed: geom_brep::ChartAxis::V,
        end: geom_brep::ChartEnd::High,
    });
    let side = ValidationError::CurvedSideUnread {
        face: wall,
        why: topo::CurvedSideWhy::Chain(topo::pcurves::SplineTrimGap::NoClosedLift),
    };
    let inside = ValidationError::ChartSingularityNotAVertex {
        face: wall,
        point,
        lies: topo::SingularityLies::Interior,
    };
    let found = |body| validate_geometric(body, tol()).err().unwrap_or_default();
    assert_eq!(found(&body), [side.clone(), inside], "the cup");
    let flipped = body.flipped_face_sense_for_tests(wall, tol()).unwrap();
    let unread = ValidationError::ChartSingularityUndecided {
        face: wall,
        point,
        reading: Undecided::SplineSide(SplineSideUnread::NoCount),
    };
    assert_eq!(found(&flipped), [side, unread], "its flip");
}

/// The tube with its roof drawn to a point, on a plane floor, and its wall:
/// one loop, the rim, which winds the wall; with `leg`, a wrap edge runs from the
/// rim up that share of the way to the point, at `1` all of it, so that a vertex
/// stands there.
fn cup(leg: Option<f64>) -> (Body<f64>, FaceKey) {
    let h = 2.0;
    let net = pointed(h, Round::U);
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let cup = FaceSurface::New {
        surface: Surface::Nurbs(Arc::new(net.clone())),
        sense: geom_brep::FaceSense::ALONG,
    };
    let key = body.set_face_surface(seed.face, cup).unwrap();
    let site = MefSite::Lone {
        r#loop: seed.r#loop,
    };
    let floor = body
        .mef(
            site,
            rim(key, &net, Round::U, None),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    if let Some(share) = leg {
        let foot = Point3::new(1.0, 0.0, 0.0);
        let point = Point3::new(1.0 - share, 0.0, h * share);
        let mut leg = EdgeCurveSpec::line_between(foot, point);
        let (t0, t1) = (leg.param_start, leg.param_end);
        leg.description = EdgeDescriptionSpec::wrap_iso(key, 0.0, 0.0, share, t0, t1);
        let at = MevSite::Fan {
            he1: floor.he_plus,
            he2: floor.he_plus,
        };
        body.mev(at, point, leg, tol()).unwrap();
    }
    let down = Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::new(0.0, 0.0, -1.0), Vec3::unit_x()),
    };
    let floor = Rechart::new(down, floor.face, geom_brep::FaceSense::ALONG);
    body.set_face_surfaces_describing(vec![floor], &[], tol())
        .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, seed.face)
}

/// **A cup whose point is a vertex rests, and its flip is refused for its
/// side**: a wrap edge runs up its wall to the point, and there the loop turns
/// once about it on the wall's side, which undoes the rim's lap. Under the
/// other bit it turns the other way, and its laps add. The volume is a cone's
/// on the section, a square of side 2 less a sixth of a square metre at each
/// corner.
///
/// *Breaks if* the turn at the point is not read, or not on the face's side.
#[test]
fn a_cup_with_a_vertex_at_its_point_rests_and_its_flip_does_not() {
    let (body, wall) = cup(Some(1.0));
    let flipped = body.flipped_face_sense_for_tests(wall, tol()).unwrap();
    let found = topo::geometric(&flipped, tol()).map(|_| ()).err();
    assert_eq!(
        found.unwrap_or_default(),
        [
            ValidationError::CurvedSideUnread {
                face: wall,
                why: topo::CurvedSideWhy::Unlifted,
            },
            ValidationError::Pcurve {
                finding: topo::pcurves::PcurveMintError::LoopNotClosed { face: wall },
            },
        ]
    );
    let done = topo::test_support::finished("the cup", body, tol());
    let read = topo::test_support::pinned_volume("the cup", &done, tol());
    let off = (read.volume - 20.0 / 9.0).abs();
    assert!(
        off <= read.volume_pad + 1e-12 && read.volume_pad < 1e-6,
        "{off:e} off, half-width {:e}",
        read.volume_pad
    );
}

/// **A strut on a loop that winds is a spur wherever the loop is entered**:
/// the cup with an edge half way up it. Entered between the strut's two halves,
/// the pair closes across the start, one lap of the wall on.
///
/// *Breaks if* a pair that closes across the start is held to the decks of one
/// lap: the strut is then kept as a seam.
#[test]
fn a_strut_on_a_loop_that_winds_is_a_spur_from_every_start() {
    let (body, wall) = cup(Some(0.5));
    let rim = body.get_loop(body.get_face(wall).unwrap().outer).unwrap();
    let topo::LoopBoundary::Cycle { first } = rim.boundary else {
        panic!("a cycle")
    };
    let mut cycle = vec![first];
    loop {
        let next = body.get_half_edge(cycle[cycle.len() - 1]).unwrap().next;
        if next == first {
            break;
        }
        cycle.push(next);
    }
    assert_eq!(cycle.len(), 3, "the rim and the strut");
    let edge = |he: topo::HalfEdgeKey| body.get_half_edge(he).unwrap().edge;
    for start in 0..3 {
        cycle.rotate_left(1);
        let image = topo::surface_boundary::chart_image(&body, &cycle).unwrap();
        let [kept] = image.half_edges[..] else {
            panic!("from {start}: {:?}", image.half_edges)
        };
        assert!(cycle.iter().filter(|&&he| edge(he) == edge(kept)).count() == 1);
        assert_eq!(image.tips.len(), 1, "from {start}");
    }
}

/// The rows' assertions of a body between two rims, and its wall.
fn row<T: Decide + topo::CertifiedPolicy<Finished = topo::AtRestBody<T>> + CertifiedBounds>(
    at: &str,
    (body, wall): (Body<T>, FaceKey),
) {
    assert_eq!(validate_closed(&body), Ok(()), "{at}: tiers 1 and 2");
    assert_eq!(
        topo::test_support::spline_chart_side(&body, wall, tol()),
        Ok(Sign::Positive),
        "{at}: the honest wall's loops encode the chart normal's side"
    );
    let ring_lane = |e: &ValidationError| {
        matches!(
            e,
            ValidationError::VolumeUncomputable {
                source: topo::MassPropsError::Face {
                    face,
                    source: geom_brep::props::PropsError::QuadratureUnsupported { .. },
                },
                ..
            } if *face == wall
        )
    };
    let findings = validate_geometric(&body, tol()).err().unwrap_or_default();
    assert!(
        !findings.is_empty() && findings.iter().all(ring_lane),
        "{at}: the honest tube is refused where the flux lane reads no loop that winds \
         its wall, and only there, got {findings:?}"
    );
    let flipped = body.flipped_face_sense_for_tests(wall, tol()).unwrap();
    assert_eq!(
        topo::test_support::spline_chart_side(&flipped, wall, tol()),
        Ok(Sign::Positive),
        "{at}: the flip moves no loop"
    );
    let findings = validate_geometric(&flipped, tol())
        .err()
        .unwrap_or_default();
    let inverted = ValidationError::CurvedSenseInverted { face: wall };
    assert!(
        findings.contains(&inverted),
        "{at}: the flipped wall is refused at check 6, got {findings:?}"
    );
    assert!(
        findings.iter().all(|e| ring_lane(e) || *e == inverted),
        "{at}: and by nothing the honest tube is not, got {findings:?}"
    );
}
