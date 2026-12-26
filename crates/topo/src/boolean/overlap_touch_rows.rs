//! **A piece's middle within the arc of a touch answers as the touch does**
//! ([`super::overlap`], `crate::touch_arc`).
//!
//! The other cut beside the touch is the end of a window that the boundary
//! pass left unread, which stands wherever the reader's halving put it. A
//! vertex as near to the touch as that takes the touch's own cut away.

#![allow(clippy::unwrap_used)]

use core::f64::consts::PI;

use geom::{Curve3, Surface};
use geom_brep::curve_pair::{MeetingKind, Span};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Band, Point3, Tol};

use super::overlap::{
    CarrierRegion, OverlapRefusal, OverlapUnread, RegionCell, RegionMeets, region_meeting,
};
use crate::body::Body;
use crate::census::arc_interiors::{add_piece, frame};
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};

/// The radius of a lobe, and half the angle it runs over.
const LOBE: (f64, f64) = (0.02, 0.25);

/// A lobe on the unit circle about the frame's centre at the angle `at`,
/// `gap` past touching it: its centre, and the angle of its own middle. It
/// runs on the outer side of the circle, or on the inner.
fn lobe(outer: bool, at: f64, gap: f64) -> (Point3<f64>, f64) {
    let (c, _, u, v) = frame();
    let way = u * at.cos() + v * at.sin();
    if outer {
        (c + way * (1.0 + LOBE.0 + gap), at + PI)
    } else {
        (c + way * (1.0 - LOBE.0 - gap), at)
    }
}

/// The face with an edge along each of `arcs`, a lobe's centre and a span of
/// its angle, in order, joined by lines where they do not meet and closed
/// over `far`.
fn lobed(arcs: &[(Point3<f64>, (f64, f64))], far: Point3<f64>) -> (Body<f64>, FaceKey) {
    let (origin, n, u, _) = frame();
    let tol = Tol::witness();
    let r = LOBE.0;
    let circle = |c| Curve3::circle(c, n, geom_core::Size::fixture(r), u);
    let mut body = Body::<f64>::new();
    let first = circle(arcs[0].0).eval(arcs[0].1.0);
    let seed = body.mvfs(first, FaceSense::ALONG).unwrap();
    let plane = body.add_surface(Surface::Plane {
        frame: geom::Frame::new(origin, n, u),
    });
    let mut at = first;
    let mut ends = None;
    let mut run = |body: &mut Body<f64>, to, spec| {
        let site = match ends {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some((_, last)) => MevSite::Fan {
                he1: last,
                he2: last,
            },
        };
        let e = body.mev(site, to, spec, tol).unwrap();
        ends = Some((ends.map_or(e.he_plus, |(from, _)| from), e.he_minus));
    };
    for &(c, (t0, t1)) in arcs {
        let carrier = circle(c);
        let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
        if (p0 - at).norm() > 1e-12 {
            run(&mut body, p0, EdgeCurveSpec::line_between(at, p0));
        }
        let wall = body.add_surface(Surface::Cylinder {
            frame: geom::Frame::new(c, n, u),
            radius: geom::Radius::fixture(r, tol),
        });
        let middle = carrier.eval(0.5 * (t0 + t1));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(wall, plane),
                selector: geom_brep::CurveSelector::Witness(middle),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: t0,
            param_end: t1,
        };
        run(&mut body, p1, spec);
        at = p1;
    }
    run(&mut body, far, EdgeCurveSpec::line_between(at, far));
    let (from, last) = ends.unwrap();
    let face = body
        .mef(
            MefSite::Chords {
                he1: last,
                he2: from,
            },
            EdgeCurveSpec::line_between(far, first),
            FaceSurface::Shared {
                key: plane,
                sense: FaceSense::AGAINST,
            },
            tol,
        )
        .unwrap()
        .face;
    (body, face)
}

/// The face on the other side of the lamina `(body, face)`: the same region,
/// facing the other way.
fn other_side((body, face): &(Body<f64>, FaceKey)) -> (Body<f64>, FaceKey) {
    let mut body = body.clone();
    let back = body.faces().map(|(f, _)| f).find(|f| f != face).unwrap();
    let key = body.get_face(*face).unwrap().surface;
    let sense = FaceSense::ALONG;
    body.set_face_surface(back, FaceSurface::Shared { key, sense })
        .unwrap();
    (body, back)
}

/// **A touch beside an unread window's end is no witness**: the unit half
/// disc, and a face with two lobes on its arc, the one touching it and the
/// other `3ε` or `8ε` off, which leaves the arc unread over a window. The
/// touch stands 0.2 to 6 arcs outside the window's end, an arc the reach over
/// which the two are `0.9ε` apart. Both orders, and with the lobes' other
/// side read reversed.
///
/// Outside the disc the two meet at points and along no edge, though the
/// middle reads on both their edges, and the overlap is unread for the lobe in band alone, whose
/// placement refuses, at every distance of the touch. Inside it the faces
/// share area. Red where the middle between the touch and the window is read
/// by its tangents, which part by a definite angle.
///
/// With a vertex of the lobe within the arc too, the touch's cut goes and its
/// meeting is one at an end. The kiss is then unread for the lobe in band or
/// the short edge, and never a witness. It is not unread for the middle beside
/// the vertex: the two carriers say the touch there, and some of the poses
/// have such a middle.
///
/// Here at one pose that is red for each of the two, and one far off;
/// [`a_touch_beside_an_unread_windows_end_is_no_witness_over_the_grid`] is
/// the rest.
#[test]
fn a_touch_beside_an_unread_windows_end_is_no_witness() {
    no_witness_beside_a_window(&[3.0], &[(None, 0.5), (None, 6.0), (Some(0.9), 0.2)]);
}

/// [`a_touch_beside_an_unread_windows_end_is_no_witness`], over both lobes
/// off, five places of the vertex and eight of the touch.
#[test]
fn a_touch_beside_an_unread_windows_end_is_no_witness_over_the_grid() {
    let grid: Vec<_> = [None, Some(-0.9), Some(-0.5), Some(0.5), Some(0.9)]
        .into_iter()
        .flat_map(|vertex| [0.2, 0.5, 0.9, 1.5, 1.9, 2.2, 3.0, 6.0].map(|k| (vertex, k)))
        .collect();
    no_witness_beside_a_window(&[3.0, 8.0], &grid);
}

/// The two rows' reading: the lobe off by each of `gaps` in `ε`, and at each
/// of `poses` the vertex's place on the touching lobe, where it has one, and
/// how far outside the window the touch stands, both in arcs.
fn no_witness_beside_a_window(gaps: &[f64], poses: &[(Option<f64>, f64)]) {
    let (c, _, _, v) = frame();
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).unwrap();
    let (r, half) = LOBE;
    let mut disc = Body::<f64>::new();
    let fa = add_piece(&mut disc, c, 1.0, (0.0, PI));
    let boundary = crate::face_boundary::face_boundary(&disc, fa)
        .unwrap()
        .unwrap();
    let edge = (boundary.edges.iter())
        .find(|e| e.curve.carrier().is_curved())
        .unwrap();
    let span = Span::new(edge.curve.carrier(), edge.curve.params());
    let mut beside_a_vertex = 0;
    for outer in [true, false] {
        let bend = if outer { 1.0 / r + 1.0 } else { 1.0 / r - 1.0 };
        let arc = (2.0 * 0.9 * eps / bend).sqrt();
        // The lobes' ways round: along the disc's arc inside it, and against
        // it outside, with the face to the left either way.
        let pose = |touch: f64, gap: f64, vertex: Option<f64>| {
            let (near, off) = (lobe(outer, touch, 0.0), lobe(outer, 0.5 * PI, gap));
            let whole = |(c, middle): (Point3<f64>, f64)| vec![(c, (middle - half, middle + half))];
            let near = match vertex {
                None => whole(near),
                Some(k) => {
                    let at = near.1 + k * arc / r;
                    vec![(near.0, (near.1 - half, at)), (near.0, (at, near.1 + half))]
                }
            };
            let off = whole(off);
            let arcs = if outer { [off, near] } else { [near, off] }.concat();
            lobed(&arcs, if outer { c + v * 3.0 } else { c + v * 0.3 })
        };
        for gap in gaps.iter().map(|gap| gap * eps) {
            let read = |(body, face): &(Body<f64>, FaceKey)| {
                let other = crate::face_boundary::face_boundary(body, *face)
                    .unwrap()
                    .unwrap();
                other.located(&span, band)
            };
            let window = read(&pose(1.5, gap, None)).undecided()[0].window;
            for &(vertex, k) in poses {
                let what = format!("outer {outer}, {gap:e} off, {k} arcs, vertex {vertex:?}");
                let touch = window.0 - k * arc;
                let (body, fb) = pose(touch, gap, vertex);
                let located = read(&(body.clone(), fb));
                // The premise: the touch, or the vertex, is a cut beside
                // the window's end.
                assert_eq!(located.undecided()[0].window, window, "{what}");
                let unread = |i: &usize| !located.with_edge(*i).settled;
                let edges = body.proven_face(fb).edge_set().len();
                assert_eq!((0..edges).filter(unread).count(), 1, "{what}: the lobe off");
                if vertex.is_none() {
                    assert!(
                        located
                            .meetings()
                            .iter()
                            .any(|m| matches!(m.kind, Some(MeetingKind::Touch { .. }))),
                        "{what}"
                    );
                }
                if outer && vertex.is_some() {
                    // The disc's angle rises with the parameter, a radian a
                    // length, and the arc is that long either side.
                    let (t0, t1) = edge.curve.params();
                    let mut cuts: Vec<f64> = located.cuts().into_iter().chain([t0, t1]).collect();
                    cuts.sort_by(f64::total_cmp);
                    beside_a_vertex += (cuts.windows(2))
                        .filter(|w| (0.5 * (w[0] + w[1]) - touch).abs() < arc)
                        .count();
                }
                let (back, fc) = other_side(&(body.clone(), fb));
                let (on_disc, lobes) = (
                    CarrierRegion::face(&disc, fa),
                    CarrierRegion::face(&body, fb),
                );
                let turned = CarrierRegion::new(&back, RegionCell::Face(fc), true);
                for (x, y) in [(on_disc, lobes), (lobes, on_disc), (on_disc, turned)] {
                    let met = region_meeting(x, y, band);
                    if let (true, None, Ok(met)) = (outer, vertex, &met) {
                        assert_eq!(
                            met.least,
                            Some(RegionMeets::Points),
                            "{what}: a touch, no length"
                        );
                    }
                    let read = met.and_then(|met| met.at_least(RegionMeets::Area));
                    if outer {
                        let refused = match (&read, vertex) {
                            (Err(OverlapRefusal::Placement(_)), _) => true,
                            (Err(OverlapRefusal::Unread(OverlapUnread::TouchUndecided)), _) => {
                                false
                            }
                            (read, v) => read.is_err() && v.is_some(),
                        };
                        assert!(refused, "{what}: {read:?}");
                    } else {
                        assert!(matches!(read, Ok(true)), "{what}: {read:?}");
                    }
                }
            }
        }
    }
    assert!(
        beside_a_vertex > 0,
        "no piece's middle lay beside a vertex in the arc"
    );
}
