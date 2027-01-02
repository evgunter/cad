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
