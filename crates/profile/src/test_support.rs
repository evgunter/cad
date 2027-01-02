//! Fixture helpers, compiled under `test` / `test-support` only.

use geom_core::{Arc2, Band, Point2, Real, UnitVec2, Vec2};

use crate::{ArcData, ArcSide, ProfileLoop, Step, Target, TipState, Verb, seg};

/// The loop a chain of (position, bulge) pairs lowers to — each vertex
/// with the bulge of the segment leaving it, the last one's closing
/// back to the first. A [`ProfileLoop`] stores no joints: validation
/// decides every tangent junction on it and records each one.
///
/// It forwards to the lowering the lattice's emission layer uses for
/// `arc_to(Bulge)` and computes nothing of its own, so a loop written
/// here stores the same vertices and segments, bit for bit, as the same
/// chain of `arc_to(Bulge)` legs emitted by the lattice. It holds no
/// run tolerance, so unlike the lattice it registers none of the
/// lowered arcs' endpoint facts (`crate::lower_arc`). A bulge of exactly zero
/// (either sign) is a line; any other bulge is an arc, finite or not,
/// and [`crate::Profile::validate`] decides what the table is. It records
/// no direction: the table holds its points and bulges only, and
/// validation decides each segment's directions from them.
pub fn bulge_loop<T: geom_core::Decide>(chain: Vec<(Point2<T>, T)>) -> ProfileLoop<T> {
    ProfileLoop::from_chain(crate::lower_chain(&chain))
}

/// The containment rays' directions, `(cos, sin)` in retry order: the
/// table validation reads, for a test that lays a vertex on a ray.
#[must_use]
pub fn ray_directions() -> [(f64, f64); 16] {
    crate::validate::ray_directions()
}

/// How far past its boundary a fillet lever's value still fits exactly
/// at `band`: the reach the fillet doors offer their levers within.
#[must_use]
pub fn exact_fit_reach(band: geom_core::Band) -> f64 {
    crate::sugar::exact_fit_reach(band)
}

/// **Every tip state some verb has a row at, plus `Closed`** (which
/// none has): read off the transition table rather than listed, so a
/// state the table gains is walked without an edit.
#[must_use]
pub fn every_state() -> Vec<TipState> {
    let mut states = vec![TipState::Closed];
    for &verb in Verb::ALL {
        for &state in verb.states() {
            if !states.contains(&state) {
                states.push(state);
            }
        }
    }
    states
}

/// **Where `text` names a step as one door's code spells it**, one line
/// each: a call, an `_` name outside backticks, and a name in backticks
/// whose phrase does not stand before it (`path::words`, "A step in a
/// sentence"). It cannot see a step that the text names by neither.
#[must_use]
pub fn step_misspellings(text: &str) -> Vec<String> {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    // Each name, with the words that say it.
    let mut names: Vec<(String, Vec<&str>)> = vec![
        ("arrives_tangent".to_owned(), vec!["arriving tangent"]),
        ("End".to_owned(), vec!["by its end"]),
    ];
    for &verb in Verb::ALL {
        let spelled = verb.to_string();
        let name = spelled.split('(').next().unwrap_or(&spelled).to_owned();
        let mut phrases = vec![verb.phrase()];
        if verb == Verb::Cusp {
            phrases.push("cusp");
        }
        match names.iter_mut().find(|(known, _)| *known == name) {
            Some((_, known)) => known.extend(phrases),
            None => names.push((name, phrases)),
        }
    }
    let mut out = Vec::new();
    for (name, phrases) in &names {
        for (at, _) in text.match_indices(name.as_str()) {
            let (before, after) = (&text[..at], &text[at + name.len()..]);
            if before.ends_with(word) || after.starts_with(word) {
                continue;
            }
            let wrong = if after.starts_with('(') {
                "spelled as a call"
            } else if !(before.ends_with('`') && after.starts_with('`')) {
                if !name.contains('_') {
                    continue;
                }
                "outside backticks"
            } else {
                let lead = &before[..before.len() - 1];
                let said = lead.strip_suffix(" (").unwrap_or_default();
                let said = said.trim_end_matches('"');
                // One act by a choice of steps, the names listed.
                let listed = (lead.rfind('(')).is_some_and(|open| {
                    lead[..open].ends_with("give a direction ") && !lead[open..].contains(')')
                });
                if listed || phrases.iter().any(|phrase| said.ends_with(phrase)) {
                    continue;
                }
                "without its phrase"
            };
            out.push(format!("`{name}` {wrong}: {text}"));
        }
    }
    out
}

/// **The steps that take a leg end into `state`** — exhaustive, so a
/// state the lattice gains has to be given a way in before this
/// compiles. `None` for the entry, which no step reaches.
///
/// Every step leaves its geometry pending or is a line, but for
/// `DirectedPlain`'s last, which closes a fillet onto the line
/// `x + y = 20` heading `(-1, 1)`: a leg end near the origin, heading
/// `+x` or `+y`, meets it far enough ahead for the fillet to fit, so
/// the way in holds at [`prefix`]'s scale and at a centimetre's.
#[must_use]
pub fn way_in(state: TipState) -> Option<Vec<Step<f64>>> {
    let fillet = Step::Fillet { radius: 1.0 };
    let arrival = |spec| Step::FilletArc { radius: 1.0, spec };
    let radius = ArcData::Radius {
        r: 3.0,
        side: ArcSide::Left,
    };
    let via = |target| ArcData::Via {
        q: Point2::new(8.0, 6.0),
        target,
    };
    let beyond = Step::At(Point2::new(-5.0, 25.0));
    Some(match state {
        TipState::Entry => return None,
        TipState::Open => vec![Step::Tangent, fillet],
        TipState::Angle => vec![Step::Tangent, fillet, Step::Angle(1.5)],
        TipState::PlainPoint => vec![Step::Tangent, fillet, beyond],
        TipState::DirectedPoint => vec![],
        TipState::DirectedPlain => vec![
            Step::Tangent,
            fillet,
            beyond,
            Step::Angle(0.75 * core::f64::consts::PI),
        ],
        TipState::DirectedIncoming => vec![Step::Turn(0.5)],
        TipState::RadiusArrival => vec![Step::Tangent, arrival(radius)],
        TipState::RadiusArrivalAt => vec![
            Step::Tangent,
            arrival(radius),
            Step::At(Point2::new(10.0, 10.0)),
        ],
        TipState::RadiusArrivalDir => vec![Step::Tangent, arrival(radius), Step::Angle(1.5)],
        TipState::ViaArrival => vec![
            Step::Tangent,
            arrival(via(Target::Point(Point2::new(10.0, 10.0)))),
        ],
        TipState::ViaArrivalStart => vec![Step::Tangent, arrival(via(Target::Start))],
        TipState::Closed => vec![
            Step::LineTo(Target::Point(Point2::new(0.0, 10.0))),
            Step::LineTo(Target::Start),
        ],
    })
}

/// **A program that leaves the tip in `state`**: the shortest lead that
/// takes each state, then [`way_in`]. The fused and fillet ways in take
/// their bearing from `start, angle 0`, which puts the tip at the origin
/// heading `+x`, in place of the `tangent` that they take at a leg's end;
/// `turn` and the closing legs need a leg end, `start` then a leg
/// to `(10, 0)`.
#[must_use]
pub fn prefix(state: TipState) -> Vec<Step<f64>> {
    let start = Step::Start(Point2::new(0.0, 0.0));
    match state {
        TipState::Entry => return Vec::new(),
        TipState::PlainPoint => return vec![start],
        TipState::DirectedPlain => return vec![start, Step::Angle(0.0)],
        _ => {}
    }
    let way = way_in(state).unwrap_or_default();
    match way.split_first() {
        Some((Step::Tangent, rest)) => [&prefix(TipState::DirectedPlain), rest].concat(),
        _ => {
            let leg = Step::LineTo(Target::Point(Point2::new(10.0, 0.0)));
            [vec![start, leg], way].concat()
        }
    }
}

/// The ellipse arm of a match whose fixtures hold none.
///
/// # Panics
///
/// Always: a fixture that reaches it holds a kind its row does not read.
#[track_caller]
#[allow(clippy::panic)] // a fixture helper: a test fails by it
pub fn no_ellipse_arc() -> ! {
    panic!("no fixture here holds an ellipse arc")
}

/// **Every scalar a validated profile stores but its minted directions**, in one
/// fixed order: the plane's twelve placement components, then per loop
/// each vertex, each segment's ends, and its carrier's own numbers: an
/// arc's centre, radius and sweep, or an ellipse arc's centre, principal
/// direction, semi-axes and sweep. The walk the rows that hold one canonical form against another
/// read bits off. The directions a kind mints at its vertices are left out: a lift
/// carries the `f64` mint's directions as points, where validating at an
/// interval scalar mints them with the scalar's own width, so the two
/// forms differ there by construction (`validated_map`'s lift row).
/// Their own rows hold them (`recorded_directions`).
#[must_use]
pub fn stored_scalars<T: Real>(vp: &crate::ValidatedProfile<T>) -> Vec<T> {
    let mut out = vp.plane().placement().components().to_vec();
    for lp in vp.loops() {
        for v in lp.vertices() {
            out.extend(v.to_array());
        }
        for s in lp.segments() {
            out.extend([s.start.x, s.start.y, s.end.x, s.end.y]);
            match s.kind {
                crate::SegmentKind::Line { .. } => {}
                crate::SegmentKind::Arc { arc, .. } => {
                    out.extend([arc.centre.x, arc.centre.y, arc.radius, arc.sweep]);
                }
                crate::SegmentKind::Ellipse { ellipse: e, .. } => {
                    let u = e.principal.get();
                    out.extend([e.centre.x, e.centre.y, u.x, u.y]);
                    out.extend([e.semi_u, e.semi_v, e.sweep]);
                }
            }
        }
    }
    out
}

/// **What each canonical loop bounds**, in canonical order: outer or
/// hole, by where the loop stands in its region.
#[must_use]
pub fn loop_roles<T: Real>(vp: &crate::ValidatedProfile<T>) -> Vec<crate::LoopRole> {
    vp.regions()
        .iter()
        .flat_map(|r| {
            core::iter::once(crate::LoopRole::Outer)
                .chain(r.holes().iter().map(|_| crate::LoopRole::Hole))
        })
        .collect()
}

/// **Every fact a validated profile decided**, rendered per loop: what
/// it bounds, its tangent, cusp and decided joints, and each segment's kind
/// and turn.
#[must_use]
pub fn decided_facts<T: Real>(vp: &crate::ValidatedProfile<T>) -> String {
    use core::fmt::Write as _;
    let mut out = String::new();
    for (lp, role) in vp.loops().zip(loop_roles(vp)) {
        let _ = write!(
            out,
            "{role:?} {:?} {:?} {:?}:",
            lp.tangent_joints(),
            lp.cusp_joints(),
            lp.decided_joints()
        );
        for s in lp.segments() {
            match s.kind {
                crate::SegmentKind::Line { .. } => out.push_str(" L"),
                crate::SegmentKind::Arc { turn, .. } => {
                    let _ = write!(out, " {turn:?}");
                }
                crate::SegmentKind::Ellipse { turn, .. } => {
                    let _ = write!(out, " ellipse {turn:?}");
                }
            }
        }
        out.push('\n');
    }
    out
}

/// One arc verb's constructed loop as its door stores it, `q` the
/// quantity that
/// fixes the arc's radius: a radius, a bulge, a through-point's or a
/// target's coordinate, a leg's length.
///
/// # Panics
///
/// On a verb [`ARC_VERBS`] does not name, and where a door refuses its
/// fixture.
#[must_use]
#[allow(clippy::too_many_lines, clippy::unwrap_used, clippy::panic)]
pub fn arc_verb_loop<T: crate::ArcCarrierScalar>(
    verb: &str,
    q: T,
    t: geom_core::Tol,
) -> crate::ConstructedLoop<T> {
    let l = geom_core::test_support::fixture::<T>;
    let p = |x: f64, y: f64| Point2::new(l(x), l(y));
    match verb {
        "circle" => crate::circle(p(0.3, 0.2), q, t).unwrap().loop_,
        "split circle" => {
            crate::circle_split(p(1.0, 0.5), q, 3, l(0.25), t)
                .unwrap()
                .loop_
        }
        "bulge" | "bulge cw" => {
            crate::start(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    crate::Bulge {
                        p: p(4.0, 4.0),
                        b: q,
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        "via" | "via cw" => {
            crate::start(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    crate::Via {
                        q: Point2::new(q, l(2.0)),
                        p: p(4.0, 4.0),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        "tangent" | "tangent cw" => {
            let far = if verb == "tangent" { 2.0 } else { -2.0 };
            crate::start(p(0.0, 0.0))
                .line_to(p(2.0, 0.0), t)
                .unwrap()
                .tangent()
                .arc_to(
                    crate::End {
                        p: Point2::new(l(3.0), q),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, far), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        "onto" => {
            crate::start(p(0.0, 0.0))
                .toward(l(0.0), l(1.0), t)
                .unwrap()
                .line(q, t)
                .unwrap()
                .toward(l(1.0), l(0.0), t)
                .unwrap()
                .arc_to(crate::End { p: p(0.25, 1.0) }, t)
                .unwrap()
                .arc_onto(crate::Start.arrives(crate::toward(l(-1.0), l(0.0))), t)
                .unwrap()
                .loop_
        }
        "sweep" | "sweep cw" => {
            let side = if verb == "sweep" {
                crate::ArcSide::Left
            } else {
                crate::ArcSide::Right
            };
            crate::start(p(0.0, 0.0))
                .angle(l(0.0), t)
                .unwrap()
                .arc_to(
                    crate::Sweep {
                        r: q,
                        side,
                        angle: l(core::f64::consts::FRAC_PI_2),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(-1.0, if verb == "sweep" { 3.0 } else { -3.0 }), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        "fillet" => {
            let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
            let (west, south) = (core::f64::consts::PI, -north);
            crate::start(p(0.0, -1.0))
                .angle(l(east), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(1.0, 0.0), t)
                .unwrap()
                .angle(l(north), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(0.0, 1.0), t)
                .unwrap()
                .angle(l(west), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(-1.0, 0.0), t)
                .unwrap()
                .angle(l(south), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .to(crate::Start, t)
                .unwrap()
                .loop_
        }
        "arc len" | "arc len cw" => {
            let side = if verb == "arc len" {
                crate::ArcSide::Left
            } else {
                crate::ArcSide::Right
            };
            crate::start(p(0.0, 0.0))
                .angle(l(0.0), t)
                .unwrap()
                .arc_to(
                    crate::ArcLen {
                        r: q,
                        side,
                        len: l(1.5),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(-1.0, if verb == "arc len" { 3.0 } else { -3.0 }), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        // The `Radius` arrival, an arc extension off the tip, with a
        // fillet between it and a straight arrival: the extension's arc
        // and a fillet in its carrier form.
        "radius" => {
            crate::start(p(2.0, -1.0))
                .toward(l(0.0), l(1.0), t)
                .unwrap()
                .line(l(1.0), t)
                .unwrap()
                .tangent()
                .arc_fillet(
                    crate::Radius {
                        r: q,
                        side: crate::ArcSide::Left,
                    },
                    l(0.5),
                    t,
                )
                .unwrap()
                .toward(l(-1.0), l(0.0), t)
                .unwrap()
                .at(p(-1.0, 1.0), t)
                .unwrap()
                .line(l(1.0), t)
                .unwrap()
                .line_to(crate::Start, t)
                .unwrap()
                .loop_
        }
        other => panic!("no such verb: {other}"),
    }
}

/// Each arc verb with the box its defining quantity ranges over.
pub const ARC_VERBS: [(&str, f64, f64); 15] = [
    ("circle", 0.05, 0.005),
    ("split circle", 0.4, 0.04),
    ("bulge", 0.4, 0.05),
    ("bulge cw", -0.3, 0.05),
    ("via", 5.0, 0.1),
    ("via cw", 3.5, 0.1),
    ("tangent", 1.0, 0.1),
    ("tangent cw", -1.0, 0.1),
    ("onto", 2.0, 0.05),
    ("sweep", 1.0, 0.05),
    ("sweep cw", 1.0, 0.05),
    ("fillet", 0.25, 0.02),
    ("arc len", 1.0, 0.05),
    ("arc len cw", 1.0, 0.05),
    ("radius", 2.0, 1.0e-4),
];

/// The [`Rounding`](crate::Rounding) between two sides: `radius`, turning
/// to `side` where either is an arc. What a test that varies the sides
/// writes; a step holds the one its sides admit.
#[must_use]
pub fn rounding<T: Real>(
    from: crate::FilletFrom<T>,
    radius: T,
    side: crate::ArcSide,
    to: crate::FilletTo<T>,
) -> crate::Rounding<T> {
    use crate::{FilletFrom, FilletTo, Rounding};
    let round = crate::Radius { r: radius, side };
    match (from, to) {
        (FilletFrom::Ahead, FilletTo::Line(to)) => Rounding::Lines { r: radius, to },
        (FilletFrom::Ahead, FilletTo::Arc(to)) => Rounding::OntoArc { round, to },
        (FilletFrom::Arc(from), to) => Rounding::OffArc { from, round, to },
    }
}

/// A segment as the pair pass holds it: its two stored ends, and its
/// carrier.
#[derive(Clone, Copy, Debug)]
pub struct SegmentAsRead<T: Real> {
    /// Its start and its end.
    pub ends: [Point2<T>; 2],
    /// What it lies on.
    pub carrier: CarrierAsRead<T>,
}

/// What a segment lies on, as the pair pass classified it.
#[derive(Clone, Copy, Debug)]
pub enum CarrierAsRead<T: Real> {
    /// A line: its unit direction and its length, both of its chord.
    Line(UnitVec2<T>, T),
    /// An arc that stops short of a turn.
    Arc(Arc2<T>),
    /// A full turn, whose vertex ends nothing.
    FullTurn(Arc2<T>),
}

/// What `profile::seg` reads a contact of two segments as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContactAsRead {
    /// At an end of one of them.
    Touch,
    /// The vertex that two neighbours share.
    SharedVertex,
    /// They cross inside both.
    Crossing,
    /// They touch inside both.
    Tangency,
}

/// The contacts of one pair, each its point and its kind.
pub type ContactsAsRead<T> = Vec<(Point2<T>, ContactAsRead)>;

/// **One pair of segments and what `profile::seg` reads of it**, as plain
/// values: the reader and its types are the crate's own, and a suite that
/// compares another reader with it names this.
#[derive(Clone, Debug)]
pub struct PairAsRead<T: Real> {
    /// The two segments.
    pub pair: [SegmentAsRead<T>; 2],
    /// The ends that are one vertex, as neighbours in one loop share: each
    /// an end of the first and an end of the second, 0 its start and 1 its
    /// end.
    pub vertices: Vec<[usize; 2]>,
    /// Its contacts, `None` for an overlap of positive length, or the
    /// predicate that it escalated on.
    pub read: Result<Option<ContactsAsRead<T>>, Option<geom_core::Predicate>>,
}

impl<T: geom_core::Decide> SegmentAsRead<T> {
    /// `None` where a line's direction has no sign, so there is no line to
    /// give, and for an ellipse arc, of which `seg` reads no pair and no ray.
    fn of(s: &seg::Seg<T>) -> Option<Self> {
        let carrier = match &s.kind {
            seg::SegKind::Line => {
                let stride = seg::mint_stride(s.chord).ok()?;
                CarrierAsRead::Line(stride.director(), stride.length())
            }
            seg::SegKind::Arc(g) => match g.span {
                seg::ArcSpan::FullTurn => CarrierAsRead::FullTurn(g.arc),
                seg::ArcSpan::Chord { .. } => CarrierAsRead::Arc(g.arc),
            },
            seg::SegKind::Ellipse(_) => return None,
        };
        Some(Self {
            ends: [s.a, s.b],
            carrier,
        })
    }
}

impl<T: geom_core::Decide> PairAsRead<T> {
    /// What `seg`'s closed forms read of `s1` and `s2`. `None` where
    /// either is not to be given ([`SegmentAsRead::of`]).
    pub(crate) fn of(
        s1: &seg::Seg<T>,
        s2: &seg::Seg<T>,
        ends: &[seg::SharedEnds],
        band: Band,
    ) -> Option<Self> {
        let kind = |kind| match kind {
            seg::CKind::Touch => ContactAsRead::Touch,
            seg::CKind::SharedVertex => ContactAsRead::SharedVertex,
            seg::CKind::Crossing => ContactAsRead::Crossing,
            seg::CKind::Tangency => ContactAsRead::Tangency,
        };
        let read = match seg::contacts_as_read(s1, s2, ends, band)? {
            Ok(seg::PairOutcome::Overlap) => Ok(None),
            Ok(seg::PairOutcome::Contacts(c)) => {
                Ok(Some(c.iter().map(|c| (c.point, kind(c.kind))).collect()))
            }
            Err(e) => Err(Some(e.source().predicate)),
        };
        Some(Self {
            pair: [SegmentAsRead::of(s1)?, SegmentAsRead::of(s2)?],
            vertices: ends
                .iter()
                .map(|ends| match ends {
                    seg::SharedEnds::EndToStart => [1, 0],
                    seg::SharedEnds::StartToEnd => [0, 1],
                })
                .collect(),
            read,
        })
    }
}

/// **One ray against one segment and how many times `profile::seg` counts
/// that it crosses**, `None` for a graze.
#[derive(Clone, Debug)]
pub struct RayAsRead<T: Real> {
    /// Where the ray starts.
    pub origin: Point2<T>,
    /// Its direction, a unit as the containment pass holds it.
    pub dir: Vec2<T>,
    /// The segment.
    pub segment: SegmentAsRead<T>,
    /// The count.
    pub count: Option<usize>,
}

impl<T: geom_core::Decide> RayAsRead<T> {
    pub(crate) fn of(origin: Point2<T>, dir: Vec2<T>, s: &seg::Seg<T>, band: Band) -> Option<Self> {
        Some(Self {
            origin,
            dir,
            segment: SegmentAsRead::of(s)?,
            count: seg::ray_crossings(origin, dir, s, band).ok(),
        })
    }
}

/// **Every pair of `p`'s segments, and every ray that asks whether one of
/// its loops is in another, as `profile::seg` reads them.** Empty for a
/// profile whose segments do not build: validation refuses it before it
/// reads a pair. The pairs are the pass's own, all of them, where the pass
/// stops at its first refusal; so are the rays, each loop's first vertex
/// against the segments of every other, by each direction up to the first
/// that grazes none.
#[must_use]
pub fn pairs_and_rays_as_read<T: geom_core::Decide>(
    p: &crate::Profile<T>,
    band: Band,
) -> (Vec<PairAsRead<T>>, Vec<RayAsRead<T>>) {
    let (mut pairs, mut rays) = (Vec::new(), Vec::new());
    let built = p.loops.iter().enumerate().map(|(li, lp)| {
        let consistency = seg::Consistency::Decide;
        crate::validate::build_loop_segs(lp.vertices(), lp.segments(), li, consistency, band)
    });
    let Ok(loops) = built.collect::<Result<Vec<_>, _>>() else {
        return (pairs, rays);
    };
    for (li, first) in loops.iter().enumerate() {
        for (si, s1) in first.iter().enumerate() {
            for (sj, s2) in first.iter().enumerate().skip(si + 1) {
                let ends = crate::validate::shared_ends(first.len(), si, sj);
                pairs.extend(PairAsRead::of(s1, s2, ends, band));
            }
            for s2 in loops.iter().skip(li + 1).flatten() {
                pairs.extend(PairAsRead::of(s1, s2, &[], band));
            }
        }
        let Some(origin) = first.first().map(|s| s.a) else {
            continue;
        };
        for other in loops.iter().enumerate().filter(|&(lj, _)| lj != li) {
            for (c, s) in crate::validate::RAYS {
                let dir = Vec2::new(T::lit(c), T::lit(s));
                let read: Vec<_> = other
                    .1
                    .iter()
                    .filter_map(|s| RayAsRead::of(origin, dir, s, band))
                    .collect();
                let counted = read.iter().all(|r| r.count.is_some());
                rays.extend(read);
                if counted {
                    break;
                }
            }
        }
    }
    (pairs, rays)
}
