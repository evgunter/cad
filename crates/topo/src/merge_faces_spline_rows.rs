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

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Band, Point3, Tol, Vec3};

use super::{MergeCoplanarError, simply_connected};
use crate::Body;
use crate::boolean::{Cell, Contact, ContactRecords};
use crate::coincidence::{Cited, Cites};
use crate::construction::{FaceSurface, MefSite, MevSite, Rechart};
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, LoopBoundary, VertexKey};
use crate::geometry::SurfaceKey;
use crate::strut::StrutRefusal;
use crate::test_support_closed_wall::{barrel, barrel_solid, rim};
use crate::test_support_fixtures::{brick, dome};
use crate::test_support_notched_dome::{
    iso, leaving, notched_dome, split_front, strut, unminted_dome,
};

/// The domed cube, its top's middle `[¼, ¾]²` a face of its own in a ring,
/// on one record.
fn islanded(tol: Tol) -> Body<f64> {
    let (mut body, top) = unminted_dome(tol);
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
        .merge_coplanar_faces_unjoined(tol)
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
    let mut body = islanded(tol);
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
        crate::boolean::combine::graft_solids_minted(&mut body, &on_its_corner(at, tol)).unwrap();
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
        .merge_coplanar_faces_unjoined(tol)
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
    assert_eq!(planned(up.edge), Err(StrutRefusal::Curved), "to the apex");
    assert_eq!(planned(along.edge), Ok(along.vertex), "along the rim");
}
