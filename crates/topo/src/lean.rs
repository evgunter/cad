//! **Which way a face leans against a pull direction** ([`face_lean`]):
//! the measure behind the selector that picks a mould's walls
//! (`docs/SELECT-DESIGN.md` §1, "Which way a face leans").
//!
//! # The run
//!
//! Where a face's outward normal `n` has the sine `s = n·p` against the
//! pull `p`, the face climbs steepest along `t = p − s·n`, and a step `dl`
//! that way moves it `s·dl` sideways, square to the pull. **A face's run
//! one way is the farthest that any one of its steepest lines moves
//! sideways while it leans that way**: the greatest `∫ s dl` over the
//! part of one line that is on the face and has `s > 0`. A hole that the
//! line crosses counts for nothing.
//!
//! It is a length on the face that a rule could measure: along a steepest
//! line, how far sideways it went. On a plane it is the sine times the
//! longest steepest line in the face, at every steepness. A face's width
//! is no part of it, since only one line is followed at a time. On a
//! curved face `s` falls to zero at the silhouette, and what a line runs
//! past it is of second order.
//!
//! # The two bounds
//!
//! It is the face that is read, never its surface past the face, and
//! where its stored boundary puts it. Both bounds are of the one length
//! above, each is continuous in the face and the pull, and none is chosen
//! by a sign that a reading could sit on: a region or a point that
//! nothing bounds gives the trivial bound, zero from below. The caller
//! decides, and what the two do not agree on is undecided.
//!
//! **From below** ([`Below`]), at points decided to lie inside the face.
//! No boundary edge comes nearer such a point than its clearance, so the
//! steepest line through it stays on the face for that length each way,
//! and over it the sine falls no faster than the surface bends. On a
//! plane it is straight, and is followed to the first edge it meets.
//! Points are
//! sought only while one more could change what is decided: none where the
//! bound from above is within ε, and no more once one runs past the band.
//!
//! **From above** ([`run_above`]), the greatest sine on the face times
//! the longest its steepest line can be, or the displacement at which the
//! sine must have bent to zero, whichever is less.

use std::collections::BTreeSet;

use geom::cover::{Cover, ParamWindow, Site};
use geom::{Curve3, Frame, Surface, SurfaceKind};
use geom_core::{Band, Point3, Real, UnitVec3, Vec3, is_finite_length};

use crate::body::Body;
use crate::cover::{
    FaceUncovered, edge_cover, face_cover, face_support_along, inside_face, outer_bounds,
    torus_face_normals,
};
use crate::entity::{EdgeKey, FaceKey};
use crate::live::FaceView;

/// How many equal pieces of its parameter a boundary edge is read over
/// for the greatest sine on it.
// work-bound: unspendable — every piece is read, and how loose the greatest sine is turns on how many
const PIECES: u32 = 8;

/// About how many points of the boundary the points inside a face are
/// sought from.
///
/// The points at one count are not among those at another, so more of them can
/// lower the bound from below, and a face told to lean at one count can be
/// left in the band at another.
// work-bound: construction — the points inside the face are others, and the bound read at them can be lower as well as higher
const RIM: usize = 16;

/// How many balls of clearance a ruling is followed through each way.
///
/// The farthest that any of them reached is kept, and the bound from below is
/// read at that length. On a cone it can fall as the length grows, so more
/// balls can lower it, and a face told to lean at one count can be left in
/// the band at another.
// work-bound: construction — the length that the bound is read at is another, and the bound can be lower there as well as higher
const BALLS: u32 = 8;

/// A number bounded from both sides.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bracket<T> {
    /// No more than it.
    pub below: T,
    /// No less than it.
    pub above: T,
}

/// **A face's run one way** (the module's "The run"), in metres. Zero is a
/// face that nowhere leans that way, and the bound from below is no nearer
/// to it than the band needs.
pub type LeanRun<T> = Bracket<T>;

/// **How a face leans against a pull**, each way. A face can run both
/// ways, as a rod lying across the pull does.
#[derive(Clone, Copy, Debug)]
pub struct FaceLean<T> {
    /// Where its outward normal leans with the pull, so the face shows to
    /// whoever looks back along it.
    pub with: LeanRun<T>,
    /// Where its outward normal leans against the pull.
    pub against: LeanRun<T>,
}

/// Why a face's lean was not read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LeanUnread {
    /// The face does not resolve, or has no surface.
    NoSurface,
    /// Nothing here bounds the normal of a face on this kind of surface.
    Kind(SurfaceKind),
    /// The region the face occupies is not bounded.
    Uncovered(FaceUncovered),
}

impl core::fmt::Display for LeanUnread {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoSurface => f.write_str("the face does not resolve to a surface"),
            Self::Kind(kind) => write!(
                f,
                "which way a face on a {} surface leans is not bounded",
                kind.name()
            ),
            Self::Uncovered(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for LeanUnread {}

/// **How `face` leans against `pull`**, by its outward (material) normal.
///
/// # Errors
///
/// [`LeanUnread`]: a spheroid, spindle or spline face, whose normal
/// nothing here bounds, and a face with no cover.
///
/// # Panics
///
/// As [`face_cover`].
pub fn face_lean<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    pull: UnitVec3<T>,
    band: Band,
) -> Result<FaceLean<T>, LeanUnread> {
    let view = body.face(face).ok_or(LeanUnread::NoSurface)?;
    let surface = view.surface().map_err(|_| LeanUnread::NoSurface)?;
    let shape = Shape::of(surface).ok_or(LeanUnread::Kind(surface.kind()))?;
    // cover-reader: refuses — the face's cover bounds its rise and its
    // width from above, and a looser one only widens the bound from above,
    // which leaves more undecided.
    let cover = face_cover(body, face, band).map_err(LeanUnread::Uncovered)?;
    // The readings below take the normal the face's sense is told
    // against, which on a cone points off its axis on either nappe, so the
    // pull is turned where the material is on that normal's side.
    let with = if view.sense().same_sense() {
        pull.get()
    } else {
        -pull.get()
    };
    let below = Below::new(body, view, &shape, &cover, band);
    let one_way = |e: Vec3<T>| {
        let above = run_above(body, view, &shape, &cover, &below.rim, e, band);
        let below = below.run(e, above);
        // Two roundings of one length may cross, and the face runs no less
        // than what bounds it from below.
        Bracket {
            below,
            above: above.max(below),
        }
    };
    Ok(FaceLean {
        with: one_way(with),
        against: one_way(-with),
    })
}

/// `v`'s part off the unit `axis`, as a double cross product: `v` less
/// its part along the axis would cancel where the two are near parallel.
/// What it returns is square to `axis` whatever `v` is, though of a `v`
/// along the axis which way it goes there is rounding.
///
/// **The second product is no noise**, as it would be of a first one that
/// went along the axis `a`: rounding can't turn `w = v × a` that way.
/// Rounding keeps order, so `w.x > 0` only where truly `v.y·a.z > v.z·a.y`,
/// and so for `y` and `z`. Along an axis with every part above zero, all
/// three would say `v.y/a.y > v.z/a.z > v.x/a.x > v.y/a.y`, and against it
/// or with other signs the same with the order or a sign turned over. Where
/// a part of the axis is near zero, that part of what `w` has along the axis
/// is as much smaller.
pub(crate) fn off_axis<T: Real>(axis: Vec3<T>, v: Vec3<T>) -> Vec3<T> {
    axis.cross(v.cross(axis))
}

/// The least of the bounds that are numbers. A bound whose quotient has
/// no value here says nothing.
fn least<T: Real>(always: T, others: impl IntoIterator<Item = Option<T>>) -> T {
    others
        .into_iter()
        .flatten()
        .filter(|x| is_finite_length(*x))
        .fold(always, T::min)
}

/// `of / over` where `over` is above zero whatever it stands for, and
/// `None` where it may not be: a bound with no such quotient is one that
/// says nothing, at every scalar.
pub(crate) fn quotient<T: geom_brep::ScalarLanes>(of: T, over: T) -> Option<T> {
    over.structure_positive().then(|| of / over)
}

/// The direction of `v`, where it is certain to have one.
pub(crate) fn direction<T: geom_brep::ScalarLanes>(v: Vec3<T>) -> Option<Vec3<T>> {
    quotient(T::one(), v.norm()).map(|by| v * by)
}

/// **A direction square to a unit axis**, and the one a quarter turn on
/// about it. Only [`Self::of`] makes one, so that nothing else has to hold
/// that the two are square to it: one cross product of a unit axis with a
/// `way` along it is rounding, and made a unit it points along the axis as
/// soon as anywhere else.
#[derive(Clone, Copy)]
pub(crate) struct Square<T: Real> {
    along: Vec3<T>,
    aside: Vec3<T>,
}

impl<T: geom_brep::ScalarLanes> Square<T> {
    /// **The part of `way` square to `axis`**; `None` where there may be
    /// none. It is square to the axis whatever `way` is, rounded as both
    /// products are ([`off_axis`]). Of a `way` that is along the axis but for
    /// rounding, which way it goes there is no reading of `way`: whoever uses
    /// it proposes a direction, and proves by it what holds of every
    /// direction square to the axis.
    pub(crate) fn of(axis: Vec3<T>, way: Vec3<T>) -> Option<Self> {
        let along = direction(off_axis(axis, way))?;
        Some(Self {
            along,
            aside: axis.cross(along),
        })
    }

    /// The way that `way` goes, seen along the axis.
    pub(crate) fn along(self) -> Vec3<T> {
        self.along
    }

    /// `axis × along`: square to the axis and to `way`.
    pub(crate) fn aside(self) -> Vec3<T> {
        self.aside
    }
}

/// `x` where it is a number, else zero: the bound from below that says
/// nothing.
pub(crate) fn claimed<T: Real>(x: T) -> T {
    if is_finite_length(x) { x } else { T::zero() }
}

/// **The surfaces a lean is read on**, by how their normals turn.
pub(crate) enum Shape<T: Real> {
    /// One normal.
    Flat { origin: Point3<T>, normal: Vec3<T> },
    /// A cylinder or a cone: the normal keeps along a ruling.
    Ruled(Ruled<T>),
    /// A sphere: the normal is along the radius.
    Sphere { centre: Point3<T>, radius: T },
    /// A torus, whose normal at a chart point is the unit sphere's there.
    Ring { frame: Frame<T>, major: T, minor: T },
}

/// A cylinder, or a cone about its apex: `radius` from the axis at `base`,
/// and `tan` more of it a metre along the axis either way.
pub(crate) struct Ruled<T: Real> {
    pub(crate) base: Point3<T>,
    pub(crate) axis: Vec3<T>,
    pub(crate) radius: T,
    pub(crate) sin: T,
    pub(crate) cos: T,
    /// Whether it has two nappes, that lean along the axis either way.
    pub(crate) cone: bool,
}

/// A point of a surface, and what the surface does there.
#[derive(Clone, Copy)]
pub(crate) struct Spot<T: Real> {
    pub(crate) at: Point3<T>,
    /// The normal that a face's sense is told against.
    pub(crate) normal: Vec3<T>,
    /// The ruling through it, and its distance from the axis.
    pub(crate) ruling: Option<(Vec3<T>, T)>,
    /// The most the surface bends any way at it, one over a length.
    pub(crate) bends: T,
}

impl<T: geom_brep::ScalarLanes> Shape<T> {
    /// `None` on a kind that [`face_lean`] refuses.
    pub(crate) fn of(surface: &Surface<T>) -> Option<Self> {
        Some(match surface {
            Surface::Plane { frame } => Self::Flat {
                origin: frame.origin(),
                normal: frame.axis(),
            },
            Surface::Cylinder { frame, radius } => Self::Ruled(Ruled {
                base: frame.origin(),
                axis: frame.axis(),
                radius: radius.get(),
                sin: T::zero(),
                cos: T::one(),
                cone: false,
            }),
            Surface::Cone(held_cone) => {
                let (sin, cos) = held_cone.slope().sin_cos();
                Self::Ruled(Ruled {
                    base: held_cone.apex(),
                    axis: held_cone.axis(),
                    radius: T::zero(),
                    sin,
                    cos,
                    cone: true,
                })
            }
            Surface::Sphere { frame, radius } => Self::Sphere {
                centre: frame.origin(),
                radius: radius.get(),
            },
            Surface::Torus { frame, ring } => Self::Ring {
                frame: *frame,
                major: ring.major_radius(),
                minor: ring.minor_radius(),
            },
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => return None,
        })
    }

    /// The point of the surface under `y`, a point beside it. `None` where
    /// nothing says which it is, as on the axis.
    pub(crate) fn under(&self, y: Point3<T>) -> Option<Spot<T>> {
        Some(match self {
            Self::Flat { origin, normal } => Spot {
                at: y - *normal * (y - *origin).dot(*normal),
                normal: *normal,
                ruling: None,
                bends: T::zero(),
            },
            Self::Ruled(ruled) => {
                let from = y - ruled.base;
                let out = direction(off_axis(ruled.axis, from))?;
                // The nappe `y` is beside.
                let up = if ruled.cone {
                    (from.dot(ruled.axis)).select_le_zero(-T::one(), T::one())
                } else {
                    T::one()
                };
                let along = out * ruled.sin + ruled.axis * (ruled.cos * up);
                let foot = out * ruled.radius;
                let run = (from - foot).dot(along);
                let off = ruled.radius + run * ruled.sin;
                Spot {
                    at: ruled.base + foot + along * run,
                    normal: out * ruled.cos - ruled.axis * (ruled.sin * up),
                    ruling: Some((along, off)),
                    bends: quotient(ruled.cos, off)?,
                }
            }
            Self::Sphere { centre, radius } => {
                let normal = direction(y - *centre)?;
                Spot {
                    at: *centre + normal * *radius,
                    normal,
                    ruling: None,
                    bends: T::one() / *radius,
                }
            }
            Self::Ring {
                frame,
                major,
                minor,
            } => {
                let out = direction(off_axis(frame.axis(), y - frame.origin()))?;
                let spine = frame.origin() + out * *major;
                // In the plane of the axis, which what is left of a `y` on the
                // spine is not.
                let off = y - spine;
                let axis = frame.axis();
                let normal = direction(out * off.dot(out) + axis * off.dot(axis))?;
                Spot {
                    at: spine + normal * *minor,
                    normal,
                    ruling: None,
                    // Its tube, or the inside of its hole.
                    bends: T::one() / minor.min(*major - *minor),
                }
            }
        })
    }
}

/// **How a ruled surface stands to a direction `e`**. With `β` the angle
/// from the axis to `e` and `γ` the half-angle, the steepest line at
/// azimuth `φ` from `e` climbs along the ruling by
/// `e·g = ±cos β cos γ + sin β sin γ cos φ` and goes round the axis by
/// `sin β sin φ`.
struct Slant<T> {
    /// `sin β`.
    round: T,
    /// `|cos β|·cos γ − sin β·sin γ`, or zero: the least `|e·g|`, where no
    /// steepest line turns back along the rulings.
    climb: T,
    /// The greatest square of the part of a steepest line's direction that
    /// goes round the axis: `sin²β / (sin²β + climb²)`.
    turning: T,
}

impl<T: geom_brep::ScalarLanes> Ruled<T> {
    fn slant(&self, e: Vec3<T>) -> Slant<T> {
        let round = off_axis(self.axis, e).norm();
        let climb = (e.dot(self.axis).abs() * self.cos - round * self.sin).max(T::zero());
        Slant {
            round,
            climb,
            turning: round.powi(2) / (round.powi(2) + climb.powi(2)),
        }
    }

    /// **As [`Self::slant`], over the part that leans along `e`** of the
    /// nappe that `spot` is on, where `ruling` runs through it.
    ///
    /// The sine there is `cos γ·(o·e) + (n·a)(a·e)`, with `o` the way out
    /// from the axis `a`, so it is no less than zero only where `o·e` is
    /// at least `-(n·a)(a·e)/cos γ`. What a line runs is read no farther
    /// than its sine stays above zero, so this holds over all of it.
    fn slant_leaning(&self, e: Vec3<T>, spot: &Spot<T>, ruling: Vec3<T>) -> Slant<T> {
        let round = off_axis(self.axis, e).norm();
        let up = e.dot(self.axis);
        let least = (-spot.normal.dot(self.axis) * up / self.cos).max(-round);
        let climb = |out: T| out * self.sin + ruling.dot(self.axis) * up;
        let climb = climb(least).max(-climb(round)).max(T::zero());
        let aside = (round.powi(2) - least.max(T::zero()).powi(2)).max(T::zero());
        Slant {
            round: aside.sqrt(),
            climb,
            turning: quotient(aside, aside + climb.powi(2)).unwrap_or(T::one()),
        }
    }

    /// A line `long` from a point `off` the axis, and the most the surface
    /// bends over it: no nearer the axis than straight along the ruling.
    fn whole(&self, off: T, long: T) -> Option<(T, T)> {
        quotient(self.cos, off - self.sin * long).map(|bends| (long, bends))
    }

    /// As [`Self::whole`], with the line cut so short that it keeps off an
    /// apex however long it was: to `off / (off + sin γ·long)` of itself,
    /// which leaves it `off²/(off + sin γ·long)` or farther from the axis.
    fn short(&self, off: T, long: T) -> Option<(T, T)> {
        let wide = off + self.sin * long;
        quotient(long * off, wide).zip(quotient(self.cos * wide, off.powi(2)))
    }

    /// The nearest to the axis and the farthest from it that a point
    /// between the heights `lo` and `hi` over the base is.
    fn off_between(&self, (lo, hi): (T, T)) -> (T, T) {
        let slope = self.sin / self.cos;
        let near = lo.max(-hi).max(T::zero());
        (
            self.radius + near * slope,
            self.radius + hi.max(-lo) * slope,
        )
    }
}

/// An edge of the boundary.
struct Side<T: Real> {
    key: EdgeKey,
    cover: Cover<T>,
    /// The ball that holds the cover.
    ball: (Point3<T>, T),
    /// Its ends, where it is straight.
    ends: Option<[Point3<T>; 2]>,
    /// Which side of it a plane's face is on.
    inner: Option<Inner<T>>,
}

/// **Which side of an edge a plane's face is on.**
enum Inner<T: Real> {
    /// Of a line through `at`, the side that `way` goes to.
    Line { at: Point3<T>, way: Vec3<T> },
    /// Of a circle, the inside or the outside.
    Circle { centre: Point3<T>, inside: bool },
}

impl<T: geom_brep::ScalarLanes> Inner<T> {
    /// Beside `curve`, which a face with the outward normal `outward` on its
    /// left goes along where `forward`. `None` on any other carrier.
    fn of(curve: &Curve3<T>, outward: Vec3<T>, forward: bool) -> Option<Self> {
        let sign = if forward { T::one() } else { -T::one() };
        match curve {
            Curve3::Line(line) => Some(Self::Line {
                at: line.origin,
                way: outward.cross(line.dir.get()) * sign,
            }),
            Curve3::Circle(circle) => {
                let round = circle.axis().dot(outward) * sign;
                Some(Self::Circle {
                    // Half way between two points half a turn apart.
                    centre: curve.eval(T::zero()).mid(curve.eval(T::pi())),
                    inside: round.structure_positive(),
                })
            }
            _ => None,
        }
    }

    /// Whether `x`, a point of the plane, is on the other side of the edge
    /// that `cover` holds.
    fn leaves_out(&self, x: Point3<T>, cover: &Cover<T>) -> bool {
        let past = match self {
            Self::Line { at, way } => (*at - x).dot(*way),
            Self::Circle { centre, inside } => {
                let off = (x - *centre).norm();
                let (least, most) = cover.distance_range(&Site::Point(*centre));
                if *inside { off - most } else { least - off }
            }
        };
        past.structure_positive()
    }
}

/// **No more than the distance from `x` to the nearest of `sides`**; `None`
/// where there is none. An edge whose ball stands farther off than one
/// already read is no nearer, and its cover is not asked: a plate's face has
/// an edge for every hole.
fn nearest<'s, T: geom_brep::ScalarLanes>(
    x: Point3<T>,
    sides: impl IntoIterator<Item = &'s Side<T>>,
) -> Option<T> {
    sides.into_iter().fold(None, |best: Option<T>, side| {
        let (middle, radius) = side.ball;
        let farther = |best: &T| ((x - middle).norm() - radius - *best).structure_positive();
        if best.as_ref().is_some_and(farther) {
            return best;
        }
        let near = side.cover.distance_range(&Site::Point(x)).0;
        Some(best.map_or(near, |best| best.min(near)))
    })
}

/// A point of the boundary.
struct Rim<T: Real> {
    spot: Spot<T>,
    /// Along the surface, square to its edge.
    inward: Vec3<T>,
    /// The edge it is on, by its place in [`Below::edges`].
    edge: usize,
}

/// **The bound from below**, at points inside the face.
pub(crate) struct Below<'a, T: Real> {
    body: &'a Body<T>,
    face: FaceKey,
    shape: &'a Shape<T>,
    band: Band,
    /// The boundary edges, or none where one of them could be anywhere.
    edges: Vec<Side<T>>,
    /// Points round the boundary, in its order.
    rim: Vec<Rim<T>>,
    /// The boundary's corners.
    corners: Vec<Spot<T>>,
    /// The middle of the face's cover.
    middle: Point3<T>,
}

impl<'a, T: geom_brep::ScalarLanes> Below<'a, T> {
    pub(crate) fn new(
        body: &'a Body<T>,
        view: FaceView<'_, T>,
        shape: &'a Shape<T>,
        cover: &Cover<T>,
        band: Band,
    ) -> Self {
        let (middle, _) = cover.ball();
        let mut below = Self {
            body,
            face: view.key(),
            shape,
            band,
            edges: Vec::new(),
            rim: Vec::new(),
            corners: Vec::new(),
            middle,
        };
        let mut curves = Vec::new();
        let mut edges = Vec::new();
        let mut keys = BTreeSet::new();
        for member in view.edges() {
            // A closed face's seam bounds it twice, and is one edge.
            if !keys.insert(member.edge) {
                let twice = edges
                    .iter_mut()
                    .find(|side: &&mut Side<T>| side.key == member.edge);
                if let Some(twice) = twice {
                    twice.inner = None;
                }
                continue;
            }
            let edge = body.proven_edge(member.edge);
            // cover-reader: refuses — an edge's cover bounds how near the
            // edge comes, and a looser one leaves more undecided.
            let (Some(curve), Ok(cover)) = (edge.certified(), edge_cover(body, edge.key())) else {
                // Beside an edge that could be anywhere no point is clear.
                return below;
            };
            let straight = matches!(curve.carrier(), Curve3::Line(_));
            let (t0, t1) = curve.params();
            let ends = straight.then(|| [t0, t1].map(|t| curve.carrier().eval(t)));
            let forward = edge.record().he_plus == member.half;
            let inner = match shape {
                Shape::Flat { normal, .. } => {
                    let sign = if view.sense().same_sense() {
                        T::one()
                    } else {
                        -T::one()
                    };
                    Inner::of(curve.carrier(), *normal * sign, forward)
                }
                _ => None,
            };
            curves.push(curve);
            edges.push(Side {
                inner,
                key: member.edge,
                ball: cover.ball(),
                cover,
                ends,
            });
        }
        below.edges = edges;
        let each = (RIM / curves.len().max(1)).max(1);
        let every = curves.len().div_ceil(RIM).max(1);
        for (edge, curve) in curves.iter().enumerate().step_by(every) {
            let (t0, t1) = curve.params();
            let ends = [t0, t1].map(|t| shape.under(curve.carrier().eval(t)));
            below.corners.extend(ends.into_iter().flatten());
            for i in 0..each {
                let t = T::station(t0, t1, 2 * i + 1, 2 * each);
                let (at, along) = curve.carrier().ders1(t);
                let Some(spot) = shape.under(at) else {
                    continue;
                };
                if let Some(square) = Square::of(spot.normal, along) {
                    let inward = square.aside();
                    below.rim.push(Rim { spot, inward, edge });
                }
            }
        }
        below
    }

    /// No more than the distance from `rim` to any other edge, or its own
    /// edge's size where that is the only one.
    fn room(&self, rim: &Rim<T>) -> T {
        let others = (self.edges.iter().enumerate())
            .filter(|(edge, _)| *edge != rim.edge)
            .map(|(_, side)| side);
        let (_, size) = self.edges[rim.edge].ball;
        nearest(rim.spot.at, others).map_or(size, |near| near.min(size))
    }

    /// **Where points inside the face are sought for the lean along `e`**:
    /// halfway across the face between points round its boundary, at a
    /// sphere's crest, on the ruling of a cylinder or a cone that leans the
    /// most, abreast of the face's middle, and in from each corner and off each
    /// edge halfway to where the sine has bent to zero, since what leans may be
    /// a sliver at the corner or a strip along the edge.
    pub(crate) fn sought(&self, e: Vec3<T>) -> impl Iterator<Item = Point3<T>> {
        let half = T::from_f64(0.5);
        let count = self.rim.len();
        let across = [count / 2, count / 4].into_iter().flat_map(move |across| {
            (0..count).map(move |i| {
                let at = self.rim[i].spot.at;
                at + (self.rim[(i + across) % count].spot.at - at) * half
            })
        });
        let crest = match self.shape {
            Shape::Sphere { centre, radius } => Some(*centre + e * *radius),
            Shape::Ruled(ruled) => direction(off_axis(ruled.axis, e)).map(|out| {
                let height = (self.middle - ruled.base).dot(ruled.axis);
                let (_, off) = ruled.off_between((height, height));
                ruled.base + ruled.axis * height + out * off
            }),
            Shape::Flat { .. } | Shape::Ring { .. } => None,
        };
        let leaning = move |spot: &Spot<T>| {
            let sine = spot.normal.dot(e);
            (!(-sine).structure_positive()).then(|| sine.max(T::zero()))
        };
        let off_corners = self.corners.iter().filter_map(move |spot| {
            let sine = leaning(spot)?;
            let way = self.middle - spot.at;
            let part = quotient(sine, sine + T::from_f64(2.0) * spot.bends * way.norm())?;
            Some(spot.at + way * part)
        });
        let off_edges = self.rim.iter().flat_map(move |rim| {
            // No strip along the edge leans here where the edge does not.
            let strip = leaning(&rim.spot).and_then(|sine| {
                let room = self.room(rim);
                quotient(room * sine, sine + (room + room) * rim.spot.bends)
            });
            strip
                .into_iter()
                .flat_map(|off| [off, -off])
                .map(|off| rim.spot.at + rim.inward * off)
        });
        across.chain(crest).chain(off_corners).chain(off_edges)
    }

    /// The point of the surface under `y` with its clearance, where it is
    /// decided inside the face.
    pub(crate) fn site(&self, y: Point3<T>) -> Option<(Spot<T>, T)> {
        let spot = self.shape.under(y)?;
        self.holds(spot.at).then(|| {
            let clear = self.clearance(spot.at);
            (spot, clear)
        })
    }

    /// Whether `x`, a point of the surface, is decided inside the face.
    pub(crate) fn holds(&self, x: Point3<T>) -> bool {
        // cover-reader: refuses — a point that is not decided inside is no
        // site, and a bound from below with fewer sites is lower.
        is_finite(x) && !self.leaves_out(x) && inside_face(self.body, self.face, x, self.band)
    }

    /// **Whether a plane's face is on the other side of the edge nearest to
    /// `x`**, which is then outside it: a sort that costs a distance an edge
    /// and settles nothing, before what walks the whole boundary. Of edges as
    /// near as the nearest, as at a corner, one that holds `x` is enough.
    fn leaves_out(&self, x: Point3<T>) -> bool {
        let Some(near) = nearest(x, &self.edges) else {
            return false;
        };
        let near = near * T::from_f64(1.000_001);
        let nearest = self.edges.iter().filter(|side| {
            let (middle, radius) = side.ball;
            let farther = |far: T| (far - near).structure_positive();
            !farther((x - middle).norm() - radius)
                && !farther(side.cover.distance_range(&Site::Point(x)).0)
        });
        nearest
            .map(|side| {
                let inner = side.inner.as_ref();
                inner.is_some_and(|inner| inner.leaves_out(x, &side.cover))
            })
            .reduce(|a, b| a && b)
            .unwrap_or(false)
    }

    /// No more than the distance from `x`, on the edge `on`, to any other
    /// edge of the face, or that edge's size where it is the only one.
    pub(crate) fn room_off(&self, on: EdgeKey, x: Point3<T>) -> T {
        let own = self.edges.iter().find(|side| side.key == on);
        nearest(x, self.edges.iter().filter(|side| side.key != on))
            .or_else(|| own.map(|side| side.ball.1))
            .map_or(T::zero(), claimed)
    }

    /// No more than the distance from `x` to the face's boundary.
    pub(crate) fn clearance(&self, x: Point3<T>) -> T {
        nearest(x, &self.edges).map_or(T::zero(), claimed)
    }

    /// **How far the face runs leaning along `e`, from below**, where it
    /// runs no more than `above`, as closely as the band needs.
    fn run(&self, e: Vec3<T>, above: T) -> T {
        let mut most = T::zero();
        if (self.band.zero_width().at::<T>() - above).structure_positive() {
            return most;
        }
        let enough = self.band.escalate_width().at::<T>();
        for y in self.sought(e) {
            if let Some((spot, clear)) = self.site(y) {
                most = most.max(self.through(&spot, clear, e));
            }
            if (most - enough).structure_positive() {
                break;
            }
        }
        most
    }

    /// **What the steepest line through `spot` runs leaning along `e`,
    /// from below.** `spot` is inside the face, with no edge nearer than
    /// `clear`.
    fn through(&self, spot: &Spot<T>, clear: T, e: Vec3<T>) -> T {
        let sine = spot.normal.dot(e);
        let leaning = sine.max(T::zero());
        match (self.shape, spot.ruling) {
            (Shape::Flat { .. }, _) => {
                // The steepest line itself. A face square to the pull has
                // none, and every line through the point serves.
                let long = direction(off_axis(spot.normal, e)).map_or(clear + clear, |along| {
                    self.straight(spot, clear, along) + self.straight(spot, clear, -along)
                });
                leaning * long
            }
            (Shape::Ruled(ruled), Some((ruling, off))) => {
                let slant = ruled.slant_leaning(e, spot, ruling);
                let [whole, short] = self.ruled_arms(ruled, &slant, (spot, clear), (ruling, off));
                both_ways(sine, whole).max(both_ways(sine, short))
            }
            _ => both_ways(sine, [(clear, spot.bends); 2]),
        }
    }

    /// How far a plane's face goes from `spot`, inside it, straight `along`,
    /// from below: past its clearance or to the first edge.
    fn straight(&self, spot: &Spot<T>, clear: T, along: Vec3<T>) -> T {
        self.along(spot.at, along, clear, |_| Some(T::one()))
            .max(self.crossing(spot, along))
    }

    /// **How far the steepest line through `spot` stays on the face each
    /// way**, and the most that its lean turns over a metre of that, for a
    /// cylinder or a cone: read twice, by [`Ruled::whole`] and by
    /// [`Ruled::short`].
    fn ruled_arms(
        &self,
        ruled: &Ruled<T>,
        slant: &Slant<T>,
        (spot, clear): (&Spot<T>, T),
        (ruling, off): (Vec3<T>, T),
    ) -> [[(T, T); 2]; 2] {
        let &Slant {
            round,
            climb,
            turning,
        } = slant;
        let reach = |ruling| {
            self.along(spot.at, ruling, clear, |advanced| {
                // The steepest line leaves the ruling by at most
                // `round/climb` a metre of it, and as the rulings
                // part so do the two.
                let part = T::one() + ruled.sin * quotient(advanced, off)?;
                quotient(climb, climb + round * part)
            })
        };
        let ways = [reach(ruling), reach(-ruling)];
        // `turning` of the way, the line goes round the axis.
        let bent = |arm: Option<(T, T)>| {
            arm.map_or((T::zero(), T::zero()), |(long, most)| {
                (long, turning * most)
            })
        };
        [
            ways.map(|long| bent(ruled.whole(off, long))),
            ways.map(|long| bent(ruled.short(off, long))),
        ]
    }

    /// **How far the steepest line through `spot` stays on the face each
    /// way, whichever way the face leans along it**, and the most that its
    /// lean turns over a metre of that: readings that each hold. `spot` is
    /// inside the face, with no edge nearer than `clear`, and its normal is
    /// off `e`.
    pub(crate) fn steepest_arms(&self, spot: &Spot<T>, clear: T, e: Vec3<T>) -> [[(T, T); 2]; 2] {
        match (self.shape, spot.ruling) {
            (Shape::Flat { .. }, _) => {
                let arms = direction(off_axis(spot.normal, e)).map_or([clear; 2], |along| {
                    [along, -along].map(|along| self.straight(spot, clear, along))
                });
                [arms.map(|long| (long, T::zero())); 2]
            }
            (Shape::Ruled(ruled), Some(ruling)) => {
                self.ruled_arms(ruled, &ruled.slant(e), (spot, clear), ruling)
            }
            _ => [[(clear, spot.bends); 2]; 2],
        }
    }

    /// Points round the face's boundary, and its corners.
    pub(crate) fn boundary(&self) -> impl Iterator<Item = &Spot<T>> {
        self.corners
            .iter()
            .chain(self.rim.iter().map(|rim| &rim.spot))
    }

    /// The longest that a steepest line of the face can be ([`longest`]).
    pub(crate) fn longest(&self, cover: &Cover<T>, e: Vec3<T>) -> T {
        longest(self.shape, cover, &self.rim, e)
    }

    /// **How far a plane's face goes from `spot`, inside it, straight
    /// `along`**, from below: to the first edge that comes within ε of the
    /// line, so that a line through a corner is stopped there by whichever
    /// of its two edges a rounding leaves it on. A curved edge stops it
    /// where the edge's cover begins.
    fn crossing(&self, spot: &Spot<T>, along: Vec3<T>) -> T {
        let beside = spot.normal.cross(along);
        let near = self.band.zero_width().at::<T>();
        let stops = self.edges.iter().filter_map(|side| {
            let ((ahead, last), (left, right)) = match side.ends {
                Some([a, b]) => {
                    let [u, v] = [along, beside].map(|way| [a, b].map(|x| (x - spot.at).dot(way)));
                    let (least, most) = (u[0].min(u[1]), u[0].max(u[1]));
                    // Where the edge crosses the line, and how far along it
                    // the edge goes on within `near` of it.
                    let across = v[1] - v[0];
                    let crossed = quotient(T::one(), across.abs()).map(|by| {
                        let slope = (u[1] - u[0]) * across * by.powi(2);
                        let at = u[0] - v[0] * slope;
                        let aside = slope.abs() * near;
                        ((at - aside).max(least), (at + aside).min(most))
                    });
                    let within = crossed.unwrap_or((least, most));
                    (within, (v[0].min(v[1]), v[0].max(v[1])))
                }
                None => {
                    let [u, v] = [along, beside].map(|way| side.cover.range_along(spot.at, way));
                    (u, v)
                }
            };
            let missed = [left - near, -right - near, -last]
                .into_iter()
                .any(|clear| clear.structure_positive());
            (!missed).then_some(ahead)
        });
        stops
            .reduce(T::min)
            .map_or(T::zero(), claimed)
            .max(T::zero())
    }

    /// **How long the steepest line through `x` stays on the face one
    /// way**, where it keeps by the straight line `along`: `clear`, or as
    /// far as balls of clearance about points of that line hold it.
    /// `keeping` is the part of a ball's reach, `advanced` in all, that
    /// the steepest line's leaving the straight one leaves.
    fn along(&self, x: Point3<T>, along: Vec3<T>, clear: T, keeping: impl Fn(T) -> Option<T>) -> T {
        let mut advanced = T::zero();
        let mut room = clear;
        for _ in 0..BALLS {
            let most = advanced + room;
            if let Some(kept) = keeping(most) {
                advanced = advanced.max(claimed(most * kept));
            }
            let next = x + along * advanced;
            if !is_finite(next) {
                return clear;
            }
            room = self.clearance(next);
        }
        clear.max(advanced)
    }
}

/// Whether `x` is a point.
fn is_finite<T: Real>(x: Point3<T>) -> bool {
    [x.x, x.y, x.z].into_iter().all(is_finite_length)
}

/// **What a steepest line runs either way from a point with the sine
/// `sine`, from below**: each way `(long, bends)` is no more than it stays
/// on the face and no less than it bends.
///
/// With `θ` the angle from `e` to the normal, `s = cos θ` and
/// `|dθ/dl| ≤ bends`, so after `l` the sine is at least `s − bends·l` and a
/// length `m ≤ long` runs at least `s·m − bends·m²/2`, whatever `m` is.
///
/// A line ends early where the normal is `e` itself. That is at least
/// `θ ≥ √(1 − s²)` over `bends` away, so one way takes no `m` past it. Both
/// ways cannot end so: a sphere, a cylinder and a cone have one such place
/// on a line, and a torus two, `2R` apart, so one of the two ways is
/// `min(r, R − r)` or longer, past which no `m` goes.
fn both_ways<T: geom_brep::ScalarLanes>(sine: T, [a, b]: [(T, T); 2]) -> T {
    let s = sine.max(T::zero());
    let level = (T::one() - sine.powi(2)).max(T::zero()).sqrt();
    let run = |m: T, bends: T| claimed(s * m - T::from_f64(0.5) * bends * m.powi(2));
    // Near `long` where the surface bends little over it, and near `s/bends`
    // where the sine is gone by then.
    let on = |(long, bends): (T, T)| {
        quotient(long * s, s + bends * long).map_or(T::zero(), |m| run(m, bends))
    };
    let ending = |(long, bends): (T, T)| {
        quotient(long * s * level, s * level + bends * long * (s + level))
            .map_or(T::zero(), |m| run(m, bends))
    };
    (on(a) + ending(b)).min(ending(a) + on(b))
}

/// **The longest that a steepest line of the face can be**, climbing along
/// `e`, from above.
fn longest<T: geom_brep::ScalarLanes>(
    shape: &Shape<T>,
    cover: &Cover<T>,
    rim: &[Rim<T>],
    e: Vec3<T>,
) -> T {
    let two = T::from_f64(2.0);
    match shape {
        Shape::Flat { normal, .. } => {
            let (middle, radius) = cover.ball();
            let most = two * radius;
            let Some(steepest) = direction(off_axis(*normal, e)) else {
                return most;
            };
            let wide = |way: Vec3<T>| {
                let (lo, hi) = cover.range_along(middle, way);
                hi - lo
            };
            // A line in the face crosses it no farther than the face is
            // wide any way, over what the line makes good that way: the
            // line's own, and square to each edge, which is how a strip is
            // narrow.
            let ways = core::iter::once(steepest).chain(rim.iter().map(|rim| rim.inward));
            let crossed = ways.map(|way| quotient(wide(way), steepest.dot(way).abs()));
            least(most, crossed)
        }
        Shape::Ruled(ruled) => {
            let Slant { turning, .. } = ruled.slant(e);
            let (lo, hi) = cover.range_along(ruled.base, ruled.axis);
            let rulings = (hi - lo) / ruled.cos;
            let (_, off) = ruled.off_between((lo, hi));
            // A steepest line turns back along the rulings at most once,
            // and goes round the axis toward `e` alone.
            let always = two * rulings + T::pi() * off;
            // Where it never turns back it is `1/√(1 − turning)` as long
            // as the rulings it passes.
            let climbed = (T::one() - turning).max(T::zero()).sqrt();
            least(always, [quotient(rulings, climbed)])
        }
        // Half a great circle.
        Shape::Sphere { radius, .. } => T::pi() * *radius,
        // A steepest line goes round the axis toward `e` alone, and
        // turns back round the tube at most once.
        Shape::Ring { major, minor, .. } => T::pi() * (*major + *minor * T::from_f64(5.0)),
    }
}

/// **How far the face runs leaning along `e`, from above.**
///
/// The greatest sine on the face times the longest that its steepest line
/// can be, or what a line that bends to the silhouette runs, by the bounds
/// of each kind.
fn run_above<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    view: FaceView<'_, T>,
    shape: &Shape<T>,
    cover: &Cover<T>,
    rim: &[Rim<T>],
    e: Vec3<T>,
    band: Band,
) -> T {
    let sine = greatest(body, view, shape, e, band)
        .max(T::zero())
        .min(T::one());
    let half = T::from_f64(0.5);
    let level = (T::one() - sine.powi(2)).max(T::zero()).sqrt();
    let long = || longest(shape, cover, rim, e);
    match shape {
        Shape::Flat { .. } => sine * long(),
        Shape::Ruled(ruled) => {
            let Slant { round, .. } = ruled.slant(e);
            let (lo, hi) = cover.range_along(ruled.base, ruled.axis);
            let (_, off) = ruled.off_between((lo, hi));
            // `ds/dl` is at least `cos γ·(sin β sin φ)² / (off·√(1 − s²))`,
            // and `sin β cos φ = (s ± cos β sin γ)/cos γ` over the sines
            // from zero to the greatest.
            let tilt = e.dot(ruled.axis) * ruled.sin;
            let facing = tilt.abs().max((sine + tilt).abs()).max((sine - tilt).abs()) / ruled.cos;
            let turned = (round.powi(2) - facing.powi(2)).max(T::zero());
            let bent = quotient(half * sine.powi(2) * off, ruled.cos * turned);
            least(sine * long(), [bent])
        }
        // No farther than a great circle does from the sine's zero to its
        // greatest.
        Shape::Sphere { radius, .. } => *radius * sine.powi(2) / (T::one() + level),
        Shape::Ring {
            frame,
            major,
            minor,
        } => {
            // It runs round the axis by at most this square, `sin²` of the
            // pull's angle off it over `1 − s²`. The normal turns by one
            // over the tube's radius along the tube, and round the axis by
            // `|cos v|` over the distance from it, which inside the hole
            // turns the other way and by no more than one over the hole's
            // radius. So the sine falls at least by that bend times what a
            // steepest line climbs along the pull, which is `level` or more.
            // No row fails without the hole's part, nor without `level`: it
            // is this argument that keeps them.
            let bent = quotient(off_axis(frame.axis(), e).norm_squared(), level.powi(2));
            let bent = bent.and_then(|round| {
                let bend = (T::one() - round) / *minor - round / (*major - *minor);
                quotient(half * sine.powi(2), bend.max(T::zero()) * level)
            });
            least(sine * long(), [bent])
        }
    }
}

/// **The greatest sine over a face of the normal its sense is told
/// against, against `e`**, from above.
///
/// On a sphere it is the face's own support along `e`. On a cylinder and a
/// cone it keeps along a ruling, and the ruling through any point of a
/// face, followed away from an apex, leaves it over an edge, so it is the
/// greatest on the edges. A torus's normals over its chart window are the
/// unit sphere's points over the same window.
pub(crate) fn greatest<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    view: FaceView<'_, T>,
    shape: &Shape<T>,
    e: Vec3<T>,
    band: Band,
) -> T {
    match shape {
        Shape::Flat { normal, .. } => normal.dot(e),
        Shape::Ruled(ruled) => {
            let whole =
                off_axis(ruled.axis, e).norm() * ruled.cos + e.dot(ruled.axis).abs() * ruled.sin;
            greatest_on_edges(body, view, ruled, e).map_or(whole, |sine| least(whole, [Some(sine)]))
        }
        Shape::Sphere { centre, radius } => {
            // cover-reader: refuses — the face's support bounds the sine
            // from above, and a looser one leaves more undecided.
            let most = face_support_along(body, view.key(), *centre, e, band);
            most.map_or(T::one(), |most| most / *radius)
        }
        Shape::Ring { frame, .. } => {
            // cover-reader: refuses — a region holding the face's normals,
            // and a looser one leaves more undecided.
            torus_face_normals(body, view.key(), frame, band)
                .map_or(T::one(), |normals| normals.support_from(frame.origin(), e))
        }
    }
}

/// **The sine against `e` on a cylinder or a cone**, `cos γ·(o·e) + (n·a)(a·e)`
/// with `o` the way out from the axis `a`. The second part is one number on a
/// nappe, and the first turns on the way round the axis alone: a point's
/// distance from the axis is no part of either.
struct RoundAxis<'r, T: Real> {
    ruled: &'r Ruled<T>,
    /// `e`'s part square to the axis, and how long it is.
    over: Vec3<T>,
    most: T,
    /// `(a·e)·sin γ`.
    tilt: T,
}

impl<'r, T: geom_brep::ScalarLanes> RoundAxis<'r, T> {
    fn of(ruled: &'r Ruled<T>, e: Vec3<T>) -> Self {
        let over = off_axis(ruled.axis, e);
        Self {
            ruled,
            over,
            most: over.norm(),
            tilt: e.dot(ruled.axis) * ruled.sin,
        }
    }

    /// The sine where `o·e` is `out`, on the nappe between the heights `lo`
    /// and `hi` over the base, from above where they hold the apex.
    fn sine(&self, out: T, (lo, hi): (T, T)) -> T {
        let steady = if !self.ruled.cone {
            T::zero()
        } else if lo.structure_positive() {
            -self.tilt
        } else if (-hi).structure_positive() {
            self.tilt
        } else {
            self.tilt.abs()
        };
        out * self.ruled.cos + steady
    }

    /// The sine at a point of the surface off its axis.
    fn sine_at(&self, x: Point3<T>) -> Option<T> {
        let from = x - self.ruled.base;
        let height = from.dot(self.ruled.axis);
        let (_, off) = self.ruled.off_between((height, height));
        Some(self.sine(quotient(from.dot(self.over), off)?, (height, height)))
    }

    /// **The greatest sine over a region of the surface**, from above.
    /// `middle` is a point of it.
    ///
    /// `o·e` is `w·e⊥` over the distance from the axis, both linear in the
    /// point `w` on one nappe. So where the region's support along
    /// `w·e⊥ − k·off` is `h`, `o·e` is no more than `k + h/off` anywhere on
    /// it. That is read at the middle's own `o·e`, and once more at what the
    /// first reading gives, which leaves of the spread of the distances no
    /// more than its square.
    fn sine_over(&self, region: &Cover<T>, middle: Point3<T>) -> T {
        let ruled = self.ruled;
        let heights = region.range_along(ruled.base, ruled.axis);
        let (near, far) = ruled.off_between(heights);
        let up = if (-heights.1).structure_positive() {
            -T::one()
        } else {
            T::one()
        };
        let slope = ruled.axis * (up * ruled.sin / ruled.cos);
        let past = |k: T| {
            let h = region.support_from(ruled.base, self.over - slope * k) - ruled.radius * k;
            Some(k + quotient(h, near)?.max(quotient(h, far)?))
        };
        let from = middle - ruled.base;
        let height = from.dot(ruled.axis);
        let (_, off) = ruled.off_between((height, height));
        let first = quotient(from.dot(self.over), off).and_then(past);
        let out = least(self.most, [first, first.and_then(past)]);
        self.sine(out, heights)
    }
}

/// The greatest sine against `e` on the edges of a face on a cylinder or a
/// cone, from above. `None` where an edge is not bounded.
fn greatest_on_edges<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    view: FaceView<'_, T>,
    ruled: &Ruled<T>,
    e: Vec3<T>,
) -> Option<T> {
    // cover-reader: refuses — whether the outer loop bounds the face, and
    // where it is not known to the edges bound nothing.
    if !outer_bounds(view) {
        return None;
    }
    let round = RoundAxis::of(ruled, e);
    let mut most = None::<T>;
    let mut holds = |sine: T| {
        most = Some(most.map_or(sine, |most| most.max(sine)));
        is_finite_length(sine)
    };
    for edge in view.edge_set() {
        let edge = body.proven_edge(edge);
        let curve = edge.certified()?;
        let (t0, t1) = curve.params();
        let at = |k: u32, of: u32| T::station(t0, t1, k, of);
        // A straight edge is a ruling, on which the sine keeps. It ends at
        // an apex and never crosses one, so a point inside it is off it.
        let straight = matches!(curve.carrier(), Curve3::Line(_));
        if straight {
            if !holds(round.sine_at(curve.carrier().eval(at(1, 2)))?) {
                return None;
            }
            continue;
        }
        for k in 0..PIECES {
            let piece = ParamWindow::new(at(k, PIECES), at(k + 1, PIECES));
            let piece = curve.carrier().cover_over(piece).ok()?;
            let middle = curve.carrier().eval(at(2 * k + 1, 2 * PIECES));
            if !holds(round.sine_over(&piece, middle)) {
                return None;
            }
        }
    }
    most
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// What a unit circle's normal runs over an arc: the sine is the
    /// cosine of the angle from the pull, `turned` where the arc starts,
    /// and the arc goes `toward` the pull and `away` from it, ending at
    /// the crest and at the silhouette.
    fn arc(turned: f64, toward: f64, away: f64) -> f64 {
        let quarter = core::f64::consts::FRAC_PI_2;
        let (from, to) = ((turned - toward).max(0.0), (turned + away).min(quarter));
        (to.sin() - from.sin()).max(0.0)
    }

    /// **What a [`Square`] holds is square to the axis however near the axis
    /// the way it was made from is**, one along it but for rounding included,
    /// on `f64` and on intervals, where such a way may make none.
    #[test]
    fn a_square_is_square_to_its_axis() {
        use geom_core::{Interval, test_support::RawEnds as _};
        let mut rng = test_utils::fuzz::start("a square to its axis");
        let (mut made, mut enclosed) = (0, 0);
        for _ in 0..4000 {
            let mut drawn = || Vec3::from_array([(); 3].map(|()| rng.range(-1.0, 1.0)));
            let (axis, off) = (drawn(), drawn());
            let axis = axis * (1.0 / axis.norm());
            for aside in [0.0, 1e-16, 1e-12, 1e-3] {
                let way = axis * 0.7 + off * aside;
                if let Some(square) = Square::of(axis, way) {
                    for v in [square.along(), square.aside()] {
                        assert!(v.dot(axis).abs() < 1e-9, "{v:?} of {way:?} about {axis:?}");
                        assert!((v.norm() - 1.0).abs() < 1e-9, "{v:?}");
                    }
                    made += 1;
                }
                let [axis, way] = [axis, way].map(|v| v.map(Interval::from_f64));
                if let Some(square) = Square::of(axis, way) {
                    for v in [square.along(), square.aside()] {
                        let along = v.dot(axis);
                        assert!(
                            along.lo() <= 0.0 && along.hi() >= 0.0,
                            "{v:?} about {axis:?}"
                        );
                    }
                    enclosed += 1;
                }
            }
        }
        assert!(made > 8000 && enclosed > 4000, "{made} and {enclosed}");
    }

    /// **The bound from below holds on a circle, whichever way the longer
    /// arm goes**, over arms either side of the crest and the silhouette,
    /// and is no less than a third of what the arc runs where both arms end
    /// short of the silhouette.
    #[test]
    fn both_ways_is_under_the_arc_it_bounds() {
        for turned in [0.0, 1e-3, 0.3, 0.8, 1.2, 1.5, 1.57] {
            for a in [1e-3, 0.1, 0.7, 1.5] {
                for b in [1e-3, 0.1, 0.7, 1.5] {
                    let got = both_ways(f64::cos(turned), [(a, 1.0), (b, 1.0)]);
                    // Nothing says which arm goes toward the pull.
                    let runs = arc(turned, a, b).min(arc(turned, b, a));
                    assert!(got <= runs + 1e-15, "{turned} {a} {b}: {got} over {runs}");
                    if turned + a.max(b) < core::f64::consts::FRAC_PI_2 {
                        assert!(got >= runs / 3.0, "{turned} {a} {b}: {got} of {runs}");
                    }
                }
            }
        }
    }

    /// **A steepest line that turns back along the rulings, and goes nearly
    /// half round, is no longer than is said.** Across a cone of half angle
    /// `γ` the line through `(ρ, φ)`, with `φ` the way round from the pull,
    /// keeps `ρ·(sin φ)^(sin² γ)`. It is followed over the band of the cone
    /// that just holds it.
    #[test]
    fn a_steepest_line_that_turns_back_is_no_longer_than_is_said() {
        for (gamma, first) in [(0.1_f64, 1e-8_f64), (0.2, 1e-8), (0.3, 0.05), (1.2, 0.3)] {
            let ruled = Ruled {
                base: Point3::new(0.0, 0.0, 0.0),
                axis: Vec3::new(0.0, 0.0, 1.0),
                radius: 0.0,
                sin: gamma.sin(),
                cos: gamma.cos(),
                cone: true,
            };
            let off = |turn: f64| (first.sin() / turn.sin()).powf(gamma.sin().powi(2));
            // Steps that shorten toward the start, to a quarter round: the
            // other half of the line is this one's mirror.
            let at = |k: u32| {
                let left = 1.0 - f64::from(k) / 1e4;
                let turn = 2.0 * (0.5 * first).tan().powf(left).atan();
                let off = off(turn);
                Point3::new(off * turn.cos(), off * turn.sin(), off / gamma.tan())
            };
            let line: f64 = (0..10_000).map(|k| 2.0 * (at(k + 1) - at(k)).norm()).sum();
            // The band of the cone that the line keeps to.
            let (near, far) = (at(10_000).z, at(0).z);
            let chord = Curve3::Line(geom::Line {
                origin: Point3::new(near * gamma.tan(), 0.0, near),
                dir: UnitVec3::along(Vec3::new(gamma.sin(), 0.0, gamma.cos())),
            });
            let long = (far - near) / gamma.cos();
            let band = chord.cover_over(ParamWindow::new(0.0, long)).unwrap();
            let said = longest(&Shape::Ruled(ruled), &band, &[], Vec3::new(1.0, 0.0, 0.0));
            assert!(line <= said, "{gamma}, {first}: {line} over {said}");
        }
    }

    /// **The greatest sine over a region of a cone is no less than any
    /// point's**, and no more than a hundredth over it, however much the
    /// region's distance from the axis varies: `o·e` turns on nothing but the
    /// way round. Read over chords, whose points have a height and a way
    /// round like any other. Over the apex it only bounds.
    #[test]
    fn a_regions_greatest_sine_is_over_its_points() {
        let ruled = |gamma: f64| Ruled {
            base: Point3::new(0.0, 0.0, 0.0),
            axis: Vec3::new(0.0, 0.0, 1.0),
            radius: 0.0,
            sin: gamma.sin(),
            cos: gamma.cos(),
            cone: true,
        };
        let on = |gamma: f64, height: f64, turn: f64| {
            let off = height.abs() * gamma.tan();
            Point3::new(off * turn.cos(), off * turn.sin(), height)
        };
        let ends = [
            (1.0, 1.0),
            (1.0, 1.3),
            (1.0, 2.0),
            (-1.5, -1.0),
            (-0.5, 1.0),
        ];
        for gamma in [0.02, 0.3, 1.2] {
            let ruled = ruled(gamma);
            for (from, to) in ends {
                for k in 0..24 {
                    let turn = core::f64::consts::TAU * f64::from(k) / 24.0;
                    let (a, b) = (on(gamma, from, turn), on(gamma, to, turn + 0.4));
                    let chord = Curve3::Line(geom::Line {
                        origin: a,
                        dir: UnitVec3::along(b - a),
                    });
                    let region = chord.cover_over(ParamWindow::new(0.0, (b - a).norm()));
                    let region = region.unwrap();
                    for e in [
                        [0.0, 0.0, 1.0],
                        [0.6, 0.0, 0.8],
                        [1.0, 0.0, 0.0],
                        [0.6, 0.0, -0.8],
                    ] {
                        let e = Vec3::new(e[0], e[1], e[2]);
                        let round = RoundAxis::of(&ruled, e);
                        let got = round.sine_over(&region, a + (b - a) * 0.5);
                        let most = (0..=200)
                            .map(|k| a + (b - a) * (f64::from(k) / 200.0))
                            .map(|x| {
                                let out = (x.x * e.x + x.y * e.y) / (x.z.abs() * gamma.tan());
                                gamma.cos() * out - x.z.signum() * gamma.sin() * e.z
                            })
                            .filter(|sine| sine.is_finite() && from * to > 0.0)
                            .fold(f64::NEG_INFINITY, f64::max);
                        let name = format!("{gamma}, {from} to {to} at {turn}, {e:?}");
                        assert!(most <= got + 1e-12, "{name}: {most} over {got}");
                        assert!(
                            from * to < 0.0 || got <= most + 0.01,
                            "{name}: {got} for {most}"
                        );
                        if from * to < 0.0 {
                            // Each nappe leans along the axis its own way.
                            assert!(got >= (gamma.sin() * e.z).abs() - 1e-12, "{name}: {got}");
                        }
                    }
                }
            }
        }
    }

    /// **A cone bends no more over a line than the line's bound says**,
    /// toward its apex, where it bends the most: the bend at the line's
    /// far end, `cos γ` over how far that is from the axis.
    #[test]
    fn a_cones_bend_is_bounded_to_the_end_of_the_line() {
        let half = 0.6_f64;
        let ruled = Ruled {
            base: Point3::origin(),
            axis: Vec3::new(0.0, 0.0, 1.0),
            radius: 0.0,
            sin: half.sin(),
            cos: half.cos(),
            cone: true,
        };
        let shape = Shape::Ruled(ruled);
        let Shape::Ruled(ruled) = &shape else {
            unreachable!("a cone is ruled")
        };
        let spot = shape.under(Point3::new(0.4, 0.3, 0.7)).unwrap();
        let (ruling, off) = spot.ruling.unwrap();
        for long in [0.01, 0.3, 0.8, 5.0] {
            let bounds = [ruled.whole(off, long), ruled.short(off, long)];
            for (long, most) in bounds.into_iter().flatten() {
                let end = shape.under(spot.at - ruling * long).unwrap();
                assert!(
                    most >= end.bends * (1.0 - 1e-12),
                    "{long}: {most} of {}",
                    end.bends
                );
            }
            assert!(bounds[1].is_some(), "a line of any length has a short one");
        }
        assert!(ruled.whole(off, 5.0).is_none(), "past the apex");
    }

    /// **A surface bends no more than its spot says**, every way along it
    /// at points all over it, and just that much one way: on a torus the
    /// inside of a narrow hole bends more than the tube.
    #[test]
    fn a_spot_bends_as_much_as_it_says() {
        let o = Point3::origin();
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let ruled = |radius, half: f64, cone| {
            Shape::Ruled(Ruled {
                base: o,
                axis,
                radius,
                sin: half.sin(),
                cos: half.cos(),
                cone,
            })
        };
        let frame = Frame::new(o, axis, Vec3::new(1.0, 0.0, 0.0));
        for (shape, beside) in [
            (ruled(0.5, 0.0, false), Point3::new(0.4, 0.3, 0.7)),
            (ruled(0.0, 0.6, true), Point3::new(0.4, 0.3, 0.7)),
            (ruled(0.0, 0.6, true), Point3::new(0.4, 0.3, -0.7)),
            (
                Shape::Sphere {
                    centre: o,
                    radius: 2.0,
                },
                Point3::new(0.4, 0.3, 0.7),
            ),
            (
                Shape::Ring {
                    frame,
                    major: 1.0,
                    minor: 0.9,
                },
                Point3::new(0.1, 0.0, 0.0),
            ),
            (
                Shape::Ring {
                    frame,
                    major: 3.0,
                    minor: 0.5,
                },
                Point3::new(3.0, 0.0, 0.5),
            ),
        ] {
            let spot = shape.under(beside).unwrap();
            let step = 1e-6;
            let one = direction(spot.normal.cross(Vec3::new(0.3, -0.5, 0.8))).unwrap();
            let other = spot.normal.cross(one);
            let mut most = 0.0_f64;
            for k in 0..360 {
                let (s, c) = f64::from(k).to_radians().sin_cos();
                let near = shape.under(spot.at + (one * c + other * s) * step).unwrap();
                most = most.max((near.normal - spot.normal).norm() / (near.at - spot.at).norm());
            }
            assert!(
                (most / spot.bends - 1.0).abs() < 1e-3,
                "{most} of {}",
                spot.bends
            );
        }
    }

    /// **What a cone's steepest line goes round the axis where it leans is
    /// bounded there**: at every azimuth of either nappe where the sine is
    /// not below zero, no more of the line goes round and no less climbs.
    /// Pulled nearly along a ruling, so that only a sliver leans, hardly
    /// any of it goes round.
    #[test]
    fn a_line_goes_round_a_cone_no_more_than_where_it_leans() {
        let axis = Vec3::new(0.0, 0.0, 1.0);
        for gamma in [0.0_f64, 0.3, 0.8, 1.3] {
            let ruled = Ruled {
                base: Point3::origin(),
                axis,
                radius: 1.0,
                sin: gamma.sin(),
                cos: gamma.cos(),
                cone: gamma > 0.0,
            };
            let spot = |up: f64, azimuth: f64| {
                let out = Vec3::new(azimuth.cos(), azimuth.sin(), 0.0);
                let spot = Spot {
                    at: Point3::origin(),
                    normal: out * ruled.cos - axis * (ruled.sin * up),
                    ruling: None,
                    bends: 0.0,
                };
                (spot, out * ruled.sin + axis * (ruled.cos * up))
            };
            for (up, k) in [1.0, -1.0]
                .into_iter()
                .flat_map(|up| (0..24).map(move |k| (up, k)))
            {
                let beta = core::f64::consts::PI * (f64::from(k) + 0.5) / 24.0;
                let e = Vec3::new(beta.sin(), 0.0, beta.cos());
                let azimuths = (0..180).map(|i| core::f64::consts::TAU * f64::from(i) / 180.0);
                for azimuth in azimuths {
                    let (spot, ruling) = spot(up, azimuth);
                    if spot.normal.dot(e) < 0.0 {
                        continue;
                    }
                    let got = ruled.slant_leaning(e, &spot, ruling);
                    let round = (beta.sin() * azimuth.sin()).abs();
                    let climb = ruling.dot(e).abs();
                    let turning = round.powi(2) / (round.powi(2) + climb.powi(2));
                    assert!(round <= got.round + 1e-7, "{gamma} {up} {beta} {azimuth}");
                    assert!(climb >= got.climb - 1e-12, "{gamma} {up} {beta} {azimuth}");
                    assert!(
                        turning <= got.turning + 1e-12,
                        "{gamma} {up} {beta} {azimuth}"
                    );
                }
            }
            if gamma > 0.0 {
                let (beside, ruling) = spot(1.0, 0.0);
                let e = ruling + beside.normal * 1e-3;
                let got = ruled.slant_leaning(e, &beside, ruling);
                assert!(got.turning < 0.02, "{gamma}: {}", got.turning);
            }
        }
    }
}
