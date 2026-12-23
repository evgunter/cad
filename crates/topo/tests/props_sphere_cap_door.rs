//! **A ball cut by one plane, through the public doors** (issue
//! 1250).
//!
//! The face a single planar cut leaves on a ball is bounded by one rim
//! circle and nothing else, with the pole interior to it. A chart
//! singularity in a face's closure is a vertex of it, so tier 3 refuses
//! the statement (`ValidationError::ChartSingularityNotAVertex`) and
//! import normalises it; the Euler doors still state it, and the closed
//! form reads it by Gauss–Bonnet: the rim has a pole on each side, so
//! its loop encodes no side, and the face measures under its bit. These
//! rows read the result from outside: assemble the body through the
//! Euler doors, hold it to all three tiers, and weigh it against the
//! spherical-cap closed form `πh²(3R − h)/3`.
//!
//! Every volume here is a CLOSED FORM end to end — `volume_pad` is
//! exactly zero, so no row is served by a certified enclosure whose
//! midpoint happens to land.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, Surface};
use geom_brep::chart_singularity::Singularity;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::Tol;
use geom_core::{Point3, Vec3};
use topo::Body;
use topo::construction::Construct;
use topo::construction::{FaceSurface, MefSite, MevSite};

/// The unit sphere about `+Z` at the origin.
fn unit_sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The cutting plane at height `z`, with its normal pointing `up`
/// or down — the disc's OUTWARD normal, which is away from the
/// material it caps.
fn cut_plane(z: f64, up: bool) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, if up { 1.0 } else { -1.0 }),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    }
}

/// The cut circle at height `z` on the unit sphere.
fn cut_circle(z: f64) -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture((1.0 - z * z).sqrt()),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// A unit ball cut by the plane `Z = z`, as two faces sharing the cut
/// circle: `seed` carries `seed_surface` and the rim traversed `+u`,
/// `made` carries `made_surface` (or the seed's own, when `None`) and
/// the same rim traversed `−u`.
///
/// The circle is stated as two half-arcs because the Euler doors mint
/// an edge between two vertices; Gauss–Bonnet integrates both spans,
/// which is one of the things the rows below check by getting the area
/// right.
///
/// Both edges come to REST between two faces, so each is described
/// where it rests rather than left on the scaffolding door (D3's
/// transience fence): intrinsically, as the transverse intersection of
/// the two surfaces, where the pair determines the locus; and
/// conventionally, in the one chart, where the same sphere lies on
/// both sides and determines nothing.
fn cut_ball(z: f64, seed_surface: Surface<f64>, made_surface: Option<Surface<f64>>) -> Body<f64> {
    let tol = Tol::witness();
    let r = (1.0 - z * z).sqrt();
    let (a, b) = (Point3::new(r, 0.0, z), Point3::new(-r, 0.0, z));
    let pi = core::f64::consts::PI;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: seed_surface,
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e_rim = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            EdgeCurveSpec::arc_of_circle(cut_circle(z), 0.0, pi).unwrap(),
            tol,
        )
        .unwrap();
    let transverse = made_surface.is_some();
    let made = body
        .mef(
            MefSite::Chords {
                he1: e_rim.he_minus,
                he2: e_rim.he_plus,
            },
            EdgeCurveSpec::arc_of_circle(cut_circle(z), pi, core::f64::consts::TAU).unwrap(),
            made_surface.map_or(FaceSurface::Inherit, |surface| FaceSurface::New {
                surface,
                sense: geom_brep::FaceSense::ALONG,
            }),
            tol,
        )
        .unwrap();
    let s_seed = body.get_face(seed.face).unwrap().surface;
    let s_made = body.get_face(made.face).unwrap().surface;
    for (edge, witness) in [
        (e_rim.edge, Point3::new(0.0, r, z)),
        (made.edge, Point3::new(0.0, -r, z)),
    ] {
        if transverse {
            let curve = body.get_edge(edge).unwrap().curve;
            let spec = body
                .get_curve_geom(curve)
                .unwrap()
                .certified()
                .unwrap()
                .restated_spec();
            let spec = EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: SurfacePair::new(s_seed, s_made),
                    selector: geom_brep::CurveSelector::Witness(witness),
                },
                ..spec
            };
            body.set_edge_curve(edge, spec, tol).unwrap();
        } else {
            body.describe_at_rest(edge, tol).unwrap();
        }
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// Validate at all three tiers and return the closed-form volume,
/// asserting that no part of it came from an enclosure (its pad is zero:
/// every face took a closed form, rounding and all).
///
/// Tier 3 refuses each sphere face for the pole inside it, `poles[i]`
/// for the `i`-th sphere face in arena order. The rim's two half-arcs
/// meet at two vertices nothing else does, so the body is construction
/// state until the join takes them back into one closed edge: tier 3
/// refuses those two vertices too (check 11), and nothing else. The
/// half-arcs stay, because their spans summing back to `2π` is part of
/// what these rows check.
fn tier_checked_volume(name: &str, body: &Body<f64>, poles: &[Singularity]) -> f64 {
    let tol = Tol::witness();
    assert_eq!(topo::validate(body), Ok(()), "{name}: tier 1");
    assert_eq!(topo::validate_closed(body), Ok(()), "{name}: tier 2");
    let spheres = body
        .faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .map(|(face, _)| face);
    let inside = spheres.zip(poles).map(|(face, &point)| {
        topo::ValidationError::ChartSingularityNotAVertex {
            face,
            point,
            lies: topo::SingularityLies::Interior,
        }
    });
    assert_eq!(
        topo::validate_geometric(body, tol),
        Err(inside
            .chain(
                body.vertices()
                    .map(|(vertex, _)| topo::ValidationError::JoinableVertexAtRest { vertex })
            )
            .collect()),
        "{name}: tier 3 refuses each sphere face's pole and the rim's two vertices, and \
         nothing else"
    );
    // Raw door: the measured body is construction state whose joinable vertices tier 3 refuses (JoinableVertexAtRest).
    let props = topo::test_support::measure_unvalidated(
        body,
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap_or_else(|e| panic!("{name}: {e:?}"));
    assert_eq!(
        props.enclosure.volume_pad, 0.0,
        "{name}: a closed form needs no pad"
    );
    assert_eq!(props.enclosure.area_pad, 0.0, "{name}: nor does its area");
    props.enclosure.volume
}

/// The spherical cap of height `h` off a unit ball.
fn cap_volume(h: f64) -> f64 {
    core::f64::consts::PI * h * h * (3.0 - h) / 3.0
}

/// **The cap a plane cuts off a ball weighs `πh²(3R − h)/3`** — the
/// solid above the cut, whose spherical face is one rim circle with
/// the north pole interior to it, and whose planar face is the disc.
#[test]
fn a_ball_cut_by_one_plane_weighs_the_spherical_cap() {
    for z in [0.5_f64, 0.0, -0.5, 0.9] {
        // The disc caps the solid from BELOW, so its outward normal
        // points down.
        let body = cut_ball(z, unit_sphere(), Some(cut_plane(z, false)));
        let got = tier_checked_volume(&format!("cap above z={z}"), &body, &[Singularity::North]);
        let want = cap_volume(1.0 - z);
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "cap above z={z}: volume {got} vs closed form {want}"
        );
    }
}

/// **The same rim traversed the other way is the rest of the ball.**
/// Nothing about the two solids differs except which way their
/// spherical face walks the cut circle: the cap's rim runs `+u` and
/// its interior is above, this one's runs `−u` and its interior is
/// below, down to the south pole.
#[test]
fn the_other_traversal_of_the_same_rim_weighs_the_rest_of_the_ball() {
    let ball = 4.0 * core::f64::consts::PI / 3.0;
    for z in [0.5_f64, 0.0, -0.5, 0.9] {
        // Now the DISC is the seed face (rim `+u`, outward normal up)
        // and the sphere is the `−u` face.
        let body = cut_ball(z, cut_plane(z, true), Some(unit_sphere()));
        let got = tier_checked_volume(&format!("ball below z={z}"), &body, &[Singularity::South]);
        let want = ball - cap_volume(1.0 - z);
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "ball below z={z}: volume {got} vs closed form {want}"
        );
    }
}

/// **A closed sphere split by ONE rim circle into two rim-only caps
/// weighs `4πR³/3`.** Each cap measures under its own bit, and the two
/// closed forms sum to the ball.
#[test]
fn a_sphere_split_into_two_rim_only_caps_weighs_the_ball() {
    for z in [0.5_f64, 0.0, -0.75] {
        let body = cut_ball(z, unit_sphere(), None);
        let got = tier_checked_volume(
            &format!("two caps at z={z}"),
            &body,
            &[Singularity::North, Singularity::South],
        );
        let want = 4.0 * core::f64::consts::PI / 3.0;
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "two caps at z={z}: volume {got} vs 4π/3 {want}"
        );
    }
}

/// **A pole whose distance to a face's boundary is in band is
/// undecided, at rest as at import**: a unit ball split by a great
/// circle that passes `3ε` from both poles, inside the band `(ε, Kε)`.
/// Each face holds one pole off its boundary and has the other just
/// outside, and neither reading is a vertex, an edge or a side: tier 3
/// refuses all four as undecided distances, carrying the sized ending
/// ([`geom_brep::chart_singularity::ON_BOUNDARY`]), among whatever else
/// it reports of a cut left on its scaffolding (no chart lane describes
/// an arc that close to the pole at rest). Mapping an undecided reading to no finding
/// passes a pole a finer tolerance would place inside a face.
#[test]
fn a_pole_in_band_of_a_great_circle_cut_is_undecided_on_both_faces() {
    use geom_brep::chart_singularity::Undecided;
    let tol = Tol::witness();
    let delta = 3.0 * tol.eps();
    // The great circle whose normal makes `n·z = sin δ`: it passes `δ`
    // from each pole.
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(delta.cos(), 0.0, delta.sin()),
        geom_core::Size::fixture(1.0),
        Vec3::new(0.0, 1.0, 0.0),
    );
    let (a, b) = (Point3::new(0.0, 1.0, 0.0), Point3::new(0.0, -1.0, 0.0));
    let pi = core::f64::consts::PI;
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(a, geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: unit_sphere(),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let first = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            b,
            EdgeCurveSpec::arc_of_circle(rim.clone(), 0.0, pi).unwrap(),
            tol,
        )
        .unwrap();
    let made = body
        .mef(
            MefSite::Chords {
                he1: first.he_minus,
                he2: first.he_plus,
            },
            EdgeCurveSpec::arc_of_circle(rim, pi, core::f64::consts::TAU).unwrap(),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    let _ = made;
    let errors = topo::validate_geometric(&body, tol).unwrap_err();
    let mut undecided: Vec<(topo::FaceKey, Singularity)> = Vec::new();
    for e in &errors {
        match e {
            topo::ValidationError::ChartSingularityUndecided {
                face,
                point,
                reading: Undecided::Boundary(_),
            } => {
                assert!(
                    e.render(geom_brep::recourse::Reading::AtRest)
                        .contains("tighten the tolerance below"),
                    "the sized ending: {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::AtRest)
                );
                undecided.push((*face, *point));
            }
            topo::ValidationError::ChartSingularityNotAVertex { .. }
            | topo::ValidationError::ChartSingularityUndecided { .. } => {
                panic!("only undecided distances: {e:?}")
            }
            _ => {}
        }
    }
    let faces: Vec<topo::FaceKey> = body.faces().map(|(k, _)| k).collect();
    let mut want: Vec<(topo::FaceKey, Singularity)> = faces
        .iter()
        .flat_map(|&f| [(f, Singularity::North), (f, Singularity::South)])
        .collect();
    let key = |p: &(topo::FaceKey, Singularity)| {
        (
            faces.iter().position(|f| *f == p.0),
            p.1 == Singularity::South,
        )
    };
    undecided.sort_by_key(key);
    want.sort_by_key(key);
    assert_eq!(undecided, want, "{errors:?}");
}

/// **A cap whose rim is tilted against its sphere's axis holds a pole
/// by its region** (DESIGN `[topology.tiers]`, a chart singularity in a
/// face's closure is a vertex of it; tier 3 reads the pole's side through
/// the face's point-in-face door). The cut stays at `z = 0.5` and the
/// sphere's axis tilts by `tilt` about `y`, so the rim is no parallel of
/// the chart: at `0.3` the north pole stands at `z = cos 0.3 > 0.5`, in the
/// cap, and is refused; at `1.2` it stands at `z = cos 1.2 < 0.5`, the
/// south pole below the cut too, and the cap holds neither.
#[test]
fn a_tilted_cap_holds_a_pole_by_its_region() {
    let z = 0.5;
    for (tilt, poles) in [(0.3_f64, &[Singularity::North][..]), (1.2, &[][..])] {
        let tilted = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(tilt.sin(), 0.0, tilt.cos()),
                Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let body = cut_ball(z, tilted, Some(cut_plane(z, false)));
        let got = tier_checked_volume(&format!("cap tilted {tilt}"), &body, poles);
        let want = cap_volume(1.0 - z);
        assert!(
            (got - want).abs() <= 1e-12 * want,
            "cap tilted {tilt}: volume {got} vs closed form {want}"
        );
    }
}

/// [`cut_ball`]'s cap — the sphere face above the cut `Z = z` and the
/// disc capping it from below — at any scalar the Euler doors take, its
/// geometry read off `f64` and lifted.
fn cap_at<T>(z: f64, sphere: &Surface<f64>) -> Body<T>
where
    T: geom_core::Decide + geom_core::spline::SpanLocate + topo::AtRestPolicy,
{
    let tol = Tol::witness();
    let lift = |x: f64| T::from_f64(x);
    let point = |p: Point3<f64>| Point3::new(lift(p.x), lift(p.y), lift(p.z));
    let r = (1.0 - z * z).sqrt();
    let (a, b) = (Point3::new(r, 0.0, z), Point3::new(-r, 0.0, z));
    let (pi, tau) = (core::f64::consts::PI, core::f64::consts::TAU);
    let rim = cut_circle(z).fixture_at(geom_core::lift::Stated(lift));
    let mut body = Body::<T>::new();
    let seed = body.mvfs(point(a), geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: sphere.fixture_at(geom_core::lift::Stated(&lift)),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let e_rim = body
        .mev(
            MevSite::Lone {
                r#loop: seed.r#loop,
            },
            point(b),
            EdgeCurveSpec::arc_of_circle(rim.clone(), lift(0.0), lift(pi)).unwrap(),
            tol,
        )
        .unwrap();
    let made = body
        .mef(
            MefSite::Chords {
                he1: e_rim.he_minus,
                he2: e_rim.he_plus,
            },
            EdgeCurveSpec::arc_of_circle(rim, lift(pi), lift(tau)).unwrap(),
            FaceSurface::New {
                surface: cut_plane(z, false).fixture_at(geom_core::lift::Stated(&lift)),
                sense: geom_brep::FaceSense::ALONG,
            },
            tol,
        )
        .unwrap();
    let s_seed = body.get_face(seed.face).unwrap().surface;
    let s_made = body.get_face(made.face).unwrap().surface;
    for (edge, witness) in [
        (e_rim.edge, Point3::new(0.0, r, z)),
        (made.edge, Point3::new(0.0, -r, z)),
    ] {
        let curve = body.get_edge(edge).unwrap().curve;
        let spec = body
            .get_curve_geom(curve)
            .unwrap()
            .certified()
            .unwrap()
            .restated_spec();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s_seed, s_made),
                selector: geom_brep::CurveSelector::Witness(point(witness)),
            },
            ..spec
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    topo::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// Tier 3 on [`cap_at`]'s cap: `Err` of its chart-singularity findings
/// alone, where it refuses (the rim's two vertices, construction state,
/// are refused too and set aside here, as [`tier_checked_volume`] names
/// them).
fn pole_findings<T>(body: &Body<T>) -> Vec<topo::ValidationError>
where
    T: geom_core::Decide + geom_core::CertifiedBounds + topo::CertifiedPolicy,
{
    let errors = topo::validate_geometric(body, Tol::witness()).unwrap_err();
    assert!(
        errors.iter().all(|e| matches!(
            e,
            topo::ValidationError::JoinableVertexAtRest { .. }
                | topo::ValidationError::ChartSingularityNotAVertex { .. }
                | topo::ValidationError::ChartSingularityUndecided { .. }
        )),
        "only the rim's vertices and the poles: {errors:?}"
    );
    errors
        .into_iter()
        .filter(|e| !matches!(e, topo::ValidationError::JoinableVertexAtRest { .. }))
        .collect()
}

/// **A pole a hair inside or outside a cap's rim is placed by tier 3, and
/// read by the face's door, at `f64` and at the certified scalar.** The cap above `z = 0.5`
/// of a sphere whose axis tilts by `π/3 ∓ δ`, so its north pole stands
/// `δ` (along the sphere) inside the rim or outside it, for `δ` of
/// `1e-2`, `1e-3` and `1e-4` rad: inside, tier 3 refuses the pole as
/// interior to the face; outside, the face holds neither pole and tier 3
/// says nothing of them. Each pole is off the boundary by far more than
/// the band, so the reading is a side of the face's region, which no
/// distance to its boundary decides: the face's door at the pole, which
/// tier 3 reads it through, pinned beside tier 3's finding.
#[test]
fn a_pole_a_hair_either_side_of_a_tilted_rim_is_read_at_both_scalars() {
    use geom_core::Interval;
    let z = 0.5_f64;
    let rim = z.acos();
    for delta in [1e-2_f64, 1e-3, 1e-4] {
        for (tilt, inside) in [(rim - delta, true), (rim + delta, false)] {
            let tilted = Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(tilt.sin(), 0.0, tilt.cos()),
                    Vec3::new(tilt.cos(), 0.0, -tilt.sin()),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            };
            let want = |face| {
                if inside {
                    vec![topo::ValidationError::ChartSingularityNotAVertex {
                        face,
                        point: Singularity::North,
                        lies: topo::SingularityLies::Interior,
                    }]
                } else {
                    Vec::new()
                }
            };
            let side = Some(if inside {
                topo::FaceContainment::In
            } else {
                topo::FaceContainment::Out
            });
            let pole = Point3::new(tilt.sin(), 0.0, tilt.cos());
            let band = geom_core::Band::linear(Tol::witness()).unwrap();
            let at_f64 = cap_at::<f64>(z, &tilted);
            let face = at_f64.faces().next().unwrap().0;
            assert_eq!(
                pole_findings(&at_f64),
                want(face),
                "δ {delta:e}, pole inside {inside}, at f64"
            );
            assert_eq!(
                topo::curved_face_containment(&at_f64, face, pole, band),
                Ok(side),
                "δ {delta:e}, the door at the pole, at f64"
            );
            let at_interval = cap_at::<Interval>(z, &tilted);
            let face = at_interval.faces().next().unwrap().0;
            assert_eq!(
                pole_findings(&at_interval),
                want(face),
                "δ {delta:e}, pole inside {inside}, at Interval"
            );
            let lifted = Point3::new(
                <Interval as geom_core::Real>::from_f64(pole.x),
                <Interval as geom_core::Real>::from_f64(pole.y),
                <Interval as geom_core::Real>::from_f64(pole.z),
            );
            assert_eq!(
                topo::curved_face_containment(&at_interval, face, lifted, band),
                Ok(side),
                "δ {delta:e}, the door at the pole, at Interval"
            );
        }
    }
}

/// The face of [`cap_at`]'s sphere above its rim, or with its sense
/// turned the one below it: every one of a spread of its points lies in
/// the face's cover, by its distance and along its support, and the
/// cover's range along the chart's axis is the face's own latitudes where
/// the rim is a parallel, and stops short of the pole a face holding only
/// the other leaves out where it is not.
fn cap_cover_holds<T>(what: &str, (z, tilt, below): (f64, f64, bool))
where
    T: geom_core::Decide + geom_brep::ScalarLanes + topo::AtRestPolicy,
{
    // Tilted toward an azimuth off the rim's two vertices, so the rim's
    // extreme latitudes are inside its arcs.
    let (toward, across) = (Vec3::new(0.6, 0.8, 0.0), Vec3::new(-0.8, 0.6, 0.0));
    let axis = toward * tilt.sin() + Vec3::unit_z() * tilt.cos();
    let sphere = Surface::Sphere {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), axis, across),
        radius: geom::Radius::fixture(1.0, Tol::witness()),
    };
    let mut body = cap_at::<T>(z, &sphere);
    let face = body.faces().next().unwrap().0;
    if below {
        body.set_face_sense(face, geom_brep::FaceSense::AGAINST)
            .unwrap();
        topo::mint_pcurves(&mut body, Tol::witness()).unwrap();
    }
    let cover = topo::face_cover(
        &body,
        face,
        geom_core::Band::linear(Tol::witness()).unwrap(),
    )
    .unwrap();
    let lift = |p: Point3<f64>| p.map(T::from_f64);
    let ends = |x: T| x.structure_bracket().unwrap();
    let golden = core::f64::consts::PI * (3.0 - 5f64.sqrt());
    let on = |h: f64, u: f64| {
        let rho = (1.0 - h * h).sqrt();
        Point3::new(rho * u.cos(), rho * u.sin(), h)
    };
    let spread = (0..300).map(|i| {
        on(
            1.0 - 2.0 * (f64::from(i) + 0.5) / 300.0,
            golden * f64::from(i),
        )
    });
    let rim = (0..32).map(|i| on(z, core::f64::consts::TAU * f64::from(i) / 32.0));
    let pole = Point3::origin() + axis;
    let poles = [pole, Point3::origin() - axis];
    let held = |p: &Point3<f64>| if below { p.z <= z } else { p.z >= z };
    let points: Vec<_> = spread.chain(poles).filter(held).chain(rim).collect();
    let directions = [
        axis,
        -axis,
        Vec3::unit_x(),
        -Vec3::unit_x(),
        Vec3::unit_y(),
        Vec3::unit_z(),
    ];
    for &p in &points {
        let near = ends(cover.distance_range(&geom::cover::Site::Point(lift(p))).0).0;
        assert!(near <= 1e-13, "{what}: {p:?} stands {near:e} off the cover");
        for d in directions {
            let (reach, support) = (
                (p - Point3::origin()).dot(d),
                ends(cover.support(d.map(T::from_f64))).1,
            );
            assert!(
                reach <= support + 1e-13,
                "{what}: {p:?} reaches {reach} along {d:?}, the cover {support}"
            );
        }
    }
    // The rim runs over latitudes `π/2 − (tilt ± α)` about the pole it
    // winds, `α` its angular radius.
    let [north, south] = [held(&poles[0]), held(&poles[1])];
    let alpha = z.acos();
    let far = (tilt + alpha)
        .min(core::f64::consts::TAU - tilt - alpha)
        .cos();
    let near = (tilt - alpha).cos();
    let (lo, hi) = match (south, north) {
        (false, true) => (far.min(near), 1.0),
        (true, false) => (-1.0, far.max(near)),
        _ => (-1.0, 1.0),
    };
    let (below, above) = cover.range_along(axis.map(T::from_f64));
    let slack = 1e-12 + 8.0 * Tol::witness().eps();
    let (below, above) = (ends(below).0, ends(above).1);
    // A rim that is no parallel of the chart has a projected image, whose
    // box encloses its latitudes and is not their hull: its end stands
    // well short of the pole the face leaves out.
    let reach = |end: f64, pole: f64| {
        if tilt == 0.0 || (end - pole).abs() == 0.0 {
            slack
        } else {
            0.25 * (end - pole).abs()
        }
    };
    assert!(
        (lo - reach(lo, -1.0)..=lo + 1e-12).contains(&below)
            && (hi - 1e-12..=hi + reach(hi, 1.0)).contains(&above),
        "{what}: the cover spans [{below}, {above}] along the chart's axis, the face [{lo}, {hi}]"
    );
}

/// **A cap on one seamless rim lies in its cover, which is its latitudes'
/// zone where it holds one pole of its chart**: caps above and below the
/// rim, short of a hemisphere, past it and nearly the whole sphere, on
/// charts whose axis the rim is a parallel of and is not, at `f64` and
/// at the certified scalar.
///
/// *Breaks if* the pole a winding rim holds is read as the other, a
/// tilted rim's latitudes are read off its arcs' ends, or the zone stops
/// at the rim.
#[test]
fn a_seamless_cap_lies_in_the_zone_its_cover_reads() {
    for z in [-0.6_f64, 0.5, 0.9995] {
        for tilt in [0.0_f64, 0.3, 2.8] {
            for below in [false, true] {
                let what = format!("cap z {z}, tilt {tilt}, below {below}");
                cap_cover_holds::<f64>(&format!("{what}, f64"), (z, tilt, below));
                cap_cover_holds::<geom_core::Interval>(
                    &format!("{what}, Interval"),
                    (z, tilt, below),
                );
            }
        }
    }
}

// ======================= REVIEW PROBES (not the author's) =======================

/// A seamless zone of the unit sphere between heights `z0 < z1`: one
/// sphere face on two full rims and no strut (built as
/// `seamless_cone_band` is).
fn review_seamless_zone(z0: f64, z1: f64) -> (Body<f64>, topo::FaceKey) {
    let tol = Tol::witness();
    let r = |z: f64| (1.0 - z * z).sqrt();
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(Point3::new(r(z0), 0.0, z0), geom_brep::FaceSense::ALONG)
        .unwrap();
    let sphere = body
        .set_face_surface(
            seed.face,
            FaceSurface::New {
                surface: unit_sphere(),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let _ = sphere;
    let circle = |z: f64, up: bool| {
        Curve3::circle(
            Point3::new(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, if up { -1.0 } else { 1.0 }),
            geom_core::Size::fixture(r(z)),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let tau = core::f64::consts::TAU;
    let cap_b = body
        .mef(
            MefSite::Lone { r#loop: seed.r#loop },
            EdgeCurveSpec::arc_of_circle(circle(z0, false), 0.0, tau).unwrap(),
            FaceSurface::New { surface: cut_plane(z0, false), sense: geom_brep::FaceSense::ALONG },
            tol,
        )
        .unwrap();
    let strut = body
        .mev_line(
            MevSite::Fan { he1: cap_b.he_plus, he2: cap_b.he_plus },
            Point3::new(r(z1), 0.0, z1),
            tol,
        )
        .unwrap();
    let cap_t = body
        .mef(
            MefSite::Chords { he1: strut.he_minus, he2: strut.he_minus },
            EdgeCurveSpec::arc_of_circle(circle(z1, true), 0.0, tau).unwrap(),
            FaceSurface::New { surface: cut_plane(z1, true), sense: geom_brep::FaceSense::ALONG },
            tol,
        )
        .unwrap();
    let s_seed = body.get_face(seed.face).unwrap().surface;
    for (made, z) in [(&cap_b, z0), (&cap_t, z1)] {
        let s_made = body.get_face(made.face).unwrap().surface;
        let curve = body.get_edge(made.edge).unwrap().curve;
        let spec = body.get_curve_geom(curve).unwrap().certified().unwrap().restated_spec();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s_seed, s_made),
                selector: geom_brep::CurveSelector::Witness(Point3::new(-r(z), 0.0, z)),
            },
            ..spec
        };
        body.set_edge_curve(made.edge, spec, tol).unwrap();
    }
    body.kemr(strut.he_plus, strut.he_minus).unwrap();
    topo::mint_pcurves(&mut body, tol).unwrap();
    (body, seed.face)
}

/// A seamless zone lies in its cover, and the cover is its zone.
#[test]
fn review_probe_a_seamless_zone_lies_in_its_cover() {
    for (z0, z1) in [(-0.5, 0.3), (0.2, 0.7), (-0.9, -0.1), (-0.999, 0.999), (0.6, 0.61)] {
        let (body, face) = review_seamless_zone(z0, z1);
        let n = body.faces().count();
        let cover = topo::face_cover(&body, face, geom_core::Band::linear(Tol::witness()).unwrap()).unwrap();
        let (lo, hi) = cover.range_along(Vec3::unit_z());
        println!("zone [{z0}, {z1}]: {n} faces, cover spans [{lo}, {hi}] along the axis");
        let mut worst = 0.0_f64;
        for i in 0..=200 {
            let h = z0 + (z1 - z0) * f64::from(i) / 200.0;
            let u = 2.399963 * f64::from(i);
            let rho = (1.0 - h * h).sqrt();
            let p = Point3::new(rho * u.cos(), rho * u.sin(), h);
            worst = worst.max(cover.distance_range(&geom::cover::Site::Point(p)).0);
        }
        assert!(worst <= 1e-13, "zone [{z0}, {z1}]: a point stands {worst:e} off its cover");
        assert!(lo <= z0 + 1e-12 && hi >= z1 - 1e-12, "zone [{z0}, {z1}] spans [{lo}, {hi}]");
        let slack = 1e-12 + 8.0 * Tol::witness().eps();
        assert!(lo >= z0 - slack && hi <= z1 + slack, "zone [{z0}, {z1}] reads no zone: [{lo}, {hi}]");
    }
}

/// Seamless caps over a spread of heights and tilts, both sides.
#[test]
fn review_probe_seamless_caps_swept() {
    let mut n = 0;
    for zi in 0..12 {
        let z = -0.95 + 1.9 * f64::from(zi) / 11.0;
        for ti in 0..14 {
            let tilt = 3.1 * f64::from(ti) / 13.0;
            for below in [false, true] {
                let what = format!("cap z {z}, tilt {tilt}, below {below}");
                let got = std::panic::catch_unwind(|| cap_cover_holds::<f64>(&what, (z, tilt, below)));
                match got {
                    Ok(()) => n += 1,
                    Err(e) => {
                        let msg = e.downcast_ref::<String>().cloned().unwrap_or_default();
                        println!("RED {what}: {msg}");
                        assert!(!msg.contains("off the cover") && !msg.contains("reaches"), "{msg}");
                    }
                }
            }
        }
    }
    println!("held {n}");
}
