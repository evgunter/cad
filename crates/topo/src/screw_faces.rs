//! **Whether two finished walls of one screw meet, or one meets itself**,
//! off what they share: answered from the flat curves that they are swept
//! from, for the whole pair at once and at any number of turns.
//!
//! The embedding question asks it of a pair of faces before it cuts either
//! (`clearance`). It says that they stand apart, or nothing: a pair that it
//! does not answer is searched as any other, and it refuses none itself.
//!
//! # What is known of a finished wall
//!
//! A wall states its screw and its curve (`geom::Surface::screw`), and a
//! statement alone proves nothing: a pole may have been moved since. What is
//! read is the stored net, against them. [`ScrewNet::strays`] bounds how far
//! the net is from the wall that they sweep, every stored pole read, whichever
//! tolerance the wall was certified at. So a moved pole is charged by as much as
//! it moved. All of it is read in enclosures rounded outward, here as there, so
//! what the arithmetic itself errs by is in the bounds and is charged to nothing
//! else. The curves are read against the plane that holds the axis and
//! the first of them, and what they stand off it is charged too: a curve laid
//! into the plane at its own height sweeps a wall that far from its own.
//!
//! # Away from what they share
//!
//! [`crate::screw_turns`] says how near the swept walls are where their
//! curves are some distance apart, one moved along the axis by a whole number
//! of climbs. Asked for the band and the strays together, "apart" says that the
//! stored walls stand more than the band apart. Two faces of a body do not
//! show that their section is connected, so one climb does not answer for
//! the others here: each climb at which the curves' heights come near is
//! asked. How many those are is the section's own, and not the turns'.
//!
//! # At a strut that they share
//!
//! That says nothing beside the strut, where the curves come together: they
//! may meet at their joint alone, and the stored walls, each a little off,
//! still cross beside it. There the stored nets answer
//! ([`ScrewNet::parted_from_strut`]): they hold one column of poles, equal
//! pole for pole, and over a stretch of each section from the joint they are
//! shown to meet on that column alone. The rest of each curve is asked against
//! the other as above, from a place inside the stretch, so no point falls
//! between the two readings.
//!
//! **Equal poles are read only of a body held in points.** Two equal
//! enclosures do not say that what they hold is equal, so a body held in
//! ranges is not answered here
//! (`work/embedgate/a-boxed-threads-walls-are-searched-turn-by-turn.md`).
//!
//! # One wall
//!
//! Its curve is asked against its own copies, and for its width: a line, or
//! an arc whose two ends stand apart, comes near itself only a little way
//! along. Within that way the stored net is one-to-one
//! ([`ScrewNet::one_to_one_within`]).
//!
//! # Faces that a cut has left
//!
//! A face is part of its wall, so walls that do not meet have faces that do
//! not. Walls that meet on a strut alone have faces that meet there alone, and
//! those faces must hold what they meet in as one edge or vertex. So each edge
//! of one of them that touches the column is to be shared, or to touch it in a
//! shared vertex ([`strut_is_shared`]).

use std::sync::Arc;

use geom::surfaces::screw_fit::{ScrewNet, SectionEnd};
use geom::{Conic as _, Curve3, Frame, Screw};
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::{Band, Bounds as _, Interval, Real, SpanLocate as _};

use crate::body::Body;
use crate::entity::FaceKey;
use crate::injective::{Axis, Boundary};
use crate::screw_turns::{Nearness, Stance, sections_meet};

/// The most climbs that one curve is asked against another at: a section
/// taller than that against its climb is searched as any wall is.
// work-bound: cap — the pair is not answered here, and the walk takes it
const MOST_CLIMBS: i64 = 1 << 10;

/// Where in the stretch that a strut's reading holds, as a share of it, the
/// reading of the curves takes over: inside it, so the two overlap.
const HANDED_ON: f64 = 0.75;

/// A face as it is asked about.
#[derive(Clone, Copy)]
pub(crate) struct Asked<'a, T: Real> {
    pub(crate) body: &'a Body<T>,
    pub(crate) face: FaceKey,
    pub(crate) boundary: &'a Boundary,
}

/// A stored wall that states its screw.
struct Wall<'a, T: Real> {
    /// What the body states of it, whose numbers say whether the body is held in
    /// points: lifted, the frame is squared again, and its vectors are ranges
    /// about any axis but a coordinate one.
    stated: &'a geom::SweptByScrew<T>,
    net: Arc<ScrewNet>,
    fit: &'a geom::NurbsSurface<T>,
}

/// The curve that a wall is swept from, over its span.
#[derive(Clone)]
struct Section {
    curve: Curve3<Interval>,
    span: (Interval, Interval),
}

/// A curve against the half-plane that starts at the axis.
struct Laid {
    /// Its heights over the frame's plane.
    heights: (f64, f64),
    /// It is no nearer the axis than this.
    nearest: f64,
    /// It is no farther from the half-plane than this.
    off: f64,
}

impl Laid {
    /// The most that it stands from the frame's plane, above it or below.
    fn highest(&self) -> f64 {
        max_bound(self.heights.0.abs(), self.heights.1.abs())
    }
}

fn point(x: f64) -> Interval {
    // from_f64: concrete — the f64 is itself what is meant: a proved bound, a setting
    Interval::from_f64(x)
}

/// Whether a lower bound is above zero; a refused one is not.
fn positive(least: f64) -> bool {
    least > 0.0
}

fn wall<'a, T: geom_brep::ScalarLanes>(of: Asked<'a, T>) -> Option<Wall<'a, T>> {
    wall_of(of.body.proven_face(of.face).surface().ok()?.approx()?)
}

fn wall_of<T: geom_brep::ScalarLanes>(approx: &geom::ApproxSurface<T>) -> Option<Wall<'_, T>> {
    let (stated, net) = (approx.screw()?, approx.screw_net()?);
    // A range is not known to be the number that another is, nor its own copy.
    let held_in_points = stated.same_motion(stated, one_number);
    held_in_points.then_some(Wall {
        stated,
        net,
        fit: approx.fit(),
    })
}

/// Whether both are one number, and that a point.
fn one_number<T: geom_brep::ScalarLanes>(a: T, b: T) -> bool {
    a.point_value().is_some_and(|a| b.point_value() == Some(a))
}

impl Section {
    /// The curve's parameter at the share `u` of its span.
    fn at(&self, u: f64) -> Interval {
        let (a, b) = self.span;
        a + (b - a) * point(u)
    }

    fn over(&self, (from, to): (f64, f64)) -> (Interval, Interval) {
        (self.at(from), self.at(to))
    }

    /// The direction from `frame`'s axis to the curve's start, square to the
    /// axis.
    fn way(&self, frame: &Frame<Interval>) -> (Interval, Interval) {
        let p = self.curve.eval(self.at(0.0));
        let (x, y, _) = frame.local(p);
        let far = (x.powi(2) + y.powi(2)).sqrt();
        (x / far, y / far)
    }

    /// The curve moved along `screw`'s axis by `count` climbs' lengths.
    fn copy(&self, screw: &Screw<Interval>, count: i64) -> Option<Self> {
        let by = screw.frame.axis() * (screw.climb.abs() * Interval::integer(count));
        Some(Self {
            curve: self.curve.translated(by)?,
            span: self.span,
        })
    }

    /// The curve against the half-plane from `frame`'s axis along
    /// `way`. `None` for
    /// a curve of a kind that no wall is fitted to.
    fn laid(&self, frame: &Frame<Interval>, way: (Interval, Interval)) -> Option<Laid> {
        let along = |x: Interval, y: Interval| x * way.0 + y * way.1;
        let across = |x: Interval, y: Interval| y * way.0 - x * way.1;
        match &self.curve {
            Curve3::Line(_) => {
                let ends = [0.0, 1.0].map(|u| frame.local(self.curve.eval(self.at(u))));
                let least = |f: fn(f64, f64) -> f64, x: [f64; 2]| f(x[0], x[1]);
                Some(Laid {
                    heights: (
                        least(min_bound, ends.map(|p| certified_lo(p.2))),
                        least(max_bound, ends.map(|p| certified_hi(p.2))),
                    ),
                    nearest: least(min_bound, ends.map(|p| certified_lo(along(p.0, p.1)))),
                    off: least(
                        max_bound,
                        ends.map(|p| certified_hi(across(p.0, p.1).abs())),
                    ),
                })
            }
            Curve3::Circle(circle) => {
                // The whole circle, by its heights over three planes through
                // the frame's origin.
                let over = |n| {
                    let (lo, hi) = circle.height_along(frame.origin(), n).extremes_rounded();
                    (
                        certified_lo(lo.value - lo.error),
                        certified_hi(hi.value + hi.error),
                    )
                };
                let sides = over(frame.v_ref() * way.0 - frame.u_ref() * way.1);
                Some(Laid {
                    heights: over(frame.axis()),
                    nearest: over(frame.u_ref() * way.0 + frame.v_ref() * way.1).0,
                    off: max_bound(-sides.0, sides.1),
                })
            }
            _ => None,
        }
    }
}

impl<T: geom_brep::ScalarLanes> Wall<'_, T> {
    fn section(&self) -> Section {
        let stated = self.net.stated();
        Section {
            curve: stated.curve.clone(),
            span: stated.span,
        }
    }

    fn screw(&self) -> &Screw<Interval> {
        &self.net.stated().screw
    }

    /// How far the stored wall strays from the one that is swept.
    fn strays(&self) -> Option<f64> {
        Some(self.net.strays().ok()?.hull_sup)
    }

    /// The poles of the column at an end of the section.
    fn column(&self, end: SectionEnd) -> impl Iterator<Item = geom_core::Point3<T>> {
        let (along, up) = self.fit.control_counts();
        let first = match end {
            SectionEnd::Start => 0,
            SectionEnd::Stop => (along - 1) * up,
        };
        self.fit.control()[first..first + up].iter().copied()
    }

    /// Whether the column at `mine` is `other`'s at `theirs`, pole for pole.
    fn holds_column(&self, mine: SectionEnd, other: &Self, theirs: SectionEnd) -> bool {
        let same = one_number::<T>;
        self.fit.control_counts().1 == other.fit.control_counts().1
            && self
                .column(mine)
                .zip(other.column(theirs))
                .all(|(p, q)| same(p.x, q.x) && same(p.y, q.y) && same(p.z, q.z))
    }
}

/// **Whether the two faces stand apart off what they share**, by more than
/// `band` allows but beside a strut that they share, where they are shown not
/// to meet; for a face against itself, whether it is one-to-one (module
/// docs). `glued` says of such a face that its chart glues it to itself, and it
/// is not read then. `false` says nothing.
pub(crate) fn stand_apart<T: geom_brep::ScalarLanes>(
    x: Asked<'_, T>,
    y: Asked<'_, T>,
    glued: bool,
    band: Band,
) -> bool {
    let read = || {
        let a = wall(x)?;
        if x.face == y.face {
            return (!glued && itself(&a, band)?).then_some(());
        }
        let b = wall(y)?;
        let strut = |mine, its| {
            strut_is_shared(x.boundary, mine, y.boundary)
                || strut_is_shared(y.boundary, its, x.boundary)
        };
        two(&a, &b, strut, band)?.then_some(())
    };
    read().is_some()
}

/// What the sections of two walls of `screw` are asked for, and where they
/// lie, so that stored walls that stray by `strays` together stand apart.
fn asked_for(
    screw: &Screw<Interval>,
    sections: [&Section; 2],
    strays: Interval,
    band: Band,
) -> Option<([Laid; 2], Nearness<Interval>)> {
    let way = sections[0].way(&screw.frame);
    let [a, b] = sections.map(|section| section.laid(&screw.frame, way));
    let laid = [a?, b?];
    // The curves' own distance is off that of the two laid into the plane by
    // as much as their walls are.
    let off = point(2.0) * (point(laid[0].off) + point(laid[1].off));
    let nearest = min_bound(laid[0].nearest, laid[1].nearest);
    if !positive(nearest) {
        return None;
    }
    let stance = Stance::Along {
        axis: screw.frame.axis_unit(),
        nearest: point(nearest),
    };
    let near = stance.nearness(screw.climb, certified_hi(strays + off), band)?;
    Some((laid, near))
}

/// The climbs, by their count along the axis, that bring the second curve's
/// heights within what is asked of the first's.
fn climbs(
    laid: &[Laid; 2],
    climb: Interval,
    near: &Nearness<Interval>,
) -> Option<core::ops::RangeInclusive<i64>> {
    let ([x, y], most) = (laid.each_ref().map(|l| l.heights), near.most());
    let one = certified_lo(climb.abs());
    let first = ((x.0 - y.1 - most) / one).floor() - 1.0;
    let last = ((x.1 - y.0 + most) / one).ceil() + 1.0;
    let whole = |n: f64| {
        // int-of-f64: a count, checked small and finite here
        #[allow(clippy::cast_possible_truncation)]
        let k = n as i64;
        k
    };
    #[allow(clippy::cast_precision_loss)] // far below 2^53
    let most = MOST_CLIMBS as f64;
    (first.abs() <= most && last.abs() <= most).then(|| whole(first)..=whole(last))
}

/// One wall against itself.
fn itself<T: geom_brep::ScalarLanes>(a: &Wall<'_, T>, band: Band) -> Option<bool> {
    let section = a.section();
    let strays = point(a.strays()?) * Interval::integer(2);
    let (laid, near) = asked_for(a.screw(), [&section; 2], strays, band)?;
    // How wide the curve is, and how far along it, as a share of its span,
    // two of its points stand whose distance is within what is asked.
    let whole = section.over((0.0, 1.0));
    let most = point(near.most());
    let within = match &section.curve {
        Curve3::Line(_) => most / (whole.1 - whole.0).abs(),
        Curve3::Circle(circle) => {
            // A chord over the turn `t`, at most half a turn, is at least
            // `2rt/π`. Past half a turn chords only shorten, to the ends', as
            // long as the arc stops short of a whole one.
            let sweep = (whole.1 - whole.0).abs();
            if !positive(certified_lo(Interval::tau() - sweep)) {
                return Some(false);
            }
            let ends = section.curve.eval(whole.0) - section.curve.eval(whole.1);
            let wide = Interval::integer(2) * circle.radius();
            if !positive(certified_lo(ends.norm().min(wide) - most)) {
                return Some(false);
            }
            let turn = Interval::pi() * most / (Interval::integer(2) * circle.radius());
            turn / sweep
        }
        _ => return None,
    };
    let climb = a.screw().climb;
    // A copy down the axis is one up it, seen from the other.
    for count in climbs(&laid, climb, &near)?.filter(|&k| k > 0) {
        let copy = section.copy(a.screw(), count)?;
        let curves = [(&section.curve, whole), (&copy.curve, whole)];
        if sections_meet(curves, |_, _| false, &near).ok()? {
            return Some(false);
        }
    }
    Some(a.net.one_to_one_within(certified_hi(within)))
}

/// A strut that two walls share: the end of each section that it is, the
/// climb at which the curves join there, and how far along each section, from
/// that end, the stored walls meet on it alone.
struct Joint {
    ends: [SectionEnd; 2],
    climb: i64,
    alone: [f64; 2],
}

impl Joint {
    /// The stretch of section `k` that is held.
    fn holds(&self, k: usize) -> (f64, f64) {
        match self.ends[k] {
            SectionEnd::Start => (0.0, self.alone[k]),
            SectionEnd::Stop => (1.0 - self.alone[k], 1.0),
        }
    }

    /// Where on section `k` the curves are asked from, inside that stretch.
    fn cut(&self, k: usize) -> Option<f64> {
        let by = self.alone[k];
        (by < 1.0).then(|| match self.ends[k] {
            SectionEnd::Start => HANDED_ON * by,
            SectionEnd::Stop => 1.0 - HANDED_ON * by,
        })
    }
}

/// Two walls. `strut` answers of a column that both hold, at an end of each,
/// whether their faces share all that both hold of it.
fn two<T: geom_brep::ScalarLanes>(
    a: &Wall<'_, T>,
    b: &Wall<'_, T>,
    strut: impl Fn(SectionEnd, SectionEnd) -> bool,
    band: Band,
) -> Option<bool> {
    if !a.stated.same_motion(b.stated, one_number) {
        return None;
    }
    let screw = a.screw();
    let (one, two) = (a.section(), b.section());
    let strays = point(a.strays()?) + point(b.strays()?);
    let (laid, near) = asked_for(screw, [&one, &two], strays, band)?;
    let climb = screw.climb;
    let ends = [SectionEnd::Start, SectionEnd::Stop];
    let mut joints = Vec::new();
    for mine in ends {
        for its in ends {
            if !a.holds_column(mine, b, its) {
                continue;
            }
            let alone = a.net.parted_from_strut(&b.net, (mine, its))?;
            if !strut(mine, its) {
                return None;
            }
            let height = |section: &Section, end| {
                let u = if end == SectionEnd::Start { 0.0 } else { 1.0 };
                screw.frame.height(section.curve.eval(section.at(u)))
            };
            // A wrong count here answers nothing: at the right one the
            // curves then meet where no joint is held.
            let count = ((height(&one, mine) - height(&two, its)) / climb.abs())
                .middle()?
                .round();
            #[allow(clippy::cast_possible_truncation)] // a count, or one that no climb is
            let climb = count as i64;
            joints.push(Joint {
                ends: [mine, its],
                climb,
                alone: [alone.0, alone.1],
            });
        }
    }
    for count in climbs(&laid, climb, &near)? {
        let copy = two.copy(screw, count)?;
        let here: Vec<&Joint> = joints.iter().filter(|j| j.climb == count).collect();
        let parts = |k: usize| {
            let mut cuts: Vec<f64> = here.iter().filter_map(|j| j.cut(k)).collect();
            cuts.extend([0.0, 1.0]);
            cuts.sort_by(f64::total_cmp);
            cuts.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
        };
        let inside = |part: (f64, f64), held: (f64, f64)| held.0 <= part.0 && part.1 <= held.1;
        for mine in parts(0) {
            for its in parts(1) {
                if here
                    .iter()
                    .any(|j| inside(mine, j.holds(0)) && inside(its, j.holds(1)))
                {
                    continue;
                }
                let spans = [(&one.curve, one.over(mine)), (&copy.curve, copy.over(its))];
                if sections_meet(spans, |_, _| false, &near).ok()? {
                    return Some(false);
                }
            }
        }
    }
    Some(true)
}

/// **Whether all that `face` holds of the column at `end` is `other`'s too**:
/// each of its edges is the other's, or runs clear of the column, or touches it
/// at a vertex of the other's. An edge that is no row and no column of the
/// chart is not read. One of the two faces answers for both: a point that both
/// hold on the column is then on an edge or a vertex that both hold.
fn strut_is_shared(face: &Boundary, end: SectionEnd, other: &Boundary) -> bool {
    let at = if end == SectionEnd::Start { 0.0 } else { 1.0 };
    let clear = |u: Interval| u.ends().is_some_and(|e| at < e.lo() || e.hi() < at);
    face.edges.iter().all(|rim| {
        other.edges.iter().any(|e| e.key == rim.key)
            || !rim.uses.is_empty()
                && rim.uses.iter().all(|read| match (read.iso, read.image) {
                    (Some(iso), _) if iso.held == Axis::U => clear(iso.at),
                    (Some(_), Some(image)) => image
                        .iter()
                        .zip(&rim.ends)
                        .all(|(p, v)| clear(p.x) || other.vertices.contains_key(v)),
                    _ => false,
                })
    })
}

pub(crate) mod between;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
