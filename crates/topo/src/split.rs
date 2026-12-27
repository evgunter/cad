//! `split_edge` — the named lmev edge-split idiom (M3 PR 1): split an
//! edge at a definitely-interior carrier parameter, producing two edges
//! sharing a new vertex, each carrying a **certified sub-interval**
//! description of the parent's geometry.
//!
//! Ch. 14's reduction step inserts every proper plane crossing with the
//! book's `lmev(e->he1, e->he2->nxt, p)` — an idiom whose argument pair
//! isolates exactly one half-edge and whose correctness the notes flag
//! as a transcription hazard. This module makes it a first-class
//! operator instead: the surgery is re-derived under our interior-left
//! convention (below), the split point arrives as a **carrier
//! parameter** (the reduction computes it as `t = t₁·d₁/(d₁ − d₂)`-style
//! interpolation), and the geometry is handled honestly — the parent's
//! carrier is unchanged, the interval splits at `t`, each child's
//! description is the parent's restricted to its sub-interval
//! ([`geom_brep::EdgeCurve::split_specs`]), and **both children pass
//! the full certification gate before any mutation** (D4 ¶2; the
//! restriction arithmetic is verified, never trusted). A tangent
//! child stores what the must-carry rule over the child demands, which
//! over a short child can be an image in an adjacent chart rather than
//! the parent's tangency; every other child keeps the parent's
//! description kind and surface keys, and the adjacent faces are
//! untouched by the surgery.
//!
//! Serves ch. 14 `splitgenerate` edge splitting and ch. 15's edge×face
//! reduction sweep (M3 PRs 2 and 4).

use geom_brep::EdgeCurveSpec;
use geom_brep::recourse::{Refused, RefusedArm, RefusedSide, SizedDecision, SizedPass};
use geom_core::{Band, Decide, Point3, Tol};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
#[cfg(debug_assertions)]
use crate::euler::ArenaDelta;
use crate::euler::{EdgeSubject, EulerOpError};
use crate::geometry::{CurveKey, PointKey};
use crate::live::{Arg, link, lookup};
use crate::provenance::Provenance;
use crate::wedge_reach::FacePoints;

/// The lever a split of a smooth edge (a tangency or a pair) has where the must-carry rule
/// over a piece is in band: the piece's length decides its sagitta.
pub(crate) const SMOOTH_PIECE_LEVER: &str =
    geom_core::move_lever!("so the crossing cuts a longer or a shorter piece off the smooth edge");

/// [`Body::split_edge`](crate::construction::Construct::split_edge)'s interiority decision: it passes only on a
/// crossing definitely inside its edge.
pub(crate) const SPLIT_PARAM_INTERIOR: SizedDecision = SizedDecision {
    lever: geom_brep::edge_crossing::CROSSING_LEVER,
    size: geom_brep::edge_crossing::CROSSING_SIZE,
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// The one ending of [`SPLIT_PARAM_INTERIOR`]'s refused `arm`, at the
/// operation that asked. Both of `split_edge`'s interiority refusals end
/// here, and neither offers a declaration: no door that splits an edge
/// takes one naming where on the edge a crossing lands.
pub(crate) fn split_param_ending(
    arm: RefusedArm<'_>,
    at: impl Into<geom_brep::recourse::ReadAt>,
) -> String {
    SPLIT_PARAM_INTERIOR.recourse(arm, at)
}

/// Every key minted (the point, unless the split landed on a held
/// vertex's key, [`Body::split_edge_onto`]) and the one possibly killed
/// by one [`Body::split_edge`](crate::construction::Construct::split_edge) call.
///
/// Direction conventions: the parent edge survives as the **first
/// child** (`start(he_plus)` → the new vertex, carrier interval
/// `[t₀, t]` — its `he_plus`/`he_minus` keys are unchanged); the new
/// edge is the **second child** (new vertex → the parent's old end,
/// interval `[t, t₁]`), its `he_plus` starting at the new vertex — so
/// both children run **forward on the parent's carrier** and the
/// he_plus forward contract holds with no curve reversal anywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitEdgeCreated {
    /// The new interior vertex (`emanating` = `he_plus`, the second
    /// child's plus half).
    pub vertex: VertexKey,
    /// The new vertex's point: minted at the carrier's point at the
    /// split parameter, or at the bits the caller gave, or the key of
    /// the vertex the split landed on.
    pub point: PointKey,
    /// The new (second-child) edge, new vertex → old end.
    pub new_edge: EdgeKey,
    /// The second child's plus half: new vertex → old end, spliced
    /// after the parent's plus half in its loop.
    pub he_plus: HalfEdgeKey,
    /// The second child's minus half: old end → new vertex, spliced
    /// before the parent's minus half in its loop.
    pub he_minus: HalfEdgeKey,
    /// The parent's replacement curve (certified `[t₀, t]` child).
    pub first_curve: CurveKey,
    /// The new edge's curve (certified `[t, t₁]` child).
    pub second_curve: CurveKey,
    /// The parent's original curve (dead key) iff killing it orphaned
    /// it (it always does in operator-built bodies; the scan keeps the
    /// op sound standalone).
    pub killed_curve: Option<CurveKey>,
}

/// Where a split's new vertex sits.
enum Landing<T: geom_core::Real> {
    /// A key of its own at the carrier's point at the split parameter.
    Carrier,
    /// A key of its own holding these bits.
    Bits(Point3<T>),
    /// The point key of this vertex.
    Held(VertexKey),
}

impl<T: Decide> Body<T> {
    /// The door [`Construct::split_edge`](crate::construction::Construct::split_edge) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — restricts each parent half-edge's row to the two children's
    // sub-intervals and re-certifies both before it mutates (`split_cache`), so no row it could
    // have staled survives; a `Fitted`/`General` row is the one lane it leaves as found
    // tier1: survives — sugar over an asserting operator: calls `split_edge_landing` with the
    // carrier's own point — same body, same assertion
    pub(crate) fn split_edge(
        &mut self,
        edge: EdgeKey,
        t: T,
        tol: Tol,
    ) -> Result<SplitEdgeCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.split_edge_landing(edge, t, Landing::Carrier, tol)
    }

    /// [`Self::split_edge`](crate::construction::Construct::split_edge), with the new vertex holding `at`'s own
    /// bits rather than `carrier(t)`'s, on a point key of its own: `at`
    /// is a point the op read and this body holds on no key (the other
    /// operand's vertex, or a crossing it computed). Both children
    /// certify against `at`, so a point off the carrier past the band
    /// refuses as any endpoint would.
    pub(crate) fn split_edge_at(
        &mut self,
        edge: EdgeKey,
        t: T,
        at: Point3<T>,
        tol: Tol,
    ) -> Result<SplitEdgeCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.split_edge_landing(edge, t, Landing::Bits(at), tol)
    }

    /// [`Self::split_edge`](crate::construction::Construct::split_edge), with the new vertex on `onto`'s point
    /// key: the split lands on a point this body already holds, so the
    /// two vertices are one point by structure (`crates/topo/README.md`
    /// tier 3′, vertices an op knows to be one point share one point
    /// key), and no key is minted. Both children certify against
    /// `onto`'s point, so a point off the carrier past the band refuses
    /// as any endpoint would. `onto` resolves right after `edge`, before
    /// any reading of the parameter, so a stale `onto` refuses
    /// [`BadArgument::Stale`](crate::BadArgument::Stale) first.
    pub(crate) fn split_edge_onto(
        &mut self,
        edge: EdgeKey,
        t: T,
        onto: VertexKey,
        tol: Tol,
    ) -> Result<SplitEdgeCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.split_edge_landing(edge, t, Landing::Held(onto), tol)
    }

    /// What a child of a split edge describes. The restriction
    /// ([`geom_brep::EdgeCurve::split_specs`]) verbatim, except that a
    /// tangent child stores what the must-carry rule over the CHILD
    /// demands ([`geom_brep::must_carry_over_edge`]): the rule reads
    /// the child's own stations, levered at its faces' extent
    /// ([`fn@crate::wedge_reach`]) read from the child's middle, so a child
    /// can read under-determined, or in band, where its parent read
    /// jet-determinate.
    ///
    /// Under-determined stores the conventional description where the
    /// child rests ([`crate::rest_locus`]). A pair child, and a child
    /// image that is not a wrap, is asked again too
    /// ([`geom_brep::reask_pair`], [`geom_brep::reask_chart`]): its
    /// stations are not its parent's, and the verdict reads them.
    ///
    /// The pair's keys are links of the parent's certified description,
    /// so a key that does not resolve is a torn body, not a refusal.
    fn tangent_piece(
        points: &FacePoints<'_, T>,
        edge: EdgeKey,
        spec: EdgeCurveSpec<T>,
        band: Band,
    ) -> Result<EdgeCurveSpec<T>, EulerOpError>
    where
        T: geom_brep::ScalarLanes,
    {
        let body = points.body();
        let surface = |k| {
            body.get_surface(k).unwrap_or_else(|miss| {
                crate::live::described_link(EntityId::Edge(edge), "curve's description", k, miss)
            })
        };
        // The rule's escalation by the order that raised it: the bend, or
        // the first-order class.
        let escalated = |escalation: geom_brep::MustCarryEscalation| {
            let diag = escalation.diag();
            match escalation.rung() {
                geom_brep::MustCarryRung::Bend => {
                    EulerOpError::SplitSmoothBendEscalated { edge, diag }
                }
                geom_brep::MustCarryRung::Arm | geom_brep::MustCarryRung::Wedge => {
                    EulerOpError::SplitSmoothEscalated { edge, diag }
                }
                geom_brep::MustCarryRung::Span => EulerOpError::SplitSmoothUnspanned {
                    edge,
                    diag,
                    spent: escalation.ran_out(),
                },
                // The refusal the child's own certificate gives.
                geom_brep::MustCarryRung::Kind(kind) => EulerOpError::DescriptionUncertified {
                    edge: crate::EdgeSubject::Keyed(edge),
                    error: geom_brep::CertifyError::KindUnbuilt { kind },
                },
            }
        };
        let refused = |refusal| match refusal {
            geom_brep::PairRefusal::InBand(escalation) => escalated(escalation),
            geom_brep::PairRefusal::Mixed(stations) => EulerOpError::SplitSmoothRefuted {
                edge,
                mixed: Some(stations),
            },
        };
        let (pair, witness) = match spec.description {
            geom_brep::EdgeDescriptionSpec::TangentIntersection { pair, witness } => {
                (pair, witness)
            }
            geom_brep::EdgeDescriptionSpec::OnPair { pair, declared } => {
                let description = Self::reask_on(
                    points,
                    pair,
                    crate::edge_faces(body, edge),
                    &spec.carrier,
                    (spec.param_start, spec.param_end),
                    declared,
                    band,
                )
                .map_err(refused)?;
                return Ok(EdgeCurveSpec {
                    description,
                    ..spec
                });
            }
            // A piece of an image is asked the same over its own span;
            // it keeps the image where the rule still reads the join
            // under-determined.
            geom_brep::EdgeDescriptionSpec::Chart { wrap: false, .. } => {
                return Ok(
                    match Self::reask_chart_on(
                        points,
                        edge,
                        &spec.carrier,
                        (spec.param_start, spec.param_end),
                        band,
                    )
                    .map_err(refused)?
                    {
                        Some(description) => EdgeCurveSpec {
                            description,
                            ..spec
                        },
                        None => spec,
                    },
                );
            }
            geom_brep::EdgeDescriptionSpec::Intersection { .. }
            | geom_brep::EdgeDescriptionSpec::Chart { .. }
            | geom_brep::EdgeDescriptionSpec::Scaffold(_) => return Ok(spec),
        };
        let [ka, kb] = pair.keys();
        let rest = crate::rest_locus([ka, kb]);
        let description = geom_brep::must_carry_description(
            geom_brep::SmoothJoin {
                surfaces: [(ka, surface(ka)), (kb, surface(kb))],
                carrier: &spec.carrier,
                interval: (spec.param_start, spec.param_end),
                reach: points
                    .wedge_reach(
                        crate::edge_faces(body, edge),
                        &spec.carrier,
                        (spec.param_start, spec.param_end),
                        band,
                    )
                    .bounds(),
                witness,
            },
            band,
            escalated,
            |mixed| EulerOpError::SplitSmoothRefuted { edge, mixed },
        )?
        .spec(rest);
        Ok(EdgeCurveSpec {
            description,
            ..spec
        })
    }

    fn split_edge_landing(
        &mut self,
        edge: EdgeKey,
        t: T,
        landing: Landing<T>,
        tol: Tol,
    ) -> Result<SplitEdgeCreated, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        #[cfg(debug_assertions)]
        let before = self.arena_counts();

        // ---- Preconditions: no mutation until every check passes. ----
        let edge_data = lookup(&self.edges, edge, EntityId::Edge, Arg("edge"))?.clone();
        // The bits the new vertex holds where they are not the carrier's,
        // and the key it lands on where it is held.
        let (bits, held) = match landing {
            Landing::Carrier => (None, None),
            Landing::Bits(at) => (Some(at), None),
            Landing::Held(onto) => (
                Some(self.resolve_vertex_point(onto, Arg("onto"))?),
                Some(self.vertices[onto].point),
            ),
        };
        let (hp, hm) = (edge_data.he_plus, edge_data.he_minus);
        let (hp, hp_data) = self.resolve_half_edge_live(hp, link(EntityId::Edge(edge), "he_plus"));
        let (hm, hm_data) = self.resolve_half_edge_live(hm, link(EntityId::Edge(edge), "he_minus"));
        // The two splices write through `next(hp)` and `prev(hm)` as
        // well as the parent's own halves, whose proofs came out of the
        // resolves above; prove these two now so the mutation below
        // cannot fail midway (atomicity). `prev(hm)` changes
        // under splice 1 — see the splice for the case that moves it,
        // and for why the new value is proven too.
        let hp_next = self.require_live(hp_data.next, link(EntityId::HalfEdge(hp.key()), "next"));
        let hm_prev = self.require_live(hm_data.prev, link(EntityId::HalfEdge(hm.key()), "prev"));
        let curve = self.stored_curve(edge)?.clone();
        let (t0, t1) = curve.params();
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        // Interiority (trilean, Q1): the span's own reading of the
        // parameter (`geom_brep::curve_pair::Span::place_param_read`): the
        // split point within the band of an end's point, by their chord,
        // is that end; otherwise its side of each end, metered at the
        // carrier's greatest speed, decides. Only a point inside, past
        // the band of both ends, splits.
        let span = geom_brep::curve_pair::Span::new(curve.carrier(), (t0, t1));
        match span.place_param_read(t, band) {
            Ok((geom_brep::curve_pair::Place::Inside, _)) => {}
            Ok((_, read)) => {
                let verdict = read
                    .and_then(|decided| Refused::of(decided, band))
                    .unwrap_or_else(|| {
                        unreachable!("a place at or past an end rests on a chord read zero or a side read negative")
                    });
                return Err(EulerOpError::SplitParamNotInterior { edge, verdict });
            }
            Err(diag) => {
                return Err(EulerOpError::SplitParamEscalated { edge, diag });
            }
        }
        let (u, v) = (hp_data.start, hm_data.start);
        let p_u = self.linked_vertex_point(u, EntityId::HalfEdge(hp.key()), "start");
        let p_v = self.linked_vertex_point(v, EntityId::HalfEdge(hm.key()), "start");
        let p_new = bits.unwrap_or_else(|| curve.carrier().eval(t));
        // ---- Geometry gate (still no mutation): both children must
        // certify against their own endpoints.
        let (spec1, spec2) = curve.split_specs(t);
        // An image that names a turn is placed over each child's own
        // interval, as the child's pcurve rows are below.
        let spec1 = self.placed_spec(EdgeSubject::Keyed(edge), spec1, band)?;
        let spec2 = self.placed_spec(EdgeSubject::Minted, spec2, band)?;
        // The children lie between the parent's two faces, so every
        // reading of either is levered over one walk of each.
        let points = FacePoints::of(self);
        let spec1 = Self::tangent_piece(&points, edge, spec1, band)?;
        let spec2 = Self::tangent_piece(&points, edge, spec2, band)?;
        let faces = crate::edge_faces(self, edge);
        let origin =
            crate::policy_lane::Origin::Kernels(crate::policy_lane::KernelSite::SplitChild);
        // The first child keeps the parent's key and the second is
        // minted; both read the parent's locus certificate, which covers
        // each piece of its interval.
        let child = |subject, spec, start, end| {
            Self::certify_edge_spec(
                &points,
                origin,
                subject,
                Some(edge),
                &[],
                spec,
                start,
                end,
                faces,
                tol,
            )
        };
        let cert1 = child(EdgeSubject::Keyed(edge), spec1, p_u, p_new)?;
        let cert2 = child(EdgeSubject::Minted, spec2, p_new, p_v)?;
        // ---- Pcurve gate (still no mutation): each parent half-edge's
        // stored chart row, stated over the two children's sub-intervals
        // (placed again where it is closed-form or projected) and
        // certified, with the joints the children make. Read-only, so a
        // refusal leaves the body untouched like every gate above it.
        let [rows_plus, rows_minus] =
            crate::pcurves::split_cache(self, [hp.key(), hm.key()], t, band).map_err(
                |crate::pcurves::SplitRowError { half_edge, refusal }| match refusal {
                    crate::pcurves::SplitRefusal::Certify(error) => EulerOpError::PcurveSplit {
                        edge,
                        half_edge,
                        error,
                    },
                    crate::pcurves::SplitRefusal::Joint(diag) => {
                        EulerOpError::SplitJointUndecided {
                            edge,
                            half_edge,
                            diag,
                        }
                    }
                },
            )?;

        // ---- Mutation (infallible from here on). ----
        // Minting order (documented above): point (none on a held key),
        // curve1, curve2, vertex, edge, he_plus, he_minus.
        // The record names `edge`, minted before the key it is written
        // on, so the records only ever point to older keys and never
        // cycle (`Provenance::SplitEdge`).
        let provenance = Provenance::SplitEdge { edge };
        let point = held.unwrap_or_else(|| self.add_point(p_new));
        let first_curve = self.add_curve(cert1);
        let second_curve = self.add_curve(cert2);
        let w = self.add_vertex(
            crate::entity::Vertex {
                point,
                emanating: None, // patched below
            },
            provenance.clone(),
        );
        let new_edge = self.mint_edge(second_curve, &provenance);
        let (n_plus, n_minus) = self.mint_halves(
            new_edge,
            // Second child's plus half: w → v, in hp's loop.
            (w, hp_data.parent_loop),
            // Second child's minus half: v → w, in hm's loop.
            (v, hm_data.parent_loop),
            &provenance,
        );
        // The joints the splice makes, read before it. Each child pair
        // joins at the split point with the element the restriction
        // decided; the joint out of the child whose exit is the parent's
        // is the parent's old one, unless that child was placed again
        // over its own span, when the restriction decided it afresh. A
        // side the restriction carried nothing for takes no element.
        let carried =
            |rows: &Option<crate::pcurves::CarriedRows<T>>,
             placed: fn(&crate::pcurves::CarriedRows<T>) -> Option<crate::joint::JointElement>,
             old: HalfEdgeKey| {
                rows.as_ref().map_or((None, None), |rows| {
                    (Some(rows.joint), placed(rows).or(self.joint(old)))
                })
            };
        let (into_n_plus, into_hp_next) = carried(&rows_plus, |r| r.leaving, hp_next.key());
        let (into_hm, into_n_minus) = carried(&rows_minus, |r| r.entering, hm.key());
        // The joints into the fed child on the plus side and out of the
        // first child on the minus side keep their half-edges, so the
        // splice does not write them; a re-placed child's are written
        // after it.
        let entering_hp = rows_plus.as_ref().and_then(|r| r.entering);
        let leaving_hm = rows_minus.as_ref().and_then(|r| r.leaving);
        // Splice 1: hp → n⁺ → old next(hp), in hp's loop.
        self.link_half_edges(hp, n_plus, into_n_plus);
        self.link_half_edges(n_plus, hp_next, into_hp_next);
        // Splice 2: current prev(hm) → n⁻ → hm, in hm's loop. Splice 1
        // moved that prev in the strut case (next(hp) == hm ⇒ prev(hm)
        // is now n⁺), and the two cases are exhaustive: splice 1 writes
        // exactly two `prev` fields, `n_plus`'s and `hp_next`'s, and
        // `hm != n_plus` because `n_plus` was minted in this call while
        // `hm` came out of the arena — so the only one that can be
        // `hm`'s is `hp_next`'s. Deriving the value rather than
        // re-reading it keeps both branches proven: the mint above, and
        // the plan phase.
        let hm_prev = if hm == hp_next { n_plus } else { hm_prev };
        self.link_half_edges(hm_prev, n_minus, into_n_minus);
        self.link_half_edges(n_minus, hm, into_hm);
        // The splice is done; past it the new halves are ordinary keys.
        let (n_plus, n_minus) = (n_plus.key(), n_minus.key());
        if let Some(e) = entering_hp {
            self.joints.insert(hp.key(), e);
        }
        if let Some(e) = leaving_hm {
            self.joints.insert(hm_data.next, e);
        }
        // The chart rows certified above: the parent halves keep the
        // first child's (they ARE the first child's halves), the new
        // halves take the second child's. Both children lie in their
        // parent's own loop, so the loop's one-branch unwrap is the
        // parent's and needs no re-pinning.
        if let Some(rows) = rows_plus {
            self.pcurves.insert(hp.key(), rows.parent_half);
            self.pcurves.insert(n_plus, rows.new_half);
        }
        if let Some(rows) = rows_minus {
            self.pcurves.insert(hm.key(), rows.parent_half);
            self.pcurves.insert(n_minus, rows.new_half);
        }
        // The parent's minus half now starts at w (the parent derives
        // its new end w through n⁺/n⁻'s starts).
        let Some(he) = self.get_half_edge_mut(hm.key()) else {
            unreachable!(
                "split_edge: `hm` resolved in the plan phase and this op kills no half-edge"
            )
        };
        he.start = w;
        // Parent edge → first-child curve; old curve killed iff
        // orphaned.
        let Some(e) = self.get_edge_mut(edge) else {
            unreachable!("split_edge: `edge` resolved in the plan phase and this op kills no edge")
        };
        e.curve = first_curve;
        let killed_curve = self
            .remove_curve_if_orphaned(edge_data.curve)
            .then_some(edge_data.curve);
        // Emanating rules (documented above). `v` is read and written
        // through ONE lookup: the condition is a field of the borrow
        // that performs the write, so no path reaches the write with
        // `v` unproven.
        let Some(vertex) = self.get_vertex_mut(w) else {
            unreachable!("split_edge: `w` is minted by this function, above")
        };
        vertex.emanating = Some(n_plus);
        let Some(vertex) = self.get_vertex_mut(v) else {
            unreachable!(
                "split_edge: `v` proven live by the plan phase (resolve_vertex_point) and \
                 this op kills no vertex"
            )
        };
        if vertex.emanating == Some(hm.key()) {
            vertex.emanating = Some(n_minus);
        }

        #[cfg(debug_assertions)]
        self.assert_euler_postcondition(
            before,
            ArenaDelta {
                half_edges: 2,
                edges: 1,
                vertices: 1,
                ..ArenaDelta::ZERO
            },
            "split_edge",
        );
        Ok(SplitEdgeCreated {
            vertex: w,
            point,
            new_edge,
            he_plus: n_plus,
            he_minus: n_minus,
            first_curve,
            second_curve,
            killed_curve,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};
    use geom_core::Tol;

    use geom::Curve3;
    use geom_brep::{
        EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, MappedCurve, MappedSource,
        SketchSegment,
    };
    use geom_core::{Affine3, Arc2, Point2, Point3, Vec3};

    use super::*;
    use crate::euler::{MefSite, MevSite};
    use crate::fixtures::deep_snapshot;
    use crate::test_support_fixtures::declined_cube;
    use crate::validate::{validate, validate_closed};

    /// Splitting a cube edge (line carrier) at mid-parameter: intervals
    /// split, both children certify, endpoints/adjacency line up, and
    /// the cube stays a tier-2 closed solid.
    #[test]
    fn split_line_edge_mid() {
        let cube = declined_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let edge = cube.mevs[0].edge; // A → B, chord length 1, params [0,1]
        let created = body.split_edge(edge, 0.5, Tol::witness()).unwrap();
        assert_eq!(validate(&body), Ok(()));
        assert_eq!(validate_closed(&body), Ok(()));
        // The new vertex sits at the chord midpoint.
        let p = body.get_point(created.point).unwrap();
        assert!((p.x - 0.5).abs() < 1e-12 && p.y.abs() < 1e-12 && p.z.abs() < 1e-12);
        // Parent covers [0, 0.5]; the new edge [0.5, 1].
        let c1 = body
            .get_curve_geom(created.first_curve)
            .unwrap()
            .certified()
            .unwrap();
        assert_eq!(c1.params(), (0.0, 0.5));
        let c2 = body
            .get_curve_geom(created.second_curve)
            .unwrap()
            .certified()
            .unwrap();
        assert_eq!(c2.params(), (0.5, 1.0));
        // Parent's old curve was orphaned and killed.
        assert!(created.killed_curve.is_some());
        // Derived incidence: parent runs A → w, new edge w → B.
        let parent = body.get_edge(edge).unwrap();
        assert_eq!(body.half_edge_end(parent.he_plus), Some(created.vertex));
        assert_eq!(
            body.edge_vertices(created.new_edge),
            Some((created.vertex, cube.mevs[0].vertex))
        );
        // Provenance: typed SplitEdge birth records.
        assert_eq!(
            body.provenance(crate::EntityId::Edge(created.new_edge)),
            Some(&Provenance::SplitEdge { edge })
        );
    }

    /// A quarter-circle arc edge (circle carrier, placed-segment arc
    /// description): split at the 45° parameter; both children certify
    /// (the arc restriction is exercised) and the parent carrier is
    /// shared unchanged.
    #[test]
    fn split_arc_edge() {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(1.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Scaffold(MappedCurve::whole(
                MappedSource::PlacedSegment {
                    segment: SketchSegment::Arc {
                        a: Point2::new(1.0, 0.0),
                        b: Point2::new(0.0, 1.0),
                        arc: Arc2 {
                            centre: Point2::new(0.0, 0.0),
                            radius: 1.0,
                            sweep: FRAC_PI_2,
                        },
                    },
                    place: Affine3::identity(),
                },
            )),
            carrier: geom_brep::StatedCurve::new(Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: 0.0,
            param_end: FRAC_PI_2,
        };
        let arc = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(0.0, 1.0, 0.0),
                spec,
                Tol::witness(),
            )
            .unwrap();
        let created = body
            .split_edge(arc.edge, FRAC_PI_4, Tol::witness())
            .unwrap();
        assert_eq!(validate(&body), Ok(()));
        let p = body.get_point(created.point).unwrap();
        let r = FRAC_PI_4.cos();
        assert!((p.x - r).abs() < 1e-12 && (p.y - r).abs() < 1e-12);
        let c2 = body
            .get_curve_geom(created.second_curve)
            .unwrap()
            .certified()
            .unwrap();
        assert_eq!(c2.params(), (FRAC_PI_4, FRAC_PI_2));
        // The children share the parent's carrier bitwise.
        assert!(matches!(
            c2.carrier(),
            Curve3::Circle(circle) if circle.radius() == 1.0
        ));
        // The restricted description is still a placed arc.
        assert!(matches!(
            c2.description(),
            EdgeDescription::Scaffold(MappedCurve {
                source: MappedSource::PlacedSegment {
                    segment: SketchSegment::Arc { .. },
                    ..
                },
                ..
            })
        ));
    }

    /// A full-period self-loop (a stated unit circle, revolved-point
    /// description): splitting at π yields a two-edge digon loop —
    /// the coincidence-heavy splice cases land correctly.
    #[test]
    fn split_self_loop_edge() {
        let mut body = Body::<f64>::new();
        let seed = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .unwrap();
        let seg = body
            .mev_line(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                Point3::new(1.0, 0.0, 0.0),
                Tol::witness(),
            )
            .unwrap();
        // One-edge circular face at the far vertex p: a self-loop edge on
        // the unit circle about p + x̂ (u_ref = −x̂).
        let p_far = Point3::new(1.0, 0.0, 0.0);
        let circ = body
            .mef(
                MefSite::Chords {
                    he1: seg.he_minus,
                    he2: seg.he_minus,
                },
                crate::test_support_fixtures::unit_circle_from(p_far),
                crate::euler::FaceSurface::Inherit,
                Tol::witness(),
            )
            .unwrap();
        let created = body.split_edge(circ.edge, PI, Tol::witness()).unwrap();
        assert_eq!(validate(&body), Ok(()));
        // The split vertex sits diametrically across that circle.
        let p = body.get_point(created.point).unwrap();
        assert!((p.x - 3.0).abs() < 1e-12 && p.y.abs() < 1e-12);
        // The circular face's loop is now the two-edge digon.
        let f = body.get_face(circ.face).unwrap();
        let crate::LoopBoundary::Cycle { first } = body.get_loop(f.outer).unwrap().boundary else {
            panic!("circular face lost its cycle");
        };
        assert_eq!(body.loop_cycle(first).unwrap().len(), 2);
    }

    /// The strut case: next(he_plus) == he_minus. Splitting yields the
    /// two-edge strut chain … hp → n⁺ → n⁻ → hm … (the second splice
    /// reads prev(hm) after the first).
    #[test]
    fn split_strut_edge() {
        let cube = declined_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let anchor = cube.mevs[0].he_plus;
        let strut = body
            .mev_line(
                MevSite::Fan {
                    he1: anchor,
                    he2: anchor,
                },
                Point3::new(2.0, 0.0, 0.0),
                Tol::witness(),
            )
            .unwrap();
        let created = body.split_edge(strut.edge, 0.5, Tol::witness()).unwrap();
        assert_eq!(validate(&body), Ok(()));
        let hp = body.get_edge(strut.edge).unwrap().he_plus;
        let chain1 = body.get_half_edge(hp).unwrap().next;
        assert_eq!(chain1, created.he_plus);
        let chain2 = body.get_half_edge(chain1).unwrap().next;
        assert_eq!(chain2, created.he_minus);
        let chain3 = body.get_half_edge(chain2).unwrap().next;
        assert_eq!(chain3, body.get_edge(strut.edge).unwrap().he_minus);
    }

    /// Interiority refusals: at an endpoint (Zero), outside (Negative),
    /// and in-band (Escalated) — each typed, each leaving the body
    /// deeply untouched. The in-band probe is computed from the run's
    /// Band so the test holds at every ε row.
    #[test]
    fn split_param_refusals_are_typed_and_atomic() {
        let cube = declined_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let edge = cube.mevs[0].edge;
        let band = Band::linear(Tol::witness()).unwrap();
        let before = deep_snapshot(&body);
        for (t, expect_escalated) in [
            (0.0, false),
            (1.0, false),
            (1.5, false),
            (-0.25, false),
            ((band.zero() + band.escalate()) * 0.5, true),
        ] {
            let err = body.split_edge(edge, t, Tol::witness()).unwrap_err();
            match (expect_escalated, &err) {
                (false, EulerOpError::SplitParamNotInterior { edge: e, .. }) => {
                    assert_eq!(*e, edge);
                }
                (true, EulerOpError::SplitParamEscalated { edge: e, .. }) => {
                    assert_eq!(*e, edge);
                }
                other => panic!("unexpected: {other:?}"),
            }
            assert_eq!(deep_snapshot(&body), before, "body changed on Err");
        }
    }

    /// Splitting a null-scaffold edge is refused by type.
    #[test]
    fn split_null_edge_is_refused() {
        let cube = declined_cube::<f64>(Tol::witness());
        let mut body = cube.body;
        let he = body
            .get_vertex(cube.seed.vertex)
            .unwrap()
            .emanating
            .unwrap();
        let null = body
            .mev_null(
                MevSite::Fan { he1: he, he2: he },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        let err = body.split_edge(null.edge, 0.5, Tol::witness()).unwrap_err();
        assert_eq!(err, EulerOpError::NoCarrierCurve { curve: null.curve });
    }

    /// Determinism (D9): identical histories (including the split) are
    /// byte-identical.
    #[test]
    fn split_replay_is_byte_identical() {
        let build = || {
            let cube = declined_cube::<f64>(Tol::witness());
            let mut body = cube.body;
            body.split_edge(cube.mevs[0].edge, 0.25, Tol::witness())
                .unwrap();
            body.split_edge(cube.mevs[3].edge, 0.75, Tol::witness())
                .unwrap();
            body
        };
        assert_eq!(deep_snapshot(&build()), deep_snapshot(&build()));
    }

    /// **A split onto a held vertex lands on its point key** and mints
    /// none: a cube and a brick whose corner rests on the cube's edge
    /// `(0,0,0)–(1,0,0)` at `(0.5, 0, 0)`, grafted into one body. The
    /// edge split onto that corner holds the corner's key, both children
    /// certified against its point; a vertex that does not resolve
    /// refuses typed, and a corner off the carrier past the band refuses
    /// at certification, each leaving the body untouched.
    #[test]
    fn a_split_onto_a_held_vertex_lands_on_its_key() {
        let tol = Tol::witness();
        let mut body =
            crate::test_support_fixtures::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let c =
            crate::test_support_fixtures::brick::<f64>((0.0, 0.5), (-1.0, 0.0), (-1.0, 0.0), tol);
        crate::graft_disjoint_all_keyed(&mut body, &c).unwrap();
        let at = |body: &Body<f64>, p: [f64; 3]| -> Vec<VertexKey> {
            body.vertices()
                .filter(|(_, v)| {
                    let r = body.points[v.point];
                    [r.x, r.y, r.z] == p
                })
                .map(|(k, _)| k)
                .collect()
        };
        let [tip] = at(&body, [0.5, 0.0, 0.0])[..] else {
            panic!("the brick's one corner on the cube's edge")
        };
        let [far] = at(&body, [0.5, -1.0, -1.0])[..] else {
            panic!("the brick's far corner")
        };
        let edge = body
            .edges()
            .map(|(k, _)| k)
            .find(|&e| {
                let (u, v) = body.edge_vertices(e).unwrap();
                let mut ends = [u, v].map(|x| {
                    let r = body.points[body.vertices[x].point];
                    [r.x, r.y, r.z]
                });
                ends.sort_by(|a, b| a.partial_cmp(b).unwrap());
                ends == [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]
            })
            .expect("the cube's edge along x");
        let before = deep_snapshot(&body);
        let dead = VertexKey::default();
        assert_eq!(
            body.split_edge_onto(edge, 0.5, dead, tol),
            Err(EulerOpError::Argument(crate::euler::BadArgument::Stale {
                role: "onto",
                key: crate::EntityId::Vertex(dead),
            })),
            "a vertex that does not resolve refuses typed"
        );
        assert_eq!(
            deep_snapshot(&body),
            before,
            "body changed on a dead vertex"
        );
        let off = body.split_edge_onto(edge, 0.5, far, tol);
        assert!(
            matches!(
                off,
                Err(EulerOpError::DescriptionUncertified {
                    edge: EdgeSubject::Keyed(e),
                    error: geom_brep::CertifyError::ResidualExceeded {
                        check: geom_brep::CertCheck::EndpointEnd,
                        ..
                    },
                }) if e == edge
            ),
            "a corner a metre off the carrier refuses at the first child's end: {off:?}"
        );
        assert_eq!(deep_snapshot(&body), before, "body changed on a refusal");
        let points = body.points().count();
        let created = body.split_edge_onto(edge, 0.5, tip, tol).unwrap();
        assert_eq!(
            created.point, body.vertices[tip].point,
            "lands on the corner's key"
        );
        assert_eq!(body.vertices[created.vertex].point, created.point);
        assert_eq!(body.points().count(), points, "no point minted");
        assert_eq!(validate(&body), Ok(()));
    }
}
