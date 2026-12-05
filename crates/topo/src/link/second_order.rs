//! **A tangent link one order down, at a ray where its first order
//! ties** ([`super::rest::one_material`]): a cusp corner's face, which
//! side of the shared tangent its two edges bend to ([`cusp`]); a ray
//! where every sheet is a horn, the thorn they bound ([`thorns`]); and a
//! ray where sheets' bounds or planes meet without an edge they share,
//! whether the sheets part across it ([`parts`]); and two sheets on one
//! wedge, pinched at its ends by edges both faces hold, capped by a
//! horn, open where one runs on, or along a line edge of one lying in
//! the other's whole plane, which side of the other each bends to
//! ([`lenses`]: lenses and lunes).
//!
//! The picture these read, the cut square to the tied ray scaled by
//! `2/s²`, and why a sign read at the arm with the first order's residue
//! charged ([`Reading::charged`]) is the germ's, are argued once, in
//! `crates/topo/README.md` beside the first-order link claim. Every
//! reading here is a sign of that picture at the arm `l`, the Taylor
//! term `Δκ·l²/2` in metres ([`Distance::departure`], `Parted`), under
//! the K row [`LINK_SECOND_ORDER`].

use super::metric::{self, Departure, Distance, Reading};
use super::{
    Band, Bound, CurvedUnread, Decide, FaceSector, LINK_PLANE, LINK_SECOND_ORDER, Link, LinkFace,
    Material, Place, Point3, Sector, Segment, Sign, Tangent, TouchUnread, Vec3, ahead, wedge_side,
};
use crate::entity::EdgeKey;
use geom_core::Lever;
use geom_core::ladder::{Climb, Rung, climb_agreeing};

/// The arm of a departure `d` from `apex`: the point it reaches, read
/// from `apex` (the link's own idiom, [`Link::of`]).
pub(super) fn reach<T: Decide>(apex: Point3<T>, d: Vec3<T>) -> Lever<T> {
    geom_brep::ExtentBall::point(apex + d).lever_from(apex)
}

/// The side of the plane through `p` of normal `n` that the direction
/// `v` reaches at the arm `l`.
fn toward<T: Decide>(p: Point3<T>, l: T, v: Vec3<T>, n: Vec3<T>, rd: Reading<T>) -> Option<Sign> {
    metric::sign_over(LINK_PLANE, Distance::of(p + v * l, p, n), rd)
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
    apex: Point3<T>,
    m: Vec3<T>,
    (d0, d1): (Vec3<T>, Vec3<T>),
    [k0, k1]: [Vec3<T>; 2],
    band: Band,
) -> Result<Cusp, TouchUnread> {
    let arm = reach(apex, d0).min(reach(apex, d1));
    let l = arm.length();
    let (t0, t1) = (d0.normalize(), d1.normalize());
    let w = m.cross(t0).normalize();
    super::lever_log_rays("cusp", &[d0, d1], l, |l| {
        let lever = Lever::of_consumed_extent(l);
        let residue = Distance::of(apex + t1 * l, apex + t0 * l, w);
        let bend = Distance::departure(Departure::Parted(k1 - k0), w, lever);
        match metric::settle_as(LINK_SECOND_ORDER, bend, Reading::plain(band).charged(residue)) {
            Ok(s) => format!("{s:?}"),
            Err(_) => "InBand".into(),
        }
    });
    let residue = Distance::of(apex + t1 * l, apex + t0 * l, w);
    let bend = Distance::departure(Departure::Parted(k1 - k0), w, arm);
    match metric::settle_as(
        LINK_SECOND_ORDER,
        bend,
        Reading::plain(band).charged(residue),
    ) {
        Ok(Sign::Positive) => Ok(Cusp::Horn),
        Ok(Sign::Negative) => Ok(Cusp::Whole),
        Ok(Sign::Zero) => Err(TouchUnread::Curved(CurvedUnread::Unreadable)),
        Err(_) => Err(TouchUnread::InBand),
    }
}

/// **The link's horns, read as the thorns they bound**: every horn is
/// held to a cycle of horns along one ray, each meeting the next at the
/// edge back into it. One order down a cycle is
/// a polygon, its vertices the edges' points and its sides the horns'
/// segments. It is read as one where every vertex off a side stands
/// strictly on one side of that side's face, the same side for every
/// side and vertex ([`LINK_SECOND_ORDER`], the band charged): then each
/// side's line has every other vertex strictly on one side of it, so the
/// polygon is convex and simple, and every face's outward normal points
/// out of it (a thorn of material) or every one into it (a needle of
/// void). The cone of the link's sectors must read the ray decidedly
/// outside its material for a thorn, inside it for a needle
/// ([`super::Cone::reads_over`]; a cone of no sector is nowhere): so no
/// sheet of the cone comes near the ray, and the region round the
/// polygon winds one less than inside it for a thorn, one more for a
/// needle. Two cycles must lie on rays decidedly apart.
///
/// `Ok(true)` where a cone of some sector reads a thorn's ray decidedly
/// inside its material, or a needle's outside it: the polygon then winds
/// a third value against the two the cone's region takes, which is an
/// overlap wherever the cone reads one material (`rest::one_material`
/// reads that, and the argument is `crates/topo/README.md`'s). A reading
/// the band leaves undecided is [`TouchUnread::InBand`]; anything else is
/// [`crate::CurvedUnread::Unreadable`]: a horn beside a sector along its
/// ray, a ring of two horns (no vertex off a side), a polygon not convex,
/// a needle in a cone of no sector.
pub(super) fn thorns<T: Decide>(link: &Link<T>, rd: Reading<T>) -> Result<bool, TouchUnread> {
    let (p, horns) = (link.cone.p, &link.horns);
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let along = |d: Vec3<T>, l: T| p + d.normalize() * l;
    // Each horn's next: the horn whose edge out is this one's edge back
    // in, along the same ray.
    let next = |i: usize| -> Result<usize, TouchUnread> {
        let (d1, b1) = horns[i].ends[1];
        let l = d1.norm();
        let ahead_of = |j: usize| ahead(p, along(d1, l), along(horns[j].ends[0].0, l), rd);
        let on = || (0..horns.len()).filter(|&j| horns[j].ends[0].1.edge == b1.edge);
        let mut found = on().filter(|&j| ahead_of(j) == Some(Sign::Positive));
        match (found.next(), found.next()) {
            (Some(j), None) => Ok(j),
            _ if on().any(|j| ahead_of(j).is_none()) => Err(TouchUnread::InBand),
            _ => Err(unread),
        }
    };
    let mut seen = vec![false; horns.len()];
    let mut rays: Vec<(Point3<T>, Vec<usize>)> = Vec::new();
    let mut overlap = false;
    for start in 0..horns.len() {
        if seen[start] {
            continue;
        }
        let mut cycle = vec![start];
        seen[start] = true;
        let mut at = next(start)?;
        while at != start {
            if seen[at] {
                return Err(unread);
            }
            seen[at] = true;
            cycle.push(at);
            at = next(at)?;
        }
        let arm = cycle
            .iter()
            .flat_map(|&i| horns[i].ends.map(|(d, _)| reach(p, d)))
            .fold(reach(p, horns[start].ends[0].0), Lever::min);
        let l = arm.length();
        let vertex = |i: usize| horns[cycle[i]].ends[0];
        {
            let keys: Vec<Vec3<T>> = cycle.iter().flat_map(|&i| horns[i].ends.map(|(d, _)| d)).collect();
            super::lever_log_rays("thorns", &keys, l, |_| String::new());
        }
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
        let side = match climb_agreeing(
            pairs,
            |(i, j)| {
                let (ta, a) = vertex(i);
                match beside(p, (ta, a), vertex(j), horns[cycle[i]].outward, arm, rd) {
                    Ok(s) => Rung::Answers(Ok(s)),
                    Err(why) => Rung::Aborts(Err(why)),
                }
            },
            |x: &Result<Sign, TouchUnread>, y: &Result<Sign, TouchUnread>| x == y,
        ) {
            Ok(Climb::Answered { answer, .. }) => answer?,
            Ok(Climb::Passed | Climb::Undecided(())) | Err(_) => return Err(unread),
        };
        let ray = along(horns[start].ends[0].0, l);
        let around = link
            .cone
            .material_round(ray, rd)
            .ok_or(TouchUnread::InBand)?;
        match (side, around) {
            (Sign::Negative, Material::Out) | (Sign::Positive, Material::In) => {}
            (Sign::Negative, Material::In) | (Sign::Positive, Material::Out)
                if !link.cone.sectors.is_empty() =>
            {
                overlap = true;
            }
            _ => return Err(unread),
        }
        rays.push((ray, cycle));
    }
    for (k, (ray, cycle)) in rays.iter().enumerate() {
        for (other, _) in &rays[k + 1..] {
            let off = |f: &usize| {
                metric::sign_as(
                    LINK_PLANE,
                    Distance::of(*other, p, horns[*f].outward),
                    rd.band,
                )
            };
            let apart = ahead(p, *ray, *other, rd);
            if apart == Some(Sign::Negative)
                || cycle
                    .iter()
                    .any(|f| matches!(off(f), Some(Sign::Positive | Sign::Negative)))
            {
                continue;
            }
            return Err(
                if apart.is_none() || cycle.iter().any(|f| off(f).is_none()) {
                    TouchUnread::InBand
                } else {
                    unread
                },
            );
        }
    }
    Ok(overlap)
}

/// **The edge `c`'s point against the face through the edge `a`'s, one
/// order down**: the sign of `(κ_c − κ_a)·m · l²/2`, `m` the face's
/// outward unit normal and `ta`, `tc` the edges' departures, their
/// first-order parting off the face's plane charged. Where that parting
/// is decided off zero the edge leaves the face's plane, so it is no
/// point of the picture: [`crate::CurvedUnread::Unreadable`]. A parting
/// or a sign the band leaves undecided is [`TouchUnread::InBand`].
fn beside<T: Decide>(
    p: Point3<T>,
    (ta, a): (Vec3<T>, Bound<T>),
    (tc, c): (Vec3<T>, Bound<T>),
    m: Vec3<T>,
    arm: Lever<T>,
    rd: Reading<T>,
) -> Result<Sign, TouchUnread> {
    let l = arm.length();
    let residue = Distance::of(p + tc.normalize() * l, p + ta.normalize() * l, m);
    match metric::sign_as(LINK_PLANE, residue, rd.band) {
        Some(Sign::Zero) => {}
        Some(Sign::Positive | Sign::Negative) => {
            return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
        }
        None => return Err(TouchUnread::InBand),
    }
    metric::settle_as(
        LINK_SECOND_ORDER,
        Distance::departure(Departure::Parted(c.bend - a.bend), m, arm),
        rd.charged(residue),
    )
    .map_err(|_| TouchUnread::InBand)
}

/// **Two circles' arcs along one ray, on one circle** (`rest::kept_bound`):
/// the edges `a` and `c` leaving `p` along the rays through `qa` and
/// `qc`, read on one ray in a sector's plane of outward unit `m`, both
/// circles' arcs, whose curvature vectors read Zero apart one order down
/// at the arm, off the plane and square to the ray in it. A point, a
/// tangent and a curvature vector fix a circle, so the two arcs lie on one
/// circle as the band reads it, as two lines on one ray lie on one line.
/// The argument: `crates/topo/README.md`, beside the first-order one.
pub(super) fn one_circle<T: Decide>(
    p: Point3<T>,
    (qa, a): (Point3<T>, Bound<T>),
    (qc, c): (Point3<T>, Bound<T>),
    m: Vec3<T>,
    rd: Reading<T>,
) -> bool {
    if !(a.circle && c.circle) {
        return false;
    }
    let arm = reach(p, qa - p).min(reach(p, qc - p));
    let across = m.cross((qa - p).normalize()).normalize();
    [m, across].into_iter().all(|n| {
        metric::sign_as(
            LINK_SECOND_ORDER,
            Distance::departure(Departure::Parted(c.bend - a.bend), n, arm),
            rd.band,
        ) == Some(Sign::Zero)
    })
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
    link: &Link<T>,
    r: Point3<T>,
    rd: Reading<T>,
) -> Result<(), TouchUnread> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let p = link.cone.p;
    let unit = (r - p).normalize();
    let mut arm = reach(p, r - p);
    let mut sheets: Vec<Sheet<T>> = Vec::new();
    for (j, t) in link.cone.sectors.iter().enumerate() {
        match link.cone.side(t, r, rd) {
            Some(Sign::Zero) => {}
            Some(_) => continue,
            None => return Err(TouchUnread::InBand),
        }
        let tangent = link.faces[j].tangent;
        match t.place(p, r, rd) {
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
                    let (on, ahead) = (wedge_side(p, t.outward, q, r, rd), ahead(p, q, r, rd));
                    if on != Some(Sign::Zero) || ahead != Some(Sign::Positive) {
                        in_band |= on.is_none() || (on == Some(Sign::Zero) && ahead.is_none());
                        continue;
                    }
                    let at = (q - p).normalize();
                    let into = if i == 0 {
                        t.outward.cross(at)
                    } else {
                        at.cross(t.outward)
                    };
                    arm = arm.min(reach(p, q - p));
                    sheets.push(Sheet {
                        anchor: b.bend,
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
            match apart(p, a, b, arm, rd) {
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
    p: Point3<T>,
    a: &Sheet<T>,
    b: &Sheet<T>,
    arm: Lever<T>,
    rd: Reading<T>,
) -> Option<bool> {
    let l = arm.length();
    let toward = |v, n| toward(p, l, v, n, rd);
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
    or3(misses(p, a, b, arm, rd), misses(p, b, a, arm, rd))
}

/// Whether the sheet `b` decidedly does not meet the sheet `a`, read
/// against `a`'s line in the cut ([`parts`]); `None` where a reading in
/// band leaves it open.
fn misses<T: Decide>(
    p: Point3<T>,
    a: &Sheet<T>,
    b: &Sheet<T>,
    arm: Lever<T>,
    rd: Reading<T>,
) -> Option<bool> {
    let l = arm.length();
    let toward = |v, n| toward(p, l, v, n, rd);
    // `b`'s anchor against a line through `a`'s, of normal `n`, with
    // `also` charged beside the anchors' first-order parting, as
    // [`beside`] reads a vertex: anchors parting at first order are no
    // point of the picture.
    let off = |n: Vec3<T>, also: Option<Distance<T>>| -> Result<Sign, TouchUnread> {
        let residue = Distance::of(p + b.at * l, p + a.at * l, n);
        match metric::sign_as(LINK_PLANE, residue, rd.band) {
            Some(Sign::Zero) => {}
            Some(Sign::Positive | Sign::Negative) => {
                return Err(TouchUnread::Curved(CurvedUnread::Unreadable));
            }
            None => return Err(TouchUnread::InBand),
        }
        let rd = also.map_or(rd, |d| rd.charged(d)).charged(residue);
        metric::settle_as(
            LINK_SECOND_ORDER,
            Distance::departure(Departure::Parted(b.anchor - a.anchor), n, arm),
            rd,
        )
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
    let tilt = Distance::of(p + wb * l, p, a.normal);
    let side = off(a.normal, None);
    let clear = off(a.normal, Some(tilt));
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

/// What a lens or a lune holds between its two sheets ([`lenses`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Lens {
    /// Void: each sheet stands on the other's outward side.
    Void,
    /// A sliver of material: each stands behind the other.
    Sliver,
}

/// **The link's lenses and lunes, one order down**: pairs of sectors on
/// one wedge `W`, `W` the whole of one of them, `j`, and the first or
/// last wedge of the other, `i`, taken the other way round (or anywhere
/// on `i` where it is a planar face's whole plane, [`along_a_line`]),
/// each end of `W` closing ([`Close`]), and not both planes (two planes
/// on each other are a slit, [`super::rest::one_material`]'s to refuse).
/// Both ends pinches is a **lens**; a cap or a mouth at either end, a
/// **lune**.
/// Each pair's kind is read by [`kind`]. A candidate pair that does not
/// read refuses as [`kind`] says; a sector in two pairs is
/// [`crate::CurvedUnread::Unreadable`]; a pair whose ends do not close is
/// none, and its sheets stay on each other. The argument:
/// `crates/topo/README.md`, beside the first-order one.
pub(super) fn lenses<T: Decide>(
    link: &Link<T>,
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
/// pair `[i, j]`, `j`'s one wedge `wedge` and `j` itself as `own`, what
/// lies between their sheets, the horns that cap it
/// (`(horn, a point of its ray)`), and, where `i` runs on past the wedge
/// (a mouth), `i` less it, bounded at the mouth by `j`'s edge there.
pub(super) struct OneWedge<T: Decide> {
    pub(super) pair: [usize; 2],
    pub(super) wedge: Segment<T>,
    pub(super) own: usize,
    pub(super) kind: Lens,
    pub(super) caps: Vec<(usize, Point3<T>)>,
    pub(super) rest: Option<FaceSector<T>>,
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
    /// `i` runs on past the end, which is a ray of its fan.
    Mouth,
    /// `j` is bounded there by a line edge lying in the planar face `i`'s
    /// plane, `i` running on past it ([`along_a_line`]): both faces hold
    /// the line, as at a pinch of two lines.
    Lying,
}

/// **The pair `(i, j)` on one wedge** ([`lenses`]): `None` where it is no
/// candidate — `j` not one wedge, `W`, `i` not holding `W` on its plane
/// the other way round as its first or last wedge, both planes, or an
/// end that does not close ([`Close`]); `Some(Err)` where it is one and
/// does not read ([`kind`]).
fn pair<T: Decide>(
    link: &Link<T>,
    [i, j]: [usize; 2],
    rd: Reading<T>,
) -> Option<Result<OneWedge<T>, TouchUnread>> {
    let p = link.cone.p;
    let (s, t) = (&link.cone.sectors[i], &link.cone.sectors[j]);
    let (Some(ti), Some(tj)) = (link.faces[i].tangent, link.faces[j].tangent) else {
        return None;
    };
    let (Some([j0, j1]), &[(c, d)]) = (tj.bounds, t.wedges.as_slice()) else {
        return None;
    };
    if super::rest::planar(link, i) && super::rest::planar(link, j) {
        return None;
    }
    let Some([i0, i1]) = ti.bounds else {
        return along_a_line(link, [i, j], ti, (c, d), [j0, j1], rd);
    };
    // `j`'s two rays on two of `i`'s, on `i`'s plane, the other way round:
    // the two sectors lie on one plane, turned over, so their outward
    // normals are opposed.
    let along = |(a, b): Segment<T>| {
        super::on_ray(p, s.outward, a, d, rd) && super::on_ray(p, s.outward, b, c, rd)
    };
    let (&first, &last) = (s.wedges.first()?, s.wedges.last()?);
    let at_first = along(first);
    if !at_first && !along(last) {
        return None;
    }
    // `W` as `i` holds it, from its ray at `d` to its ray at `c`.
    let (x, y) = if at_first { first } else { last };
    let only = s.wedges.len() == 1;
    // A horn's two edges leave its vertex along one ray (`corner_fan`'s
    // cusp), so its edge out is read on the ray and stands for both.
    let close = |ei: Option<Bound<T>>, ej: Bound<T>, ray: Point3<T>| match ei {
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
                    && super::on_ray(p, s.outward, ray, h.apex + e0, rd)
            })
            .map(Close::Cap),
    };
    let at_d = close(at_first.then_some(i0), j1, x)?;
    let at_y = close((!at_first || only).then_some(i1), j0, y)?;
    let ends = [(y, at_y), (x, at_d)];
    let rest = ends
        .iter()
        .any(|(_, e)| matches!(e, Close::Mouth))
        .then(|| {
            let n = s.wedges.len();
            let (wedges, bounds) = if at_first {
                (s.wedges[1..].to_vec(), [j0, i1])
            } else {
                (s.wedges[..n - 1].to_vec(), [i0, j1])
            };
            less_wedge(link, i, ti, wedges, bounds)
        });
    Some(one_wedge(link, [i, j], (c, d), ends, rest, rd))
}

/// **Sector `i` less a pair's wedge**, as the remainder holds it
/// ([`OneWedge::rest`]): `i`'s plane and face, the `wedges` left of its
/// fan, bounded by `bounds`.
fn less_wedge<T: Decide>(
    link: &Link<T>,
    i: usize,
    ti: Tangent<T>,
    wedges: Vec<Segment<T>>,
    bounds: [Bound<T>; 2],
) -> FaceSector<T> {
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
/// that cap it, and `rest`, `i` less the wedge where `i` runs on.
fn one_wedge<T: Decide>(
    link: &Link<T>,
    [i, j]: [usize; 2],
    wedge: Segment<T>,
    ends: [(Point3<T>, Close); 2],
    rest: Option<FaceSector<T>>,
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
        own: j,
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
/// `crates/topo/README.md`, beside the lune's.
fn along_a_line<T: Decide>(
    link: &Link<T>,
    [i, j]: [usize; 2],
    ti: Tangent<T>,
    (c, d): Segment<T>,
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
        && wedge_side(p, s.outward, d, c, rd) == Some(Sign::Positive))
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
        match link.cone.side(other, line, rd) {
            Some(Sign::Positive | Sign::Negative) => continue,
            Some(Sign::Zero) => {}
            None => return Some(Err(TouchUnread::InBand)),
        }
        match other.place(p, line, rd) {
            Ok(Place::Outside | Place::Bound) => {}
            Ok(Place::Inside) => return Some(Err(unread)),
            Err(_) => return Some(Err(TouchUnread::InBand)),
        }
    }
    // `i` less the wedge: from `c` counterclockwise about its normal to `d`.
    let turn = super::corner_fan(
        s.apex,
        s.outward,
        (c - s.apex, d - s.apex),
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
    Some(one_wedge(link, [i, j], (c, d), ends, Some(rest), rd))
}

/// Whether sector `k`'s face is developable: a plane, a cylinder or a
/// cone, whose tangent plane is one along each line it holds.
fn developable<T: Decide>(link: &Link<T>, k: usize) -> bool {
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
/// line in the other's plane reads its `b` Zero; a cap or a mouth reads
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
/// The argument: `crates/topo/README.md`, beside the first-order one.
fn kind<T: Decide>(
    link: &Link<T>,
    [i, j]: [usize; 2],
    ends: [(Point3<T>, Close); 2],
    rd: Reading<T>,
) -> Result<Lens, TouchUnread> {
    let unread = TouchUnread::Curved(CurvedUnread::Unreadable);
    let p = link.cone.p;
    let (s, t) = (&link.cone.sectors[i], &link.cone.sectors[j]);
    let m = s.outward;
    let arm = ends
        .map(|(q, _)| q)
        .into_iter()
        .chain(t.wedges.iter().flat_map(|&(c, d)| [c, d]))
        .map(|q| reach(p, q - p))
        .fold(reach(p, ends[0].0 - p), Lever::min);
    let l = arm.length();
    let bend = |k: usize| {
        let face = &link.faces[k];
        crate::bound_side::FaceBend::at(&face.surface, face.sense, link.cone.sectors[k].apex)
    };
    let (first, second) = (bend(i), bend(j));
    // The second sheet past the first along `m`, per arc length squared,
    // along `u` (a quadratic form: `u` need not be a unit).
    let rise = |u: Vec3<T>| -> Result<T, TouchUnread> {
        Ok(second.section(u, m).ok_or(unread)? - first.section(u, m).ok_or(unread)?)
    };
    let gap = |r: T| Distance::departure(Departure::Parted(m * r), m, arm);
    // The two planes' parting along the unit `u`: its distance off each,
    // whichever sector's rays it was read from.
    let parting = |u: Vec3<T>| {
        rd.charged(Distance::of(p + u * l, p, s.outward))
            .charged(Distance::of(p + u * l, p, t.outward))
    };
    let [u0, u1] = ends.map(|(q, _)| (q - p).normalize());
    let mut sigma: Option<Sign> = None;
    let (mut pinched, mut straight) = (false, true);
    for (u, close) in [(u0, ends[0].1), (u1, ends[1].1)] {
        let b = gap(rise(u)?);
        match close {
            Close::Pinch { .. } | Close::Lying => {
                pinched = true;
                straight &= matches!(close, Close::Lying | Close::Pinch { straight: true });
                match metric::sign_as(LINK_SECOND_ORDER, b, rd.band) {
                    Some(Sign::Zero) => {}
                    Some(Sign::Positive | Sign::Negative) => return Err(unread),
                    None => return Err(TouchUnread::InBand),
                }
            }
            Close::Cap(_) | Close::Mouth => {
                match metric::settle_as(LINK_SECOND_ORDER, b, parting(u)) {
                    Ok(g @ (Sign::Positive | Sign::Negative)) if sigma.is_none_or(|x| x == g) => {
                        sigma = Some(g);
                    }
                    Ok(_) => return Err(unread),
                    Err(_) => return Err(TouchUnread::InBand),
                }
            }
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
    let sigma = match (
        metric::settle_as(LINK_SECOND_ORDER, gap(polar), parting(mid)),
        sigma,
    ) {
        (Ok(Sign::Zero), Some(g)) if flat => g,
        (Ok(g @ (Sign::Positive | Sign::Negative)), None) => g,
        (Ok(g), Some(e)) if g == e => g,
        (Ok(_), _) => return Err(unread),
        (Err(_), _) => return Err(TouchUnread::InBand),
    };
    for (_, close) in ends {
        if let Close::Cap(h) = close {
            match toward(p, l, mid, link.horns[h].outward, rd) {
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
