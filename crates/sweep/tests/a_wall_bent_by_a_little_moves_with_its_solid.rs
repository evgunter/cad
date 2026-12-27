//! **A prism with one side bent by a little is shelled and drafted as any
//! other**, square to the axes or turned. The bend's two walls are near
//! parallel, `m·ε` apart over the side's length, so whatever is divided by
//! their sine is `L/(m·ε)` times as loose as what it was read from. A turned
//! prism rounds its normals, and a square one does not.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{corners, extruded, finished};
use topo::construction::Construct as _;

/// The prism: `long` on its bent side, half that deep and high, the bend `m`
/// bands over that length, outward or inward.
#[derive(Clone, Copy, Debug)]
struct Bent {
    long: f64,
    bands: f64,
    out: f64,
    turned: bool,
    /// How far the bend's second wall is stored off its four corners, in ε:
    /// above them at one end of the ridge and below them at the other.
    off: f64,
    /// A round hole through it from the floor up, this much of `long` across.
    bore: f64,
}

impl Bent {
    /// The slope of each half of the bent side.
    fn slope(self) -> f64 {
        self.out * self.bands * Tol::witness().eps() / (2.0 * self.long)
    }

    fn floor(self) -> RigidMotion<f64> {
        let (aim, x) = if self.turned {
            (Vec3::new(0.3, -0.5, 0.7), Vec3::new(0.8, 0.31, 0.1))
        } else {
            (Vec3::unit_z(), Vec3::unit_x())
        };
        RigidMotion::from_aim_and_reference(
            Point3::new(0.1, 0.2, -0.3),
            UnitVec3::along(aim),
            x,
            geom_core::test_support::StandIn::Reading,
            Band::linear(Tol::witness()).unwrap(),
        )
        .unwrap()
    }

    fn body(self) -> topo::AtRestBody<f64> {
        let (tol, l) = (Tol::witness(), self.long);
        let dip = -self.slope() * l / 2.0;
        let ring = [
            (0.0, 0.0),
            (0.5 * l, dip),
            (l, 0.0),
            (l, 0.5 * l),
            (0.0, 0.5 * l),
        ];
        let floor = self.floor();
        let plane = profile::SketchPlane::from_frame(floor);
        let mut loops = vec![bulge_loop(corners(&ring))];
        if self.bore != 0.0 {
            let end = |way: f64| (0.5 * l + way * self.bore * l / 2.0, 0.27 * l);
            let round = corners(&[end(1.0), end(-1.0)]).into_iter();
            loops.push(bulge_loop(round.map(|(p, _)| (p, 1.0)).collect()));
        }
        let mut body = extruded(plane, loops, 0.5 * l, tol);
        if self.off != 0.0 {
            let middle = floor.transform_point(Point3::new(0.75 * l, dip / 2.0, 0.25 * l));
            let outward = floor.transform_vec(Vec3::new(self.slope(), -1.0, 0.0));
            let up = floor.transform_vec(Vec3::unit_z());
            let (face, frame, sense) = body
                .faces()
                .filter_map(|(f, face)| match body.face_surface(f) {
                    Ok(geom::Surface::Plane { frame }) => Some((f, *frame, face.sense)),
                    _ => None,
                })
                .min_by(|a, b| {
                    let lean = |n: Vec3<f64>| n.cross(outward).norm() + (n.dot(up)).abs();
                    let far = |f: &geom::Frame<f64>| {
                        lean(f.axis()) + f.axis().dot(middle - f.origin()).abs()
                    };
                    far(&a.1).total_cmp(&far(&b.1))
                })
                .unwrap();
            let lean = up * (self.off * tol.eps() / (0.25 * l));
            let normal = UnitVec3::along(frame.axis() + lean);
            let charts = vec![topo::construction::Rechart::new(
                geom::Surface::Plane {
                    frame: geom::Frame::new(middle, normal.get(), frame.u_ref()),
                },
                face,
                sense,
            )];
            let specs = body.carried_redescriptions(&charts).unwrap();
            let specs = topo::construction::Redescription::keeping_curves(specs);
            body.set_face_surfaces_describing(charts, &specs, tol)
                .unwrap();
        }
        finished("the bent prism", body, tol)
    }

    /// The bend's two corners `inward` of the outer ones, each as how far it
    /// stands along the wall from the middle, and its height.
    fn ridge(self, body: &topo::Body<f64>, inward: f64) -> Vec<(f64, f64)> {
        let floor = self.floor();
        let origin = floor.transform_point(Point3::origin());
        let [x, y, z] =
            [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|v| floor.transform_vec(v));
        let mut found: Vec<(f64, f64)> = body
            .vertex_points()
            .map(|(_, p)| p - origin)
            .filter(|w| {
                (w.dot(x) / self.long - 0.5).abs() < 0.1
                    && (w.dot(y) + self.slope() * self.long / 2.0 - inward).abs()
                        < 0.4 * inward.max(1e-3 * self.long)
            })
            .map(|w| (w.dot(x) - 0.5 * self.long, w.dot(z)))
            .collect();
        found.sort_by(|a, b| a.1.total_cmp(&b.1));
        found
    }
}

/// Every prism of the rows, its bend's second wall stored `off` its corners.
fn every(off: f64) -> impl Iterator<Item = Bent> {
    let sizes = [1.0, 100.0];
    let ways = [(1.0, false), (1.0, true), (-1.0, false), (-1.0, true)];
    sizes.into_iter().flat_map(move |long| {
        [40.0, 1e4].into_iter().flat_map(move |bands| {
            ways.into_iter().map(move |(out, turned)| Bent {
                long,
                bands,
                out,
                turned,
                off,
                bore: 0.0,
            })
        })
    })
}

fn volume(body: &topo::AtRestBody<f64>) -> f64 {
    let tol = Tol::witness();
    topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure
        .volume
}

/// **It shells, turned or square**, to the volume of the wall about the
/// cavity whose five sides are the prism's moved in by the thickness. Red
/// where the corner between the bend's walls is placed by a quotient by their
/// sine and then read against the walls ("the planes meeting here do not
/// concur"), where its two corners are asked to keep the edge's stored
/// direction (`TogetherEdgeDisagreement`), or where the walls are read against
/// each other beside the corners they share (`MovedWallSide` in the band). The
/// bored ones go through the door that moves curved walls.
#[test]
fn a_bent_prism_shells_square_or_turned() {
    let tol = Tol::witness();
    let bored = every(0.0).map(|bent| Bent { bore: 0.1, ..bent });
    for bent in every(0.0).chain(every(0.45)).chain(bored) {
        let l = bent.long;
        let t = if bent.bore == 0.0 { 0.1 } else { 0.05 } * l;
        let body = bent.body();
        let shelled = topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        topo::validate_geometric(&shelled.body, tol).unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        // Half the cavity's section: a trapezoid from the bent side, moved in
        // by `t` square to itself, up to the far one.
        let slope = bent.slope();
        let low = |x: f64| -slope * x + t * slope.hypot(1.0);
        let half = (0.5 * l - t - low(t).midpoint(low(0.5 * l))) * (0.5 * l - t);
        let section = l * (0.5 * l) + slope * l * l / 4.0;
        let bore = bent.bore * l / 2.0;
        let disc = |r: f64| core::f64::consts::PI * r.powi(2);
        let round = if bore == 0.0 { 0.0 } else { disc(bore + t) };
        let want = (section - disc(bore)) * 0.5 * l - (2.0 * half - round) * (0.5 * l - 2.0 * t);
        let got = volume(&shelled.body);
        let allowed = 4.0 * l * l * tol.eps() + 1e-13 * l.powi(3);
        assert!((got - want).abs() < allowed, "{bent:?}: {got} for {want}");
    }
}

/// **A thin shell of a wall stored half an ε off its corners moves them by
/// little**: at a thickness `t`, along the wall by the ridge's lean on the two
/// stored planes, `t` times twice the stand-off over the bend, and not by the
/// stand-off over the bend's sine, 11 mm in a metre at 40 bands. Red where a
/// corner is moved onto the planes from where it stands.
#[test]
fn a_thin_shell_does_not_slide_a_corner_by_its_stand_off() {
    let tol = Tol::witness();
    for bent in every(0.45) {
        let t = 1e-3 * bent.long;
        let shelled = topo::shell(&bent.body(), t, tol, geom_core::WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        let ridge = bent.ridge(&shelled.body, t);
        assert_eq!(ridge.len(), 2, "{bent:?}: {ridge:?}");
        for (along, _) in ridge {
            let lean = bent.off / (0.25 * bent.bands);
            assert!(
                along.abs() < 1.1 * t * lean + 4.0 * tol.eps(),
                "{bent:?}: {along:e} along the wall"
            );
        }
    }
}

/// **A wall too thick for the ridge is refused, and named so**: the ridge's two
/// corners, moved in by 0.3 of the side from a height of half of it, pass each
/// other, and their edge runs from corner to corner no more than it did along
/// its stored direction. Red where that edge is turned to run forward.
#[test]
fn a_ridge_whose_corners_pass_each_other_is_refused() {
    let tol = Tol::witness();
    for bent in every(0.0).chain(every(0.45)) {
        let shelled = topo::shell(
            &bent.body(),
            0.3 * bent.long,
            tol,
            geom_core::WorkAllowance::ONE,
        );
        let Err(topo::ShellError::Face { error, .. }) = shelled else {
            panic!("{bent:?}: a cavity of no height is refused");
        };
        assert!(
            matches!(*error, topo::ReplaceFaceError::MovedCornersPass { .. }),
            "{bent:?}: {error:?}"
        );
    }
}

/// **A draft holds the corners that its walls turn about**: both walls of the
/// bend drafted from the floor, whose two corners of the bend stay. Red where
/// the corner is moved onto the turned planes from where it stands, which
/// slides it along the wall by the stand-off over the bend's sine.
#[test]
fn a_draft_does_not_slide_a_corner_on_its_pivot_by_its_stand_off() {
    let tol = Tol::witness();
    for bent in every(0.45).filter(|bent| bent.long == 1.0) {
        let operand = bent.body();
        let floor = bent.floor();
        let up = floor.transform_vec(Vec3::unit_z());
        let out = floor.transform_vec(-Vec3::unit_y());
        let walls: Vec<topo::FaceKey> = operand
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                topo::face_normal::face_plane(&operand, f).is_some_and(|p| p.normal.dot(out) > 0.9)
            })
            .collect();
        assert_eq!(walls.len(), 2, "{bent:?}");
        let draft = topo::Draft {
            neutral: topo::NeutralPlane {
                origin: floor.transform_point(Point3::origin()),
                normal: UnitVec3::along(up),
            },
            pull: UnitVec3::along(up),
            angle: geom_core::Angle::radians(0.03),
        };
        let drafted = topo::draft_faces(&operand, &walls, draft, tol)
            .unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        let ridge = bent.ridge(&drafted.body, 0.0);
        let &(along, height) = ridge
            .first()
            .unwrap_or_else(|| panic!("{bent:?}: the bend has a corner on the floor"));
        assert!(height.abs() < 1e-9, "{bent:?}: {ridge:?}");
        assert!(
            along.abs() < 1e-2 * bent.off / bent.bands + 4.0 * tol.eps(),
            "{bent:?}: {along:e} along the wall"
        );
    }
}
