//! **A tangent link one order down, at a ray where its first order
//! ties** ([`super::rest::one_material`]): a face between two edges of one
//! tangent (a cusp corner's, or one held inside both), which side of that
//! tangent the two bend to ([`cusp`]); a ray
//! where every sheet is a horn, the thorn they bound ([`thorns`]), and how
//! one on a pair's wedge stands to the pair's sheets ([`in_gap`]); and a
//! ray where sheets' bounds or planes meet without an edge they share,
//! whether the sheets part across it ([`parts`]); and two sheets on one
//! wedge, pinched at its ends by edges both faces hold, capped by a
//! horn, open where either runs on, or along a line edge of one lying in
//! the other's whole plane, which side of the other each bends to
//! ([`lenses`]: lenses and lunes).
//!
//! The picture these read, the cut square to the tied ray scaled by
//! `2/s²`, and why a sign read at the arm with the first order's residue
//! charged ([`Reading::charged`]) is the germ's, are argued once, in
//! `crates/topo/src/link/README.md` beside the first-order link claim. Every
//! reading here is a sign of that picture at the arm `l`, the Taylor
//! term `Δκ·l²/2` in metres ([`Distance::departure`], `Parted`), under
//! the K row `LinkRead::SecondOrder`. Each reads a link of the direction
//! picture ([`Dir`]): the arm is the least extent of the departures it
//! reads, decided at both bounds of each ([`metric::settle_at_arm`],
//! [`metric::settle_charged_at_arm`]).
//!
//! **A spline edge's bend is read by none of these.** Its direction is known
//! within an error ([`Dir::along`]) and its bend within nothing: the
//! edge's certificate bounds where it lies, and not how it curves. A
//! reading that would take one refuses ([`CurvedUnread::Unreadable`]).
//! [`kind`] takes the direction alone, and its two faces' bends.

use super::metric::{self, Departure, Distance, Reading};
use super::{
    Band, Bound, CurvedUnread, Decide, Dir, Drift, FaceSector, Link, LinkFace, Material, Picture,
    Place, Sector, Sign, Tangent, TouchUnread, Vec3,
};
use crate::entity::EdgeKey;
use crate::link::LinkRead;
use geom_brep::LeverBounds;
use geom_core::UnitVec3;
use geom_core::ladder::{Climb, Rung, climb_agreeing};

/// A sector's fan: its wedges, each its two rays.
type Wedges<T> = Vec<(Dir<T>, Dir<T>)>;

/// A tangent link: a link of the picture of directions.
type TangentLink<T> = Link<T, Dir<T>>;

/// The side of the plane through the point of unit normal `n` that the
/// unit direction `v` reaches at the arm `arm` ([`metric::rise_sign`]).
fn toward<T: Decide>(arm: LeverBounds<T>, v: Vec3<T>, n: Vec3<T>, rd: Reading<T>) -> Option<Sign> {
    metric::rise_sign((LinkRead::Plane, LinkRead::PlaneStraddle), arm, (v, n), rd)
}

/// A plane's normal or a sheet's direction the link holds as a bare
/// vector, unit by its construction (a sector's outward normal, a
/// normalized direction), as the unit the door's readings take.
fn unit<T: Decide>(v: Vec3<T>) -> UnitVec3<T> {
    UnitVec3::squared(v)
}

/// **Two unit directions' first-order parting off the plane of unit
/// normal `n`, at the arm `arm`** on the band alone: Zero where they are
/// one ray as the band reads them, at both bounds of the arm.
fn parting_sign<T: Decide>(
    arm: LeverBounds<T>,
    (u, w): (UnitVec3<T>, UnitVec3<T>),
    n: UnitVec3<T>,
    band: Band,
) -> Option<Sign> {
    metric::settle_at_arm(
        (LinkRead::Plane, LinkRead::PlaneStraddle),
        arm,
        |l| Distance::parting_at(u, w, n, l),
        Reading::plain(band),
    )
    .ok()
    .map(|d| d.sign)
}

/// **A bend's sign one order down at the arm**, `x` the bend difference
/// read against the unit `n` (`x·n · l²/2`), with `charge` at the same
/// arm charged to the reading's slack, at both bounds of the arm.
fn second<T: Decide>(
    arm: LeverBounds<T>,
    (x, n): (Vec3<T>, Vec3<T>),
    rd: Reading<T>,
    charge: impl Fn(geom_core::Lever<T>) -> Reading<T>,
) -> Result<Sign, metric::Refusal> {
    metric::settle_charged_at_arm(
        (LinkRead::SecondOrder, LinkRead::SecondOrderStraddle),
        arm,
        rd.band,
        |l| (Distance::departure(Departure::Parted(x), n, l), charge(l)),
    )
    .map(|d| d.sign)
}

/// **That every one of `dirs` is known as this module reads it**: one
/// known only within an error is a spline edge's, whose bend is no
/// evidence (module docs).
fn known<T: Decide>(dirs: impl IntoIterator<Item = Dir<T>>) -> Result<(), TouchUnread> {
    if dirs.into_iter().any(|d| d.is_astray()) {
        return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
    }
    Ok(())
}

/// Which way a cusp corner's face lies about its ray ([`cusp`]).
pub(super) enum Cusp {
    /// The whole plane but a horn about the ray: the corner's fan is the
    /// whole turn.
    Whole,
    /// A horn about the ray ([`super::Horn`]).
    Horn,
}

/// **A cusp corner, one order down**: the face's corner at `apex`, in
/// the plane of outward unit `m`, from the departure `d0` out of the
/// vertex counterclockwise to `d1` back into it, the two on one ray,
/// the edges' curvature vectors `bends` there. With `ŵ = m × d̂0` the
/// direction left of the ray, each edge stands `κ·ŵ` across it one
/// order down, the face between them as the loop turns: a horn where
/// the edge back in stands left of the edge out (`(κ₁ − κ₀)·ŵ > 0`),
/// the whole turn but a horn where it stands right. Read at the
/// shorter departure, the departures' first-order parting across the
/// ray charged ([`Reading::charged`]). A bend read Zero, which leaves the
/// face to third order, is [`crate::CurvedUnread::Unreadable`]; one the
/// charge leaves in band, [`TouchUnread::InBand`].
///
/// Not `geom_brep::tied_germ_turn`, which reads the same sign: it decides
/// through `dihedral::decide`, a levered reading the link's doors keep
/// out (S4), and charges no first-order residue.
pub(super) fn cusp<T: Decide>(
    m: Vec3<T>,
    (d0, d1): (Dir<T>, Dir<T>),
    bends: [Option<Vec3<T>>; 2],
    band: Band,
) -> Result<Cusp, TouchUnread> {
    known([d0, d1])?;
    let [Some(k0), Some(k1)] = bends else {
        return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
    };
    let arm = d0.arm().min(d1.arm());
    let (t0, t1) = (d0.unit(), d1.unit());
    let w = unit(m.cross(t0.get()));
    let plain = Reading::plain(band);
    match second(arm, (k1 - k0, w.get()), plain, |l| {
        plain.charged(Distance::parting_at(t0, t1, w, l))
    }) {
        Ok(Sign::Positive) => Ok(Cusp::Horn),
        Ok(Sign::Negative) => Ok(Cusp::Whole),
        Ok(Sign::Zero) => Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
        Err(_) => Err(TouchUnread::InBand),
    }
}

/// **A cycle of horns along one ray, read as the polygon it is one order
/// down** ([`ring`]).
pub(super) struct Ring<T: Decide> {
    /// The ray, at the least extent of its horns' edges.
    pub(super) ray: Dir<T>,
    /// Its horns, each meeting the next at the edge back into it.
    horns: Vec<usize>,
    /// What the polygon holds: material (a thorn) or void (a needle).
    pub(super) holds: Material,
}

/// **The cycle of horns that holds the horn `start`**: every horn meets the
/// next at the edge back into it, along one ray. One order down the cycle is
/// a polygon, its vertices the edges' points and its sides the horns'
/// segments. It is read as one where every vertex off a side stands
/// strictly on one side of that side's face, the same side for every
/// side and vertex (`LinkRead::SecondOrder`, the band charged): then each
/// side's line has every other vertex strictly on one side of it, so the
/// polygon is convex and simple, and every face's outward normal points
/// out of it (a thorn of material) or every one into it (a needle of
/// void). A reading the band leaves undecided is [`TouchUnread::InBand`];
/// horns that close no cycle, a cycle of two (no vertex off a side) and a
/// polygon not convex are [`crate::CurvedUnread::Unreadable`].
pub(super) fn ring<T: Decide>(
    link: &TangentLink<T>,
    start: usize,
    rd: Reading<T>,
) -> Result<Ring<T>, TouchUnread> {
    let (p, horns) = (link.cone.p, &link.horns);
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    // Each horn's next: the horn whose edge out is this one's edge back
    // in, along the same ray.
    let next = |i: usize| -> Result<usize, TouchUnread> {
        let (d1, b1) = horns[i].ends[1];
        let ahead_of = |j: usize| Picture::ahead(d1, p, horns[j].ends[0].0, rd.into()).ok();
        let on = || (0..horns.len()).filter(|&j| horns[j].ends[0].1.edge == b1.edge);
        let mut found = on().filter(|&j| ahead_of(j) == Some(Sign::Positive));
        match (found.next(), found.next()) {
            (Some(j), None) => Ok(j),
            _ if on().any(|j| ahead_of(j).is_none()) => Err(TouchUnread::InBand),
            _ => Err(unread),
        }
    };
    let mut cycle = vec![start];
    let mut at = next(start)?;
    while at != start {
        if cycle.contains(&at) {
            return Err(unread);
        }
        cycle.push(at);
        at = next(at)?;
    }
    let arm = cycle
        .iter()
        .flat_map(|&i| horns[i].ends.map(|(d, _)| d.arm()))
        .fold(horns[start].ends[0].0.arm(), LeverBounds::min);
    let vertex = |i: usize| horns[cycle[i]].ends[0];
    let n = cycle.len();
    let pairs = (0..n).flat_map(|i| {
        (0..n)
            .filter(move |&j| j != i && j != (i + 1) % n)
            .map(move |j| (i, j))
    });
    // Every vertex off a side on one side of that side's face
    // ([`climb_agreeing`]): two that differ, or one that does not
    // read, leave the polygon unread. A pair that does not read aborts
    // rather than being kept: the polygon's convexity needs every
    // pair, so an agreement read past an unread pair would claim a
    // convexity no reading showed.
    // any-climb: row — t4-ports-unpinned-for-a-kept-reading-ahead-of-an-answer
    let side = match climb_agreeing::<T, _, _, _>(
        pairs,
        |(i, j)| {
            let (ta, a) = vertex(i);
            match beside((ta, a), vertex(j), horns[cycle[i]].outward, arm, rd) {
                Ok(s) => Rung::Answers(Ok(s)),
                Err(why) => Rung::Aborts(Err(why)),
            }
        },
        |x: &Result<Sign, TouchUnread>, y: &Result<Sign, TouchUnread>| x == y,
    ) {
        Ok(Climb::Answered { answer, .. }) => answer?,
        Ok(Climb::Passed | Climb::Undecided(())) | Err(_) => return Err(unread),
    };
    let ray = Dir::cycle_ray(
        horns[start].ends[0].0.unit(),
        horns[start].ends[0].0,
        cycle.iter().flat_map(|&i| horns[i].ends.map(|(d, _)| d)),
    );
    let holds = match side {
        Sign::Negative => Material::In,
        Sign::Positive => Material::Out,
        Sign::Zero => return Err(unread),
    };
    Ok(Ring {
        ray,
        horns: cycle,
        holds,
    })
}

impl<T: Decide> Ring<T> {
    /// Whether the horn `h` is one of its horns.
    pub(super) fn has(&self, h: usize) -> bool {
        self.horns.contains(&h)
    }

    /// **That its ray and `other` are decidedly two rays**: behind each
    /// other, or `other` off the plane of one of its horns.
    pub(super) fn apart(
        &self,
        link: &TangentLink<T>,
        other: Dir<T>,
        rd: Reading<T>,
    ) -> Result<(), TouchUnread> {
        let p = link.cone.p;
        let off = |f: &usize| {
            let horn = &link.horns[*f];
            let plane = super::Sector {
                outward: horn.outward,
                apex: horn.apex,
                wedges: vec![(horn.ends[0].0, horn.ends[1].0)],
                closed: false,
            };
            Picture::side(other, p, &plane, Reading::plain(rd.band).into()).ok()
        };
        let ahead = Picture::ahead(self.ray, p, other, rd.into()).ok();
        if ahead == Some(Sign::Negative)
            || self
                .horns
                .iter()
                .any(|f| matches!(off(f), Some(Sign::Positive | Sign::Negative)))
        {
            return Ok(());
        }
        Err(
            if ahead.is_none() || self.horns.iter().any(|f| off(f).is_none()) {
                TouchUnread::InBand
            } else {
                TouchUnread::Curved(CurvedUnread::Unreadable)
            },
        )
    }
}

/// **The link's horns, read as the thorns they bound** ([`ring`]). The cone
/// of the link's sectors must read each ring's ray decidedly
/// outside its material for a thorn, inside it for a needle
/// ([`super::Cone::reads_over`]; a cone of no sector is nowhere): so no
/// sheet of the cone comes near the ray, and the region round the
/// polygon winds one less than inside it for a thorn, one more for a
/// needle. Two cycles must lie on rays decidedly apart.
///
/// `Ok(true)` where a cone of some sector reads a thorn's ray decidedly
/// inside its material, or a needle's outside it, and every other horn's ray
/// is decidedly apart from it: the polygon then winds
/// a third value against the two the cone's region takes, which is an
/// overlap wherever the cone reads one material (`rest::one_material`
/// reads that, and the argument is `crates/topo/src/link/README.md`'s),
/// whatever the other horns are. Otherwise a reading
/// the band leaves undecided is [`TouchUnread::InBand`]; anything else is
/// [`crate::CurvedUnread::Unreadable`]: a horn beside a sector along its
/// ray, horns that are no ring, a needle in a cone of no sector.
pub(super) fn thorns<T: Decide>(
    link: &TangentLink<T>,
    rd: Reading<T>,
) -> Result<bool, TouchUnread> {
    let mut rings: Vec<Ring<T>> = Vec::new();
    // Why the first ring that did not read did not: another may overlap.
    let mut open = None;
    for start in 0..link.horns.len() {
        if rings.iter().any(|r| r.has(start)) {
            continue;
        }
        let read = ring(link, start, rd).and_then(|ring| {
            let around = link
                .cone
                .material_round(ring.ray, rd.into())
                .ok_or(TouchUnread::InBand)?;
            let overlaps = match around {
                Material::In | Material::Out if around != ring.holds => false,
                Material::In | Material::Out if !link.cone.sectors.is_empty() => true,
                // On a sheet or a bound of one, or a needle in no material.
                _ => return Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
            };
            for o in (0..link.horns.len()).filter(|&o| !ring.has(o)) {
                ring.apart(link, link.horns[o].ends[0].0, rd)?;
            }
            Ok((ring, overlaps))
        });
        match read {
            Ok((_, true)) => return Ok(true),
            Ok((ring, false)) => rings.push(ring),
            Err(why) => open = open.or(Some(why)),
        }
    }
    open.map_or(Ok(false), Err)
}

/// How a ring stands to the gap of a pair ([`in_gap`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fit {
    /// All of it strictly between the pair's sheets, and off its cap.
    Within,
    /// Some corner of it decidedly outside the gap.
    Past,
}

/// How a corner of a ring stands to one line that bounds a gap, or to all of
/// them ([`in_gap`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Stand {
    /// Decidedly on the gap's side.
    Within,
    /// Decidedly on the other side of a line.
    Past,
    /// Neither: on a line, in band of one, or beside one not read.
    Open,
}

/// **A ring along a ray of the closed wedge of each pair of `near`, against
/// their gaps, one order down** (`rest::lensed`). In the cut each sheet is
/// the straight line at its normal section's height along the ray, and at a
/// cap's ray the gap ends at the cap's own line. So a pair's gap is where
/// its sheets' lines, and the cap's, each say so: convex, like the ring.
///
/// - [`Fit::Within`]: every corner stands decidedly on the gap's side of
///   every one of one pair's lines, so all of the ring does. The ray is
///   decidedly inside the wedge, or on a cap's.
/// - [`Fit::Past`]: some corner stands decidedly past a line of each pair,
///   so no gap of them holds it.
///
/// Each reading is a corner's rise over the line along its face's outward
/// normal, `(κ_c − h)·m`, at the least extent of the ring's edges and the
/// pair's rays. Charged to it are what the corner's edge parts from the
/// sheet's plane, which must read Zero, and what that plane can lean
/// ([`super::Sector::tilt`]). A cap's plane leans nowhere: a horn's two edges
/// are [`known`]. Anything else is [`TouchUnread::InBand`]. A corner
/// on a spline edge has no bend ([`known`]), and neither has a face
/// ([`crate::CurvedUnread::Unreadable`]). The argument:
/// `crates/topo/src/link/README.md`, "A ring in a gap".
pub(super) fn in_gap<T: Decide>(
    link: &TangentLink<T>,
    near: &[&OneWedge<T>],
    ring: &Ring<T>,
    rd: Reading<T>,
) -> Result<Fit, TouchUnread> {
    let (p, sectors) = (link.cone.p, &link.cone.sectors);
    let corners: Vec<(Dir<T>, Bound<T>)> =
        ring.horns.iter().map(|&h| link.horns[h].ends[0]).collect();
    known(corners.iter().map(|&(q, _)| q))?;
    // Per pair, each corner in turn.
    let mut stands: Vec<Vec<Stand>> = Vec::new();
    for w in near {
        let arm = w
            .pair
            .iter()
            .flat_map(|&k| sectors[k].wedges.iter().flat_map(|&(a, b)| [a, b]))
            .map(Dir::arm)
            .fold(ring.ray.arm(), LeverBounds::min);
        // The side of a face that is the gap's.
        let open = match w.kind {
            Lens::Void => Sign::Positive,
            Lens::Sliver => Sign::Negative,
        };
        let stand = |side: Option<Sign>| match side {
            None | Some(Sign::Zero) => Stand::Open,
            Some(side) if side == open => Stand::Within,
            Some(_) => Stand::Past,
        };
        let wedge = w.sector(link);
        let mut held = Vec::with_capacity(corners.len());
        for &(q, bound) in &corners {
            let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
            let own = bound.bend.ok_or(unread)?;
            // The gap's lines across the ray: its sheets', then its cap's.
            let mut lines: Vec<Stand> = Vec::with_capacity(3);
            for &k in &w.pair {
                let s = &sectors[k];
                if link.cone.side(s, q, rd.into()) != Some(Sign::Zero) {
                    lines.push(Stand::Open);
                    continue;
                }
                let (m, u) = (s.outward, q.unit().get());
                let face = &link.faces[k];
                let bend = crate::bound_side::FaceBend::at(&face.surface, face.sense, s.apex);
                let along = (u - m * m.dot(u)).normalize();
                let height = bend.section(along, m).ok_or(unread)?;
                let over = second(arm, (own - m * height, m), rd, |l| {
                    rd.charged(Distance::departure(Departure::Rise(u), m, l))
                        .drifted(s.tilt().times(l.length()))
                });
                lines.push(stand(over.ok()));
            }
            let cap = w
                .caps
                .iter()
                .find(|&&(_, r)| super::on_ray(p, wedge.outward, r, q, rd.into()));
            if let Some(&(h, _)) = cap {
                let floor = &link.horns[h];
                let over = beside(floor.ends[0], (q, bound), floor.outward, arm, rd);
                lines.push(stand(over.ok()));
            }
            // On a cap's ray or decidedly inside the wedge, those lines are
            // all that bounds the gap; elsewhere the wedge may end there.
            let bounded = cap.is_some() || wedge.place(p, q, rd.into()).ok() == Some(Place::Inside);
            held.push(if lines.contains(&Stand::Past) {
                Stand::Past
            } else if bounded && lines.iter().all(|&l| l == Stand::Within) {
                Stand::Within
            } else {
                Stand::Open
            });
        }
        stands.push(held);
    }
    if stands
        .iter()
        .any(|held| held.iter().all(|&s| s == Stand::Within))
    {
        return Ok(Fit::Within);
    }
    if (0..corners.len()).any(|c| stands.iter().all(|held| held[c] == Stand::Past)) {
        return Ok(Fit::Past);
    }
    Err(TouchUnread::InBand)
}

/// **The edge `c`'s point against the face through the edge `a`'s, one
/// order down**: the sign of `(κ_c − κ_a)·m · l²/2`, `m` the face's
/// outward unit normal and `ta`, `tc` the edges' departures, their
/// first-order parting off the face's plane charged. Where that parting
/// is decided off zero the edge leaves the face's plane, so it is no
/// point of the picture: [`crate::CurvedUnread::Unreadable`]. A parting
/// or a sign the band leaves undecided is [`TouchUnread::InBand`].
fn beside<T: Decide>(
    (ta, a): (Dir<T>, Bound<T>),
    (tc, c): (Dir<T>, Bound<T>),
    m: Vec3<T>,
    arm: LeverBounds<T>,
    rd: Reading<T>,
) -> Result<Sign, TouchUnread> {
    known([ta, tc])?;
    let (Some(ka), Some(kc)) = (a.bend, c.bend) else {
        return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
    };
    let (ua, uc) = (ta.unit(), tc.unit());
    match parting_sign(arm, (ua, uc), unit(m), rd.band) {
        Some(Sign::Zero) => {}
        Some(Sign::Positive | Sign::Negative) => {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        None => return Err(TouchUnread::InBand),
    }
    second(arm, (kc - ka, m), rd, |l| {
        rd.charged(Distance::parting_at(ua, uc, unit(m), l))
    })
    .map_err(|_| TouchUnread::InBand)
}

/// **Two circles' arcs along one ray, on one circle** (`rest::kept_bound`):
/// the edges `a` and `c` leaving `p` along the rays through `qa` and
/// `qc`, read on one ray in a sector's plane of outward unit `m`, both
/// circles' arcs, whose curvature vectors read Zero apart one order down
/// at the arm, off the plane and square to the ray in it. A point, a
/// tangent and a curvature vector fix a circle, so the two arcs lie on one
/// circle as the band reads it, as two lines on one ray lie on one line.
/// The argument: `crates/topo/src/link/README.md`, beside the first-order one.
pub(super) fn one_circle<T: Decide>(
    (qa, a): (Dir<T>, Bound<T>),
    (qc, c): (Dir<T>, Bound<T>),
    m: Vec3<T>,
    rd: Reading<T>,
) -> bool {
    let (true, true, Some(ka), Some(kc)) = (a.circle, c.circle, a.bend, c.bend) else {
        return false;
    };
    let arm = qa.arm().min(qc.arm());
    let across = m.cross(qa.unit().get()).normalize();
    let plain = Reading::plain(rd.band);
    [m, across]
        .into_iter()
        .all(|n| second(arm, (kc - ka, n), plain, |_| plain).ok() == Some(Sign::Zero))
}

/// One sheet of a tangent link along a ray, one order down ([`parts`]):
/// where it meets the cut, the point `anchor` of the edge it starts at
/// (its curvature vector), or of a face through the ray (its normal
/// section's curvature vector along it, nothing for a plane), that
/// edge's first-order direction `at`, its outward unit `normal`, and
/// how it runs from the anchor.
#[derive(Clone, Copy)]
struct Sheet<T: Decide> {
    anchor: Vec3<T>,
    at: Vec3<T>,
    normal: Vec3<T>,
    run: Run<T>,
    edge: Option<EdgeKey>,
}

/// How a [`Sheet`] runs from its anchor in the cut: both ways, or one,
/// along a unit direction square to the ray and its normal.
#[derive(Clone, Copy)]
enum Run<T: Decide> {
    Both(Vec3<T>),
    Half(Vec3<T>),
}

/// **Whether the sheets along the ray through `r` part one order
/// down**, where first order leaves a bound of one lying on another's
/// plane ([`super::rest::one_material`]'s first-order hold). The sheets
/// are the sectors whose planes hold the ray: a planar one holding it
/// inside, the whole line through the point; a curved one holding it
/// inside, the line through its normal section's curvature vector along
/// the ray ([`crate::bound_side::FaceBend::section`]), square to the ray
/// in its plane; one bounded along it, the half-line from its edge's
/// point into the sector. Every two must
/// decidedly not meet but at an edge's point they share, without
/// folding there: one strictly on one side of the other's line, or
/// touching it only at its own anchor, decidedly behind the other's, or
/// running along it away from it. A horn is no sheet ([`thorns`] refuses
/// one a sector reaches). Where they do not part, a reading the band
/// leaves undecided is [`TouchUnread::InBand`]; sheets that meet, or a
/// curved face with no certified bend, [`crate::CurvedUnread::Unreadable`].
pub(super) fn parts<T: Decide>(
    link: &TangentLink<T>,
    r: Dir<T>,
    rd: Reading<T>,
) -> Result<(), TouchUnread> {
    known([r])?;
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let p = link.cone.p;
    let unit = r.unit().get();
    let mut arm = r.arm();
    let mut sheets: Vec<Sheet<T>> = Vec::new();
    for (j, t) in link.cone.sectors.iter().enumerate() {
        match link.cone.side(t, r, rd.into()) {
            Some(Sign::Zero) => {}
            Some(_) => continue,
            None => return Err(TouchUnread::InBand),
        }
        let tangent = link.faces[j].tangent;
        match t.place(p, r, rd.into()) {
            Ok(Place::Outside) => {}
            Ok(Place::Inside) => {
                // The ray as the plane holds it: what the ray leans off
                // the plane is a residue the readings charge.
                let at = (unit - t.outward * t.outward.dot(unit)).normalize();
                let anchor = match tangent {
                    Some(g) if g.plane_exact => Vec3::zero(),
                    Some(_) => {
                        let face = &link.faces[j];
                        let bend =
                            crate::bound_side::FaceBend::at(&face.surface, face.sense, t.apex);
                        t.outward * bend.section(at, t.outward).ok_or(unread)?
                    }
                    None => return Err(unread),
                };
                sheets.push(Sheet {
                    anchor,
                    at,
                    normal: t.outward,
                    run: Run::Both(t.outward.cross(unit).normalize()),
                    edge: None,
                });
            }
            Ok(Place::Bound) => {
                let (Some(bounds), Some(rays)) = (tangent.and_then(|g| g.bounds), t.bounds())
                else {
                    return Err(unread);
                };
                let before = sheets.len();
                let mut in_band = false;
                for (i, (b, q)) in bounds.into_iter().zip(rays).enumerate() {
                    let (on, ahead) = (
                        Picture::turn(q, p, t.outward, r, rd.into()).ok(),
                        Picture::ahead(q, p, r, rd.into()).ok(),
                    );
                    if on != Some(Sign::Zero) || ahead != Some(Sign::Positive) {
                        in_band |= on.is_none() || (on == Some(Sign::Zero) && ahead.is_none());
                        continue;
                    }
                    known([q])?;
                    let at = q.unit().get();
                    let into = if i == 0 {
                        t.outward.cross(at)
                    } else {
                        at.cross(t.outward)
                    };
                    arm = arm.min(q.arm());
                    sheets.push(Sheet {
                        anchor: b.bend.ok_or(unread)?,
                        at,
                        normal: t.outward,
                        run: Run::Half(into.normalize()),
                        edge: Some(b.edge),
                    });
                }
                if sheets.len() == before {
                    return Err(if in_band { TouchUnread::InBand } else { unread });
                }
            }
            Err(_) => return Err(TouchUnread::InBand),
        }
    }
    if sheets.len() < 2 {
        return Err(unread);
    }
    let mut in_band = false;
    for (i, a) in sheets.iter().enumerate() {
        for b in &sheets[i + 1..] {
            match apart(a, b, arm, rd) {
                Some(true) => {}
                Some(false) => return Err(unread),
                None => in_band = true,
            }
        }
    }
    if in_band {
        Err(TouchUnread::InBand)
    } else {
        Ok(())
    }
}

/// Three-valued and: false where either is, else unknown (`None`, a
/// reading in band) where either is.
fn and3(a: Option<bool>, b: Option<bool>) -> Option<bool> {
    match (a, b) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

/// Three-valued or: true where either is, else unknown where either is.
fn or3(a: Option<bool>, b: Option<bool>) -> Option<bool> {
    and3(a.map(|x| !x), b.map(|x| !x)).map(|x| !x)
}

/// A refused reading as a three-valued `false`: unknown (`None`) where it
/// refused in band, `false` where it refused for any other reason.
fn unknown(why: TouchUnread) -> Option<bool> {
    (why != TouchUnread::InBand).then_some(false)
}

/// A sign read equal to `want`: `None` where it read nothing.
fn is(sign: Option<Sign>, want: Sign) -> Option<bool> {
    sign.map(|s| s == want)
}

/// Whether two sheets along a ray decidedly do not meet one order down
/// but at an edge's point they share ([`parts`]); `None` where only a
/// reading in band stands between them and a decision.
fn apart<T: Decide>(
    a: &Sheet<T>,
    b: &Sheet<T>,
    arm: LeverBounds<T>,
    rd: Reading<T>,
) -> Option<bool> {
    let toward = |v, n| toward(arm, v, n, rd);
    if a.edge.is_some() && a.edge == b.edge {
        // One edge's two faces, from its one point: they part unless
        // they run on along one line one way.
        return match (a.run, b.run) {
            (Run::Half(wa), Run::Half(wb)) => match toward(wb, a.normal)? {
                Sign::Positive | Sign::Negative => Some(true),
                Sign::Zero => is(toward(wb, wa), Sign::Negative),
            },
            _ => Some(false),
        };
    }
    or3(misses(a, b, arm, rd), misses(b, a, arm, rd))
}

/// Whether the sheet `b` decidedly does not meet the sheet `a`, read
/// against `a`'s line in the cut ([`parts`]); `None` where a reading in
/// band leaves it open.
fn misses<T: Decide>(
    a: &Sheet<T>,
    b: &Sheet<T>,
    arm: LeverBounds<T>,
    rd: Reading<T>,
) -> Option<bool> {
    let toward = |v, n| toward(arm, v, n, rd);
    // `b`'s anchor against a line through `a`'s, of normal `n`, with
    // `also` charged beside the anchors' first-order parting, as
    // [`beside`] reads a vertex: anchors parting at first order are no
    // point of the picture.
    let off = |n: Vec3<T>, also: Option<Vec3<T>>| -> Result<Sign, TouchUnread> {
        match parting_sign(arm, (unit(a.at), unit(b.at)), unit(n), rd.band) {
            Some(Sign::Zero) => {}
            Some(Sign::Positive | Sign::Negative) => {
                return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
            }
            None => return Err(TouchUnread::InBand),
        }
        second(arm, (b.anchor - a.anchor, n), rd, |l| {
            let rd = also.map_or(rd, |w| {
                rd.charged(Distance::departure(Departure::Rise(w), a.normal, l))
            });
            rd.charged(Distance::parting_at(unit(a.at), unit(b.at), unit(n), l))
        })
        .map_err(|_| TouchUnread::InBand)
    };
    // Whether `r` reads `want`, unknown where it is in band.
    let reads = |r: Result<Sign, TouchUnread>, want: Sign| match r {
        Ok(s) => Some(s == want),
        Err(why) => unknown(why),
    };
    // `b`'s anchor decidedly behind `a`'s along `a`'s half-line.
    let behind = || match a.run {
        Run::Half(wa) => reads(off(wa, None), Sign::Negative),
        Run::Both(_) => Some(false),
    };
    let wb = match b.run {
        Run::Both(w) | Run::Half(w) => w,
    };
    // A sheet run along `a`'s line at first order may still lean toward
    // it by what that zero leaves: charged, out to the arm, where the
    // anchor's offset is read against it.
    let side = off(a.normal, None);
    let clear = off(a.normal, Some(wb));
    let decided = |r: Result<Sign, TouchUnread>| match r {
        Ok(s) => Some(s != Sign::Zero),
        Err(why) => unknown(why),
    };
    match b.run {
        Run::Both(wb) => and3(decided(clear), is(toward(wb, a.normal), Sign::Zero)),
        Run::Half(wb) => match (side.ok(), toward(wb, a.normal)) {
            (Some(s @ (Sign::Positive | Sign::Negative)), Some(Sign::Zero)) => reads(clear, s),
            (Some(s @ (Sign::Positive | Sign::Negative)), Some(g)) => Some(g == s),
            (Some(Sign::Zero), Some(Sign::Positive | Sign::Negative)) => behind(),
            (Some(Sign::Zero), Some(Sign::Zero)) => match a.run {
                Run::Half(wa) => and3(is(toward(wb, wa), Sign::Negative), behind()),
                Run::Both(_) => Some(false),
            },
            (_, None) => None,
            (None, Some(_)) => side.err().and_then(unknown),
        },
    }
}

/// **The link with each seam that another sheet runs over joined**: two
/// sectors that share an edge, on one carrier with one sense, made one
/// sector where a third sector on its plane reaches that edge's ray and
/// does not end there with it. `None` where nothing joins.
///
/// **It infers nothing.** The two faces name one surface by its key, so
/// about the edge they are the two sides of one curve on one smooth
/// sheet, which a chart or an author cut there: the sheet leaves the
/// point in the union of the two sectors, with the one plane and the one
/// bend that each read alone. A spline is not joined: one is cut where it
/// creases, so its two sides may be two planes.
///
/// **The two are at most a whole turn together**, decided ([`Place`] of
/// `a`'s first ray in `b`: outside it, or `b`'s last). A fan is kept by its
/// two ends, so two that wind further would be joined as the turn or less
/// left over, and the sheets on each other there would go unread. They stay
/// two sectors, which lie on each other.
///
/// Every seam could be joined so. It is where the cut may hide a pair
/// ([`lenses`]): another sheet on the plane reaches the edge's ray, holding
/// it inside or ending there by an edge of its own, an arc that only leaves
/// along it. Where that sheet ends there on the same edge or on one line
/// with it ([`Bound::kept_with`]), the cut is where the two sheets meet (a
/// crescent's cusp line), and it stays.
///
/// Two sectors cut along two edges join along one of them, and the other
/// stays their one bound, at both ends of a whole turn.
///
/// The joined fan is cut afresh from its two ends, as a corner's is
/// ([`super::corner_fan`]), so a sheet has one fan whichever seams cut it and
/// in whatever order the link lists its faces.
///
/// Joining is sound at every seam of at most a whole turn, so a reading in
/// band decides only whether a pair is found: one that places no sheet on
/// the ray joins nothing for it, and the link refuses as it did.
pub(super) fn joined<T: Decide>(link: &TangentLink<T>, rd: Reading<T>) -> Option<TangentLink<T>> {
    let p = link.cone.p;
    let parts = |sectors: &[Sector<T, Dir<T>>],
                 faces: &[LinkFace<T>]|
     -> Option<([usize; 2], Wedges<T>)> {
        let tangent = |k: usize| faces[k].tangent.and_then(|t| Some((t.carrier?, t.bounds?)));
        let ends = |k: usize| Some((sectors[k].wedges.first()?.0, sectors[k].wedges.last()?.1));
        let on =
            |k: usize, q: Dir<T>, r: Dir<T>| super::on_ray(p, sectors[k].outward, q, r, rd.into());
        // Whether sector `k` ends on the ray `r` as `edge` does.
        let meets = |k: usize, r: Dir<T>, edge: Bound<T>| {
            let tags = faces[k].tangent.and_then(|t| t.bounds);
            tags.zip(ends(k)).is_some_and(|([x, y], (q, w))| {
                (x.kept_with(edge) && on(k, q, r)) || (y.kept_with(edge) && on(k, w, r))
            })
        };
        // The fan of `a` and then `b`, which meet on the ray `r`, where the
        // two are decided at most a whole turn: `a`'s first ray lies outside
        // `b`, or on its last and not on `r`.
        let fan = |a: usize, b: usize, r: Dir<T>| -> Option<Wedges<T>> {
            let ((x, _), (_, y)) = (ends(a)?, ends(b)?);
            let m = sectors[a].outward;
            let off = |q: Dir<T>| {
                matches!(
                    Picture::turn(r, p, m, q, rd.into()).ok(),
                    Some(Sign::Positive | Sign::Negative)
                ) || Picture::ahead(r, p, q, rd.into()).ok() == Some(Sign::Negative)
            };
            let whole = match sectors[b].place(p, x, rd.into()).ok()? {
                Place::Outside => false,
                Place::Bound if on(b, y, x) && off(x) => true,
                Place::Bound | Place::Inside => return None,
            };
            // A whole turn is one from `x`, no cusp: no bend is read.
            let cut = super::corner_fan(sectors[a].apex, m, (x, y), [None; 2], whole, rd.band);
            let Ok(super::CornerTurn::Fan(mut wedges)) = cut else {
                return None;
            };
            if let Some(last) = wedges.last_mut() {
                last.1 = y;
            }
            Some(wedges)
        };
        let n = sectors.len();
        (0..n)
            .flat_map(|a| (0..n).map(move |b| [a, b]))
            .find_map(|[a, b]| {
                let (Some((ka, [_, out])), Some((kb, [back, _])), Some((_, r)), Some((q, _))) =
                    (tangent(a), tangent(b), ends(a), ends(b))
                else {
                    return None;
                };
                let spline = matches!(
                    faces[a].surface,
                    geom::Surface::Nurbs(_) | geom::Surface::Approx(_)
                );
                let third = |k: &usize| *k != a && *k != b;
                let seam = a != b
                    && ka == kb
                    && !spline
                    && faces[a].sense == faces[b].sense
                    && out.edge == back.edge
                    && on(a, r, q)
                    && (0..n).filter(third).all(|k| !meets(k, r, out))
                    && (0..n).filter(third).any(|k| {
                        link.cone.side(&sectors[k], r, rd.into()) == Some(Sign::Zero)
                            && matches!(
                                sectors[k].place(p, r, rd.into()),
                                Ok(Place::Inside | Place::Bound)
                            )
                    });
                seam.then(|| fan(a, b, r)).flatten().map(|f| ([a, b], f))
            })
    };
    let (mut sectors, mut faces) = (link.cone.sectors.clone(), link.faces.clone());
    while let Some(([a, b], wedges)) = parts(&sectors, &faces) {
        let end = faces[b].tangent.and_then(|t| t.bounds);
        sectors[a].wedges = wedges;
        if let (Some(t), Some([_, end])) = (&mut faces[a].tangent, end)
            && let Some([_, last]) = &mut t.bounds
        {
            *last = end;
        }
        sectors.remove(b);
        faces.remove(b);
    }
    (sectors.len() < link.cone.sectors.len()).then(|| Link {
        cone: super::Cone {
            sectors,
            ..link.cone
        },
        faces,
        horns: link.horns.clone(),
        lobes: Vec::new(),
        ball: (),
    })
}

/// What a lens or a lune holds between its two sheets ([`lenses`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lens {
    /// Void: each sheet stands on the other's outward side.
    Void,
    /// A sliver of material: each stands behind the other.
    Sliver,
}

impl Lens {
    /// What a pair of this kind has to lie in.
    pub(super) fn lies_in(self) -> Material {
        match self {
            Self::Void => Material::In,
            Self::Sliver => Material::Out,
        }
    }
}

/// **The link's lenses and lunes, one order down**: pairs of sectors on
/// one wedge `W`, `W` the whole of one of them, `j`, and the first or
/// last part of the other, `i`, taken the other way round (or anywhere
/// on `i` where it is a planar face's whole plane, [`along_a_line`]; or an
/// end of each, each running on past the other's bound, [`overlap`]),
/// each end of `W` closing ([`Close`]), and not both planes (two planes
/// on each other are a slit, [`super::rest::one_material`]'s to refuse).
/// Both ends pinches is a **lens**; a cap or a mouth at either end, a
/// **lune**.
/// Each pair's kind is read by [`kind`]. A candidate pair that does not
/// read refuses as [`kind`] says; a sector in two pairs is
/// [`crate::CurvedUnread::Unreadable`]; a pair whose ends do not close is
/// none, and its sheets stay on each other. The argument:
/// `crates/topo/src/link/README.md`, beside the first-order one.
pub(super) fn lenses<T: Decide>(
    link: &TangentLink<T>,
    rd: Reading<T>,
) -> Result<Vec<OneWedge<T>>, TouchUnread> {
    let n = link.cone.sectors.len();
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let mut out: Vec<OneWedge<T>> = Vec::new();
    for j in 0..n {
        for i in (0..n).filter(|&i| i != j) {
            let Some(found) = pair(link, [i, j], rd) else {
                continue;
            };
            // Two sectors of one wedge each are one pair either way round.
            if out.iter().any(|w| w.pair == [j, i]) {
                continue;
            }
            if out
                .iter()
                .any(|w| w.pair.contains(&i) || w.pair.contains(&j))
            {
                return Err(unread);
            }
            out.push(found?);
        }
    }
    Ok(out)
}

/// **Two sectors on one wedge, read one order down** ([`lenses`]): the
/// pair `[i, j]`, the wedge `W` of `j`'s fan they share, what lies between
/// their sheets, the horns that cap it (`(horn, a point of its ray)`), and
/// each of the two that runs on past the wedge (a mouth) less it, bounded
/// at the mouth by the other's edge there.
pub(super) struct OneWedge<T: Decide> {
    pub(super) pair: [usize; 2],
    pub(super) wedge: (Dir<T>, Dir<T>),
    pub(super) kind: Lens,
    pub(super) caps: Vec<(usize, Dir<T>)>,
    pub(super) rest: Vec<FaceSector<T, Dir<T>>>,
}

impl<T: Decide> OneWedge<T> {
    /// The wedge as a sector of the one sheet that turns with it.
    pub(super) fn sector(&self, link: &TangentLink<T>) -> Sector<T, Dir<T>> {
        let s = &link.cone.sectors[self.pair[1]];
        Sector {
            outward: s.outward,
            apex: s.apex,
            wedges: vec![self.wedge],
            closed: false,
        }
    }
}

/// How a pair's sheets meet at one end of its wedge ([`pair`]).
#[derive(Clone, Copy)]
enum Close {
    /// Both sectors bounded there as their faces keep it
    /// ([`Bound::kept_with`]): one edge, or two lines on one line, which
    /// both faces hold. `straight` where the edges are lines.
    Pinch { straight: bool },
    /// Both bounded there by the two edges of the horn with this index,
    /// which spans the gap between the sheets.
    Cap(usize),
    /// One of the two runs on past the end, a direction inside its fan
    /// ([`held`], [`overlap`]).
    Mouth,
    /// `j` is bounded there by a line edge lying in the planar face `i`'s
    /// plane, `i` running on past it ([`along_a_line`]): both faces hold
    /// the line, as at a pinch of two lines.
    Lying,
}

/// **The pair `(i, j)` on one wedge** ([`lenses`]): `None` where it is no
/// candidate — neither `j` one wedge, `W`, which `i` holds on its plane the
/// other way round from one of its bounds ([`held`]), nor the two sharing
/// an end of each ([`overlap`]), both planes, or an end that does not close
/// ([`Close`]); `Some(Err)` where it is one and does not read ([`kind`]).
fn pair<T: Decide>(
    link: &TangentLink<T>,
    [i, j]: [usize; 2],
    rd: Reading<T>,
) -> Option<Result<OneWedge<T>, TouchUnread>> {
    let p = link.cone.p;
    let (s, t) = (&link.cone.sectors[i], &link.cone.sectors[j]);
    let (Some(ti), Some(tj)) = (link.faces[i].tangent, link.faces[j].tangent) else {
        return None;
    };
    let [j0, j1] = tj.bounds?;
    if super::rest::planar(link, i) && super::rest::planar(link, j) {
        return None;
    }
    let one = match t.wedges.as_slice() {
        &[w] => Some(w),
        _ => None,
    };
    let Some([i0, i1]) = ti.bounds else {
        return along_a_line(link, [i, j], ti, one?, [j0, j1], rd);
    };
    // `W` on `i`'s plane the other way round, one end of it on `i`'s bound
    // and the other on its bound or inside its fan.
    let Some(((c, d), held)) = one.and_then(|w| Some((w, held(link, i, w, rd)?))) else {
        return overlap(link, [i, j], [ti, tj], [[i0, i1], [j0, j1]], rd);
    };
    let held = match held {
        Ok(held) => held,
        Err(why) => return Some(Err(why)),
    };
    // `i`'s rays at `d` and `c`, its own edge at each it is bounded at, and
    // the rest of it, bounded where it was cut by `j`'s edge.
    let ([x, y], [at_d, at_c], rest) = match held {
        Held::Whole(rays) => (rays, [Some(i0), Some(i1)], None),
        Held::First { rays, rest } => (rays, [Some(i0), None], Some((rest, [j0, i1]))),
        Held::Last { rays, rest } => (rays, [None, Some(i1)], Some((rest, [i0, j1]))),
    };
    // A horn's two edges leave its vertex along one ray (`corner_fan`'s
    // cusp), so its edge out is read on the ray and stands for both.
    let close = |ei: Option<Bound<T>>, ej: Bound<T>, ray: Dir<T>| match ei {
        None => Some(Close::Mouth),
        Some(ei) if ei.kept_with(ej) => Some(Close::Pinch {
            straight: ei.line && ej.line,
        }),
        Some(ei) => link
            .horns
            .iter()
            .position(|h| {
                let [(e0, b0), (_, b1)] = h.ends;
                ((b0.edge, b1.edge) == (ei.edge, ej.edge)
                    || (b0.edge, b1.edge) == (ej.edge, ei.edge))
                    && super::on_ray(p, s.outward, ray, e0, rd.into())
            })
            .map(Close::Cap),
    };
    let ends = [(y, close(at_c, j0, y)?), (x, close(at_d, j1, x)?)];
    let rest = rest
        .map(|(wedges, bounds)| less_wedge(link, i, ti, wedges, bounds))
        .into_iter()
        .collect();
    Some(one_wedge(link, [i, j], (c, d), ends, rest, rd))
}

/// **Where sector `i`'s fan holds a pair's wedge `W`** ([`held`]), with
/// `i`'s rays at `W`'s two ends, `W` running counterclockwise about `i`'s
/// normal from the first to the second, and `i`'s fan past `W`.
enum Held<T: Decide> {
    /// `W` is all of it.
    Whole([Dir<T>; 2]),
    /// `W` is its first part, from its first ray.
    First { rays: [Dir<T>; 2], rest: Wedges<T> },
    /// `W` is its last part, up to its last ray.
    Last { rays: [Dir<T>; 2], rest: Wedges<T> },
}

/// **The wedge `W` from `c` to `d` of another sector, held by sector
/// `i`'s fan the other way round** ([`pair`]): from `d` to `c` about `i`'s
/// normal, so the two normals are opposed, with one end on `i`'s bound on
/// its side and the other on its other bound or inside the fan. A ray
/// inside the fan is a direction of `i`'s plane like any other: `i` is cut
/// there ([`Link::cut_at`]) whichever rays its fan was drawn with. `None`
/// where `i` holds no such wedge; one whose cut is in band is
/// [`TouchUnread::InBand`].
fn held<T: Decide>(
    link: &TangentLink<T>,
    i: usize,
    (c, d): (Dir<T>, Dir<T>),
    rd: Reading<T>,
) -> Option<Result<Held<T>, TouchUnread>> {
    let p = link.cone.p;
    let s = &link.cone.sectors[i];
    let (&(first, _), &(_, last)) = (s.wedges.first()?, s.wedges.last()?);
    let on = |q: Dir<T>, x: Dir<T>| super::on_ray(p, s.outward, q, x, rd.into());
    if Picture::turn(d, p, s.outward, c, rd.into()).ok() != Some(Sign::Positive) {
        return None;
    }
    match (on(first, d), on(last, c)) {
        (true, true) => Some(Ok(Held::Whole([first, last]))),
        (true, false) => Some(parted(link, i, c, rd)?.map(|(y, _, rest)| Held::First {
            rays: [first, y],
            rest,
        })),
        (false, true) => Some(parted(link, i, d, rd)?.map(|(x, rest, _)| Held::Last {
            rays: [x, last],
            rest,
        })),
        (false, false) => None,
    }
}

/// **Sector `k`'s fan parted at `q`**, a ray inside it: `k`'s own ray there,
/// and the wedges before and after it. `None` where no wedge of the fan
/// holds `q` past its first ray; [`TouchUnread::InBand`] where a wedge's
/// cut is in band.
fn parted<T: Decide>(
    link: &TangentLink<T>,
    k: usize,
    q: Dir<T>,
    rd: Reading<T>,
) -> Option<Result<Parted<T>, TouchUnread>> {
    let s = &link.cone.sectors[k];
    for (at, &(a, b)) in s.wedges.iter().enumerate() {
        let (before, after) = (&s.wedges[..at], &s.wedges[at + 1..]);
        if super::on_ray(link.cone.p, s.outward, b, q, rd.into()) {
            return Some(Ok((b, s.wedges[..=at].to_vec(), after.to_vec())));
        }
        match link.cut_at(s, (a, b), q, rd) {
            Ok(None) => {}
            Ok(Some(r)) => {
                let before = before.iter().copied().chain([(a, r)]).collect();
                let after = [(r, b)].into_iter().chain(after.iter().copied()).collect();
                return Some(Ok((r, before, after)));
            }
            Err(why) => return Some(Err(why)),
        }
    }
    None
}

/// A fan parted at a ray ([`parted`]): its ray there, and the wedges before
/// and after.
type Parted<T> = (Dir<T>, Wedges<T>, Wedges<T>);

/// **The pair `(i, j)` where neither holds the other** ([`pair`]): their
/// fans share a wedge `W` that is the last part of both or the first of
/// both, a mouth at each end, one on each sheet. Each sheet is cut at the
/// other's edge ([`parted`]) and leaves its remainder. Where `W` is either,
/// two wedges, this is the last, and the first is found where the remainder
/// is read. `None` where they share none; a cut in band is
/// [`TouchUnread::InBand`]. The argument: `crates/topo/src/link/README.md`,
/// "A mouth on each sheet".
fn overlap<T: Decide>(
    link: &TangentLink<T>,
    [i, j]: [usize; 2],
    [ti, tj]: [Tangent<T>; 2],
    [bi, bj]: [[Bound<T>; 2]; 2],
    rd: Reading<T>,
) -> Option<Result<OneWedge<T>, TouchUnread>> {
    let p = link.cone.p;
    let (s, t) = (&link.cone.sectors[i], &link.cone.sectors[j]);
    // From `a` round to `b` about sector `k`'s normal, under half a turn.
    let under = |k: &Sector<T, Dir<T>>, a: Dir<T>, b: Dir<T>| {
        Picture::turn(a, p, k.outward, b, rd.into()).ok() == Some(Sign::Positive)
    };
    // `W` as the `last` part of both fans, or the first.
    let part = |last: bool| {
        let end = |k: &Sector<T, Dir<T>>| {
            Some(if last {
                k.wedges.last()?.1
            } else {
                k.wedges.first()?.0
            })
        };
        let (a, b) = (end(s)?, end(t)?);
        // `W` runs one way about `i`'s normal and back about `j`'s: the two
        // are opposed.
        let (from, to) = if last { (b, a) } else { (a, b) };
        if !(under(s, from, to) && under(t, to, from)) {
            return None;
        }
        // Sector `k` cut strictly inside its fan at the other's end `q`: its
        // ray there, and what is left of it, bounded there by the other's
        // edge.
        let cut = |k: usize, tk, q, own: [Bound<T>; 2], other: [Bound<T>; 2]| {
            Some(match parted(link, k, q, rd)? {
                Err(why) => Err(why),
                Ok((_, _, after)) if after.is_empty() => return None,
                Ok((ray, before, after)) => {
                    let (left, bounds) = if last {
                        (before, [own[0], other[1]])
                    } else {
                        (after, [other[0], own[1]])
                    };
                    Ok((ray, less_wedge(link, k, tk, left, bounds)))
                }
            })
        };
        let both = (cut(i, ti, b, bi, bj)?, cut(j, tj, a, bj, bi)?);
        let ((on_i, rest_i), (on_j, rest_j)) = match both {
            (Ok(on_i), Ok(on_j)) => (on_i, on_j),
            (Err(why), _) | (_, Err(why)) => return Some(Err(why)),
        };
        let wedge = if last { (on_j, b) } else { (b, on_j) };
        let ends = [(on_i, Close::Mouth), (on_j, Close::Mouth)];
        let rest = vec![rest_i, rest_j];
        Some(one_wedge(link, [i, j], wedge, ends, rest, rd))
    };
    part(true).or_else(|| part(false))
}

/// **Sector `i` less a pair's wedge**, as the remainder holds it
/// ([`OneWedge::rest`]): `i`'s plane and face, the `wedges` left of its
/// fan, bounded by `bounds`.
fn less_wedge<T: Decide>(
    link: &TangentLink<T>,
    i: usize,
    ti: Tangent<T>,
    wedges: Wedges<T>,
    bounds: [Bound<T>; 2],
) -> FaceSector<T, Dir<T>> {
    let s = &link.cone.sectors[i];
    FaceSector {
        sector: Sector {
            outward: s.outward,
            apex: s.apex,
            wedges,
            closed: false,
        },
        face: LinkFace {
            tangent: Some(Tangent {
                bounds: Some(bounds),
                ..ti
            }),
            ..link.faces[i].clone()
        },
    }
}

/// **A candidate pair read** ([`pair`], [`along_a_line`]): its kind
/// ([`kind`]) over the wedge `(c, d)` closing as `ends` say, the horns
/// that cap it, and `rest`, what of the two runs on past the wedge.
fn one_wedge<T: Decide>(
    link: &TangentLink<T>,
    [i, j]: [usize; 2],
    wedge: (Dir<T>, Dir<T>),
    ends: [(Dir<T>, Close); 2],
    rest: Vec<FaceSector<T, Dir<T>>>,
    rd: Reading<T>,
) -> Result<OneWedge<T>, TouchUnread> {
    let caps = ends
        .iter()
        .filter_map(|&(r, e)| match e {
            Close::Cap(h) => Some((h, r)),
            Close::Pinch { .. } | Close::Mouth | Close::Lying => None,
        })
        .collect();
    kind(link, [i, j], ends, rd).map(|kind| OneWedge {
        pair: [i, j],
        wedge,
        kind,
        caps,
        rest,
    })
}

/// **The pair `(i, j)`, `j` a sheet on the planar face `i`'s whole plane,
/// bounded by a line in it** ([`pair`], which has read `i` with no bound,
/// `j` the one wedge `(c, d)` bounded by `j0` and `j1`, and the two not
/// both planes): `i` a planar face (`ti`), the wedge on its plane the
/// other way round, one end of it a line edge of `j` ([`Close::Lying`])
/// and the other a mouth. `None` where it is no such pair. No other
/// sector may hold the line's ray inside it: cut along the line, `i`
/// would no longer be read crossing it there
/// ([`crate::CurvedUnread::Unreadable`]; a reading in band,
/// [`TouchUnread::InBand`]). The remainder's sector is `i` less the
/// wedge, the rest of its turn, bounded by `j`'s edges. The argument:
/// `crates/topo/src/link/README.md`, beside the lune's.
fn along_a_line<T: Decide>(
    link: &TangentLink<T>,
    [i, j]: [usize; 2],
    ti: Tangent<T>,
    (c, d): (Dir<T>, Dir<T>),
    [j0, j1]: [Bound<T>; 2],
    rd: Reading<T>,
) -> Option<Result<OneWedge<T>, TouchUnread>> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let p = link.cone.p;
    let s = &link.cone.sectors[i];
    if !ti.plane_exact {
        return None;
    }
    // The wedge runs from `c` round to `d` about `j`'s outward normal,
    // and the other way about `i`'s: the normals are opposed.
    if !(super::rest::in_plane_of(link, j, i, rd)
        && Picture::turn(d, p, s.outward, c, rd.into()).ok() == Some(Sign::Positive))
    {
        return None;
    }
    let (ends, line) = match (j0.line, j1.line) {
        (true, false) => ([(c, Close::Lying), (d, Close::Mouth)], c),
        (false, true) => ([(c, Close::Mouth), (d, Close::Lying)], d),
        _ => return None,
    };
    for (k, other) in link.cone.sectors.iter().enumerate() {
        if k == i || k == j {
            continue;
        }
        match link.cone.side(other, line, rd.into()) {
            Some(Sign::Positive | Sign::Negative) => continue,
            Some(Sign::Zero) => {}
            None => return Some(Err(TouchUnread::InBand)),
        }
        match other.place(p, line, rd.into()) {
            Ok(Place::Outside | Place::Bound) => {}
            Ok(Place::Inside) => return Some(Err(unread)),
            Err(_) => return Some(Err(TouchUnread::InBand)),
        }
    }
    // `i` less the wedge: from `c` counterclockwise about its normal to `d`.
    let turn = super::corner_fan(
        s.apex,
        s.outward,
        (c, d),
        [j0.bend, j1.bend],
        false,
        rd.band,
    );
    let wedges = match turn {
        Ok(super::CornerTurn::Fan(wedges)) => wedges,
        Ok(super::CornerTurn::Horn) => return Some(Err(unread)),
        Err(why) => return Some(Err(why)),
    };
    let rest = less_wedge(link, i, ti, wedges, [j0, j1]);
    Some(one_wedge(link, [i, j], (c, d), ends, vec![rest], rd))
}

/// Whether sector `k`'s face is developable: a plane, a cylinder or a
/// cone, whose tangent plane is one along each line it holds.
fn developable<T: Decide>(link: &TangentLink<T>, k: usize) -> bool {
    matches!(
        link.faces[k].surface,
        geom::Surface::Plane { .. } | geom::Surface::Cylinder { .. } | geom::Surface::Cone { .. }
    )
}

/// **A pair's kind** ([`pair`]). Along `W` from `u₀` to `u₁`, the second
/// sheet past the first along the first's outward `m` is the quadratic
/// form `q((1 − t)u₀ + t·u₁) = b₀(1 − t)² + 2b₁t(1 − t) + b₂t²`, `b₀ = q(u₀)`,
/// `b₂ = q(u₁)`, `b₁` its polar value
/// ([`crate::bound_side::FaceBend::section`], polarised). A pinch or a
/// line in the other's plane reads its `b` Zero, but for one edge whose
/// direction is read as where `b` is ([`Dir::runs_in_a_tangency`]); a cap or a mouth reads
/// its `b` decided, one sign `σ` for all of them; `b₁`, as the gap it
/// makes along the unit middle, reads `σ`, or Zero where every pinch is a
/// line on developable faces ([`developable`]); where no end is open,
/// `b₁` alone decides `σ` (a lens). Each sign is read at the arm with the
/// two planes' parting along its ray charged. `σ` positive is a void,
/// each sheet on the other's outward side, and a cap's horn must face
/// into `W` for a void and out of it for a sliver. A sign the band leaves
/// undecided is [`TouchUnread::InBand`]; any other reading that does not
/// hold, or a face with no certified bend, is
/// [`crate::CurvedUnread::Unreadable`].
/// The argument: `crates/topo/src/link/README.md`, beside the first-order one.
fn kind<T: Decide>(
    link: &TangentLink<T>,
    [i, j]: [usize; 2],
    ends: [(Dir<T>, Close); 2],
    rd: Reading<T>,
) -> Result<Lens, TouchUnread> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    // A cap is read by its horn's edges' bends.
    known(
        ends.into_iter()
            .filter(|(_, close)| matches!(close, Close::Cap(_)))
            .map(|(q, _)| q),
    )?;
    let (s, t) = (&link.cone.sectors[i], &link.cone.sectors[j]);
    let m = s.outward;
    let arm = ends
        .map(|(q, _)| q)
        .into_iter()
        .chain(t.wedges.iter().flat_map(|&(c, d)| [c, d]))
        .map(Dir::arm)
        .fold(ends[0].0.arm(), LeverBounds::min);
    let bend = |k: usize| {
        let face = &link.faces[k];
        crate::bound_side::FaceBend::at(&face.surface, face.sense, link.cone.sectors[k].apex)
    };
    let (first, then) = (bend(i), bend(j));
    // The second sheet past the first along `m`, per arc length squared,
    // along `u` (a quadratic form: `u` need not be a unit).
    let rise = |u: Vec3<T>| -> Result<T, TouchUnread> {
        Ok(then.section(u, m).ok_or(unread)? - first.section(u, m).ok_or(unread)?)
    };
    // The gap `r` makes along `m` one order down, its sign at both bounds
    // of the arm with the two planes' parting along the unit `u` (its
    // distance off each, whichever sector's rays it was read from)
    // charged, or on the band alone.
    // `off` is how far the gap over a stretch can stand from the true
    // directions'.
    let gap = |r: T, u: Option<Vec3<T>>, off: &dyn Fn(T) -> Drift<T>| {
        second(arm, (m * r, m), rd, |l| {
            let rd = match u {
                Some(u) => rd
                    .charged(Distance::departure(Departure::Rise(u), s.outward, l))
                    .charged(Distance::departure(Departure::Rise(u), t.outward, l)),
                None => Reading::plain(rd.band),
            };
            rd.drifted(off(l.length()))
        })
    };
    let half = |l: T| l.powi(2) * T::from_f64(0.5);
    // How far the two planes can part along `q` past where they read: what
    // each can lean, and what `q`'s error turns it by across the parting that
    // they read, a charge of the second order that no row tells from none.
    let tilts = s.tilt().plus(t.tilt());
    let parting = (t.outward.turned_toward(s.outward) - s.outward).norm();
    let parts = |q: Dir<T>, l: T| q.error_over(l).times(parting * l).plus(tilts.times(l));
    // The most the gap bends along any unit, so a form of two units, one
    // moved by `e`, moves by `turns·e` at most.
    let turns = [first, then]
        .into_iter()
        .filter_map(crate::bound_side::FaceBend::radius)
        .fold(T::zero(), |sum, r| sum + T::one() / r);
    let [u0, u1] = ends.map(|(q, _)| q.unit().get());
    let mut sigma: Option<Sign> = None;
    let (mut pinched, mut straight) = (false, true);
    for (q, close) in ends {
        let u = q.unit().get();
        let b = rise(u)?;
        let off = |l: T| {
            let e = q.error_over(l);
            let bent = e.times(turns * (T::from_f64(2.0) + e.amount()) * half(l));
            bent.plus(parts(q, l))
        };
        match close {
            Close::Pinch { .. } | Close::Lying => {
                pinched = true;
                straight &= matches!(close, Close::Lying | Close::Pinch { straight: true });
                // The one edge of the two sheets, whose direction is where
                // this gap is zero.
                if q.runs_in_a_tangency() {
                    continue;
                }
                match gap(b, None, &off).ok() {
                    Some(Sign::Zero) => {}
                    Some(Sign::Positive | Sign::Negative) => return Err(unread),
                    None => return Err(TouchUnread::InBand),
                }
            }
            Close::Cap(_) | Close::Mouth => match gap(b, Some(u), &off) {
                Ok(g @ (Sign::Positive | Sign::Negative)) if sigma.is_none_or(|x| x == g) => {
                    sigma = Some(g);
                }
                Ok(_) => return Err(unread),
                Err(_) => return Err(TouchUnread::InBand),
            },
        }
    }
    // At a pinch `b₀` is zero, and `b₁` Zero leaves the sheets' parting
    // beside it to third order: two curves on both faces may leave the
    // pinch's ray there, one of them inside `W`. Two developable faces
    // holding one line are tangent along all of it, so their parting is
    // `t²` times a function `b₂`'s sign holds near it. With no pinch the
    // form is `b₀(1 − t)² + b₂t²` there, of one sign.
    let flat = !pinched || (straight && developable(link, i) && developable(link, j));
    let mid = (u0 + u1).normalize();
    // `b₁` as the separation it makes at the middle: the middle direction
    // `(u₀ + u₁)/2` is `√((1 + cos φ)/2)` long, so a polar value `b₁` is a
    // gap of `b₁/(1 + cos φ)` along the unit middle (a lens's whole gap
    // there, its `b₀` and `b₂` zero), and that bounds the dip it can make
    // anywhere along `W`. Read raw, it overstates a wedge under a quarter
    // turn by up to twice.
    let polar =
        (rise(u0 + u1)? - rise(u0)? - rise(u1)?) * T::from_f64(0.5) / (T::one() + u0.dot(u1));
    // `b₁` by both ends' errors, and `1 + cos φ`, which it is read over.
    let off = |l: T| {
        let [e0, e1] = ends.map(|(q, _)| q.error_over(l));
        let both = e0.plus(e1).plus(e0.times(e1.amount()));
        let bent = both.times((turns + polar.abs()) / (T::one() + u0.dot(u1)) * half(l));
        let [p0, p1] = ends.map(|(q, _)| parts(q, l));
        bent.plus(p0).plus(p1)
    };
    let sigma = match (gap(polar, Some(mid), &off), sigma) {
        (Ok(Sign::Zero), Some(g)) if flat => g,
        (Ok(g @ (Sign::Positive | Sign::Negative)), None) => g,
        (Ok(g), Some(e)) if g == e => g,
        (Ok(_), _) => return Err(unread),
        (Err(_), _) => return Err(TouchUnread::InBand),
    };
    for (_, close) in ends {
        if let Close::Cap(h) = close {
            match toward(arm, mid, link.horns[h].outward, rd) {
                Some(g) if g == sigma => {}
                Some(_) => return Err(unread),
                None => return Err(TouchUnread::InBand),
            }
        }
    }
    Ok(if sigma == Sign::Positive {
        Lens::Void
    } else {
        Lens::Sliver
    })
}
