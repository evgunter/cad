//! **A prism with one side bent by a little is shelled and drafted, and has one
//! face moved, as any other**, square to the axes or turned, and so is a
//! pyramid with a tip of four planes. The bend's two walls are near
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

/// `face` moved outward by `d`, as its chart states it.
fn outward(body: &topo::Body<f64>, face: topo::FaceKey, d: f64) -> topo::ChartMove<f64> {
    let same = body.get_face(face).unwrap().sense.same_sense();
    topo::ChartMove {
        faces: vec![face],
        distance: if same { d } else { -d },
    }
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
/// concur"), or where its two corners are asked to keep the edge's stored
/// direction (`TogetherEdgeDisagreement`). The bored ones go through the door
/// that moves curved walls.
fn shells_square_or_turned(prisms: impl Iterator<Item = Bent>) {
    let tol = Tol::witness();
    for bent in prisms {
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

/// The prisms of [`every`] whose bend is `bands` over its length. They and
/// their sizes are shared out among the rows, each a fraction of a second.
fn bent_by(bands: f64, off: f64) -> impl Iterator<Item = Bent> {
    every(off).filter(move |bent| bent.bands == bands)
}

/// Those of [`bent_by`] that are `long`, each with a hole through it.
fn bored(bands: f64, long: f64) -> impl Iterator<Item = Bent> {
    (bent_by(bands, 0.0).filter(move |bent| bent.long == long))
        .map(|bent| Bent { bore: 0.1, ..bent })
}

/// [`shells_square_or_turned`], bent by 40 bands.
#[test]
fn a_slightly_bent_prism_shells_square_or_turned() {
    shells_square_or_turned(bent_by(40.0, 0.0));
}

/// [`shells_square_or_turned`], bent by 1e4 bands.
#[test]
fn a_bent_prism_shells_square_or_turned() {
    shells_square_or_turned(bent_by(1e4, 0.0));
}

/// [`shells_square_or_turned`], bent by 40 bands, a wall stored off its corners.
#[test]
fn a_slightly_bent_prism_off_its_corners_shells_square_or_turned() {
    shells_square_or_turned(bent_by(40.0, 0.45));
}

/// [`shells_square_or_turned`], bent by 1e4 bands, a wall stored off its corners.
#[test]
fn a_bent_prism_off_its_corners_shells_square_or_turned() {
    shells_square_or_turned(bent_by(1e4, 0.45));
}

/// [`shells_square_or_turned`], bored, 1 m long and bent by 40 bands.
#[test]
fn a_bored_slightly_bent_prism_a_metre_long_shells_square_or_turned() {
    shells_square_or_turned(bored(40.0, 1.0));
}

/// [`shells_square_or_turned`], bored, 100 m long and bent by 40 bands.
#[test]
fn a_bored_slightly_bent_prism_a_hundred_metres_long_shells_square_or_turned() {
    shells_square_or_turned(bored(40.0, 100.0));
}

/// [`shells_square_or_turned`], bored, 1 m long and bent by 1e4 bands.
#[test]
fn a_bored_bent_prism_a_metre_long_shells_square_or_turned() {
    shells_square_or_turned(bored(1e4, 1.0));
}

/// [`shells_square_or_turned`], bored, 100 m long and bent by 1e4 bands.
#[test]
fn a_bored_bent_prism_a_hundred_metres_long_shells_square_or_turned() {
    shells_square_or_turned(bored(1e4, 100.0));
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

/// **A draft holds the corners that its walls turn about, at any angle**: both
/// walls of the bend drafted from the floor, whose corner of the bend stays. Red
/// where the corner is moved onto the turned planes from where it stands, which
/// slides it along the wall by the stand-off over the bend's sine, or is asked
/// to stand off the turned wall as it stood off it before, which slides it by a
/// part of that that grows with the angle.
fn a_draft_holds_its_pivot(prisms: impl Iterator<Item = Bent>) {
    let tol = Tol::witness();
    for bent in prisms {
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
        let stood = bent.ridge(&operand, 0.0)[0].0;
        for angle in [1e-3, 0.03, 0.1, 0.3, 0.5, -0.3] {
            let draft = topo::Draft {
                neutral: topo::NeutralPlane {
                    origin: floor.transform_point(Point3::origin()),
                    normal: UnitVec3::along(up),
                },
                pull: UnitVec3::along(up),
                angle: geom_core::Angle::radians(angle),
            };
            let drafted = topo::draft_faces(&operand, &walls, draft, tol)
                .unwrap_or_else(|e| panic!("{bent:?} by {angle}: {e:?}"));
            let ridge = bent.ridge(&drafted.body, 0.0);
            let &(along, height) = ridge
                .first()
                .unwrap_or_else(|| panic!("{bent:?}: the bend has a corner on the floor"));
            // It is on the neutral plane, so nothing is asked of it: what is
            // left is the rounding of its coordinates, some 1e-16 of the size.
            let moved = [along - stood, height].map(|by| by.abs() / bent.long);
            assert!(
                moved.iter().all(|&by| by < 1e-14),
                "{bent:?} by {angle}: {moved:?}"
            );
        }
    }
}

/// [`a_draft_holds_its_pivot`], bent by 40 bands.
#[test]
fn a_draft_does_not_slide_a_slight_bends_corner_on_its_pivot_by_its_stand_off() {
    a_draft_holds_its_pivot(bent_by(40.0, 0.45));
}

/// [`a_draft_holds_its_pivot`], bent by 1e4 bands.
#[test]
fn a_draft_does_not_slide_a_corner_on_its_pivot_by_its_stand_off() {
    a_draft_holds_its_pivot(bent_by(1e4, 0.45));
}

/// **One wall of the bend moves alone**, and the ridge slides along the other
/// wall to where the moved one meets it, both its corners alike. Red where a
/// corner is read once along each edge that ends there and the places are held
/// to each other, since each is a rounding, or the wall's stand-off from its
/// corners, over the bend's sine from the next (`VertexDisagreement`).
fn one_wall_moves_alone(prisms: impl Iterator<Item = Bent>) {
    let tol = Tol::witness();
    // Two planes are told apart over a quarter of the side here, so a bend of
    // 40 bands is on the edge of their band.
    let wider = |bent: Bent| Bent {
        bands: bent.bands.max(100.0),
        ..bent
    };
    for bent in prisms.map(wider) {
        let body = bent.body();
        let floor = bent.floor();
        let [x, y] = [Vec3::unit_x(), -Vec3::unit_y()].map(|v| floor.transform_vec(v));
        let origin = floor.transform_point(Point3::origin());
        let walls = body.faces().filter_map(|(f, _)| {
            let plane = topo::face_normal::face_plane(&body, f)?;
            (plane.normal.dot(y) > 0.9).then_some((f, plane.normal))
        });
        let mut moved = 0;
        for (wall, normal) in walls {
            // The first wall's normal leans to the start where the bend is outward.
            let first = normal.dot(x) * bent.out < 0.0;
            for slide in [0.2, -0.2, 0.05] {
                let d = slide * 2.0 * bent.slope() * bent.long;
                let mut one = topo::Body::clone(&body);
                topo::replace_face_offset(&mut one, wall, d, tol, geom_core::WorkAllowance::ONE)
                    .unwrap_or_else(|e| panic!("{bent:?}, {slide}: {e:?}"));
                topo::validate_geometric(&one, tol)
                    .unwrap_or_else(|e| panic!("{bent:?}, {slide}: {e:?}"));
                let want = bent.long * (0.5 - if first { slide } else { -slide });
                let ridge: Vec<f64> = (one.vertex_points())
                    .map(|(_, p)| (p - origin).dot(x))
                    .filter(|along| (along / bent.long - 0.5).abs() < 0.45)
                    .collect();
                assert_eq!(ridge.len(), 2, "{bent:?}, {slide}: {ridge:?}");
                // The bend as its normals are stored: each is rounded.
                let rounded = 8.0 * f64::EPSILON / bent.slope().abs();
                let allowed = (rounded * slide.abs() + 1e-3 * slide.abs()) * bent.long;
                for along in ridge {
                    assert!(
                        (along - want).abs() < allowed,
                        "{bent:?}, {slide}: {along} for {want}"
                    );
                }
                moved += 1;
            }
        }
        assert_eq!(moved, 6, "{bent:?}");
    }
}

/// [`one_wall_moves_alone`], bent by 100 bands, on its corners.
#[test]
fn a_wall_of_the_slight_bend_moves_alone() {
    one_wall_moves_alone(bent_by(40.0, 0.0));
}

/// [`one_wall_moves_alone`], bent by 100 bands, a wall stored 0.45 ε off its corners.
#[test]
fn a_wall_of_the_slight_bend_half_an_eps_off_moves_alone() {
    one_wall_moves_alone(bent_by(40.0, 0.45));
}

/// [`one_wall_moves_alone`], bent by 100 bands, a wall stored 0.9 ε off its corners.
#[test]
fn a_wall_of_the_slight_bend_an_eps_off_moves_alone() {
    one_wall_moves_alone(bent_by(40.0, 0.9));
}

/// [`one_wall_moves_alone`], bent by 1e4 bands, on its corners.
#[test]
fn a_wall_of_the_bend_moves_alone() {
    one_wall_moves_alone(bent_by(1e4, 0.0));
}

/// [`one_wall_moves_alone`], bent by 1e4 bands, a wall stored 0.45 ε off its corners.
#[test]
fn a_wall_of_the_bend_half_an_eps_off_moves_alone() {
    one_wall_moves_alone(bent_by(1e4, 0.45));
}

/// [`one_wall_moves_alone`], bent by 1e4 bands, a wall stored 0.9 ε off its corners.
#[test]
fn a_wall_of_the_bend_an_eps_off_moves_alone() {
    one_wall_moves_alone(bent_by(1e4, 0.9));
}

/// **Both walls of the bend move out together, by any distance**: the ridge
/// goes out between them, by either door. Carried by one wall and by the other
/// it lands in two places, the distance times the bend apart. Red where the
/// general door carries it unless the two are past the band apart, and refuses
/// between: from ε to eleven times that.
#[test]
fn the_bends_two_walls_move_together_by_any_distance() {
    let tol = Tol::witness();
    // A wider bend than `every`'s least, as in the row above.
    let metre = bent_by(1e4, 0.0).filter(|bent| bent.long == 1.0);
    for bent in metre.map(|bent| Bent {
        bands: 100.0,
        ..bent
    }) {
        let (body, floor) = (bent.body(), bent.floor());
        let out = floor.transform_vec(-Vec3::unit_y());
        let middle = floor.transform_point(Point3::new(0.5, -bent.slope() / 2.0, 0.0));
        for parted in [0.5, 1.5, 3.0, 7.0] {
            let d = parted / bent.bands;
            let moves: Vec<_> = (body.faces().map(|(f, _)| f))
                .map(|f| {
                    let plane = topo::face_normal::face_plane(&body, f).unwrap();
                    let wall = plane.normal.dot(out) > 0.9;
                    outward(&body, f, if wall { d } else { 0.0 })
                })
                .collect();
            for planes in [true, false] {
                let what = format!("{bent:?}, {parted} ε apart, planes {planes}");
                let one =
                    moved_by(planes, &body, &moves).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                topo::validate_geometric(&one, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let ridge: Vec<_> = (one.vertex_points())
                    .map(|(_, p)| p - middle)
                    .filter(|w| w.dot(floor.transform_vec(Vec3::unit_x())).abs() < 0.1)
                    .filter(|w| w.dot(out) > 0.0)
                    .collect();
                assert_eq!(ridge.len(), 2, "{what}");
                let off = ridge.iter().map(|w| (w.dot(out) - d).abs());
                assert!(off.fold(0.0, f64::max) < tol.eps(), "{what}: {ridge:?}");
            }
        }
    }
}

/// **An end that leans moves along the bend's ridge, which stays**: its corner
/// there goes along the ridge as it is stored. Red where the corner is placed
/// by the two walls' normals, whose crossing is tilted off the ridge by their
/// rounding over the bend's sine, and where it is read along each edge.
fn a_leaning_end_moves_along_the_ridge(prisms: impl Iterator<Item = Bent>) {
    let tol = Tol::witness();
    for bent in prisms {
        let operand = bent.body();
        let floor = bent.floor();
        let [x, y, up] =
            [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()].map(|v| floor.transform_vec(v));
        let cap = |body: &topo::Body<f64>| {
            let faces = body.faces().map(|(f, _)| f);
            let plane = |f| topo::face_normal::face_plane(body, f);
            faces
                .filter_map(|f| plane(f).map(|p| (f, p.normal)))
                .find(|(_, n)| n.dot(up) > 0.7)
                .unwrap()
        };
        let far = floor.transform_point(Point3::new(0.0, 0.5 * bent.long, 0.0));
        let draft = topo::Draft {
            neutral: topo::NeutralPlane {
                origin: far,
                normal: UnitVec3::along(y),
            },
            pull: UnitVec3::along(y),
            angle: geom_core::Angle::radians(0.2),
        };
        let leaning = topo::draft_faces(&operand, &[cap(&operand).0], draft, tol)
            .unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        let ridge = |body: &topo::Body<f64>| {
            let origin = floor.transform_point(Point3::origin());
            let mut found: Vec<Vec3<f64>> = (body.vertex_points())
                .map(|(_, p)| p - origin)
                .filter(|w| (w.dot(x) / bent.long - 0.5).abs() < 0.1)
                .collect();
            found.sort_by(|a, b| a.dot(up).total_cmp(&b.dot(up)));
            assert_eq!(found.len(), 2, "{bent:?}");
            (found[0], found[1])
        };
        let (foot, top) = ridge(&leaning.body);
        let (face, normal) = cap(&leaning.body);
        for d in [0.05 * bent.long, -0.05 * bent.long] {
            // At 0.9 ε the ridge itself runs more than ε off its wall further out.
            if bent.off > 0.5 && d > 0.0 {
                continue;
            }
            let mut one = topo::Body::clone(&leaning.body);
            topo::replace_face_offset(&mut one, face, d, tol, geom_core::WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{bent:?}, {d}: {e:?}"));
            topo::validate_geometric(&one, tol).unwrap_or_else(|e| panic!("{bent:?}, {d}: {e:?}"));
            let (stays, lands) = ridge(&one);
            let along = (top - foot).normalize();
            let want = top + along * (d / along.dot(normal));
            let off = (lands - want).norm();
            assert!(off < tol.eps(), "{bent:?}, {d}: {off:e} off the ridge");
            assert!(
                (stays - foot).norm() < 1e-3 * tol.eps(),
                "{bent:?}, {d}: the foot moved"
            );
        }
    }
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 40 bands, on its corners.
#[test]
fn an_end_that_leans_moves_along_the_slight_bends_ridge() {
    a_leaning_end_moves_along_the_ridge(bent_by(40.0, 0.0));
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 40 bands, a wall stored 0.45 ε off its corners.
#[test]
fn an_end_that_leans_moves_along_the_slight_bends_ridge_half_an_eps_off() {
    a_leaning_end_moves_along_the_ridge(bent_by(40.0, 0.45));
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 40 bands, a wall stored 0.9 ε off its corners.
#[test]
fn an_end_that_leans_moves_along_the_slight_bends_ridge_an_eps_off() {
    a_leaning_end_moves_along_the_ridge(bent_by(40.0, 0.9));
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 1e4 bands, on its corners.
#[test]
fn an_end_that_leans_moves_along_the_bends_ridge() {
    a_leaning_end_moves_along_the_ridge(bent_by(1e4, 0.0));
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 1e4 bands, a wall stored 0.45 ε off its corners.
#[test]
fn an_end_that_leans_moves_along_the_bends_ridge_half_an_eps_off() {
    a_leaning_end_moves_along_the_ridge(bent_by(1e4, 0.45));
}

/// [`a_leaning_end_moves_along_the_ridge`], bent by 1e4 bands, a wall stored 0.9 ε off its corners.
#[test]
fn an_end_that_leans_moves_along_the_bends_ridge_an_eps_off() {
    a_leaning_end_moves_along_the_ridge(bent_by(1e4, 0.9));
}

/// **Two planes that move at a corner of four take it along the edge that
/// stays.** The prism's top is a roof whose crease ends on the bend's ridge, and
/// both slopes move as far, so the corner goes along the ridge. Red where the
/// corner is read once along each edge that ends at it, and the readings are
/// compared: between the two walls they part by a stand-off over their sine.
fn a_roof_moves_up_the_ridge(prisms: impl Iterator<Item = Bent>) {
    let tol = Tol::witness();
    for bent in prisms {
        let (l, floor) = (bent.long, bent.floor());
        let side = RigidMotion::from_aim_and_reference(
            floor.transform_point(Point3::new(0.0, l, 0.0)),
            UnitVec3::along(floor.transform_vec(-Vec3::unit_y())),
            floor.transform_vec(Vec3::unit_x()),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap();
        let house = [
            (-0.5, -0.1),
            (1.5, -0.1),
            (1.5, 0.4),
            (0.5, 0.45),
            (-0.5, 0.4),
        ];
        let house: Vec<(f64, f64)> = house.iter().map(|&(x, z)| (x * l, z * l)).collect();
        let house = extruded(
            profile::SketchPlane::from_frame(side),
            vec![bulge_loop(corners(&house))],
            2.0 * l,
            tol,
        );
        let house = finished("the house", house, tol);
        let body = topo::intersect(&bent.body(), &house, tol)
            .unwrap_or_else(|e| panic!("{bent:?}: {e:?}"));
        let body = body.body().unwrap().body.clone();
        let up = floor.transform_vec(Vec3::unit_z());
        let slopes: Vec<topo::FaceKey> = (body.faces().map(|(f, _)| f))
            .filter(|&f| {
                topo::face_normal::face_plane(&body, f).is_some_and(|p| p.normal.dot(up) > 0.9)
            })
            .collect();
        assert_eq!(slopes.len(), 2, "{bent:?}");
        for d in [-0.2 * l, -0.1 * l, 0.02 * l] {
            let moves: Vec<topo::ChartMove<f64>> = (body.faces().map(|(f, _)| f))
                .map(|f| outward(&body, f, if slopes.contains(&f) { d } else { 0.0 }))
                .collect();
            let mut one = topo::Body::clone(&body);
            let band = Band::linear(tol).unwrap();
            let allowance = geom_core::WorkAllowance::ONE;
            topo::offset_surfaces_together(&mut one, &moves, band, tol, allowance)
                .unwrap_or_else(|e| panic!("{bent:?}, {d}: {e:?}"));
            topo::validate_geometric(&one, tol).unwrap_or_else(|e| panic!("{bent:?}, {d}: {e:?}"));
        }
    }
}

/// [`a_roof_moves_up_the_ridge`], bent by 40 bands, 1 m long.
#[test]
fn a_roof_over_the_slight_bend_a_metre_long_moves_up_the_ridge() {
    a_roof_moves_up_the_ridge(bent_by(40.0, 0.9).filter(|bent| bent.long == 1.0));
}

/// [`a_roof_moves_up_the_ridge`], bent by 40 bands, 100 m long.
#[test]
fn a_roof_over_the_slight_bend_a_hundred_metres_long_moves_up_the_ridge() {
    a_roof_moves_up_the_ridge(bent_by(40.0, 0.9).filter(|bent| bent.long == 100.0));
}

/// [`a_roof_moves_up_the_ridge`], bent by 1e4 bands, 1 m long.
#[test]
fn a_roof_over_the_bend_a_metre_long_moves_up_the_ridge() {
    a_roof_moves_up_the_ridge(bent_by(1e4, 0.9).filter(|bent| bent.long == 1.0));
}

/// [`a_roof_moves_up_the_ridge`], bent by 1e4 bands, 100 m long.
#[test]
fn a_roof_over_the_bend_a_hundred_metres_long_moves_up_the_ridge() {
    a_roof_moves_up_the_ridge(bent_by(1e4, 0.9).filter(|bent| bent.long == 100.0));
}

/// A cube of 0.2 m that stands on its tip on the bend's ridge at the cap of
/// `bent`, and the prism under it: the two on one point key once they are united.
struct Stood {
    bent: Bent,
    prism: topo::AtRestBody<f64>,
    cube: topo::AtRestBody<f64>,
    /// The point where they touch, on the prism's floor.
    tip: Point3<f64>,
}

impl Stood {
    /// How far the cap moves up, and the cube with it.
    const RISE: f64 = 0.05;

    fn new(turned: bool) -> Self {
        let tol = Tol::witness();
        let bent = Bent {
            long: 1.0,
            bands: 1e3,
            out: 1.0,
            turned,
            off: 0.0,
            bore: 0.0,
        };
        let floor = bent.floor();
        let prism = bent.body();
        let &(along, high) = bent.ridge(&prism, 0.0).last().unwrap();
        let tip = Point3::new(0.5 + along, -bent.slope() / 2.0, high);
        // Three square directions, each as steep.
        let down = Vec3::new(1.0, 1.0, 1.0);
        let aim = |v: Vec3<f64>| {
            let (u, w) = UnitVec3::along(down).get().orthonormal_basis();
            let n = UnitVec3::along(down).get();
            floor.transform_vec(Vec3::new(v.dot(u), v.dot(w), v.dot(n)))
        };
        let stand = RigidMotion::from_aim_and_reference(
            floor.transform_point(tip),
            UnitVec3::along(aim(Vec3::unit_z())),
            aim(Vec3::unit_x()),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap();
        let square = corners(&[(0.0, 0.0), (0.2, 0.0), (0.2, 0.2), (0.0, 0.2)]);
        let cube = extruded(
            profile::SketchPlane::from_frame(stand),
            vec![bulge_loop(square)],
            0.2,
            tol,
        );
        let cube = finished("the cube", cube, tol);
        Self {
            bent,
            prism,
            cube,
            tip,
        }
    }

    /// The two united, in either order, with one point for both tips.
    fn united(&self, (a, b): (&topo::AtRestBody<f64>, &topo::AtRestBody<f64>)) -> topo::Body<f64> {
        let both = topo::union(a, b, Tol::witness()).unwrap();
        let both = topo::Body::clone(&both.body().unwrap().body);
        let mut points: Vec<_> = both.vertices().map(|(_, v)| v.point).collect();
        let all = points.len();
        points.sort_unstable();
        points.dedup();
        assert_eq!(all - points.len(), 1, "the two corners are on one point");
        both
    }

    /// The cap up by [`Stood::RISE`], the cube as far up and `slide` along the
    /// bent side, and the bend's two walls out by `walls`.
    fn moves(&self, both: &topo::Body<f64>, slide: f64, walls: f64) -> Vec<topo::ChartMove<f64>> {
        let floor = self.bent.floor();
        let (up, out) = (Vec3::unit_z(), -Vec3::unit_y());
        let (up, out) = (floor.transform_vec(up), floor.transform_vec(out));
        let way = floor.transform_vec(Vec3::new(slide, 0.0, Self::RISE));
        let high = floor.transform_point(self.tip);
        let moves: Vec<_> = (both.faces().map(|(f, _)| f))
            .map(|f| {
                let plane = topo::face_normal::face_plane(both, f).unwrap();
                let normal = plane.normal;
                let on_the_tip = (high - plane.origin).dot(normal).abs() < 1e-3;
                let by = if on_the_tip && normal.dot(up) > 0.9 {
                    Self::RISE
                } else if on_the_tip && normal.dot(out) > 0.9 {
                    walls
                } else if (normal.dot(up).abs() - 0.577).abs() < 0.01 {
                    normal.dot(way)
                } else {
                    0.0
                };
                outward(both, f, by)
            })
            .collect();
        let moving = moves.iter().filter(|m| m.distance != 0.0).count();
        assert_eq!(moving, if walls == 0.0 { 7 } else { 9 });
        moves
    }

    /// How far along the bent side from where the tips were the corners at the
    /// moved tips stand now, in order.
    fn tips(&self, body: &topo::Body<f64>) -> Vec<f64> {
        let floor = self.bent.floor();
        let back = floor.transform_point(self.tip);
        let [x, up] = [Vec3::unit_x(), Vec3::unit_z()].map(|v| floor.transform_vec(v));
        let mut at: Vec<f64> = (body.vertex_points())
            .map(|(_, p)| p - back)
            .filter(|w| (w.dot(up) - Self::RISE).abs() < 1e-3)
            .map(|w| w.dot(x))
            .filter(|along| along.abs() < 0.01)
            .collect();
        at.sort_by(f64::total_cmp);
        at
    }
}

/// `body` with `moves` made by the planar door or by the general one.
fn moved_by(
    planes: bool,
    body: &topo::Body<f64>,
    moves: &[topo::ChartMove<f64>],
) -> Result<topo::Body<f64>, topo::ReplaceFaceError<f64>> {
    let (tol, mut one) = (Tol::witness(), topo::Body::clone(body));
    let band = Band::linear(tol).unwrap();
    if planes {
        topo::offset_planes_together(&mut one, moves, band, tol)?;
    } else {
        let allowance = geom_core::WorkAllowance::ONE;
        topo::offset_surfaces_together(&mut one, moves, band, tol, allowance)?;
    }
    Ok(one)
}

/// **Where a cube stands on its tip on the bend's ridge, each solid's corner
/// goes its own way.** The cap moves up, and the cube as far up and a little
/// along the wall, which one point within ε of all six planes could follow. The
/// prism's corner stays at its ridge, by either offset door, with either solid
/// first, and whether the bend's walls stay or move. Red where the two corners
/// are solved on all their planes at once: the general door's with the walls
/// moved, since an edge that stays carries the corner by itself.
#[test]
fn a_cube_on_the_ridge_does_not_carry_the_prisms_corner() {
    let slide = 8e-4;
    for turned in [false, true] {
        let stood = Stood::new(turned);
        for pair in [(&stood.prism, &stood.cube), (&stood.cube, &stood.prism)] {
            let both = stood.united(pair);
            for (planes, walls) in [(true, 0.0), (false, 0.0), (true, 3e-3), (false, 3e-3)] {
                let what = format!("turned {turned}, planes {planes}, walls {walls}");
                let moves = stood.moves(&both, slide, walls);
                let one =
                    moved_by(planes, &both, &moves).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                topo::validate_geometric(&one, Tol::witness())
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let at = stood.tips(&one);
                assert_eq!(at.len(), 2, "{what}: {at:?}");
                assert!(
                    at[0].abs() < 1e-2 * slide && (at[1] - slide).abs() < 1e-2 * slide,
                    "{what}: the prism's corner and the cube's, {at:?}"
                );
            }
        }
    }
}

/// **A solid that meets itself at a corner does not part there, and is
/// refused**: the cube and the prism of the row above, joined by a bracket over
/// the cap. Where the cube moves along the wall the two corners go different
/// ways, which each door refuses; where it only rises with the cap they stay one
/// point, and the body builds. Red where the two are solved on all their planes at
/// once: the body builds with the prism's corner carried along its ridge's
/// walls.
#[test]
fn a_solid_that_meets_itself_at_a_corner_is_refused_where_it_would_part() {
    let tol = Tol::witness();
    for turned in [false, true] {
        let stood = Stood::new(turned);
        // Up through the cap behind the cube, and forward into it.
        let side = RigidMotion::from_aim_and_reference(
            stood
                .bent
                .floor()
                .transform_point(Point3::new(0.47, 0.0, 0.0)),
            UnitVec3::along(stood.bent.floor().transform_vec(Vec3::unit_x())),
            stood.bent.floor().transform_vec(Vec3::unit_y()),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap();
        let (cap, arm) = (stood.tip.z, stood.tip.z + 0.22);
        let outline = [
            (0.3, cap - 0.2),
            (0.4, cap - 0.2),
            (0.4, arm + 0.05),
            (0.01, arm + 0.05),
            (0.01, arm),
            (0.3, arm),
        ];
        let bracket = extruded(
            profile::SketchPlane::from_frame(side),
            vec![bulge_loop(corners(&outline))],
            0.08,
            tol,
        );
        let bracket = finished("the bracket", bracket, tol);
        let prism = topo::union(&stood.prism, &bracket, tol).unwrap();
        let prism = &prism.body().unwrap().body;
        for pair in [(prism, &stood.cube), (&stood.cube, prism)] {
            let one = stood.united(pair);
            assert_eq!(one.solids().count(), 1, "one solid");
            for planes in [true, false] {
                let what = format!("turned {turned}, planes {planes}");
                for (slide, walls) in [(8e-4, 0.0), (2e-5, 0.0), (8e-4, 3e-3), (2e-5, 3e-3)] {
                    let moves = stood.moves(&one, slide, walls);
                    let refused = moved_by(planes, &one, &moves).map(|b| stood.tips(&b));
                    let why = format!("{what}, slide {slide}, walls {walls}: {refused:?}");
                    match refused {
                        Err(topo::ReplaceFaceError::TogetherCorner { .. }) => {
                            assert!(planes, "{why}");
                        }
                        Err(topo::ReplaceFaceError::VertexDisagreement { gap, .. }) => {
                            assert!(!planes && gap > 0.5 * slide, "{why}");
                        }
                        _ => panic!("{why}"),
                    }
                }
                let risen = moved_by(planes, &one, &stood.moves(&one, 0.0, 0.0))
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                topo::validate_geometric(&risen, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let at = stood.tips(&risen);
                assert!(at.iter().all(|x| x.abs() < 1e-6), "{what}: {at:?}");
            }
        }
    }
}

/// **A tip of four planes does not follow one of them**: a square pyramid's
/// side moved alone leaves four planes that share no point, which is refused
/// as the corner's places standing apart, while its base, whose corners have
/// three planes each, moves along the edges that stay. Red where three of the
/// four place the tip and the last is not asked.
#[test]
fn a_tip_of_four_planes_refuses_one_that_moves() {
    use topo::test_support::meeting::{posed_pyramid, poses};
    let tol = Tol::witness();
    let base = [
        [-1.0, -1.0, 0.0],
        [1.0, -1.0, 0.0],
        [1.0, 1.0, 0.0],
        [-1.0, 1.0, 0.0],
    ];
    for pose in poses() {
        let pyramid = posed_pyramid(&base, [0.0, 0.0, 1.5], &pose, tol);
        let faces: Vec<_> = pyramid.faces().map(|(f, _)| f).collect();
        assert_eq!(faces.len(), 5);
        let mut built = 0;
        for face in faces {
            for d in [0.05, -0.05] {
                let mut one = topo::Body::clone(&pyramid);
                let moved = topo::replace_face_offset(
                    &mut one,
                    face,
                    d,
                    tol,
                    geom_core::WorkAllowance::ONE,
                );
                match moved {
                    Ok(_) => {
                        topo::validate_geometric(&one, tol)
                            .unwrap_or_else(|e| panic!("{}, {d}: {e:?}", pose.label));
                        built += 1;
                    }
                    Err(topo::ReplaceFaceError::VertexDisagreement { gap, .. }) => {
                        assert!(gap > 0.01, "{}, {d}: {gap:e}", pose.label);
                    }
                    Err(other) => panic!("{}, {d}: {other:?}", pose.label),
                }
            }
        }
        assert_eq!(built, 2, "{}: the base alone, both ways", pose.label);
    }
}

/// A prism whose top is scooped by a round bar across the bent side, so that
/// the bend's corner at the top is where two arcs meet.
#[derive(Clone, Copy, Debug)]
struct Scoop {
    bent: Bent,
    /// How far along the side the bar stands from the bend, which sets the
    /// angle that the arcs leave the ridge at.
    aside: f64,
}

impl Scoop {
    /// The bar's radius and its height over the floor, in the prism's length.
    const ROUND: f64 = 0.15;
    const HEIGHT: f64 = 0.55;

    fn body(self) -> topo::AtRestBody<f64> {
        let (tol, l) = (Tol::witness(), self.bent.long);
        let floor = self.bent.floor();
        let at = Point3::new((0.5 + self.aside) * l, -0.1 * l, Self::HEIGHT * l);
        let across = RigidMotion::from_aim_and_reference(
            floor.transform_point(at),
            UnitVec3::along(floor.transform_vec(Vec3::unit_y())),
            floor.transform_vec(Vec3::unit_x()),
            geom_core::test_support::StandIn::Reading,
            Band::linear(tol).unwrap(),
        )
        .unwrap();
        let ends = corners(&[(Self::ROUND * l, 0.0), (-Self::ROUND * l, 0.0)]).into_iter();
        let bar = extruded(
            profile::SketchPlane::from_frame(across),
            vec![bulge_loop(ends.map(|(p, _)| (p, 1.0)).collect())],
            0.8 * l,
            tol,
        );
        topo::subtract(&self.bent.body(), &finished("the bar", bar, tol), tol)
            .unwrap()
            .body()
            .unwrap()
            .body
            .clone()
    }

    /// The volume over `x` in `[from, to]` and `z` from `low` to `high`, less a
    /// bar of radius `round`, of what is `deep(x, z)` across.
    fn volume(
        self,
        (from, to): (f64, f64),
        (low, high): (f64, f64),
        round: f64,
        deep: impl Fn(f64, f64) -> f64,
    ) -> f64 {
        let l = self.bent.long;
        let (middle, top) = ((0.5 + self.aside) * l, Self::HEIGHT * l);
        let simpson = |a: f64, b: f64, f: &dyn Fn(f64) -> f64| {
            let (n, h) = (2000, (b - a) / 2000.0);
            (0..=n)
                .map(|k| {
                    let weight = match k {
                        0 | 2000 => 1.0,
                        k if k % 2 == 1 => 4.0,
                        _ => 2.0,
                    };
                    weight * f(a + h * f64::from(k))
                })
                .sum::<f64>()
                * h
                / 3.0
        };
        // `deep` is linear in `z`, and in `x` on either side of the bend.
        let column = |x: f64, a: f64, b: f64| (b - a) * deep(x, a.midpoint(b));
        let ridge = 0.5 * l;
        let slab = [(from, ridge), (ridge, to)]
            .map(|(a, b)| simpson(a, b, &|x| column(x, low, high)))
            .iter()
            .sum::<f64>();
        let turn = ((top - high) / round).acos();
        let bend = ((ridge - middle) / round).asin();
        let scoop = [(-turn, bend), (bend, turn)]
            .map(|(a, b)| {
                simpson(a, b, &|phi| {
                    let (sin, cos) = phi.sin_cos();
                    column(middle + round * sin, top - round * cos, high) * round * cos
                })
            })
            .iter()
            .sum::<f64>();
        slab - scoop
    }
}

/// **Where the bend's corner ends two arcs, the shell is right or refuses**: the
/// top is scooped across both walls, and the arcs leave the ridge at 90 and at
/// 21 degrees. The corner also stands off one wall by 0.45 ε, and so beside the
/// two planes' line by that over their sine. A shell that builds is at rest and
/// of the volume that the walls moved leave. The square prisms on their corners
/// build, but at the least ε.
fn shells_right_or_refuses(off: f64, aside: f64) {
    let tol = Tol::witness();
    // The walls of a wider bend meet the bar at a corner that the cut refuses.
    for bent in bent_by(40.0, off).filter(|bent| bent.long == 1.0) {
        let scoop = Scoop { bent, aside };
        let (l, slope, body) = (bent.long, bent.slope(), scoop.body());
        let right = |got: &topo::AtRestBody<f64>, want: f64, what: &str| {
            topo::validate_geometric(got, tol)
                .unwrap_or_else(|e| panic!("{scoop:?}, {what}: {e:?}"));
            let got = volume(got);
            let allowed = 4.0 * l * l * tol.eps() + 1e-12 * l.powi(3);
            assert!(
                (got - want).abs() < allowed,
                "{scoop:?}, {what}: {got} for {want}"
            );
        };
        let near = |x: f64| x.min(l - x);
        let whole = scoop.volume((0.0, l), (0.0, 0.5 * l), Scoop::ROUND * l, |x, _| {
            0.5 * l + slope * near(x)
        });
        right(&body, whole, "as cut");

        let t = 0.02 * l;
        let shelled = match topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE) {
            Ok(shelled) => shelled,
            Err(refused @ topo::ShellError::Face { .. }) => {
                let builds = off == 0.0 && !bent.turned && tol.eps() >= 1e-9;
                assert!(!builds, "{scoop:?}: {refused:?}");
                continue;
            }
            Err(other) => panic!("{scoop:?}: {other:?}"),
        };
        let cavity = scoop.volume(
            (t, l - t),
            (t, 0.5 * l - t),
            Scoop::ROUND * l + t,
            |x, _| 0.5 * l - t + slope * near(x) - t * slope.hypot(1.0),
        );
        right(&shelled.body, whole - cavity, "shelled");
    }
}

/// [`shells_right_or_refuses`], on its corners, the arcs at 90 degrees to the ridge.
#[test]
fn a_bent_prism_with_arcs_square_to_its_ridge_shells_right_or_refuses() {
    shells_right_or_refuses(0.0, 0.0);
}

/// [`shells_right_or_refuses`], on its corners, the arcs at 21 degrees to the ridge.
#[test]
fn a_bent_prism_with_arcs_at_its_ridge_shells_right_or_refuses() {
    shells_right_or_refuses(0.0, 0.14);
}

/// [`shells_right_or_refuses`], off its corners, the arcs at 90 degrees to the ridge.
#[test]
fn a_bent_prism_off_its_corners_with_arcs_square_to_its_ridge_shells_right_or_refuses() {
    shells_right_or_refuses(0.45, 0.0);
}

/// [`shells_right_or_refuses`], off its corners, the arcs at 21 degrees to the ridge.
#[test]
fn a_bent_prism_off_its_corners_with_arcs_at_its_ridge_shells_right_or_refuses() {
    shells_right_or_refuses(0.45, 0.14);
}
