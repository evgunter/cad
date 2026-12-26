//! **The two attempts at whether two faces share interior, against each other
//! on a curved carrier** ([`super::face_interiors_meet`]): pairs of patches of
//! one cylinder and of one sphere, a feature of the one stood about the band's
//! edges of a feature of the other. The flat ones are
//! `ladder_question_rows::a_place_found_is_never_a_meeting_the_pieces_deny`'s.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_brep::{CurveSelector, EdgeCurveSpec, EdgeDescriptionSpec, FaceSense, SurfacePair};
use geom_core::test_support::members::{self, Draw};
use geom_core::{Point3, Tol, Vec3};

use super::*;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_tilted, set_sheet_sense};

fn band() -> Band {
    members::band(Tol::witness())
}

/// What the two attempts said of a drawn pair, asked in both orders.
#[derive(Default)]
struct Said {
    counts: BTreeMap<(bool, Option<bool>), usize>,
    apart: Vec<String>,
}

impl Said {
    fn read(&mut self, body: &Body<f64>, [a, b]: [FaceKey; 2], what: impl Fn() -> String) {
        let geo = snapshot(body);
        for (x, y) in [(a, b), (b, a)] {
            let place = shared_interior_witness(body, &geo, x, y, Facing::Same, band()).is_ok();
            let pieces = arc_interiors_meet(body, &geo, x, y, Facing::Same, band()).ok();
            *self.counts.entry((place, pieces)).or_default() += 1;
            if place && pieces == Some(false) {
                self.apart.push(what());
            }
        }
    }

    /// No pair has a place found that the pieces deny, and each road was taken
    /// `floor` times at least.
    fn hold(&self, carrier: &str, floor: usize) {
        eprintln!(
            "{carrier}: a place found, the pieces' answer: {:?}",
            self.counts
        );
        assert_eq!(self.apart, Vec::<String>::new());
        for road in [(true, Some(true)), (false, Some(false))] {
            let of = self.counts.get(&road).copied().unwrap_or(0);
            assert!(of >= floor, "{carrier}, {road:?}: {of}");
        }
    }
}

/// The fixture's face holds `inner`: one that bounds the rest of its carrier
/// would meet another nearly always.
fn holds_inside(body: &Body<f64>, face: FaceKey, inner: Point3<f64>) {
    let mut read = PairFindings::stand_in();
    let at = placed(body, face, inner, band(), &mut read);
    assert!(matches!(at, Some(Some(FaceContainment::In))), "{at:?}");
}

/// A signed distance about the band's edges, or clear of it.
fn near(draw: &mut Draw) -> f64 {
    let by = [0.0, 0.0, 0.3, 0.97, 1.03, 3.0, 9.95, 10.05, 30.0, 1e3];
    let by = draw.pick(&by.map(|n| n * Tol::witness().eps()));
    draw.pick(&[-1.0, 1.0]) * draw.pick(&[by, by, by, by, by, by, 1e-3, 0.1])
}

/// **Two patches of one cylinder**: each between two rulings and two rims, the
/// lower rim a circle or an ellipse.
#[test]
fn a_place_found_on_a_cylinder_is_never_a_meeting_the_pieces_deny() {
    let tol = Tol::witness();
    let mut draw = Draw(0x1126_9001);
    let mut said = Said::default();
    for _ in 0..800 {
        let one = ([0.0, 1.0], [0.0, 1.0], draw.pick(&[0.0, 0.2]));
        // One or both ends of each range stand by an end of the first's.
        let mut range = || {
            let ends = [
                [1.0, 1.7],
                [1.0, 1.4],
                [-0.6, 0.0],
                [0.0, 1.0],
                [0.3, 1.0],
                [0.0, 0.4],
                [0.3, 0.6],
                [-0.4, 1.5],
            ];
            draw.pick(&ends).map(|at| at + near(&mut draw))
        };
        let (us, vs) = (range(), range());
        let other = (us, vs, draw.pick(&[0.0, 0.0, 0.2, 0.2 + 1e-6, -0.3]));
        let mut body = Body::<f64>::new();
        let mut key = CylKey::Bare;
        let keys = [one, other].map(|([u0, u1], [v0, v1], tilt)| {
            let frame = CylFrame::canonical(1.0);
            let (face, cyl) =
                cyl_wall_sheet_tilted(&mut body, frame, key, (u0, u1), (v0, v1), tilt, tol);
            key = CylKey::Shared(cyl);
            set_sheet_sense(&mut body, face, FaceSense::AGAINST, tol);
            face
        });
        let inner = CylFrame::canonical(1.0).at(0.5, 0.5);
        holds_inside(&body, keys[0], inner);
        said.read(&body, keys, || format!("{one:?} {other:?}"));
    }
    said.hold("cylinder", 100);
}

/// The part of the unit sphere past a plane, `n · x ≥ z`.
#[derive(Clone, Copy, Debug)]
struct Cap {
    n: Vec3<f64>,
    z: f64,
}

impl Cap {
    fn radius(&self) -> f64 {
        (1.0 - self.z * self.z).sqrt()
    }

    /// The directions that its circle's angle is read off, ascending with the
    /// cap on the left.
    fn axes(&self) -> [Vec3<f64>; 2] {
        let off = if self.n.x.abs() < 0.6 {
            Vec3::unit_x()
        } else {
            Vec3::unit_y()
        };
        let u = self.n.cross(off).normalize();
        [u, self.n.cross(u)]
    }

    fn at(&self, angle: f64) -> Point3<f64> {
        let [u, v] = self.axes();
        let (s, c) = angle.sin_cos();
        Point3::origin() + self.n * self.z + (u * c + v * s) * self.radius()
    }

    /// The angles between which its circle runs inside `other`.
    fn inside(&self, other: &Self) -> Option<(f64, f64)> {
        let [u, v] = self.axes().map(|w| w.dot(other.n) * self.radius());
        let (still, swing) = (self.z * self.n.dot(other.n) - other.z, u.hypot(v));
        let cos = -still / swing;
        (cos.abs() < 0.999).then(|| {
            let (mid, half) = (v.atan2(u), cos.acos());
            (mid - half, mid + half)
        })
    }

    fn turned(&self, by: &impl Fn(Vec3<f64>) -> Vec3<f64>) -> Self {
        Self {
            n: by(self.n),
            z: self.z,
        }
    }
}

/// One cap, or where two meet.
type Patch = (Cap, Option<Cap>);

/// The two arcs round `patch`, each with its circle.
fn arcs((one, two): &Patch) -> Option<[(Cap, (f64, f64)); 2]> {
    use core::f64::consts::{PI, TAU};
    Some(match two {
        None => [(*one, (0.0, PI)), (*one, (PI, TAU))],
        Some(two) => [(*one, one.inside(two)?), (*two, two.inside(one)?)],
    })
}

/// `patch` as a face of `body`, on the unit sphere that `sphere` holds once one
/// is there. The face cut from it is the rest of the sphere.
fn add_patch(
    body: &mut Body<f64>,
    sphere: &mut Option<crate::geometry::SurfaceKey>,
    patch: &Patch,
) -> Option<FaceKey> {
    let tol = Tol::witness();
    let [first, second] = arcs(patch)?;
    let seed = body.mvfs(first.0.at(first.1.0), FaceSense::ALONG).unwrap();
    let sense = FaceSense::ALONG;
    let unit = sphere.map_or_else(
        || FaceSurface::New {
            surface: geom::Surface::Sphere {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, tol),
            },
            sense,
        },
        |key| FaceSurface::Shared { key, sense },
    );
    let sphere = *sphere.insert(body.set_face_surface(seed.face, unit).unwrap());
    let spec = |body: &mut Body<f64>, (cap, (from, to)): (Cap, (f64, f64))| {
        let [u, _] = cap.axes();
        let centre = Point3::origin() + cap.n * cap.z;
        let plane = body.add_surface(geom::Surface::Plane {
            frame: geom::Frame::new(centre, cap.n, u),
        });
        let circle = geom::Curve3::circle(centre, cap.n, geom_core::Size::fixture(cap.radius()), u);
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(sphere, plane),
                selector: CurveSelector::Witness(cap.at(f64::midpoint(from, to))),
            },
            carrier: geom_brep::StatedCurve::new(circle),
            param_start: from,
            param_end: to,
        }
    };
    let there = spec(body, first);
    let lone = MevSite::Lone {
        r#loop: seed.r#loop,
    };
    let strut = body.mev(lone, first.0.at(first.1.1), there, tol).unwrap();
    let back = spec(body, second);
    let chords = MefSite::Chords {
        he1: strut.he_minus,
        he2: strut.he_plus,
    };
    body.lifting_rechart_refusals_for_tests(|body| {
        let along = FaceSurface::Shared { key: sphere, sense };
        body.mef(chords, back, along, tol)
    })
    .unwrap();
    Some(seed.face)
}

/// A point inside `patch`, midway between its arcs.
fn middle(patch: &Patch) -> Option<Point3<f64>> {
    let [p, q] =
        arcs(patch)?.map(|(cap, (from, to))| cap.at(f64::midpoint(from, to)) - Point3::origin());
    let between = if patch.1.is_none() { patch.0.n } else { p + q };
    Some(Point3::origin() + between.normalize())
}

/// A place on `patch`'s edge, and the way out of it there: an arc's middle, or
/// an end of it.
fn feature(draw: &mut Draw, patch: &Patch) -> Option<[Vec3<f64>; 2]> {
    let (cap, (from, to)) = draw.pick(&arcs(patch)?);
    let q = cap.at(draw.pick(&[f64::midpoint(from, to), from])) - Point3::origin();
    Some([q, (q * cap.z - cap.n).normalize()])
}

/// **Two patches of one sphere**: caps, and lunes that two caps meet in. They
/// touch, cross at any turn, hold one another or share an arc of a circle.
#[test]
fn a_place_found_on_a_sphere_is_never_a_meeting_the_pieces_deny() {
    use core::f64::consts::PI;
    let mut draw = Draw(0x1126_9002);
    let mut said = Said::default();
    let patch = |draw: &mut Draw| -> Patch {
        let one = Cap {
            n: Vec3::unit_z(),
            z: draw.pick(&[-0.4, 0.3, 0.8, 0.95]),
        };
        let lean: f64 = draw.pick(&[0.5, 1.2, 1.9]);
        let two = Cap {
            n: Vec3::new(lean.sin(), 0.0, lean.cos()),
            z: draw.pick(&[0.0, 0.5, 0.8]),
        };
        (one, draw.pick(&[None, Some(two), Some(two)]))
    };
    for _ in 0..500 {
        let one = patch(&mut draw);
        let same = draw.pick(&[true, false, false]);
        let other = if same { one } else { patch(&mut draw) };
        let (Some([qa, ta]), Some([qb, tb])) =
            (feature(&mut draw, &one), feature(&mut draw, &other))
        else {
            continue;
        };
        // The other's place is brought to the first's, turned about it, and then
        // moved along the sphere, out of the first or into it.
        let turn = draw.pick(&[PI, PI, 0.0, 0.5 * PI, PI + 1e-6, 0.4]);
        let (s, c) = turn.sin_cos();
        let out = ta * c + qa.cross(ta) * s;
        let (from, to) = ([qb, tb, qb.cross(tb)], [qa, out, qa.cross(out)]);
        let (ds, dc) = near(&mut draw).sin_cos();
        let by = |v: Vec3<f64>| {
            let w = to[0] * v.dot(from[0]) + to[1] * v.dot(from[1]) + to[2] * v.dot(from[2]);
            let (up, on) = (w.dot(qa), w.dot(ta));
            w + qa * (up * (dc - 1.0) - on * ds) + ta * (on * (dc - 1.0) + up * ds)
        };
        let other = (other.0.turned(&by), other.1.map(|cap| cap.turned(&by)));
        let mut body = Body::<f64>::new();
        let mut sphere = None;
        let keys = [one, other].map(|patch| add_patch(&mut body, &mut sphere, &patch));
        let [Some(a), Some(b)] = keys else {
            continue;
        };
        holds_inside(&body, a, middle(&one).unwrap());
        said.read(&body, [a, b], || format!("{one:?} {other:?}"));
    }
    said.hold("sphere", 60);
}
