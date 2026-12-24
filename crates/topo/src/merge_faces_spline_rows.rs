//! **The merge door on a spline wall**: whether a run's same-face edges go
//! is read off the wall's net, whose chart has a period only where its two
//! sides meet. The fixture is the cube with a domed top
//! ([`crate::test_support_fixtures::domed_cube`]), its top cut along iso
//! lines of the net, and the solid inside a closed spline wall
//! ([`crate::test_support_closed_wall::barrel_solid`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol};

use super::{MergeCoplanarError, simply_connected};
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary};
use crate::test_support_closed_wall::{barrel, barrel_solid};
use crate::test_support_fixtures::{dome, domed_cube};
use crate::{Body, SurfaceKey};

/// The dome's iso line from `p` to `q`, which share a coordinate and run
/// the way the other grows: the dome's own row or column there, in the
/// chart's parameter.
fn iso(key: SurfaceKey, p: [f64; 2], q: [f64; 2]) -> EdgeCurveSpec<f64> {
    let row = p[1] == q[1];
    let (held, span) = if row {
        (p[1], (p[0], q[0]))
    } else {
        assert!(p[0] == q[0], "{p:?} to {q:?} is one iso line");
        (p[0], (p[1], q[1]))
    };
    let image = if row {
        Pcurve::iso_row(held, span, span)
    } else {
        Pcurve::iso_column(held, span, span)
    };
    let raised = 1.0 + 0.8 * held * (1.0 - held);
    let control = [(0.0, 1.0), (0.5, raised), (1.0, 1.0)]
        .into_iter()
        .map(|(t, z)| {
            if row {
                Point3::new(t, held, z)
            } else {
                Point3::new(held, t, z)
            }
        })
        .collect();
    let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, image),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(knots, control, vec![1.0; 3]).unwrap(),
        )),
        param_start: span.0,
        param_end: span.1,
    }
}

/// The domed cube with its rows dropped, so that its top can be cut and
/// the whole minted after, and the top face.
fn unminted_dome() -> (Body<f64>, FaceKey) {
    let (mut body, top) = domed_cube();
    body.pcurves.clear();
    (body, top)
}

/// The half-edge of `face`'s outline that starts at `(x, y)`.
fn leaving(body: &Body<f64>, face: FaceKey, [x, y]: [f64; 2]) -> HalfEdgeKey {
    let outer = body.get_face(face).unwrap().outer;
    let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the top's outline is a cycle")
    };
    body.loop_cycle(first)
        .unwrap()
        .into_iter()
        .find(|&he| {
            let v = body.get_half_edge(he).unwrap().start;
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            (p.x - x).abs() < 1e-3 && (p.y - y).abs() < 1e-3
        })
        .expect("a corner stands there")
}

/// Splits the domed top's front edge at `x`.
fn split_front(body: &mut Body<f64>, top: FaceKey, x: f64, tol: Tol) {
    let front = body
        .get_half_edge(leaving(body, top, [0.0, 0.0]))
        .unwrap()
        .edge;
    // The outline runs along `+x` there, and no cut yet stands past `x`.
    let curve = body.proven_edge(front).certified().unwrap();
    let (t0, t1) = curve.params();
    let (a, b) = (curve.carrier().eval(t0).x, curve.carrier().eval(t1).x);
    body.split_edge(front, t0 + (t1 - t0) * (x - a) / (b - a), tol)
        .unwrap();
}

/// The strut from the start of `from` along the iso line to `q`.
fn strut(
    body: &mut Body<f64>,
    key: SurfaceKey,
    from: HalfEdgeKey,
    [p, q]: [[f64; 2]; 2],
    tol: Tol,
) -> crate::euler::MevCreated {
    let spec = iso(key, p, q);
    let tip = spec.carrier.eval(spec.param_end);
    let site = MevSite::Fan {
        he1: from,
        he2: from,
    };
    body.mev(site, tip, spec, tol).unwrap()
}

/// The domed cube, its top cut in two by three iso lines: a notch over
/// `[¼, ¾] × [0, ½]` and the rest, on one record.
fn notched(tol: Tol) -> (Body<f64>, [FaceKey; 2]) {
    let (mut body, top) = unminted_dome();
    let key = body.get_face(top).unwrap().surface;
    split_front(&mut body, top, 0.75, tol);
    split_front(&mut body, top, 0.25, tol);
    let [a, b, c, d] = [[0.25, 0.0], [0.25, 0.5], [0.75, 0.5], [0.75, 0.0]];
    let from = leaving(&body, top, a);
    let up = strut(&mut body, key, from, [a, b], tol);
    let across = strut(&mut body, key, up.he_minus, [b, c], tol);
    let he1 = leaving(&body, top, d);
    let chords = MefSite::Chords {
        he1,
        he2: across.he_minus,
    };
    let cut = body
        .mef(chords, iso(key, d, c), FaceSurface::Inherit, tol)
        .unwrap();
    crate::mint_pcurves(&mut body, tol).unwrap();
    (body, [top, cut.face])
}

/// The domed cube, its top's middle `[¼, ¾]²` a face of its own in a ring,
/// on one record.
fn islanded(tol: Tol) -> Body<f64> {
    let (mut body, top) = unminted_dome();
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
    let (mut body, faces) = notched(tol);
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

/// The body a notch's merge leaves is the domed cube: valid at rest, with
/// the volume `1 + 1.6/36`.
#[test]
fn a_notch_merged_back_is_the_domed_cube_at_rest() {
    let tol = Tol::witness();
    let (mut body, _) = notched(tol);
    body.merge_coplanar_faces(tol).expect("the run merges");
    let body = crate::finish(crate::Built::of(body), tol).expect("at rest");
    let read = crate::test_support::volume_at("the domed cube", &body, tol, 1e-4);
    assert!(read.volume_pad < 1e-3, "{}", read.volume_pad);
    crate::test_support::assert_volume_near(
        "the domed cube",
        read.volume,
        read.volume_pad,
        1.0 + 1.6 / 36.0,
        1e-9,
    );
}

/// **An island in an open spline wall stays.** Its rim goes edge by edge
/// until the last, whose two ends are both free: the bridge that would
/// delete that ring is a line chord, which does not lie in the wall.
#[test]
fn an_island_in_an_open_spline_wall_is_left_as_it_stands() {
    let tol = Tol::witness();
    assert_kept(islanded(tol), tol);
}

/// **A closed spline wall keeps its cuts.** The wall's two faces share two
/// generators, and a merge across both would close the period.
#[test]
fn a_closed_spline_walls_two_faces_are_left_as_they_stand() {
    let tol = Tol::witness();
    assert_kept(barrel_solid(&barrel(1.0, 0.0), (0.25, 0.75), tol), tol);
}

/// `net` with its channels exchanged.
fn exchanged(net: &NurbsSurface<f64>) -> NurbsSurface<f64> {
    let (_, rows) = net.control_counts();
    let row = |r| net.control().iter().skip(r).step_by(rows).copied();
    let control: Vec<_> = (0..rows).flat_map(row).collect();
    let weights = vec![1.0; control.len()];
    let (u, v) = (net.knot_values_v().clone(), net.knot_values_u().clone());
    NurbsSurface::new(u, v, control, weights).unwrap()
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
        assert_eq!(read(exchanged(&wall)), open, "closed in v, {gap:e} apart");
        assert_eq!(read(wall), open, "closed in u, {gap:e} apart");
    }
}

/// A cone over the [`barrel`]'s section, its apex at the origin and its rim
/// at `z = 1`, whose two sides are one generator up to `v = ½` and part
/// from there to stand `0.3` apart at the rim.
fn slit_cone() -> NurbsSurface<f64> {
    let wall = barrel(1.0, 0.0);
    let section: Vec<_> = wall.control().iter().step_by(3).copied().collect();
    let last = section.len() - 1;
    let control: Vec<_> = section
        .iter()
        .enumerate()
        .flat_map(|(i, p)| {
            let turned = if i == last { -0.3 } else { 0.0 };
            [
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.5 * p.x, 0.5 * p.y, 0.5),
                Point3::new(p.x, p.y + turned, 1.0),
            ]
        })
        .collect();
    let weights = vec![1.0; control.len()];
    NurbsSurface::new(
        wall.knot_values_u().clone(),
        KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap(),
        control,
        weights,
    )
    .unwrap()
}

/// **An edge along which an open net meets itself is not killed.** The
/// slit cone's sheet is cut by its generator at `u = ½` and by the one its
/// two sides share below `v = ½`, so its two faces meet along both. The
/// second runs down one side of the chart and up the other, and a face
/// without it has an outline that closes in space alone.
///
/// Red where the outline is read only after a kill that makes a ring.
#[test]
fn an_edge_where_an_open_net_meets_itself_stays() {
    let tol = Tol::witness();
    let net = slit_cone();
    let band = Band::linear(tol).unwrap();
    assert!(
        simply_connected(&Surface::Nurbs(Arc::new(net.clone())), band),
        "its sides are decided apart at the rim"
    );
    let apex = Point3::new(0.0, 0.0, 0.0);
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(apex, FaceSense::ALONG).unwrap();
    // The seed is the sheet's other side, on a plane of its own.
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Plane {
                frame: geom::Frame::new(
                    apex,
                    -geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
            },
            sense: FaceSense::ALONG,
        },
    )
    .unwrap();
    let key = body.add_surface(Surface::Nurbs(Arc::new(net.clone())));
    // A generator from `v = a` to `b`, and the rim from `u = a` to `b`.
    let line = |u: f64, span: (f64, f64)| EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_column(u, span, span)),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                net.knot_values_v().clone(),
                [0.0, 0.5, 1.0].map(|v| net.eval(u, v)).to_vec(),
                vec![1.0; 3],
            )
            .unwrap(),
        )),
        param_start: span.0,
        param_end: span.1,
    };
    let rim = |(a, b): (f64, f64)| EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::iso_row(1.0, (a, b), (a, b))),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                net.knot_values_u().clone(),
                net.control().iter().skip(2).step_by(3).copied().collect(),
                vec![1.0; net.control_counts().0],
            )
            .unwrap(),
        )),
        param_start: a,
        param_end: b,
    };
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let sheet = FaceSurface::Shared {
        key,
        sense: FaceSense::ALONG,
    };
    // From the apex up the middle generator and up the shared one, then up
    // each side to the rim and along it to the middle.
    let middle = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            net.eval(0.5, 1.0),
            line(0.5, (0.0, 1.0)),
            tol,
        )
        .unwrap();
    let shared = body
        .mev(
            fan(middle.he_plus),
            net.eval(0.0, 0.5),
            line(0.0, (0.0, 0.5)),
            tol,
        )
        .unwrap();
    let first = body
        .mev(
            fan(shared.he_minus),
            net.eval(0.0, 1.0),
            line(0.0, (0.5, 1.0)),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: first.he_minus,
            he2: middle.he_minus,
        },
        rim((0.0, 0.5)),
        sheet.clone(),
        tol,
    )
    .unwrap();
    let last = body
        .mev(
            fan(first.he_plus),
            net.eval(1.0, 1.0),
            line(1.0, (0.5, 1.0)),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: middle.he_minus,
            he2: last.he_minus,
        },
        rim((0.5, 1.0)),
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
