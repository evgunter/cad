//! **An edge is a crease where its faces part past the band over the
//! narrower one's run** (`crates/topo/README.md`, tier 3), read on whole
//! bodies through `validate_geometric`.
//!
//! The parting is the greatest of `sin θ·s − ½|κ_rel|·s²` over the
//! narrower face's run `R`: `sin θ·R` where nothing bends, `sin²θ/2|κ_rel|`
//! where a bend turns the faces back inside it. Each row states its own.

use core::f64::consts::{FRAC_PI_2, PI};
use geom::{Curve3, Frame, Radius, Surface};
use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::{Point2, Point3, Size, Tol, Vec3};
use profile::{Profile, SketchPlane};
use sweep::{ExtrudeError, ExtrudeSide, Extrusion, extrude};
use topo::construction::{Construct as _, Rechart};
use topo::{Body, EdgeKey, ValidationError};

/// A unit-high prism over straight walls, each edge stored as its faces'
/// intersection.
fn block(outline: &[(f64, f64)], tol: Tol) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let _ = topo::test_support::prism_ops(
        &mut body,
        outline,
        (0.0, 1.0),
        |x, y, z| Point3::new(x, y, z),
        topo::test_support::FaceGeometry::Certified,
        tol,
    );
    topo::test_support::describe_as_intersections(&mut body, tol);
    body
}

/// The upright edge over `(x, y)`.
fn upright(body: &Body<f64>, (x, y): (f64, f64)) -> EdgeKey {
    let over = |v| {
        let p: Point3<f64> = topo::readback::vertex_point(body, v).unwrap();
        (p.x - x).hypot(p.y - y) < 1e-12
    };
    body.edges()
        .map(|(edge, _)| edge)
        .find(|&edge| {
            let (a, b) = body.edge_vertices(edge).unwrap();
            over(a) && over(b)
        })
        .expect("an upright edge over the point")
}

/// The edges a verdict's findings name.
fn named(verdict: Result<(), Vec<ValidationError>>, edge: EdgeKey) -> bool {
    verdict
        .expect_err("a finding")
        .iter()
        .any(|finding| format!("{finding:?}").contains(&format!("{edge:?}")))
}

/// **A strip inside the band is no crease.** A wall `100ε` wide beside a
/// unit one, at `sin θ = 5e-5`: they part by `ε/200` over the strip.
/// Over the unit wall they would part by `5e-5`.
#[test]
fn a_strip_within_the_band_of_its_neighbours_plane_is_no_crease() {
    let tol = Tol::witness();
    let (width, slope) = (100.0 * tol.eps(), 5e-5);
    let body = block(
        &[
            (-1.0, 0.0),
            (0.0, 0.0),
            (width, width * slope),
            (width, 1.0),
            (-1.0, 1.0),
        ],
        tol,
    );
    let edge = upright(&body, (0.0, 0.0));
    assert!(named(topo::validate_geometric(&body, tol), edge));
}

/// The strip at an angle its width shows, a slope of `0.5`, and one a
/// millimetre wide at `1e5·ε`, part past the band, by `45ε` and `100ε`:
/// each is a crease of a valid body.
#[test]
fn a_strip_that_parts_past_the_band_is_a_crease() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for (width, slope) in [(100.0 * eps, 0.5), (1e-3, 1e5 * eps)] {
        let body = block(
            &[
                (-1.0, 0.0),
                (0.0, 0.0),
                (width, width * slope),
                (width, 1.0),
                (-1.0, 1.0),
            ],
            tol,
        );
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
    }
}

/// The angle the rows' round wall leaves the flat at, and its radius, a
/// millimetre at `1e-9`: over a run past `200ε` it parts from the flat by
/// `sin²θ·r/2 = ε/200`, and over a shorter one by less.
const OFF: f64 = 1e-4;

fn round() -> f64 {
    1e6 * Tol::witness().eps()
}

/// The centre of the arc that leaves the origin turned `OFF` to the left
/// of the `x` axis.
fn centre() -> (f64, f64) {
    (-round() * OFF.sin(), round() * OFF.cos())
}

/// The outline of [`rounded`], its second side the arc's chord: a flat
/// `width` long into the origin, the arc out of it to where it runs
/// straight up, and square corners round to the start.
fn outline(width: f64) -> [(f64, f64); 6] {
    let (cx, cy) = centre();
    let end = (cx + round(), cy);
    [
        (-width, 0.0),
        (0.0, 0.0),
        end,
        (end.0 + 1.0, end.1),
        (end.0 + 1.0, end.1 + 1.0),
        (-width, end.1 + 1.0),
    ]
}

/// The surfaces of `edge`'s two faces.
fn pair_of(body: &Body<f64>, edge: EdgeKey) -> SurfacePair {
    let (one, other) = topo::readback::edge_sides(body, edge).unwrap().surfaces();
    SurfacePair::new(one, other)
}

/// A flat wall `width` long and a round one leaving it `OFF` past
/// tangent, stood up by hand, since no sweep mints the edge between
/// them: the planar block over [`outline`], its second wall and that
/// wall's four edges moved onto the cylinder. Each edge is stored as its
/// faces' intersection but the one between the two, which states only
/// that it rests on both. With that edge.
fn rounded(width: f64, tol: Tol) -> (Body<f64>, EdgeKey) {
    let outline = outline(width);
    let mut body = block(&outline, tol);
    let (edge, far) = (upright(&body, outline[1]), upright(&body, outline[2]));
    let wall = topo::edge_faces(&body, edge)
        .into_iter()
        .find(|face| topo::edge_faces(&body, far).contains(face))
        .expect("the round wall holds both its uprights");
    let of_edge = |body: &Body<f64>, edge| {
        let curve = body.get_curve_geom(body.get_edge(edge).unwrap().curve);
        curve.unwrap().certified().unwrap().restated_spec()
    };
    let (cx, cy) = centre();
    let up = Vec3::new(0.0, 0.0, 1.0);
    let rims: Vec<EdgeKey> = body
        .edges()
        .map(|(rim, _)| rim)
        .filter(|&rim| rim != edge && rim != far && topo::edge_faces(&body, rim).contains(&wall))
        .collect();
    assert_eq!(rims.len(), 2);
    let sweep = FRAC_PI_2 - OFF;
    let mut moved: Vec<(EdgeKey, EdgeCurveSpec<f64>)> = Vec::new();
    for rim in rims {
        let spec = of_edge(&body, rim);
        let (from, to) = (
            spec.carrier.eval(spec.param_start),
            spec.carrier.eval(spec.param_end),
        );
        let centre = Point3::new(cx, cy, from.z);
        let axis = if to.y > from.y { up } else { -up };
        let radius = Size::new(round()).unwrap();
        let carrier = Curve3::circle(centre, axis, radius, (from - centre).normalize());
        moved.push((
            rim,
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: pair_of(&body, rim),
                    selector: CurveSelector::Witness(carrier.eval(sweep / 2.0)),
                },
                carrier,
                param_start: 0.0,
                param_end: sweep,
            },
        ));
    }
    for (upright, rests) in [(edge, true), (far, false)] {
        let mut spec = of_edge(&body, upright);
        if rests {
            spec.description = EdgeDescriptionSpec::OnPair {
                pair: pair_of(&body, upright),
                declared: None,
            };
        }
        moved.push((upright, spec));
    }
    let frame = Frame::new(Point3::new(cx, cy, 0.0), up, Vec3::new(1.0, 0.0, 0.0));
    let cylinder = Surface::Cylinder {
        frame,
        radius: Radius::fixture(round(), tol),
    };
    body.set_face_surfaces_describing(
        vec![Rechart::new(cylinder, wall, FaceSense::ALONG)],
        &moved,
        tol,
    )
    .expect("the round wall stands on its edges");
    topo::mint_pcurves(&mut body, tol).unwrap();
    (body, edge)
}

/// **A joint drawn just off tangent beside a tight bend is a crease at no
/// description**: `OFF` past tangent onto [`round`]'s radius, the
/// faces part by `sin²θ·r/2 = ε/200` however wide the flat (`1`), and by
/// less over one `100ε` wide, where `sin θ` times the flat's far run, or
/// the radius, reads far past the band. Stored as resting on its two
/// faces it is refused at rest, and stored as their crossing it is
/// refused where it is stated. Stored as their touch it is refused where
/// it is stated beside the wide flat, whose normals part by `100ε` over
/// the radius. Beside the narrow one they part by `ε/100` over the flat,
/// so the touch certifies, and the edge is refused at rest.
#[test]
fn a_joint_just_off_tangent_on_a_small_radius_refuses_at_every_description() {
    let tol = Tol::witness();
    for width in [1.0, 100.0 * tol.eps()] {
        let (body, edge) = rounded(width, tol);
        let verdict = topo::validate_geometric(&body, tol);
        assert!(named(verdict.clone(), edge), "{width:e}: {verdict:?}");
        let stated = body
            .get_curve_geom(body.get_edge(edge).unwrap().curve)
            .unwrap()
            .certified()
            .unwrap()
            .restated_spec();
        let pair = pair_of(&body, edge);
        let witness = Point3::new(0.0, 0.0, 0.5);
        let stating = |description| {
            let mut spec = stated.clone();
            spec.description = description;
            let mut body = body.clone();
            body.set_edge_curve(edge, spec, tol).map(|_| body)
        };
        let uncertified = |refused: &Result<_, _>| {
            matches!(
                refused,
                Err(topo::EulerOpError::DescriptionUncertified { .. })
            )
        };
        let crossing = stating(EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Witness(witness),
        });
        assert!(uncertified(&crossing), "{width:e}: {crossing:?}");
        let touch = stating(EdgeDescriptionSpec::TangentIntersection { pair, witness });
        if width < 1.0 {
            let verdict = topo::validate_geometric(&touch.expect("the touch certifies"), tol);
            assert!(named(verdict.clone(), edge), "{width:e}: {verdict:?}");
        } else {
            assert!(uncertified(&touch), "{width:e}: {touch:?}");
        }
    }
}

/// The loop over [`outline`] or its like, `bulged` its one arc's side
/// and bulge, extruded to a unit.
fn swept(
    outline: &[(f64, f64)],
    bulged: (usize, f64),
    tol: Tol,
) -> Result<topo::AtRestBody<f64>, ExtrudeError> {
    let ring = profile::test_support::bulge_loop(
        outline
            .iter()
            .enumerate()
            .map(|(i, &(x, y))| {
                let bulge = if i == bulged.0 { bulged.1 } else { 0.0 };
                (Point2::new(x, y), bulge)
            })
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![ring])
        .validate(tol)
        .expect("the outline is a valid profile");
    let up = Extrusion::Distance {
        depth: 1.0,
        side: ExtrudeSide::Along,
    };
    extrude(&profile, up, tol).map(|built| built.body)
}

/// **The extrude refuses that joint as a sliver**, naming the profile's.
#[test]
fn an_extrude_refuses_a_joint_just_off_tangent_on_a_small_radius() {
    let tol = Tol::witness();
    let bulge = ((FRAC_PI_2 - OFF) / 4.0).tan();
    let refused = swept(&outline(1.0), (1, bulge), tol);
    let Err(ExtrudeError::SliverJoin {
        loop_index: 0,
        escalation,
        ..
    }) = refused
    else {
        panic!("the joint refuses: {refused:?}")
    };
    assert_eq!(escalation.rung(), geom_brep::WedgeRung::Wedge);
}

/// **A right angle beside a small radius is a crease**: a round wall of
/// [`round`]'s radius leaves a unit wall square, so they part by half
/// that radius.
#[test]
fn a_right_angle_beside_a_small_radius_is_a_crease() {
    let tol = Tol::witness();
    let r = round();
    let body = swept(
        &[
            (-r - 1.0, 0.0),
            (0.0, 0.0),
            (-r, r),
            (-r, r + 1.0),
            (-r - 1.0, r + 1.0),
        ],
        (1, (PI / 8.0).tan()),
        tol,
    )
    .expect("the joint is a corner");
    assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
}
