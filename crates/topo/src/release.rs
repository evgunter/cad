//! **Whether a body releases along a pull direction** ([`releases_along`]):
//! whether every line along the pull meets the material in one stretch,
//! which is when a mould in two parts opens along it
//! (`docs/DRAFT-DESIGN.md` DR6).
//!
//! # The question
//!
//! A line along the pull `p` that meets no edge enters the material where
//! the outward normal leans against `p` and leaves it where the normal
//! leans with `p` ([`mod@crate::lean`]), and does each once for every stretch.
//! So a body releases exactly when no two points that lean against `p` are
//! on one line, and exactly when no two that lean with it are. Upright
//! faces cast no shadow along `p` and pass. The answer is the same along
//! `−p`.
//!
//! **What is decided is a length**: how far one part of the body overhangs
//! another, measured square to the pull. Call a line *doubled* that enters
//! twice. The body releases, at the band, where every doubled line is
//! within ε of one that is not. It is no question of the angle that a face
//! leans by, which is [`crate::least_draft()`]'s.
//!
//! The lean sorts the faces and position decides: a level slot in a box
//! has no normal that the box lacks. So two arguments answer, one each
//! way, and every other body is [`Release::NotDecided`]. *Not yet:* the
//! argument that decides the rest, the outline of the shadows
//! (`work/newverbs/a-body-releases-by-the-outline-of-its-shadows.md`).
//!
//! # What proves it
//!
//! **All that leans one way lies on one surface that a line crosses that
//! way at most once**: a plane, or one side of a cylinder, a sphere or a
//! cone, both nappes together. The equation of each along a line is a
//! quadratic, which falls from above zero to below it at most once and
//! climbs back at most once. So a line enters by one side of the surface at
//! most once, and leaves by it at most once.
//!
//! **The faces that lean within ε count together**, since ten of them can
//! stand ten times as far aside. A doubled line is within `2w` of one that
//! is not, where `w` is the sum of their runs that way, from above:
//!
//! 1. A doubled line enters by one of these faces, since by the one
//!    surface it enters at most once.
//! 2. A face is on one nappe of a cone at most, so what leans against `p`
//!    on it is the graph of a convex function over the plane square to `p`,
//!    or of a concave one where the material is outside. Its steepest lines,
//!    seen along `p`, are the paths square to the function's levels, and by
//!    the measure of a run each is no longer in the shadow than the face's
//!    run `wᵢ`.
//! 3. The levels bound convex sets that grow outward, so those paths
//!    spread outward. Inside a disc of radius `ρ` a path taken on outward
//!    leaves through the edge of a convex set within the disc, which is no
//!    longer than `2πρ`. So the shadow covers no more than `2πρ·wᵢ` of the
//!    disc.
//! 4. A disc of doubled lines is covered by the shadows, so
//!    `πρ² ≤ 2πρ·w`, and `ρ ≤ 2w`.
//!
//! **A torus counts twice**, its axis along `p` within ε over its size. It
//! is no convex surface. What leans against `p` is in two parts, on either
//! side of where the tube is square to `p`, and its levels on each are
//! circles about the axis. A path out from the axis crosses both, and each
//! is a steepest line of its own, no longer than `wᵢ`. So the two shadows
//! cover no more than `4πρ·wᵢ`. Any other torus counts only where it leans
//! nowhere that way.
//!
//! # What refutes it
//!
//! **A line that leaves the material by one face and enters it again by
//! another** ([`Undercut`]). It is sought in two places, and is its own
//! proof wherever it was found:
//!
//! - **beside a fold**: an edge between a face that leans with `p` and one
//!   that leans against it, whose air is between them;
//! - **across a hollow**: from a point of a curved surface that leans with
//!   `p` to where the same surface leans against it.
//!
//! The two points are decided to be inside their faces, the normals there
//! have the two signs, and no face meets the line between them, so the
//! line is in the material below the first, in the air between them, and
//! in the material above the second. The gap and the **reach** are each past
//! K·ε, the reach being how far aside every line is doubled too:
//!
//! - **It crosses both faces, on either side of the gap's middle.** A line
//!   that moves aside by `s·dl` climbs along a face by no more than `dl`,
//!   so the reach is held to where neither point has gone farther along its
//!   face than half the gap, nor over an edge. The material before the first
//!   and after the second is theirs, whatever else is there.
//! - **It is in the air between them.** Of one solid it is just past the
//!   first face, since that is where the material ends. Of several, which
//!   may overlap, another can fill the place there and leave the line that
//!   was read in a slit. So the middle of the gap is shown out of them all,
//!   and the reach is held to no more than the distance from there to the
//!   nearest face: within that every line has air at the middle's height.
//!
//! # What it takes on trust
//!
//! That the body's boundary does not cross itself, which finishing a body
//! does not ask of all of it (`docs/DESIGN.md` `[topology.tiers]`).

use std::cell::OnceCell;

use geom::Line;
use geom::cover::{Cover, Site};
use geom_brep::curve_face::line_quadric::line_torus_roots;
use geom_brep::roots::Roots;
use geom_core::k_stats::decide;
use geom_core::{Band, Margin, Point3, Real, Sign, Tol, UnitVec3, Vec3};

use crate::body::Body;
use crate::cover::{face_cover, face_nearest, placement_in_face};
use crate::entity::{EdgeKey, FaceKey};
use crate::geometry::SurfaceKey;
use crate::lean::{
    Below, FaceLean, LeanRun, LeanUnread, Shape, Spot, claimed, direction, face_lean, off_axis,
    quotient,
};

geom_core::decisions! {
    /// What the reading of a release decides.
    pub enum ReleaseRead {
        /// How far the faces that lean within ε can together carry a line
        /// that enters twice from one that does not.
        Upright,
        /// The lesser of an undercut's gap and its reach.
        Undercut,
    }
}

/// How many places along an edge a line beside its fold is sought from.
// work-bound: construction — where a line is sought: another number finds another line, or none, and each is its own proof
const PLACES: u32 = 8;

/// How many times a start is brought half way to the fold or the
/// silhouette that it is sought beside.
// work-bound: construction — where a line is sought: another number finds another line, or none, and each is its own proof
const HALVINGS: u32 = 6;

/// **Whether a body releases along a pull** (module docs).
#[derive(Clone, Debug)]
pub enum Release<T: Real> {
    /// Every line along the pull meets the material in one stretch, or is
    /// within ε of one that does.
    Proven,
    /// A line that does not, with room about it past K·ε.
    Refuted(Undercut<T>),
    /// Neither was shown. `against` and `with` are what kept the faces that
    /// lean each way from proving it.
    NotDecided {
        /// Of the faces that lean against the pull.
        against: Unproven,
        /// Of the faces that lean with it.
        with: Unproven,
    },
}

/// **A line along the pull that leaves the material and enters it again**,
/// in the pull's direction. It runs through [`Self::from`] and [`Self::to`].
#[derive(Clone, Copy, Debug)]
pub struct Undercut<T: Real> {
    /// The face it leaves by.
    pub leaves: FaceKey,
    /// Where it leaves.
    pub from: Point3<T>,
    /// The face it enters again by, the next that it meets.
    pub enters: FaceKey,
    /// Where it enters again.
    pub to: Point3<T>,
    /// How far apart the two are: the air between.
    pub gap: T,
    /// A distance within which every other line along the pull leaves and
    /// enters again too.
    pub reach: T,
}

/// **Why the faces that lean one way did not prove a release.** It says
/// nothing of whether the body releases.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Unproven {
    /// How this face leans was not read.
    Unread {
        /// The face.
        face: FaceKey,
        /// Why.
        why: LeanUnread,
    },
    /// Whether this face leans that way is not settled at the band.
    Unsettled {
        /// The face.
        face: FaceKey,
    },
    /// Two faces lean that way that one line may enter by both of: they are
    /// on different surfaces, or on the two sides of one.
    Several {
        /// The two.
        faces: [FaceKey; 2],
    },
    /// This face leans that way, on a surface that a line may cross that
    /// way more than once.
    NotConvex {
        /// The face.
        face: FaceKey,
    },
    /// This face may lean that way by no more than ε, on a surface where
    /// that bounds no shadow: a torus whose axis is off the pull.
    Uncounted {
        /// The face.
        face: FaceKey,
    },
    /// The faces that lean that way within ε are too many to pass
    /// together.
    Together,
}

impl core::fmt::Display for Unproven {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Unread { why, .. } => write!(f, "{why}"),
            Self::Unsettled { .. } => {
                f.write_str("whether a face leans that way by more than the tolerance is not settled")
            }
            Self::Several { .. } => {
                f.write_str("two faces lean that way that one line may cross both of")
            }
            Self::NotConvex { .. } => {
                f.write_str("a face leans that way that one line may cross more than once")
            }
            Self::Uncounted { .. } => f.write_str(
                "a face may lean that way within the tolerance, and how far that carries is not bounded",
            ),
            Self::Together => f.write_str(
                "the faces that lean that way within the tolerance add up to more than it",
            ),
        }
    }
}

/// One face and how it leans.
struct Leaning<'b, T: Real> {
    face: FaceKey,
    surface: SurfaceKey,
    /// The outward normal, over the one a [`Shape`] reads.
    outward: T,
    /// `None` on a kind whose lean is not read.
    shape: Option<Shape<T>>,
    lean: Result<FaceLean<T>, LeanUnread>,
    /// How lines cross what leans one way on it.
    crossed: Crossed,
    body: &'b Body<T>,
}

/// How often a line can cross, one way, the surface that a face is on.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Crossed {
    /// Once, over every face with this same value: the surface, and the
    /// side of it that the material is on where a line meets it twice.
    Once(SurfaceKey, Option<geom_brep::FaceSense>),
    /// More than once, on a torus whose axis is along the pull.
    Coaxial,
    /// More than once, or not known.
    More,
}

/// **Whether `body` releases along `pull`** (module docs), asked at `band`,
/// which is `Band::linear(tol)` or wider, as [`crate::point_in_solid`]'s.
///
/// The body is finished: which side of a face is solid means nothing before.
pub fn releases_along<F: crate::FinishedBody>(
    body: &F,
    pull: UnitVec3<F::Scalar>,
    band: Band,
    tol: Tol,
) -> Release<F::Scalar> {
    let faces = leanings(body, pull, band);
    let against = proven(&faces, |lean| lean.against, band);
    let Err(against) = against else {
        return Release::Proven;
    };
    let Err(with) = proven(&faces, |lean| lean.with, band) else {
        return Release::Proven;
    };
    match undercut(body, &faces, pull, (band, tol)) {
        Some(found) => Release::Refuted(found),
        None => Release::NotDecided { against, with },
    }
}

/// Every face with its lean.
fn leanings<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    pull: UnitVec3<T>,
    band: Band,
) -> Vec<Leaning<'_, T>> {
    body.face_views()
        .map(|view| {
            let face = view.key();
            let surface = view.record().surface;
            let shape = Shape::of(view.expect_described());
            let sense = view.sense();
            let crossed = match &shape {
                Some(Shape::Flat { .. }) => Crossed::Once(surface, None),
                Some(Shape::Ruled(_) | Shape::Sphere { .. }) => Crossed::Once(surface, Some(sense)),
                Some(Shape::Ring {
                    frame,
                    major,
                    minor,
                }) => {
                    let askew = off_axis(frame.axis(), pull.get()).norm() * (*major + *minor);
                    if within(askew, band) {
                        Crossed::Coaxial
                    } else {
                        Crossed::More
                    }
                }
                None => Crossed::More,
            };
            Leaning {
                face,
                surface,
                outward: if sense.same_sense() {
                    T::one()
                } else {
                    -T::one()
                },
                shape,
                lean: face_lean(body, face, pull, band),
                crossed,
                body,
            }
        })
        .collect()
}

/// **A reading that shows something of one line, or nothing**: its
/// decisions stand where it decides, and are superseded where it does not,
/// since another line may be read.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: one reading of one line sought: spliced where it reads, superseded where the line shows nothing"
)]
fn settled<X, E>(read: impl FnOnce() -> Result<X, E>) -> Option<X> {
    geom_core::k_stats::sealed(read)
        .splice_where(Result::is_ok)
        .ok()
}

/// Whether `x` is certainly within ε.
fn within<T: geom_brep::ScalarLanes>(x: T, band: Band) -> bool {
    (band.zero_width().at::<T>() - x).structure_positive()
}

/// Whether `x` is certainly past K·ε.
fn past<T: geom_brep::ScalarLanes>(x: T, band: Band) -> bool {
    (x - band.escalate_width().at::<T>()).structure_positive()
}

/// **Whether the faces that lean one way prove a release** (module docs,
/// "What proves it"), or what kept them from it.
fn proven<T: crate::props::AtRestPolicy>(
    faces: &[Leaning<'_, T>],
    way: impl Fn(&FaceLean<T>) -> LeanRun<T>,
    band: Band,
) -> Result<(), Unproven> {
    let mut runs = Vec::with_capacity(faces.len());
    for at in faces {
        match &at.lean {
            Ok(lean) => runs.push((at, way(lean))),
            Err(why) => {
                return Err(Unproven::Unread {
                    face: at.face,
                    why: why.clone(),
                });
            }
        }
    }
    // The first face past ε, and the first on another surface than it.
    let far = || runs.iter().filter(|(_, run)| !within(run.above, band));
    let one = far().next();
    if let Some((first, _)) = one {
        let other = far().find(|(at, _)| at.crossed != first.crossed);
        if let Some((other, _)) = other {
            return Err(match far().find(|(_, run)| !past(run.below, band)) {
                Some((loose, _)) => Unproven::Unsettled { face: loose.face },
                None => Unproven::Several {
                    faces: [first.face, other.face],
                },
            });
        }
        if !matches!(first.crossed, Crossed::Once(..)) {
            let far = |(_, run): &&(_, LeanRun<T>)| past(run.below, band);
            return Err(
                match runs
                    .iter()
                    .filter(far)
                    .find(|(at, _)| at.crossed == first.crossed)
                {
                    Some((sure, _)) => Unproven::NotConvex { face: sure.face },
                    None => Unproven::Unsettled { face: first.face },
                },
            );
        }
    }
    let rest = || {
        runs.iter()
            .filter(|(at, _)| one.is_none_or(|(first, _)| at.crossed != first.crossed))
    };
    // A bound of exactly zero is a face that leans nowhere that way.
    let uncounted = rest()
        .find(|(at, run)| at.crossed == Crossed::More && run.above.point_value() != Some(0.0));
    if let Some((at, _)) = uncounted {
        return Err(Unproven::Uncounted { face: at.face });
    }
    let two = T::from_f64(2.0);
    let together = rest().fold(T::zero(), |sum, (at, run)| {
        let parts = match at.crossed {
            Crossed::Coaxial => two + two,
            Crossed::Once(..) | Crossed::More => two,
        };
        sum + run.above * parts
    });
    match decide(ReleaseRead::Upright, Margin::of(together), band) {
        Ok(Sign::Zero) => Ok(()),
        _ => Err(Unproven::Together),
    }
}

/// **A line that leaves the body and enters it again**, sought beside its
/// folds and across its hollows (module docs, "What refutes it"), either
/// way along the pull, so that the answer does not turn on which is asked.
fn undercut<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    faces: &[Leaning<'_, T>],
    pull: UnitVec3<T>,
    (band, tol): (Band, Tol),
) -> Option<Undercut<T>> {
    let leans = |at: &Leaning<'_, T>, way: fn(&FaceLean<T>) -> LeanRun<T>| {
        at.lean
            .as_ref()
            .is_ok_and(|lean| past(way(lean).below, band))
    };
    let with: Vec<bool> = faces.iter().map(|at| leans(at, |l| l.with)).collect();
    let against: Vec<bool> = faces.iter().map(|at| leans(at, |l| l.against)).collect();
    let scene = Scene::of(faces, (band, tol));
    let up = Search {
        scene: &scene,
        pull,
        leaves: &with,
        enters: &against,
    };
    let down = Search {
        scene: &scene,
        pull: -pull,
        leaves: &against,
        enters: &with,
    };
    let found = up.beside_folds(body).or_else(|| up.across_hollows());
    let found = found.or_else(|| {
        let found = down.beside_folds(body).or_else(|| down.across_hollows())?;
        // Read back along the pull, it leaves where it entered.
        Some(Undercut {
            leaves: found.enters,
            from: found.to,
            enters: found.leaves,
            to: found.from,
            ..found
        })
    })?;
    let least = found.gap.min(found.reach);
    matches!(
        decide(ReleaseRead::Undercut, Margin::of(least), band),
        Ok(Sign::Positive)
    )
    .then_some(found)
}

/// The faces, with what a line is read against, made where it is asked for.
struct Scene<'a, T: Real> {
    faces: &'a [Leaning<'a, T>],
    covers: Vec<OnceCell<Option<Cover<T>>>>,
    inside: Vec<OnceCell<Option<Below<'a, T>>>>,
    /// Whether the body has more solids than one.
    several: bool,
    band: Band,
    tol: Tol,
}

impl<'a, T: crate::props::AtRestPolicy> Scene<'a, T> {
    fn of(faces: &'a [Leaning<'a, T>], (band, tol): (Band, Tol)) -> Self {
        Self {
            faces,
            covers: faces.iter().map(|_| OnceCell::new()).collect(),
            inside: faces.iter().map(|_| OnceCell::new()).collect(),
            several: faces.first().is_some_and(|at| at.body.solids().count() > 1),
            band,
            tol,
        }
    }

    /// The face's cover; `None` where it has none.
    fn cover(&self, i: usize) -> Option<&Cover<T>> {
        let at = &self.faces[i];
        self.covers[i]
            // cover-reader: refuses — a line is shown clear of a face by the
            // face's cover, and a looser one shows less.
            .get_or_init(|| face_cover(at.body, at.face, self.band).ok())
            .as_ref()
    }

    /// How far about `x`, a point in the air between two faces, no other
    /// solid comes, from below: the nearest face. `None` where one solid is
    /// all there is.
    fn air_about(&self, x: Point3<T>) -> Option<T> {
        let near = |i: usize| {
            let at = &self.faces[i];
            self.cover(i).map_or(T::zero(), |cover| {
                // cover-reader: refuses — how near a face comes bounds the
                // air, and a looser one leaves less of it.
                let near = face_nearest(at.body, at.face, cover, &Site::Point(x), self.band);
                // Nor nearer than its whole surface.
                let under = at.shape.as_ref().and_then(|shape| shape.under(x));
                let off = under.map_or(T::zero(), |spot| claimed((spot.at - x).norm()));
                claimed(near).max(off)
            })
        };
        let several = self.several.then(|| (0..self.faces.len()).map(near));
        several.and_then(|near| near.reduce(T::min))
    }

    /// The reader of points inside the face; `None` where nothing reads it.
    fn inside(&self, i: usize) -> Option<&Below<'a, T>> {
        let at = &self.faces[i];
        self.inside[i]
            .get_or_init(|| {
                let shape = at.shape.as_ref()?;
                let view = at.body.proven_face(at.face);
                Some(Below::new(at.body, view, shape, self.cover(i)?, self.band))
            })
            .as_ref()
    }
}

/// Which way lines are followed, and by which faces one may leave the
/// material and enter it again.
struct Search<'s, 'a, T: Real> {
    scene: &'s Scene<'a, T>,
    pull: UnitVec3<T>,
    leaves: &'s [bool],
    enters: &'s [bool],
}

impl<T: crate::props::AtRestPolicy> Search<'_, '_, T> {
    /// Beside each edge between a face that lines leave by and one that
    /// they enter by.
    fn beside_folds(&self, body: &Body<T>) -> Option<Undercut<T>> {
        let place = |face: FaceKey| self.scene.faces.iter().position(|at| at.face == face);
        body.edges().find_map(|(edge, record)| {
            let sides = crate::readback::edge_sides_of(body, edge, record);
            let sides = [sides.plus.face, sides.minus.face];
            let [Some(plus), Some(minus)] = sides.map(place) else {
                return None;
            };
            let (from, to, forward) = if self.leaves[plus] && self.enters[minus] {
                (plus, minus, T::one())
            } else if self.leaves[minus] && self.enters[plus] {
                (minus, plus, -T::one())
            } else {
                return None;
            };
            if from == to {
                return None;
            }
            let curve = body.proven_edge(edge).certified()?;
            let (t0, t1) = curve.params();
            (0..PLACES).find_map(|k| {
                let t = T::station(t0, t1, 2 * k + 1, 2 * PLACES);
                let (x, along) = curve.carrier().ders1(t);
                self.beside(edge, x, along * forward, (from, to))
            })
        })
    }

    /// Beside the fold at `x` of `edge`, which `from` has on its left
    /// `along` it.
    fn beside(
        &self,
        edge: EdgeKey,
        x: Point3<T>,
        along: Vec3<T>,
        (from, to): (usize, usize),
    ) -> Option<Undercut<T>> {
        let half = T::from_f64(0.5);
        let shape = self.scene.faces[from].shape.as_ref()?;
        let foot = shape.under(x)?;
        let into = direction(self.outward(from, &foot).cross(along))?;
        // The air is between the two where the face lines leave by goes
        // off on the outer side of the other.
        let over = self.scene.faces[to].shape.as_ref()?.under(x)?;
        if !into.dot(self.outward(to, &over)).structure_positive() {
            return None;
        }
        let room = [from, to].map(|i| self.scene.inside(i).map(|face| face.room_off(edge, x)));
        let [Some(room), Some(beyond)] = room else {
            return None;
        };
        let mut off = room * half;
        for _ in 0..HALVINGS {
            let y = x + into * off;
            off = off * half;
            if let Some((_, to_point, found)) = self.line_near(from, y, &[to]) {
                if found.is_some() {
                    return found;
                }
                // Where the line comes to the other face past the middle of
                // it, start as much nearer the fold.
                let gone = (to_point - x).norm();
                if let Some(back) = quotient(beyond * half * off, gone) {
                    off = off.min(back + back);
                }
            }
        }
        None
    }

    /// Across each curved surface that lines both leave by and enter by.
    fn across_hollows(&self) -> Option<Undercut<T>> {
        let half = T::from_f64(0.5);
        let faces = self.scene.faces;
        (0..faces.len()).find_map(|from| {
            let shape = faces[from].shape.as_ref()?;
            if !self.leaves[from] || matches!(shape, Shape::Flat { .. }) {
                return None;
            }
            let mates: Vec<usize> = (0..faces.len())
                .filter(|&to| self.enters[to] && faces[to].surface == faces[from].surface)
                .collect();
            if mates.is_empty() {
                return None;
            }
            let e = self.pull.get() * faces[from].outward;
            self.scene.inside(from)?.sought(e).find_map(|start| {
                let mut y = start;
                for _ in 0..HALVINGS {
                    let (at, to, found) = self.line_near(from, y, &mates)?;
                    if found.is_some() {
                        return found;
                    }
                    // The silhouette is under the middle of the chord.
                    let turn = shape.under(at + (to - at) * half)?;
                    y = at + (turn.at - at) * half;
                }
                None
            })
        })
    }

    /// **The line from the point of `from` under `y` to the next of the
    /// faces `to`'s surfaces**: where it leaves, where it comes to that
    /// surface, and the undercut where the two are one. `None` where the
    /// line leaves nothing there, or comes to none of them.
    #[allow(clippy::type_complexity)]
    fn line_near(
        &self,
        from: usize,
        y: Point3<T>,
        to: &[usize],
    ) -> Option<(Point3<T>, Point3<T>, Option<Undercut<T>>)> {
        let faces = self.scene.faces;
        let start = faces[from].shape.as_ref()?.under(y)?;
        let sine = self.outward(from, &start).dot(self.pull.get());
        if !sine.structure_positive() {
            return None;
        }
        let mut next = None;
        for &i in to {
            let shape = faces[i].shape.as_ref()?;
            let Some(met) = roots(shape, start.at, self.pull, self.scene.band) else {
                continue;
            };
            for gap in met {
                if !past(gap, self.scene.band) {
                    continue;
                }
                let end = start.at + self.pull.get() * gap;
                next.get_or_insert(end);
                let found = self.undercut_at((from, &start), (i, end), gap);
                if found.is_some() {
                    return Some((start.at, end, found));
                }
            }
        }
        next.map(|end| (start.at, end, None))
    }

    /// **The undercut from `start` on one face to `end`, `gap` along the
    /// line, on another**, where all that makes it one is shown.
    fn undercut_at(
        &self,
        (from, start): (usize, &Spot<T>),
        (to, end): (usize, Point3<T>),
        gap: T,
    ) -> Option<Undercut<T>> {
        let (faces, band) = (self.scene.faces, self.scene.band);
        let landed = faces[to].shape.as_ref()?.under(end)?;
        // The root is the surface's, to well under ε.
        if !within((landed.at - end).norm(), band) {
            return None;
        }
        let leaving = self.outward(from, start).dot(self.pull.get());
        let entering = -self.outward(to, &landed).dot(self.pull.get());
        if !entering.structure_positive() {
            return None;
        }
        let (start, room) = self.scene.inside(from)?.site(start.at)?;
        let (landed, beyond) = self.scene.inside(to)?.site(end)?;
        let half = gap * T::from_f64(0.5);
        let crossed =
            aside(&start, leaving, room.min(half)).min(aside(&landed, entering, beyond.min(half)));
        if !past(gap.min(crossed), band) {
            return None;
        }
        let air = self.scene.air_about(start.at + self.pull.get() * half);
        let reach = air.map_or(crossed, |air| crossed.min(air));
        if !past(reach, band) || !self.clear(start.at, gap, [from, to]) {
            return None;
        }
        Some(Undercut {
            leaves: faces[from].face,
            from: start.at,
            enters: faces[to].face,
            to: end,
            gap,
            reach,
        })
    }

    /// The outward normal of a face at a point of its surface.
    fn outward(&self, i: usize, spot: &Spot<T>) -> Vec3<T> {
        spot.normal * self.scene.faces[i].outward
    }

    /// **Whether the line from `start` to `gap` farther on meets nothing
    /// between**, and runs in the air: `ends` are the faces it starts and
    /// ends on.
    fn clear(&self, start: Point3<T>, gap: T, ends: [usize; 2]) -> bool {
        let (faces, band) = (self.scene.faces, self.scene.band);
        let line = Line {
            origin: start,
            dir: self.pull,
        };
        let shut = |i: usize| {
            let clear = self.scene.cover(i).is_some_and(|cover| {
                let (lo, hi) = cover.range_along(start, self.pull.get());
                let beside = cover.distance_range(&Site::Line(line)).0;
                [lo - gap, -hi, beside]
                    .into_iter()
                    .any(|apart| apart.structure_positive())
            });
            if clear {
                return false;
            }
            let Some(shape) = &faces[i].shape else {
                return true;
            };
            if misses(shape, start, self.pull, gap) {
                return false;
            }
            let Some(roots) = roots(shape, start, self.pull, band) else {
                return true;
            };
            // A surface's crossing within K·ε of the start or the end that
            // is on it is that one: it leans there by more than it can turn
            // back in so little.
            let on = |end: usize| faces[i].surface == faces[ends[end]].surface;
            let near = |x: T| (band.escalate_width().at::<T>() - x.abs()).structure_positive();
            let off = |root: T| {
                let x = start + self.pull.get() * root;
                // cover-reader: refuses — a crossing of the surface is off
                // the face only where it is decided out of it.
                placement_in_face(faces[i].body, faces[i].face, x, band)
                    == Some(crate::contain::FaceContainment::Out)
            };
            !roots.into_iter().all(|root| {
                (-root).structure_positive()
                    || (root - gap).structure_positive()
                    || (on(0) && near(root))
                    || (on(1) && near(root - gap))
                    || off(root)
            })
        };
        if (0..faces.len()).any(shut) {
            return false;
        }
        // Nothing between, so the middle stands for all of it.
        let body = faces[ends[0]].body;
        !self.scene.several || {
            let middle = start + self.pull.get() * (gap * T::from_f64(0.5));
            let read = settled(|| crate::point_in_solid(body, middle, band, self.scene.tol));
            read == Some(crate::SolidContainment::Out)
        }
    }
}

/// **How far aside a line can move, any way, and still cross the face where
/// it leans by `sine` or nearly**, going no more than `room` along the face
/// from `spot`: `room` is no more than the face goes on.
fn aside<T: geom_brep::ScalarLanes>(spot: &Spot<T>, sine: T, room: T) -> T {
    // Half way to a cone's axis the surface bends up to twice as much.
    let (room, bends) = match spot.ruling {
        Some((_, off)) => (room.min(off * T::from_f64(0.5)), spot.bends + spot.bends),
        None => (room, spot.bends),
    };
    let Some(long) = quotient(room * sine, sine + bends * room) else {
        return T::zero();
    };
    claimed(sine * long - T::from_f64(0.5) * bends * long.powi(2))
}

/// **The surface's equation along the line from `x`**: `c + b·t + a·t²` is
/// zero where they meet. `None` for a torus, whose is a quartic.
fn along<T: geom_brep::ScalarLanes>(shape: &Shape<T>, x: Point3<T>, d: Vec3<T>) -> Option<[T; 3]> {
    let two = T::from_f64(2.0);
    Some(match shape {
        Shape::Flat { origin, normal } => [(x - *origin).dot(*normal), d.dot(*normal), T::zero()],
        Shape::Ruled(ruled) => {
            let w = x - ruled.base;
            let (out, over) = (off_axis(ruled.axis, w), off_axis(ruled.axis, d));
            let (up, rise) = (w.dot(ruled.axis), d.dot(ruled.axis));
            let (cos, sin) = (ruled.cos.powi(2), ruled.sin.powi(2));
            [
                (out.norm_squared() - ruled.radius.powi(2)) * cos - up.powi(2) * sin,
                two * (out.dot(over) * cos - up * rise * sin),
                over.norm_squared() * cos - rise.powi(2) * sin,
            ]
        }
        Shape::Sphere { centre, radius } => {
            let w = x - *centre;
            [
                w.norm_squared() - radius.powi(2),
                two * w.dot(d),
                d.norm_squared(),
            ]
        }
        Shape::Ring { .. } => return None,
    })
}

/// Whether the line from `x` certainly comes to no point of the surface
/// for `long`: the equation does not move as far as it is from zero.
fn misses<T: geom_brep::ScalarLanes>(
    shape: &Shape<T>,
    x: Point3<T>,
    pull: UnitVec3<T>,
    long: T,
) -> bool {
    along(shape, x, pull.get()).is_some_and(|[c, b, a]| {
        (c.abs() - b.abs() * long - a.abs() * long.powi(2)).structure_positive()
    })
}

/// **Where the line from `x` along `pull` meets a whole surface**, each as
/// how far along; `None` where that is not certain.
fn roots<T: geom_brep::ScalarLanes>(
    shape: &Shape<T>,
    x: Point3<T>,
    pull: UnitVec3<T>,
    band: Band,
) -> Option<Vec<T>> {
    let half = T::from_f64(0.5);
    match shape {
        Shape::Ring {
            frame,
            major,
            minor,
        } => {
            let line = Line {
                origin: x,
                dir: pull,
            };
            let axis = Line {
                origin: frame.origin(),
                dir: frame.axis_unit(),
            };
            let read = settled(|| line_torus_roots(line, axis, *major, *minor, band))?;
            Some(match read {
                Roots::Certified(found) => found.roots().to_vec(),
                Roots::Miss => Vec::new(),
            })
        }
        Shape::Flat { .. } => {
            let [c, b, _] = along(shape, x, pull.get())?;
            Some(vec![-c * b * quotient(T::one(), b.powi(2))?])
        }
        Shape::Ruled(_) | Shape::Sphere { .. } => {
            let [c, b, a] = along(shape, x, pull.get())?;
            if !a.abs().structure_positive() {
                return None;
            }
            let inside = b.powi(2) - T::from_f64(4.0) * a * c;
            if (-inside).structure_positive() {
                return Some(Vec::new());
            }
            if !inside.structure_positive() {
                return None;
            }
            let root = inside.sqrt();
            // The two halves added where their signs agree, so that the
            // lesser root is not a difference.
            Some(if b.abs().structure_positive() {
                let sum = -(b + b.select_le_zero(-root, root)) * half;
                vec![sum / a, c / sum]
            } else {
                vec![(-b - root) * half / a, (root - b) * half / a]
            })
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// **Every line within [`aside`] of one crosses the surface within the
    /// room it was given, and leans the same way there**: read on a plane, a
    /// ball, a rod and cones, at every slant, by the crossing itself.
    #[test]
    fn a_line_moved_aside_still_crosses_nearby() {
        let origin = Point3::new(0.0, 0.0, 0.0);
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let ruled = |radius: f64, gamma: f64| {
            Shape::Ruled(crate::lean::Ruled {
                base: origin,
                axis,
                radius,
                sin: gamma.sin(),
                cos: gamma.cos(),
                cone: gamma > 0.0,
            })
        };
        let shapes = [
            Shape::Flat {
                origin,
                normal: axis,
            },
            Shape::Sphere {
                centre: origin,
                radius: 1.0,
            },
            ruled(1.0, 0.0),
            ruled(0.0, 0.05),
            ruled(0.0, 0.7),
            ruled(0.0, 1.4),
        ];
        let band = Band::linear(Tol::witness()).unwrap();
        let turns = |n: u32| {
            (0..n).map(move |k| core::f64::consts::TAU * (f64::from(k) + 0.3) / f64::from(n))
        };
        let mut read = 0;
        for shape in &shapes {
            let spot = shape.under(Point3::new(0.8, 0.1, 0.6)).unwrap();
            let [u, v] = {
                let u = direction(off_axis(spot.normal, axis + Vec3::new(1.0, 0.0, 0.0))).unwrap();
                [u, spot.normal.cross(u)]
            };
            for sine in [0.01_f64, 0.1, 0.5, 0.9, 1.0] {
                for way in turns(12) {
                    let level = (1.0 - sine * sine).max(0.0).sqrt();
                    let pull = spot.normal * sine + (u * way.cos() + v * way.sin()) * level;
                    let pull = UnitVec3::squared(pull);
                    let [a, b] = {
                        let a = direction(off_axis(pull.get(), u + v * 0.3 + spot.normal * 0.1));
                        let a = a.unwrap();
                        [a, pull.get().cross(a)]
                    };
                    for room in [1e-3, 0.1, 1.0, 10.0] {
                        let by = aside(&spot, sine, room) * 0.999;
                        assert!(by > 0.0);
                        for turn in turns(12) {
                            let x = spot.at + (a * turn.cos() + b * turn.sin()) * by;
                            let met = roots(shape, x, pull, band).unwrap();
                            let crossed = met.into_iter().any(|t| {
                                let end = x + pull.get() * t;
                                let there = shape.under(end).unwrap();
                                (end - spot.at).norm() <= room && there.normal.dot(pull.get()) > 0.0
                            });
                            assert!(crossed, "{sine} {way} {room} {turn}: {by}");
                            read += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(read, 6 * 5 * 12 * 4 * 12);
    }
}
