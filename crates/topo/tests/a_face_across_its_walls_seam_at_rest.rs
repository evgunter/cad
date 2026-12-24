//! **A solid whose spline wall runs across its chart's seam, at rest.** The
//! wall is one net closed in `u` and curved both ways, cut into two faces
//! by generators at two `u`s, so which face lies across the seam is where
//! the generators stand. A rim there is one edge whose image runs past the
//! knot domain: its row certifies against the wall itself, a period back
//! (C4), and is stored as the placed copy. The volume lane reads the net on
//! its knot domain, so it refuses such a face by name rather than measure
//! chart the face does not cover, and with it every door a finished body
//! opens (the mesher's among them).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve2, NurbsCurve3, NurbsSurface, Surface};
use geom_brep::props::PropsError;
use geom_brep::{ChartAxis, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, Pcurve};
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3, Tol, Vec3};
use topo::construction::{Construct, FaceSurface, MefSite, MevSite, Rechart};
use topo::{Body, MassPropsError, SurfaceKey, ValidationError, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

/// The wall's three rows of control: each one's scale and height.
const BARREL: [(f64, f64); 3] = [(1.0, 0.0), (1.3, 0.5), (1.0, 1.0)];

/// The wall: a rounded 16-gon of inradius 1 from `z = 0` to `z = 1`, one
/// quadratic net closed and smooth in `u` over `[0, 1]`, a knot every
/// sixteenth, its seam at `(1, 0)`.
fn wall() -> NurbsSurface<f64> {
    let corner = |k: i32| {
        let half = std::f64::consts::PI / 16.0;
        let (y, x) = (f64::from(2 * k + 1) * half).sin_cos();
        (x / half.cos(), y / half.cos())
    };
    let mut ring = vec![(1.0, 0.0)];
    ring.extend((0..16).map(corner));
    ring.push((1.0, 0.0));
    let mut knots = vec![0.0; 2];
    knots.extend((0..=16).map(|k| f64::from(k) / 16.0));
    knots.extend([1.0; 2]);
    NurbsSurface::new(
        KnotVector::clamped(knots, 2).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
        ring.iter()
            .flat_map(|&(x, y)| BARREL.map(|(s, z)| Point3::new(s * x, s * y, z)))
            .collect(),
        vec![1.0; 54],
    )
    .unwrap()
}

/// The wall's point at `u` in its cover.
fn at(u: f64, z: f64) -> Point3<f64> {
    wall().eval(u - (u - 1.0).ceil().max(0.0), z)
}

/// The rim from `u = a` to `u = b`, `a < b`, at height `z`, stated as one
/// edge: the wall's own arcs, joined at its knots, and the row it is.
fn rim(key: SurfaceKey, (a, b): (f64, f64), z: f64) -> EdgeCurveSpec<f64> {
    let mut cuts = vec![a];
    cuts.extend(
        (1..32)
            .map(|k| f64::from(k) / 16.0)
            .filter(|&k| a < k && k < b),
    );
    cuts.push(b);
    // A control point is the blossom at its two knots, which lie in one
    // cell: twice the middle's point less the ends' mean.
    let mut knots = vec![a, a];
    knots.extend(&cuts);
    knots.extend([b, b]);
    let control: Vec<_> = knots[1..knots.len() - 1]
        .windows(2)
        .map(|k| {
            let (p, m, q) = (at(k[0], z), at(0.5 * (k[0] + k[1]), z), at(k[1], z));
            p + (m - p) * 2.0 - (q - p) * 0.5
        })
        .collect();
    let weights = vec![1.0; control.len()];
    let image = NurbsCurve2::new(
        KnotVector::clamped(vec![a, a, b, b], 1).unwrap(),
        vec![Point2::new(a, z), Point2::new(b, z)],
        vec![1.0; 2],
    )
    .unwrap();
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(key, Pcurve::General(Arc::new(image))),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        )),
        param_start: a,
        param_end: b,
    }
}

/// The generator at `u`, stated as the wall's column.
fn generator(key: SurfaceKey, u: f64) -> EdgeCurveSpec<f64> {
    let foot = at(u, 0.0);
    let control = BARREL.map(|(s, z)| Point3::new(s * foot.x, s * foot.y, z));
    let knots = vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            Pcurve::iso_column(u, (0.0, 1.0), (0.0, 1.0)),
        ),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(
                KnotVector::clamped(knots, 2).unwrap(),
                control.to_vec(),
                vec![1.0; 3],
            )
            .unwrap(),
        )),
        param_start: 0.0,
        param_end: 1.0,
    }
}

/// The solid between `z = 0` and `z = 1`, its wall cut by the generators at
/// `a` and `b`, `0 ≤ a < b < 1`: one wall face over `[a, b]` and one over
/// `[b, a + 1]`.
fn tube(a: f64, b: f64) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(a, 0.0), FaceSense::ALONG).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(wall())),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            at(b, 0.0),
            rim(key, (a, b), 0.0),
            tol(),
        )
        .unwrap();
    let floor = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            rim(key, (b, a + 1.0), 0.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    // The seed face keeps the side the generators rise on.
    let up_a = body
        .mev(fan(first.he_plus), at(a, 1.0), generator(key, a), tol())
        .unwrap();
    let up_b = body
        .mev(fan(floor.he_plus), at(b, 1.0), generator(key, b), tol())
        .unwrap();
    let wall_ab = body
        .mef(
            MefSite::Chords {
                he1: up_a.he_minus,
                he2: up_b.he_minus,
            },
            rim(key, (a, b), 1.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: up_b.he_minus,
            he2: wall_ab.he_plus,
        },
        rim(key, (b, a + 1.0), 1.0),
        FaceSurface::Inherit,
        tol(),
    )
    .unwrap();
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), seed.face, FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    body
}

/// Each stored `General` row's midpoint `u`.
fn stored_middles(body: &Body<f64>) -> Vec<f64> {
    body.half_edges()
        .filter_map(|(he, _)| body.pcurve(he))
        .filter_map(|row| match row.pcurve() {
            Pcurve::General(image) => {
                let (t0, t1) = row.params();
                Some(image.eval(0.5 * (t0 + t1)).x)
            }
            _ => None,
        })
        .collect()
}

/// Asserts that `body` has one finding, the volume lane's refusal of a face
/// past its chart's seam.
fn refuses_its_volume_alone(body: &Body<f64>) {
    let findings = validate_geometric(body, tol()).unwrap_err();
    assert!(
        matches!(
            &findings[..],
            [ValidationError::VolumeUncomputable {
                source: MassPropsError::Face {
                    source: PropsError::QuadratureUnsupported { what },
                    ..
                },
                ..
            }] if what.contains("past the seam")
        ),
        "the volume lane's refusal, and nothing else: {findings:?}"
    );
}

/// **The rows of a face across the seam certify at rest, and the volume
/// lane alone refuses the body.** The rims over `[0.95, 1.3]` are stated a
/// period above their placed copy, whose middle is `0.125`.
///
/// *Breaks if* a row past the seam is read on the boundary cell's extension
/// again (the mint refuses the rims), if it is stored as it was stated and
/// not as placed (check 8 refuses the copy, and the middles leave the
/// domain), or if the volume lane reads the net past its domain (the body
/// finishes, with a volume `1e-2` off the wall's).
#[test]
fn a_face_across_its_walls_seam_certifies_its_rows_and_refuses_its_volume_by_name() {
    let body = tube(0.3, 0.95);
    let middles = stored_middles(&body);
    assert_eq!(middles.len(), 4, "a wall row for each rim: {middles:?}");
    assert!(
        middles.iter().all(|u| (0.0..=1.0).contains(u))
            && middles
                .iter()
                .filter(|u| (*u - 0.125).abs() < 1e-12)
                .count()
                == 2,
        "every row is the placed copy: {middles:?}"
    );
    refuses_its_volume_alone(&body);
}

/// **Each rim of the solid cut across the seam reads a convex crease**, the
/// two whose images run past it as the two that do not.
///
/// *Breaks if* a rim's stations read the net's partials on the boundary
/// cell's extension, or its span's normal turn over cells the knot domain
/// ends before.
#[test]
fn a_rim_across_the_seam_reads_the_crease_it_makes() {
    let band = geom_core::Band::linear(tol()).unwrap();
    let body = tube(0.3, 0.95);
    let mut rims = 0;
    for (k, _) in body.edges() {
        let params = body.stored_curve(k).unwrap().params();
        // The generators' interval; no rim's.
        if params == (0.0, 1.0) {
            continue;
        }
        rims += 1;
        let verdict = topo::edge_wedge(&body, k, band).unwrap();
        assert!(
            matches!(
                verdict,
                geom_brep::WedgeVerdict::Crease {
                    convexity: geom_brep::Convexity::Convex,
                    ..
                }
            ),
            "over {params:?}: {verdict:?}"
        );
    }
    assert_eq!(rims, 4);
}

/// **A split places each child's row over its own span.** A rim over
/// `[0.95, 1.3]` cut at `0.98` leaves a piece whose middle, read on the
/// parent's placed copy, is `-0.035`; its row is the copy a period up, at
/// `0.965`, and every row still certifies at rest.
///
/// *Breaks if* a child keeps its parent's copy (check 8 refuses the short
/// one), or is placed without its joints decided again (tier 3 finds the
/// loop open).
#[test]
fn a_split_across_the_seam_places_each_childs_row() {
    let mut body = tube(0.3, 0.95);
    let rim = body
        .edges()
        .find(|(k, _)| {
            body.stored_curve(*k)
                .is_ok_and(|c| c.params() == (0.95, 1.3))
        })
        .map(|(k, _)| k)
        .unwrap();
    body.split_edge(rim, 0.98, tol()).unwrap();
    let mut middles = stored_middles(&body);
    middles.sort_by(f64::total_cmp);
    let near = |u: f64| middles.iter().filter(|m| (*m - u).abs() < 1e-9).count();
    assert_eq!(
        (near(0.125), near(0.14), near(0.625), near(0.965)),
        (1, 1, 2, 1),
        "{middles:?}"
    );
    // The cut leaves the vertex it made between two edges of one curve,
    // which tier 3 names as joinable: the split's own mark, and nothing of
    // the rows'.
    let findings = validate_geometric(&body, tol()).unwrap_err();
    assert!(
        findings
            .iter()
            .all(|e| matches!(e, ValidationError::VolumeUncomputable { .. })
                || matches!(e, ValidationError::JoinableVertexAtRest { .. })),
        "{findings:?}"
    );
}

/// The same solid cut on its seam finishes: the refusal above is the seam's
/// and not the wall's.
#[test]
fn the_same_solid_cut_on_the_seam_finishes() {
    assert_eq!(validate_geometric(&tube(0.0, 0.5), tol()), Ok(()));
}

/// **A plane across a wall closed on itself refuses the split by name.**
/// The section is a loop about the wall, listed as one curve whose two ends
/// meet at the seam, and an arc is paired inside one run of its parameter.
///
/// *Breaks if* a face's crossings are paired without asking that each arc
/// that leaves one ends at the next.
#[test]
fn a_plane_across_a_wall_closed_on_itself_refuses_the_split_by_name() {
    use topo::splitting::{SplitError, SplitReduceError, WallSectionFault};
    let body = topo::finish(topo::Built::of(tube(0.0, 0.5)), tol()).unwrap();
    let plane = topo::test_support::split_plane(Point3::new(0.0, 0.0, 0.3), Vec3::unit_z(), tol());
    let got = topo::split(&body, &plane, tol());
    assert!(
        matches!(
            got,
            Err(SplitError::Reduce(SplitReduceError::WallSection {
                why: WallSectionFault::Unpaired,
                ..
            }))
        ),
        "{:?}",
        got.err()
    );
}

/// The rim over `[a, b]` in the knot domain, at `v = 0` or `1`: the wall's
/// own boundary row and the iso image it is, on the net closed in `axis`.
fn iso_rim(key: SurfaceKey, axis: ChartAxis, (a, b): (f64, f64), z: f64) -> EdgeCurveSpec<f64> {
    let wall = wall();
    let row = if z == 0.0 { 0 } else { 2 };
    let control: Vec<_> = wall
        .control()
        .iter()
        .skip(row)
        .step_by(3)
        .copied()
        .collect();
    let weights = vec![1.0; control.len()];
    let mut knots = vec![0.0; 2];
    knots.extend((0..=16).map(|k| f64::from(k) / 16.0));
    knots.extend([1.0; 2]);
    EdgeCurveSpec {
        description: EdgeDescriptionSpec::chart_image(
            key,
            match axis {
                ChartAxis::U => Pcurve::iso_row(z, (a, b), (a, b)),
                ChartAxis::V => Pcurve::iso_column(z, (a, b), (a, b)),
            },
        ),
        carrier: Curve3::Nurbs(Arc::new(
            NurbsCurve3::new(KnotVector::clamped(knots, 2).unwrap(), control, weights).unwrap(),
        )),
        param_start: a,
        param_end: b,
    }
}

/// [`wall`] with its channels exchanged: closed in `v`, its normal inward.
fn wall_closed_in_v() -> NurbsSurface<f64> {
    let wall = wall();
    let control = (0..3).flat_map(|row| wall.control().iter().skip(row).step_by(3).copied());
    NurbsSurface::new(
        wall.knot_values_v().clone(),
        wall.knot_values_u().clone(),
        control.collect(),
        vec![1.0; 54],
    )
    .unwrap()
}

/// [`tube`], `0 < a`, on the net closed in `axis`, its rims split at vertices on the seam, so that every
/// image of the face across it is an iso line in the knot domain.
fn split_tube(axis: ChartAxis, a: f64, b: f64) -> Body<f64> {
    let (net, sense) = match axis {
        ChartAxis::U => (wall(), FaceSense::ALONG),
        ChartAxis::V => (wall_closed_in_v(), FaceSense::AGAINST),
    };
    let generator = |key, u| match axis {
        ChartAxis::U => generator(key, u),
        ChartAxis::V => EdgeCurveSpec {
            description: EdgeDescriptionSpec::chart_image(
                key,
                Pcurve::iso_row(u, (0.0, 1.0), (0.0, 1.0)),
            ),
            ..generator(key, u)
        },
    };
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(at(a, 0.0), sense).unwrap();
    let key = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: Surface::Nurbs(Arc::new(net)),
                sense,
            },
        )
        .unwrap();
    let fan = |he| MevSite::Fan { he1: he, he2: he };
    let chords = |he1, he2| MefSite::Chords { he1, he2 };
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let ab = body
        .mev(lone, at(b, 0.0), iso_rim(key, axis, (a, b), 0.0), tol())
        .unwrap();
    let bs = body
        .mev(
            fan(ab.he_minus),
            at(0.0, 0.0),
            iso_rim(key, axis, (b, 1.0), 0.0),
            tol(),
        )
        .unwrap();
    let floor = body
        .mef(
            chords(bs.he_minus, ab.he_plus),
            iso_rim(key, axis, (0.0, a), 0.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let up_a = body
        .mev(fan(ab.he_plus), at(a, 1.0), generator(key, a), tol())
        .unwrap();
    let up_b = body
        .mev(fan(bs.he_plus), at(b, 1.0), generator(key, b), tol())
        .unwrap();
    let top = body
        .mef(
            chords(up_a.he_minus, up_b.he_minus),
            iso_rim(key, axis, (a, b), 1.0),
            FaceSurface::Inherit,
            tol(),
        )
        .unwrap();
    let top_s = body
        .mev(
            fan(up_b.he_minus),
            at(0.0, 1.0),
            iso_rim(key, axis, (b, 1.0), 1.0),
            tol(),
        )
        .unwrap();
    body.mef(
        chords(top_s.he_minus, top.he_plus),
        iso_rim(key, axis, (0.0, a), 1.0),
        FaceSurface::Inherit,
        tol(),
    )
    .unwrap();
    let plane = |z: f64, n: Vec3<f64>| Surface::Plane {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, z), n, Vec3::unit_x()),
    };
    body.set_face_surfaces_describing(
        vec![
            Rechart::new(plane(0.0, -Vec3::unit_z()), floor.face, FaceSense::ALONG),
            Rechart::new(plane(1.0, Vec3::unit_z()), seed.face, FaceSense::ALONG),
        ],
        &[],
        tol(),
    )
    .unwrap();
    topo::mint_pcurves(&mut body, tol()).unwrap();
    body
}

/// **A face across the seam bounded by iso lines alone refuses its volume by
/// name**: no image of it leaves the knot domain, and its loop, lifted to the
/// cover, does.
///
/// *Breaks if* the rectangle lane, in either channel the net may close in,
/// takes the lifted loop for a rectangle of the net and reads the boundary cells' extension (the body finishes, its
/// volume `1e-2` off the wall's with a pad of `1e-14`).
#[test]
fn a_face_of_iso_rows_across_its_walls_seam_refuses_its_volume_by_name() {
    for (a, b) in [
        (0.3, 0.95),
        (0.05, 0.95),
        (0.2, 0.7),
        (0.0625, 0.875),
        (0.25, 0.5),
        (0.001, 0.4),
        (0.4, 0.999),
    ] {
        for axis in [ChartAxis::U, ChartAxis::V] {
            refuses_its_volume_alone(&split_tube(axis, a, b));
        }
    }
}
