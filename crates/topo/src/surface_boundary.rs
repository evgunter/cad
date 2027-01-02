//! **The edges a face lies on both sides of, and the two views of its
//! boundary that read them.**
//!
//! An edge whose two half-edges both lie in loops of one face
//! ([`Body::both_sides_face`]) separates nothing of that face from
//! anything else: a seam a face closed round its chart walks one way and
//! back, a wrap edge, a strut, a spur. The predicate reads half-edge
//! identity alone, and two views of a face's boundary are read off it, with no
//! tolerance and no geometry:
//!
//! - **The surface boundary** ([`surface_cycles`]) drops every such edge:
//!   what remains is the cycles of edges that have another face on their
//!   far side, the face's boundary on its surface. Region and point
//!   placement read it: `region::boundary` reads its cycles, and
//!   tier 3's region arm (`crate::one_region`) reads each cycle against
//!   the others, a torus's by their windings
//!   ([`surface_cycle_windings`]). A face every edge of which it lies on
//!   both sides of (the one-face ball) has an empty surface boundary, and
//!   covers its surface.
//! - **The chart image** ([`chart_image`]) drops only the spurs: a
//!   half-edge followed in its loop by its own mate walks its edge out
//!   and straight back, which bounds no area. On a spline chart that is asked
//!   of the edge's two images as the loop's lift places them
//!   ([`crate::joint`]): where they lie a period apart, as a seam's do on
//!   either side of a net's collapsed side that the loop turns about, the
//!   net's rectangle lies between them and they are a seam. The analytic
//!   readers take such an edge as a spur with a tip (below). The reduction and
//!   the rule
//!   that a loop left empty bounds nothing are `geom_brep::chart_image`'s.
//!   Seams stay: a Green form written in a lifted chart coordinate (the
//!   torus's tube angle) reads a seam's two traversals a period apart, and
//!   that term is the face's area. Every integrator and chart reader
//!   takes this view (`props::chart_image_edges`), and so does the split's
//!   reading of a section loop's tree (`splitting::join::Tree`: what the
//!   chart image drops). A chart image that is
//!   empty on a closed surface is the whole surface, signed by the face's
//!   sense (`geom_brep::props::whole_surface`).
//!
//! **The tips** ([`tips`]) are what both views of an analytic face drop that
//! the face still holds: the end of a half-edge its loop follows by its own mate, a
//! vertex with no other edge, which on a body past tier 2 is a wrap
//! edge's tip and so the face's chart singularity. The chart image hands
//! its loop's tips back ([`ChartImage`]). The readers of a sphere face's
//! side keep them as the datum of that side: tier 3's check 6
//! (`geom_brep::props::boundary_material_sign_holding`), the closed-form
//! lane's cross-check of the bit (`geom_brep::props::curved_face_holding`)
//! and the mass-property doors' seam refusals (`props::face_tips`). One reader of a sphere face
//! does not: the seam region's, whose members have no use for it
//! (`geom_brep::props::sphere_region_material_sign`).

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::joint::Deck;
use geom_core::Real;

impl<T: Real> Body<T> {
    /// **The face `edge` lies on both sides of**: `Some(Some(face))`
    /// where both its half-edges are in loops of `face`, `Some(None)`
    /// where they bound two faces, and `None` where a key on the walk
    /// from the edge to either face does not resolve.
    #[must_use]
    pub fn both_sides_face(&self, edge: EdgeKey) -> Option<Option<FaceKey>> {
        let e = self.get_edge(edge)?;
        let face = self.face_of_half_edge(e.he_plus)?;
        Some((self.face_of_half_edge(e.he_minus)? == face).then_some(face))
    }
}

/// **A loop's chart image** (module docs): `cycle`, one loop's
/// half-edges in loop order, reduced by
/// [`geom_brep::chart_image::without_reversals`] with a half-edge followed
/// by its own mate read as its edge walked straight back, but on a spline
/// chart where the loop's lift places the two apart, and the tips that
/// reduction drops ([`tips`]). Its half-edges are empty where the whole loop is
/// spurs. A spline loop with a joint that stores no element has no lift to ask,
/// and its edges walked out and back are all spurs: a seam goes with them, so
/// what reads the image finds too little boundary there, and refuses.
/// `None` where a member's mate or successor does not resolve.
#[must_use]
pub fn chart_image<T: Real>(body: &Body<T>, cycle: &[HalfEdgeKey]) -> Option<ChartImage> {
    let placed = spline_decks(body, cycle);
    let members = cycle
        .iter()
        .enumerate()
        .map(|(i, &he)| Some((i, he, body.mate(he)?)))
        .collect::<Option<Vec<_>>>()?;
    let image =
        geom_brep::chart_image::without_reversals(&members, |&(i, _, mate), &(j, next, _)| {
            mate == next
                && placed.as_ref().is_none_or(|(decks, lap)| {
                    // A pair that closes across the cycle's start is met on
                    // the loop's next lap.
                    let back = if j < i {
                        lap.compose(decks[j])
                    } else {
                        decks[j]
                    };
                    decks[i] == back
                })
        });
    let half_edges: Vec<HalfEdgeKey> = image.into_iter().map(|(_, he, _)| he).collect();
    let dropped = spurs(body, cycle)?
        .into_iter()
        .filter(|&i| !half_edges.contains(&cycle[i]));
    let tips = dropped
        .map(|i| tip_after(body, cycle[i]))
        .collect::<Option<_>>()?;
    Some(ChartImage { half_edges, tips })
}

/// **Where the lift of `cycle`, a loop of a spline chart's face, places each
/// of its members**: the elements composed from its first member on, and the
/// deck a whole lap winds by. `None` on any other chart, and where a member
/// stores no element, which leaves [`chart_image`] the mates alone.
fn spline_decks<T: Real>(body: &Body<T>, cycle: &[HalfEdgeKey]) -> Option<(Vec<Deck>, Deck)> {
    let face = body.face_of_half_edge(*cycle.first()?)?;
    body.face(face)?.surface().ok()?.spline_chart()?;
    let mut at = Deck::IDENTITY;
    let mut decks = Vec::with_capacity(cycle.len());
    for &he in &cycle[1..] {
        decks.push(at);
        at = body.joint(he)?.follow(at);
    }
    decks.push(at);
    Some((decks, body.joint(cycle[0])?.follow(at)))
}

/// **A loop's chart image and the tips it drops** ([`chart_image`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChartImage {
    /// The loop's half-edges with its spurs taken out, in loop order.
    pub half_edges: Vec<HalfEdgeKey>,
    /// The tips of the spurs taken out ([`tips`]).
    pub tips: Vec<VertexKey>,
}

/// **The tips among `hes`**: the end vertex of each half-edge whose
/// successor is its own mate. Nothing else meets that vertex, since its
/// rotation (`next(mate(·))`) closes on the one edge, so it is the
/// valence-1 end of a spur, stored structure read with no geometry, in
/// the order of `hes`. `None` where a key does not resolve.
///
/// On a tier-1 body this is one fact read three ways: the vertex here,
/// the valence-1 vertex `validate::wrap_tips` counts, and the orbit of
/// one `Body::strut_tip` walks. A wrap tip is such an end of a wrap edge;
/// tier 2 refuses any other at rest (`ScaffoldingStrutVertex`), so past
/// tier 2 every tip here is a wrap tip.
#[must_use]
pub fn tips<T: Real>(body: &Body<T>, hes: &[HalfEdgeKey]) -> Option<Vec<VertexKey>> {
    spurs(body, hes)?
        .into_iter()
        .map(|i| tip_after(body, hes[i]))
        .collect()
}

/// The vertex `he` ends at.
fn tip_after<T: Real>(body: &Body<T>, he: HalfEdgeKey) -> Option<VertexKey> {
    Some(body.get_half_edge(body.mate(he)?)?.start)
}

/// **Where among `hes` each tip is reached** ([`tips`], in the same
/// order): the index in `hes` of each half-edge whose successor is its
/// own mate, the one detection both read. `None` where a key does not
/// resolve.
#[must_use]
pub fn spurs<T: Real>(body: &Body<T>, hes: &[HalfEdgeKey]) -> Option<Vec<usize>> {
    let mut spurs = Vec::new();
    for (i, &h) in hes.iter().enumerate() {
        if body.get_half_edge(h)?.next == body.mate(h)? {
            spurs.push(i);
        }
    }
    Some(spurs)
}

/// **A face's surface boundary** (module docs): from each half-edge of
/// its loops whose edge it does not lie on both sides of, the walk to the
/// next such half-edge out of its end vertex, crossing every edge it does
/// lie on both sides of to that edge's mate ([`boundary_cycles`]). Each
/// cycle is in walk order, the cycles in the order their first
/// half-edges are stored, the outer loop first. Empty where the face lies
/// on both sides of every edge it has.
///
/// # Errors
///
/// Naming what failed, where `face` or a key on the walk past its loops
/// does not resolve or a vertex's rotation does not close: tier 1
/// refuses such a body.
///
/// # Panics
///
/// Where a record on the walk of `face`'s loops does not resolve, or a
/// loop's walk does not close (D2 row 4): every public door keeps the
/// body tier-1-valid.
pub fn surface_cycles<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<Vec<HalfEdgeKey>>, &'static str> {
    Ok(surface_cycle_windings(body, face)?
        .into_iter()
        .map(|(cycle, _)| cycle)
        .collect())
}

/// **A surface cycle and its winding** ([`surface_cycle_windings`]): its
/// half-edges in walk order, and the composed joint elements of every
/// half-edge its walk enters, `None` where one stores no element.
pub type WoundCycle = (Vec<HalfEdgeKey>, Option<crate::joint::Winding>);

/// **[`surface_cycles`] with each cycle's winding in the face's chart**
/// ([`crate::joint::Winding`]), read off the same walk: the joint
/// elements of every half-edge the walk enters, the cycle's members and
/// the edges the face lies on both sides of that it turns through. A
/// half-edge's element carries its image onto the end of its loop
/// predecessor's, and an edge's two halves share one image, so the
/// elements entered between two members compose to the element that
/// would join them were they consecutive: a kill's sum (`crate::joint`'s
/// module docs). Every stored element is read and none is decided. A
/// cycle's winding is `None` where a half-edge it enters stores no
/// element.
///
/// # Errors
///
/// As [`surface_cycles`].
pub fn surface_cycle_windings<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<WoundCycle>, &'static str> {
    let wound = |walk: SurfaceWalk| {
        let elements = walk.entered.iter().map(|&h| body.joint(h)).collect();
        let elements: Option<Vec<_>> = elements;
        (walk.members, elements.map(crate::joint::Winding::of))
    };
    Ok(surface_walks(body, face)?.into_iter().map(wound).collect())
}

/// **The walk of one surface cycle**: every half-edge it enters, in walk
/// order from the cycle's first member, the members and the edges the face
/// lies on both sides of that it turns through.
pub(crate) struct SurfaceWalk {
    entered: Vec<HalfEdgeKey>,
    members: Vec<HalfEdgeKey>,
}

impl SurfaceWalk {
    /// Every half-edge that the walk enters, in walk order.
    pub(crate) fn entered(&self) -> &[HalfEdgeKey] {
        &self.entered
    }

    /// The cycle's half-edges, in walk order.
    pub(crate) fn members(&self) -> &[HalfEdgeKey] {
        &self.members
    }
}

/// [`surface_cycles`], each with what its walk enters.
///
/// # Errors
///
/// As [`surface_cycles`].
pub(crate) fn surface_walks<T: Real>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<Vec<SurfaceWalk>, &'static str> {
    let unresolved = "a surface boundary walked a key that does not resolve";
    let f = body.face(face).ok_or(unresolved)?;
    let members: Vec<HalfEdgeKey> = f
        .boundary()
        .filter_map(|member| member.half_edge())
        .collect();
    // `h` is a member of the walk or a half-edge the walk turned to, so
    // every hop from it is a link.
    let both_sides = |h: HalfEdgeKey| -> Result<bool, &'static str> {
        let edge = crate::live::proven(&body.half_edges, h, EntityId::HalfEdge).edge;
        let e = crate::live::linked(
            &body.edges,
            edge,
            EntityId::Edge,
            EntityId::HalfEdge(h),
            "edge",
        );
        Ok(body.face_of_linked(e.he_plus) == body.face_of_linked(e.he_minus))
    };
    let mut open = Vec::with_capacity(members.len());
    for &h in &members {
        if !both_sides(h)? {
            open.push(h);
        }
    }
    let mut entered: Vec<Vec<HalfEdgeKey>> = Vec::new();
    let cycles = boundary_cycles(body, open, members.len(), both_sides, |k, h| {
        if entered.len() <= k {
            entered.push(Vec::new());
        }
        entered[k].push(h);
    })?;
    // The last half-edge that a walk enters is the one it started from.
    let walk = |(members, mut entered): (Vec<HalfEdgeKey>, Vec<HalfEdgeKey>)| {
        entered.rotate_right(1);
        SurfaceWalk { entered, members }
    };
    Ok(cycles.into_iter().zip(entered).map(walk).collect())
}

/// **The boundary cycles of a set of half-edges**: from each of `open`,
/// the boundary half-edges in their stored order, the next boundary
/// half-edge out of its end vertex ([`successor`]), at most `bound`
/// turns. `entered` sees, with its cycle's index, every half-edge each
/// turn enters, in walk order. The one walk of the surface boundary
/// ([`surface_cycle_windings`]) and of a seam region's boundary
/// (`props::seam_region`).
///
/// # Errors
///
/// Naming what failed: a key that does not resolve, an `inside` that
/// refuses, a rotation past `bound`, or a boundary half-edge reached
/// twice or never left (no one successor).
pub(crate) fn boundary_cycles<T: Real>(
    body: &Body<T>,
    mut open: Vec<HalfEdgeKey>,
    bound: usize,
    inside: impl Fn(HalfEdgeKey) -> Result<bool, &'static str>,
    mut entered: impl FnMut(usize, HalfEdgeKey),
) -> Result<Vec<Vec<HalfEdgeKey>>, &'static str> {
    let mut cycles = Vec::new();
    while let Some(&first) = open.first() {
        let k = cycles.len();
        let mut cycle = Vec::new();
        let mut h = first;
        loop {
            cycle.push(h);
            open.retain(|&x| x != h);
            let n = successor(body, h, bound, &inside, |e| entered(k, e))?;
            if n == first {
                break;
            }
            if !open.contains(&n) {
                return Err("a boundary walk's half-edge has no one successor");
            }
            h = n;
        }
        cycles.push(cycle);
    }
    Ok(cycles)
}

/// **The boundary half-edge after `h`**: out of its end vertex, turning
/// there through every half-edge `inside` reads as interior to the set
/// (`next(mate(·))`, the vertex's rotation), at most `bound` turns.
/// `entered` sees each half-edge the turn enters, the interior ones and
/// then the successor, in order.
///
/// # Errors
///
/// As [`boundary_cycles`]'s.
fn successor<T: Real>(
    body: &Body<T>,
    h: HalfEdgeKey,
    bound: usize,
    inside: &impl Fn(HalfEdgeKey) -> Result<bool, &'static str>,
    mut entered: impl FnMut(HalfEdgeKey),
) -> Result<HalfEdgeKey, &'static str> {
    let unresolved = "a boundary walk reached a key that does not resolve";
    let next = |h: HalfEdgeKey| body.get_half_edge(h).map(|h| h.next).ok_or(unresolved);
    let mut n = next(h)?;
    let mut turns = 0;
    while inside(n)? {
        entered(n);
        n = next(body.mate(n).ok_or(unresolved)?)?;
        turns += 1;
        if turns > bound {
            return Err("a boundary walk's vertex has no finite rotation");
        }
    }
    entered(n);
    Ok(n)
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use crate::construction::MevSite;
    use geom_core::{Point3, Tol};

    /// A lone strut on a seed face: its loop walks it out and back, so
    /// the face lies on both sides of it, each half turns back, both
    /// views are empty, and its two ends are the chart image's tips.
    #[test]
    fn a_lone_strut_is_both_sides_and_a_spur() {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let strut = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 0.0),
                Tol::witness(),
            )
            .unwrap();
        assert_eq!(body.both_sides_face(strut.edge), Some(Some(seed.face)));
        let e = body.get_edge(strut.edge).unwrap();
        for he in [e.he_plus, e.he_minus] {
            assert_eq!(
                body.get_half_edge(he).unwrap().next,
                body.mate(he).unwrap(),
                "{he:?} turns back"
            );
        }
        let cycle = body.loop_cycle(e.he_plus).unwrap();
        let image = chart_image(&body, &cycle).unwrap();
        assert_eq!(image.half_edges, Vec::new(), "no chart image");
        let mut ends = image.tips;
        ends.sort();
        let mut want = vec![seed.vertex, strut.vertex];
        want.sort();
        assert_eq!(ends, want, "the chart image drops both ends");
        assert_eq!(
            surface_cycles(&body, seed.face),
            Ok(Vec::new()),
            "no surface boundary"
        );
    }

    /// A strut off a strut: the loop walks `a` out, `b` out, `b` back,
    /// `a` back, so the inner reversal is taken out first and the outer
    /// one then meets; a chain of spurs leaves nothing, and its tips are
    /// its two free ends, not the vertex between the struts.
    #[test]
    fn a_split_spur_comes_out_inner_reversal_first() {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let a = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 0.0),
                Tol::witness(),
            )
            .unwrap();
        let b = body
            .mev_line(
                MevSite::Fan {
                    he1: a.he_minus,
                    he2: a.he_minus,
                },
                Point3::new(2.0, 0.0, 0.0),
                Tol::witness(),
            )
            .unwrap();
        let cycle = body.loop_cycle(a.he_plus).unwrap();
        assert_eq!(cycle.len(), 4, "two struts, each walked both ways");
        let turning = cycle
            .iter()
            .filter(|&&h| body.get_half_edge(h).unwrap().next == body.mate(h).unwrap())
            .count();
        assert_eq!(turning, 2, "only the far strut and the seed turn back");
        let mut want = vec![seed.vertex, b.vertex];
        want.sort();
        // Every rotation of the cycle reads the same image and tips.
        for k in 0..cycle.len() {
            let mut rotated = cycle.clone();
            rotated.rotate_left(k);
            let image = chart_image(&body, &rotated).unwrap();
            assert_eq!(image.half_edges, Vec::new(), "from {k}: no image");
            let mut ends = image.tips;
            ends.sort();
            assert_eq!(ends, want, "from {k}: the free ends");
        }
    }
}
