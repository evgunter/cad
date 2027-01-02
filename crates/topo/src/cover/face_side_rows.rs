//! **Which region of its surface a face is, and the window read from it**
//! ([`crate::spline_trim::face_region`], [`bounded_chart_window`]): patches
//! drawn on random closed surfaces, with a hole or without, held against how
//! they were built.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{
    RowAllowance, WindowLoop, bounded_chart_window, by_area, face_window_steps, is_enclosed,
};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::spline_trim::{FaceRegion, face_region};
use geom::{Curve3, Frame, Surface};
use geom_brep::{EdgeCurveSpec, FaceSense};
use geom_core::{Band, Point3, Size, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

// Gated to the reading, the window that asks it, and the lift both read.
test_utils::gated_to![
    "crates/topo/src/cover.rs",
    "crates/topo/src/cover/stretches.rs",
    "crates/topo/src/spline_trim.rs",
    "crates/topo/src/spline_trim/side.rs",
    "crates/topo/src/spline_trim/side/revolved.rs",
    "crates/topo/src/pcurves.rs",
];

const TURN: f64 = core::f64::consts::TAU;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A surface swept by a circle of radius `minor` about `major` from the axis:
/// a ring torus, a sphere at `major` zero, and a spindle's sheet between.
#[derive(Clone, Copy, Debug)]
struct Round {
    frame: Frame<f64>,
    major: f64,
    minor: f64,
}

/// A chart rectangle, `u` then `v`.
type Rect = [(f64, f64); 2];

impl Round {
    fn drawn(rng: &mut Rng, kind: usize) -> Self {
        let mut unit = || loop {
            let v = Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            );
            if v.norm() > 0.2 {
                break v.normalize();
            }
        };
        let axis = unit();
        let u_ref = loop {
            let across = axis.cross(unit());
            if across.norm() > 0.2 {
                break across.normalize();
            }
        };
        let mut at = || rng.range(-3.0, 3.0);
        let origin = Point3::new(at(), at(), at());
        let minor = rng.log_uniform(0.05, 5.0);
        let major = match kind {
            0 => minor * rng.range(1.1, 6.0),
            1 => 0.0,
            _ => minor * rng.range(0.1, 0.9),
        };
        Self {
            frame: Frame::new(origin, axis, u_ref),
            major,
            minor,
        }
    }

    fn surface(&self) -> Surface<f64> {
        let (frame, tol) = (self.frame, Tol::witness());
        if self.major == 0.0 {
            let radius = geom::Radius::fixture(self.minor, tol);
            Surface::Sphere { frame, radius }
        } else if self.major > self.minor {
            let ring = geom::RingTorus::fixture(self.major, self.minor, tol);
            Surface::Torus { frame, ring }
        } else {
            let sheet = geom::SpindleSheet::fixture(self.major, self.minor, tol);
            Surface::Spindle { frame, sheet }
        }
    }

    /// The latitudes between which a rectangle may lie.
    fn latitudes(&self) -> (f64, f64) {
        if self.major > self.minor {
            (-4.0, 4.0)
        } else {
            (-1.3, 1.3)
        }
    }

    fn out(&self, u: f64) -> Vec3<f64> {
        self.frame.u_ref() * u.cos() + self.frame.v_ref() * u.sin()
    }

    fn at(&self, (u, v): (f64, f64)) -> Point3<f64> {
        let radius = self.major + self.minor * v.cos();
        self.frame.origin() + self.out(u) * radius + self.frame.axis() * (self.minor * v.sin())
    }

    /// The side from `a` to `b`, along a meridian or a parallel.
    fn side(&self, key: crate::SurfaceKey, a: (f64, f64), b: (f64, f64)) -> EdgeCurveSpec<f64> {
        let (centre, normal, radius, from, span) = if a.0 == b.0 {
            let out = self.out(a.0);
            let way = (b.1 - a.1).signum();
            let centre = self.frame.origin() + out * self.major;
            let from = out * a.1.cos() + self.frame.axis() * a.1.sin();
            let normal = out.cross(self.frame.axis()) * way;
            (centre, normal, self.minor, from, (b.1 - a.1).abs())
        } else {
            let way = (b.0 - a.0).signum();
            let centre = self.frame.origin() + self.frame.axis() * (self.minor * a.1.sin());
            let radius = self.major + self.minor * a.1.cos();
            let normal = self.frame.axis() * way;
            (centre, normal, radius, self.out(a.0), (b.0 - a.0).abs())
        };
        let circle = Curve3::circle(centre, normal, Size::fixture(radius), from);
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), 0.0, span)
            .unwrap()
            .at_rest_in_chart(key, false)
    }

    /// The surface in two faces or three: the patch over `of`, less `hole`
    /// where there is one, then the rest, and what fills the hole.
    fn cut(&self, of: Rect, hole: Option<Rect>) -> (Body<f64>, Vec<FaceKey>) {
        let tol = Tol::witness();
        let ccw = |[u, v]: Rect| [(u.0, v.0), (u.1, v.0), (u.1, v.1), (u.0, v.1)];
        let corners = ccw(of);
        let mut body = Body::<f64>::new();
        let seed = body.mvfs(self.at(corners[0]), FaceSense::ALONG).unwrap();
        let sense = FaceSense::ALONG;
        let surface = FaceSurface::New {
            surface: self.surface(),
            sense,
        };
        let key = body.set_face_surface(seed.face, surface).unwrap();
        // A closed run over `corners` from a lone vertex. The old face is on
        // the left of it and the new one on the right.
        let run = |body: &mut Body<f64>, r#loop, corners: [(f64, f64); 4]| {
            let mut site = MevSite::Lone { r#loop };
            let mut run = Vec::new();
            for pair in corners.windows(2) {
                let side = self.side(key, pair[0], pair[1]);
                let made = body.mev(site, self.at(pair[1]), side, tol).unwrap();
                let he = made.he_minus;
                site = MevSite::Fan { he1: he, he2: he };
                run.push(made);
            }
            let ends = MefSite::Chords {
                he1: run[2].he_minus,
                he2: run[0].he_plus,
            };
            let last = self.side(key, corners[3], corners[0]);
            let shared = FaceSurface::Shared { key, sense };
            let face = body.mef(ends, last, shared, tol).unwrap().face;
            (face, run[0].he_plus)
        };
        let (rest, start) = run(&mut body, seed.r#loop, corners);
        let mut faces = vec![seed.face, rest];
        if let Some(hole) = hole {
            let [a, b, c, d] = ccw(hole);
            // An edge to the hole's first corner, taken away again.
            let chord = EdgeCurveSpec::line_between(self.at(corners[0]), self.at(a));
            let fan = MevSite::Fan {
                he1: start,
                he2: start,
            };
            let bridge = body.mev(fan, self.at(a), chord, tol).unwrap();
            let lone = body.kemr(bridge.he_plus, bridge.he_minus).unwrap().ring;
            faces.push(run(&mut body, lone, [a, d, c, b]).0);
        }
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, faces)
    }
}

/// A rectangle inside `within`, off its edges by a twentieth of it at least.
fn inside(rng: &mut Rng, within: Rect) -> Rect {
    within.map(|(lo, hi)| {
        let a = rng.range(0.05, 0.6);
        let b = rng.range(a + 0.1, 0.95);
        (lo + a * (hi - lo), lo + b * (hi - lo))
    })
}

/// Whether `x` is in `range`, by whole turns where `turns`.
fn holds((lo, hi): (f64, f64), x: f64, turns: bool) -> bool {
    let x = if turns {
        x + ((lo - x) / TURN).ceil() * TURN
    } else {
        x
    };
    let hair = 1e-9;
    (lo - hair <= x && x <= hi + hair) || (turns && x - TURN >= lo - hair && x - TURN <= hi + hair)
}

/// Whether the window read of `face` holds every place of `of`, and, where
/// `snug`, is no wider than it by more than a hair in each channel read.
fn window_holds(body: &Body<f64>, face: FaceKey, of: Rect, snug: bool) -> Result<(), String> {
    let window = bounded_chart_window(body, face, RowAllowance::as_stored(), band())
        .ok_or("no window".to_owned())?;
    let spans = [
        window.u.map(|u| u.turn.window()),
        window.v.map(super::TurnWindow::window),
    ];
    for ((span, of), axis) in spans.iter().zip(of).zip(["u", "v"]) {
        let Some(span) = span else { continue };
        let (lo, hi) = (span.lo, span.hi);
        let ends = [of.0, of.0.midpoint(of.1), of.1];
        if !ends.iter().all(|&x| holds((lo, hi), x, true)) {
            return Err(format!("{axis}: {of:?} is not in {:?}", (lo, hi)));
        }
        if snug && hi - lo > of.1 - of.0 + 1e-6 {
            return Err(format!("{axis}: {:?} is wider than {of:?}", (lo, hi)));
        }
    }
    Ok(())
}

/// **A patch is what its loops enclose and what it leaves of the surface is
/// not, and the patch's window holds it and ends where it does**: a
/// rectangle of a random ring torus, sphere or spindle's sheet, every other one
/// with a hole, as built and reverted, each loop in the slot of the outer one
/// in turn (a counterexample search: the seed varies and is logged, the count
/// rides `CAD_FUZZ_EFFORT`).
///
/// *Breaks if* a face's side is read off the loop in its `outer` slot, which
/// may be the hole's: its window is then the hole's span; if the side is not
/// asked for, when the rest of the surface gets the patch's window; or if the
/// torus's chart is taken for open in `v`.
#[test]
fn a_patch_is_enclosed_and_the_rest_of_its_surface_is_not() {
    let mut rng = fuzz::start("cover::face_side_rows");
    for case in 0..fuzz::scaled(48) {
        let on = Round::drawn(&mut rng, case % 3);
        let (v0, v1) = on.latitudes();
        let u0 = rng.range(-7.0, 7.0);
        let of = inside(&mut rng, [(u0, u0 + TURN), (v0, v1.min(v0 + 6.0))]);
        let hole = (case / 3 % 2 == 1).then(|| inside(&mut rng, of));
        let (body, faces) = on.cut(of, hole);
        let what = |more: String| format!("{on:?} {of:?} {hole:?}: {more}, {}", fuzz::replay());
        for reverted in [false, true] {
            let mut body = if reverted {
                body.revert().unwrap()
            } else {
                body.clone()
            };
            for slot in 0..=usize::from(hole.is_some()) {
                let said: Vec<_> = (faces.iter())
                    .map(|&face| face_region(&body, face, band()))
                    .collect();
                let mut want = vec![Ok(FaceRegion::Enclosed), Ok(FaceRegion::Rest)];
                want.extend(hole.map(|_| Ok(FaceRegion::Enclosed)));
                let more = format!("reverted {reverted}, slot {slot}");
                assert_eq!(said, want, "{}", what(more.clone()));
                let held = window_holds(&body, faces[0], of, true);
                assert_eq!(held, Ok(()), "{}", what(more.clone()));
                if let (Some(hole), Some(&fill)) = (hole, faces.get(2)) {
                    let held = window_holds(&body, fill, hole, true);
                    assert_eq!(held, Ok(()), "{}", what(more.clone()));
                }
                let rest = bounded_chart_window(&body, faces[1], RowAllowance::as_stored(), band());
                assert!(rest.is_none(), "{}", what(format!("{more}: the rest")));
                // The next loop in the slot of the outer one.
                let record = body.get_face_mut(faces[0]).unwrap();
                if let Some(ring) = record.rings.pop() {
                    let outer = core::mem::replace(&mut record.outer, ring);
                    record.rings.push(outer);
                }
            }
        }
    }
}

/// **The loops' area, where it says a face's region, says what the point
/// does, and says none of a strip narrower than the tolerance**: patches of a
/// random torus or sphere from a quarter of the tolerance across up to a tenth of
/// the surface, in either direction, and their rest (a counterexample search: the
/// seed varies and is logged, the count rides `CAD_FUZZ_EFFORT`).
///
/// *Breaks if* the area's bare sign is taken, which a strip thinner than the
/// tolerance has and no point clear of its edges does, or if the area says
/// nothing and every face costs the search for a point.
#[test]
fn the_area_says_what_the_point_does_or_nothing() {
    let mut rng = fuzz::start("cover::face_side_rows area");
    let eps = Tol::witness().get().eps;
    for case in 0..fuzz::scaled(48) {
        let on = Round::drawn(&mut rng, case % 2);
        // Across in space, so that no corner is within the tolerance of
        // another along the strip.
        let (thin, long) = (rng.log_uniform(0.25 * eps, 0.1 * on.minor), 0.9);
        let (u0, v0) = (rng.range(-3.0, 3.0), rng.range(-0.6, -0.4));
        let round = on.major + on.minor * v0.cos();
        let of = if case / 2 % 2 == 0 {
            [(u0, u0 + long), (v0, v0 + thin / on.minor)]
        } else {
            [(u0, u0 + thin / round), (v0, v0 + long)]
        };
        let what = format!("{on:?} {of:?}, {thin:e} across, {}", fuzz::replay());
        let (body, faces) = on.cut(of, None);
        let enclosed = [FaceRegion::Enclosed, FaceRegion::Rest];
        for (&face, want) in faces.iter().zip(enclosed) {
            let area = by_area(&body, face, band());
            if thin < 2.0 * eps {
                assert_eq!(area, None, "{what}");
            }
            // Wide enough that the area alone must do.
            if thin > 1e5 * eps {
                assert_eq!(area, Some(want), "{what}");
            }
            if let Some(area) = area {
                assert_eq!(area, want, "{what}");
                assert_eq!(face_region(&body, face, band()), Ok(want), "{what}");
            }
        }
    }
}

/// **A loop whose winding is not read does not close**, on a cylinder, where
/// nothing but the windings is asked, as on a torus: with any one of a face's
/// told `None` the face is not taken for what they enclose.
///
/// *Breaks if* an unread winding is taken for zero.
#[test]
fn a_winding_that_is_not_read_is_not_zero() {
    let tol = Tol::witness();
    let mut wall = Body::<f64>::new();
    let frame = crate::test_support_fixtures::CylFrame::canonical(0.7);
    let face = crate::test_support_fixtures::cyl_wall_sheet(
        &mut wall,
        frame,
        (0.3, 1.9),
        (-0.3, 0.8),
        tol,
    );
    let on = Round {
        frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        major: 2.0,
        minor: 0.5,
    };
    let hole = Some([(0.8, 1.2), (-0.2, 0.3)]);
    let (ring, faces) = on.cut([(0.3, 1.9), (-0.7, 0.8)], hole);
    for (body, face) in [(wall, face), (ring, faces[0])] {
        let loops = face_window_steps(&body, face);
        assert!(is_enclosed(&body, face, &loops, band()), "as read");
        for unread in 0..loops.len() {
            let mut loops: Vec<WindowLoop<f64>> = loops.clone();
            loops[unread].turns = None;
            assert!(!is_enclosed(&body, face, &loops, band()), "loop {unread}");
        }
    }
}
