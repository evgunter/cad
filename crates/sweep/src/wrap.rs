//! **The match `wrap`** (`crates/sweep/README.md`, "A loft's
//! correspondence is written on the loft"): two points correspond where
//! the outlines face the same way.
//!
//! A convex outline walked once turns once, never back. A straight side
//! faces one direction, a corner a range of them, and an arc each
//! direction of its range at one point. So all the sections are walked
//! together, by direction: at every direction that a side faces, or an
//! arc starts or ends at, there is a strut through the point where each
//! section faces it. Where a section has a straight side facing it there
//! are two, one at each end of the side, and between them each section
//! has a side that is parallel or a point.
//!
//! What faces a direction is read off the outline's tangents, which are
//! its normals turned a quarter.

use geom_core::decision::Escalation;
use geom_core::k_stats::Pick;
use geom_core::{ArcSweep, Band, Decide, Indeterminate, Margin, Real, Sign, Vec2};
use profile::SketchPlane;

use crate::skin::Sides;
use crate::strut::{MatchError, MatchSite, Round, StrutEnd, side_length};
use crate::swept::{SweptKind, SweptSeg, decide};

geom_core::decisions! {
    /// What a loft decides to match its sections by `wrap`.
    pub enum WrapRead {
        /// Whether two sections' planes are parallel: how far the outline
        /// reaches, times the sine of the angle between the planes.
        Parallel,
        /// Whether two planes that are parallel face one way.
        Facing,
        /// Whether two directions are within a quarter turn, where the
        /// sine between them tells them apart. A choice, off the record
        /// (ledger row F78).
        Near,
        /// Which of two near directions, or of two vertices along a run,
        /// the walk meets first. A choice (F78).
        First,
        /// Whether two sides, or two arcs' ends, face one direction: how
        /// far apart the struts would be that joined them each way.
        Apart,
        /// Whether a strut's end part way along a side is apart from the
        /// points beside it, by the length between them.
        Ends,
        /// Whether two corners or arcs of the two holes' differences are
        /// apart, so that a line from one to the other has a direction.
        Length,
        /// Whether the line between two holes' middles parts them plainly,
        /// and no other direction is tried. A choice (F78).
        Plainly,
        /// Whether two holes keep clear of each other between two
        /// sections, by the widest gap one direction leaves on both.
        HolesApart,
    }
}

/// How many pieces a range of directions is walked in: an arc's, at most a
/// whole turn, in eight, and a corner's, less than half a turn, in four,
/// so that no step passes an eighth of a turn and a sine orders any two
/// directions that are compared.
// work-bound: unspendable — it always runs in full, and eighths are what let a sine order any two directions compared
const ARC_STEPS: usize = 8;

/// One thing that an outline's walk meets.
#[derive(Clone, Copy, Debug)]
struct Item<T: Real> {
    /// The direction the outline is walked in there, in the first
    /// section's plane, a hole's mirrored so that every walk turns
    /// counterclockwise.
    dir: Vec2<T>,
    kind: ItemKind<T>,
}

#[derive(Clone, Copy, Debug)]
enum ItemKind<T> {
    /// A straight side and its length.
    Side { side: usize, length: T },
    /// An arc's first direction, at its start.
    ArcStart { side: usize, radius: T },
    /// Its last, at its end.
    ArcEnd { side: usize, radius: T },
    /// A direction part way round an arc or a corner, which nothing starts
    /// at: `step` eighths along the arc `side`.
    Step(Option<(usize, usize)>),
}

/// An item of the walk of all the sections: the section's and its place
/// there.
type Met = (usize, usize);

/// **What the author drew that a strut of [`crate::LoftMatch::Wrap`] is at**,
/// on one section. The sides of the sections say where the struts are, so
/// each strut has one or more, whatever a list would number it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Faced {
    /// The section.
    pub section: usize,
    /// The piece of its loop.
    pub by: FacedBy,
}

/// The piece of a [`Faced`], in the loop's canonical numbering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacedBy {
    /// The strut is where the sections face as this straight side does, at
    /// one end of what faces so or the other.
    Side(usize),
    /// Where they face as this arc does at its start.
    ArcStart(usize),
    /// Where they face as this arc does at its end.
    ArcEnd(usize),
    /// Through this vertex, part way along a straight run, to a run
    /// parallel to it.
    Vertex(usize),
}

/// What each strut of a loop is at: one piece of each section that has
/// one there.
pub(crate) type FacedStruts = Vec<Vec<Faced>>;

/// One strut: its point on every section, and what it is at.
struct Laid<T: Real> {
    points: Vec<Point<T>>,
    /// One for each section that gives it, in their order.
    at: Vec<Faced>,
}

/// Where one section faces the direction the walk has reached.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Facing {
    /// At a vertex, throughout a range of directions.
    Vertex(usize),
    /// On an arc, past the item at this place, its start or a step.
    Arc { side: usize, step: usize },
}

/// **The rounds of loop `loop_index`**, one per section, strut `k` of each
/// being one strut, and what each strut is at.
///
/// # Errors
///
/// [`MatchError::NotParallel`] and [`MatchError::ParallelUndecided`] of the
/// planes, [`MatchError::NotConvex`] and [`MatchError::ConvexUndecided`] of
/// an outline, and [`MatchError::FacingUndecided`] where the band does not
/// decide whether two sides face one direction.
pub(crate) fn rounds<T: Decide>(
    sections: &[Sides<T>],
    places: &[SketchPlane<T>],
    loop_index: usize,
    band: Band,
) -> Result<(Vec<Round<T>>, FacedStruts), MatchError> {
    let walk = Walk {
        loops: sections.iter().map(|s| s[loop_index].as_slice()).collect(),
        items: sections
            .iter()
            .enumerate()
            .map(|(section, s)| {
                let turned = in_first_plane(places, section, &s[loop_index], band)?;
                items(&s[loop_index], turned, (section, loop_index), band)
            })
            .collect::<Result<_, _>>()?,
        loop_index,
        band,
    };
    let struts = walk.struts()?;
    let rounds = (0..sections.len())
        .map(|s| round_of(struts.iter().map(|strut| strut.points[s])))
        .collect();
    Ok((rounds, struts.into_iter().map(|strut| strut.at).collect()))
}

/// How a direction in section `section`'s sketch is written in the first
/// one's.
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

fn in_first_plane<T: Decide>(
    places: &[SketchPlane<T>],
    section: usize,
    lp: &[SweptSeg<T>],
    band: Band,
) -> Result<Turned<T>, MatchError> {
    let (first, this) = (&places[0], &places[section]);
    let across = |d: geom_core::Vec3<T>| Vec2::new(d.dot(first.u().get()), d.dot(first.v().get()));
    // No two points of an outline are further apart than half its length.
    let reach = (0..lp.len()).fold(T::zero(), |sum, j| sum + side_length(lp, j)) * T::from_f64(0.5);
    let (n0, n) = (first.normal().get(), this.normal().get());
    let undecided = |source| MatchError::ParallelUndecided { section, source };
    let tilt = Margin::of(n0.cross(n).norm() * reach);
    let parallel = decide(WrapRead::Parallel, tilt, band).map_err(Escalation::erased);
    let facing = decide(WrapRead::Facing, Margin::of(n0.dot(n) * reach), band);
    match (parallel, facing.map_err(Escalation::erased)) {
        (Ok(Sign::Zero), Ok(Sign::Positive)) => Ok(Turned {
            u: across(this.u().get()),
            v: across(this.v().get()),
        }),
        (Err(source), _) | (_, Err(source)) => Err(undecided(source)),
        _ => Err(MatchError::NotParallel { section }),
    }
}

/// What a section's walk meets, from its first side on.
fn items<T: Decide>(
    lp: &[SweptSeg<T>],
    turned: Turned<T>,
    (section, loop_index): (usize, usize),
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
        match last.to(&first, band) {
            Ok(Apart::No | Apart::Yes(Sign::Positive) | Apart::Far(Ok(Sign::Positive))) => {}
            Ok(Apart::Yes(_) | Apart::Far(Ok(_))) => {
                return Err(MatchError::NotConvex { at });
            }
            Ok(Apart::Far(Err(source))) | Err(source) => {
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

/// Which way a search goes on, by whether `margin` is above zero: nothing
/// rests on the answer that is not decided again (ledger row F78).
fn steer<T: Decide>(what: WrapRead, margin: T) -> bool {
    geom_core::k_stats::steer(what, Margin::of(margin), "F78") == Pick::Positive
}

/// `i` eighths.
fn eighths<T: Real>(i: usize) -> T {
    T::integer(i) / T::integer(ARC_STEPS)
}

/// The unit direction half way between two.
fn bisector<T: Real>(a: Vec2<T>, b: Vec2<T>) -> Vec2<T> {
    (a + b).normalize()
}

/// How the direction of one item stands to another's.
enum Apart {
    /// They are one direction under the band.
    No,
    /// They are two, the sign that of the turn from the first to the
    /// second.
    Yes(Sign),
    /// They are a quarter turn apart or more, with the same sign, which
    /// half a turn apart the band need not decide.
    Far(Result<Sign, Indeterminate>),
}

impl<T: Decide> Item<T> {
    /// How long a strut's end goes astray for one unit of sine, where this
    /// item is taken to face as `other` does. A side is as straight as its
    /// length says, so two sides are parallel by the shorter; an arc's end
    /// is off by the arc between.
    fn lever(&self, other: &Self) -> T {
        let arc = |kind: ItemKind<T>| match kind {
            ItemKind::ArcStart { radius, .. } | ItemKind::ArcEnd { radius, .. } => Some(radius),
            ItemKind::Side { .. } | ItemKind::Step(_) => None,
        };
        let length = |kind: ItemKind<T>| match kind {
            ItemKind::Side { length, .. } => length,
            _ => T::one(),
        };
        match (arc(self.kind), arc(other.kind)) {
            (Some(a), Some(b)) => a.max(b),
            (Some(r), None) | (None, Some(r)) => r,
            (None, None) => length(self.kind).min(length(other.kind)),
        }
    }

    /// Whether `other` faces another direction than this item.
    fn to(&self, other: &Self, band: Band) -> Result<Apart, Indeterminate> {
        let lever = self.lever(other);
        let turn = Margin::of(self.dir.perp_dot(other.dir) * lever);
        // About a quarter turn apart the sine is near one, and either
        // choice tells them apart.
        let near = steer(WrapRead::Near, self.dir.dot(other.dir) * lever);
        let sign = decide(WrapRead::Apart, turn, band).map_err(Escalation::erased);
        if !near {
            return Ok(Apart::Far(sign));
        }
        Ok(match sign? {
            Sign::Zero => Apart::No,
            sign => Apart::Yes(sign),
        })
    }

    /// Whether `other`'s direction comes after this one's, both within a
    /// quarter turn of each other. Where they are one either order will do:
    /// what the walk rests on it, [`Self::to`] decides, of the same margin.
    fn before(&self, other: &Self) -> bool {
        let turn = self.dir.perp_dot(other.dir) * self.lever(other);
        steer(WrapRead::First, turn)
    }

    fn is_step(&self) -> bool {
        matches!(self.kind, ItemKind::Step(_))
    }
}

/// Where one strut meets one section, by the place that tells it from the
/// other struts' there: two struts with one `place` share the point.
#[derive(Clone, Copy, Debug)]
struct Point<T: Real> {
    place: Place,
    end: StrutEnd<T>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Vertex(usize),
    /// The point of the strut, counted as they are laid, that is first
    /// there.
    Within(usize),
}

impl<T: Real> Point<T> {
    fn vertex(v: usize) -> Self {
        Self {
            place: Place::Vertex(v),
            end: StrutEnd::Vertex(v),
        }
    }
}

impl<T: Real> Laid<T> {
    /// Whether the two pass through one point of every section.
    fn same(&self, other: &Self) -> bool {
        (self.points.iter().zip(&other.points)).all(|(a, b)| a.place == b.place)
    }
}

struct Walk<'a, T: Real> {
    /// Each section's sides.
    loops: Vec<&'a [SweptSeg<T>]>,
    /// What each section's walk meets.
    items: Vec<Vec<Item<T>>>,
    loop_index: usize,
    band: Band,
}

impl<T: Decide> Walk<'_, T> {
    fn item(&self, (section, i): Met) -> &Item<T> {
        &self.items[section][i]
    }

    /// The item of `section` that the walk from the first section's first
    /// side meets first.
    fn start(&self, section: usize) -> usize {
        if section == 0 {
            return 0;
        }
        let from = &self.items[0][0];
        let items = &self.items[section];
        let n = items.len();
        // One within an eighth of a turn, which any walk has since it
        // steps by no more; then on or back to the first one past `from`.
        let mut at = (0..n)
            .find(|&i| {
                let cos = from.dir.dot(items[i].dir);
                steer(WrapRead::Near, cos - T::from_f64(0.7))
            })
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

    /// Every section's items in one order, by direction, once round.
    fn merged(&self) -> Vec<Met> {
        let mut next: Vec<(usize, usize)> = (0..self.items.len())
            .map(|s| (self.start(s), self.items[s].len()))
            .collect();
        let mut out = Vec::new();
        loop {
            let mut first: Option<Met> = None;
            for (s, &(at, left)) in next.iter().enumerate() {
                if left > 0 && first.is_none_or(|f| self.items[s][at].before(self.item(f))) {
                    first = Some((s, at));
                }
            }
            let Some((s, at)) = first else {
                return out;
            };
            out.push((s, at));
            next[s] = ((at + 1) % self.items[s].len(), next[s].1 - 1);
        }
    }

    /// Whether two items that follow each other face one direction.
    fn together(&self, a: Met, b: Met) -> Result<bool, MatchError> {
        match self.item(a).to(self.item(b), self.band) {
            Ok(Apart::No) => Ok(true),
            // Past a quarter turn the sine says nothing more: near half a
            // turn it is small again, and past that it is below zero,
            // where `b` is that much further on, being next in order.
            Ok(Apart::Yes(_) | Apart::Far(_)) => Ok(false),
            Err(source) => Err(self.undecided(a, b, Some(source))),
        }
    }

    fn undecided(&self, a: Met, b: Met, source: Option<Indeterminate>) -> MatchError {
        let site = |met: Met| {
            let (section, loop_index) = (met.0, self.loop_index);
            match self.item(met).kind {
                ItemKind::Side { side, .. }
                | ItemKind::ArcStart { side, .. }
                | ItemKind::ArcEnd { side, .. }
                | ItemKind::Step(Some((side, _))) => MatchSite::Side {
                    section,
                    loop_index,
                    side,
                },
                ItemKind::Step(None) => MatchSite::Loop {
                    section,
                    loop_index,
                },
            }
        };
        MatchError::FacingUndecided {
            sides: [site(a), site(b)],
            source,
        }
    }

    /// The walk cut where the direction moves on: each stretch of `merged`
    /// from one direction's first item to its last.
    fn directions(&self) -> Result<(Vec<Met>, Vec<[usize; 2]>), MatchError> {
        let mut order = self.merged();
        let real = |order: &[Met]| -> Vec<usize> {
            (0..order.len())
                .filter(|&i| !self.item(order[i]).is_step())
                .collect()
        };
        // Start where one direction ends and the next begins.
        let at = real(&order);
        for (k, &i) in at.iter().enumerate() {
            let back = order[at[(k + at.len() - 1) % at.len()]];
            if !self.together(back, order[i])? {
                order.rotate_left(i);
                break;
            }
        }
        let mut found: Vec<Vec<usize>> = Vec::new();
        for i in real(&order) {
            // One direction is every pair of its items' to say.
            let with = match found.last() {
                None => false,
                Some(open) => {
                    let said = open
                        .iter()
                        .map(|&m| Ok((m, self.together(order[m], order[i])?)))
                        .collect::<Result<Vec<_>, MatchError>>()?;
                    let last = said[said.len() - 1].1;
                    if let Some(&(m, _)) = said.iter().find(|&&(_, t)| t != last) {
                        return Err(self.undecided(order[m], order[i], None));
                    }
                    last
                }
            };
            match found.last_mut() {
                Some(open) if with => open.push(i),
                _ => found.push(vec![i]),
            }
        }
        let ends = found.iter().map(|f| [f[0], f[f.len() - 1]]).collect();
        Ok((order, ends))
    }

    /// Where `section` faces once the walk has passed its item `i`.
    fn past(&self, section: usize, i: usize) -> Facing {
        let n = self.loops[section].len();
        let items = &self.items[section];
        match items[i].kind {
            ItemKind::Side { side, .. } | ItemKind::ArcEnd { side, .. } => {
                Facing::Vertex((side + 1) % n)
            }
            ItemKind::ArcStart { side, .. } => Facing::Arc { side, step: 0 },
            ItemKind::Step(Some((side, step))) => Facing::Arc { side, step },
            // Within a corner: the vertex of the side before it.
            ItemKind::Step(None) => self.past(section, (i + items.len() - 1) % items.len()),
        }
    }

    /// Where `section` faces once it has turned past its vertex `v`: along
    /// the side that leaves it, or at that side's far end if it is
    /// straight.
    fn leaving(&self, section: usize, v: usize) -> Facing {
        let lp = self.loops[section];
        match lp[v].kind.get() {
            SweptKind::Line { .. } => Facing::Vertex((v + 1) % lp.len()),
            SweptKind::Arc { .. } => Facing::Arc { side: v, step: 0 },
        }
    }

    /// The struts, each its point on every section, once round.
    fn struts(&self) -> Result<Vec<Laid<T>>, MatchError> {
        let (order, directions) = self.directions()?;
        let mut facing: Vec<Facing> = (0..self.items.len())
            .map(|s| {
                let first = order.iter().find(|m| m.0 == s);
                let i = first.map_or(0, |m| m.1);
                let n = self.items[s].len();
                self.past(s, (i + n - 1) % n)
            })
            .collect();
        let mut laid: Vec<Laid<T>> = Vec::new();
        // The first strut laid since each section's arc was entered: the
        // walk starts part way round some, and comes back to them.
        let mut since = vec![0; self.items.len()];
        let mut done = 0;
        for [from, to] in directions {
            for &(s, i) in &order[done..from] {
                facing[s] = self.past(s, i);
            }
            let here: Vec<Met> = order[from..=to]
                .iter()
                .copied()
                .filter(|&m| !self.item(m).is_step())
                .collect();
            let runs = (0..self.items.len())
                .map(|s| self.run(s, &here, facing[s], &laid[since[s]..], laid.len()))
                .collect::<Result<Vec<_>, _>>()?;
            let at = self.faced(&here);
            for strut in self.across(&runs, &at, laid.len())? {
                if !laid.last().is_some_and(|last| last.same(&strut)) {
                    laid.push(strut);
                }
            }
            for &(s, i) in &order[from..=to] {
                facing[s] = self.past(s, i);
                if let ItemKind::ArcStart { .. } = self.items[s][i].kind {
                    since[s] = laid.len();
                }
            }
            done = to + 1;
        }
        // The first direction's first strut may be the last one's last.
        if laid.len() > 1 && laid[0].same(&laid[laid.len() - 1]) {
            laid.pop();
        }
        // Counted from the first strut at the first section's vertex 0.
        let on = |strut: &Laid<T>| strut.points[0].place == Place::Vertex(0);
        let n = laid.len();
        let first = (0..n).find(|&k| on(&laid[k]) && (n == 1 || !on(&laid[(k + n - 1) % n])));
        laid.rotate_left(first.unwrap_or(0));
        Ok(laid)
    }

    /// What the author drew that faces the direction of the items `here`, on
    /// each section that has something: its first straight side, or else the
    /// arc that starts there, or else the one that ends.
    fn faced(&self, here: &[Met]) -> Vec<Faced> {
        let of = |(section, i): Met| {
            let (rank, by) = match self.items[section][i].kind {
                ItemKind::Side { side, .. } => (0, FacedBy::Side(side)),
                ItemKind::ArcStart { side, .. } => (1, FacedBy::ArcStart(side)),
                ItemKind::ArcEnd { side, .. } => (2, FacedBy::ArcEnd(side)),
                ItemKind::Step(_) => unreachable!("no direction is a step's"),
            };
            (rank, Faced { section, by })
        };
        (0..self.items.len())
            .filter_map(|s| {
                let own = here.iter().filter(|m| m.0 == s).map(|&m| of(m));
                own.min_by_key(|&(rank, _)| rank).map(|(_, at)| at)
            })
            .collect()
    }

    /// What `section` has facing the direction of the items `here`.
    fn run(
        &self,
        section: usize,
        here: &[Met],
        facing: Facing,
        laid: &[Laid<T>],
        next: usize,
    ) -> Result<Run<T>, MatchError> {
        let n = self.loops[section].len();
        let own = || here.iter().filter(|m| m.0 == section).copied();
        if own().next().is_none() {
            return Ok(Run::Point(match facing {
                Facing::Vertex(v) => Point::vertex(v),
                Facing::Arc { side, step } => {
                    self.on_arc(section, [side, step], here[0], laid, next)?
                }
            }));
        }
        let sides: Vec<(usize, T)> = own()
            .filter_map(|m| match self.item(m).kind {
                ItemKind::Side { side, length } => Some((side, length)),
                _ => None,
            })
            .collect();
        if !sides.is_empty() {
            return Ok(Run::Sides(sides));
        }
        let vertex = own().find_map(|m| match self.item(m).kind {
            ItemKind::ArcStart { side, .. } => Some(side),
            ItemKind::ArcEnd { side, .. } => Some((side + 1) % n),
            _ => None,
        });
        Ok(Run::Point(Point::vertex(vertex.unwrap_or(0))))
    }

    /// The point of the arc `side` that faces as the item `to` does, past
    /// the arc's `step`: the arc's vertex, or the point of an earlier
    /// strut, where it is that under the band.
    fn on_arc(
        &self,
        section: usize,
        [side, step]: [usize; 2],
        to: Met,
        laid: &[Laid<T>],
        next: usize,
    ) -> Result<Point<T>, MatchError> {
        let items = &self.items[section];
        let first = items
            .iter()
            .position(|i| matches!(i.kind, ItemKind::ArcStart { side: s, .. } if s == side))
            .unwrap_or(0);
        let (from, dir) = (items[first + step].dir, self.item(to).dir);
        let lp = self.loops[section];
        let SweptKind::Arc { arc, turn, .. } = lp[side].kind.get() else {
            unreachable!("an arc's step is on an arc")
        };
        // Within a step, an eighth of a turn, where the sine gives the angle.
        let part = from.perp_dot(dir).asin() / arc.angle_swept(turn);
        let fraction = eighths::<T>(step) + part;
        let length = side_length(lp, side);
        let earlier = laid
            .iter()
            .rev()
            .map(|strut| strut.points[section])
            .find(|p| matches!(p.end, StrutEnd::Within { side: s, .. } if s == side));
        let after = match earlier {
            Some(
                p @ Point {
                    end: StrutEnd::Within { fraction: f, .. },
                    ..
                },
            ) => Some((p, fraction - f)),
            _ => None,
        };
        let n = lp.len();
        let beside = [
            (Point::vertex(side), fraction),
            (Point::vertex((side + 1) % n), T::one() - fraction),
        ];
        for (point, apart) in beside.into_iter().chain(after) {
            match decide(WrapRead::Ends, Margin::of(apart * length), self.band)
                .map_err(Escalation::erased)
            {
                Ok(Sign::Positive) => {}
                Ok(Sign::Zero | Sign::Negative) => return Ok(point),
                Err(source) => {
                    return Err(self.undecided((section, first), to, Some(source)));
                }
            }
        }
        Ok(Point {
            place: Place::Within(next),
            end: StrutEnd::Within { side, fraction },
        })
    }

    /// The struts of one direction: one where every section is at a point,
    /// and otherwise one at each end of the sides that face it and one
    /// through each vertex between.
    ///
    /// Such a wall is flat, so which points of two parallel sides
    /// correspond moves nothing. A vertex part way along one meets the
    /// point as far along the other, by parts of the whole length, and the
    /// other's own vertex if that is there.
    fn across(
        &self,
        runs: &[Run<T>],
        at: &[Faced],
        next: usize,
    ) -> Result<Vec<Laid<T>>, MatchError> {
        let first = Laid {
            points: runs.iter().map(Run::start).collect(),
            at: at.to_vec(),
        };
        if runs.iter().all(|r| matches!(r, Run::Point(_))) {
            return Ok(vec![first]);
        }
        // Each section's vertices part way along, by the part.
        let mut left: Vec<Vec<T>> = runs
            .iter()
            .map(|r| {
                let mut parts = r.parts();
                parts.reverse();
                parts
            })
            .collect();
        let mut stations: Vec<(T, Vec<bool>)> = Vec::new();
        loop {
            let mut first: Option<(usize, T)> = None;
            for (s, parts) in left.iter().enumerate() {
                if let Some(&p) = parts.last()
                    && first.is_none_or(|(_, q)| steer(WrapRead::First, q - p))
                {
                    first = Some((s, p));
                }
            }
            let Some((s, part)) = first else { break };
            left[s].pop();
            let vertex = (s, runs[s].station(left[s].len()));
            let met = match stations.last() {
                Some((at, whose)) if !whose[s] => {
                    let of = whose.iter().position(|&w| w).unwrap_or(s);
                    !self.apart((part - *at) * runs[s].length(runs[of].total()), vertex)?
                }
                _ => false,
            };
            match stations.last_mut() {
                Some((_, whose)) if met => whose[s] = true,
                _ => {
                    let mut whose = vec![false; runs.len()];
                    whose[s] = true;
                    stations.push((part, whose));
                }
            }
        }
        let mut out = Vec::with_capacity(stations.len() + 2);
        let mut passed = vec![0; runs.len()];
        out.push(first);
        for (part, whose) in &stations {
            for (count, &own) in passed.iter_mut().zip(whose) {
                *count += usize::from(own);
            }
            let at: Vec<Faced> = (runs.iter().enumerate())
                .filter(|&(s, _)| whose[s])
                .map(|(section, r)| Faced {
                    section,
                    by: FacedBy::Vertex(r.past(passed[section])),
                })
                .collect();
            let own = whose.iter().position(|&w| w).unwrap_or(0);
            let of = (own, runs[own].past(passed[own]));
            let points = (runs.iter().enumerate())
                .map(|(s, r)| {
                    if whose[s] {
                        return Ok(Point::vertex(r.past(passed[s])));
                    }
                    r.within((self, s), passed[s], *part, of, next + out.len())
                })
                .collect::<Result<_, _>>()?;
            out.push(Laid { points, at });
        }
        out.push(Laid {
            points: (runs.iter().enumerate())
                .map(|(s, r)| r.end(self.loops[s].len()))
                .collect(),
            at: at.to_vec(),
        });
        Ok(out)
    }

    /// Whether `length` is one at all, `vertex` being the one part way
    /// along a run, by its section and number, that it is measured from.
    fn apart(&self, length: T, (section, vertex): (usize, usize)) -> Result<bool, MatchError> {
        match decide(WrapRead::Ends, Margin::of(length), self.band).map_err(Escalation::erased) {
            Ok(sign) => Ok(sign == Sign::Positive),
            Err(source) => Err(MatchError::StationUndecided {
                at: MatchSite::Vertex {
                    section,
                    loop_index: self.loop_index,
                    vertex,
                },
                source,
            }),
        }
    }
}

/// What one section has facing one direction.
enum Run<T: Real> {
    /// A point.
    Point(Point<T>),
    /// A straight side with its length, or several in line.
    Sides(Vec<(usize, T)>),
}

impl<T: Decide> Run<T> {
    /// Its whole length; `None` of a point.
    fn total(&self) -> Option<T> {
        match self {
            Self::Point(_) => None,
            Self::Sides(sides) => Some(
                sides
                    .iter()
                    .fold(T::zero(), |sum, &(_, length)| sum + length),
            ),
        }
    }

    /// The shorter of its length and another's.
    fn length(&self, other: Option<T>) -> T {
        match (self.total(), other) {
            (Some(a), Some(b)) => a.min(b),
            (Some(a), None) | (None, Some(a)) => a,
            (None, None) => T::zero(),
        }
    }

    /// The vertices part way along it, each by the part of the length
    /// before it.
    fn parts(&self) -> Vec<T> {
        let (Self::Sides(sides), Some(total)) = (self, self.total()) else {
            return Vec::new();
        };
        let mut sum = T::zero();
        sides[..sides.len() - 1]
            .iter()
            .map(|&(_, length)| {
                sum = sum + length;
                sum / total
            })
            .collect()
    }

    /// The vertex past its first `passed` sides, or 0 of a point, which has
    /// none part way along.
    fn past(&self, passed: usize) -> usize {
        match self {
            Self::Point(_) => 0,
            Self::Sides(sides) => sides[passed].0,
        }
    }

    /// Its vertex part way along with `after` more past it.
    fn station(&self, after: usize) -> usize {
        match self {
            Self::Point(_) => 0,
            Self::Sides(sides) => sides[sides.len() - 1 - after].0,
        }
    }

    /// Where it starts.
    fn start(&self) -> Point<T> {
        match self {
            Self::Point(p) => *p,
            Self::Sides(sides) => Point::vertex(sides[0].0),
        }
    }

    /// The point `part` of its length along, on the side past its first
    /// `passed`, or the side's own vertex if it is there: where the strut
    /// `next` goes from the vertex `of` of another section.
    fn within(
        &self,
        (walk, section): (&Walk<'_, T>, usize),
        passed: usize,
        part: T,
        of: (usize, usize),
        next: usize,
    ) -> Result<Point<T>, MatchError> {
        let sides = match self {
            Self::Point(p) => return Ok(*p),
            Self::Sides(sides) => sides,
        };
        let n = walk.loops[section].len();
        let (side, length) = sides[passed];
        let sum = |sides: &[(usize, T)]| sides.iter().fold(T::zero(), |sum, &(_, l)| sum + l);
        let along = part * sum(sides) - sum(&sides[..passed]);
        // A flat wall may end at the vertex as well as beside it.
        if !walk.apart(along, of)? {
            return Ok(Point::vertex(side));
        }
        if !walk.apart(length - along, of)? {
            return Ok(Point::vertex((side + 1) % n));
        }
        Ok(Point {
            place: Place::Within(next),
            end: StrutEnd::Within {
                side,
                fraction: along / length,
            },
        })
    }

    /// The point past all of it, on a loop of `n` sides.
    fn end(&self, n: usize) -> Point<T> {
        match self {
            Self::Point(p) => *p,
            Self::Sides(sides) => Point::vertex((sides[sides.len() - 1].0 + 1) % n),
        }
    }
}

/// One section's round, from its point on every strut.
fn round_of<T: Real>(points: impl Iterator<Item = Point<T>>) -> Round<T> {
    let met: Vec<Point<T>> = points.collect();
    // The points once each, in order, and the struts' places among them.
    let mut order: Vec<Point<T>> = Vec::new();
    let mut at = Vec::with_capacity(met.len());
    for p in &met {
        if order.last().is_none_or(|last| last.place != p.place) {
            order.push(*p);
        }
        at.push(order.len() - 1);
    }
    // The last strut may be back at the first one's point.
    if order.len() > 1 && order[0].place == order[order.len() - 1].place {
        order.pop();
    }
    let n = order.len();
    let zero = (order.iter())
        .position(|p| p.place == Place::Vertex(0))
        .unwrap_or_else(|| unreachable!("a strut passes through every vertex"));
    let shift = if zero == 0 { 0 } else { n - zero };
    order.rotate_left(zero);
    let at: Vec<usize> = at.into_iter().map(|a| a + shift).collect();
    let past = at[0] - at[0] % n;
    Round::new(
        order.into_iter().map(|p| p.end).collect(),
        at.into_iter().map(|a| a - past).collect(),
    )
}

/// **An outline as its reach in a direction is read**: each piece a point,
/// or the arc of a circle about it whose radials are within `half` of
/// `mid`.
struct Reach<T: Real> {
    centre: Vec2<T>,
    arc: Option<ReachArc<T>>,
}

struct ReachArc<T: Real> {
    radius: T,
    mid: Vec2<T>,
    half: T,
}

impl<T: Real> Reach<T> {
    /// The furthest of the pieces along the unit direction `n`.
    fn along(pieces: &[Self], n: Vec2<T>) -> T {
        let one = T::one();
        let of = |p: &Self| {
            let at = p.centre.dot(n);
            p.arc.as_ref().map_or(at, |arc| {
                // Past the arc's last radial its end is the furthest.
                let off = arc.mid.dot(n).max(-one).min(one).acos() - arc.half;
                at + arc.radius * off.max(T::zero()).cos()
            })
        };
        let first = of(&pieces[0]);
        pieces[1..].iter().fold(first, |most, p| most.max(of(p)))
    }
}

/// One hole on one section, for [`keep_clear`].
struct Hole<'a, T: Real> {
    sides: &'a [SweptSeg<T>],
    items: Vec<Item<T>>,
    turned: Turned<T>,
    /// Where the section's origin is in the first section's plane.
    origin: Vec2<T>,
}

impl<T: Decide> Hole<'_, T> {
    fn vertex(&self, v: usize) -> Vec2<T> {
        self.place(self.sides[v].a)
    }

    fn place(&self, p: geom_core::Point2<T>) -> Vec2<T> {
        self.origin + self.turned.of(Vec2::new(p.x, p.y))
    }

    fn pieces(&self) -> Vec<Reach<T>> {
        let corners = (0..self.sides.len()).map(|v| Reach {
            centre: self.vertex(v),
            arc: None,
        });
        let arcs = self.sides.iter().filter_map(|side| match side.kind.get() {
            SweptKind::Line { .. } => None,
            SweptKind::Arc { arc, turn, radials } => {
                let half = T::from_f64(0.5);
                Some(Reach {
                    centre: self.place(arc.centre),
                    arc: Some(ReachArc {
                        radius: arc.radius,
                        mid: self.turned.of(arc.radial_from(radials[0], half).get()),
                        half: arc.angle_swept(turn) * half,
                    }),
                })
            }
        });
        corners.chain(arcs).collect()
    }

    /// The mean of its vertices.
    fn middle(&self) -> Vec2<T> {
        let n = self.sides.len();
        (1..n).fold(self.vertex(0), |sum, v| sum + self.vertex(v)) / T::integer(n)
    }

    /// The centre and radius of what is furthest where the hole faces
    /// `facing`.
    fn at(&self, facing: Facing) -> (Vec2<T>, T) {
        match facing {
            Facing::Vertex(v) => (self.vertex(v), T::zero()),
            Facing::Arc { side, .. } => match self.sides[side].kind.get() {
                SweptKind::Arc { arc, .. } => (self.place(arc.centre), arc.radius),
                SweptKind::Line { .. } => unreachable!("an arc's step is on an arc"),
            },
        }
    }

    /// The directions its straight sides face, away from the hole.
    fn normals(&self) -> impl Iterator<Item = Vec2<T>> + '_ {
        self.sides.iter().filter_map(|side| match side.kind.get() {
            // A hole is walked clockwise, so what it encloses is on the
            // right and away from it is on the left.
            SweptKind::Line { stride } => {
                Some(self.turned.of(stride.director().quarter_turn().get()))
            }
            SweptKind::Arc { .. } => None,
        })
    }
}

/// Two holes on one section, and the difference of the two: the vectors
/// from a point of the second to a point of the first. They are apart
/// where it does not hold zero.
struct Pair<T: Real> {
    pieces: [Vec<Reach<T>>; 2],
    /// The difference's own corners and arcs, each by centre and radius.
    difference: Vec<(Vec2<T>, T)>,
    /// The directions its straight sides face.
    normals: Vec<Vec2<T>>,
    /// From the middle of the first hole to the second's.
    between: Vec2<T>,
}

impl<T: Decide> Pair<T> {
    fn of(a: &Hole<'_, T>, b: &Hole<'_, T>, band: Band) -> Self {
        // The second hole turned half round faces the other way.
        let turned = |items: &[Item<T>]| {
            (items.iter())
                .map(|i| Item { dir: -i.dir, ..*i })
                .collect::<Vec<_>>()
        };
        let walk = Walk {
            loops: vec![a.sides, b.sides],
            items: vec![a.items.clone(), turned(&b.items)],
            loop_index: 1,
            band,
        };
        let order = walk.merged();
        let first = |s: usize| {
            let n = walk.items[s].len();
            walk.past(s, (walk.start(s) + n - 1) % n)
        };
        let mut facing = [first(0), first(1)];
        // What faces one direction, once for each two that do.
        let mut met: Vec<[Facing; 2]> = Vec::new();
        let whole = |f: Facing| match f {
            Facing::Arc { side, .. } => Facing::Arc { side, step: 0 },
            Facing::Vertex(_) => f,
        };
        for (s, i) in order {
            let before = facing;
            facing[s] = walk.past(s, i);
            if matches!(walk.items[s][i].kind, ItemKind::Step(_)) {
                continue;
            }
            // The order of two directions that the band does not tell apart
            // is either one's, so what the other order meets is here too.
            for k in [before, facing] {
                for step in [0, 1] {
                    let next = |s: usize, f: Facing| match f {
                        _ if step == 0 => f,
                        Facing::Vertex(v) => walk.leaving(s, v),
                        Facing::Arc { side, .. } => {
                            Facing::Vertex((side + 1) % walk.loops[s].len())
                        }
                    };
                    for at in [[k[0], next(1, k[1])], [next(0, k[0]), k[1]]] {
                        let at = at.map(whole);
                        if !met.contains(&at) {
                            met.push(at);
                        }
                    }
                }
            }
        }
        Self {
            pieces: [a.pieces(), b.pieces()],
            difference: (met.iter())
                .map(|&[f, g]| {
                    let ((p, r), (q, t)) = (a.at(f), b.at(g));
                    (p - q, r + t)
                })
                .collect(),
            between: b.middle() - a.middle(),
            normals: a.normals().chain(b.normals().map(|n| -n)).collect(),
        }
    }

    /// How far the second hole is past the first along `n`, less than zero
    /// where they overlap there.
    fn gap(&self, n: Vec2<T>) -> T {
        -(Reach::along(&self.pieces[0], n) + Reach::along(&self.pieces[1], -n))
    }
}

/// **Two holes keep clear of each other across a slab exactly where one
/// direction parts them on both of its sections.**
///
/// The slice at height `t` of a wrapped hole is the blend of its two
/// sections, so the difference of two holes' slices is the blend of their
/// differences there, `(1 − t)·D₀ + t·D₁`. Some slice's holds zero exactly
/// where the convex hull of `D₀` and `D₁` does, and where that does not, a
/// line parts it from zero. The gap is that hull's distance from zero, and
/// the direction that gives it is square to one of its sides, a side of
/// `D₀` or `D₁` or a line that touches both, or runs to a corner or an arc
/// of one: every one of them is tried, and any that parts them is proof.
///
/// # Errors
///
/// [`MatchError::HolesCross`] where they touch or cross, and
/// [`MatchError::HolesUndecided`] where the gap is in the band.
pub(crate) fn keep_clear<T: Decide>(
    sections: &[Sides<T>],
    places: &[SketchPlane<T>],
    band: Band,
) -> Result<(), MatchError> {
    let first = &places[0];
    let holes = (sections.iter().enumerate())
        .map(|(section, s)| {
            let from = places[section].origin() - first.origin();
            let origin = Vec2::new(from.dot(first.u().get()), from.dot(first.v().get()));
            (s.iter().enumerate().skip(1))
                .map(|(l, sides)| {
                    let turned = in_first_plane(places, section, sides, band)?;
                    Ok(Hole {
                        sides,
                        items: items(sides, turned, (section, l), band)?,
                        turned,
                        origin,
                    })
                })
                .collect::<Result<Vec<_>, MatchError>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    for slab in 0..sections.len() - 1 {
        for a in 0..holes[slab].len() {
            for b in a + 1..holes[slab].len() {
                let pairs = [slab, slab + 1].map(|s| Pair::of(&holes[s][a], &holes[s][b], band));
                let holes = [a + 1, b + 1];
                let read = clearance(&pairs, band).and_then(|gap| {
                    decide(WrapRead::HolesApart, Margin::of(gap), band).map_err(Escalation::erased)
                });
                match read {
                    Ok(Sign::Positive) => {}
                    Ok(Sign::Zero | Sign::Negative) => {
                        return Err(MatchError::HolesCross { holes, slab });
                    }
                    Err(source) => {
                        return Err(MatchError::HolesUndecided {
                            holes,
                            slab,
                            source,
                        });
                    }
                }
            }
        }
    }
    Ok(())
}

/// The widest gap that one direction leaves between two holes on both
/// sections of a slab ([`keep_clear`]).
///
/// # Errors
///
/// The reading of a length between two corners or arcs that is in the
/// band, so that no direction can be read off it.
fn clearance<T: Decide>(pairs: &[Pair<T>; 2], band: Band) -> Result<T, Indeterminate> {
    // The direction of `v` and its length; `None` where it has none.
    let direction = |v: Vec2<T>| {
        let (unit, length) = v.direction_and_length();
        let read = decide(WrapRead::Length, Margin::of(length), band).map_err(Escalation::erased);
        read.map(|sign| (sign == Sign::Positive).then_some((unit, length)))
    };
    let gap = |n: Vec2<T>| pairs[0].gap(n).min(pairs[1].gap(n));
    // Most holes are parted square to the line between them.
    let (between, length) = (pairs[0].between + pairs[1].between).direction_and_length();
    if steer(WrapRead::Plainly, length - T::from_f64(band.escalate())) {
        let plain = gap(between);
        if steer(
            WrapRead::Plainly,
            plain - T::from_f64(2.0 * band.escalate()),
        ) {
            return Ok(plain);
        }
    }
    let mut tried: Vec<T> = (pairs.iter().flat_map(|p| &p.normals))
        .map(|&n| gap(n))
        .collect();
    // Away from a corner or an arc of a difference. One at zero has no such
    // direction: the holes meet there, and its sides' own say how.
    for &(c, _) in pairs.iter().flat_map(|p| &p.difference) {
        if let Some((n, _)) = direction(-c)? {
            tried.push(gap(n));
        }
    }
    // Square to a line that touches one of each from one side: where it
    // reaches as far along as the other, `c₀·n + r₀ = c₁·n + r₁`. Where one
    // holds the other there is none, and the direction tried is one more.
    let one = T::one();
    for &(c0, r0) in &pairs[0].difference {
        for &(c1, r1) in &pairs[1].difference {
            let Some((along, length)) = direction(c0 - c1)? else {
                continue;
            };
            let cos = ((r1 - r0) / length).max(-one).min(one);
            let sin = (one - cos.powi(2)).max(T::zero()).sqrt();
            let across = Vec2::new(-along.y, along.x) * sin;
            tried.extend([along * cos + across, along * cos - across].map(gap));
        }
    }
    let mut tried = tried.into_iter();
    let first = tried
        .next()
        .unwrap_or_else(|| unreachable!("two holes differ by a corner or an arc"));
    Ok(tried.fold(first, T::max))
}
