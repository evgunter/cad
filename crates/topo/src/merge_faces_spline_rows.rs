//! **The merge door on a spline wall**: whether a run's same-face edges go
//! is read off the wall's net, whose chart has a period only where its two
//! sides meet. The fixtures are the cube with a domed top, its top cut
//! along iso lines of the net ([`crate::test_support_notched_dome`]), the
//! solid inside a closed spline wall
//! ([`crate::test_support_closed_wall::barrel_solid`]), and sheets of a
//! wall that closes nowhere, nearly, or in part ([`cut_wall`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};

use super::{ArmedTear, MergeCoplanarError, TearPoint, simply_connected};
use crate::boolean::Cell;
use crate::coincidence::{Cited, Cites};
use crate::construction::{FaceSurface, MefSite, MevSite, Rechart, Redescription};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, VertexKey};
use crate::euler::EulerOpError;
use crate::geometry::SurfaceKey;
use crate::one_record::{ClassReading, ClassUnread, Wearer, moved_closure};
use crate::strut::StrutRefusal;
use crate::test_support_closed_wall::{barrel, barrel_solid, barrel_volume, generator, rim};
use crate::test_support_fixtures::{brick, cube_topped_at, dome};
use crate::test_support_notched_dome::{iso, leaving, notched_dome, split_front, strut};
use crate::{Body, Contact, ContactRecords, ValidationError};

/// The domed cube, its top's middle `[¼, ¾]²` a face of its own in a ring,
/// on one record.
fn islanded(tol: Tol) -> Body<f64> {
    islanded_on(dome(), tol)
}

/// [`islanded`] with the top on `net`.
fn islanded_on(net: NurbsSurface<f64>, tol: Tol) -> Body<f64> {
    let (mut body, top) = cube_topped_at(net, tol);
    body.pcurves.clear();
    let key = body.get_face(top).unwrap().surface;
    split_front(&mut body, top, 0.25, tol);
    let foot = [0.25, 0.0];
    let [a, b, c, d] = [[0.25, 0.25], [0.75, 0.25], [0.75, 0.75], [0.25, 0.75]];
    let from = leaving(&body, top, foot);
    let stem = strut(&mut body, key, from, [foot, a], tol);
    let ab = strut(&mut body, key, stem.he_minus, [a, b], tol);
    let bc = strut(&mut body, key, ab.he_minus, [b, c], tol);
    let ad = strut(&mut body, key, ab.he_plus, [a, d], tol);
    let chords = MefSite::Chords {
        he1: ad.he_minus,
        he2: bc.he_minus,
    };
    body.mef(chords, iso(key, d, c), FaceSurface::Inherit, tol)
        .unwrap();
    body.kemr(stem.he_plus, stem.he_minus).unwrap();
    crate::mint_pcurves(&mut body, tol).unwrap();
    body
}

fn counts(body: &Body<f64>) -> [usize; 3] {
    [
        body.faces().count(),
        body.edges().count(),
        body.vertices().count(),
    ]
}

/// The merge leaves `body`'s one run as it stands, recording one
/// period-closure skip. It is asked before the door's join, which reads the
/// corners the run keeps.
#[track_caller]
fn assert_kept(mut body: Body<f64>, tol: Tol) {
    let was = counts(&body);
    let outcome = body
        .merge_coplanar_faces_unjoined(crate::merge_faces::WallCuts::Settled, tol)
        .expect("a curved run skips");
    assert!(
        outcome.groups.is_empty()
            && matches!(
                &outcome.skipped[..],
                [skip] if matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. })
            ),
        "{outcome:?}"
    );
    assert_eq!(counts(&body), was, "the body is as it was found");
}

/// **Two faces of one open spline wall that share a chain merge.** The
/// chain's first edge goes with the absorbed face, and the two it leaves
/// dangle in the survivor, each with one end free, and are pruned, so the
/// body has the domed cube's cells again.
///
/// Red where a curved run closes only on a sphere or a spindle sheet, and
/// where a strut with one free end is refused for its face's kind.
#[test]
fn a_notch_in_an_open_spline_wall_merges_back() {
    let tol = Tol::witness();
    let (mut body, faces) = notched_dome(tol);
    assert_eq!(counts(&body), [7, 17, 12], "the cut top");
    let outcome = body.merge_coplanar_faces(tol).expect("the run merges");
    assert!(outcome.skipped.is_empty(), "{outcome:?}");
    let [group] = &outcome.groups[..] else {
        panic!("one run: {outcome:?}")
    };
    assert!(
        faces.contains(&group.kept) && group.absorbed.len() == 1,
        "{group:?}"
    );
    assert_eq!(
        (group.killed_edges.len(), group.killed_vertices.len()),
        (3, 2),
        "the chain and its two inner corners"
    );
    assert_eq!(counts(&body), [6, 12, 8], "the domed cube");
}

/// The body a notch's or an island's merge leaves is the domed cube: valid
/// at rest, with the volume `1 + 1.6/36`.
#[test]
fn a_dome_merged_back_is_the_domed_cube_at_rest() {
    let tol = Tol::witness();
    for (what, mut body) in [
        ("the notch", notched_dome(tol).0),
        ("the island", islanded(tol)),
    ] {
        body.merge_coplanar_faces(tol).expect("the run merges");
        assert_eq!(counts(&body), [6, 12, 8], "{what}: the domed cube");
        let body = crate::finish(crate::Built::of(body), tol).expect("at rest");
        let read = crate::test_support::volume_at(what, &body, tol, 1e-4);
        assert!(read.volume_pad < 1e-3, "{what}: {}", read.volume_pad);
        crate::test_support::assert_volume_near(
            what,
            read.volume,
            read.volume_pad,
            1.0 + 1.6 / 36.0,
            1e-9,
        );
    }
}

/// A unit brick standing on its corner `(0, 0, 0)`, moved to `at`.
fn on_its_corner(at: Point3<f64>, tol: Tol) -> Body<f64> {
    let up = Vec3::new(1.0, 1.0, 1.0) / 3.0_f64.sqrt();
    let axis = up.cross(Vec3::unit_z());
    let turn = Affine3::rotation_about_axis(
        Point3::origin(),
        axis / axis.norm(),
        (1.0 / 3.0_f64.sqrt()).acos(),
    );
    let brick = brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let turned = crate::transform_rigid(&brick, &geom_core::test_support::rigid(&turn, tol));
    let by = geom_core::RigidMotion::translation(at - Point3::origin()).unwrap();
    crate::transform_rigid(&turned.unwrap(), &by).unwrap()
}

/// **An island in an open spline wall merges back**, on one record or two,
/// whichever is kept and whichever its rim is described on. The rim goes
/// edge by edge until the last, whose two ends are both free: a ring holding
/// nothing but itself, which goes with both. Each of the fifteen bodies is the
/// domed cube, at rest with its volume.
///
/// Red where a strut with both ends free stays in a curved face, and where
/// the ring its delete leaves goes by a bridge edge.
#[test]
fn an_island_on_its_own_record_merges_back_whichever_record_is_kept() {
    let tol = Tol::witness();
    let found = islanded(tol);
    assert_eq!(counts(&found), [7, 17, 13], "the island's rim stands");
    let faces = side_by_side(std::slice::from_ref(&found)).1[0];
    let mut alone = found.clone();
    let outcome = alone.merge_coplanar_faces(tol).expect("the run merges");
    let mut merged = vec![("one record".to_owned(), alone, outcome)];
    for (how, named, listed) in poses() {
        let pose = format!("{how:?}, named {named}, listed {listed}");
        let mut body = found.clone();
        on_two_records(&mut body, faces, (how, named), tol);
        let class = faces_as_one_class(&body, [faces[listed], faces[1 - listed]]);
        let mut outcome = body
            .merge_coplanar_faces_glued_unjoined(
                &[class],
                &std::collections::BTreeMap::new(),
                crate::merge_faces::WallCuts::Settled,
                tol,
            )
            .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        let joined = body.merge_coplanar_faces(tol).expect("nothing to merge");
        assert!(joined.groups.is_empty(), "{pose}: {joined:?}");
        outcome.joins = joined.joins;
        merged.push((pose, body, outcome));
    }
    assert_eq!(merged.len(), 15);
    for (pose, body, outcome) in merged {
        let ([group], []) = (&outcome.groups[..], &outcome.skipped[..]) else {
            panic!("{pose}: {outcome:?}")
        };
        assert_eq!(
            (group.killed_edges.len(), group.killed_vertices.len()),
            (4, 4),
            "{pose}: the rim and its corners"
        );
        assert_eq!(counts(&body), [6, 12, 8], "{pose}: the domed cube");
        let body = crate::finish(crate::Built::of(body), tol)
            .unwrap_or_else(|e| panic!("{pose}: at rest: {e:?}"));
        let read = crate::test_support::volume_at(&pose, &body, tol, 1e-4);
        crate::test_support::assert_volume_near(
            &pose,
            read.volume,
            read.volume_pad,
            1.0 + 1.6 / 36.0,
            1e-9,
        );
    }
}

/// **An island in an open spline wall merges back, and what touched its rim
/// touches the wall.** The rim goes edge by edge, the last with the ring it
/// is by then alone, and each of its edges and vertices is held by the wall
/// after. So the record of a brick standing on a corner of the rim, and one
/// of a brick standing on the middle of a side of it, are carried as records
/// with the wall and confirm there.
///
/// Red where the last edge of the rim stays in a curved face, and where its
/// ring's vertex is deleted and not recorded.
#[test]
fn an_island_in_an_open_spline_wall_merges_back() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let body = islanded(tol);
    let [holed, island] = {
        let holed = body.faces().find(|(_, f)| !f.rings.is_empty()).unwrap().0;
        let key = body.get_face(holed).unwrap().surface;
        let other = |&(k, f): &(FaceKey, &crate::Face)| k != holed && f.surface == key;
        [holed, body.faces().find(other).unwrap().0]
    };
    let rim: Vec<EdgeKey> = body
        .proven_face(island)
        .half_edges()
        .into_iter()
        .map(|h| body.get_half_edge(h).unwrap().edge)
        .collect();
    let corners: Vec<VertexKey> = body
        .proven_face(island)
        .half_edges()
        .into_iter()
        .map(|h| body.get_half_edge(h).unwrap().start)
        .collect();
    assert_eq!((rim.len(), corners.len()), (4, 4), "a square's rim");
    // The rim's edges go in arena order, so this one goes with the ring.
    let order: Vec<EdgeKey> = body.edges().map(|(k, _)| k).collect();
    let last = *order.iter().rfind(|e| rim.contains(e)).unwrap();
    let middle = {
        let curve = body.proven_edge(last).certified().unwrap();
        let (t0, t1) = curve.params();
        curve.carrier().eval(0.5 * (t0 + t1))
    };
    // Every corner of the rim takes its turn, since one of them alone is
    // the lone vertex that goes with the ring.
    for corner in corners
        .iter()
        .map(|&v| Cell::Vertex(v))
        .chain([Cell::Edge(last)])
    {
        let mut body = body.clone();
        let at = match corner {
            Cell::Vertex(v) => *body.get_point(body.get_vertex(v).unwrap().point).unwrap(),
            _ => middle,
        };
        let was: Vec<VertexKey> = body.vertices().map(|(k, _)| k).collect();
        crate::graft::graft_solids_minted(&mut body, &on_its_corner(at, tol)).unwrap();
        let foot = body
            .vertex_points()
            .find(|(v, p)| !was.contains(v) && (*p - at).norm() < 1e-9)
            .expect("the brick's foot")
            .0;
        let before = counts(&body);
        let touch = Contact::new(&body, corner, Cell::Vertex(foot)).unwrap();
        let records: ContactRecords = [Cited::new(touch, Cites::decided(0))].into_iter().collect();
        let outcome = body.merge_coplanar_faces(tol).expect("the run merges");
        assert!(outcome.skipped.is_empty(), "{outcome:?}");
        let [group] = &outcome.groups[..] else {
            panic!("one run: {outcome:?}")
        };
        assert_eq!((group.kept, &group.absorbed[..]), (holed, &[island][..]));
        let sorted = |mut v: Vec<_>| {
            v.sort_unstable();
            v
        };
        assert_eq!(sorted(group.killed_edges.clone()), sorted(rim.clone()));
        assert_eq!(
            group.killed_vertices.iter().collect::<BTreeSet<_>>(),
            corners.iter().collect::<BTreeSet<_>>()
        );
        assert!(body.get_face(holed).unwrap().rings.is_empty(), "no hole");
        assert_eq!(
            counts(&body),
            [before[0] - 1, before[1] - 5, before[2] - 5],
            "the rim is gone, and the top's front edge, which the island was \
             cut from, is joined"
        );
        let carried = outcome
            .carry_contacts(
                &records,
                &body,
                band,
                <f64 as crate::props::AtRestPolicy>::region_lane(),
            )
            .expect("the touch is carried");
        let pairs: Vec<_> = carried.cell_pairs().collect();
        let [(a, b)] = pairs[..] else {
            panic!("one record: {pairs:?}")
        };
        assert_eq!(
            BTreeSet::from([a, b]),
            BTreeSet::from([Cell::Face(holed), Cell::Vertex(foot)]),
            "{corner:?} is held by the wall"
        );
    }
}

/// **A closed spline wall keeps its cuts.** The wall's two faces share two
/// generators, and a merge across both would close the period.
#[test]
fn a_closed_spline_walls_two_faces_are_left_as_they_stand() {
    let tol = Tol::witness();
    assert_kept(barrel_solid(&barrel(1.0, 0.0), (0.25, 0.75), tol), tol);
}

/// **A spline chart is simply connected where its net is decided open in
/// both channels.** The dome is; a closed wall is not, on either channel,
/// nor is one whose sides stand in the band of each other, which is
/// decided neither way.
///
/// Red where one channel is not asked, and where a gap in the band reads
/// as open.
#[test]
fn a_spline_chart_is_simply_connected_where_its_net_is_decided_open() {
    let band = Band::linear(Tol::witness()).unwrap();
    let read = |net: NurbsSurface<f64>| simply_connected(&Surface::Nurbs(Arc::new(net)), band);
    assert!(read(dome()), "the dome");
    let (zero, escalate) = (band.zero(), band.escalate());
    for (gap, open) in [
        (0.0, false),
        (0.5 * zero, false),
        // The rows' gaps run from the first's to 1.3 times it.
        (2.0 * zero, false),
        (0.7 * escalate, false),
        (2.0 * escalate, true),
    ] {
        let wall = barrel(1.0, gap);
        assert_eq!(read(wall.transposed()), open, "closed in v, {gap:e} apart");
        assert_eq!(read(wall), open, "closed in u, {gap:e} apart");
    }
}

/// A sheet ruled from a segment of the x axis, `foot` to each side of the
/// origin, up to a curve round the z axis at `z = 1`. Its bottom row runs the
/// segment out and back at one speed, folded at the double knot `u = ½`, and
/// is one point, a cone's apex, where `foot` is zero. Its two sides leave one
/// point of that row and stand `0.3` apart at the rim, which is smooth.
fn slit_sheet(foot: f64) -> NurbsSurface<f64> {
    let rim = [
        (1.0, 0.0),
        (-1.0, 1.5),
        (-1.0, 0.0),
        (-1.0, -1.5),
        (1.0, -0.3),
    ];
    let along = [1.0, 0.0, -1.0, 0.0, 1.0];
    let control = rim
        .iter()
        .zip(along)
        .flat_map(|(&(x, y), s)| [Point3::new(s * foot, 0.0, 0.0), Point3::new(x, y, 1.0)])
        .collect();
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        control,
        vec![1.0; 10],
    )
    .unwrap()
}

/// The generator of a [`slit_sheet`] at `u`, from its bottom row to its rim.
fn sheet_generator(net: &NurbsSurface<f64>, key: SurfaceKey, u: f64) -> EdgeCurveSpec<f64> {
    let ends = [0.0, 1.0].map(|v| net.eval(u, v)).to_vec();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            Pcurve::iso_column(u, (0.0, 1.0), (0.0, 1.0)),
        ),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(net.knot_values_v().clone(), ends, vec![1.0; 2]).unwrap(),
        ))),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// The bottom row of a [`slit_sheet`] (`v = 0`) or its rim (`v = 1`), over
/// `span`.
fn sheet_row(
    net: &NurbsSurface<f64>,
    key: SurfaceKey,
    v: f64,
    span: (f64, f64),
) -> EdgeCurveSpec<f64> {
    let first = if v == 0.0 { 0 } else { 1 };
    let row = net
        .control()
        .iter()
        .skip(first)
        .step_by(2)
        .copied()
        .collect();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_row(v, span, span)),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(net.knot_values_u().clone(), row, vec![1.0; 5]).unwrap(),
        ))),
        param_start: span.0,
        param_end: span.1,
    }
}

/// **An edge along which an open net meets itself is not killed.** The
/// sheet over a folded segment is cut by its generator at `u = ½`, so its two
/// faces meet along that and along the fold. The fold's two halves run on two
/// stretches of the chart's bottom side, so a face without it has an outline
/// that closes in space alone. With the generator gone the fold's far end is
/// free, and no singular point of the chart, so nothing before the outline's
/// reading keeps it.
///
/// Red where the outline is read only after a kill that makes a ring.
#[test]
fn an_edge_where_an_open_net_meets_itself_stays() {
    let tol = Tol::witness();
    let net = slit_sheet(0.5);
    let band = Band::linear(tol).unwrap();
    assert!(
        simply_connected(&Surface::Nurbs(Arc::new(net.clone())), band),
        "its sides are decided apart at the rim"
    );
    let turn = net.eval(0.5, 0.0);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(turn, FaceSense::ALONG).unwrap();
    // The seed is the sheet's other side, on a plane of its own.
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Plane {
                frame: geom::Frame::new(
                    turn,
                    -geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
            },
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    let key = body.add_surface(Surface::Nurbs(Arc::new(net.clone())));
    let line = |u| sheet_generator(&net, key, u);
    let row = |v, span| sheet_row(&net, key, v, span);
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let sheet = FaceSurface::Shared {
        key,
        sense: FaceSense::ALONG,
    };
    // From the fold's turn up the middle generator and along the fold, then
    // up each side to the rim and along it to the middle.
    let middle = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            net.eval(0.5, 1.0),
            line(0.5),
            tol,
        )
        .unwrap();
    let fold = body
        .mev(
            fan(middle.he_plus),
            net.eval(1.0, 0.0),
            row(0.0, (0.5, 1.0)),
            tol,
        )
        .unwrap();
    let first = body
        .mev(fan(fold.he_minus), net.eval(0.0, 1.0), line(0.0), tol)
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: first.he_minus,
            he2: middle.he_minus,
        },
        row(1.0, (0.0, 0.5)),
        sheet.clone(),
        tol,
    )
    .unwrap();
    let last = body
        .mev(fan(first.he_plus), net.eval(1.0, 1.0), line(1.0), tol)
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: middle.he_minus,
            he2: last.he_minus,
        },
        row(1.0, (0.5, 1.0)),
        sheet,
        tol,
    )
    .unwrap();
    let was = counts(&body);
    assert_eq!(was, [3, 6, 5], "the sheet's two faces and its back");
    let outcome = body.merge_coplanar_faces(tol).expect("a curved run skips");
    assert!(
        outcome.groups.is_empty()
            && matches!(
                &outcome.skipped[..],
                [skip] if matches!(
                    skip.reason,
                    MergeCoplanarError::Pcurve {
                        source: crate::PcurveMintError::LoopDiscontinuity { .. }
                    }
                )
            ),
        "{outcome:?}"
    );
    assert_eq!(counts(&body), was, "the body is as it was found");
}

/// What closes a [`cut_wall`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Closed {
    /// One face over everything, its plane holding none of its edges: for
    /// a wall whose sides stand too near for an edge from one to the other.
    OneFace,
    /// The planes of its feet, its tops and its two sides.
    Planes,
    /// Those, the two sides' feet being one vertex.
    PlanesFromOneFoot,
}

/// The half-edge of `face`'s outline that starts at `vertex`.
fn out_of(body: &Body<f64>, face: FaceKey, vertex: VertexKey) -> HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the outline is a cycle")
    };
    let mut leaving = body.loop_cycle(first).unwrap();
    leaving.retain(|&he| body.get_half_edge(he).unwrap().start == vertex);
    let [he] = leaving[..] else {
        panic!("{} half-edges leave there", leaving.len())
    };
    he
}

/// **`net` as two faces of one record**, cut by its generator at `u = ½`,
/// that generator two edges: a run whose second edge is a same-face edge
/// once the first is gone. `net` has a [`barrel`]'s knots, its feet at
/// `z = 0`, its tops at `z = 1` and its two sides in the plane `y = 0`.
fn cut_wall(net: &NurbsSurface<f64>, closed: Closed, tol: Tol) -> Body<f64> {
    let (x, y, z) = (
        geom_core::Vec3::unit_x(),
        geom_core::Vec3::unit_y(),
        geom_core::Vec3::unit_z(),
    );
    let plane = |v: f64, normal| Surface::Plane {
        frame: geom::Frame::new(net.eval(0.0, v), normal, x),
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(net.eval(0.0, 0.0), FaceSense::ALONG).unwrap();
    // The planes are put under their faces last, once their edges stand.
    let key = if closed == Closed::OneFace {
        let back = FaceSurface::New {
            surface: plane(0.0, -y),
            sense: FaceSense::ALONG,
        };
        body.set_face_surface(seed.face, back).unwrap();
        body.add_surface(Surface::Nurbs(Arc::new(net.clone())))
    } else {
        let wall = FaceSurface::New {
            surface: Surface::Nurbs(Arc::new(net.clone())),
            sense: FaceSense::ALONG,
        };
        body.set_face_surface(seed.face, wall).unwrap()
    };
    let sheet = || FaceSurface::Shared {
        key,
        sense: FaceSense::ALONG,
    };
    // The generator at `u`: the quadratic through its foot, middle and top.
    let generator = |u: f64| {
        let [foot, middle, top] = [0.0, 0.5, 1.0].map(|v| net.eval(u, v));
        let control = vec![
            foot,
            middle + (middle - foot) * 0.5 - (top - middle) * 0.5,
            top,
        ];
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let span = (0.0, 1.0);
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_column(u, span, span)),
            carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
                NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap(),
            ))),
            param_start: 0.0,
            param_end: 1.0,
        }
    };
    let row = |span, v| rim(net, key, geom_brep::ChartAxis::U, span, v);
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let foot = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            net.eval(0.5, 0.0),
            row((0.0, 0.5), 0.0),
            tol,
        )
        .unwrap();
    let cut = body
        .mev(fan(foot.he_minus), net.eval(0.5, 1.0), generator(0.5), tol)
        .unwrap();
    let first = body
        .mev(fan(foot.he_plus), net.eval(0.0, 1.0), generator(0.0), tol)
        .unwrap();
    body.mef(
        chords(first.he_minus, cut.he_minus),
        row((0.0, 0.5), 1.0),
        sheet(),
        tol,
    )
    .unwrap();
    let one_foot = closed == Closed::PlanesFromOneFoot;
    let (last, last_foot) = if one_foot {
        let last = body
            .mev(fan(first.he_plus), net.eval(1.0, 1.0), generator(1.0), tol)
            .unwrap();
        (last, None)
    } else {
        let foot = body
            .mev(
                fan(foot.he_minus),
                net.eval(1.0, 0.0),
                row((0.5, 1.0), 0.0),
                tol,
            )
            .unwrap();
        let last = body
            .mev(fan(foot.he_minus), net.eval(1.0, 1.0), generator(1.0), tol)
            .unwrap();
        (last, Some(foot.vertex))
    };
    body.mef(
        chords(cut.he_minus, last.he_minus),
        row((0.5, 1.0), 1.0),
        sheet(),
        tol,
    )
    .unwrap();
    let mut planes = Vec::new();
    let mut on = |v, normal, face| {
        planes.push(Rechart::new(plane(v, normal), face, FaceSense::ALONG));
    };
    if one_foot {
        let feet = body
            .mef(
                chords(foot.he_minus, last.he_plus),
                row((0.5, 1.0), 0.0),
                sheet(),
                tol,
            )
            .unwrap();
        on(0.0, -z, feet.face);
    }
    if closed != Closed::OneFace {
        // Across the sides' plane, along the tops and along the feet.
        let mut across = |from, to, v| {
            let ends = [from, to].map(|v| out_of(&body, seed.face, v));
            let line = EdgeCurveSpec::line_between(
                *body
                    .get_point(body.get_vertex(from).unwrap().point)
                    .unwrap(),
                *body.get_point(body.get_vertex(to).unwrap().point).unwrap(),
            );
            let cap = body.mef(chords(ends[0], ends[1]), line, sheet(), tol);
            on(v, if v == 0.0 { -z } else { z }, cap.unwrap().face);
        };
        across(first.vertex, last.vertex, 1.0);
        if let Some(last_foot) = last_foot {
            across(last_foot, seed.vertex, 0.0);
        }
        on(0.0, -y, seed.face);
        body.set_face_surfaces_describing(planes, &[], tol).unwrap();
    }
    body.split_edge(cut.edge, 0.5, tol).unwrap();
    body
}

/// The merge takes `body`'s one run whole, two faces and the two edges
/// between them.
#[track_caller]
fn assert_merged(mut body: Body<f64>, tol: Tol) {
    let [faces, edges, vertices] = counts(&body);
    let outcome = body
        .merge_coplanar_faces_unjoined(crate::merge_faces::WallCuts::Settled, tol)
        .expect("the run merges");
    assert!(
        outcome.skipped.is_empty() && outcome.groups.len() == 1,
        "{outcome:?}"
    );
    assert_eq!(counts(&body), [faces - 1, edges - 2, vertices - 1]);
}

/// A wall [`cut_wall`] cuts, its two sides `gap` times the band's zero
/// apart at their ends and `1.3` times that in the middle.
fn nearly_closed(gap: f64, closed: Closed, tol: Tol) -> Body<f64> {
    let zero = Band::linear(tol).unwrap().zero();
    cut_wall(&barrel(1.0, gap * zero), closed, tol)
}

/// **A wall whose sides stand in the band of each other keeps its cut**:
/// past the band's zero they are not decided one, and until some matched
/// pair of their control points is past its escalate, ten times that,
/// they are not decided apart.
///
/// Red where a gap in the band reads as open.
#[test]
fn a_nearly_closed_walls_cut_stays_where_its_sides_are_undecided() {
    let tol = Tol::witness();
    for gap in [1.01, 3.0, 7.0] {
        assert_kept(nearly_closed(gap, Closed::OneFace, tol), tol);
    }
}

/// **A nearly closed wall whose sides are decided apart loses its cut**:
/// just past the band's escalate, and a hundred times that.
///
/// Red where a kind list keeps every spline wall's cut.
#[test]
fn a_nearly_closed_walls_cut_goes_where_its_sides_are_decided_apart() {
    let tol = Tol::witness();
    for gap in [10.1, 1000.0] {
        assert_merged(nearly_closed(gap, Closed::Planes, tol), tol);
    }
}

/// **A wall whose two sides meet at their feet alone merges whole**: the
/// one vertex there is two corners of the chart, and the merged outline
/// passes both.
#[test]
fn a_wall_whose_sides_meet_at_one_end_merges_whole() {
    let tol = Tol::witness();
    let wall = barrel(1.0, 0.0);
    let mut control = wall.control().to_vec();
    let last = control.len() - 1;
    control[last - 1].x -= 0.1;
    control[last].x -= 0.2;
    let weights = vec![1.0; control.len()];
    let (u, v) = (wall.knot_values_u().clone(), wall.knot_values_v().clone());
    let net = NurbsSurface::new(u, v, control, weights).unwrap();
    assert_merged(cut_wall(&net, Closed::PlanesFromOneFoot, tol), tol);
}

/// **A strut that ends where its face's chart collapses stays**: the face
/// needs a vertex there. From a cone's rim to its apex, on a net whose first
/// row is the apex, the strut is refused; one along the rim, its free end a
/// regular point, is planned.
#[test]
fn a_strut_to_a_collapsed_side_is_not_pruned() {
    let tol = Tol::witness();
    let net = slit_sheet(0.0);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(net.eval(0.5, 0.0), FaceSense::ALONG).unwrap();
    let wall = FaceSurface::New {
        surface: Surface::Nurbs(Arc::new(net.clone())),
        sense: FaceSense::ALONG,
    };
    let key = body.set_face_surface(seed.face, wall).unwrap();
    let up = sheet_generator(&net, key, 0.5);
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let up = body.mev(lone, net.eval(0.5, 1.0), up, tol).unwrap();
    let along = MevSite::Fan {
        he1: up.he_minus,
        he2: up.he_minus,
    };
    let along = body
        .mev(
            along,
            net.eval(1.0, 1.0),
            sheet_row(&net, key, 1.0, (0.5, 1.0)),
            tol,
        )
        .unwrap();
    let band = Band::linear(tol).unwrap();
    let planned = |edge| {
        let toward = body.toward_free_end(edge).expect("a strut");
        body.plan_strut_prune(seed.face, toward, band)
            .map(|plan| plan.free)
    };
    assert_eq!(planned(up.edge), Err(StrutRefusal::Singular), "to the apex");
    assert_eq!(planned(along.edge), Ok(along.vertex), "along the rim");
}

/// Every edge between `faces`, in arena order.
fn between(body: &Body<f64>, faces: [FaceKey; 2]) -> Vec<EdgeKey> {
    let want = BTreeSet::from(faces);
    let sides = |e| BTreeSet::from(crate::wedge_reach::edge_faces(body, e));
    body.edges()
        .map(|(e, _)| e)
        .filter(|&e| sides(e) == want)
        .collect()
}

/// How the second record of [`on_two_records`] holds the first's net.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Copied {
    /// Running alike.
    Alike,
    /// With its channels exchanged, so its chart faces the other way.
    Exchanged,
    /// With its first channel run backwards, so its chart faces the other
    /// way.
    Reversed,
    /// Over a domain twice as long in its first channel: one surface, and
    /// another map.
    Stretched,
}

impl Copied {
    fn net(self, net: &NurbsSurface<f64>) -> NurbsSurface<f64> {
        match self {
            Self::Alike => net.clone(),
            Self::Exchanged => net.transposed(),
            Self::Stretched => {
                let knots = net.knot_values_u();
                let long = knots.values().iter().map(|k| 2.0 * k).collect();
                NurbsSurface::new(
                    KnotVector::clamped(long, knots.degree()).unwrap(),
                    net.knot_values_v().clone(),
                    net.control().to_vec(),
                    vec![1.0; net.control().len()],
                )
                .unwrap()
            }
            Self::Reversed => {
                let (_, rows) = net.control_counts();
                let columns = net.control().chunks(rows).rev();
                let control: Vec<_> = columns.flatten().copied().collect();
                let knots = net.knot_values_u();
                let (lo, hi) = knots.domain();
                let back = knots.values().iter().rev().map(|k| lo + hi - k).collect();
                NurbsSurface::new(
                    KnotVector::clamped(back, knots.degree()).unwrap(),
                    net.knot_values_v().clone(),
                    control,
                    vec![1.0; net.control().len()],
                )
                .unwrap()
            }
        }
    }

    /// `image` in `net`'s chart over `span`, in the copy's chart.
    fn image(self, image: &Pcurve<f64>, net: &NurbsSurface<f64>, span: (f64, f64)) -> Pcurve<f64> {
        if self == Self::Alike {
            return image.clone();
        }
        let (lo, hi) = net.knot_values_u().domain();
        let there = |p: Point2<f64>| match self {
            Self::Alike => (p.x, p.y),
            Self::Exchanged => (p.y, p.x),
            Self::Reversed => (lo + hi - p.x, p.y),
            Self::Stretched => (2.0 * p.x, p.y),
        };
        if let Pcurve::General(curve) = image {
            // The two charts differ by an affine map, which takes a curve's
            // control points to its image's.
            let control = curve.control().iter().map(|&p| there(p));
            let control = control.map(|(x, y)| Point2::new(x, y)).collect();
            let curve = NurbsCurve2::new(
                curve.knot_values().clone(),
                control,
                curve.weights().to_vec(),
            );
            return Pcurve::General(Arc::new(curve.unwrap()));
        }
        let [p, q] = [span.0, span.1].map(|t| there(image.eval(t)));
        if p.0 == q.0 {
            Pcurve::iso_column(p.0, (p.1, q.1), span)
        } else {
            assert!(p.1 == q.1, "{image:?} is an iso line");
            Pcurve::iso_row(p.1, (p.0, q.0), span)
        }
    }
}

/// `body`, whose `faces` are two faces of one spline record, with the
/// second moved onto a record of its own holding the same net as `how`
/// says, and the iso lines between the two described in the chart that
/// `named` of them wears.
fn on_two_records(
    body: &mut Body<f64>,
    faces: [FaceKey; 2],
    (how, named): (Copied, usize),
    tol: Tol,
) {
    let [first, second] = faces.map(|f| body.get_face(f).unwrap().clone());
    let Surface::Nurbs(net) = body.get_surface(first.surface).unwrap().clone() else {
        panic!("the wall is a spline")
    };
    let copy = body.add_surface(Surface::Nurbs(Arc::new(how.net(&net))));
    let turned = matches!(how, Copied::Exchanged | Copied::Reversed);
    let sense = FaceSense::of_same_sense(second.sense.same_sense() != turned);
    let charts = vec![Rechart::shared(copy, faces[1], sense)];
    let cut = between(body, faces);
    let mut specs = body.carried_redescriptions(&charts).unwrap();
    let own = body.run_edges(&body.proven_face(faces[1]).half_edges());
    for edge in own.into_iter().collect::<BTreeSet<_>>() {
        let mut spec = body.proven_edge(edge).certified().unwrap().restated_spec();
        let span = (spec.param_start, spec.param_end);
        let EdgeDescriptionSpec::Chart {
            surface,
            image: Some(image),
            ..
        } = &mut spec.description
        else {
            assert!(!cut.contains(&edge), "the cut is described in the chart");
            continue;
        };
        if *surface != first.surface {
            continue;
        }
        if !cut.contains(&edge) || named == 1 {
            *surface = copy;
            **image = how.image(image, &net, span);
        }
        specs.retain(|(e, _)| *e != edge);
        specs.push((edge, spec.description));
    }
    // Each cut edge names one of its two records, which vouches for no side
    // on the other: the door's refusal, lifted, since both hold one net.
    body.lifting_rechart_refusals_for_tests(|body| {
        body.set_face_surfaces_describing(charts, &Redescription::keeping_curves(specs), tol)
    })
    .unwrap();
    crate::mint_pcurves(body, tol).unwrap();
    for edge in cut {
        let described = body.proven_edge(edge).certified().unwrap().restated_spec();
        assert!(
            matches!(
                described.description,
                EdgeDescriptionSpec::Chart { surface, .. }
                    if surface == [first.surface, copy][named]
            ),
            "{described:?}"
        );
    }
}

/// What a refused operation leaves as it was: the cells, each face's
/// record, each edge's curve and description, and the surfaces.
fn state(body: &Body<f64>) -> String {
    let faces: Vec<_> = body.faces().map(|(k, f)| (k, f.clone())).collect();
    let edges: Vec<_> = body
        .edges()
        .map(|(k, e)| (k, e.clone(), body.proven_edge(k).curve().clone()))
        .collect();
    let surfaces: Vec<_> = body.surfaces.keys().collect();
    format!("{:?} {faces:?} {edges:?} {surfaces:?}", counts(body))
}

/// Every pose of two faces on two records: how the second holds the net,
/// which of the two the cut is described on, and which is listed first,
/// whose record is then the kept one. On a net over a longer domain no
/// certificate takes the cut's image, so there the cut is described on the
/// first alone.
fn poses() -> impl Iterator<Item = (Copied, usize, usize)> {
    [
        Copied::Alike,
        Copied::Exchanged,
        Copied::Reversed,
        Copied::Stretched,
    ]
    .into_iter()
    .flat_map(|how| [(how, 0, 0), (how, 0, 1), (how, 1, 0), (how, 1, 1)])
    .filter(|&(how, named, _)| how != Copied::Stretched || named == 0)
}

/// **A notch on a record of its own merges back, whichever record is kept
/// and whichever the cut is described on.** The act leaves the notch and
/// the rest on one record, where the three edges between them would be
/// described anew, and the surgery deletes them. The fourteen bodies have the
/// domed cube's cells and volume, and one kept face.
///
/// Red where the act certifies an edge the surgery deletes: four of the
/// first twelve refuse, their edges' images stated on a net that runs
/// otherwise.
#[test]
fn a_notch_on_its_own_record_merges_back_whichever_record_is_kept() {
    let tol = Tol::witness();
    let mut kept = Vec::new();
    for (how, named, listed) in poses() {
        let (mut body, faces) = notched_dome(tol);
        on_two_records(&mut body, faces, (how, named), tol);
        let outcome = body
            .merge_coplanar_faces_glued(&[(faces[listed], faces[1 - listed])], tol)
            .unwrap_or_else(|e| panic!("{how:?}, named {named}, listed {listed}: {e:?}"));
        assert!(outcome.skipped.is_empty(), "{outcome:?}");
        let [group] = &outcome.groups[..] else {
            panic!("one run: {outcome:?}")
        };
        assert_eq!(counts(&body), [6, 12, 8], "the domed cube");
        kept.push((group.kept, group.killed_edges.clone()));
        let body = crate::finish(crate::Built::of(body), tol).expect("at rest");
        let read = crate::test_support::volume_at("the domed cube", &body, tol, 1e-4);
        crate::test_support::assert_volume_near(
            "the domed cube",
            read.volume,
            read.volume_pad,
            1.0 + 1.6 / 36.0,
            1e-9,
        );
    }
    assert!(kept.iter().all(|k| *k == kept[0]), "{kept:?}");
}

/// **An edge the surgery leaves between the two faces rests on the kept
/// record, or refuses by name.** A closed wall's cuts stay. Where the cut's image holds on the kept record the run is one
/// recorded skip, its two faces on one record, and each edge's image runs
/// along the edge on it. Where the cut is described on the other record,
/// whose net runs exchanged, backwards or over another domain, its image
/// lies elsewhere on the kept one:
/// the gate measures that against the edge's own curve, and the merge
/// refuses naming the edge and both faces, with the operand as it was
/// handed in, though the act and part of the surgery had run.
///
/// Red where the merge never asks for the edges it withheld: tier 2 then
/// refuses them for having no carrier, naming no face. And where the act
/// states no image: the skips refuse too.
#[test]
fn an_edge_that_outlives_the_merge_rests_or_refuses_by_name() {
    let tol = Tol::witness();
    let found = barrel_solid(&barrel(1.0, 0.0), (0.25, 0.75), tol);
    let faces = side_by_side(std::slice::from_ref(&found)).1[0];
    for (how, named, listed) in poses() {
        let at = format!("{how:?}, named {named}, listed {listed}");
        let mut body = found.clone();
        on_two_records(&mut body, faces, (how, named), tol);
        let was = state(&body);
        let cut = between(&body, faces);
        let merged = body.merge_coplanar_faces_glued_unjoined(
            &[faces_as_one_class(
                &body,
                [faces[listed], faces[1 - listed]],
            )],
            &std::collections::BTreeMap::new(),
            crate::merge_faces::WallCuts::Settled,
            tol,
        );
        if how == Copied::Alike || named == listed {
            let outcome = merged.unwrap_or_else(|e| panic!("{at}: {e:?}"));
            assert_eq!(outcome.skipped.len(), 1, "{at}: {outcome:?}");
            assert!(outcome.groups.is_empty(), "{at}: {outcome:?}");
            let [a, b] = faces.map(|f| body.get_face(f).unwrap().surface);
            assert_eq!(a, b, "{at}: one record");
            rests_where_it_runs(&body, &cut, tol);
            crate::mint_pcurves(&mut body, tol).unwrap();
            let body = crate::finish(crate::Built::of(body), tol).expect("at rest");
            let read = crate::test_support::volume_at(&at, &body, tol, 1e-4);
            crate::test_support::assert_volume_near(
                &at,
                read.volume,
                read.volume_pad,
                barrel_volume(),
                1e-9,
            );
            continue;
        }
        let refused = merged.expect_err(&at);
        let MergeCoplanarError::OneRecordUncertified {
            error:
                EulerOpError::OutlivesMerge {
                    edge,
                    faces: sides,
                    ref error,
                },
        } = refused
        else {
            panic!("{at}: {refused:?}")
        };
        // The image lies elsewhere, measured against the edge's curve.
        assert!(
            matches!(**error, geom_brep::CertifyError::StatedImageMissed { .. }),
            "{at}: {error:?}"
        );
        assert!(cut.contains(&edge), "{at}: {edge:?} is one of {cut:?}");
        assert_eq!(BTreeSet::from(sides), BTreeSet::from(faces), "{at}");
        assert_eq!(state(&body), was, "{at}: the operand is untouched");
    }
}

/// Each of `cut` is described in the chart of the one record its two faces
/// wear, by an image that runs along the edge's own curve within ε.
fn rests_where_it_runs(body: &Body<f64>, cut: &[EdgeKey], tol: Tol) {
    for &edge in cut {
        let curve = body.proven_edge(edge).certified().unwrap();
        let EdgeDescription::Chart(chart) = curve.description() else {
            panic!("{edge:?} rests in a chart: {:?}", curve.description())
        };
        for face in crate::wedge_reach::edge_faces(body, edge) {
            assert_eq!(body.get_face(face).unwrap().surface, chart.surface);
        }
        let Ok(Surface::Nurbs(net)) = body.get_surface(chart.surface) else {
            panic!("the kept record is the wall's")
        };
        let (t0, t1) = curve.params();
        for k in 0..=8 {
            let t = t0 + (t1 - t0) * f64::from(k) / 8.0;
            let at = chart.pcurve.eval(t);
            let off = (net.eval(at.x, at.y) - curve.carrier().eval(t)).norm();
            assert!(off <= tol.eps(), "{edge:?} stands {off:e} off its image");
        }
    }
}

/// `faces` as the class a glue proposes, the first's record listed first.
fn faces_as_one_class<const N: usize>(body: &Body<f64>, faces: [FaceKey; N]) -> Vec<Wearer> {
    faces
        .map(|f| {
            let face = body.get_face(f).unwrap();
            Wearer {
                record: face.surface,
                face: f,
                facing: face.sense.same_sense(),
                moves: moved_closure(body, &[f]),
            }
        })
        .to_vec()
}

/// **Nothing can read an edge the merge withholds, and no other caller of
/// the act withholds one.** Before the surgery the three edges of the cut
/// have no carrier, no row and no description, and tier 2 refuses the body
/// for each. The act alone, as an n-ary operation takes it, certifies all
/// three, and refuses where their images do not hold on the kept record.
#[test]
fn a_withheld_edge_has_nothing_to_read_and_the_act_alone_withholds_none() {
    let tol = Tol::witness();
    let site = crate::policy_lane::KernelSite::OneRecord;
    let band = Band::linear(tol).unwrap();
    let (mut body, faces) = notched_dome(tol);
    on_two_records(&mut body, faces, (Copied::Exchanged, 1), tol);
    let cut = between(&body, faces);
    assert_eq!(cut.len(), 3, "the notch's chain");
    let class = faces_as_one_class(&body, faces);
    let token = crate::one_record::mint(&body, &class, band)
        .expect("the nets are one")
        .expect("two records");

    let was = state(&body);
    let alone = body.one_record(site, &token, tol);
    assert!(
        matches!(alone, Err(EulerOpError::DescriptionUncertified { .. })),
        "{alone:?}"
    );
    assert_eq!(state(&body), was, "the operand is untouched");

    let withheld = body.one_record_before_surgery(site, &token, tol).unwrap();
    let mut held: Vec<_> = withheld.into_edges().into_iter().map(|(e, _)| e).collect();
    held.sort_unstable();
    assert_eq!(held, cut, "the cut's edges, and no other");
    for &edge in &cut {
        assert!(body.proven_edge(edge).certified().is_none());
        let e = body.get_edge(edge).unwrap();
        let halves = [e.he_plus, e.he_minus];
        assert!(halves.iter().all(|&h| body.pcurve(h).is_none()));
    }
    let refused = crate::validate_closed(&body).expect_err("mid-surgery");
    let named: Vec<_> = refused
        .iter()
        .map(|e| match e {
            ValidationError::NoCarrierAtRest { edge } => *edge,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(named, cut);
}

/// `parts` in one body, in the order given, and the two faces of each
/// part's wall.
fn side_by_side<const N: usize>(parts: &[Body<f64>]) -> (Body<f64>, Vec<[FaceKey; N]>) {
    let [first, rest @ ..] = parts else {
        panic!("a part")
    };
    let mut body = first.clone();
    let mut faces = Vec::new();
    let mut seen = BTreeSet::new();
    let mut read = |body: &Body<f64>| {
        let fresh: Vec<FaceKey> = body
            .faces()
            .filter(|(_, f)| matches!(body.get_surface(f.surface), Ok(Surface::Nurbs(_))))
            .map(|(k, _)| k)
            .filter(|&k| seen.insert(k))
            .collect();
        faces.push(fresh.try_into().expect("each part's spline faces"));
    };
    read(&body);
    for part in rest {
        crate::instance::graft_disjoint(&mut body, part).unwrap();
        read(&body);
    }
    (body, faces)
}

/// A body with its keys left out: each face's surface, sense and edges,
/// each edge by its ends and middle, and by its image where its two faces
/// wear one record, and how many faces wear each face's record. An edge
/// between two records may be described in one's chart or on the pair, by
/// which record is kept, and which it is is left out.
fn unkeyed(body: &Body<f64>) -> Vec<String> {
    let mut out: Vec<String> = body
        .faces()
        .map(|(key, face)| {
            let worn = body.faces().filter(|(_, f)| f.surface == face.surface);
            let mut edges: Vec<String> = body
                .run_edges(&body.proven_face(key).half_edges())
                .into_iter()
                .map(|edge| {
                    let curve = body.proven_edge(edge).certified().unwrap();
                    let (t0, t1) = curve.params();
                    let mut ends = [t0, t1].map(|t| format!("{:?}", curve.carrier().eval(t)));
                    ends.sort();
                    let middle = curve.carrier().eval(t0 + (t1 - t0) / 2.0);
                    let sides = crate::wedge_reach::edge_faces(body, edge)
                        .map(|f| body.get_face(f).unwrap().surface);
                    let image = match curve.description() {
                        EdgeDescription::Chart(chart) if sides[0] == sides[1] => {
                            format!("{:?}", chart.pcurve)
                        }
                        _ => String::new(),
                    };
                    format!("{ends:?} {middle:?} {image}")
                })
                .collect();
            edges.sort();
            let surface = body.get_surface(face.surface).unwrap();
            format!("{surface:?} {:?} {} {edges:?}", face.sense, worn.count())
        })
        .collect();
    out.sort();
    out
}

/// Asserts that every body of `ends` is the first, keys left out.
#[track_caller]
fn one_body(ends: &[(String, Body<f64>)]) {
    let [(_, first), rest @ ..] = ends else {
        panic!("a body")
    };
    let first = unkeyed(first);
    for (at, body) in rest {
        assert!(unkeyed(body) == first, "{at}: another body");
    }
}

/// **A class whose edges outlive its run stops no other run.** A closed
/// wall's cuts rest on the class's record when its run is skipped, and a
/// notched dome beside them merges back: whichever of the two bodies is
/// first in the arena and whichever of the class's faces is listed first,
/// one run merges, one is skipped for its own closure, and the four bodies
/// are one.
///
/// Red where the withheld edges are settled once at the end: the gate of a
/// run staged later refuses the class's edges, so the dome merges in one
/// arena order and is skipped in the other.
#[test]
fn a_class_whose_edges_outlive_its_run_stops_no_other_run() {
    let tol = Tol::witness();
    let mut stays = barrel_solid(&barrel(1.0, 0.0), (0.25, 0.75), tol);
    let faces = side_by_side(std::slice::from_ref(&stays)).1[0];
    on_two_records(&mut stays, faces, (Copied::Alike, 0), tol);
    let dome = notched_dome(tol).0;
    let mut ends = Vec::new();
    for at in [0, 1] {
        let mut parts = vec![dome.clone()];
        parts.insert(at, stays.clone());
        let (found, walls) = side_by_side::<2>(&parts);
        for listed in [0, 1] {
            let pose = format!("{at} in the arena, listed {listed}");
            let mut body = found.clone();
            let class = [walls[at][listed], walls[at][1 - listed]];
            let cut = between(&body, class);
            let outcome = body
                .merge_coplanar_faces_glued_unjoined(
                    &[faces_as_one_class(&body, class)],
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
            let ([group], [skip]) = (&outcome.groups[..], &outcome.skipped[..]) else {
                panic!("{pose}: {outcome:?}")
            };
            assert_eq!(group.killed_edges.len(), 3, "{pose}: {group:?}");
            assert!(
                matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. })
                    && skip.faces.iter().all(|f| class.contains(f)),
                "{pose}: {skip:?}"
            );
            rests_where_it_runs(&body, &cut, tol);
            ends.push((pose, body));
        }
    }
    one_body(&ends);
}

/// **A run whose own surgery refuses is skipped alone.** A closed wall cut
/// in two, and a part of a wall like it that holds one cut, each on two
/// records, are one class of four faces and two runs: the part merges into
/// one face, the cut wall is
/// skipped with its cuts resting on the one record, and whichever of the
/// four faces is listed first and whichever body is first in the arena, the
/// body is one.
#[test]
fn a_run_that_refuses_is_skipped_without_its_classs_others() {
    let tol = Tol::witness();
    let wall = barrel(1.0, 0.0);
    let mut cut = barrel_solid(&wall, (0.25, 0.75), tol);
    let faces = side_by_side(std::slice::from_ref(&cut)).1[0];
    on_two_records(&mut cut, faces, (Copied::Alike, 0), tol);
    // The part beyond a plane of a wall like it, cut along one generator:
    // two faces that meet along that cut alone.
    let plane = crate::test_support::split_plane(
        Point3::new(0.0, 0.2, 0.0),
        geom_core::Vec3::unit_y(),
        tol,
    );
    let whole = barrel_solid(&wall, (0.25, 0.75), tol);
    let whole = crate::finish(crate::Built::of(whole), tol).expect("at rest");
    // engine-leaves: row work/onedoor/a-merge-row-cuts-its-fixture-with-the-splitting-engine
    let parts = crate::split(&whole, &plane, tol).expect("the plane parts it");
    let mut pane = Body::clone(parts.above.body().expect("the part beyond"));
    pane.pcurves.clear();
    let [host] = side_by_side(std::slice::from_ref(&pane)).1[0];
    let u = 0.3;
    let ends = [0.0, 1.0].map(|v| {
        let at = wall.eval(u, v);
        let on = |e: &EdgeKey| {
            let curve = pane.proven_edge(*e).certified().unwrap();
            let (t0, t1) = curve.params();
            t0 < u && u < t1 && (curve.carrier().eval(u) - at).norm() < tol.eps()
        };
        let rim: Vec<EdgeKey> = pane.edges().map(|(e, _)| e).filter(on).collect();
        let [rim] = rim[..] else {
            panic!("{} rims pass there", rim.len())
        };
        pane.split_edge(rim, u, tol).unwrap().vertex
    });
    let [he1, he2] = ends.map(|v| out_of(&pane, host, v));
    let key = pane.get_face(host).unwrap().surface;
    let along = generator(&wall, key, geom_brep::ChartAxis::U, u);
    pane.mef(
        MefSite::Chords { he1, he2 },
        along,
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    crate::mint_pcurves(&mut pane, tol).unwrap();
    let faces = side_by_side(std::slice::from_ref(&pane)).1[0];
    on_two_records(&mut pane, faces, (Copied::Alike, 0), tol);
    let mut ends = Vec::new();
    for at in [0, 1] {
        let mut parts = vec![pane.clone()];
        parts.insert(at, cut.clone());
        let (found, walls) = side_by_side::<2>(&parts);
        let rim = between(&found, walls[at]);
        for first in 0..4 {
            let pose = format!("the cut wall {at} in the arena, {first} listed first");
            let mut body = found.clone();
            let mut class = [walls[0][0], walls[0][1], walls[1][0], walls[1][1]];
            class.swap(0, first);
            let outcome = body
                .merge_coplanar_faces_glued_unjoined(
                    &[faces_as_one_class(&body, class)],
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
            let ([group], [skip]) = (&outcome.groups[..], &outcome.skipped[..]) else {
                panic!("{pose}: {outcome:?}")
            };
            assert!(walls[1 - at].contains(&group.kept), "{pose}: {group:?}");
            assert_eq!(group.killed_edges.len(), 1, "{pose}: {group:?}");
            assert!(
                matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. })
                    && skip.faces.iter().all(|f| walls[at].contains(f)),
                "{pose}: {skip:?}"
            );
            let records: BTreeSet<_> = [group.kept, walls[at][0], walls[at][1]]
                .map(|f| body.get_face(f).unwrap().surface)
                .into();
            assert_eq!(records.len(), 1, "{pose}: one record");
            rests_where_it_runs(&body, &rim, tol);
            ends.push((pose, body));
        }
    }
    one_body(&ends);
}

/// **A gate that refuses a class sets aside each of its runs, and no other
/// class's.** Two notches are one class of two runs, a third notch beside
/// them is on one record. With an edge torn before the class's gate, both
/// its runs are skipped for that reason, the body as the act left it, and
/// the third merges, whichever of the class is listed first and wherever
/// the third stands in the arena. With nothing torn all three merge.
#[test]
fn a_refusing_gate_sets_aside_its_class_and_no_other() {
    let tol = Tol::witness();
    let plain = notched_dome(tol).0;
    let mut notch = plain.clone();
    let faces = side_by_side(std::slice::from_ref(&notch)).1[0];
    on_two_records(&mut notch, faces, (Copied::Alike, 0), tol);
    let (mut torn, mut whole) = (Vec::new(), Vec::new());
    for at in [0, 1, 2] {
        let mut parts = vec![notch.clone(), notch.clone()];
        parts.insert(at, plain.clone());
        let (found, mut walls) = side_by_side::<2>(&parts);
        let third = walls.remove(at);
        for listed in [0, 1] {
            let pose = format!("the third {at} in the arena, listed {listed}");
            let ([a, b], [c, d]) = (walls[listed], walls[1 - listed]);
            let class = faces_as_one_class(&found, [a, b, c, d]);
            let cuts = walls.iter().flat_map(|&w| between(&found, w));
            let cuts: Vec<EdgeKey> = cuts.collect();
            let mut body = found.clone();
            let outcome = {
                let _armed = ArmedTear::at(TearPoint::SharedGateMeetsAnEdgeWithNoCurve);
                body.merge_coplanar_faces_glued_unjoined(
                    std::slice::from_ref(&class),
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"))
            };
            let ([group], [one, two]) = (&outcome.groups[..], &outcome.skipped[..]) else {
                panic!("{pose}: {outcome:?}")
            };
            assert!(third.contains(&group.kept), "{pose}: {group:?}");
            assert_eq!(one.reason, two.reason, "{pose}");
            assert!(
                matches!(
                    &one.reason,
                    MergeCoplanarError::GroupNotClosed { errors }
                        if matches!(errors[..], [ValidationError::NoCarrierAtRest { edge }]
                            if !cuts.contains(&edge))
                ),
                "{pose}: {one:?}"
            );
            let skipped: BTreeSet<_> = one.faces.iter().chain(&two.faces).copied().collect();
            assert_eq!(skipped, BTreeSet::from([a, b, c, d]), "{pose}");
            assert_eq!(cuts.len(), 6, "{pose}: both chains stand");
            rests_where_it_runs(&body, &cuts, tol);
            torn.push((pose.clone(), body));

            let mut body = found.clone();
            let outcome = body
                .merge_coplanar_faces_glued_unjoined(
                    &[class],
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
            assert_eq!(
                (outcome.groups.len(), outcome.skipped.len()),
                (3, 0),
                "{pose}: {outcome:?}"
            );
            whole.push((pose, body));
        }
    }
    one_body(&torn);
    one_body(&whole);
}

/// **The runs of one class end alike wherever each stands in the arena**,
/// though the act withholds edges of one that rest on neither record. One
/// notch's second record exchanges the channels and names the cut, the
/// other's runs alike, and the four faces are one class. Both merge, and
/// each group comes out in its run's place, whichever notch is first in
/// the arena and whichever face is listed first. The class rests on the
/// record of the face listed first, so there is one body where that is the
/// exchanged net and one where it is not, each of two domed cubes' volume.
///
/// Red where a class's runs are staged one by one, each settled on its own
/// trial: the edges of the run not yet staged are asked to rest, and the
/// exchanged notch's miss.
#[test]
fn a_classs_runs_merge_together_whichever_is_first() {
    let tol = Tol::witness();
    let notch = |how| {
        let mut body = notched_dome(tol).0;
        let faces = side_by_side(std::slice::from_ref(&body)).1[0];
        on_two_records(&mut body, faces, how, tol);
        body
    };
    let (crossed, alike) = (notch((Copied::Exchanged, 1)), notch((Copied::Alike, 0)));
    let (mut on_the_exchanged, mut on_the_other) = (Vec::new(), Vec::new());
    for (first, parts) in [
        ("exchanged", [crossed.clone(), alike.clone()]),
        ("alike", [alike, crossed]),
    ] {
        let (found, walls) = side_by_side::<2>(&parts);
        let faces = [walls[0][0], walls[0][1], walls[1][0], walls[1][1]];
        for listed in 0..4 {
            let pose = format!("{first} first in the arena, listed {listed}");
            let mut order = faces;
            order.rotate_left(listed);
            let mut body = found.clone();
            let class = faces_as_one_class(&body, order);
            let outcome = body
                .merge_coplanar_faces_glued_unjoined(
                    &[class],
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
            assert!(outcome.skipped.is_empty(), "{pose}: {outcome:?}");
            let [one, two] = &outcome.groups[..] else {
                panic!("{pose}: {outcome:?}")
            };
            for (group, wall) in [one, two].into_iter().zip(&walls) {
                assert!(wall.contains(&group.kept), "{pose}: {group:?}");
                assert_eq!(group.killed_edges.len(), 3, "{pose}: {group:?}");
            }
            let kept = [one, two].map(|g| body.get_face(g.kept).unwrap());
            assert_eq!(kept[0].surface, kept[1].surface, "{pose}: one record");
            // The exchanged net faces the other way under the same solid.
            let ends = if kept[0].sense.same_sense() {
                &mut on_the_other
            } else {
                &mut on_the_exchanged
            };
            let mut joined = body.clone();
            joined.merge_coplanar_faces(tol).expect("nothing to merge");
            let joined = crate::finish(crate::Built::of(joined), tol)
                .unwrap_or_else(|e| panic!("{pose}: at rest: {e:?}"));
            let read = crate::test_support::volume_at(&pose, &joined, tol, 1e-4);
            let two_domes = 2.0 * (1.0 + 1.6 / 36.0);
            crate::test_support::assert_volume_near(
                &pose,
                read.volume,
                read.volume_pad,
                two_domes,
                1e-9,
            );
            ends.push((pose, body));
        }
    }
    assert_eq!([on_the_exchanged.len(), on_the_other.len()], [2, 6]);
    one_body(&on_the_exchanged);
    one_body(&on_the_other);
}

/// **Two classes that each withhold edges end each as it would alone.** A
/// wall whose cuts outlive its run and a notch that merges, each on two
/// records and each a class of its own: the notch merges and the wall is
/// skipped for its closure, whichever is first in the arena, whichever
/// class is listed first and whichever face of each.
///
/// Red where a class's stage takes in another class's runs: their act has
/// not run yet.
#[test]
fn two_classes_that_withhold_edges_are_each_staged_alone() {
    let tol = Tol::witness();
    let two = |mut body: Body<f64>, x| {
        let faces = side_by_side(std::slice::from_ref(&body)).1[0];
        on_two_records(&mut body, faces, (Copied::Alike, 1), tol);
        // Apart, so that no reading takes the two walls for one.
        let along = geom_core::RigidMotion::translation(geom_core::Vec3::new(x, 0.0, 0.0));
        crate::transform_rigid(&body, &along.unwrap()).unwrap()
    };
    let wall = barrel_solid(&barrel(1.0, 0.0), (0.25, 0.75), tol);
    let (wall, notch) = (two(wall, 0.0), two(notched_dome(tol).0, 3.0));
    let mut ends = Vec::new();
    for at in [0, 1] {
        let mut parts = vec![notch.clone()];
        parts.insert(at, wall.clone());
        let (found, walls) = side_by_side::<2>(&parts);
        let rim = between(&found, walls[at]);
        for (listed, turned) in [[0, 0], [0, 1], [1, 0], [1, 1]]
            .into_iter()
            .flat_map(|listed| [(listed, false), (listed, true)])
        {
            let pose = format!("the wall {at} in the arena, listed {listed:?}, {turned}");
            let mut body = found.clone();
            let mut classes: Vec<_> = walls
                .iter()
                .zip(listed)
                .map(|(w, first)| faces_as_one_class(&body, [w[first], w[1 - first]]))
                .collect();
            if turned {
                classes.reverse();
            }
            let outcome = body
                .merge_coplanar_faces_glued_unjoined(
                    &classes,
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
            let ([group], [skip]) = (&outcome.groups[..], &outcome.skipped[..]) else {
                panic!("{pose}: {outcome:?}")
            };
            assert!(walls[1 - at].contains(&group.kept), "{pose}: {group:?}");
            assert_eq!(group.killed_edges.len(), 3, "{pose}: {group:?}");
            assert!(
                matches!(skip.reason, MergeCoplanarError::PeriodClosure { .. })
                    && skip.faces.iter().all(|f| walls[at].contains(f)),
                "{pose}: {skip:?}"
            );
            rests_where_it_runs(&body, &rim, tol);
            ends.push((pose, body));
        }
    }
    one_body(&ends);
}

/// The unit cube whose flat top is a spline, with a round island in it: a
/// smooth loop about the top's middle, one closed edge at one vertex.
fn round_islanded(tol: Tol) -> (Body<f64>, [FaceKey; 2]) {
    let domed = dome();
    let mut control = domed.control().to_vec();
    for p in &mut control {
        p.z = 1.0;
    }
    let (u, v) = (domed.knot_values_u(), domed.knot_values_v());
    let net = NurbsSurface::new(u.clone(), v.clone(), control, vec![1.0; 9]).unwrap();
    let (mut body, top) = cube_topped_at(net, tol);
    body.pcurves.clear();
    let key = body.get_face(top).unwrap().surface;
    split_front(&mut body, top, 0.25, tol);
    let from = leaving(&body, top, [0.25, 0.0]);
    let mut up =
        EdgeCurveSpec::line_between(Point3::new(0.25, 0.0, 1.0), Point3::new(0.25, 0.5, 1.0));
    let span = (up.param_start, up.param_end);
    let image = Pcurve::iso_column(0.25, (0.0, 0.5), span);
    up.description = EdgeDescriptionSpec::chart_image(key, image);
    let site = MevSite::Fan {
        he1: from,
        he2: from,
    };
    let stem = body
        .mev(site, Point3::new(0.25, 0.5, 1.0), up, tol)
        .unwrap();
    // Clockwise from above, so the half that runs back bounds the island.
    // The top's chart is its own `x` and `y`, so the loop is its own image.
    let round = [
        [0.25, 0.5],
        [0.25, 0.75],
        [0.75, 0.75],
        [0.75, 0.25],
        [0.25, 0.25],
        [0.25, 0.5],
    ];
    let knots = vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0];
    let knots = KnotVector::clamped(knots, 2).unwrap();
    let flat = round.map(|[x, y]| Point2::new(x, y)).to_vec();
    let raised = round.map(|[x, y]| Point3::new(x, y, 1.0)).to_vec();
    let image = NurbsCurve2::new(knots.clone(), flat, vec![1.0; 6]).unwrap();
    let round = EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
        carrier: geom_brep::StatedCurve::new(Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots, raised, vec![1.0; 6]).unwrap(),
        ))),
        param_start: 0.0,
        param_end: 1.0,
    };
    let closed = MefSite::Chords {
        he1: stem.he_minus,
        he2: stem.he_minus,
    };
    let disc = body.mef(closed, round, FaceSurface::Inherit, tol).unwrap();
    body.kemr(stem.he_plus, stem.he_minus).unwrap();
    crate::mint_pcurves(&mut body, tol).unwrap();
    (body, [top, disc.face])
}

/// **A round island merges whichever of the two faces is listed first**, and
/// its rim is an edge while it is withheld, no point. It is closed on one
/// vertex, so its two ends are one, as a zero-length placeholder's are, and
/// the delete leaves that vertex alone in its ring at once. The act
/// withholds the rim where it is described on the record that goes. On one
/// record from the start, and in every order on two, the body is one: the
/// unit cube, its volume 1.
///
/// Red where the lone vertex's ring goes by a bridge edge, which a spline
/// chart mints no row for: the run is skipped wherever the act leaves the
/// top on its own record. And red where every edge with no carrier whose
/// ends are one point is a placeholder.
#[test]
fn a_round_island_merges_whichever_face_is_listed_first() {
    let tol = Tol::witness();
    let site = crate::policy_lane::KernelSite::OneRecord;
    let band = Band::linear(tol).unwrap();
    let (found, faces) = round_islanded(tol);
    let [faces_found, edges_found, vertices_found] = counts(&found);
    let mut alone = found.clone();
    let outcome = alone
        .merge_coplanar_faces_unjoined(crate::merge_faces::WallCuts::Settled, tol)
        .unwrap();
    let mut merged = vec![("one record".to_owned(), alone, outcome)];
    for (how, named, listed) in poses().filter(|(how, ..)| *how == Copied::Alike) {
        let pose = format!("named {named}, listed {listed}");
        let mut body = found.clone();
        on_two_records(&mut body, faces, (how, named), tol);
        let class = faces_as_one_class(&body, [faces[listed], faces[1 - listed]]);
        let token = crate::one_record::mint(&body, &class, band)
            .expect("the nets are one")
            .expect("two records");
        let mut acted = body.clone();
        let withheld = acted.one_record_before_surgery(site, &token, tol).unwrap();
        let held: Vec<_> = withheld.into_edges().into_iter().map(|(e, _)| e).collect();
        assert_eq!(held.len(), usize::from(named != listed), "{pose}: {held:?}");
        for &rim in &held {
            let halves = acted.edge_halves(rim, acted.get_edge(rim).unwrap());
            assert_ne!(halves.0.face, halves.1.face, "{pose}: between the two");
            assert!(!crate::null::is_placeholder(&acted, rim), "{pose}");
        }
        let outcome = body
            .merge_coplanar_faces_glued_unjoined(
                &[class],
                &std::collections::BTreeMap::new(),
                crate::merge_faces::WallCuts::Settled,
                tol,
            )
            .unwrap_or_else(|e| panic!("{pose}: {e:?}"));
        merged.push((pose, body, outcome));
    }
    assert_eq!(merged.len(), 5);
    let mut ends = Vec::new();
    for (pose, body, outcome) in merged {
        assert!(
            outcome.skipped.is_empty() && outcome.groups.len() == 1,
            "{pose}: {outcome:?}"
        );
        assert_eq!(
            counts(&body),
            [faces_found - 1, edges_found - 1, vertices_found - 1],
            "{pose}"
        );
        ends.push((pose, body));
    }
    one_body(&ends);
    for (pose, mut body) in ends {
        // The join takes the vertex that split the front edge.
        body.merge_coplanar_faces(tol).expect("nothing to merge");
        let body = crate::finish(crate::Built::of(body), tol)
            .unwrap_or_else(|e| panic!("{pose}: at rest: {e:?}"));
        let read = crate::test_support::volume_at(&pose, &body, tol, 1e-4);
        crate::test_support::assert_volume_near(&pose, read.volume, read.volume_pad, 1.0, 1e-9);
    }
}

/// **Two nets that spell one map with other knots or other weights are no
/// class.** The copy's image would hold on either, but the class reading
/// compares nets on one basis alone, so it refuses both before the act,
/// typed, whichever is listed first, with the operand unchanged.
#[test]
fn a_net_respelled_is_refused_by_the_class_before_the_act() {
    let tol = Tol::witness();
    let mut found = islanded(tol);
    let faces = side_by_side(std::slice::from_ref(&found)).1[0];
    on_two_records(&mut found, faces, (Copied::Alike, 0), tol);
    let island = faces
        .into_iter()
        .find(|f| found.get_face(*f).unwrap().rings.is_empty())
        .unwrap();
    let net = dome();
    let heavy = NurbsSurface::new(
        net.knot_values_u().clone(),
        net.knot_values_v().clone(),
        net.control().to_vec(),
        vec![2.0; net.control().len()],
    );
    let respelled = [
        ("a knot more", net.insert_knot_u(0.5, 1).unwrap()),
        ("each weight doubled", heavy.unwrap()),
    ];
    for (what, net) in respelled {
        let mut body = found.clone();
        // One map in both spellings, so every row and image stands.
        let key = body.add_surface(Surface::Nurbs(Arc::new(net)));
        let same = body.get_face(island).unwrap().sense.same_sense();
        body.rechart_in_place(island, (key, same));
        assert_eq!(crate::validate_closed(&body), Ok(()), "{what}");
        let was = state(&body);
        for listed in [0, 1] {
            let class = faces_as_one_class(&body, [faces[listed], faces[1 - listed]]);
            let refused = body
                .merge_coplanar_faces_glued_unjoined(
                    &[class],
                    &std::collections::BTreeMap::new(),
                    crate::merge_faces::WallCuts::Settled,
                    tol,
                )
                .expect_err(what);
            assert!(
                matches!(
                    &refused,
                    MergeCoplanarError::ClassUnheld { refusal }
                        if refusal.reading == ClassReading::Unread(
                            ClassUnread::NoBound(geom::SurfaceKind::Nurbs)
                        )
                ),
                "{what}, listed {listed}: {refused:?}"
            );
            assert_eq!(state(&body), was, "{what}: the operand is untouched");
        }
    }
}
