//! **A turned body whose outline is of lines and arcs shells**, whether its
//! pieces run smoothly into each other, whichever way the rounding of the
//! joint falls, or meet at an angle: an arc into a line, level, upright or
//! slanted, and an arc into an arc, bending with it or against it. So
//! does a prism with such a joint.
//!
//! At such a joint the two moved surfaces are tangent, and a corner solve
//! that asks how steeply they cross reads the root of a rounding, some 1e-8
//! at a metre, which falls on either side of the band by chance. So each
//! row walks many outlines, and one that shells by luck does not carry it.
//!
//! Two pieces that meet at an angle cross again elsewhere, near by where the
//! angle is small, and the cavity's corner is the one crossing and not the
//! other.
//!
//! Every body's volume is checked against the outline moved in by the wall,
//! and so is each corner of its cavity: near a touch a corner on the wrong
//! side of the tangent point leaves the volume the same to second order.
//! Neither reads anything of the kernel's: a corner at an angle is followed
//! in small steps, each to the crossing nearest the last.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Point2, Tol, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis};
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

    /// The heading at the part `s` of the way.
    fn heading(self, s: f64) -> f64 {
        match self {
            Self::Line(a, b) => (b[1] - a[1]).atan2(b[0] - a[0]),
            Self::Arc { from, turn, .. } => from + s * turn + FRAC_PI_2 * turn.signum(),
        }
    }

    /// This piece run between the corners `a` and `b`, each on it.
    fn between(self, a: P, b: P) -> Self {
        match self {
            Self::Line(..) => Self::Line(a, b),
            Self::Arc { c, r, turn, .. } => {
                let angle = |p: P| (p[1] - c[1]).atan2(p[0] - c[0]);
                let off = angle(b) - angle(a) - turn;
                Self::Arc {
                    c,
                    r,
                    from: angle(a),
                    turn: turn + off - TAU * (off / TAU).round(),
                }
            }
        }
    }

    /// The climb per unit of `s`.
    fn climb(self, s: f64) -> f64 {
        match self {
            Self::Line(a, b) => b[1] - a[1],
            Self::Arc { r, from, turn, .. } => r * turn * (from + s * turn).cos(),
        }
    }

    /// Where the lines or circles of the two pieces cross.
    fn crossings(self, other: Self) -> Vec<P> {
        let apart = |p: P, q: P| (q[0] - p[0]).hypot(q[1] - p[1]);
        let either_side = |p: P, h: f64, s: f64| vec![ahead(p, s, h), ahead(p, -s, h)];
        match (self, other) {
            (Self::Line(a, _), Self::Line(b, _)) => {
                let (h, k) = (self.heading(0.0), other.heading(0.0));
                let across = (b[0] - a[0]) * k.sin() - (b[1] - a[1]) * k.cos();
                vec![ahead(a, across / (k - h).sin(), h)]
            }
            (Self::Line(a, _), Self::Arc { c, r, .. }) => {
                let h = self.heading(0.0);
                let foot = ahead(a, (c[0] - a[0]) * h.cos() + (c[1] - a[1]) * h.sin(), h);
                let d = apart(foot, c);
                either_side(foot, h, ((r - d) * (r + d)).sqrt())
            }
            (Self::Arc { .. }, Self::Line(..)) => other.crossings(self),
            (Self::Arc { c, r, .. }, Self::Arc { c: e, r: q, .. }) => {
                let d = apart(c, e);
                let x = (d * d + r * r - q * q) / (2.0 * d);
                let h = (e[1] - c[1]).atan2(e[0] - c[0]);
                either_side(ahead(c, x, h), h + FRAC_PI_2, ((r - x) * (r + x)).sqrt())
            }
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

    /// Where the joint before the piece `i` moves to, the piece `still`
    /// alone not moving. `None` where two pieces at an angle no longer
    /// cross.
    ///
    /// At an angle, the crossing is followed in small steps. At a joint as
    /// good as smooth, two arcs move along their normal, and a line and a
    /// circle of radius `r` that meet at the angle `θ` keep the
    /// gap `r (1 − cos θ)` between the radius and the centre's distance from
    /// the line. The half chord that they cross at is the root of that times
    /// their sum, and `θ` gives the gap without a difference taken.
    fn moved_joint(&self, i: usize, still: Option<usize>) -> Option<P> {
        let by = |i: usize| if Some(i) == still { 0.0 } else { WALL };
        let (before, after) = (self.pieces[i - 1], self.pieces[i]);
        let (h, k) = (before.heading(1.0), after.heading(0.0));
        let old = after.start();
        if (k - h).sin().abs() > 1e-3 {
            const STEPS: u32 = 200;
            let mut corner = old;
            for step in 1..=STEPS {
                let s = f64::from(step) / f64::from(STEPS);
                let far = |p: &P| (p[0] - corner[0]).hypot(p[1] - corner[1]);
                corner = (before.moved(s * by(i - 1)))
                    .crossings(after.moved(s * by(i)))
                    .into_iter()
                    .min_by(|p, q| far(p).total_cmp(&far(q)))
                    .filter(|p| p[0].is_finite() && p[1].is_finite())?;
            }
            return Some(corner);
        }
        assert!(by(i - 1) == by(i), "a smooth joint moves alike");
        let (line, c, r, turn) = match (before, after) {
            (Piece::Line(..), Piece::Arc { c, r, turn, .. }) => (h, c, r, turn),
            (Piece::Arc { c, r, turn, .. }, Piece::Line(..)) => (k, c, r, turn),
            _ => return Some(ahead(old, by(i), k + FRAC_PI_2)),
        };
        let (side, t) = (turn.signum(), by(i));
        // The centre's distance from the line, and the radius, both moved.
        let stand = r * (k - h).cos() - side * t;
        let gap = 2.0 * r * ((k - h) / 2.0).sin().powi(2);
        let half = (gap * (r - side * t + stand)).sqrt();
        let along = (old[0] - c[0]) * line.cos() + (old[1] - c[1]) * line.sin();
        let foot = ahead(c, -side * stand, line + FRAC_PI_2);
        Some(ahead(foot, half * along.signum(), line))
    }

    /// The outline moved in by the wall, but for the piece `still`. `None`
    /// where two of its pieces part.
    fn moved(&self, still: Option<usize>) -> Option<Self> {
        let last = self.pieces.len() - 1;
        let moved = |i: usize| self.pieces[i].moved(if Some(i) == still { 0.0 } else { WALL });
        let corners = [Some(moved(0).start())]
            .into_iter()
            .chain((1..=last).map(|i| self.moved_joint(i, still)))
            .chain([Some(moved(last).end())])
            .collect::<Option<Vec<P>>>()?;
        Some(Self {
            pieces: (0..=last)
                .map(|i| moved(i).between(corners[i], corners[i + 1]))
                .collect(),
            ..self.clone()
        })
    }

    /// `∮ f(ρ) dh`, by Simpson's rule on each piece: the volume turned,
    /// where `f(ρ)` is the area of the part of the disc of radius `ρ` that
    /// the body holds.
    fn volume(&self, f: impl Fn(f64) -> f64) -> f64 {
        const STEPS: u32 = 1000;
        (self.pieces.iter())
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

    /// The outline as a profile, closed along the axis.
    fn profile(&self, tol: Tol) -> profile::ValidatedProfile<f64> {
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
        Profile::new(SketchPlane::xy(), vec![bulge_loop(chain)])
            .validate(tol)
            .unwrap_or_else(|e| panic!("{self:?}: {e:?}"))
    }

    /// The solid, turned right round or through `turn`.
    fn turned(&self, turn: Option<f64>, tol: Tol) -> AtRestBody<f64> {
        let profile = self.profile(tol);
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

/// The cavity of `shelled` has a corner at each corner of `moved`, to
/// `within`, `of` giving a point's place in the outline's plane.
fn has_corners(
    shelled: &AtRestBody<f64>,
    moved: &Outline,
    of: impl Fn([f64; 3]) -> P,
    within: f64,
) {
    let have: Vec<P> = (shelled.vertices())
        .map(|(v, _)| {
            let p = topo::readback::vertex_point(shelled, v).expect("a placed vertex");
            of([p.x, p.y, p.z])
        })
        .collect();
    for piece in &moved.pieces[1..] {
        let want = piece.start();
        let off = (have.iter())
            .map(|p| (p[0] - want[0]).hypot(p[1] - want[1]))
            .fold(f64::INFINITY, f64::min);
        assert!(
            off <= within,
            "no corner within {within} of {want:?}, the nearest {off} away: {moved:?}"
        );
    }
}

/// `outline`, turned and shelled, sealed and opened at the floor and at the
/// top where each meets its neighbour in a sharp corner, has the volume of
/// Pappus to `within`, and its cavity's corners to `corner`.
fn shells(outline: &Outline, turn: Option<f64>, within: f64, corner: f64) {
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
    // An end at a hollow corner has no room for its mouth, which is wider
    // than it, and an end run into smoothly stays shut.
    let sharp = |end: usize, joint: usize| {
        let (before, after) = (outline.pieces[joint - 1], outline.pieces[joint]);
        let flat = matches!(outline.pieces[end], Piece::Line(..));
        let turn = after.heading(0.0) - before.heading(1.0);
        (flat && turn.sin() > 1e-3).then_some(Some(end))
    };
    let ends = [Some(None), sharp(0, 1), sharp(last, last)];
    for still in ends.into_iter().flatten() {
        let open: Vec<_> = (still.iter())
            .map(|&i| flat_at(&body, outline.pieces[i].start()[1]))
            .collect();
        let shelled = topo::shell_open(&body, WALL, &open, tol, WorkAllowance::ONE);
        // An opened end stands still, and an arc that leaned on it lets go.
        let Some(moved) = outline.moved(still) else {
            assert!(
                matches!(&shelled, Err(ShellError::Face { error, .. })
                    if matches!(&**error, ReplaceFaceError::TogetherAxialCorner { .. })),
                "{outline:?}, {still:?} opened, whose pieces part"
            );
            continue;
        };
        let shelled = shelled.unwrap_or_else(|e| panic!("{outline:?}, {still:?} opened: {e:?}"));
        let (got, pad) = volume_of(&shelled.body, tol);
        has_corners(&shelled.body, &moved, |[x, y, z]| [x.hypot(z), y], corner);
        let want = outline.volume(left(0.0)) - moved.volume(left(sides));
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
        shells(&outline, None, 1e-11, 1e-12);
    }
}

#[test]
fn an_arc_that_runs_into_an_arc_shells() {
    for outline in arc_into_arc(0.0) {
        shells(&outline, None, 1e-11, 1e-12);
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
            shells(&rim.line(0.4).top(), None, 1e-11, 1e-12);
        }
    }
}

/// A wedge's sides move too, and its corners at a smooth joint stand where
/// the moved joint meets them.
#[test]
fn a_wedge_of_a_smooth_outline_shells() {
    let some = |all: Vec<Outline>| all.into_iter().step_by(4);
    for outline in some(arc_into_line(0.0)).chain(some(arc_into_arc(0.0))) {
        shells(&outline, Some(2.0), 1e-11, 1e-12);
    }
}

/// **On both sides of the band.** A joint off smooth by less than `ε` is
/// smooth, and its body is right to `ε` over its surface. One 300 `ε` off
/// is a crease, though the gap between its line and its circle is still
/// within the band of a touch. Its cavity's corner is their crossing on the
/// old corner's side of the tangent point, some hundreds of `ε` from it, and
/// `has_corners` tells it from that point and from the other crossing. A crease leaves an upright side leaning by its angle, a cone whose
/// apex stands too far off for the revolve to build
/// (`work/oneround/a-cone-is-stored-in-steps-form-with-its-apex-derived.md`),
/// so the creases are on sides that lean.
#[test]
fn a_joint_nearly_smooth_shells_on_both_sides_of_the_band() {
    let eps = Tol::witness().eps();
    let within = 1e-11 + 30.0 * eps;
    let smooth = [arc_into_line(0.3 * eps), arc_into_arc(0.3 * eps)].concat();
    for outline in smooth.iter().step_by(2) {
        shells(outline, None, within, 1e-12 + 2.0 * eps);
    }
    for lean in [70.0, 103.0] {
        for outline in against_a_side(300.0 * eps, lean) {
            shells(&outline, None, within, 1e-12 + 0.01 * eps);
        }
    }
}

/// Two spherical faces meeting in a rim: the arcs about the axis through
/// the rim at `[x, y]`, bulging down by `under` radians and up by `over`, a
/// negative one bulging the other way.
fn lens([x, y]: P, under: f64, over: f64) -> Outline {
    let (r, q) = (x / under.sin().abs(), x / over.sin().abs());
    let below = Piece::Arc {
        c: [0.0, y + r * under.cos() * under.signum()],
        r,
        from: -FRAC_PI_2 * under.signum(),
        turn: under,
    };
    let above = Piece::Arc {
        c: [0.0, y - q * over.cos() * over.signum()],
        r: q,
        from: FRAC_PI_2 * over.signum() - over,
        turn: over,
    };
    Outline {
        pieces: vec![below, above],
        heading: 0.0,
        off: 0.0,
    }
}

/// **Two pieces that meet at an angle shell**, an arc into a line or into an
/// arc, the joint turning either way.
#[test]
fn pieces_that_meet_at_an_angle_shell() {
    for off in [0.2, -0.2, 0.05, -0.05] {
        let all = [arc_into_line(off), arc_into_arc(off)].concat();
        for outline in all.iter().step_by(3) {
            shells(outline, None, 1e-11, 1e-12);
        }
    }
    for off in [0.6, -0.5] {
        // So wide an angle turns some of them down, onto their own floor or
        // to a top edge as sharp as a blade, whose sides the wall uses up.
        let tall = (arc_into_arc(off).into_iter())
            .filter(|outline| {
                let top = outline.pieces.len() - 1;
                let blade = outline.pieces[top - 1].heading(1.0).cos() > 0.9;
                outline.pieces[top].start()[1] > 0.3 && !blade
            })
            .collect::<Vec<_>>();
        assert!(tall.len() > 3, "FIXTURE: {} outlines at {off}", tall.len());
        for outline in tall.iter().step_by(3) {
            shells(outline, None, 1e-11, 1e-12);
        }
    }
}

/// **A lens shells**: two spherical faces and the rim they cross in, blunt
/// and sharp, and a bowl, whose upper face bulges down.
#[test]
fn a_lens_shells() {
    for (under, over) in [(0.5, 0.5), (1.2, 0.4), (0.9, 1.3), (1.3, -0.4), (1.0, -0.2)] {
        shells(&lens([1.0, 0.0], under, over), None, 1e-11, 1e-12);
    }
}

/// A wedge's sides move with its arcs.
#[test]
fn a_wedge_whose_arcs_meet_at_an_angle_shells() {
    for outline in arc_into_arc(0.2).iter().step_by(4) {
        shells(outline, Some(2.0), 1e-11, 1e-12);
    }
}

/// **An arc that the wall uses up refuses**, as a face whose corners pass:
/// the arc between two others that lean in over it, whose ends the wall
/// carries past each other.
#[test]
fn an_arc_that_the_wall_uses_up_refuses() {
    let tol = Tol::witness();
    for (length, builds) in [(0.09, true), (0.03, false)] {
        // A short band bulging out by a hair between two sides, each
        // turned from it by 0.7.
        let r = 0.5;
        let outline = Outline::floor(1.0)
            .corner(FRAC_PI_2 - 0.7 - length / (2.0 * r))
            .line(0.4)
            .corner(FRAC_PI_2 - length / (2.0 * r))
            .arc(r, length / r)
            .corner(FRAC_PI_2 + 0.7 + length / (2.0 * r))
            .line(0.4)
            .top();
        let body = outline.turned(None, tol);
        let shelled = topo::shell_open(&body, WALL, &[], tol, WorkAllowance::ONE);
        match shelled {
            Ok(_) => assert!(builds, "a band {length} long is used up"),
            Err(ShellError::Face { error, .. })
                if matches!(&*error, ReplaceFaceError::MovedCornersPass { .. }) =>
            {
                assert!(!builds, "a band {length} long is left: {error:?}");
            }
            Err(other) => panic!("a band {length} long: {other:?}"),
        }
    }
}

/// **A prism whose line runs into its arc a hair off tangent shells**, its
/// cavity's edge at the crossing beside the tangent point. The moved plane
/// and cylinder cross in two lines, and which is the edge is asked at the
/// corner's azimuth.
#[test]
fn a_plate_whose_line_runs_into_its_arc_a_hair_off_tangent_shells() {
    let tol = Tol::witness();
    const DEPTH: f64 = 0.5;
    let eps = tol.eps();
    // From a crease that the profile's own band barely tells from a touch;
    // and one whose gap is past the band, beneath a wall that all but uses
    // the arc up, so that the two crossings stand equally far, to the
    // band, from the corner that is moved.
    let creases = [1e2, 1e3, 1e4].map(|k| (0.5, k * eps));
    for (r, size) in creases.into_iter().chain([(0.06, (375.0 * eps).sqrt())]) {
        for off in [size, -size] {
            let plate = Outline::floor(1.4).off(off).corner(FRAC_PI_2).line(0.4);
            let plate = plate.arc(r, FRAC_PI_2).line(0.4);
            let plate = plate.corner(3.0 * FRAC_PI_2).line(0.2).top();
            let along = Extrusion::straight(DEPTH, ExtrudeSide::Along);
            let body = sweep::extrude(&plate.profile(tol), along, tol)
                .unwrap_or_else(|e| panic!("{off}: {e:?}"))
                .body;
            let shelled = topo::shell_open(&body, WALL, &[], tol, WorkAllowance::ONE)
                .unwrap_or_else(|e| panic!("{off}: {e:?}"));
            let moved = plate.moved(None).expect("the plate's pieces meet");
            // The gap places a crossing past the band of a touch, and as well
            // as it is known itself.
            let placed = r * size * size / 2.0 > eps;
            let within = 1e-12 + if placed { 1e-15 / size } else { 0.0 };
            has_corners(&shelled.body, &moved, |[x, y, _]| [x, y], within);
            let (got, pad) = volume_of(&shelled.body, tol);
            let want =
                plate.volume(|x| x) * DEPTH - moved.volume(|x| x - WALL) * (DEPTH - 2.0 * WALL);
            assert!(
                (got - want).abs() <= pad + 1e-11,
                "{off}: {got} against {want}"
            );
        }
    }
}
