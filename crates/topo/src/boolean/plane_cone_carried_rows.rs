//! **A plane × cone pair rides the carried lane where its section
//! carries**: the operation's section table holds the pair's section, a
//! germ inside both faces rides its components, and no frame is read of
//! it, by its kinds or through the production path the germ takes. A
//! plane through the apex is the apex's node, each of whose four rays is
//! a component of its own; a germ at the node names no arc here. A pose
//! that carries nothing is refused typed: the open conic, whose germs
//! ride the plane wall lane as before, where its frame is read, by its
//! conic ([`BooleanError::GermSectionOpenConic`]); the tangent generator
//! at a germ's branch, as the carry's refusal.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::join::{
    FrameError, FrameExtent, face_pair_section_loops, germ_branch, germ_rides_carried,
    pair_section_frame_at,
};
use super::section_table::SectionTable;
use super::{BooleanError, HalfGerm, Locus};
use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey};
use geom_brep::{OpenConic, SectionPick};
use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A germ inside both faces `fa` of A and `fb` of B, leaving along `dir`.
fn germ_inside(fa: FaceKey, fb: FaceKey, dir: Vec3<f64>) -> HalfGerm<f64> {
    HalfGerm {
        he: HalfEdgeKey::default(),
        a_face: fa,
        b_face: fb,
        a_locus: Locus::InFace(fa),
        b_locus: Locus::InFace(fb),
        dir,
        branch: SectionPick::Component(0),
    }
}

/// The cone wall about `z` with its apex at the origin (its lamina twin,
/// which the fixture leaves pending, put on the cone too, so the body
/// moves) and the brick whose face `x = 0` holds the apex: its section
/// the generators along `(0, ±1, 1)`.
fn apex_pair() -> (Body<f64>, Body<f64>) {
    let tol = Tol::witness();
    let (mut wall, face) =
        crate::boxes::tests::cone_wall(core::f64::consts::FRAC_PI_4, 0.3, 2.8, 0.1, 2.0);
    let carrier = wall.proven_face(face).surface().unwrap().clone();
    let twin = wall.faces().map(|(k, _)| k).find(|&k| k != face).unwrap();
    wall.lifting_rechart_refusals_for_tests(|b| {
        b.set_face_surfaces_describing(
            vec![crate::construction::Rechart::new(
                carrier,
                twin,
                geom_brep::FaceSense::ALONG,
            )],
            &[],
            tol,
        )
    })
    .unwrap();
    let brick: Body<f64> =
        crate::test_support_fixtures::brick((0.0, 1.0), (-3.0, 3.0), (-3.0, 3.0), tol);
    (wall, brick)
}

/// The cone face of `cone_body` and the face of `plane_body` on the
/// plane through the origin square to `x`.
fn apex_pair_faces(
    cone_body: &Body<f64>,
    plane_body: &Body<f64>,
    x: Vec3<f64>,
) -> (FaceKey, FaceKey) {
    let face_of = |body: &Body<f64>, keep: &dyn Fn(&geom::Surface<f64>) -> bool| {
        body.faces()
            .map(|(k, _)| k)
            .find(|&k| keep(body.proven_face(k).surface().unwrap()))
            .unwrap()
    };
    let cone = face_of(cone_body, &|s| matches!(s, geom::Surface::Cone { .. }));
    let plane = face_of(plane_body, &|s| {
        matches!(s, geom::Surface::Plane { frame, .. }
            if frame.axis().cross(x).norm() < 1e-9 && (frame.origin() - Point3::origin()).dot(x).abs() < 1e-9)
    });
    (cone, plane)
}

/// **Through the production path the glue door holds the pair, its germs
/// ride its components, and no frame is read**: the cone wall about `z`
/// against the brick whose face `x = 0` holds the apex, as built, with the
/// cone's axis reversed and with both bodies turned, both member orders.
/// The door's table holds the pair on the plane × cone pose; a germ
/// inside both faces rides the carried lane ([`germ_rides_carried`]);
/// sites up the generator the face holds name one component; and a frame
/// asked of the face pair is a desync. A pair the table does not hold, a
/// germ that does not ride, two sites of one generator naming two
/// components, or a frame served: red. Red against a `rides_carried` that
/// leaves the plane × cone pose to the frame lane.
#[test]
fn the_door_holds_the_pair_and_its_germs_ride_its_components() {
    use geom_core::{Affine3, RigidMotion};
    let tol = Tol::witness();
    let turned = |body: &Body<f64>, m: &RigidMotion<f64>| crate::transform_rigid(body, m).unwrap();
    let identity = geom_core::test_support::rigid(&Affine3::identity(), tol);
    let flip = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(
            Point3::origin(),
            Vec3::new(1.0, 0.0, 0.0),
            core::f64::consts::PI,
        ),
        tol,
    );
    let turn = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.3, -0.5, 0.8).normalize(), 0.9),
        tol,
    );
    let (wall, brick) = apex_pair();
    for (pose, axis_flip, frame) in [
        ("as built", &identity, &identity),
        ("axis reversed", &flip, &identity),
        ("turned", &identity, &turn),
        ("axis reversed, turned", &flip, &turn),
    ] {
        let cone_body = turned(&turned(&wall, axis_flip), frame);
        let plane_body = turned(&brick, frame);
        let x = frame.transform_vec(Vec3::new(1.0, 0.0, 0.0));
        let (cone, plane) = apex_pair_faces(&cone_body, &plane_body, x);
        // The generator the face holds: along `(0, 1, 1)`, flipped with
        // the cone.
        let up = frame.transform_vec(axis_flip.transform_vec(Vec3::new(0.0, 1.0, 1.0)));
        for swapped in [false, true] {
            let what = format!("{pose}, swapped {swapped}");
            let ((a, fa), (b, fb)) = if swapped {
                ((&plane_body, plane), (&cone_body, cone))
            } else {
                ((&cone_body, cone), (&plane_body, plane))
            };
            let (table, _) = super::glue::section_door(a, b, &super::Glue::none(), None, band())
                .expect("the glue door reads the pair");
            assert!(
                matches!(
                    table.held((a, fa), (b, fb)),
                    Some(Ok(section)) if matches!(section.pose(), geom_brep::PairPose::PlaneCone(_))
                ),
                "{what}: the door holds the pair on its pose"
            );
            let germ = germ_inside(fa, fb, up);
            assert!(
                matches!(
                    germ_rides_carried(&table, (a, fa), (b, fb), &germ),
                    Ok(true)
                ),
                "{what}: a germ inside both faces rides the carried lane"
            );
            let read = |t: f64| {
                germ_branch(
                    &table,
                    (a, fa),
                    (b, fb),
                    (Locus::InFace(fa), Locus::InFace(fb)),
                    Point3::origin() + up * t,
                    band(),
                )
            };
            let first =
                read(0.6).unwrap_or_else(|e| panic!("{what}: a site up the generator, {e:?}"));
            assert!(
                matches!(first, SectionPick::Component(_)),
                "{what}: a component, got {first:?}"
            );
            assert_eq!(
                read(1.5).unwrap(),
                first,
                "{what}: one generator, one component"
            );
            let framed = face_pair_section_loops(&table, (a, fa), (b, fb), band());
            assert!(
                matches!(framed, Err(BooleanError::JoinDesync { .. })),
                "{what}: no frame of a pair the value builds, got {framed:?}"
            );
        }
    }
}

/// **A plane × cone pair is never framed by its kinds**, at any extent,
/// in any pose: its section is the value's, carried.
#[test]
fn a_plane_cone_pair_is_never_framed_by_its_kinds() {
    let b = band();
    let cone = cone_about_z();
    for (what, at, normal) in [
        ("axis-normal", Point3::new(0.0, 0.0, 1.0), Vec3::unit_z()),
        (
            "tilted",
            Point3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 0.2, 1.0).normalize(),
        ),
        ("through the apex", Point3::origin(), Vec3::unit_x()),
        (
            "along the axis, off it",
            Point3::new(0.3, 0.0, 0.0),
            Vec3::unit_x(),
        ),
    ] {
        let plane = plane_at(at, normal);
        for extent in [
            FrameExtent::Radii,
            FrameExtent::Region(geom_brep::ExtentBall::fixture(Point3::origin(), 3.0)),
        ] {
            for (x, y) in [(&plane, &cone), (&cone, &plane)] {
                let got = pair_section_frame_at(x, y, extent.clone(), b);
                assert!(
                    matches!(got, Err(FrameError::Desync(_))),
                    "{what}: plane×cone by its kinds, got {got:?}"
                );
            }
        }
    }
}

/// The cone of half-angle `π/4` about `z` with its apex at the origin.
fn cone_about_z() -> geom::Surface<f64> {
    cone_placed(Placed::Base)
}

/// The plane through `at` with unit normal `normal`.
fn plane_at(at: Point3<f64>, normal: Vec3<f64>) -> geom::Surface<f64> {
    geom::Surface::Plane {
        frame: geom::Frame::new(at, normal, normal.orthonormal_basis().0),
    }
}

/// **Where a row's fixture stands**: as written, about `z` through the
/// origin, or turned `0.9` about the oblique `(0.3, −0.5, 0.8)` and then
/// shifted by `(0.7, −1.3, 2.1)`, so the cone's axis is oblique and its
/// apex off the origin.
#[derive(Clone, Copy, Debug)]
enum Placed {
    Base,
    Moved,
}

impl Placed {
    /// `v` turned (Rodrigues).
    fn vec(self, v: Vec3<f64>) -> Vec3<f64> {
        match self {
            Self::Base => v,
            Self::Moved => {
                let k = Vec3::new(0.3, -0.5, 0.8).normalize();
                let (s, c) = 0.9f64.sin_cos();
                v * c + k.cross(v) * s + k * (k.dot(v) * (1.0 - c))
            }
        }
    }

    /// `p` turned and shifted.
    fn point(self, p: Point3<f64>) -> Point3<f64> {
        let by = match self {
            Self::Base => Vec3::zero(),
            Self::Moved => Vec3::new(0.7, -1.3, 2.1),
        };
        Point3::origin() + self.vec(p - Point3::origin()) + by
    }

    /// The plane through `at` with unit normal `normal`, both written in
    /// the base frame, placed.
    fn plane(self, at: Point3<f64>, normal: Vec3<f64>) -> geom::Surface<f64> {
        plane_at(self.point(at), self.vec(normal))
    }
}

/// [`cone_about_z`], placed.
fn cone_placed(at: Placed) -> geom::Surface<f64> {
    let axis = at.vec(Vec3::unit_z());
    geom::Surface::Cone {
        frame: geom::Frame::new(at.point(Point3::origin()), axis, at.vec(Vec3::unit_x())),
        half_angle: geom::HalfAngle::fixture(core::f64::consts::FRAC_PI_4),
    }
}

/// A lone face on `surface`, of a body of its own: a vertex on the
/// surface and an edge from it to another, enough to key the face and
/// read its surface.
fn face_on(surface: &geom::Surface<f64>) -> (Body<f64>, FaceKey) {
    let mut body = Body::<f64>::new();
    let seed = body
        .mvfs(surface.eval(0.5, 1.0), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        seed.face,
        crate::construction::FaceSurface::New {
            surface: surface.clone(),
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    body.mev_line(
        crate::construction::MevSite::Lone {
            r#loop: seed.r#loop,
        },
        surface.eval(0.5, 1.5),
        Tol::witness(),
    )
    .unwrap();
    (body, seed.face)
}

/// Two lone faces, each with its body, and the table that read them.
type ReadPair = (
    (Body<f64>, FaceKey),
    (Body<f64>, FaceKey),
    SectionTable<f64>,
);

/// Two lone faces on `sa` and `sb` ([`face_on`]), and the table that read
/// the first against the second over the ball of radius 3 about the
/// origin, placed.
fn read_pair(sa: &geom::Surface<f64>, sb: &geom::Surface<f64>, at: Placed) -> ReadPair {
    let ((a, fa), (b, fb)) = (face_on(sa), face_on(sb));
    let region = geom_brep::ExtentBall::fixture(at.point(Point3::origin()), 3.0);
    let mut reader = SectionTable::reader(None, Some(region), band());
    let key = |body: &Body<f64>, f| body.get_face(f).unwrap().surface;
    reader.read((key(&a, fa), sa), (key(&b, fb), sb));
    let table = reader.finish();
    ((a, fa), (b, fb), table)
}

/// **Each of the apex's four rays is a component of its own, and the
/// apex is the node**: the plane `x = 0` through the apex of the cone
/// about `z`, read over a ball holding the apex, both member orders, and
/// again with both placed on an oblique axis, the apex moved ([`Placed`]). A
/// site up either generator, on either nappe, names its ray's component,
/// the same one along the ray, and the four rays name four components; a
/// site at the apex names no arc here ([`super::NodeWhy::GermOnNode`]):
/// the vertex pierce reads a germ leaving a node from the node's own arc.
/// Red against an arm that lists a generator whole across the apex (its
/// two nappes then name one component), and against one that lists no
/// node (the apex then reads on a component).
#[test]
fn each_ray_of_the_apex_is_a_component_and_the_apex_is_the_node() {
    for (at, plane_first) in [Placed::Base, Placed::Moved]
        .into_iter()
        .flat_map(|at| [(at, true), (at, false)])
    {
        let cone = cone_placed(at);
        let plane = at.plane(Point3::origin(), Vec3::unit_x());
        let (sa, sb) = if plane_first {
            (&plane, &cone)
        } else {
            (&cone, &plane)
        };
        let ((a, fa), (b, fb), table) = read_pair(sa, sb, at);
        let read = |p: Point3<f64>| {
            germ_branch(
                &table,
                (&a, fa),
                (&b, fb),
                (Locus::InFace(fa), Locus::InFace(fb)),
                p,
                band(),
            )
        };
        let mut seen = Vec::new();
        for ray in [
            Vec3::new(0.0, 1.0, 1.0),
            Vec3::new(0.0, -1.0, 1.0),
            Vec3::new(0.0, 1.0, -1.0),
            Vec3::new(0.0, -1.0, -1.0),
        ] {
            let what = format!("{at:?}, plane first {plane_first}, ray {ray:?}");
            let ray = at.vec(ray);
            let apex = at.point(Point3::origin());
            let near = read(apex + ray * 0.4)
                .unwrap_or_else(|e| panic!("{what}: a site on the ray, {e:?}"));
            assert!(
                matches!(near, SectionPick::Component(_)),
                "{what}: {near:?}"
            );
            assert_eq!(
                read(apex + ray * 1.2).unwrap(),
                near,
                "{what}: one ray, one component"
            );
            assert!(
                !seen.contains(&near),
                "{what}: a ray of its own, got {near:?}"
            );
            seen.push(near);
        }
        let at_apex = read(at.point(Point3::origin()));
        assert!(
            matches!(
                at_apex,
                Err(BooleanError::NodeUnbuilt {
                    why: super::NodeWhy::GermOnNode,
                    ..
                })
            ),
            "{at:?}, plane first {plane_first}: the apex is the node, got {at_apex:?}"
        );
    }
}

/// **A pose that carries nothing is refused typed**: against the cone
/// about `z`, the plane `x = 0.3` (a hyperbola) and the plane through
/// `(0.3, 0, 0)` parallel to a generator (a parabola) carry no component,
/// so a germ inside both faces names none (`SectionPick::Only`, the plane
/// wall lane's, as before the pair was on the value) and its frame refuses
/// naming the conic ([`BooleanError::GermSectionOpenConic`], whose text
/// names it and not the other); the plane through the apex tangent along
/// a generator refuses the germ's branch as the carry's refusal of the
/// tangent generator ([`BooleanError::GermSectionUnbuilt`]). Both member
/// orders, as written and placed on an oblique axis, the apex moved
/// ([`Placed`]). Red against a `section_unbuilt` that reads the open conic's
/// carry refusal as any other (the open conic then refuses unbuilt),
/// against one that reads every unminted carrier as an open conic, and
/// against a branch that reads an open conic's carry (it then refuses at
/// the mint, where the plane wall lane took it before).
#[test]
fn a_pose_that_carries_nothing_refuses_typed() {
    let h = core::f64::consts::FRAC_1_SQRT_2;
    let rows = |at: Placed| {
        [
            (
                "hyperbola",
                at.plane(Point3::new(0.3, 0.0, 0.0), Vec3::unit_x()),
                at.point(Point3::new(0.3, 0.0, 0.3)),
                Some((OpenConic::Hyperbola, "a hyperbola", "a parabola")),
            ),
            (
                "parabola",
                at.plane(Point3::new(0.3, 0.0, 0.0), Vec3::new(h, 0.0, h)),
                // The vertex, where the plane `x + z = 0.3` meets the
                // generator along `(1, 0, 1)`.
                at.point(Point3::new(0.15, 0.0, 0.15)),
                Some((OpenConic::Parabola, "a parabola", "a hyperbola")),
            ),
            (
                "tangent generator",
                at.plane(Point3::origin(), Vec3::new(h, 0.0, -h)),
                at.point(Point3::new(0.5, 0.0, 0.5)),
                None,
            ),
        ]
    };
    for at in [Placed::Base, Placed::Moved] {
        let cone = cone_placed(at);
        for (what, plane, site, named) in rows(at) {
            for plane_first in [true, false] {
                let what = format!("{what}, {at:?}, plane first {plane_first}");
                let (sa, sb) = if plane_first {
                    (&plane, &cone)
                } else {
                    (&cone, &plane)
                };
                let ((a, fa), (b, fb), table) = read_pair(sa, sb, at);
                let got = germ_branch(
                    &table,
                    (&a, fa),
                    (&b, fb),
                    (Locus::InFace(fa), Locus::InFace(fb)),
                    site,
                    band(),
                );
                match named {
                    Some((conic, name, other)) => {
                        assert!(
                            matches!(got, Ok(SectionPick::Only)),
                            "{what}: an open conic names no component, got {got:?}"
                        );
                        let framed = face_pair_section_loops(&table, (&a, fa), (&b, fb), band());
                        let Err(
                            refused @ BooleanError::GermSectionOpenConic {
                                conic: got_conic, ..
                            },
                        ) = &framed
                        else {
                            panic!(
                                "{what}: the open conic's frame refuses by name, got {framed:?}"
                            );
                        };
                        assert_eq!(*got_conic, conic, "{what}: the conic the refusal names");
                        let text = refused.render(geom_brep::recourse::Reading::Build);
                        assert!(
                            text.contains(name) && !text.contains(other),
                            "{what}: the text names {name} and not {other}: {text}"
                        );
                    }
                    None => assert!(
                        matches!(
                            &got,
                            Err(BooleanError::GermSectionUnbuilt {
                                why: super::SectionUnbuilt::Carry(
                                    geom_brep::CarryRefusal::Unminted(
                                        geom_brep::NoCarrier::Tangent
                                    )
                                ),
                                ..
                            })
                        ),
                        "{what}: the tangent generator refuses its carry, got {got:?}"
                    ),
                }
            }
        }
    }
}
