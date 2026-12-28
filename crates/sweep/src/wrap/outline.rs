//! A convex outline as the directions it faces, in the order it is walked.

use geom_core::decision::Escalation;
use geom_core::{ArcSweep, Band, Decide, Indeterminate, Margin, Point2, Real, Sign, Vec2, Vec3};
use profile::SketchPlane;

use super::{WrapRead, picks};
use crate::strut::{MatchError, MatchSite, side_length};
use crate::swept::{SweptKind, SweptSeg, decide};

/// How many pieces an arc's range of directions, at most a whole turn, is
/// walked in, and twice how many a corner's, which is less than half a
/// turn. So no step passes an eighth of a turn, and a sine orders any two
/// directions that are compared.
// work-bound: unspendable — it always runs in full, and eighths are what let a sine order any two directions compared
const ARC_STEPS: usize = 8;

/// A cosine that only directions less than an eighth of a turn apart pass,
/// `cos 45° = 0.707…`: a walk that steps by no more has one so near to any
/// direction, half a step off at most.
fn within_a_step<T: Real>() -> T {
    T::from_f64(0.7)
}

/// One thing that an outline's walk meets.
#[derive(Clone, Copy, Debug)]
pub(super) struct Item<T: Real> {
    /// The direction the outline is walked in there, in the first
    /// section's plane, a hole's mirrored so that every walk turns
    /// counterclockwise.
    pub(super) dir: Vec2<T>,
    pub(super) kind: ItemKind<T>,
}

#[derive(Clone, Copy, Debug)]
pub(super) enum ItemKind<T> {
    /// A straight side and its length.
    Side { side: usize, length: T },
    /// An arc's first direction, at its start.
    ArcStart { side: usize, radius: T },
    /// Its last, at its end.
    ArcEnd { side: usize, radius: T },
    /// A direction part way round, which nothing starts at: `step`
    /// eighths along the arc `side`, or within a corner.
    Step(Option<(usize, usize)>),
}

/// Where an outline faces some direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Facing {
    /// At a vertex, throughout a range of directions.
    Vertex(usize),
    /// On an arc, past its `step`-th eighth.
    Arc { side: usize, step: usize },
}

/// How the direction of one item stands to another's.
pub(super) enum Turn {
    /// They are one direction under the band.
    None,
    /// They are two, the sign that of the turn from the first to the
    /// second.
    By(Sign),
    /// They are a quarter turn apart or more, with the same sign, which
    /// half a turn apart the band need not decide.
    Far(Result<Sign, Indeterminate>),
}

impl<T: Decide> Item<T> {
    /// How long a strut's end goes astray for one unit of sine, where this
    /// item is taken to face as another does: a side is as straight as it
    /// is long, and an arc's end is off by the arc between.
    pub(super) fn reach(&self) -> T {
        match self.kind {
            ItemKind::Side { length, .. } => length,
            ItemKind::ArcStart { radius, .. } | ItemKind::ArcEnd { radius, .. } => radius,
            ItemKind::Step(_) => T::one(),
        }
    }

    /// The same of a pair. Two sides are parallel by the shorter. An arc's
    /// end and a side are one by the arc, and two arcs' by the larger.
    fn reach_with(&self, other: &Self) -> T {
        use ItemKind::{ArcEnd, ArcStart};
        let arc = |item: &Self| matches!(item.kind, ArcStart { .. } | ArcEnd { .. });
        match (arc(self), arc(other)) {
            (true, true) => self.reach().max(other.reach()),
            (true, false) => self.reach(),
            (false, true) => other.reach(),
            (false, false) => self.reach().min(other.reach()),
        }
    }

    /// The turn from this item's direction to `other`'s.
    pub(super) fn turn_to(&self, other: &Self, band: Band) -> Result<Turn, Indeterminate> {
        let turn = Margin::of(self.dir.perp_dot(other.dir) * self.reach_with(other));
        // About a quarter turn apart the sine is near one, and either
        // choice tells them apart.
        let near = picks(WrapRead::Near, self.dir.dot(other.dir));
        let sign = decide(WrapRead::Apart, turn, band).map_err(Escalation::erased);
        if !near {
            return Ok(Turn::Far(sign));
        }
        Ok(match sign? {
            Sign::Zero => Turn::None,
            sign => Turn::By(sign),
        })
    }

    /// Whether `other`'s direction comes after this one's, both within a
    /// quarter turn of each other. Where they are one either order will do.
    fn before(&self, other: &Self) -> bool {
        picks(WrapRead::First, self.dir.perp_dot(other.dir))
    }

    pub(super) fn is_step(&self) -> bool {
        matches!(self.kind, ItemKind::Step(_))
    }

    /// The side of the outline it is of; `None` of a step in a corner.
    pub(super) fn side(&self) -> Option<usize> {
        match self.kind {
            ItemKind::Side { side, .. }
            | ItemKind::ArcStart { side, .. }
            | ItemKind::ArcEnd { side, .. } => Some(side),
            ItemKind::Step(arc) => arc.map(|(side, _)| side),
        }
    }
}

/// How a direction in one section's sketch is written in the first one's.
#[derive(Clone, Copy, Debug)]
struct Turned<T: Real> {
    u: Vec2<T>,
    v: Vec2<T>,
}

impl<T: Real> Turned<T> {
    fn of(self, d: Vec2<T>) -> Vec2<T> {
        self.u * d.x + self.v * d.y
    }
}

/// One loop of one section, convex and in a plane parallel to the first
/// section's.
pub(super) struct Outline<'a, T: Real> {
    pub(super) sides: &'a [SweptSeg<T>],
    /// What its walk meets, from its first side on.
    pub(super) items: Vec<Item<T>>,
    turned: Turned<T>,
    /// Where the section's origin is in the first section's plane.
    origin: Vec2<T>,
}

impl<'a, T: Decide> Outline<'a, T> {
    /// Loop `loop_index` of section `section`.
    ///
    /// # Errors
    ///
    /// [`MatchError::NotParallel`] and [`MatchError::ParallelUndecided`] of
    /// the plane, [`MatchError::NotConvex`] and
    /// [`MatchError::ConvexUndecided`] of the outline. `in_order` is what
    /// they offer of that match.
    pub(super) fn of(
        sides: &'a [SweptSeg<T>],
        places: &[SketchPlane<T>],
        (section, loop_index): (usize, usize),
        in_order: bool,
        band: Band,
    ) -> Result<Self, MatchError> {
        let (first, this) = (&places[0], &places[section]);
        let across = |d: Vec3<T>| {
            Vec2::new(
                d.dot(first.frame().linear().c0),
                d.dot(first.frame().linear().c1),
            )
        };
        // No two points of an outline are further apart than half its
        // length.
        let reach = (0..sides.len()).fold(T::zero(), |sum, j| sum + side_length(sides, j))
            * T::from_f64(0.5);
        let (n0, n) = (first.normal().get(), this.normal().get());
        let undecided = |source| MatchError::ParallelUndecided { section, source };
        let tilt = Margin::of(n0.cross(n).norm() * reach);
        let parallel =
            decide(WrapRead::Parallel, tilt, band).map_err(|e| undecided(Escalation::erased(e)))?;
        let facing = decide(WrapRead::Facing, Margin::of(n0.dot(n) * reach), band)
            .map_err(|e| undecided(Escalation::erased(e)))?;
        if (parallel, facing) != (Sign::Zero, Sign::Positive) {
            return Err(MatchError::NotParallel { section, in_order });
        }
        let turned = Turned {
            u: across(this.frame().linear().c0),
            v: across(this.frame().linear().c1),
        };
        Ok(Self {
            sides,
            items: items(sides, turned, (section, loop_index), in_order, band)?,
            turned,
            origin: across(this.origin() - first.origin()),
        })
    }

    /// How many sides it has, and vertices.
    pub(super) fn len(&self) -> usize {
        self.sides.len()
    }

    /// Where it faces once its walk has passed its item `i`.
    pub(super) fn past(&self, i: usize) -> Facing {
        let after = |side: usize| Facing::Vertex((side + 1) % self.len());
        match self.items[i].kind {
            ItemKind::Side { side, .. } | ItemKind::ArcEnd { side, .. } => after(side),
            ItemKind::ArcStart { side, .. } => Facing::Arc { side, step: 0 },
            ItemKind::Step(Some((side, step))) => Facing::Arc { side, step },
            // Within a corner: the vertex of the side before it.
            ItemKind::Step(None) => self.past((i + self.items.len() - 1) % self.items.len()),
        }
    }

    /// The direction it faces at the `step`-th eighth of the arc `side`.
    pub(super) fn at_step(&self, side: usize, step: usize) -> Vec2<T> {
        let first = (self.items.iter())
            .position(|i| matches!(i.kind, ItemKind::ArcStart { side: s, .. } if s == side))
            .unwrap_or_else(|| unreachable!("side {side} is an arc, whose walk starts it"));
        self.items[first + step].dir
    }

    /// A sketch direction of its section in the first one's plane.
    pub(super) fn direction(&self, d: Vec2<T>) -> Vec2<T> {
        self.turned.of(d)
    }

    /// A sketch point of its section in the first one's plane.
    pub(super) fn point(&self, p: Point2<T>) -> Vec2<T> {
        self.origin + self.turned.of(Vec2::new(p.x, p.y))
    }
}

/// What an outline's walk meets, from its first side on.
fn items<T: Decide>(
    lp: &[SweptSeg<T>],
    turned: Turned<T>,
    (section, loop_index): (usize, usize),
    in_order: bool,
    band: Band,
) -> Result<Vec<Item<T>>, MatchError> {
    let hole = loop_index > 0;
    let mirrored = |d: Vec2<T>| {
        let d = turned.of(d);
        if hole { Vec2::new(d.x, -d.y) } else { d }
    };
    let convex = if hole { ArcSweep::Cw } else { ArcSweep::Ccw };
    let n = lp.len();
    let sides = (0..n)
        .map(|side| match lp[side].kind.get() {
            SweptKind::Line { stride } => Ok(vec![Item {
                dir: mirrored(stride.director().get()),
                kind: ItemKind::Side {
                    side,
                    length: stride.length(),
                },
            }]),
            SweptKind::Arc { arc, turn, radials } => {
                if turn != convex {
                    return Err(MatchError::NotConvex {
                        at: MatchSite::Side {
                            section,
                            loop_index,
                            side,
                        },
                        in_order,
                    });
                }
                let along = |radial: geom_core::UnitVec2<T>| {
                    mirrored(radial.quarter_turn().sensed(turn).get())
                };
                let radius = arc.radius;
                Ok((0..=ARC_STEPS)
                    .map(|i| match i {
                        0 => Item {
                            dir: along(radials[0]),
                            kind: ItemKind::ArcStart { side, radius },
                        },
                        ARC_STEPS => Item {
                            dir: along(radials[1]),
                            kind: ItemKind::ArcEnd { side, radius },
                        },
                        i => Item {
                            dir: along(arc.radial_from(radials[0], eighths(i))),
                            kind: ItemKind::Step(Some((side, i))),
                        },
                    })
                    .collect())
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for vertex in 0..n {
        let before = &sides[(vertex + n - 1) % n];
        let (last, first) = (before[before.len() - 1], sides[vertex][0]);
        let at = MatchSite::Vertex {
            section,
            loop_index,
            vertex,
        };
        // The outline turns on at the vertex, or runs on through it.
        match last.turn_to(&first, band) {
            Ok(Turn::None | Turn::By(Sign::Positive) | Turn::Far(Ok(Sign::Positive))) => {}
            Ok(Turn::By(_) | Turn::Far(Ok(_))) => {
                return Err(MatchError::NotConvex { at, in_order });
            }
            Ok(Turn::Far(Err(source))) | Err(source) => {
                return Err(MatchError::ConvexUndecided { at, source });
            }
        }
        let half = bisector(last.dir, first.dir);
        out.extend(
            [bisector(last.dir, half), half, bisector(half, first.dir)].map(|dir| Item {
                dir,
                kind: ItemKind::Step(None),
            }),
        );
        out.extend(&sides[vertex]);
    }
    // The first side leads, and the corner before it closes the walk.
    out.rotate_left(3);
    Ok(out)
}

/// `i` eighths.
pub(super) fn eighths<T: Real>(i: usize) -> T {
    T::integer(i) / T::integer(ARC_STEPS)
}

/// The unit direction half way between two.
fn bisector<T: Real>(a: Vec2<T>, b: Vec2<T>) -> Vec2<T> {
    (a + b).normalize()
}

/// An item of several walks: the walk's place among them and the item's in
/// it.
pub(super) type Met = (usize, usize);

/// **Several walks' items in one order**, by direction, once round from the
/// first walk's first.
pub(super) fn merged<T: Decide>(walks: &[&[Item<T>]]) -> Vec<Met> {
    let from = &walks[0][0];
    let mut next: Vec<(usize, usize)> = (walks.iter().enumerate())
        .map(|(w, items)| {
            (
                if w == 0 { 0 } else { first_from(from, items) },
                items.len(),
            )
        })
        .collect();
    let mut out = Vec::new();
    loop {
        let mut first: Option<Met> = None;
        for (w, &(at, left)) in next.iter().enumerate() {
            if left > 0 && first.is_none_or(|(v, i)| walks[w][at].before(&walks[v][i])) {
                first = Some((w, at));
            }
        }
        let Some((w, at)) = first else {
            return out;
        };
        out.push((w, at));
        next[w] = ((at + 1) % walks[w].len(), next[w].1 - 1);
    }
}

/// The item that a walk from the direction of `from` meets first.
fn first_from<T: Decide>(from: &Item<T>, items: &[Item<T>]) -> usize {
    let n = items.len();
    // One within a step, then on or back to the first one past `from`.
    let mut at = (0..n)
        .find(|&i| {
            let cos = from.dir.dot(items[i].dir);
            picks(WrapRead::Near, cos - within_a_step::<T>())
        })
        // A walk steps by no more, so only a box too wide to show one has
        // none. Its directions are undecided wherever the walk starts.
        .unwrap_or(0);
    for _ in 0..n {
        if !items[at].before(from) {
            break;
        }
        at = (at + 1) % n;
    }
    for _ in 0..n {
        let back = (at + n - 1) % n;
        if !from.before(&items[back]) {
            break;
        }
        at = back;
    }
    at
}
