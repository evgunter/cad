//! **A turned body whose outline runs smoothly from one piece to the next
//! shells**, whichever way the rounding of its joints falls: an arc into a
//! line, level, upright or slanted, and an arc into an arc, bending with it
//! or against it.
//!
//! At such a joint the two moved surfaces are tangent, and a corner solve
//! that asks how steeply they cross reads the root of a rounding, some 1e-8
//! at a metre, which falls on either side of the band by chance. So each
//! row walks many outlines, and one that shells by luck does not carry it.
//!
//! Every body's volume is checked against Pappus on the outline moved in by
//! the wall, which reads nothing of the kernel's.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Point2, Tol, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis};
use topo::{AtRestBody, FaceKey, ReplaceFaceError, ShellError};

const WALL: f64 = 0.05;

type P = [f64; 2];

/// `p` moved `s` along the heading `h`.
fn ahead(p: P, s: f64, h: f64) -> P {
    [p[0] + s * h.cos(), p[1] + s * h.sin()]
}

/// One piece of an outline in the half-plane of distance from the axis and
/// height, run with the solid on its left.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Line(P, P),
    /// The arc about `c` from the angle `from`, `turn` to the left.
    Arc {
        c: P,
        r: f64,
        from: f64,
        turn: f64,
    },
}

impl Piece {
    fn start(self) -> P {
        self.at(0.0)
    }

    fn end(self) -> P {
        self.at(1.0)
    }

    fn at(self, s: f64) -> P {
        match self {
            Self::Line(a, b) => [a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])],
            Self::Arc { c, r, from, turn } => ahead(c, r, from + s * turn),
        }
    }

    /// The climb per unit of `s`.
    fn climb(self, s: f64) -> f64 {
        match self {
            Self::Line(a, b) => b[1] - a[1],
            Self::Arc { r, from, turn, .. } => r * turn * (from + s * turn).cos(),
        }
    }

    /// This piece moved `t` to its left.
    fn moved(self, t: f64) -> Self {
        match self {
            Self::Line(a, b) => {
                let h = (b[1] - a[1]).atan2(b[0] - a[0]) + FRAC_PI_2;
                Self::Line(ahead(a, t, h), ahead(b, t, h))
            }
            Self::Arc { c, r, from, turn } => Self::Arc {
                c,
                r: r - turn.signum() * t,
                from,
                turn,
            },
        }
    }
}

/// An outline from the axis out along the floor, up, and back to the axis
/// along a level top. Each corner is sharp between two lines and smooth
/// anywhere else.
#[derive(Clone, Debug)]
struct Outline {
    pieces: Vec<Piece>,
    /// The heading at the pen.
    heading: f64,
    /// How far each joint of an arc is off smooth.
    off: f64,
}

impl Outline {
    fn floor(radius: f64) -> Self {
        Self {
            pieces: vec![Piece::Line([0.0, 0.0], [radius, 0.0])],
            heading: 0.0,
            off: 0.0,
        }
    }

    fn off(mut self, off: f64) -> Self {
        self.off = off;
        self
    }

    fn pen(&self) -> P {
        self.pieces[self.pieces.len() - 1].end()
    }

    /// The joint before a piece that an arc makes smooth.
    fn joint(&mut self) {
        self.heading += self.off;
    }

    fn arc(mut self, r: f64, turn: f64) -> Self {
        self.joint();
        let side = FRAC_PI_2 * turn.signum();
        self.pieces.push(Piece::Arc {
            c: ahead(self.pen(), r, self.heading + side),
            r,
            from: self.heading - side,
            turn,
        });
        self.heading += turn;
        self
    }

    fn line(mut self, length: f64) -> Self {
        if matches!(self.pieces[self.pieces.len() - 1], Piece::Arc { .. }) {
            self.joint();
        }
        let a = self.pen();
        self.pieces
            .push(Piece::Line(a, ahead(a, length, self.heading)));
        self
    }

    fn corner(mut self, heading: f64) -> Self {
        self.heading = heading;
        self
    }

    /// Closes with a level top.
    fn top(mut self) -> Self {
        let a = self.pen();
        self.pieces.push(Piece::Line(a, [0.0, a[1]]));
        self
    }

    /// The outline moved in by the wall, but for the piece `still`: each
    /// sharp corner at its lines' new crossing.
    fn moved(&self, still: Option<usize>) -> Self {
        let mut pieces: Vec<Piece> = (self.pieces.iter().enumerate())
            .map(|(i, piece)| piece.moved(if Some(i) == still { 0.0 } else { WALL }))
            .collect();
        for i in 1..pieces.len() {
            if let (Piece::Line(a, b), Piece::Line(c, d)) = (pieces[i - 1], pieces[i]) {
                let cross = |u: P, v: P| u[0] * v[1] - u[1] * v[0];
                let from = |p: P, q: P| [q[0] - p[0], q[1] - p[1]];
                let s = cross(from(a, c), from(c, d)) / cross(from(a, b), from(c, d));
                let x = Piece::Line(a, b).at(s);
                pieces[i - 1] = Piece::Line(a, x);
                pieces[i] = Piece::Line(x, d);
            }
        }
        Self {
            pieces,
            ..self.clone()
        }
    }

    /// `∮ f(ρ) dh`, by Simpson's rule on each piece: the volume turned,
    /// where `f(ρ)` is the area of the part of the disc of radius `ρ` that
    /// the body holds. A joint that the move opened is closed by its chord.
    fn volume(&self, f: impl Fn(f64) -> f64) -> f64 {
        const STEPS: u32 = 1000;
        let chords =
            (self.pieces.windows(2)).map(|pair| Piece::Line(pair[0].end(), pair[1].start()));
        (self.pieces.iter().copied().chain(chords))
            .map(|piece| {
                let term = |i: u32| {
                    let s = f64::from(i) / f64::from(STEPS);
                    let weight = match i {
                        0 | STEPS => 1.0,
                        _ if i % 2 == 1 => 4.0,
                        _ => 2.0,
                    };
                    weight * f(piece.at(s)[0]) * piece.climb(s)
                };
                (0..=STEPS).map(term).sum::<f64>() / f64::from(3 * STEPS)
            })
            .sum()
    }

    /// The solid, turned right round or through `turn`.
    fn turned(&self, turn: Option<f64>, tol: Tol) -> AtRestBody<f64> {
        let chain = (self.pieces.iter())
            .map(|piece| {
                let [x, y] = piece.start();
                let bulge = match piece {
                    Piece::Line(..) => 0.0,
                    Piece::Arc { turn, .. } => (turn / 4.0).tan(),
                };
                (Point2::new(x, y), bulge)
            })
            .chain([(Point2::new(0.0, self.pen()[1]), 0.0)])
            .collect();
        let profile = Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
            .validate(tol)
            .unwrap_or_else(|e| panic!("{self:?}: {e:?}"));
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let sweep = turn.map_or(Revolution::Full, Revolution::Partial);
        let body = sweep::revolve(&profile, axis, sweep, tol)
            .unwrap_or_else(|e| panic!("{self:?}: {e:?}"))
            .body;
        finished("the turned body", body.into_body(), tol)
    }
}

/// The body's flat face at the height `y`.
fn flat_at(body: &AtRestBody<f64>, y: f64) -> FaceKey {
    (body.faces())
        .find(|&(face, _)| {
            matches!(body.face_surface(face), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().y.abs() > 0.5 && (frame.origin().y - y).abs() < 1e-9)
        })
        .expect("a flat face")
        .0
}

/// The volume and its half-width.
fn volume_of(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body has a volume")
        .enclosure;
    (read.volume, read.volume_pad)
}

/// `outline`, turned and shelled, sealed and opened at the floor and at the
/// top where each meets its neighbour in a sharp corner, has the volume of
/// Pappus to `within`.
fn shells(outline: &Outline, turn: Option<f64>, within: f64) {
    let tol = Tol::witness();
    let body = outline.turned(turn, tol);
    let angle = turn.unwrap_or(TAU);
    // What is left of the disc between two planes each `t` in from the
    // wedge's sides, which meet at the distance `low`.
    let left = |t: f64| {
        let area = move |rho: f64| {
            let lost = rho * rho * (t / rho).asin() + t * (rho * rho - t * t).sqrt();
            angle * rho * rho / 2.0 - if t > 0.0 { lost } else { 0.0 }
        };
        let low = if t > 0.0 {
            t / (angle / 2.0).sin()
        } else {
            0.0
        };
        move |rho: f64| {
            if rho > low {
                area(rho) - area(low.max(t))
            } else {
                0.0
            }
        }
    };
    let sides = if turn.is_some() { WALL } else { 0.0 };
    let last = outline.pieces.len() - 1;
    let sharp = |end: usize, beside: usize| {
        matches!(outline.pieces[beside], Piece::Line(..)).then_some(Some(end))
    };
    let ends = [Some(None), sharp(0, 1), sharp(last, last - 1)];
    for still in ends.into_iter().flatten() {
        let open: Vec<_> = (still.iter())
            .map(|&i| flat_at(&body, outline.pieces[i].start()[1]))
            .collect();
        let shelled = topo::shell_open(&body, WALL, &open, tol, WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{outline:?}, {still:?} opened: {e:?}"));
        let (got, pad) = volume_of(&shelled.body, tol);
        let want = outline.volume(left(0.0)) - outline.moved(still).volume(left(sides));
        assert!(
            (got - want).abs() <= pad + within,
            "{outline:?}, {still:?} opened: {got} against {want}"
        );
    }
}

/// Outlines with an arc running smoothly into a line at both its ends, one
/// of them a side at `lean` degrees.
fn against_a_side(off: f64, lean: f64) -> Vec<Outline> {
    let lean = lean.to_radians();
    let mut all = Vec::new();
    for r in [0.17, 0.31, 0.775] {
        // A convex rim from the level floor into the side, and a convex
        // shoulder from the side into the level top.
        let side = Outline::floor(1.4).off(off).arc(r, lean).line(0.4);
        all.push(side.clone().top());
        all.push(side.arc(r, PI - lean).top());
        // A concave fillet from a level shelf into the side.
        let shelf = Outline::floor(2.0).off(off).corner(FRAC_PI_2).line(0.3);
        let shelf = shelf.corner(PI).line(0.3);
        all.push(shelf.arc(r, lean - PI).line(0.4).top());
    }
    all
}

/// [`against_a_side`], the side leaning out, upright and leaning in.
fn arc_into_line(off: f64) -> Vec<Outline> {
    [70.0, 90.0, 103.0]
        .map(|lean| against_a_side(off, lean))
        .concat()
}

/// Outlines with an arc running smoothly into an arc: a side that bends on
/// at another radius, and one that bends back.
fn arc_into_arc(off: f64) -> Vec<Outline> {
    let mut all = Vec::new();
    for first in [35.0_f64, 60.0] {
        for (r, s) in [(0.17, 0.4), (0.45, 0.23), (0.31, 0.8)] {
            let foot = Outline::floor(1.4).off(off).arc(r, first.to_radians());
            let rest = FRAC_PI_2 - first.to_radians();
            all.push(foot.arc(s, rest).line(0.3).top());
            // Out past the upright, and back to it.
            let over = Outline::floor(1.4).off(off).arc(r, FRAC_PI_2 + rest / 2.0);
            all.push(over.arc(s, -rest / 2.0).line(0.3).top());
        }
    }
    all
}

#[test]
fn an_arc_that_runs_into_a_line_shells() {
    for outline in arc_into_line(0.0) {
        shells(&outline, None, 1e-11);
    }
}

#[test]
fn an_arc_that_runs_into_an_arc_shells() {
    for outline in arc_into_arc(0.0) {
        shells(&outline, None, 1e-11);
    }
}

/// A rim whose radius the wall all but uses up leaves the cavity a rim of
/// the remainder.
#[test]
fn a_smooth_rim_that_the_wall_all_but_uses_up_shells() {
    for rest in [1e-1, 1e-2, 1e-3] {
        let r = WALL * (1.0 + rest);
        for lean in [70.0_f64, 90.0] {
            let rim = Outline::floor(1.4).arc(r, lean.to_radians());
            shells(&rim.line(0.4).top(), None, 1e-11);
        }
    }
}

/// A wedge's sides move too, and its corners at a smooth joint stand where
/// the moved joint meets them.
#[test]
fn a_wedge_of_a_smooth_outline_shells() {
    let some = |all: Vec<Outline>| all.into_iter().step_by(4);
    for outline in some(arc_into_line(0.0)).chain(some(arc_into_arc(0.0))) {
        shells(&outline, Some(2.0), 1e-11);
    }
}

/// **On both sides of the band.** A joint off smooth by less than `ε` is
/// smooth, and its body is right to `ε` over its surface. One 300 `ε` off
/// is a crease, and its cavity's corner is the crossing beside the tangent
/// point, which the gap between a line and a circle no longer tells from a
/// touch. A crease leaves an upright side leaning by its angle, a cone whose
/// apex stands too far off for the revolve to build
/// (`work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`),
/// so the creases are on sides that lean.
#[test]
fn a_joint_nearly_smooth_shells_on_both_sides_of_the_band() {
    let eps = Tol::witness().eps();
    let within = 1e-11 + 30.0 * eps;
    let smooth = [arc_into_line(0.3 * eps), arc_into_arc(0.3 * eps)].concat();
    for outline in smooth.iter().step_by(2) {
        shells(outline, None, within);
    }
    for lean in [70.0, 103.0] {
        for outline in against_a_side(300.0 * eps, lean) {
            shells(&outline, None, within);
        }
    }
}

/// Two arcs that meet at an angle have no solve
/// (`work/shell/axial-corner-solves-no-circle-circle-pair.md`), and the
/// joint is not taken for a smooth one.
#[test]
fn two_arcs_that_meet_at_an_angle_refuse() {
    let tol = Tol::witness();
    for outline in arc_into_arc(0.2) {
        let body = outline.turned(None, tol);
        let refused = topo::shell_open(&body, WALL, &[], tol, WorkAllowance::ONE).map(|_| ());
        assert!(
            matches!(&refused, Err(ShellError::Face { error, .. })
                if matches!(&**error, ReplaceFaceError::TogetherAxialCorner { .. })),
            "{outline:?}: {refused:?}"
        );
    }
}
