//! **An outline of lines and arcs, turned about an axis**, and what a shell
//! of it should be: the volume by Pappus on the outline moved in by the
//! wall, and each corner of the cavity. Neither reads anything of the
//! kernel's. For the `sweep` and `step-import` suites.

use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom_core::{Band, Point2, Point3, Real, Tol, UnitVec3, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use topo::{
    AtRestBody, FaceKey, FinishedBody, Isometry, Reflection, ReplaceFaceError, ShellError,
    SurfaceKey,
};

use super::finished;
use crate::{Revolution, RevolveAxis};

/// The wall that the shells here leave.
pub const WALL: f64 = 0.05;

/// A point of the half-plane: its distance from the axis, and its height.
pub type P = [f64; 2];

/// `p` moved `s` along the heading `h`.
pub fn ahead(p: P, s: f64, h: f64) -> P {
    [p[0] + s * Real::cos(h), p[1] + s * Real::sin(h)]
}

/// One piece of an outline in the half-plane of distance from the axis and
/// height, run with the solid on its left.
#[derive(Clone, Copy, Debug)]
pub enum Piece {
    /// From one point to the other.
    Line(P, P),
    /// The arc about `c` from the angle `from`, `turn` to the left.
    Arc {
        /// The centre.
        c: P,
        /// The radius.
        r: f64,
        /// The angle at its start.
        from: f64,
        /// How far it turns.
        turn: f64,
    },
}

impl Piece {
    /// Where the piece starts.
    pub fn start(self) -> P {
        self.at(0.0)
    }

    /// Where it ends.
    pub fn end(self) -> P {
        self.at(1.0)
    }

    /// The point the part `s` of the way.
    pub fn at(self, s: f64) -> P {
        match self {
            Self::Line(a, b) => [a[0] + s * (b[0] - a[0]), a[1] + s * (b[1] - a[1])],
            Self::Arc { c, r, from, turn } => ahead(c, r, from + s * turn),
        }
    }

    /// The parts of the way at which it passes the radius `rho`.
    fn crosses(self, rho: f64) -> Vec<f64> {
        let ways = match self {
            Self::Line(a, b) => vec![(rho - a[0]) / (b[0] - a[0])],
            Self::Arc { c, r, from, turn } => {
                let off = Real::acos((rho - c[0]) / r);
                // period: fixture — the turns that an arc's heading may be on
                (-2..=2)
                    .flat_map(|k| [off, -off].map(|a| (a + TAU * f64::from(k) - from) / turn))
                    .collect()
            }
        };
        ways.into_iter().filter(|&s| 0.0 < s && s < 1.0).collect()
    }

    /// The heading at the part `s` of the way.
    pub fn heading(self, s: f64) -> f64 {
        match self {
            // atan2: turn — a line's heading
            Self::Line(a, b) => Real::atan2(b[1] - a[1], b[0] - a[0]),
            Self::Arc { from, turn, .. } => from + s * turn + FRAC_PI_2 * turn.signum(),
        }
    }

    /// This piece run between the corners `a` and `b`, each on it.
    pub fn between(self, a: P, b: P) -> Self {
        match self {
            Self::Line(..) => Self::Line(a, b),
            Self::Arc { c, r, turn, .. } => {
                // atan2: turn — a point's angle about the arc's centre
                let angle = |p: P| Real::atan2(p[1] - c[1], p[0] - c[0]);
                let off = angle(b) - angle(a) - turn;
                Self::Arc {
                    c,
                    r,
                    from: angle(a),
                    // period: fixture — the turn nearest the arc's own
                    turn: turn + off - TAU * (off / TAU).round(),
                }
            }
        }
    }

    /// The climb per unit of `s`.
    pub fn climb(self, s: f64) -> f64 {
        match self {
            Self::Line(a, b) => b[1] - a[1],
            Self::Arc { r, from, turn, .. } => r * turn * Real::cos(from + s * turn),
        }
    }

    /// Where the lines or circles of the two pieces cross.
    pub fn crossings(self, other: Self) -> Vec<P> {
        let apart = |p: P, q: P| Vec2::new(q[0] - p[0], q[1] - p[1]).norm();
        let either_side = |p: P, h: f64, s: f64| vec![ahead(p, s, h), ahead(p, -s, h)];
        match (self, other) {
            (Self::Line(a, _), Self::Line(b, _)) => {
                let (h, k) = (self.heading(0.0), other.heading(0.0));
                let across = (b[0] - a[0]) * Real::sin(k) - (b[1] - a[1]) * Real::cos(k);
                vec![ahead(a, across / Real::sin(k - h), h)]
            }
            (Self::Line(a, _), Self::Arc { c, r, .. }) => {
                let h = self.heading(0.0);
                let foot = ahead(
                    a,
                    (c[0] - a[0]) * Real::cos(h) + (c[1] - a[1]) * Real::sin(h),
                    h,
                );
                let d = apart(foot, c);
                either_side(foot, h, ((r - d) * (r + d)).sqrt())
            }
            (Self::Arc { .. }, Self::Line(..)) => other.crossings(self),
            (Self::Arc { c, r, .. }, Self::Arc { c: e, r: q, .. }) => {
                let d = apart(c, e);
                let x = (d.powi(2) + r.powi(2) - q.powi(2)) / (2.0 * d);
                // atan2: turn — the heading from one centre to the other
                let h = Real::atan2(e[1] - c[1], e[0] - c[0]);
                either_side(ahead(c, x, h), h + FRAC_PI_2, ((r - x) * (r + x)).sqrt())
            }
        }
    }

    /// This piece moved `t` to its left.
    pub fn moved(self, t: f64) -> Self {
        match self {
            Self::Line(a, b) => {
                // atan2: turn — the heading square to the line
                let h = Real::atan2(b[1] - a[1], b[0] - a[0]) + FRAC_PI_2;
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
pub struct Outline {
    /// The pieces, from the axis back to it.
    pub pieces: Vec<Piece>,
    /// The heading at the pen.
    heading: f64,
    /// How far each joint of an arc is off smooth.
    off: f64,
}

impl Outline {
    /// Out along a level floor.
    pub fn floor(radius: f64) -> Self {
        Self {
            pieces: vec![Piece::Line([0.0, 0.0], [radius, 0.0])],
            heading: 0.0,
            off: 0.0,
        }
    }

    /// The joints of its arcs `off` radians from smooth.
    pub fn off(mut self, off: f64) -> Self {
        self.off = off;
        self
    }

    /// Where the last piece ends.
    pub fn pen(&self) -> P {
        self.pieces[self.pieces.len() - 1].end()
    }

    /// The joint before a piece that an arc makes smooth.
    fn joint(&mut self) {
        self.heading += self.off;
    }

    /// An arc from the pen.
    pub fn arc(mut self, r: f64, turn: f64) -> Self {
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

    /// A line from the pen, smooth on from an arc.
    pub fn line(mut self, length: f64) -> Self {
        if matches!(self.pieces[self.pieces.len() - 1], Piece::Arc { .. }) {
            self.joint();
        }
        let a = self.pen();
        self.pieces
            .push(Piece::Line(a, ahead(a, length, self.heading)));
        self
    }

    /// A sharp corner, on along `heading`.
    pub fn corner(mut self, heading: f64) -> Self {
        self.heading = heading;
        self
    }

    /// Closes with a level top.
    pub fn top(mut self) -> Self {
        let a = self.pen();
        self.pieces.push(Piece::Line(a, [0.0, a[1]]));
        self
    }

    /// Where the joint before the piece `i` moves to, each piece moved in by
    /// its own amount. `None` where two pieces at an angle no longer cross.
    ///
    /// At an angle, the crossing is followed in small steps. At a joint as
    /// good as smooth, two arcs move along their normal, and a line and a
    /// circle of radius `r` that meet at the angle `θ` keep the
    /// gap `r (1 − cos θ)` between the radius and the centre's distance from
    /// the line. The half chord that they cross at is the root of that times
    /// their sum, and `θ` gives the gap without a difference taken.
    fn moved_joint(&self, i: usize, by: &[f64]) -> Option<P> {
        let (before, after) = (self.pieces[i - 1], self.pieces[i]);
        let (h, k) = (before.heading(1.0), after.heading(0.0));
        let old = after.start();
        if Real::sin(k - h).abs() > 1e-3 {
            // work-bound: unspendable — it always runs in full: the followed corner's check
            const STEPS: u32 = 200;
            let mut corner = old;
            for step in 1..=STEPS {
                let s = f64::from(step) / f64::from(STEPS);
                let far = |p: &P| Vec2::new(p[0] - corner[0], p[1] - corner[1]).norm();
                corner = (before.moved(s * by[i - 1]))
                    .crossings(after.moved(s * by[i]))
                    .into_iter()
                    .min_by(|p, q| far(p).total_cmp(&far(q)))
                    .filter(|p| p[0].is_finite() && p[1].is_finite())?;
            }
            return Some(corner);
        }
        assert!(by[i - 1] == by[i], "a smooth joint moves alike");
        let (line, c, r, turn) = match (before, after) {
            (Piece::Line(..), Piece::Arc { c, r, turn, .. }) => (h, c, r, turn),
            (Piece::Arc { c, r, turn, .. }, Piece::Line(..)) => (k, c, r, turn),
            _ => return Some(ahead(old, by[i], k + FRAC_PI_2)),
        };
        let (side, t) = (turn.signum(), by[i]);
        // The centre's distance from the line, and the radius, both moved.
        let stand = r * Real::cos(k - h) - side * t;
        let gap = 2.0 * r * Real::sin((k - h) / 2.0).powi(2);
        let half = (gap * (r - side * t + stand)).sqrt();
        let along = (old[0] - c[0]) * Real::cos(line) + (old[1] - c[1]) * Real::sin(line);
        let foot = ahead(c, -side * stand, line + FRAC_PI_2);
        Some(ahead(foot, half * along.signum(), line))
    }

    /// How far each piece goes in under a wall of `wall`, the piece `still`
    /// held.
    pub fn walls(&self, wall: f64, still: Option<usize>) -> Vec<f64> {
        (0..self.pieces.len())
            .map(|i| if Some(i) == still { 0.0 } else { wall })
            .collect()
    }

    /// The outline with each piece moved in by its own amount. `None` where
    /// two that meet part.
    pub fn moved(&self, by: &[f64]) -> Option<Self> {
        let last = self.pieces.len() - 1;
        let moved = |i: usize| self.pieces[i].moved(by[i]);
        let corners = [Some(moved(0).start())]
            .into_iter()
            .chain((1..=last).map(|i| self.moved_joint(i, by)))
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
    /// the body holds. `f` may turn a corner, or start as a root does, at
    /// the radii `kinks`: each piece is split there, and its steps crowd
    /// towards the ends of each part.
    pub fn volume(&self, f: impl Fn(f64) -> f64, kinks: &[f64]) -> f64 {
        // work-bound: unspendable — it always runs in full: Simpson's panels
        const STEPS: u32 = 4000;
        let part = |piece: Piece, from: f64, to: f64| {
            let term = |i: u32| {
                let turn = PI * f64::from(i) / f64::from(STEPS);
                let s = from + (to - from) * (1.0 - Real::cos(turn)) / 2.0;
                let weight = match i {
                    0 | STEPS => 1.0,
                    _ if i % 2 == 1 => 4.0,
                    _ => 2.0,
                };
                let pace = (to - from) * PI / 2.0 * Real::sin(turn);
                weight * f(piece.at(s)[0]) * piece.climb(s) * pace
            };
            (0..=STEPS).map(term).sum::<f64>() / f64::from(3 * STEPS)
        };
        (self.pieces.iter())
            .map(|&piece| {
                let mut splits = vec![0.0, 1.0];
                splits.extend(kinks.iter().flat_map(|&rho| piece.crosses(rho)));
                splits.sort_by(f64::total_cmp);
                (splits.windows(2))
                    .map(|part_of| part(piece, part_of[0], part_of[1]))
                    .sum::<f64>()
            })
            .sum()
    }

    /// The outline as a profile, closed along the axis.
    pub fn profile(&self, tol: Tol) -> profile::ValidatedProfile<f64> {
        let chain = (self.pieces.iter())
            .map(|piece| {
                let [x, y] = piece.start();
                let bulge = match piece {
                    Piece::Line(..) => 0.0,
                    Piece::Arc { turn, .. } => Real::tan(turn / 4.0),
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
    pub fn turned(&self, turn: Option<f64>, tol: Tol) -> AtRestBody<f64> {
        let profile = self.profile(tol);
        let axis = RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        };
        let through = turn.map_or(Revolution::Full, Revolution::Partial);
        let body = crate::revolve(&profile, axis, through, tol)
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
pub fn volume_of(body: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let read = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .expect("the body has a volume")
        .enclosure;
    (read.volume, read.volume_pad)
}

/// The cavity of `shelled` has a corner at each corner of `moved`, to
/// `within`, `of` giving a point's place in the outline's plane.
pub fn has_corners(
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
        let gap = (have.iter())
            .map(|p| Vec2::new(p[0] - want[0], p[1] - want[1]).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(
            gap <= within,
            "no corner within {within} of {want:?}, the nearest {gap} away: {moved:?}"
        );
    }
}

/// [`shells_as_drawn`] of `outline`, turned, and of its mirror image, whose
/// vertices list the same walls the other way round.
pub fn shells(outline: &Outline, turn: Option<f64>, (within, corner): (f64, f64), tol: Tol) {
    let body = outline.turned(turn, tol);
    shells_as_drawn(&body, outline, turn, (within, corner), tol);
    // Across a plane that holds the axis, so the outline is its own image.
    let mirror = Reflection::across_unit(Point3::new(0.0, 0.0, 0.0), UnitVec3::exact_x());
    let image = FinishedBody::moved_by(&body, &Isometry::Improper(mirror), tol)
        .unwrap_or_else(|e| panic!("{outline:?}: its mirror image: {e:?}"));
    shells_as_drawn(&image, outline, turn, (within, corner), tol);
}

/// `body`, which is `outline` turned, shelled, sealed and opened at the
/// floor and at the top where each meets its neighbour in a sharp corner,
/// has the volume of Pappus to `within`, and its cavity's corners to
/// `corner`.
pub fn shells_as_drawn(
    body: &AtRestBody<f64>,
    outline: &Outline,
    turn: Option<f64>,
    (within, corner): (f64, f64),
    tol: Tol,
) {
    // period: fixture — the body turned right round
    let angle = turn.unwrap_or(TAU);
    // How far off the axis the wedge's sides meet, each `t` in.
    let low = |t: f64| t / Real::sin(angle / 2.0);
    // What the wedge's sides, each `t` in, leave of the disc.
    let left = |t: f64| {
        let area = move |rho: f64| {
            let lost = rho.powi(2) * Real::asin(t / rho) + t * (rho.powi(2) - t.powi(2)).sqrt();
            angle * rho.powi(2) / 2.0 - lost
        };
        // Past a half turn each side cuts a cap off the disc, and until they
        // meet the two caps are all there is.
        let caps = move |rho: f64| {
            2.0 * (rho.powi(2) * Real::acos(t / rho) - t * (rho.powi(2) - t.powi(2)).sqrt())
        };
        let low = low(t);
        move |rho: f64| match angle > PI {
            _ if t == 0.0 => angle * rho.powi(2) / 2.0,
            true if rho > low => area(rho) - area(low) + caps(low),
            true if rho > t => caps(rho),
            false if rho > low => area(rho) - area(low),
            _ => 0.0,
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
        (flat && Real::sin(turn) > 1e-3).then_some(Some(end))
    };
    let ends = [Some(None), sharp(0, 1), sharp(last, last)];
    for still in ends.into_iter().flatten() {
        let open: Vec<_> = (still.iter())
            .map(|&i| flat_at(body, outline.pieces[i].start()[1]))
            .collect();
        let shelled = match topo::test_support::flat(open) {
            None => topo::shell(body, WALL, tol, WorkAllowance::ONE),
            Some(opening) => topo::shell_open(body, WALL, &opening, tol, WorkAllowance::ONE),
        };
        // An opened end stands still, and an arc that leaned on it lets go.
        let Some(moved) = outline.moved(&outline.walls(WALL, still)) else {
            assert!(
                matches!(&shelled, Err(ShellError::NoFlatEnd { error, .. })
                    if still.is_some() && matches!(&**error, ReplaceFaceError::TogetherAxialCorner { .. })),
                "{outline:?}, {still:?} opened, whose pieces part"
            );
            continue;
        };
        let shelled = shelled.unwrap_or_else(|e| panic!("{outline:?}, {still:?} opened: {e:?}"));
        let (got, pad) = volume_of(&shelled.body, tol);
        has_corners(
            &shelled.body,
            &moved,
            |[x, y, z]| [Vec2::new(x, z).norm(), y],
            corner,
        );
        let want = outline.volume(left(0.0), &[]) - moved.volume(left(sides), &[sides, low(sides)]);
        assert!(
            (got - want).abs() <= pad + within,
            "{outline:?}, {still:?} opened: {got} against {want}"
        );
    }
}

/// `body`, which is `outline` turned right round, with each piece's surface
/// moved in by its own amount, all at once
/// ([`topo::offset_charts_together`]).
///
/// # Errors
///
/// The door's own refusal.
pub fn moved_together(
    body: &AtRestBody<f64>,
    outline: &Outline,
    by: &[f64],
    tol: Tol,
) -> Result<AtRestBody<f64>, ReplaceFaceError<f64>> {
    let mut moves: Vec<(SurfaceKey, topo::ChartMove<f64>)> = Vec::new();
    for (face, record) in body.faces() {
        let surface = body.face_surface(face).expect("a face's surface");
        let piece = (outline.pieces.iter())
            .position(|piece| {
                [0.2, 0.5, 0.9]
                    .iter()
                    .all(|&s| stands_on(piece.at(s), surface))
            })
            .expect("a face is a piece turned");
        match moves.iter_mut().find(|(key, _)| *key == record.surface) {
            Some((_, chart)) => chart.faces.push(face),
            None => moves.push((
                record.surface,
                topo::ChartMove {
                    faces: vec![face],
                    distance: -record.sense.signed(by[piece]),
                },
            )),
        }
    }
    let moves: Vec<_> = moves.into_iter().map(|(_, chart)| chart).collect();
    let mut moved = body.clone().into_body();
    let band = Band::linear(tol).expect("a band");
    topo::offset_charts_together(&mut moved, &moves, band, tol)?;
    Ok(finished("the moved body", moved, tol))
}

/// Whether the point `[rho, h]` of the half-plane is on a surface turned
/// about `y`.
fn stands_on([rho, h]: P, surface: &geom::Surface<f64>) -> bool {
    let away = |c: P, r: f64| Vec2::new(rho - c[0], h - c[1]).norm() - r;
    let off = match surface {
        geom::Surface::Plane { frame, .. } => h - frame.origin().y,
        geom::Surface::Cylinder { radius, .. } => rho - radius.get(),
        geom::Surface::Cone(cone) => {
            let (sin, cos) = cone.slope().sin_cos();
            rho * cos - (h - cone.apex().y).abs() * sin.abs()
        }
        geom::Surface::Sphere { frame, radius, .. } => away([0.0, frame.origin().y], radius.get()),
        geom::Surface::Torus { frame, ring, .. } => {
            away([ring.major_radius(), frame.origin().y], ring.minor_radius())
        }
        _ => return false,
    };
    off.abs() < 1e-6
}

/// Outlines with an arc running smoothly into a line at both its ends, one
/// of them a side at `lean` degrees.
pub fn against_a_side(off: f64, lean: f64) -> Vec<Outline> {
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
pub fn arc_into_line(off: f64) -> Vec<Outline> {
    [70.0, 90.0, 103.0]
        .map(|lean| against_a_side(off, lean))
        .concat()
}

/// Outlines with an arc running smoothly into an arc: a side that bends on
/// at another radius, and one that bends back.
pub fn arc_into_arc(off: f64) -> Vec<Outline> {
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

/// Two spherical faces meeting in a rim: the arcs about the axis through
/// the rim at `[x, y]`, bulging down by `under` radians and up by `over`, a
/// negative one bulging the other way.
pub fn lens([x, y]: P, under: f64, over: f64) -> Outline {
    let (r, q) = (x / Real::sin(under).abs(), x / Real::sin(over).abs());
    let below = Piece::Arc {
        c: [0.0, y + r * Real::cos(under) * under.signum()],
        r,
        from: -FRAC_PI_2 * under.signum(),
        turn: under,
    };
    let above = Piece::Arc {
        c: [0.0, y - q * Real::cos(over) * over.signum()],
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
