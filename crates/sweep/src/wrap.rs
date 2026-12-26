//! **The match `wrap`** (`crates/sweep/README.md`, "What `wrap` decides"):
//! two points correspond where the outlines face the same way.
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
//! its normals turned a quarter ([`outline`]). Which directions, points
//! and vertices are one is [`mod@alike`]'s to say, which holds the match
//! to one answer however its sections are written.

mod alike;
mod holes;
mod outline;

use geom_core::decision::Escalation;
use geom_core::k_stats::{Pick, steer_at};
use geom_core::{Band, Decide, Indeterminate, Margin, Real, Sign, Vec2};
use profile::SketchPlane;

use alike::{Told, alike};
use outline::{Facing, Item, ItemKind, Met, Outline, Turn, eighths, merged};

use crate::skin::Sides;
use crate::strut::{MatchError, MatchSite, Round, StrutEnd, Struts, side_length};
use crate::swept::{SweptKind, decide};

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
        /// (ledger row F79).
        Near,
        /// Which of two near directions, or of two points along a run,
        /// the walk meets first. A choice (F79).
        First,
        /// Whether two things are so far apart that all past the second
        /// are apart from the first as well. A choice (F79).
        Past,
        /// Whether two sides, or two arcs' ends, face one direction: how
        /// far apart the struts would be that joined them each way.
        Apart,
        /// Whether an arc of another section tells apart two that do: how
        /// far off its surface a wall is that meets it where they face
        /// between them, `R·sin²θ/2`.
        Bulge,
        /// Whether two points of one arc or one straight run are apart, by
        /// the length between them.
        Ends,
        /// Whether two corners or arcs of the two holes' differences are
        /// apart, so that a line from one to the other has a direction.
        Length,
        /// Whether the line between two holes' middles parts them plainly,
        /// and no other direction is tried.
        Plainly,
        /// Whether two holes keep clear of each other between two
        /// sections, by the widest gap one direction leaves on both.
        HolesApart,
    }
}

/// Which way a search goes on, by whether `margin` is above zero: nothing
/// rests on the answer that is not decided besides (ledger row F79).
fn picks<T: Decide>(what: WrapRead, margin: T) -> bool {
    geom_core::k_stats::steer(what, Margin::of(margin), "F79") == Pick::Positive
}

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

/// The piece of a [`Faced`], in the loop's canonical numbering. Where
/// several pieces of a section face one way, the first of these that one of
/// them is speaks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
/// one there, in the sections' order.
pub(crate) type FacedStruts = Vec<Vec<Faced>>;

/// **The struts of a wrapped loft.** At v-degree 1, where every slice of a
/// slab is a blend of its two sections, its holes are held to keep clear of
/// each other ([`holes::keep_clear`]).
///
/// # Errors
///
/// [`MatchError::NotParallel`] and [`MatchError::ParallelUndecided`] of the
/// planes, [`MatchError::NotConvex`] and [`MatchError::ConvexUndecided`] of
/// an outline, [`MatchError::FacingUndecided`] and
/// [`MatchError::StationUndecided`] where the band does not decide which
/// pieces of the sections meet, and [`MatchError::HolesCross`] and
/// [`MatchError::HolesUndecided`] of two holes.
pub(crate) fn struts<T: Decide>(
    sections: &[Sides<T>],
    places: &[SketchPlane<T>],
    v_degree: usize,
    band: Band,
) -> Result<Struts<T>, MatchError> {
    let loops = sections[0].len();
    // Whether the match `in_order` has the vertices to join.
    let in_order =
        (0..loops).all(|l| (sections.iter()).all(|s| s[l].len() == sections[0][l].len()));
    let outlines = (0..loops)
        .map(|l| {
            (sections.iter().enumerate())
                .map(|(s, section)| Outline::of(&section[l], places, (s, l), in_order, band))
                .collect::<Result<Vec<_>, _>>()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let (rounds, faced) = (outlines.iter().enumerate())
        .map(|(loop_index, outlines)| {
            Wrap {
                outlines,
                loop_index,
                band,
            }
            .rounds()
        })
        .collect::<Result<(Vec<_>, Vec<_>), _>>()?;
    if v_degree == 1 {
        holes::keep_clear(&outlines[1..], band)?;
    }
    Ok(Struts::new(rounds).at(faced))
}

/// One loop of every section, to be matched.
struct Wrap<'a, T: Real> {
    outlines: &'a [Outline<'a, T>],
    loop_index: usize,
    band: Band,
}

/// One direction that something faces.
struct Direction<T: Real> {
    /// What faces it, by section and item.
    items: Vec<Met>,
    /// Itself, where those are one only under the band: their mean, each
    /// weighed by its reach, so that the longest side says most and no
    /// order of them says anything.
    dir: Vec2<T>,
}

/// What one section has facing one direction.
#[derive(Clone)]
enum Faces<T> {
    /// A vertex.
    Vertex(usize),
    /// A point `fraction` along the arc `side`.
    Arc { side: usize, fraction: T },
    /// A straight side with its length, or several in line.
    Run(Vec<(usize, T)>),
}

/// Where a strut meets one section.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Place {
    Vertex(usize),
    /// At a point of [`Wrap::settled`]'s.
    Within(usize),
}

/// One strut: its place on every section, and what it is at.
struct Laid {
    places: Vec<Place>,
    at: Vec<Faced>,
}

/// A point to place on an arc or a run, or a vertex of it.
#[derive(Clone, Copy)]
enum Mark {
    Vertex(usize),
    /// Where the struts of this direction, or through this group of
    /// vertices, go.
    Struts(usize),
}

impl<T: Decide> Wrap<'_, T> {
    fn item(&self, (section, i): Met) -> &Item<T> {
        &self.outlines[section].items[i]
    }

    /// The side that item is of, to name.
    fn site(&self, met: Met) -> MatchSite {
        match self.item(met).side() {
            Some(side) => MatchSite::Side {
                section: met.0,
                loop_index: self.loop_index,
                side,
            },
            None => unreachable!("a corner's own directions are compared with nothing"),
        }
    }

    fn undecided(&self, a: Met, b: Met, source: Option<Indeterminate>) -> MatchError {
        MatchError::FacingUndecided {
            sides: [self.site(a), self.site(b)],
            source,
        }
    }

    /// Whether `lever` times `sine` is past the band, so that all further
    /// on, for which it is the least lever, is apart as well.
    fn is_past(&self, margin: T) -> Told {
        match steer_at(WrapRead::Past, Margin::of(margin), "F79", self.band) {
            Pick::Positive => Told::Past,
            Pick::Negative | Pick::Tie => Told::Apart,
        }
    }

    /// Every direction that something faces, in order, with the sections'
    /// whole walk from the first one on.
    fn directions(&self) -> Result<(Vec<Met>, Vec<Direction<T>>), MatchError> {
        let walks: Vec<&[Item<T>]> = self.outlines.iter().map(|o| o.items.as_slice()).collect();
        let mut order = merged(&walks);
        let faced: Vec<Met> = (order.iter().copied())
            .filter(|&m| !self.item(m).is_step())
            .collect();
        let least = (faced.iter())
            .map(|&m| self.item(m).reach())
            .reduce(T::min)
            .unwrap_or_else(|| unreachable!("an outline has a side"));
        let groups = alike(
            faced.len(),
            true,
            |i, j| {
                let (a, b) = (faced[i], faced[j]);
                let turn = self.item(a).turn_to(self.item(b), self.band);
                Ok(match turn.map_err(|e| self.undecided(a, b, Some(e)))? {
                    Turn::None => Told::Same,
                    // The next in order is a quarter turn on or more, up to
                    // a whole one, where the sine is below zero.
                    Turn::Far(_) | Turn::By(Sign::Negative | Sign::Zero) => Told::Past,
                    Turn::By(Sign::Positive) => {
                        self.is_past(self.item(a).dir.perp_dot(self.item(b).dir) * least)
                    }
                })
            },
            |i, j| self.undecided(faced[i], faced[j], None),
        )?;
        let first = faced[groups[0][0]];
        let at = (order.iter().position(|&m| m == first))
            .unwrap_or_else(|| unreachable!("the walk meets every item"));
        order.rotate_left(at);
        let directions = (groups.into_iter())
            .map(|group| {
                let items: Vec<Met> = group.into_iter().map(|i| faced[i]).collect();
                let sum = |m: &Met| self.item(*m).dir * self.item(*m).reach();
                let dir = items[1..]
                    .iter()
                    .fold(sum(&items[0]), |total, m| total + sum(m))
                    .normalize();
                Direction { items, dir }
            })
            .collect();
        Ok((order, directions))
    }

    /// What each section has facing each direction, `[direction][section]`.
    fn faces(
        &self,
        order: &[Met],
        directions: &[Direction<T>],
    ) -> Result<Vec<Vec<Faces<T>>>, MatchError> {
        let mut facing: Vec<Facing> = (self.outlines.iter().enumerate())
            .map(|(s, o)| {
                let first = (order.iter().find(|m| m.0 == s))
                    .unwrap_or_else(|| unreachable!("every section is walked"));
                o.past((first.1 + o.items.len() - 1) % o.items.len())
            })
            .collect();
        let mut walk = order.iter().copied().peekable();
        let mut out = Vec::with_capacity(directions.len());
        for to in directions {
            out.push(
                (0..self.outlines.len())
                    .map(|s| self.face(s, facing[s], to))
                    .collect::<Result<Vec<_>, _>>()?,
            );
            // On past every item of the direction.
            let mut left = to.items.len();
            while left > 0 {
                let Some((s, i)) = walk.next() else {
                    unreachable!("the walk meets every item of every direction")
                };
                facing[s] = self.outlines[s].past(i);
                left -= usize::from(to.items.contains(&(s, i)));
            }
            // And on to the next one's first.
            while let Some((s, i)) = walk.next_if(|&m| self.item(m).is_step()) {
                facing[s] = self.outlines[s].past(i);
            }
        }
        Ok(out)
    }

    /// What section `s` has facing `to`, having faced `facing` before it.
    fn face(&self, s: usize, facing: Facing, to: &Direction<T>) -> Result<Faces<T>, MatchError> {
        let outline = &self.outlines[s];
        let own = || {
            to.items
                .iter()
                .filter(|m| m.0 == s)
                .map(|&m| self.item(m).kind)
        };
        let run: Vec<(usize, T)> = own()
            .filter_map(|kind| match kind {
                ItemKind::Side { side, length } => Some((side, length)),
                _ => None,
            })
            .collect();
        if !run.is_empty() {
            return Ok(Faces::Run(run));
        }
        // An arc starts at its side's vertex and ends at the next.
        let vertex = own().find_map(|kind| match kind {
            ItemKind::ArcStart { side, .. } => Some(side),
            ItemKind::ArcEnd { side, .. } => Some((side + 1) % outline.len()),
            _ => None,
        });
        let (side, step) = match (vertex, facing) {
            (Some(v), _) | (None, Facing::Vertex(v)) => return Ok(Faces::Vertex(v)),
            (None, Facing::Arc { side, step }) => (side, step),
        };
        let SweptKind::Arc { arc, turn, .. } = outline.sides[side].kind.get() else {
            unreachable!("only an arc is walked in steps")
        };
        // The wall over a side that `to` stands for goes to the point that
        // faces `to`, and not to the one that faces the side. It leaves the
        // surface that touches both by how far the arc falls away between.
        if to.items.len() > 1 {
            for &m in &to.items {
                let sine = to.dir.perp_dot(self.item(m).dir);
                let off = arc.radius * sine.powi(2) * T::from_f64(0.5);
                let read = decide(WrapRead::Bulge, Margin::of(off), self.band);
                let other = to.items[usize::from(m == to.items[0])];
                match read.map_err(Escalation::erased) {
                    Ok(Sign::Zero | Sign::Negative) => {}
                    Ok(Sign::Positive) => return Err(self.undecided(m, other, None)),
                    Err(source) => return Err(self.undecided(m, other, Some(source))),
                }
            }
        }
        // Within a step, an eighth of a turn, where the sine gives the
        // angle.
        let part = outline.at_step(side, step).perp_dot(to.dir).asin() / arc.angle_swept(turn);
        Ok(Faces::Arc {
            side,
            fraction: eighths::<T>(step) + part,
        })
    }

    /// **The points of one arc or one run that struts go to**, each mark
    /// with how far along the whole `length` it is: which are one, and
    /// which are a vertex. `undecided` refuses for two marks.
    fn settled(
        &self,
        mut marks: Vec<(T, Mark)>,
        length: T,
        undecided: impl Fn(Mark, Mark, Option<Indeterminate>) -> MatchError,
    ) -> Result<Vec<(T, Vec<Mark>)>, MatchError> {
        // In order along it, by insertion.
        for i in 1..marks.len() {
            let mut at = i;
            while at > 0 && picks(WrapRead::First, marks[at - 1].0 - marks[at].0) {
                marks.swap(at - 1, at);
                at -= 1;
            }
        }
        let groups = alike(
            marks.len(),
            false,
            |i, j| {
                let ((f, a), (g, b)) = (marks[i], marks[j]);
                // Two vertices are apart, the section being valid.
                if let (Mark::Vertex(_), Mark::Vertex(_)) = (a, b) {
                    return Ok(Told::Apart);
                }
                let read = decide(WrapRead::Ends, Margin::of((g - f) * length), self.band)
                    .map_err(|e| undecided(a, b, Some(Escalation::erased(e))))?;
                Ok(match read {
                    Sign::Zero => Told::Same,
                    Sign::Positive | Sign::Negative => Told::Past,
                })
            },
            |i, j| undecided(marks[i].1, marks[j].1, None),
        )?;
        Ok((groups.into_iter())
            .map(|group| {
                let of: Vec<Mark> = group.iter().map(|&i| marks[i].1).collect();
                let sum = group[1..]
                    .iter()
                    .fold(marks[group[0]].0, |sum, &i| sum + marks[i].0);
                (sum / T::integer(group.len()), of)
            })
            .collect())
    }

    /// The rounds of the loop, one per section, strut `k` of each being one
    /// strut, and what each strut is at.
    fn rounds(&self) -> Result<(Vec<Round<T>>, FacedStruts), MatchError> {
        let (order, directions) = self.directions()?;
        let faces = self.faces(&order, &directions)?;
        // Every point within a side that a strut goes to.
        let mut within: Vec<StrutEnd<T>> = Vec::new();
        let on_arcs = self.on_arcs(&directions, &faces, &mut within)?;
        let mut laid: Vec<Laid> = Vec::new();
        for ((to, faces), on_arcs) in directions.iter().zip(&faces).zip(&on_arcs) {
            for strut in self.across(to, faces, on_arcs, &mut within)? {
                match laid.last_mut() {
                    Some(last) if last.places == strut.places => last.at.extend(strut.at),
                    _ => laid.push(strut),
                }
            }
        }
        // The first direction's first strut may be the last one's last.
        if laid.len() > 1
            && laid[0].places == laid[laid.len() - 1].places
            && let Some(last) = laid.pop()
        {
            laid[0].at.extend(last.at);
        }
        // Counted from the first strut at the first section's vertex 0.
        let on = |strut: &Laid| strut.places[0] == Place::Vertex(0);
        let n = laid.len();
        let first = (0..n)
            .find(|&k| on(&laid[k]) && (n == 1 || !on(&laid[(k + n - 1) % n])))
            .unwrap_or_else(|| unreachable!("a strut goes through every vertex"));
        laid.rotate_left(first);
        let rounds = (0..self.outlines.len())
            .map(|s| round_of(laid.iter().map(|strut| strut.places[s]), &within))
            .collect();
        let faced = (laid.into_iter())
            .map(|Laid { mut at, .. }| {
                at.sort_by_key(|f| (f.section, f.by));
                at.dedup_by_key(|f| f.section);
                at
            })
            .collect();
        Ok((rounds, faced))
    }

    /// Where the struts of each direction meet each section that faces it
    /// part way along an arc, `[direction][section]`: at a point of the
    /// arc, which those of another direction may share, or at a vertex.
    fn on_arcs(
        &self,
        directions: &[Direction<T>],
        faces: &[Vec<Faces<T>>],
        within: &mut Vec<StrutEnd<T>>,
    ) -> Result<Vec<Vec<Option<Place>>>, MatchError> {
        let mut out = vec![vec![None; self.outlines.len()]; directions.len()];
        for (s, outline) in self.outlines.iter().enumerate() {
            let n = outline.len();
            for side in 0..n {
                let mut marks: Vec<(T, Mark)> = (faces.iter().enumerate())
                    .filter_map(|(d, faces)| match faces[s] {
                        Faces::Arc { side: on, fraction } if on == side => {
                            Some((fraction, Mark::Struts(d)))
                        }
                        _ => None,
                    })
                    .collect();
                if marks.is_empty() {
                    continue;
                }
                marks.extend([
                    (T::zero(), Mark::Vertex(side)),
                    (T::one(), Mark::Vertex((side + 1) % n)),
                ]);
                let site = |mark| match mark {
                    Mark::Vertex(_) => MatchSite::Side {
                        section: s,
                        loop_index: self.loop_index,
                        side,
                    },
                    Mark::Struts(d) => self.site(directions[d].items[0]),
                };
                let length = side_length(outline.sides, side);
                for (fraction, group) in
                    self.settled(marks, length, |a, b, source| MatchError::FacingUndecided {
                        sides: [site(a), site(b)],
                        source,
                    })?
                {
                    let place = place(&group, StrutEnd::Within { side, fraction }, within);
                    for mark in group {
                        if let Mark::Struts(d) = mark {
                            out[d][s] = Some(place);
                        }
                    }
                }
            }
        }
        Ok(out)
    }

    /// **The struts of one direction**: one where every section is at a
    /// point, and otherwise one at each end of the sides that face it and
    /// one through each vertex between.
    ///
    /// Such a wall is flat, so which points of two parallel sides
    /// correspond moves nothing. A vertex part way along one meets the
    /// point as far along the other, by parts of the whole length, and the
    /// other's own vertex if that is there.
    fn across(
        &self,
        to: &Direction<T>,
        faces: &[Faces<T>],
        on_arcs: &[Option<Place>],
        within: &mut Vec<StrutEnd<T>>,
    ) -> Result<Vec<Laid>, MatchError> {
        let runs: Vec<(usize, &[(usize, T)])> = (faces.iter().enumerate())
            .filter_map(|(s, f)| match f {
                Faces::Run(sides) => Some((s, sides.as_slice())),
                Faces::Vertex(_) | Faces::Arc { .. } => None,
            })
            .collect();
        let stations = self.stations(&runs)?;
        let struts = if runs.is_empty() {
            1
        } else {
            stations.len() + 2
        };
        // Each section's places on these struts.
        let on = (faces.iter().zip(on_arcs).enumerate())
            .map(|(s, (faces, on_arc))| {
                Ok(match (faces, on_arc) {
                    (Faces::Vertex(v), _) => vec![Place::Vertex(*v); struts],
                    (Faces::Arc { .. }, Some(place)) => vec![*place; struts],
                    (Faces::Arc { .. }, None) => {
                        unreachable!("every point on an arc is settled")
                    }
                    (Faces::Run(sides), _) => {
                        let mut on = vec![Place::Vertex(sides[0].0)];
                        on.extend(self.along(s, sides, &stations, within)?);
                        on.push(Place::Vertex(self.end_of(s, sides)));
                        on
                    }
                })
            })
            .collect::<Result<Vec<Vec<Place>>, MatchError>>()?;
        let faced = self.faced(to);
        Ok((0..struts)
            .map(|k| Laid {
                places: on.iter().map(|on| on[k]).collect(),
                at: if k == 0 || k + 1 == struts {
                    faced.clone()
                } else {
                    (stations[k - 1].of.iter())
                        .map(|&(section, vertex)| Faced {
                            section,
                            by: FacedBy::Vertex(vertex),
                        })
                        .collect()
                },
            })
            .collect())
    }

    /// What the author drew that faces `to`, on each section that has
    /// something: its first straight side, or else the arc that starts
    /// there, or else the one that ends ([`FacedBy`]'s order).
    fn faced(&self, to: &Direction<T>) -> Vec<Faced> {
        let of = |&(section, i): &Met| Faced {
            section,
            by: match self.outlines[section].items[i].kind {
                ItemKind::Side { side, .. } => FacedBy::Side(side),
                ItemKind::ArcStart { side, .. } => FacedBy::ArcStart(side),
                ItemKind::ArcEnd { side, .. } => FacedBy::ArcEnd(side),
                ItemKind::Step(_) => unreachable!("no direction is a step's"),
            },
        };
        to.items.iter().map(of).collect()
    }

    /// The vertex that a run of section `s` ends at.
    fn end_of(&self, s: usize, sides: &[(usize, T)]) -> usize {
        (sides[sides.len() - 1].0 + 1) % self.outlines[s].len()
    }

    /// The vertices part way along `runs`, the parallel runs of one
    /// direction by section: which of them one strut goes through.
    fn stations(&self, runs: &[(usize, &[(usize, T)])]) -> Result<Vec<Station<T>>, MatchError> {
        struct Of<T> {
            section: usize,
            vertex: usize,
            part: T,
            /// The whole length of its run.
            total: T,
        }
        let mut all: Vec<Of<T>> = Vec::new();
        for &(section, sides) in runs {
            let total = total(sides);
            for (vertex, part) in inner(sides) {
                all.push(Of {
                    section,
                    vertex,
                    part,
                    total,
                });
            }
        }
        for i in 1..all.len() {
            let mut at = i;
            while at > 0 && picks(WrapRead::First, all[at - 1].part - all[at].part) {
                all.swap(at - 1, at);
                at -= 1;
            }
        }
        let Some(least) = all.iter().map(|v| v.total).reduce(T::min) else {
            return Ok(Vec::new());
        };
        let undecided = |v: &Of<T>, source| MatchError::StationUndecided {
            at: MatchSite::Vertex {
                section: v.section,
                loop_index: self.loop_index,
                vertex: v.vertex,
            },
            source,
        };
        let groups = alike(
            all.len(),
            false,
            |i, j| {
                let (a, b) = (&all[i], &all[j]);
                // Two vertices of one section are apart, it being valid.
                if a.section == b.section {
                    return Ok(Told::Apart);
                }
                let on = b.part - a.part;
                let read = decide(
                    WrapRead::Ends,
                    Margin::of(on * a.total.min(b.total)),
                    self.band,
                )
                .map_err(|e| undecided(b, Some(Escalation::erased(e))))?;
                Ok(match read {
                    Sign::Zero => Told::Same,
                    Sign::Positive => self.is_past(on * least),
                    Sign::Negative => Told::Past,
                })
            },
            |_, j| undecided(&all[j], None),
        )?;
        Ok((groups.into_iter())
            .map(|group| {
                let of = || group.iter().map(|&i| &all[i]);
                let weight = of().fold(T::zero(), |sum, v| sum + v.total);
                Station {
                    part: of().fold(T::zero(), |sum, v| sum + v.part * v.total) / weight,
                    of: of().map(|v| (v.section, v.vertex)).collect(),
                }
            })
            .collect())
    }

    /// Where the strut of each of `stations` goes on section `s`'s run.
    fn along(
        &self,
        s: usize,
        sides: &[(usize, T)],
        stations: &[Station<T>],
        within: &mut Vec<StrutEnd<T>>,
    ) -> Result<Vec<Place>, MatchError> {
        // Its own vertex, where it has one there.
        let own = |station: &Station<T>| {
            let vertex = station.of.iter().find(|&&(section, _)| section == s);
            vertex.map(|&(_, vertex)| Place::Vertex(vertex))
        };
        let mut out: Vec<Option<Place>> = stations.iter().map(own).collect();
        let mut marks: Vec<(T, Mark)> = (stations.iter().enumerate())
            .filter(|&(k, _)| out[k].is_none())
            .map(|(k, station)| (station.part, Mark::Struts(k)))
            .collect();
        if !marks.is_empty() {
            let total = total(sides);
            marks.extend(inner(sides).map(|(v, part)| (part, Mark::Vertex(v))));
            marks.extend([
                (T::zero(), Mark::Vertex(sides[0].0)),
                (T::one(), Mark::Vertex(self.end_of(s, sides))),
            ]);
            let undecided = |a, b, source| {
                let ((Mark::Struts(k), _) | (_, Mark::Struts(k))) = (a, b) else {
                    unreachable!("two vertices are not compared")
                };
                let (section, vertex) = stations[k].of[0];
                MatchError::StationUndecided {
                    at: MatchSite::Vertex {
                        section,
                        loop_index: self.loop_index,
                        vertex,
                    },
                    source,
                }
            };
            // The side it is on, by place in the run, and how far along the
            // run that starts.
            let (mut on, mut from) = (0, T::zero());
            for (part, group) in self.settled(marks, total, undecided)? {
                let (side, length) = sides[on];
                let end = StrutEnd::Within {
                    side,
                    fraction: (part * total - from) / length,
                };
                let place = place(&group, end, within);
                let passed = |mark: &Mark| matches!(mark, Mark::Vertex(v) if *v != sides[0].0);
                if group.iter().any(passed) && on + 1 < sides.len() {
                    on += 1;
                    from = from + length;
                }
                for mark in group {
                    if let Mark::Struts(k) = mark {
                        out[k] = Some(place);
                    }
                }
            }
        }
        Ok((out.into_iter())
            .map(|place| place.unwrap_or_else(|| unreachable!("every mark is in a group")))
            .collect())
    }
}

/// One strut part way along the parallel runs of one direction.
struct Station<T> {
    /// How far along each run it is.
    part: T,
    /// The vertices it goes through, by section.
    of: Vec<(usize, usize)>,
}

/// The whole length of a run.
fn total<T: Real>(sides: &[(usize, T)]) -> T {
    sides
        .iter()
        .fold(T::zero(), |sum, &(_, length)| sum + length)
}

/// The vertices part way along a run, each with the part of the whole
/// length before it.
fn inner<T: Real>(sides: &[(usize, T)]) -> impl Iterator<Item = (usize, T)> + '_ {
    let total = total(sides);
    (1..sides.len()).map(move |k| (sides[k].0, self::total(&sides[..k]) / total))
}

/// The one place of a group of marks: its vertex, or `end`, a new point
/// within a side.
fn place<T: Real>(group: &[Mark], end: StrutEnd<T>, within: &mut Vec<StrutEnd<T>>) -> Place {
    let vertex = group.iter().find_map(|mark| match mark {
        Mark::Vertex(v) => Some(Place::Vertex(*v)),
        Mark::Struts(_) => None,
    });
    vertex.unwrap_or_else(|| {
        within.push(end);
        Place::Within(within.len() - 1)
    })
}

/// One section's round, from its place on every strut, `within` holding the
/// points within a side.
fn round_of<T: Real>(places: impl Iterator<Item = Place>, within: &[StrutEnd<T>]) -> Round<T> {
    let met: Vec<Place> = places.collect();
    // The places once each, in order, and the struts' among them.
    let mut order: Vec<Place> = Vec::new();
    let mut at = Vec::with_capacity(met.len());
    for &p in &met {
        if order.last() != Some(&p) {
            order.push(p);
        }
        at.push(order.len() - 1);
    }
    // The last strut may be back at the first one's point.
    if order.len() > 1 && order.first() == order.last() {
        order.pop();
    }
    let n = order.len();
    let zero = (order.iter())
        .position(|&p| p == Place::Vertex(0))
        .unwrap_or_else(|| unreachable!("a strut goes through every vertex"));
    let shift = if zero == 0 { 0 } else { n - zero };
    order.rotate_left(zero);
    let at: Vec<usize> = at.into_iter().map(|a| a + shift).collect();
    let past = at[0] - at[0] % n;
    Round::new(
        (order.into_iter())
            .map(|p| match p {
                Place::Vertex(v) => StrutEnd::Vertex(v),
                Place::Within(k) => within[k],
            })
            .collect(),
        at.into_iter().map(|a| a - past).collect(),
    )
}
