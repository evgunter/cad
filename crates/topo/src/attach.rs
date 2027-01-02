//! Geometry attachment setters: certified re-attachment of face
//! surfaces and edge curves on an existing body.
//!
//! The Euler operators attach geometry at mint time (op parameters —
//! the preferred path); these setters cover the attachments that
//! **cannot** happen at mint time, consequences of construction order
//! or of a door that moves a chart:
//!
//! - [`Body::set_face_surface`](crate::construction::Construct::set_face_surface) — `mvfs`'s seed face is born before its
//!   eventual cap surface exists (the seed's surface is the honest
//!   `Surface::Nurbs` "not yet described" state); the sweep attaches
//!   the real plane once profile data determines it. It is keys-only:
//!   a swap that would leave an edge described against the surface the
//!   face leaves is refused, since a description names its surfaces by
//!   key, and so is one onto another chart that a certified edge of the
//!   face does not name, since only a certificate on the new chart
//!   vouches that the boundary lies on it.
//! - [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) — its describing sibling, as
//!   [`Body::kev_describing`](crate::construction::Construct::kev_describing) is [`Body::kev`](crate::construction::Construct::kev)'s: it moves faces onto
//!   new or shared charts together with the re-descriptions of the
//!   edges the move would strand, under a band, and re-describes
//!   nothing it is not handed ([`Body::carried_redescriptions`] states
//!   the stored ones on the moved charts). The offset doors and the
//!   split finish, which move charts under described edges, take it.
//!   Whether a moved boundary lies on its new chart is one question
//!   for every re-chart door, [`Body::unvouched`]'s: by key, and by
//!   residual where a door holds a band and the chart is a plane.
//! - [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) — an intrinsic
//!   ([`geom_brep::EdgeDescription::Intersection`]) description references
//!   its two adjacent faces' surfaces *by key*, and a swept edge is
//!   necessarily minted **before** the side faces it will bound
//!   (struts precede `mef`): the sweep mints with a conventional
//!   description and upgrades to the intrinsic one here, once both
//!   surfaces exist (the prefer-intrinsic rule lands at rest, D2). A
//!   certified edge's description re-mints the faces its halves are on,
//!   since its rows are stated over the carrier and interval it replaces.
//!
//! The setters are **certified mutations**: the same D4 ¶2/¶3 gates as
//! the operators (`EdgeCurve::certify`; typed errors, body untouched on
//! failure), plus the **description-adjacency coherence** check against
//! the surfaces the edge's two faces wear ([`require_description_adjacent`],
//! the one home the minting doors that take a description share; it reads
//! [`Named::adjacent_by_surfaces`]): a pair form's two surfaces must be
//! exactly those two, a non-wrap chart image must name one of them, and
//! a wrap chart must name the one surface on both sides
//! ([`EulerOpError::DescriptionNotAdjacent`]). A swept edge's intrinsic
//! description can only be checked here, once both surfaces exist.
//! No setter is an Euler operator (no topology changes — the D1
//! "exclusively Euler" rule governs *topology*); each preserves tier 1
//! (geometry arenas stay reference-coherent through the orphan-hygiene
//! paths) and carry the tier-1 debug postcondition on the same terms
//! as the operators: **it is re-derived once per public door**, so a
//! setter a consumer calls directly re-certifies the whole body and
//! one called inside a composing door's surgery scope
//! ([`crate::surgery`]) leaves the sweep to that door's close (Ev's
//! ruling on `work/perf/d1-per-op-tier1-sweep-price`, PR 2305). A
//! surface swap can orphan a key and a door that replaces a whole
//! chart makes one such swap per face, which is the case the rule is
//! about: the check is the same check, taken once over the finished
//! state instead of once per write.
//!
//! Replacement is by **fresh insertion** (new key, old removed iff
//! orphaned): overwriting in place could silently retarget another
//! referent of a shared slot, while key churn is harmless — replay
//! determinism (D9) is about identical histories minting identical
//! keys, and a setter call is part of the history.

use geom::Surface;
use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec};
use geom_core::k_stats::decide;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, GeomRef, HalfEdgeKey, LoopKey, VertexKey};
use crate::euler::{
    BandUnrestated, EdgeSubject, EulerOpError, FaceSurface, ParentSide, RechartDoor,
};
use crate::geometry::{CurveKey, SurfaceKey, SurfaceMiss, SurfaceSlot};
use crate::live::{Arg, linked, lookup, proven, require_key};
use crate::pcurves::{SiteCarriers, SiteHalf, SiteRows};
use crate::wedge_reach::{Describing, FacePoints};
use geom_core::Tol;
use slotmap::SecondaryMap;

geom_core::decisions! {
    /// Whether an edge still lies on a face whose surface is being
    /// replaced.
    pub enum AttachRead {
        /// The edge is on the new surface.
        RechartBoundary,
    }
}

impl<T: Decide> Body<T> {
    /// The door [`Construct::set_face_surface`](crate::construction::Construct::set_face_surface) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — re-charts a face in place, which changes what every row the face
    // stores is ABOUT while changing no key: the rows are kept across a swap onto the same chart
    // (`Body::same_chart`) and dropped on any other (`Body::drop_rows`, over the loops
    // `Body::half_edges_proven_whole` proves). Content staleness alone would be the tier-3 pass's,
    // but only where the NEW surface mints — a swap onto a plane or a pending slot left a COMPLETE
    // row set stated in the chart the face left, which that pass skips entirely
    // tier1: survives — a setter declaring the tier-1 postcondition: declares the tier-1
    // postcondition directly (a surface swap can orphan a key): swept here when the setter IS the
    // door, left to the door's close inside a surgery scope
    pub(crate) fn set_face_surface(
        &mut self,
        face: FaceKey,
        surface: FaceSurface<T>,
    ) -> Result<SurfaceKey, EulerOpError> {
        let face_data = lookup(&self.faces, face, EntityId::Face, Arg("face"))?;
        let old = face_data.surface;
        let resolved =
            self.resolve_face_surface(&surface, face, (old, face_data.sense), ParentSide::With)?;
        self.bands_follow([face], |f| match &surface {
            _ if f != face => self.proven_face(f).surface().ok(),
            FaceSurface::New { surface, .. } => Some(surface),
            FaceSurface::Slot { slot, .. } => slot.described().ok(),
            FaceSurface::Shared { key, .. } => self.get_surface(*key).ok(),
            FaceSurface::Inherit => self.get_surface(old).ok(),
            FaceSurface::Pending { .. } => None,
        })?;
        self.vouch_move(
            RechartDoor::SetFaceSurface,
            face,
            self.landing_of_spec(old, &surface),
            self.edges.keys(),
            |_, _, f| f == face,
            resolved.on_parent_chart,
            None,
        )?;
        let dropped = if resolved.on_parent_chart {
            Vec::new()
        } else {
            self.half_edges_proven_whole([self.proven_face(face)])
                .concat()
        };

        // ---- Mutation (infallible from here on). ----
        let new = self.mint_face_surface(surface, old);
        self.drop_rows(dropped);
        self.rechart_in_place(face, (new, resolved.sense.same_sense()));

        #[cfg(debug_assertions)]
        self.assert_tier1_postcondition("set_face_surface");
        Ok(new)
    }

    /// **The write of a re-chart in place**: `face` wears `new`, a key
    /// the body holds, at `sense`, and the key it leaves goes where
    /// nothing names it. Asks nothing: the caller has vouched for the
    /// move ([`Body::set_face_surface`]) or describes the face's
    /// boundary again after it (the merge's survivor,
    /// `merge_faces::rechart_survivor`), and has dropped the rows the
    /// chart change strands.
    ///
    /// # Panics
    ///
    /// Where `face` does not resolve: every caller resolved it.
    pub(crate) fn rechart_in_place(&mut self, face: FaceKey, (new, sense): (SurfaceKey, bool)) {
        let Some(f) = self.get_face_mut(face) else {
            unreachable!("rechart_in_place: {face:?} was resolved by its caller")
        };
        let old = f.surface;
        f.sense = geom_brep::FaceSense::of_same_sense(sense);
        if new != old {
            f.surface = new;
            self.remove_surface_if_orphaned(old);
        }
    }

    /// [`Body::one_record`]'s re-chart: `token`'s moved faces still on
    /// one of its other records onto its kept one, in one move, every edge
    /// of theirs certified at the write gate.
    pub(crate) fn recharted_onto(
        &mut self,
        site: crate::policy_lane::KernelSite,
        token: &crate::one_record::OneRecord,
        tol: Tol,
    ) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let Some(OneRecordPlan {
            charts,
            mut specs,
            anew,
            bands,
            keeping,
        }) = self.one_record_plan(token, tol)?
        else {
            return Ok(());
        };
        specs.extend(anew);
        self.set_face_surfaces_certifying(
            crate::policy_lane::Origin::Kernels(site),
            charts,
            &Redescription::keeping_curves(specs),
            bands,
            Unlisted {
                keeping: &keeping,
                withheld: &[],
            },
            tol,
        )
        .map(drop)
    }

    /// **[`Body::one_record`] as the first half of a merge**, whose surgery
    /// deletes the edges between the faces it leaves on one record. An edge
    /// between two faces of one spline record that the act describes anew
    /// is not certified: its curve leaves the body into the
    /// [`Withheld`](crate::one_record::Withheld) returned, which the merge settles once this class's
    /// surgery is over ([`Body::settle_withheld`]), before any gate and
    /// before another class is staged. No other caller has a surgery to
    /// delete it, so no other takes this door.
    ///
    /// # Errors
    ///
    /// [`Body::one_record`]'s, of every edge it does certify, with the body
    /// untouched.
    pub(crate) fn one_record_before_surgery(
        &mut self,
        site: crate::policy_lane::KernelSite,
        token: &crate::one_record::OneRecord,
        tol: Tol,
    ) -> Result<crate::one_record::Withheld<T>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let Some(OneRecordPlan {
            charts,
            specs,
            anew,
            bands,
            keeping,
        }) = self.one_record_plan(token, tol)?
        else {
            return Ok(crate::one_record::Withheld::default());
        };
        let edges: Vec<EdgeKey> = anew.iter().map(|&(edge, _)| edge).collect();
        // Each on its own curve, read before the curve goes.
        let held = anew
            .into_iter()
            .map(|(edge, description)| {
                self.restatement(edge, description, Arg("token"))
                    .map(|spec| (edge, spec))
            })
            .collect::<Result<Vec<_>, _>>()?;
        self.set_face_surfaces_certifying(
            crate::policy_lane::Origin::Kernels(site),
            charts,
            &Redescription::keeping_curves(specs),
            bands,
            Unlisted {
                keeping: &keeping,
                withheld: &edges,
            },
            tol,
        )?;
        let released: Vec<CurveKey> = edges
            .iter()
            .map(|&edge| proven(&self.edges, edge, EntityId::Edge).curve)
            .collect();
        let mut reaper = self.orphan_reaper(&released);
        for &edge in &edges {
            let none = self.add_withheld_curve();
            let Some(e) = self.get_edge_mut(edge) else {
                unreachable!("{edge:?} is a boundary edge of a face the plan walked")
            };
            let halves = [e.he_plus, e.he_minus];
            let old = core::mem::replace(&mut e.curve, none);
            self.drop_rows(halves);
            self.release_curve(&mut reaper, old);
        }
        self.reap_surfaces(reaper, &[]);

        #[cfg(debug_assertions)]
        self.assert_tier1_postcondition("one_record");
        Ok(crate::one_record::Withheld::of(held))
    }

    /// **Each edge of `withheld` is gone from the body, or is described at
    /// rest here**, on its own carrier in the record its two faces wear, at
    /// the ordinary write gate. Whether it is gone is whether its key
    /// resolves: no value is read.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::OutlivesMerge`] on the first still here that the
    /// gate refuses to certify, which is a limit. Any other refusal is a
    /// defect: the description names the record both faces wear, and each
    /// face is missing the edge's rows, so no row of theirs is owed
    /// ([`crate::pcurves::SiteRowRefusal`] is of a complete face).
    pub(crate) fn settle_withheld(
        &mut self,
        site: crate::policy_lane::KernelSite,
        withheld: crate::one_record::Withheld<T>,
        tol: Tol,
    ) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        for (edge, spec) in withheld.into_edges() {
            if self.get_edge(edge).is_none() {
                continue;
            }
            let faces = crate::edge_faces(self, edge);
            Describing::of(self)
                .settle_edge(site, edge, spec, tol)
                .map_err(|refused| match refused {
                    EulerOpError::DescriptionUncertified { error, .. } => {
                        EulerOpError::OutlivesMerge {
                            edge,
                            faces,
                            error: Box::new(error),
                        }
                    }
                    other => other,
                })?;
        }
        Ok(())
    }

    /// Whether an edge of the body is withheld: true only from an act to
    /// the end of its own class's surgery.
    pub(crate) fn holds_a_withheld_edge(&self) -> bool {
        self.edges().any(|(edge, _)| {
            matches!(
                self.proven_edge(edge).curve(),
                crate::null::CurveGeom::NoCarrier(crate::null::NoCarrier::Withheld)
            )
        })
    }

    /// **What a token's move is**: the chart, and how each edge it
    /// touches is described after it. None where no moved face still wears
    /// another record. Certifies the bands it restates, and no edge. Pure.
    fn one_record_plan(
        &self,
        token: &crate::one_record::OneRecord,
        tol: Tol,
    ) -> Result<Option<OneRecordPlan<T>>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let kept = token.kept();
        let agree = |k: SurfaceKey| token.charts_agree(k);
        let moved = token.moved();
        let mut wearers = moved
            .iter()
            .filter_map(|&f| self.get_face(f).map(|face| (f, face)))
            .filter_map(|(f, face)| {
                agree(face.surface)
                    .map(|a| (f, face.sense == geom_brep::FaceSense::of_same_sense(a)))
            });
        let Some((first, sense)) = wearers.next() else {
            return Ok(None);
        };
        let chart = wearers.fold(
            Rechart::shared(kept, first, geom_brep::FaceSense::of_same_sense(sense)),
            |chart, (f, s)| chart.with(f, geom_brep::FaceSense::of_same_sense(s)),
        );
        let on_kept: std::collections::BTreeSet<FaceKey> =
            chart.faces.iter().map(|w| w.face).collect();
        let charts = vec![chart];
        let bands = self.restated_bands(token, &on_kept, tol)?;
        // Every boundary edge of a moved face is certified on the record
        // its moved side wears after the move: carried where its
        // description renames onto it, vouched by its residuals onto a
        // plane, and otherwise restated where it rests by key
        // ([`crate::rest_locus`]): in the kept chart between two faces of
        // the kept record, whatever pair it named, and on the pair beside
        // another.
        let mut specs = self.carried_redescriptions(&charts)?;
        let after = |f: FaceKey| {
            if on_kept.contains(&f) {
                Some(kept)
            } else {
                self.get_face(f).map(|face| face.surface)
            }
        };
        let names = |spec: &EdgeDescriptionSpec<T>, k: SurfaceKey| match spec {
            EdgeDescriptionSpec::Chart { surface, .. } => *surface == k,
            EdgeDescriptionSpec::Intersection { pair, .. }
            | EdgeDescriptionSpec::TangentIntersection { pair, .. }
            | EdgeDescriptionSpec::OnPair { pair, .. } => pair.keys().contains(&k),
            EdgeDescriptionSpec::Scaffold(_) => true,
        };
        let kept_is_plane = matches!(self.get_surface(kept), Ok(Surface::Plane { .. }));
        let mut boundary: Vec<EdgeKey> = on_kept
            .iter()
            .flat_map(|&f| self.run_edges(&self.proven_face(f).half_edges()))
            .collect();
        let kept_is_spline = matches!(self.get_surface(kept), Ok(Surface::Nurbs(_)));
        let is_spline = |k| (self.get_surface(k)).is_ok_and(|s| s.spline_chart().is_some());
        let mut anew = Vec::new();
        let mut keeping = Vec::new();
        boundary.sort_unstable();
        boundary.dedup();
        for edge in boundary {
            let [fp, fm] = crate::wedge_reach::edge_faces(self, edge);
            if fp == fm {
                continue;
            }
            let (Some(sp), Some(sm)) = (after(fp), after(fm)) else {
                continue;
            };
            let data = self.proven_edge(edge);
            let Some(curve) = data.certified() else {
                continue;
            };
            let carried = specs.iter().find(|(e, _)| *e == edge).map(|(_, d)| d);
            let held =
                carried.map_or_else(|| curve.restated_description(), EdgeDescriptionSpec::clone);
            // A moved side the description does not name is vouched by
            // its residuals onto a plane; onto a curved chart nothing
            // reads them, so the edge is restated where it rests.
            let unvouched = |f: FaceKey, k: SurfaceKey| {
                on_kept.contains(&f) && !names(&held, k) && !kept_is_plane
            };
            let collapsed = sp == sm
                && !matches!(
                    held,
                    EdgeDescriptionSpec::Chart { .. } | EdgeDescriptionSpec::Scaffold(_)
                );
            if !collapsed && !unvouched(fp, sp) && !unvouched(fm, sm) {
                continue;
            }
            // An edge that states its image on a spline chart that stays is
            // described there already, and no certifier reads a pair of a
            // curved chart and a spline by what lies on both: it keeps the
            // image, and the door reads it against the kept chart.
            let stays = [(fp, sp), (fm, sm)]
                .into_iter()
                .find(|(f, _)| !on_kept.contains(f));
            if let (
                Some((_, stays)),
                EdgeDescriptionSpec::Chart {
                    surface,
                    image: Some(_),
                    ..
                },
            ) = (stays, &held)
                && *surface == stays
                && !is_spline(kept)
                && is_spline(stays)
            {
                keeping.push(edge);
                continue;
            }
            // A description naming a record the move leaves names the kept
            // one instead, intrinsic forms kept intrinsic; one naming
            // neither rests where its sides' keys say, and so does a chart's
            // image, which the retired record's chart states.
            let on_a_chart = matches!(
                held,
                EdgeDescriptionSpec::Chart { .. } | EdgeDescriptionSpec::Scaffold(_)
            );
            let renamed = (!collapsed && !on_a_chart)
                .then(|| rekeyed(held, |k| if token.retires(k) { kept } else { k }))
                .filter(|d| names(d, sp) && names(d, sm));
            let at_rest = renamed
                .unwrap_or_else(|| curve.restated_at(crate::rest_locus([sp, sm])).description);
            specs.retain(|(e, _)| *e != edge);
            if kept_is_spline && sp == sm {
                anew.push((edge, on_the_kept_chart(at_rest, curve.description())));
            } else {
                specs.push((edge, at_rest));
            }
        }
        Ok(Some(OneRecordPlan {
            charts,
            specs,
            anew,
            bands,
            keeping,
        }))
    }

    /// **The bands made against a surface that one of `faces` wears**: each
    /// band across an edge of such a face whose description names the face's
    /// surface, by its numbers ([`geom::Surface::same_values`]). It reads the
    /// descriptions, and not how the edge between is stored. Every door that
    /// changes a face's surface asks it of the faces it changes, since the
    /// band's description would then name a surface that is gone (C7).
    pub(crate) fn bands_on(&self, faces: impl IntoIterator<Item = FaceKey>) -> Vec<BandOn> {
        let mut found = Vec::new();
        for support in faces {
            let view = self.proven_face(support);
            let Ok(worn) = view.surface() else { continue };
            for edge in self.run_edges(&view.half_edges()) {
                let [a, b] = crate::wedge_reach::edge_faces(self, edge);
                let face = if a == support { b } else { a };
                let band = self.proven_face(face);
                let Some(blend) = band.surface().ok().and_then(Surface::blend) else {
                    continue;
                };
                for (foot, named) in blend.supports.iter().enumerate() {
                    let on = BandOn {
                        band: face,
                        key: band.record().surface,
                        foot,
                        support,
                    };
                    if named.surface.same_values(worn, T::same_value) && !found.contains(&on) {
                        found.push(on);
                    }
                }
            }
        }
        found
    }

    /// Refuses where a band made against one of `moved`'s faces would not
    /// name the surface the face goes to. `after` is what a face wears once
    /// the door is done, `None` where it is not described.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::BandUnrestated`], naming the blend.
    fn bands_follow<'a>(
        &self,
        moved: impl IntoIterator<Item = FaceKey>,
        after: impl Fn(FaceKey) -> Option<&'a Surface<T>>,
    ) -> Result<(), EulerOpError>
    where
        T: 'a,
    {
        if refusals_lifted() {
            return Ok(());
        }
        let left = self.bands_on(moved).into_iter().find(|on| {
            after(on.band)
                .and_then(Surface::blend)
                .is_some_and(|blend| {
                    !after(on.support).is_some_and(|worn| {
                        blend.supports[on.foot]
                            .surface
                            .same_values(worn, T::same_value)
                    })
                })
        });
        match left {
            Some(BandOn { band, support, .. }) => Err(EulerOpError::BandUnrestated {
                band,
                support,
                why: BandUnrestated::NotAsked,
            }),
            None => Ok(()),
        }
    }

    /// **The bands made against `moving`'s faces ([`Self::bands_on`]),
    /// restated on `token`'s kept record and certified again** (C7), each
    /// under its surface's key, for the re-chart to write with the faces.
    /// Nothing is written here. A band that names the kept record's numbers
    /// already has nothing to restate.
    ///
    /// The ball keeps its side of the support: two records are one class
    /// only where they lie within ε of each other, and a chart that faced
    /// the other way would put the ball a diameter from its fit, which the
    /// certificate refuses.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::BandUnrestated`], naming the blend.
    fn restated_bands(
        &self,
        token: &crate::one_record::OneRecord,
        moving: &std::collections::BTreeSet<FaceKey>,
        tol: Tol,
    ) -> Result<Vec<(SurfaceKey, SurfaceSlot<T>)>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        use geom_brep::OffsetFitLaneOf as _;
        let Ok(kept) = self.get_surface(token.kept()) else {
            unreachable!("the class reading read the record that its token keeps")
        };
        let stands = |face: FaceKey| {
            self.proven_face(face)
                .surface()
                .is_ok_and(|worn| worn.same_values(kept, T::same_value))
        };
        // Each band to restate, and the face on each of its feet.
        let mut bands: std::collections::BTreeMap<SurfaceKey, (FaceKey, [Option<FaceKey>; 2])> =
            std::collections::BTreeMap::new();
        for on in self.bands_on(moving.iter().copied()) {
            if !stands(on.support) {
                let (_, feet) = bands.entry(on.key).or_insert((on.band, [None; 2]));
                feet[on.foot] = Some(on.support);
            }
        }
        if bands.is_empty() {
            return Ok(Vec::new());
        }
        let refused = |band, support, why| EulerOpError::BandUnrestated { band, support, why };
        // One description serves every edge along a foot, so a face along
        // it that stays leaves nothing to restate it to.
        let staying = self.faces().map(|(f, _)| f).filter(|f| !moving.contains(f));
        for on in self.bands_on(staying) {
            if let Some(support) = bands.get(&on.key).and_then(|(_, feet)| feet[on.foot]) {
                return Err(refused(
                    on.band,
                    support,
                    BandUnrestated::FootStays { face: on.support },
                ));
            }
        }
        let mut restated = Vec::with_capacity(bands.len());
        for (key, (band, feet)) in bands {
            let Some(support) = feet[0].or(feet[1]) else {
                unreachable!("a band is listed by a foot")
            };
            let spec = self.surfaces.get(key).and_then(|slot| {
                slot.spec_with_supports(|i, old| {
                    feet[i].map(|_| geom::BlendSupport {
                        surface: kept.clone(),
                        side: old.side,
                    })
                })
            });
            let (Some(spec), Some(lane)) = (spec, T::offset_fit_lane()) else {
                return Err(refused(band, support, BandUnrestated::NoCertifier));
            };
            let slot = SurfaceSlot::certify_by(spec, |description, fit, window| {
                lane.remap(description, fit, window, tol)
            })
            .map_err(|error| {
                let error = Box::new(error);
                refused(band, support, BandUnrestated::Uncertified { error })
            })?;
            restated.push((key, slot));
        }
        Ok(restated)
    }

    /// The door [`Construct::set_face_surface_unvouched_for_tests`](crate::construction::Construct::set_face_surface_unvouched_for_tests) forwards to;
    /// documented there.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    #[doc(hidden)]
    // pcurve-posture: Transfers — the failure-injection twin of `set_face_surface`, whose rows it
    // keeps and drops on the same terms
    // tier1: survives — a setter declaring the tier-1 postcondition: the failure-injection twin of
    // `set_face_surface`: the same door run inside `lifting_rechart_refusals_for_tests`, so the
    // same postcondition
    pub(crate) fn set_face_surface_unvouched_for_tests(
        &mut self,
        face: FaceKey,
        surface: FaceSurface<T>,
    ) -> Result<SurfaceKey, EulerOpError> {
        self.lifting_rechart_refusals_for_tests(|body| body.set_face_surface(face, surface))
    }

    /// The door [`Construct::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — `set_face_surface`'s swap per face, on its terms: a face's rows
    // are kept across a move onto the same chart and dropped on any other. The edges it
    // re-describes are the listed certified ones: a face that keeps its chart keeps the row of one
    // that keeps its curve and loses the row of one that takes another ([`Redescription`])
    // tier1: survives — a setter declaring the tier-1 postcondition: declares the tier-1
    // postcondition directly, on `set_face_surface`'s terms: its swaps and re-descriptions can
    // orphan keys
    pub(crate) fn set_face_surfaces_describing(
        &mut self,
        charts: Vec<Rechart<T>>,
        redescriptions: &[(EdgeKey, Redescription<T>)],
        tol: Tol,
    ) -> Result<Vec<SurfaceKey>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.set_face_surfaces_certifying(
            crate::policy_lane::Origin::Callers,
            charts,
            redescriptions,
            Vec::new(),
            Unlisted::NONE,
            tol,
        )
    }

    /// **The kernel's re-chart restating stored edges**:
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing), each listed edge
    /// re-described as `redescriptions` says on its own stored carrier
    /// and interval ([`Redescription::KeepsCurve`]), certified as `site`'s.
    ///
    /// # Errors
    ///
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)'s.
    ///
    /// # Panics
    ///
    /// On a kernel bug: a listed edge whose stored span or winding reads
    /// certainly refused at the run's band.
    pub(crate) fn rechart_restating(
        &mut self,
        site: crate::policy_lane::KernelSite,
        charts: Vec<Rechart<T>>,
        redescriptions: &[(EdgeKey, EdgeDescriptionSpec<T>)],
        tol: Tol,
    ) -> Result<Vec<SurfaceKey>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let listed = Redescription::keeping_curves(redescriptions.iter().cloned());
        self.set_face_surfaces_certifying(
            crate::policy_lane::Origin::Kernels(site),
            charts,
            &listed,
            Vec::new(),
            Unlisted::NONE,
            tol,
        )
    }

    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) certifying the listed
    /// specs as `origin`'s. `restated` are surfaces the body keeps under
    /// their keys in another statement, on the same fit
    /// ([`Self::restated_bands`]): each spec is certified on them, and they
    /// are written with the faces. `unlisted` says what the door does with
    /// the edges that it is not handed a re-description of.
    fn set_face_surfaces_certifying(
        &mut self,
        origin: crate::policy_lane::Origin,
        charts: Vec<Rechart<T>>,
        redescriptions: &[(EdgeKey, Redescription<T>)],
        restated: Vec<(SurfaceKey, SurfaceSlot<T>)>,
        unlisted: Unlisted<'_>,
        tol: Tol,
    ) -> Result<Vec<SurfaceKey>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        let faces = self.plan_recharts(&charts)?;
        let slots = moved_slots(&faces);
        let moved = |_: HalfEdgeKey, _: LoopKey, f: FaceKey| slots.get(f).copied();
        let (body, planned, rewritten) = (&*self, &charts, &restated);
        let resolve = |sides: Sides| {
            move |k: SurfaceKey| match rewritten.iter().find(|(key, _)| *key == k) {
                Some((_, slot)) => slot.described().cloned(),
                None => body.slot_surface(planned, sides.repoint(k)).cloned(),
            }
        };
        self.bands_follow(faces.iter().map(|m| m.face), |face| {
            let worn = body.proven_face(face).record().surface;
            let slot = slots.get(face).copied().unwrap_or(Slot::Kept(worn));
            match rewritten.iter().find(|(key, _)| slot == Slot::Kept(*key)) {
                Some((_, slot)) => slot.described().ok(),
                None => body.slot_surface(planned, slot).ok(),
            }
        })?;
        // One reader for every listed edge, so a face's boundary is
        // collected once however many of its edges are listed.
        let wedges = crate::wedge_reach::WedgeReach::unfinished(self, band);

        // ---- The listed edges. ----
        let mut written: Written<T> = Written::with_capacity(redescriptions.len());
        for (edge, listed) in redescriptions {
            let edge = *edge;
            let edge_data = self
                .edge(edge)
                .ok_or_else(|| Arg("redescriptions").miss(EntityId::Edge(edge)))?;
            if written.holds(edge) {
                return Err(EulerOpError::DuplicateRedescription { edge });
            }
            let curve_key = edge_data.record().curve;
            let Some(stored) = edge_data.certified() else {
                return Err(EulerOpError::NoCarrierCurve { curve: curve_key });
            };
            let (origin, spec, over) = match listed {
                Redescription::KeepsCurve(description) => (
                    origin.of_stored(),
                    stored.restated_as(description.clone()),
                    StoredOver::Kept,
                ),
                Redescription::TakesCurve(spec) => (origin, spec.clone(), StoredOver::Replaced),
            };
            let sides = self.sides(edge, moved);
            if !sides.coherent_after(Named::of_spec(&spec.description), Spelling::Listed) {
                return Err(EulerOpError::DescriptionNotAdjacent {
                    edge: EdgeSubject::Keyed(edge),
                });
            }
            let (p_start, p_end) = self.edge_endpoints(edge);
            let reach_read = wedges.reach(
                crate::edge_faces(self, edge),
                &spec.carrier,
                (spec.param_start, spec.param_end),
            );
            let reach = reach_read.bounds();
            let curve = crate::policy_lane::attach(
                origin,
                spec.clone(),
                p_start,
                p_end,
                resolve(sides),
                reach,
                band,
                None,
                &[geom_brep::Kept::of_edge(stored)],
            )
            .map_err(|error| EulerOpError::DescriptionUncertified {
                edge: EdgeSubject::Keyed(edge),
                error,
            })?;
            written.push((edge, sides, curve, over));
        }

        // ---- No unlisted edge stranded. ----
        let undescribed: Vec<EdgeKey> = self
            .stranded(&faces)
            .into_iter()
            .filter(|&e| !written.holds(e) && !unlisted.withheld.contains(&e))
            .collect();
        if !undescribed.is_empty() {
            return Err(EulerOpError::RechartUndescribed {
                door: RechartDoor::SetFaceSurfacesDescribing,
                edges: undescribed,
            });
        }

        // ---- Every moved face's boundary vouched for on its new chart. ----
        let reading = Reading::Residuals {
            door: RechartDoor::SetFaceSurfacesDescribing,
            band,
            charts: &charts,
            written: &written,
            keeping: unlisted.keeping,
        };
        for m in faces.iter().filter(|m| !m.on_parent_chart) {
            let mut edges = self.run_edges(&self.proven_face(m.face).half_edges());
            edges.retain(|e| !unlisted.withheld.contains(e));
            let unvouched = self.unvouched(edges, moved, |f| f == m.face, &reading)?;
            if !unvouched.is_empty() && !refusals_lifted() {
                return Err(EulerOpError::RechartUnvouched {
                    door: RechartDoor::SetFaceSurfacesDescribing,
                    face: m.face,
                    edges: unvouched,
                    chord: false,
                });
            }
        }
        let recharted = faces.iter().filter(|m| !m.on_parent_chart);
        let dropped = self
            .half_edges_proven_whole(recharted.map(|m| self.proven_face(m.face)))
            .concat();

        // ---- Mutation (infallible from here on). ----
        for (key, slot) in restated {
            let Some(held) = self.surfaces.get_mut(key) else {
                unreachable!("a restated surface {key:?} was read off this body")
            };
            *held = slot;
        }
        // One orphan pass for the whole call ([`Body::orphan_reaper`]):
        // the curves the writes release, then the surfaces the moved
        // faces leave.
        let released: Vec<CurveKey> = written
            .rows
            .iter()
            .map(|&(edge, ..)| proven(&self.edges, edge, EntityId::Edge).curve)
            .collect();
        let mut reaper = self.orphan_reaper(&released);
        let keys: Vec<SurfaceKey> = charts
            .into_iter()
            .map(|chart| match chart.surface {
                ChartSurface::New(surface) => self.add_slot(crate::euler::plain_resolved(surface)),
                ChartSurface::Slot(slot) => self.add_slot(slot),
                ChartSurface::Shared(key) => key,
            })
            .collect();
        let key_of = |slot: Slot| match slot {
            Slot::Minted(chart) => keys.get(chart).copied(),
            Slot::Kept(k) => Some(k),
        };
        for m in &faces {
            let (Some(f), Some(new)) = (self.faces.get_mut(m.face), key_of(m.after)) else {
                unreachable!(
                    "set_face_surfaces_describing: every face resolved in the plan phase and \
                     every chart was minted"
                )
            };
            f.surface = new;
            f.sense = m.sense;
        }
        self.drop_rows(dropped);
        for (edge, sides, curve, over) in written.rows {
            let Some(rekeyed) = curve.with_remapped_surfaces(|k| key_of(sides.repoint(k))) else {
                unreachable!("set_face_surfaces_describing: every moved chart was minted")
            };
            let (_, old) = self.swap_edge_curve(edge, rekeyed, over);
            self.release_curve(&mut reaper, old);
        }
        let left: Vec<SurfaceKey> = faces.iter().map(|m| m.old).collect();
        self.reap_surfaces(reaper, &left);

        #[cfg(debug_assertions)]
        self.assert_tier1_postcondition("set_face_surfaces_describing");
        Ok(keys)
    }

    /// **The re-descriptions a carry would give**, for a caller of
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) that chooses them: every
    /// edge that door would refuse unlisted on `charts` whose stored
    /// description is coherent on the moved charts when its keys are
    /// read as that door reads a listed spec's, with that description
    /// restated, in edge-arena order. Carrier, interval and authority
    /// travel verbatim; a chart image is stated in its chart's
    /// coordinates, so it is left for the door to re-derive where the
    /// moved chart's payload is not the old one's.
    ///
    /// Nothing is certified here: the door certifies each under its
    /// band like any other listed spec. An edge the move leaves
    /// incoherent however its keys are read is not in the list, so the
    /// caller states it or the door refuses it. Pure.
    ///
    /// # Errors
    ///
    /// The door's per-face preconditions, in its order
    /// ([`BadArgument::Stale`](crate::euler::BadArgument::Stale),
    /// [`EulerOpError::FaceMovedTwice`],
    /// [`BadArgument::StaleGeometry`](crate::euler::BadArgument::StaleGeometry),
    /// [`EulerOpError::SenseContradictsChart`]).
    pub fn carried_redescriptions(
        &self,
        charts: &[Rechart<T>],
    ) -> Result<Vec<(EdgeKey, EdgeDescriptionSpec<T>)>, EulerOpError> {
        let faces = self.plan_recharts(charts)?;
        let slots = moved_slots(&faces);
        let moved = |_: HalfEdgeKey, _: LoopKey, f: FaceKey| slots.get(f).copied();
        let mut out = Vec::new();
        for (edge, sides) in self
            .rechart_edges(self.moved_edges(&faces), moved, Spelling::Listed)
            .carried
        {
            out.push((edge, self.carried_description(edge, sides, charts)));
        }
        Ok(out)
    }

    /// **The edges a re-chart strands**: those whose stored description
    /// is adjacency-coherent now and is not once `charts` have moved,
    /// each of which [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) refuses
    /// unlisted ([`EulerOpError::RechartUndescribed`]), in edge-arena
    /// order. Pure.
    ///
    /// # Errors
    ///
    /// `charts`' per-face preconditions, as that door checks them.
    pub(crate) fn stranded_by(&self, charts: &[Rechart<T>]) -> Result<Vec<EdgeKey>, EulerOpError> {
        let faces = self.plan_recharts(charts)?;
        Ok(self.stranded(&faces))
    }

    /// [`Body::stranded_by`] over planned faces.
    fn stranded(&self, faces: &[MovedFace]) -> Vec<EdgeKey> {
        let slots = moved_slots(faces);
        let moved = |_: HalfEdgeKey, _: LoopKey, f: FaceKey| slots.get(f).copied();
        self.rechart_edges(self.moved_edges(faces), moved, Spelling::Stored)
            .stranded
            .into_iter()
            .map(|(e, _)| e)
            .collect()
    }

    /// Every edge with a half on a face `faces` move, once each, in
    /// edge-arena order (counted by
    /// `tests::the_recharts_edge_walk_scales_with_the_moved_faces`): the only edges [`Body::rechart_edges`] does not
    /// skip under that move, so walking these is walking the arena.
    fn moved_edges(&self, faces: &[MovedFace]) -> Vec<EdgeKey> {
        let mut edges: SecondaryMap<EdgeKey, ()> = SecondaryMap::new();
        for m in faces {
            for he in self.proven_face(m.face).half_edges() {
                edges.insert(proven(&self.half_edges, he, EntityId::HalfEdge).edge, ());
            }
        }
        // A secondary map iterates in slot order, which is the arena's.
        edges.keys().collect()
    }

    /// The faces `charts` move, each resolved once with its moved sense,
    /// in `charts` order: [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)'s
    /// per-face preconditions. Pure.
    fn plan_recharts(&self, charts: &[Rechart<T>]) -> Result<Vec<MovedFace>, EulerOpError> {
        let mut faces: Vec<MovedFace> = Vec::new();
        let mut seen: SecondaryMap<FaceKey, ()> = SecondaryMap::new();
        for (index, chart) in charts.iter().enumerate() {
            for wearer in &chart.faces {
                let face = wearer.face;
                let face_data = lookup(&self.faces, face, EntityId::Face, Arg("charts"))?;
                if seen.insert(face, ()).is_some() {
                    return Err(EulerOpError::FaceMovedTwice { face });
                }
                let old = face_data.surface;
                let resolved = self.resolve_face_surface(
                    &chart.wearer_surface(wearer.sense),
                    face,
                    (old, face_data.sense),
                    ParentSide::With,
                )?;
                faces.push(MovedFace {
                    face,
                    after: chart.slot(index),
                    old,
                    sense: resolved.sense,
                    on_parent_chart: resolved.on_parent_chart,
                });
            }
        }
        Ok(faces)
    }

    /// The surface `slot` stands for across a re-chart of `charts`.
    fn slot_surface<'a>(
        &'a self,
        charts: &'a [Rechart<T>],
        slot: Slot,
    ) -> Result<&'a Surface<T>, SurfaceMiss> {
        match slot {
            Slot::Minted(chart) => match charts.get(chart).map(|c| &c.surface) {
                Some(ChartSurface::New(surface)) => Ok(surface),
                Some(ChartSurface::Slot(slot)) => slot.described(),
                Some(ChartSurface::Shared(_)) | None => Err(SurfaceMiss::Stale),
            },
            Slot::Kept(k) => proven(&self.surfaces, k, GeomRef::Surface).described(),
        }
    }

    /// **Whether a moved boundary is vouched for on its new chart**: the
    /// one answer every re-chart door gives, returning the edges it does
    /// not vouch for, in the order `edges` hands them. `moved` answers,
    /// for a half (given its loop and face), the surface its face wears
    /// after the move, as [`Body::rechart_edges`] reads it; only the
    /// moving halves whose face `asked` takes are asked.
    ///
    /// A certified edge carries a certificate on the keys its
    /// description names — its samples lie on each within the band, its
    /// ends on its vertices — so a moving half lands vouched for where
    /// that description names the key its face wears after the move: a
    /// re-description the door writes (`reading`'s, read
    /// [`Spelling::Listed`]), else the stored one (read
    /// [`Spelling::Stored`]). A `New` key is one no description names.
    /// Where no key vouches, a [`Reading::Residuals`] door asks the
    /// edge's own residuals against a plane — its ends, then its
    /// interior certification samples — refusing
    /// [`EulerOpError::RechartOffBoundary`] /
    /// [`EulerOpError::RechartBoundaryEscalated`] on the first that is
    /// not on it. Onto a curved chart no residual is read (a curved
    /// chart's containment is
    /// `work/restfront/validate-tier3-curved-boundary-containment`'s)
    /// but of the edges that an act has read whole against it
    /// ([`Unlisted::keeping`]),
    /// and a [`Reading::Keys`] door has no band: such an edge is
    /// returned, since neither reading vouches for it.
    ///
    /// A side landing on a pending face is not asked:
    /// there is no chart to vouch on, and no description can name it.
    /// What carries no certificate is not asked by either reading:
    /// scaffold and null edges, and an empty loop's lone vertex. The
    /// door that later describes them names a chart and certifies them
    /// on it; tier 3 bans scaffolds, and tier 2 empty loops, at rest.
    /// Pure.
    fn unvouched(
        &self,
        edges: impl IntoIterator<Item = EdgeKey>,
        moved: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> Option<Slot>,
        asked: impl Fn(FaceKey) -> bool,
        reading: &Reading<'_, T>,
    ) -> Result<Vec<EdgeKey>, EulerOpError> {
        let mut out = Vec::new();
        for edge in edges {
            let data = self.proven_edge(edge);
            let (spelling, curve) = match reading.written(edge) {
                Some(curve) => (Spelling::Listed, Some(curve)),
                None => (Spelling::Stored, data.certified()),
            };
            let Some(curve) = curve else {
                continue;
            };
            let named = Named::of_description(curve.description());
            let sides = self.sides(edge, &moved);
            for side in sides.unnamed(named, spelling) {
                let face = sides.faces[side];
                if !asked(face) || self.slot_is_pending(sides.after[side]) {
                    continue;
                }
                let chart = match reading {
                    Reading::Residuals {
                        door,
                        band,
                        charts,
                        keeping,
                        ..
                    } => match self.slot_surface(charts, sides.after[side]) {
                        Ok(surface @ Surface::Plane { .. }) => Some((*door, surface, *band)),
                        Ok(surface) if keeping.contains(&edge) => Some((*door, surface, *band)),
                        _ => None,
                    },
                    Reading::Keys => None,
                };
                let Some((door, chart, band)) = chart else {
                    out.push(edge);
                    break;
                };
                // question-mark: not-a-search — unvouched reads every edge.
                self.edge_on_chart(door, edge, curve, (face, side), (chart, band))?;
            }
        }
        Ok(out)
    }

    /// Whether `slot` is pending, as `reading` knows the charts its door
    /// mints: a side landing there has no chart for a certificate to
    /// vouch on, so it is not asked. A describing door mints described
    /// charts only, and a keys-only door's minted chart is asked of its
    /// [`Landing`] instead.
    fn slot_is_pending(&self, slot: Slot) -> bool {
        match slot {
            Slot::Kept(key) => self.key_is_pending(key),
            Slot::Minted(_) => false,
        }
    }

    /// Whether `edge`, described by `curve`, lies on `chart` under
    /// `band`: its ends, in the order its half on `face` (`side` 0 for
    /// `he_plus`) runs them, then its interior certification samples
    /// ([`edge_sample_residuals`]) — tier 3's planar residual checks,
    /// asked of `face`'s boundary before it moves. Pure.
    fn edge_on_chart(
        &self,
        door: RechartDoor,
        edge: EdgeKey,
        curve: &EdgeCurve<T>,
        (face, side): (FaceKey, usize),
        (chart, band): (&Surface<T>, Band),
    ) -> Result<(), EulerOpError> {
        let on_chart = |residual: T, on: EntityId| match decide(
            AttachRead::RechartBoundary,
            Margin::of(residual),
            band,
        ) {
            Ok(Sign::Zero) => Ok(()),
            Ok(Sign::Positive | Sign::Negative) => {
                Err(EulerOpError::RechartOffBoundary { door, face, on })
            }
            Err(diag) => Err(EulerOpError::RechartBoundaryEscalated {
                door,
                face,
                on,
                diag: diag.erased(),
            }),
        };
        let mut ends = self.edge_ends(edge);
        if side == 1 {
            ends.reverse();
        }
        for (vertex, point) in ends {
            on_chart(
                geom_brep::implicit_residual(chart, point),
                EntityId::Vertex(vertex),
            )?;
        }
        for residual in edge_sample_residuals(curve, chart, 1..(geom_brep::CERT_SAMPLES - 1)) {
            on_chart(residual, EntityId::Edge(edge))?;
        }
        Ok(())
    }

    /// **The certified edges a re-chart touches**, in the order `edges`
    /// hands them: every one with a half `moved` answers for, given the
    /// half, its loop and its face, with the key that half's face wears
    /// after the move; a half it does not answer for stays on the key
    /// its face wears now. Scaffold and null edges, and an edge both of
    /// whose halves keep their keys, are skipped. Of those whose stored
    /// description is adjacency-coherent now, `stranded` holds those the move
    /// leaves incoherent, its keys read as `spelling` reads them. Read
    /// [`Spelling::Listed`], `carried` holds those it leaves coherent
    /// only through a key their moved face wore; read
    /// [`Spelling::Stored`], it is empty. Pure.
    fn rechart_edges(
        &self,
        edges: impl IntoIterator<Item = EdgeKey>,
        moved: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> Option<Slot>,
        spelling: Spelling,
    ) -> RechartEdges {
        let mut out = RechartEdges::default();
        for edge_key in edges {
            #[cfg(test)]
            RECHART_EDGE_VISITS.with(|n| n.set(n.get() + 1));
            let edge = self.proven_edge(edge_key);
            let named = Named::of(edge.curve());
            if matches!(named, Named::Nothing) {
                continue;
            }
            let sides = self.sides(edge_key, &moved);
            if sides.after == sides.before.map(Slot::Kept) {
                continue;
            }
            if !sides.coherent_before(named) {
                continue;
            }
            if !sides.coherent_after(named, spelling) {
                out.stranded.push((edge_key, sides));
            } else if spelling == Spelling::Listed
                && named.keys().any(|k| sides.repoint(k) != Slot::Kept(k))
            {
                out.carried.push((edge_key, sides));
            }
        }
        out
    }

    /// **The keys-only re-chart refusals, one home for every door that
    /// puts existing half-edges, or a chord it mints, on a face wearing
    /// another key**: [`Body::set_face_surface`](crate::construction::Construct::set_face_surface), [`Body::mef`](crate::construction::Construct::mef),
    /// [`Body::mfkrh`](crate::construction::Construct::mfkrh) and [`Body::ring_move`](crate::construction::Construct::ring_move), each with its siblings.
    ///
    /// The half-edges `moves` answers for (given each one's loop and
    /// face) land on a face wearing `landing`'s `after`, every other on
    /// the surface its face wears now; `old` is the key they leave. `edges` are the
    /// edges walked, as [`Body::rechart_edges`] walks them. A move that
    /// keeps `old` asks nothing. Otherwise the door refuses
    /// [`EulerOpError::RechartStrandsDescriptions`] where a description
    /// coherent now names no key either of its edge's faces wears after
    /// the move, then [`EulerOpError::RechartUnvouched`] where a
    /// certified edge lands on a chart it does not name
    /// ([`Body::unvouched`], read by keys alone) — or `chord`, the chord
    /// a minting door mints with one half on each side, does — unless
    /// `one_payload` (a certificate is a function of the payload it was
    /// taken on, and the move re-reads that payload), or the landing is
    /// pending ([`Landing::pending`]: a pending face has no chart for
    /// a certificate to vouch on, and
    /// no description can name it, so that side asks nothing). Scaffold
    /// and null edges carry no certificate: they neither strand nor
    /// vouch, and are not asked. `face` is the face the refusal names.
    /// Pure.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn vouch_move(
        &self,
        door: RechartDoor,
        face: FaceKey,
        landing: Landing,
        edges: impl IntoIterator<Item = EdgeKey>,
        moves: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> bool,
        one_payload: bool,
        chord: Option<&EdgeCurve<T>>,
    ) -> Result<(), EulerOpError> {
        let Landing {
            old,
            after,
            pending,
        } = landing;
        if after == Slot::Kept(old) || refusals_lifted() {
            return Ok(());
        }
        let edges: Vec<EdgeKey> = edges.into_iter().collect();
        let moved = |he, l, f| moves(he, l, f).then_some(after);
        let stranded = self
            .rechart_edges(edges.iter().copied(), moved, Spelling::Stored)
            .stranded;
        if !stranded.is_empty() {
            return Err(EulerOpError::RechartStrandsDescriptions {
                door,
                edges: stranded.into_iter().map(|(e, _)| e).collect(),
            });
        }
        if one_payload || pending {
            return Ok(());
        }
        let unvouched = self.unvouched(edges, moved, |_| true, &Reading::Keys)?;
        let chord_unvouched = chord.is_some_and(|curve| {
            Sides {
                before: [old, old],
                after: [Slot::Kept(old), after],
                faces: [face, face],
            }
            .unnamed(Named::of_description(curve.description()), Spelling::Stored)
            .next()
            .is_some()
        });
        if chord_unvouched || !unvouched.is_empty() {
            return Err(EulerOpError::RechartUnvouched {
                door,
                face,
                edges: unvouched,
                chord: chord_unvouched,
            });
        }
        Ok(())
    }

    /// **The describing kills' vouch** ([`Body::kef_describing`](crate::construction::Construct::kef_describing),
    /// [`Body::kfmrh_describing`](crate::construction::Construct::kfmrh_describing)): [`Body::vouch_move`]'s questions for
    /// a kill that moves the halves `moves` answers for onto `onto`,
    /// leaving `old`, asked with the re-descriptions it is handed
    /// certified under `tol`'s band. Returns each listed edge's certified
    /// curve on the keys its faces wear after the move, in list order.
    ///
    /// Per listed edge, in order: it resolves
    /// ([`BadArgument::Stale`](crate::euler::BadArgument::Stale)); it was
    /// not listed before ([`EulerOpError::DuplicateRedescription`]); it
    /// is one of `edges`, the edges the kill moves
    /// ([`EulerOpError::NotMovedEdge`]); it is not a null edge
    /// ([`EulerOpError::NoCarrierCurve`]); its description is
    /// adjacency-coherent once the move lands, a key the moving face
    /// wears now standing for `onto`
    /// ([`EulerOpError::DescriptionNotAdjacent`]); and, `tol` building
    /// a band ([`EulerOpError::Band`]), it certifies on the edge's own
    /// carrier and interval at its endpoints
    /// ([`EulerOpError::DescriptionUncertified`]). A kill re-describes; it
    /// does not move a carrier, so the stored carrier, interval and
    /// pcurve rows stand. Then no unlisted edge is stranded
    /// ([`EulerOpError::RechartUndescribed`], every one named, in
    /// `edges` order). Then, unless the move keeps its key, re-reads
    /// one payload (`one_payload`) or lands pending, each certified
    /// edge no description names on `onto` is asked as
    /// [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) asks one: on a plane, by
    /// residual ([`EulerOpError::RechartOffBoundary`] /
    /// [`EulerOpError::RechartBoundaryEscalated`]); on a curved chart,
    /// refused ([`EulerOpError::RechartUnvouched`]). Pure.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn vouch_described_move(
        &self,
        door: RechartDoor,
        face: FaceKey,
        (old, onto): (SurfaceKey, SurfaceKey),
        edges: &[EdgeKey],
        moves: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> bool,
        one_payload: bool,
        redescriptions: &[(EdgeKey, EdgeDescriptionSpec<T>)],
        tol: Tol,
    ) -> Result<Vec<(EdgeKey, EdgeCurve<T>)>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = || Band::linear(tol).map_err(EulerOpError::Band);
        let landing = self.landing_on(old, onto);
        let moved = |he, l, f| moves(he, l, f).then_some(landing.after);
        let mut written: Written<T> = Written::with_capacity(redescriptions.len());
        for (edge, description) in redescriptions {
            let edge = *edge;
            require_key(&self.edges, edge, EntityId::Edge, Arg("redescriptions"))?;
            if written.holds(edge) {
                return Err(EulerOpError::DuplicateRedescription { edge });
            }
            if !edges.contains(&edge) {
                return Err(EulerOpError::NotMovedEdge { door, edge });
            }
            let spec = self.restatement(edge, description.clone(), Arg("redescriptions"))?;
            let sides = self.sides(edge, moved);
            if !sides.coherent_after(Named::of_spec(description), Spelling::Listed) {
                return Err(EulerOpError::DescriptionNotAdjacent {
                    edge: EdgeSubject::Keyed(edge),
                });
            }
            let (p_start, p_end) = self.edge_endpoints(edge);
            let resolve = |k: SurfaceKey| self.slot_surface(&[], sides.repoint(k)).cloned();
            let carrier = spec.carrier.clone();
            let reach_read = crate::wedge_reach(
                self,
                crate::edge_faces(self, edge),
                &carrier,
                (spec.param_start, spec.param_end),
                band()?,
            );
            let reach = reach_read.bounds();
            let origin =
                crate::policy_lane::Origin::Kernels(crate::policy_lane::KernelSite::ReDescription);
            let kept = self
                .stored_curve_as(edge, Arg("redescriptions"))
                .ok()
                .map(geom_brep::Kept::of_edge);
            let curve = crate::policy_lane::attach(
                origin,
                spec,
                p_start,
                p_end,
                resolve,
                reach,
                band()?,
                None,
                kept.as_slice(),
            )
            .map_err(|error| EulerOpError::DescriptionUncertified {
                edge: EdgeSubject::Keyed(edge),
                error,
            })?;
            written.push((edge, sides, curve, StoredOver::Kept));
        }
        let keeps = landing.after == Slot::Kept(old) || refusals_lifted();
        if !keeps {
            let undescribed: Vec<EdgeKey> = self
                .rechart_edges(edges.iter().copied(), moved, Spelling::Stored)
                .stranded
                .into_iter()
                .map(|(e, _)| e)
                .filter(|&e| !written.holds(e))
                .collect();
            if !undescribed.is_empty() {
                return Err(EulerOpError::RechartUndescribed {
                    door,
                    edges: undescribed,
                });
            }
        }
        if !(keeps || one_payload || landing.pending) {
            let reading = Reading::Residuals {
                door,
                band: band()?,
                charts: &[],
                written: &written,
                keeping: &[],
            };
            let unvouched = self
                .unvouched(edges.iter().copied(), moved, |_| true, &reading)
                .map_err(|error| match error {
                    EulerOpError::RechartOffBoundary { door, on, .. } => {
                        EulerOpError::RechartOffBoundary { door, face, on }
                    }
                    EulerOpError::RechartBoundaryEscalated { door, on, diag, .. } => {
                        EulerOpError::RechartBoundaryEscalated {
                            door,
                            face,
                            on,
                            diag,
                        }
                    }
                    other => other,
                })?;
            if !unvouched.is_empty() {
                return Err(EulerOpError::RechartUnvouched {
                    door,
                    face,
                    edges: unvouched,
                    chord: false,
                });
            }
        }
        Ok(written
            .rows
            .into_iter()
            .map(|(edge, sides, curve, _)| {
                let Some(rekeyed) = curve.with_remapped_surfaces(|k| match sides.repoint(k) {
                    Slot::Kept(k) => Some(k),
                    Slot::Minted(_) => None,
                }) else {
                    unreachable!("a kill lands on a key the body holds, and mints no chart")
                };
                (edge, rekeyed)
            })
            .collect())
    }

    /// **The re-descriptions a kill's carry would give**: of `edges`,
    /// the edges a kill moving the halves `moves` answers for onto
    /// `onto` strands, each whose stored description is coherent once
    /// its keys on the moving face stand for `onto`, with that
    /// description restated there ([`Body::carried_redescriptions`]'s
    /// reading, for a kill). The stored kind travels; nothing is
    /// certified here. Pure.
    pub(crate) fn kill_carried_redescriptions(
        &self,
        (old, onto): (SurfaceKey, SurfaceKey),
        edges: &[EdgeKey],
        moves: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> bool,
    ) -> Vec<(EdgeKey, EdgeDescriptionSpec<T>)> {
        let after = Slot::Kept(onto);
        if after == Slot::Kept(old) {
            return Vec::new();
        }
        let moved = |he, l, f| moves(he, l, f).then_some(after);
        let RechartEdges { stranded, .. } =
            self.rechart_edges(edges.iter().copied(), moved, Spelling::Stored);
        let mut out = Vec::new();
        for (edge, sides) in stranded {
            let data = self.proven_edge(edge);
            let named = Named::of(data.curve());
            if sides.coherent_after(named, Spelling::Listed) {
                out.push((edge, self.carried_description(edge, sides, &[])));
            }
        }
        out
    }

    /// **Failure-injection scope** (test builds only: this crate's own
    /// tests, `test-support` and `sweep-testing`): runs `op` with
    /// [`EulerOpError::RechartStrandsDescriptions`] and
    /// [`EulerOpError::RechartUnvouched`] taken out, at every door that
    /// raises them ([`RechartDoor`]), so a door may leave edges
    /// described against a surface their faces no longer wear, or put a
    /// face's boundary on a chart no certified edge of it names. Every
    /// other precondition and every write is the real door's, the
    /// describing door's residual refusals
    /// ([`EulerOpError::RechartOffBoundary`]) included.
    ///
    /// It is for a row that builds such a body on purpose, and only
    /// there. Every call carries a one-line `// Lifts` comment naming
    /// the refusal it takes out and why that state is the row's
    /// premise.
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    #[doc(hidden)]
    // pcurve-posture: Neither — a failure-injection scope that writes nothing itself: every door
    // its closure calls holds its own posture
    // tier1: survives — a setter declaring the tier-1 postcondition: a failure-injection scope that
    // writes nothing itself: every door its closure calls declares its own postcondition
    pub fn lifting_rechart_refusals_for_tests<R>(&mut self, op: impl FnOnce(&mut Self) -> R) -> R {
        struct Restore(bool);
        impl Drop for Restore {
            fn drop(&mut self) {
                LIFTED.with(|lifted| lifted.set(self.0));
            }
        }
        let _restore = Restore(LIFTED.with(|lifted| lifted.replace(true)));
        op(self)
    }

    /// `edge`'s stored description restated on the charts its moved
    /// faces go to, as [`Body::carried_redescriptions`] lists it. A
    /// chart image is stated in its chart's coordinates, so it is left
    /// to be re-derived on a chart whose payload is not the old one's.
    fn carried_description(
        &self,
        edge: EdgeKey,
        sides: Sides,
        charts: &[Rechart<T>],
    ) -> EdgeDescriptionSpec<T> {
        let data = self.proven_edge(edge);
        let Some(certified) = data.certified() else {
            unreachable!(
                "{edge:?} is carried, and `rechart_edges` carries only a certified edge \
                 (it skips scaffold and null edges)"
            )
        };
        let mut description = certified.restated_description();
        if let geom_brep::EdgeDescriptionSpec::Chart { surface, image, .. } = &mut description {
            let same = match sides.repoint(*surface) {
                Slot::Kept(k) => self.same_chart(*surface, k),
                Slot::Minted(chart) => charts.get(chart).is_some_and(|c| {
                    self.same_chart_spec(*surface, &c.wearer_surface(geom_brep::FaceSense::ALONG))
                }),
            };
            if !same {
                *image = None;
            }
        }
        description
    }

    /// `edge`'s two faces (`he_plus`'s, then `he_minus`'s) across a
    /// re-chart: the surface each wears now, and the one it wears once
    /// `moved` has moved it.
    /// `edge` is one the caller resolved.
    fn sides(
        &self,
        edge: EdgeKey,
        moved: impl Fn(HalfEdgeKey, LoopKey, FaceKey) -> Option<Slot>,
    ) -> Sides {
        let edge_data = proven(&self.edges, edge, EntityId::Edge);
        let walked = crate::readback::edge_sides_of(self, edge, edge_data);
        let side = |side: crate::readback::EdgeSide| {
            let r#loop = proven(&self.half_edges, side.half_edge, EntityId::HalfEdge).parent_loop;
            (
                side.surface,
                moved(side.half_edge, r#loop, side.face).unwrap_or(Slot::Kept(side.surface)),
                side.face,
            )
        };
        let (plus, plus_after, plus_face) = side(walked.plus);
        let (minus, minus_after, minus_face) = side(walked.minus);
        Sides {
            before: [plus, minus],
            after: [plus_after, minus_after],
            faces: [plus_face, minus_face],
        }
    }

    /// `edge`'s two endpoint points, `he_plus` forward order — the
    /// points every attach door certifies a description against.
    /// `edge` is one the caller resolved.
    pub(crate) fn edge_endpoints(&self, edge: EdgeKey) -> (Point3<T>, Point3<T>) {
        let [(_, start), (_, end)] = self.edge_ends(edge);
        (start, end)
    }

    /// `edge`'s two end vertices and their points, `he_plus` forward
    /// order. `edge` is one the caller resolved.
    fn edge_ends(&self, edge: EdgeKey) -> [(VertexKey, Point3<T>); 2] {
        let (start, end) = crate::query::edge_ends(self, edge);
        let he_plus = proven(&self.edges, edge, EntityId::Edge).he_plus;
        let next = proven(&self.half_edges, he_plus, EntityId::HalfEdge).next;
        let point = |v, he| self.linked_vertex_point(v, EntityId::HalfEdge(he), "start");
        [(start, point(start, he_plus)), (end, point(end, next))]
    }

    /// The door [`Construct::set_face_sense`](crate::construction::Construct::set_face_sense) forwards to;
    /// documented there.
    // pcurve-posture: Transfers — writes the sense bit; where the flip changes the side of a chart
    // with a singular set (`Body::sides_agree`) the face's rows state its turns on the other side,
    // and are dropped for a band door to mint again; on any other chart they stand
    // tier1: survives — writes fields tier 1 does not constrain: writes one `bool`, and drops the
    // face's pcurve rows where the flip changes the side they state; sense and row coherence are
    // tier 3's
    pub(crate) fn set_face_sense(
        &mut self,
        face: FaceKey,
        sense: geom_brep::FaceSense,
    ) -> Result<(), EulerOpError> {
        let f = self
            .get_face(face)
            .ok_or_else(|| Arg("face").miss(EntityId::Face(face)))?;
        // A joint on the chart's singular set stores the turn on the
        // face's side, and which joints those are is a band's decision:
        // a flipped face's rows are about the other side, and go as rows
        // about another chart go ([`Body::drop_rows`]).
        if !self.sides_agree(f.surface, f.sense, sense) {
            let halves: Vec<_> = self
                .proven_face(face)
                .cycles()
                .flat_map(|(_, cycle)| cycle)
                .collect();
            self.drop_rows(halves);
        }
        if let Some(f) = self.get_face_mut(face) {
            f.sense = sense;
        }
        Ok(())
    }

    /// The door [`Construct::set_edge_curve`](crate::construction::Construct::set_edge_curve) forwards to;
    /// documented there.
    // pcurve-posture: Completes — a carrier swap is NOT the surface setter's case: neither the
    // row's key nor its chart moves, and pass 2 re-derives each row's agreement from the edge's
    // current carrier. Every description of a CERTIFIED edge re-mints the faces its halves are on,
    // since its rows are stated over the carrier and interval it replaces. A NULL edge's first
    // description is where its halves' rows can first be derived. On a face the halves are on whose
    // only gaps a null edge holds open, every loop no other null edge holds open is re-minted, and
    // on one no null edge is left on, every loop is. Where nothing is re-minted the halves' own rows
    // go (`pcurves/staleness_posture.rs`, `Completes`)
    // tier1: survives — a setter declaring the tier-1 postcondition: declares the tier-1
    // postcondition directly (a curve swap can orphan a key), on `set_face_surface`'s terms
    pub(crate) fn set_edge_curve(
        &mut self,
        edge: EdgeKey,
        curve: EdgeCurveSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        Describing::of(self).set_edge_curve(edge, curve, tol)
    }

    /// The door [`Construct::restate_stored_edge`](crate::construction::Construct::restate_stored_edge) forwards to;
    /// documented there.
    // pcurve-posture: Completes — `describe_at_rest`'s write: `set_edge_curve` with the edge's own
    // carrier and interval put back verbatim, so its rows stand where they are not re-minted
    // tier1: survives — a setter declaring the tier-1 postcondition: writes through
    // `set_edge_curve`'s certifying path (the same body, asserting) with the edge's own stored
    // carrier and interval and only the DESCRIPTION the caller's; the curve swap and pcurve rows
    // are that path's, so is the tier-1 sweep after them
    pub(crate) fn restate_stored_edge(
        &mut self,
        edge: EdgeKey,
        description: EdgeDescriptionSpec<T>,
        tol: Tol,
    ) -> Result<CurveKey, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        Describing::of(self).restate_edge(
            crate::policy_lane::KernelSite::StoredRestatement,
            edge,
            description,
            tol,
        )
    }

    /// `edge`'s stored carrier and interval, verbatim, under
    /// `description`: what a restatement certifies.
    ///
    /// # Errors
    ///
    /// [`BadArgument::Stale`](crate::euler::BadArgument::Stale) (as
    /// `arg`) if `edge` does not resolve;
    /// [`EulerOpError::NoCarrierCurve`] on an edge with no certified
    /// curve.
    pub(crate) fn restatement(
        &self,
        edge: EdgeKey,
        description: EdgeDescriptionSpec<T>,
        arg: Arg,
    ) -> Result<EdgeCurveSpec<T>, EulerOpError> {
        Ok(self.stored_curve_as(edge, arg)?.restated_as(description))
    }

    /// The door [`Construct::describe_at_rest`](crate::construction::Construct::describe_at_rest) forwards to;
    /// documented there.
    // pcurve-posture: Completes — `set_edge_curve` with the edge's own carrier and interval put
    // back verbatim, which re-mints the faces the edge's halves are on as any certified description
    // does, and keeps its rows on a face it does not
    // tier1: survives — a setter declaring the tier-1 postcondition: reads the edge's own certified
    // curve and writes it back through `set_edge_curve` (asserting) with only the DESCRIPTION
    // changed — carrier, interval and endpoints verbatim
    pub(crate) fn describe_at_rest(&mut self, edge: EdgeKey, tol: Tol) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        let data = lookup(&self.edges, edge, EntityId::Edge, Arg("edge"))?;
        let sides = crate::readback::edge_sides_of(self, edge, data);
        let (s_plus, s_minus) = sides.surfaces();
        let restated = self.stored_curve(edge)?.restated_spec();
        let rest = crate::rest_locus([s_plus, s_minus]);
        let spec = match (&restated.description, rest) {
            (&EdgeDescriptionSpec::Scaffold(mc), geom_brep::RestLocus::Pair(pair)) => {
                let description = Self::reask_on(
                    &FacePoints::of(self),
                    pair,
                    [sides.plus.face, sides.minus.face],
                    &restated.carrier,
                    (restated.param_start, restated.param_end),
                    Some(mc),
                    band,
                )
                .map_err(|refusal| match refusal {
                    geom_brep::PairRefusal::Mixed(stations) => {
                        EulerOpError::RestJoinMixed { edge, stations }
                    }
                    geom_brep::PairRefusal::InBand(escalation) => EulerOpError::RestJoinUndecided {
                        edge,
                        diag: escalation.diag(),
                    },
                })?;
                EdgeCurveSpec {
                    description,
                    ..restated
                }
            }
            (_, rest) => restated.at_rest(rest),
        };
        Describing::of(self).restate_edge(
            crate::policy_lane::KernelSite::AtRest,
            edge,
            spec.description,
            tol,
        )?;
        Ok(())
    }

    /// **The must-carry rule asked again over a pair of the surfaces of
    /// `points`' body** ([`geom_brep::reask_pair`]), over `carrier` on
    /// `interval` between `faces`, which lever its wedge
    /// ([`fn@crate::wedge_reach`]), `declared` riding an under-determined
    /// answer: the one
    /// call shape every door that re-asks a pair on a body goes through
    /// (the offset doors, whose moved surfaces are not yet the body's,
    /// call [`geom_brep::reask_pair`] itself, the same shape).
    ///
    /// The pair's keys are links of a description the body holds, so a
    /// key that does not resolve is a torn body, not a refusal.
    ///
    /// # Errors
    ///
    /// [`geom_brep::PairRefusal`] on an in-band or mixed verdict.
    pub(crate) fn reask_on(
        points: &FacePoints<'_, T>,
        pair: geom_brep::SurfacePair,
        faces: [FaceKey; 2],
        carrier: &geom::Curve3<T>,
        interval: (T, T),
        declared: Option<geom_brep::MappedCurve<T>>,
        band: Band,
    ) -> Result<EdgeDescriptionSpec<T>, geom_brep::PairRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let body = points.body();
        // A certified description names described surfaces only: the
        // certification door refuses a pending key.
        let surface = |k: SurfaceKey| {
            let Some(Ok(s)) = body.surfaces.get(k).map(SurfaceSlot::described) else {
                unreachable!("{k:?} is a described surface a description this body holds names")
            };
            (k, s)
        };
        let [ka, kb] = pair.keys();
        geom_brep::reask_pair(
            [surface(ka), surface(kb)],
            carrier,
            interval,
            points.wedge_reach(faces, carrier, interval, band).bounds(),
            declared,
            band,
        )
    }

    /// **A chart image `edge` keeps, re-asked the must-carry rule** over
    /// `carrier` on `interval`, between the surfaces of the edge's two
    /// faces, levered at their reach ([`fn@crate::wedge_reach`],
    /// [`geom_brep::reask_chart`]): `Some` is the intrinsic
    /// description the rule now demands, `None` keeps the image. The
    /// call every door that keeps a chart image over a changed extent
    /// makes, beside [`Body::reask_on`] for a pair.
    ///
    /// # Errors
    ///
    /// [`geom_brep::PairRefusal`] on an in-band or mixed verdict.
    pub(crate) fn reask_chart_on(
        points: &FacePoints<'_, T>,
        edge: EdgeKey,
        carrier: &geom::Curve3<T>,
        interval: (T, T),
        band: Band,
    ) -> Result<Option<EdgeDescriptionSpec<T>>, geom_brep::PairRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let body = points.body();
        let sides = crate::readback::edge_sides_of(
            body,
            edge,
            crate::live::proven(&body.edges, edge, EntityId::Edge),
        );
        let (ka, kb) = sides.surfaces();
        // A pending face has no implicit form for the must-carry rule to
        // read, so the image is kept, as beside a spline chart.
        let surface = |k: SurfaceKey| match body.surfaces.get(k) {
            Some(slot) => slot.described().ok().map(|s| (k, s)),
            None => unreachable!("{k:?} is the surface of a face this body holds"),
        };
        let (Some(a), Some(b)) = (surface(ka), surface(kb)) else {
            return Ok(None);
        };
        let (fa, fb) = sides.faces();
        let reach_read = points.wedge_reach([fa, fb], carrier, interval, band);
        let reach = reach_read.bounds();
        geom_brep::reask_chart([a, b], carrier, interval, reach, band)
    }

    /// Every wrap edge the at-rest reading ([`Named::adjacent_at_rest`])
    /// refuses and would accept without the flag — one a cut has parted
    /// onto two faces — re-described where it rests: the same image in
    /// the chart it names, without the wrap flag.
    pub(crate) fn rest_parted_wrap_edges(&mut self, tol: Tol) -> Result<(), EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        let parted: Vec<(EdgeKey, EdgeDescriptionSpec<T>)> = self
            .edge_views()
            .filter_map(|view| {
                let (edge, e) = (view.key(), view.record());
                let c = view.certified()?;
                let geom_brep::EdgeDescription::Chart(ch) = c.description() else {
                    return None;
                };
                let sides = crate::readback::edge_sides_of(self, edge, e);
                let unwrapped = Named::Chart {
                    surface: ch.surface,
                    wrap: false,
                };
                if !ch.wrap
                    || Named::of_description(c.description()).adjacent_at_rest(sides)
                    || !unwrapped.adjacent_at_rest(sides)
                {
                    return None;
                }
                let mut description = c.restated_description();
                if let EdgeDescriptionSpec::Chart { ref mut wrap, .. } = description {
                    *wrap = false;
                }
                Some((edge, description))
            })
            .collect();
        let mut pass = Describing::of(self);
        for (edge, description) in parted {
            pass.restate_edge(
                crate::policy_lane::KernelSite::PartedWrap,
                edge,
                description,
                tol,
            )?;
        }
        Ok(())
    }

    /// **The rows a description writes**, decided before its door
    /// mutates: one plan per face the halves of an edge in `described`
    /// are on that the description re-mints
    /// ([`Body::description_remints`]), for
    /// [`crate::pcurves::apply_site_rows`]. `described` is every edge the
    /// door describes, with the curve it installs; `merged` is the vertex
    /// the door kills with the one that takes its half-edges, so each joint
    /// is decided where the door leaves it; `rewired` reads every
    /// loop the door's own surgery rewires, as the door leaves it (none
    /// for [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve), whose description moves no key; the
    /// loops the kill unsplices for [`Body::kev_describing`](crate::construction::Construct::kev_describing)), and runs
    /// only where a face is re-minted. Every other loop is read as found.
    /// Every edge in `described` is one the caller resolved.
    ///
    /// Empty unless a face is re-minted: every face of a null edge
    /// ([`crate::CurveGeom::NoCarrier`]), whose description is the
    /// first door that can derive its halves' rows, and every face of a
    /// certified one off a spline chart, whose rows are stated over the
    /// carrier and interval the description replaces.
    /// On each face their halves are on that the site mint selects it
    /// walks every loop, through the Euler operators' site mint
    /// ([`Body::plan_site_mint`]), each half of a described edge under
    /// the curve the door installs, and on each loop no null edge runs
    /// through after the door mints what is missing, those halves' rows
    /// among it. It plans nothing for a face it finds half-minted, nor
    /// for one on a spline chart: a null edge holds it open, and a
    /// certified edge's face is where the closed-form lane does not
    /// reach. What becomes of the described halves' own rows there is
    /// the `Completes` posture's (`pcurves/staleness_posture.rs`).
    ///
    /// # Errors
    ///
    /// What `rewired` raises; [`EulerOpError::Band`] where `tol` builds
    /// no band; [`EulerOpError::PcurveMint`] naming the face a half-edge of which
    /// did not resolve.
    pub(crate) fn description_rows(
        &self,
        described: &[(EdgeKey, &EdgeCurve<T>)],
        merged: Option<crate::pcurves::MergedVertex>,
        rewired: impl FnOnce(&Self) -> Result<Vec<(LoopKey, Vec<HalfEdgeKey>)>, EulerOpError>,
        tol: Tol,
    ) -> Result<Vec<SiteRows<T>>, EulerOpError> {
        let mut halves: Vec<HalfEdgeKey> = Vec::with_capacity(2 * described.len());
        let mut touched: Vec<LoopKey> = Vec::new();
        for &(edge, _) in described {
            let edge_data = proven(&self.edges, edge, EntityId::Edge);
            let pair = [
                (edge_data.he_plus, "he_plus"),
                (edge_data.he_minus, "he_minus"),
            ];
            halves.extend(pair.map(|(he, _)| he));
            for (he, field) in pair {
                let he_data = linked(
                    &self.half_edges,
                    he,
                    EntityId::HalfEdge,
                    EntityId::Edge(edge),
                    field,
                );
                let face = crate::pcurves::half_edge_face(self, he).key();
                if self.description_remints(edge, face) {
                    touched.push(he_data.parent_loop);
                }
            }
        }
        if touched.is_empty() {
            return Ok(Vec::new());
        }
        let rewired = rewired(self)?;
        let site_half = |h: HalfEdgeKey| {
            if halves.contains(&h) {
                SiteHalf::Described(h)
            } else {
                SiteHalf::Existing(h)
            }
        };
        self.plan_site_mint(
            &touched,
            |body, minted| {
                Ok(minted
                    .iter()
                    .map(|(face, from)| {
                        let every_loop: Vec<(LoopKey, Vec<SiteHalf>)> = from
                            .rows
                            .loops
                            .iter()
                            .map(|(lk, cycle)| {
                                let cycle = match rewired.iter().find(|(k, _)| k == lk) {
                                    Some((_, after)) => after.as_slice(),
                                    None => cycle.as_slice(),
                                };
                                (*lk, cycle.iter().copied().map(site_half).collect())
                            })
                            .collect();
                        body.site_face(*face, &every_loop, None)
                    })
                    .collect())
            },
            SiteCarriers::Described {
                curves: described,
                merged,
            },
            tol,
        )
    }

    /// Whether [`Body::description_rows`] plans `face` for `edge`: one
    /// of `edge`'s halves is on it, and it is off a spline or pending chart unless
    /// `edge` has no carrier. The one home of that decision: the
    /// description plans a half's face by it, and
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing)'s released-loop plan leaves such a face
    /// to the description's. `edge` and `face` are ones the caller
    /// resolved.
    pub(crate) fn description_remints(&self, edge: EdgeKey, face: FaceKey) -> bool {
        let edge_data = self.proven_edge(edge);
        let null = edge_data.curve().has_no_carrier();
        [edge_data.record().he_plus, edge_data.record().he_minus]
            .into_iter()
            .any(|h| {
                crate::pcurves::half_edge_face(self, h).key() == face
                    && (null || !self.face_on_spline_chart(face))
            })
    }

    /// Whether `face`'s chart is a spline one or still pending, where the
    /// site mint's closed-form lane does not reach. `face` is one the
    /// caller resolved.
    fn face_on_spline_chart(&self, face: FaceKey) -> bool {
        let view = self.proven_face(face);
        view.surface().map_or(true, |s| s.spline_chart().is_some())
    }

    /// The mutation half of every door that re-describes an existing
    /// edge ([`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) and its lane twin,
    /// [`Body::kev_describing`](crate::construction::Construct::kev_describing)'s re-described members): insert the
    /// certified curve, point `edge` at it, dispose of the rows stated
    /// over the curve it replaced as `rows` says, and reap that curve iff
    /// orphaned. Returns the new key.
    ///
    /// A door that relinks a loop `edge` is on does so before this, and
    /// one whose plan mints rows for `edge` writes them after it
    /// ([`crate::pcurves::apply_site_rows`]).
    ///
    /// Infallible on the caller's proof that `edge` resolved in its
    /// plan phase and that nothing between that plan and this write
    /// removes it.
    pub(crate) fn replace_edge_curve(
        &mut self,
        edge: EdgeKey,
        certified: EdgeCurve<T>,
        rows: StoredOver,
    ) -> CurveKey {
        let (new, old) = self.swap_edge_curve(edge, certified, rows);
        self.remove_curve_if_orphaned(old);
        new
    }

    /// [`Body::replace_edge_curve`] without the reap: inserts the
    /// curve, points `edge` at it, and returns `(new, old)` for a
    /// batched orphan pass ([`Body::release_curve`]) to reap.
    ///
    /// Under [`StoredOver::Replaced`] it drops `edge`'s own rows on every
    /// face, which is the `Completes` posture's rule
    /// (`pcurves/staleness_posture.rs`) where no site mint writes after
    /// it. A null edge's first description stores no image to drop, and the elements beside it
    /// were read across the point it was
    /// ([`Body::mev_null`](crate::construction::Construct::mev_null)): with
    /// an extent it has other joints, so they go too.
    fn swap_edge_curve(
        &mut self,
        edge: EdgeKey,
        certified: EdgeCurve<T>,
        rows: StoredOver,
    ) -> (CurveKey, CurveKey) {
        let new = self.add_curve(certified);
        let Some(e) = self.get_edge_mut(edge) else {
            unreachable!(
                "replace_edge_curve: the caller's plan phase resolved `edge`, and nothing \
                 between that plan and this write removes it"
            )
        };
        let old = core::mem::replace(&mut e.curve, new);
        let halves = [(e.he_plus, "he_plus"), (e.he_minus, "he_minus")];
        match rows {
            StoredOver::Kept => {}
            StoredOver::Replaced => {
                for (he, field) in halves {
                    let holder = EntityId::Edge(edge);
                    let next = linked(&self.half_edges, he, EntityId::HalfEdge, holder, field).next;
                    self.drop_rows([he]);
                    self.write_joint(next, None);
                }
            }
        }
        (new, old)
    }

    /// [`require_description_adjacent`] for a spec about to describe
    /// `edge`, against the surfaces its two faces wear now. Pure — the
    /// plan-phase half of every door that re-describes an existing
    /// edge. `edge` is one the caller resolved.
    ///
    /// # Errors
    ///
    /// [`EulerOpError::DescriptionNotAdjacent`] when the description
    /// names surfaces that are not the edge's.
    pub(crate) fn check_description_adjacent(
        &self,
        edge: EdgeKey,
        description: &geom_brep::EdgeDescriptionSpec<T>,
    ) -> Result<(), EulerOpError> {
        let data = proven(&self.edges, edge, EntityId::Edge);
        let (plus, minus) = crate::readback::edge_sides_of(self, edge, data).surfaces();
        require_description_adjacent(
            EdgeSubject::Keyed(edge),
            description,
            [plus, minus].map(Slot::Kept),
        )
    }

    /// Whether `edge`'s STORED description is adjacency-coherent with
    /// the two faces it lies between at rest ([`Named::adjacent_at_rest`],
    /// tier 3's `DescriptionNotAdjacent`). Exact: it compares keys and
    /// reads no coordinate.
    ///
    /// `edge` is one the caller resolved.
    ///
    /// # Panics
    ///
    /// If `edge` or a record it links to does not resolve.
    pub(crate) fn stored_description_adjacent(&self, edge: EdgeKey) -> bool {
        let data = self.proven_edge(edge);
        let stored = data.curve();
        Named::of(stored).adjacent_at_rest(crate::readback::edge_sides_of(
            self,
            edge,
            data.record(),
        ))
    }
}

/// **An edge's residuals against `surface` at its certification
/// samples `at`** ([`geom_brep::sample_param`] over its certified
/// interval; [`geom_brep::implicit_residual`], a plane's offset on a
/// plane): the one spelling of the residual reading the re-chart's
/// planar boundary check takes of an unvouched side (its interior
/// samples) and the one-record class reading takes of a cell
/// (`crate::one_record`'s `worst_cell`, every sample, as the edge
/// certificate's per-sample check reads a carried edge's carrier).
pub(crate) fn edge_sample_residuals<'a, T: Decide>(
    curve: &'a EdgeCurve<T>,
    surface: &'a Surface<T>,
    at: core::ops::Range<u32>,
) -> impl Iterator<Item = T> + 'a {
    at.map(move |i| {
        geom_brep::implicit_residual(surface, curve.carrier().eval(curve.sample_param(i)))
    })
}

/// The **description-adjacency coherence** check (module docs), one
/// home for [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) and the minting doors that take a
/// caller's description ([`Body::mef`](crate::construction::Construct::mef)): the write gate's surface-only
/// reading ([`Named::adjacent_by_surfaces`]), not the at-rest one.
/// `faces` are the surfaces the edge's two faces wear, `he_plus`'s
/// first; `edge` is the edge the refusal names. Pure.
///
/// # Errors
///
/// [`EulerOpError::DescriptionNotAdjacent`] when the description names
/// surfaces that are not `faces`.
pub(crate) fn require_description_adjacent<T: Real>(
    edge: EdgeSubject,
    description: &geom_brep::EdgeDescriptionSpec<T>,
    faces: [Slot; 2],
) -> Result<(), EulerOpError> {
    if Named::of_spec(description).adjacent_by_surfaces(faces, Slot::Kept) {
        Ok(())
    } else {
        Err(EulerOpError::DescriptionNotAdjacent { edge })
    }
}

/// Whether an edge described again keeps the carrier and interval its
/// stored pcurve rows are stated over: what a write is told of
/// a [`Redescription`], or of a door that takes one kind alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StoredOver {
    /// The door reads both off the edge
    /// ([`EdgeCurve::restated_as`]): its rows stand.
    Kept,
    /// The door takes a curve, whatever numbers it has: its rows go.
    Replaced,
}

/// What a re-chart's listing says of one edge
/// ([`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)):
/// that it keeps the curve it is stored with and is described anew, or
/// that it takes another. The listing says which, where it is written,
/// and the door asks no scalar whether two curves are one: some answer
/// `false` of any two ([`Real::same_value`]), and the rows a re-chart
/// keeps would differ between them.
///
/// The other describing doors make the same distinction by what they
/// take: `set_edge_curve` and `kev_describing` a curve,
/// `restate_stored_edge` and `describe_at_rest` a description alone.
#[derive(Clone, Debug)]
pub enum Redescription<T: Real> {
    /// The edge keeps its stored carrier and interval, under this
    /// description. The door reads the curve off the edge, so this
    /// cannot be said of an edge that is given another. Its rows stand
    /// on the faces that keep their chart.
    KeepsCurve(EdgeDescriptionSpec<T>),
    /// The edge takes this curve. Its rows go on both its faces,
    /// whatever numbers the curve has.
    TakesCurve(EdgeCurveSpec<T>),
}

impl<T: Real> Redescription<T> {
    /// A list that keeps every curve
    /// ([`Body::carried_redescriptions`]' descriptions, listed).
    pub fn keeping_curves(
        descriptions: impl IntoIterator<Item = (EdgeKey, EdgeDescriptionSpec<T>)>,
    ) -> Vec<(EdgeKey, Self)> {
        descriptions
            .into_iter()
            .map(|(edge, description)| (edge, Self::KeepsCurve(description)))
            .collect()
    }
}

/// One chart [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) moves faces onto,
/// and the faces that move onto it — never none, since a chart no face
/// wears would be a surface nothing references.
#[derive(Clone, Debug)]
pub struct Rechart<T: Real> {
    surface: ChartSurface<T>,
    /// Non-empty: every constructor takes the first face.
    faces: Vec<Wearer>,
}

impl<T: Real> Rechart<T> {
    /// `face` onto a chart minted fresh from `surface`
    /// ([`FaceSurface::New`]'s), stating `sense`, its material side
    /// against the chart's normal.
    #[must_use]
    pub fn new(surface: Surface<T>, face: FaceKey, sense: geom_brep::FaceSense) -> Self {
        Self {
            surface: ChartSurface::New(surface),
            faces: vec![Wearer { face, sense }],
        }
    }

    /// `face` onto a chart minted as `slot`, which its own door made
    /// ([`SurfaceSlot`]): the re-chart an approximating surface takes,
    /// with its certificate. A [`Rechart::new`] on one is refused in the
    /// plan phase ([`crate::EulerOpError::ApproxUncertified`]).
    #[must_use]
    pub fn of_slot(slot: SurfaceSlot<T>, face: FaceKey, sense: geom_brep::FaceSense) -> Self {
        Self {
            surface: ChartSurface::Slot(slot),
            faces: vec![Wearer { face, sense }],
        }
    }

    /// `face` onto the surface the body already holds at `key`
    /// ([`FaceSurface::Shared`]'s), stating `sense` against its normal.
    #[must_use]
    pub fn shared(key: SurfaceKey, face: FaceKey, sense: geom_brep::FaceSense) -> Self {
        Self {
            surface: ChartSurface::Shared(key),
            faces: vec![Wearer { face, sense }],
        }
    }

    /// `face` onto this chart too, stating `sense` against its normal.
    #[must_use]
    pub fn with(mut self, face: FaceKey, sense: geom_brep::FaceSense) -> Self {
        self.faces.push(Wearer { face, sense });
        self
    }

    /// The [`FaceSurface`] a face stating `sense` takes onto this chart.
    fn wearer_surface(&self, sense: geom_brep::FaceSense) -> FaceSurface<T> {
        match &self.surface {
            ChartSurface::New(surface) => FaceSurface::New {
                surface: surface.clone(),
                sense,
            },
            ChartSurface::Slot(slot) => FaceSurface::Slot {
                slot: slot.clone(),
                sense,
            },
            ChartSurface::Shared(key) => FaceSurface::Shared { key: *key, sense },
        }
    }

    /// The surface a face moved onto this chart wears, this being the
    /// chart at `index` in the call's list.
    fn slot(&self, index: usize) -> Slot {
        match self.surface {
            ChartSurface::New(_) | ChartSurface::Slot(_) => Slot::Minted(index),
            ChartSurface::Shared(key) => Slot::Kept(key),
        }
    }
}

#[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
thread_local! {
    /// Whether [`Body::lifting_rechart_refusals_for_tests`] is running
    /// on this thread.
    static LIFTED: core::cell::Cell<bool> = const { core::cell::Cell::new(false) };
}

/// Whether the keys-only re-chart refusals are taken out
/// ([`Body::lifting_rechart_refusals_for_tests`]); never outside a test
/// build.
fn refusals_lifted() -> bool {
    #[cfg(any(test, feature = "test-support", feature = "sweep-testing"))]
    {
        LIFTED.with(core::cell::Cell::get)
    }
    #[cfg(not(any(test, feature = "test-support", feature = "sweep-testing")))]
    {
        false
    }
}

/// How a door reads whether a moved boundary lies on its new chart
/// ([`Body::unvouched`]).
enum Reading<'a, T: Real> {
    /// By the keys the boundary's descriptions name: a door with no band.
    Keys,
    /// By key, and where no key vouches, by residual against a plane,
    /// or against any chart for an edge of `keeping`, under `band`: [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing), with the
    /// charts it moves faces onto and the re-descriptions it writes.
    Residuals {
        door: RechartDoor,
        band: Band,
        charts: &'a [Rechart<T>],
        written: &'a Written<T>,
        /// [`Unlisted::keeping`].
        keeping: &'a [EdgeKey],
    },
}

impl<T: Real> Reading<'_, T> {
    /// The re-description the door writes for `edge`, none for a
    /// keys-only door.
    fn written(&self, edge: EdgeKey) -> Option<&EdgeCurve<T>> {
        match self {
            Self::Keys => None,
            Self::Residuals { written, .. } => written.curve(edge),
        }
    }
}

/// A describing door's certified re-descriptions, in list order, each
/// with what its listing says of the edge's rows, and with
/// each edge's position: a listed edge is found by key, not by a walk
/// of the list.
struct Written<T: Real> {
    rows: Vec<(EdgeKey, Sides, EdgeCurve<T>, StoredOver)>,
    at: std::collections::BTreeMap<EdgeKey, usize>,
}

impl<T: Real> Written<T> {
    fn with_capacity(n: usize) -> Self {
        Self {
            rows: Vec::with_capacity(n),
            at: std::collections::BTreeMap::new(),
        }
    }

    fn holds(&self, edge: EdgeKey) -> bool {
        self.at.contains_key(&edge)
    }

    fn curve(&self, edge: EdgeKey) -> Option<&EdgeCurve<T>> {
        self.at.get(&edge).map(|&i| &self.rows[i].2)
    }

    fn push(&mut self, row: (EdgeKey, Sides, EdgeCurve<T>, StoredOver)) {
        self.at.insert(row.0, self.rows.len());
        self.rows.push(row);
    }
}

/// **`spec` with each surface key `map`ped**, everything it states of a
/// surface following that surface's key, whichever way the new keys sort.
pub(crate) fn rekeyed<T: Real>(
    spec: EdgeDescriptionSpec<T>,
    map: impl Fn(SurfaceKey) -> SurfaceKey,
) -> EdgeDescriptionSpec<T> {
    match spec {
        EdgeDescriptionSpec::Intersection { pair, selector } => {
            let (pair, selector) = selector.remapped_total(pair, map);
            EdgeDescriptionSpec::Intersection { pair, selector }
        }
        EdgeDescriptionSpec::TangentIntersection { pair, witness } => {
            EdgeDescriptionSpec::TangentIntersection {
                pair: pair.map(map),
                witness,
            }
        }
        EdgeDescriptionSpec::OnPair { pair, declared } => EdgeDescriptionSpec::OnPair {
            pair: pair.map(map),
            declared,
        },
        EdgeDescriptionSpec::Chart {
            surface,
            image,
            wrap,
            declared,
        } => EdgeDescriptionSpec::Chart {
            surface: map(surface),
            image,
            wrap,
            declared,
        },
        EdgeDescriptionSpec::Scaffold(mapped) => EdgeDescriptionSpec::Scaffold(mapped),
    }
}

/// A token's move as [`Body::one_record_plan`] reads it.
struct OneRecordPlan<T: Real> {
    charts: Vec<Rechart<T>>,
    /// The re-descriptions the write gate certifies.
    specs: Vec<(EdgeKey, EdgeDescriptionSpec<T>)>,
    /// **The edges described anew in a spline chart**: each between two
    /// faces the move leaves on one spline record, whose description named
    /// a pair or a record the move leaves. It states the image it had
    /// on the record it leaves, where it had one. An edge that had none
    /// cannot rest: a certifier derives an image on an analytic chart
    /// alone.
    anew: Vec<(EdgeKey, EdgeDescriptionSpec<T>)>,
    /// The bands whose support moves, restated
    /// ([`Body::restated_bands`]).
    bands: Vec<(SurfaceKey, SurfaceSlot<T>)>,
    /// The edges that keep their description ([`Unlisted::keeping`]).
    keeping: Vec<EdgeKey>,
}

/// What the describing door does with edges of the moved faces that it is
/// handed no re-description of.
#[derive(Clone, Copy)]
struct Unlisted<'a> {
    /// **The edges that keep their image on the spline chart beside them**,
    /// which does not move, as their faces move onto a curved chart. The
    /// class reading read each whole against that chart
    /// ([`crate::one_record`]'s `worst_cell`), and the door reads its
    /// residuals there as it reads an edge's on a plane.
    keeping: &'a [EdgeKey],
    /// The edges that are neither refused as stranded nor asked for a vouch:
    /// the caller takes their curves off the body next
    /// ([`Body::one_record_before_surgery`]).
    withheld: &'a [EdgeKey],
}

impl Unlisted<'_> {
    /// No such edge.
    const NONE: Self = Self {
        keeping: &[],
        withheld: &[],
    };
}

/// `at_rest`, which describes an edge in the kept record's chart, stating
/// the image `held` gives where that is a chart description. **The gate is
/// what makes the copy sound**, and nothing here vouches for it: it measures
/// the image on the kept net against the edge's own curve. The image holds
/// where the two nets are one map, and is refused where one is the other
/// reversed, turned or over another domain.
fn on_the_kept_chart<T: Real>(
    mut at_rest: EdgeDescriptionSpec<T>,
    held: &geom_brep::EdgeDescription<T>,
) -> EdgeDescriptionSpec<T> {
    if let (EdgeDescriptionSpec::Chart { image, .. }, geom_brep::EdgeDescription::Chart(c)) =
        (&mut at_rest, held)
    {
        *image = Some(c.pcurve.clone());
    }
    at_rest
}

/// A [`Rechart`]'s chart: [`FaceSurface`]'s `New` and `Shared`, the
/// sense stated per face instead.
#[derive(Clone, Debug)]
enum ChartSurface<T: Real> {
    New(Surface<T>),
    Slot(SurfaceSlot<T>),
    Shared(SurfaceKey),
}

/// A face a [`Rechart`] moves, and the material side it states against
/// the chart's normal.
#[derive(Clone, Copy, Debug)]
struct Wearer {
    face: FaceKey,
    sense: geom_brep::FaceSense,
}

/// A face [`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing) moves, as its plan
/// phase resolved it.
struct MovedFace {
    face: FaceKey,
    /// The surface it wears after the move.
    after: Slot,
    /// The surface the face wears before the move.
    old: SurfaceKey,
    sense: geom_brep::FaceSense,
    /// Whether the new chart is the old one, the face standing as its
    /// own parent ([`crate::euler::ResolvedFace::on_parent_chart`]).
    on_parent_chart: bool,
}

/// A band made against a surface that a face beside it wears
/// ([`Body::bands_on`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BandOn {
    /// The band's face.
    pub(crate) band: FaceKey,
    /// The band's surface.
    key: SurfaceKey,
    /// Which of its supports it is, by place in its description.
    foot: usize,
    /// The face that wears the support.
    pub(crate) support: FaceKey,
}

/// The surface each face of `faces` wears once they have moved, by
/// face.
fn moved_slots(faces: &[MovedFace]) -> SecondaryMap<FaceKey, Slot> {
    faces.iter().map(|m| (m.face, m.after)).collect()
}

/// [`Body::rechart_edges`]' answer.
#[derive(Default)]
struct RechartEdges {
    stranded: Vec<(EdgeKey, Sides)>,
    carried: Vec<(EdgeKey, Sides)>,
}

/// An edge's two faces across a re-chart ([`Body::sides`]): the surface
/// each wears before, and after, and the face itself (`he_plus`'s,
/// then `he_minus`'s).
#[derive(Clone, Copy)]
struct Sides {
    before: [SurfaceKey; 2],
    after: [Slot; 2],
    faces: [FaceKey; 2],
}

impl Sides {
    /// What `key`, named in this edge's description, stands for once
    /// the re-chart lands: itself while a face of the edge still wears
    /// it, else the chart a face that wore it moves onto (`he_plus`'s
    /// first), else itself.
    fn repoint(self, key: SurfaceKey) -> Slot {
        if self.after.contains(&Slot::Kept(key)) {
            return Slot::Kept(key);
        }
        match self.before {
            [plus, _] if plus == key => self.after[0],
            [_, minus] if minus == key => self.after[1],
            _ => Slot::Kept(key),
        }
    }

    /// Whether `named` is coherent with the surfaces the edge's faces
    /// wear now, by surfaces alone: [`Sides::coherent_after`]'s reading,
    /// so a re-chart (which moves no half-edge) is charged only with
    /// what the move itself changes.
    fn coherent_before(self, named: Named) -> bool {
        named.adjacent_by_surfaces(self.before.map(Slot::Kept), Slot::Kept)
    }

    /// What `key`, named in a description spelled `spelling`, stands
    /// for once the re-chart lands.
    fn slot_of(self, spelling: Spelling) -> impl Fn(SurfaceKey) -> Slot {
        move |key| match spelling {
            Spelling::Listed => self.repoint(key),
            Spelling::Stored => Slot::Kept(key),
        }
    }

    fn coherent_after(self, named: Named, spelling: Spelling) -> bool {
        named.adjacent_by_surfaces(self.after, self.slot_of(spelling))
    }

    /// The sides that move and land on no key `named` names, its keys
    /// read as `spelling` reads them: those the edge's certificate does
    /// not vouch for on the chart their face moves onto. A scaffold or
    /// null edge names nothing and carries no certificate, so it is not
    /// asked.
    fn unnamed(self, named: Named, spelling: Spelling) -> impl Iterator<Item = usize> {
        let asked = !matches!(named, Named::Nothing);
        let slot_of = self.slot_of(spelling);
        (0..2).filter(move |&i| {
            asked
                && self.after[i] != Slot::Kept(self.before[i])
                && !named.keys().any(|k| slot_of(k) == self.after[i])
        })
    }
}

/// Whose a description is, which decides what its keys stand for once
/// a re-chart lands ([`Sides::slot_of`]).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Spelling {
    /// A re-description the describing door is handed, or one
    /// [`Body::carried_redescriptions`] would hand it: it names a chart
    /// the call mints by a key the moving face wears now
    /// ([`Sides::repoint`]).
    Listed,
    /// A stored description: each key stands for itself.
    Stored,
}

/// The surface a face wears, or a description names, once a re-chart
/// lands: a key the body already holds, or the chart the call mints at
/// that position — which has no key until the mutation phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slot {
    Kept(SurfaceKey),
    Minted(usize),
}

impl Slot {
    /// The surface a face given `spec` wears, `own` being the key
    /// `Inherit` keeps; a `New` surface is the one chart its door mints.
    pub(crate) fn of_spec<T: Real>(spec: &FaceSurface<T>, own: SurfaceKey) -> Self {
        match spec {
            FaceSurface::Inherit => Self::Kept(own),
            FaceSurface::New { .. } | FaceSurface::Slot { .. } | FaceSurface::Pending { .. } => {
                Self::Minted(0)
            }
            FaceSurface::Shared { key, .. } => Self::Kept(*key),
        }
    }
}

/// Where a keys-only door's moving boundary lands ([`Body::vouch_move`]):
/// the key it leaves, the surface its face wears after the move, and
/// whether that slot is pending ([`SurfaceSlot::pending`]), which no
/// description names and no certificate vouches on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Landing {
    pub(crate) old: SurfaceKey,
    pub(crate) after: Slot,
    pub(crate) pending: bool,
}

impl<T: Decide> Body<T> {
    /// The landing of a boundary leaving `old` for a face given `spec`
    /// (`Inherit` keeping `old`).
    pub(crate) fn landing_of_spec(&self, old: SurfaceKey, spec: &FaceSurface<T>) -> Landing {
        let pending = match spec {
            FaceSurface::Inherit => self.key_is_pending(old),
            FaceSurface::New { .. } | FaceSurface::Slot { .. } => false,
            FaceSurface::Pending { .. } => true,
            FaceSurface::Shared { key, .. } => self.key_is_pending(*key),
        };
        Landing {
            old,
            after: Slot::of_spec(spec, old),
            pending,
        }
    }

    /// The landing of a boundary leaving `old` for a face wearing `key`.
    pub(crate) fn landing_on(&self, old: SurfaceKey, key: SurfaceKey) -> Landing {
        Landing {
            old,
            after: Slot::Kept(key),
            pending: self.key_is_pending(key),
        }
    }

    /// Whether `key`'s slot is pending. A key that does not resolve is
    /// not: the door's own lookups refuse it.
    pub(crate) fn key_is_pending(&self, key: SurfaceKey) -> bool {
        self.surfaces.get(key).is_some_and(SurfaceSlot::is_pending)
    }
}

/// The move a kill ([`Body::kef`](crate::construction::Construct::kef), [`Body::kfmrh`](crate::construction::Construct::kfmrh) and their describing
/// twins) makes, as its plan phase proved it: the half-edges `moving`
/// leave a face wearing `old` for `face`, wearing `onto`; `edges` are
/// the edges they are halves of, once each, in move order; `one_payload`
/// says whether the two keys share one payload ([`Body::same_chart`]).
/// The door and its restater read it from one plan, so the set the
/// restater states is the set the door moves.
pub(crate) struct KillMove {
    pub(crate) face: FaceKey,
    pub(crate) old: SurfaceKey,
    pub(crate) onto: SurfaceKey,
    pub(crate) edges: Vec<EdgeKey>,
    pub(crate) moving: Vec<HalfEdgeKey>,
    pub(crate) one_payload: bool,
}

impl KillMove {
    /// `moving` leaving a face wearing `old` for `face`, wearing `onto`.
    pub(crate) fn of<T: Decide>(
        body: &Body<T>,
        face: FaceKey,
        (old, onto): (SurfaceKey, SurfaceKey),
        moving: Vec<HalfEdgeKey>,
    ) -> Self {
        Self {
            face,
            old,
            onto,
            edges: body.run_edges(&moving),
            one_payload: body.same_chart(old, onto),
            moving,
        }
    }
}

impl<T: Decide> Body<T> {
    /// A keys-only kill's vouch ([`Body::vouch_move`]): it re-describes
    /// nothing.
    pub(crate) fn vouch_kill(
        &self,
        door: RechartDoor,
        m: &KillMove,
    ) -> Result<Vec<(EdgeKey, EdgeCurve<T>)>, EulerOpError> {
        self.vouch_move(
            door,
            m.face,
            self.landing_on(m.old, m.onto),
            m.edges.iter().copied(),
            |he, _, _| m.moving.contains(&he),
            m.one_payload,
            None,
        )?;
        Ok(Vec::new())
    }

    /// A describing kill's vouch ([`Body::vouch_described_move`]) with
    /// `redescriptions` under `tol`'s band.
    pub(crate) fn vouch_described_kill(
        &self,
        door: RechartDoor,
        m: &KillMove,
        redescriptions: &[(EdgeKey, EdgeDescriptionSpec<T>)],
        tol: Tol,
    ) -> Result<Vec<(EdgeKey, EdgeCurve<T>)>, EulerOpError>
    where
        T: crate::props::AtRestPolicy,
    {
        self.vouch_described_move(
            door,
            m.face,
            (m.old, m.onto),
            &m.edges,
            |he, _, _| m.moving.contains(&he),
            m.one_payload,
            redescriptions,
            tol,
        )
    }

    /// [`Body::kill_carried_redescriptions`] for a kill's move.
    pub(crate) fn carried_by_kill(&self, m: &KillMove) -> Vec<(EdgeKey, EdgeDescriptionSpec<T>)> {
        self.kill_carried_redescriptions((m.old, m.onto), &m.edges, |he, _, _| {
            m.moving.contains(&he)
        })
    }
}

/// The surfaces an edge description names, in the shape the adjacency
/// rule reads them — one reading for the stored description and the
/// spec, so the attach doors cannot drift apart, and the one reading of
/// a description's surface references ([`Named::keys`]) that orphan
/// hygiene and the validator's referential-integrity pass take.
#[derive(Clone, Copy)]
pub(crate) enum Named {
    /// A two-surface description's pair (`Intersection`,
    /// `TangentIntersection` and `OnPair` alike: the described pair IS
    /// the faces' pair).
    Pair(geom_brep::SurfacePair),
    /// A chart image's chart, and whether the edge is a wrap edge of a
    /// face on it (D1).
    Chart { surface: SurfaceKey, wrap: bool },
    /// A scaffold, or a null edge: there is no surface to name.
    Nothing,
}

impl Named {
    /// What `curve` names: a null edge has no description and names
    /// nothing.
    pub(crate) fn of<T: Real>(curve: &crate::CurveGeom<T>) -> Self {
        curve.certified().map_or(Self::Nothing, |curve| {
            Self::of_description(curve.description())
        })
    }

    /// What a stored description names.
    pub(crate) fn of_description<T: Real>(description: &geom_brep::EdgeDescription<T>) -> Self {
        match description {
            geom_brep::EdgeDescription::Intersection { pair, .. }
            | geom_brep::EdgeDescription::TangentIntersection { pair, .. }
            | geom_brep::EdgeDescription::OnPair { pair } => Self::Pair(*pair),
            geom_brep::EdgeDescription::Chart(c) => Self::Chart {
                surface: c.surface,
                wrap: c.wrap,
            },
            geom_brep::EdgeDescription::Scaffold(_) => Self::Nothing,
        }
    }

    fn of_spec<T: Real>(description: &geom_brep::EdgeDescriptionSpec<T>) -> Self {
        match *description {
            geom_brep::EdgeDescriptionSpec::Intersection { pair, .. }
            | geom_brep::EdgeDescriptionSpec::TangentIntersection { pair, .. }
            | geom_brep::EdgeDescriptionSpec::OnPair { pair, .. } => Self::Pair(pair),
            geom_brep::EdgeDescriptionSpec::Chart { surface, wrap, .. } => {
                Self::Chart { surface, wrap }
            }
            geom_brep::EdgeDescriptionSpec::Scaffold(_) => Self::Nothing,
        }
    }

    /// The surface keys the description references: a two-surface
    /// description's pair, a chart image's chart, none for a scaffold (whose
    /// pushforward carries its own defining data) or a null edge.
    pub(crate) fn keys(self) -> impl Iterator<Item = SurfaceKey> {
        let (a, b) = match self {
            Self::Pair(pair) => {
                let [s1, s2] = pair.keys();
                (Some(s1), Some(s2))
            }
            Self::Chart { surface, .. } => (Some(surface), None),
            Self::Nothing => (None, None),
        };
        a.into_iter().chain(b)
    }

    /// **The surface-only reading**: whether the description is
    /// coherent with faces wearing `plus` and `minus`, its own keys read
    /// through `slot_of`, by which surfaces they are and not which faces.
    /// A pair form names exactly the two; a chart image names ONE of them
    /// (a wall–wall seam is the u-boundary iso of either wall, and the
    /// minted convention picks one); a wrap edge names the one surface
    /// on both sides; a scaffold names none. The write gate reads this
    /// because a mint passes through states where both halves of a new
    /// edge bound one face (`mev` before `mef`); the re-chart planner
    /// reads it because its sides are slots a planned move lands on,
    /// not faces. [`Named::adjacent_at_rest`] adds the face count.
    fn adjacent_by_surfaces(
        self,
        [plus, minus]: [Slot; 2],
        slot_of: impl Fn(SurfaceKey) -> Slot,
    ) -> bool {
        match self {
            Self::Pair(pair) => pair
                .keys()
                .into_iter()
                .any(|k| slot_of(k) == plus && pair.other(k).map(&slot_of) == Some(minus)),
            Self::Chart { surface, wrap } => {
                let surface = slot_of(surface);
                if wrap {
                    surface == plus && surface == minus
                } else {
                    surface == plus || surface == minus
                }
            }
            Self::Nothing => true,
        }
    }

    /// **The at-rest reading**, tier 3's `DescriptionNotAdjacent` and
    /// `Body::stored_description_adjacent`'s:
    /// [`Named::adjacent_by_surfaces`] against the surfaces `sides`'
    /// faces wear, plus the face count (D1). A wrap edge's halves bound
    /// ONE face, the face whose chart closes across it, and an edge
    /// whose halves bound one face is that face's wrap edge, so a pair
    /// form or a non-wrap chart needs two faces. Nothing at rest is a
    /// slit: a bridge between a face's loops is construction
    /// scaffolding that `kemr` retires before the op returns. A
    /// scaffold names no surface and passes here; tier 3's transience
    /// fence is the complaint it earns.
    pub(crate) fn adjacent_at_rest(self, sides: crate::readback::EdgeSides) -> bool {
        let (f_plus, f_minus) = sides.faces();
        let one_face = f_plus == f_minus;
        let (s_plus, s_minus) = sides.surfaces();
        let by_surfaces =
            || self.adjacent_by_surfaces([s_plus, s_minus].map(Slot::Kept), Slot::Kept);
        match self {
            Self::Pair(_) | Self::Chart { wrap: false, .. } => !one_face && by_surfaces(),
            Self::Chart { wrap: true, .. } => one_face && by_surfaces(),
            Self::Nothing => true,
        }
    }
}

#[cfg(test)]
std::thread_local! {
    /// Edges `Body::rechart_edges` has visited on this thread
    /// (`tests::the_recharts_edge_walk_scales_with_the_moved_faces`).
    static RECHART_EDGE_VISITS: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::Surface;
    use geom_brep::{EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, SurfacePair};
    use geom_core::{Point3, Tol, Vec3};

    use super::{Rechart, Redescription};
    use crate::body::Body;
    use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopBoundary, LoopKey};
    use crate::euler::{EulerOpError, FaceSurface, MefSite, RechartDoor};
    use crate::fixtures::{assert_err_deep_unchanged, deep_snapshot};
    use crate::geometry::SurfaceKey;
    use crate::test_support_fixtures::{brick, plant_ring_face};
    use crate::validate::{ValidationError, validate_geometric};

    fn tol() -> Tol {
        Tol::witness()
    }

    fn unit_brick() -> Body<f64> {
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol())
    }

    /// The brick face on the plane `coord[axis] == value`.
    fn face_at(body: &Body<f64>, axis: usize, value: f64) -> FaceKey {
        body.faces()
            .find(|(_, f)| match body.get_surface(f.surface) {
                Ok(Surface::Plane { frame, .. }) => {
                    let (origin, normal) = (frame.origin(), frame.axis());
                    let (o, n) = (origin.to_array(), normal.to_array());
                    n[axis].abs() > 0.5 && o[axis] == value
                }
                _ => false,
            })
            .map(|(k, _)| k)
            .unwrap()
    }

    /// The unit brick, which [`brick`] describes as intersections, and
    /// its top face (the `z = 1` cap).
    fn brick_and_top() -> (Body<f64>, FaceKey) {
        let body = unit_brick();
        let top = face_at(&body, 2, 1.0);
        assert_eq!(validate_geometric(&body, tol()), Ok(()));
        (body, top)
    }

    fn surf(body: &Body<f64>, face: FaceKey) -> SurfaceKey {
        body.get_face(face).unwrap().surface
    }

    fn sense(body: &Body<f64>, face: FaceKey) -> bool {
        body.get_face(face).unwrap().sense.same_sense()
    }

    /// `face`'s own plane, moved by `by` — a fresh payload, so a swap
    /// onto it is a swap onto another chart.
    fn plane_moved(body: &Body<f64>, face: FaceKey, by: Vec3<f64>) -> Surface<f64> {
        let Ok(&Surface::Plane {
            frame: carrier_frame,
        }) = body.get_surface(surf(body, face))
        else {
            panic!("a brick face is a plane")
        };
        Surface::Plane {
            frame: carrier_frame.with_origin(carrier_frame.origin() + by),
        }
    }

    /// The top cap's own plane, raised by `dz`.
    fn cap_at(body: &Body<f64>, top: FaceKey, dz: f64) -> Surface<f64> {
        plane_moved(body, top, Vec3::new(0.0, 0.0, dz))
    }

    /// The edges whose description names `surface`, in edge-arena order.
    fn edges_naming(body: &Body<f64>, surface: SurfaceKey) -> Vec<EdgeKey> {
        body.edges()
            .filter(|(_, e)| {
                super::Named::of(body.get_curve_geom(e.curve).unwrap())
                    .keys()
                    .any(|k| k == surface)
            })
            .map(|(k, _)| k)
            .collect()
    }

    /// `edge`'s two faces, `he_plus`'s first.
    fn faces_of(body: &Body<f64>, edge: EdgeKey) -> [FaceKey; 2] {
        let (plus, minus) = crate::readback::edge_sides(body, edge).unwrap().faces();
        [plus, minus]
    }

    /// The edges with a half on `face`, in edge-arena order.
    fn edges_of_face(body: &Body<f64>, face: FaceKey) -> Vec<EdgeKey> {
        body.edges()
            .map(|(k, _)| k)
            .filter(|&k| faces_of(body, k).contains(&face))
            .collect()
    }

    fn description(body: &Body<f64>, edge: EdgeKey) -> EdgeDescription<f64> {
        body.get_curve_geom(body.get_edge(edge).unwrap().curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .description()
            .clone()
    }

    fn restated(body: &Body<f64>, edge: EdgeKey) -> EdgeCurveSpec<f64> {
        body.get_curve_geom(body.get_edge(edge).unwrap().curve)
            .and_then(crate::CurveGeom::certified)
            .unwrap()
            .restated_spec()
    }

    /// Tier 3's verdicts on `body`, by kind.
    fn kinds(body: &Body<f64>) -> Vec<String> {
        let mut kinds: Vec<String> = validate_geometric(body, tol())
            .err()
            .unwrap_or_default()
            .iter()
            .map(|e| {
                format!("{e:?}")
                    .split([' ', '{', '('])
                    .next()
                    .unwrap()
                    .to_string()
            })
            .collect();
        kinds.sort();
        kinds.dedup();
        kinds
    }

    /// The unit brick with a square membrane planted in its top cap: a
    /// ring face on the cap's key, whose four edges are scaffolds until
    /// [`brick_with_inlay`] describes each as an image in that chart —
    /// an inlay whose every edge is smooth, so no edge of it names a
    /// surface only the membrane wears. After the review's C1 probe
    /// (PR 3580).
    fn brick_with_scaffold_inlay() -> (Body<f64>, FaceKey, FaceKey) {
        let mut body = unit_brick();
        let top = face_at(&body, 2, 1.0);
        let LoopBoundary::Cycle { first } = body
            .get_loop(body.get_face(top).unwrap().outer)
            .unwrap()
            .boundary
        else {
            panic!("the cap's outer loop is a cycle")
        };
        let rim = [
            Point3::new(0.25, 0.25, 1.0),
            Point3::new(0.75, 0.25, 1.0),
            Point3::new(0.75, 0.75, 1.0),
            Point3::new(0.25, 0.75, 1.0),
        ];
        let membrane = plant_ring_face(&mut body, first, &rim, tol()).membrane.face;
        let cap = surf(&body, top);
        assert_eq!(
            surf(&body, membrane),
            cap,
            "the membrane is on the cap's key"
        );
        (body, top, membrane)
    }

    /// [`brick_with_scaffold_inlay`] with every membrane edge described
    /// as an image in the cap's chart.
    fn brick_with_inlay() -> (Body<f64>, FaceKey, FaceKey) {
        let (mut body, top, membrane) = brick_with_scaffold_inlay();
        let cap = surf(&body, top);
        for edge in edges_of_face(&body, membrane) {
            let mut spec = restated(&body, edge);
            spec.description = EdgeDescriptionSpec::chart(cap);
            body.set_edge_curve(edge, spec, tol()).unwrap();
        }
        (body, top, membrane)
    }

    /// **The keys-only door refuses the swap it used to strand.** A
    /// swap of the top cap onto a fresh key leaves its four edges'
    /// `Intersection`s naming the key the cap left: the door names all
    /// four and writes nothing. The unvouched door returns `Ok` on the
    /// same swap, and tier 3 reports exactly those four at rest.
    #[test]
    fn a_swap_that_strands_an_edge_refuses_naming_every_one_and_writes_nothing() {
        let (mut body, top) = brick_and_top();
        let sense = sense(&body, top);
        let named = edges_naming(&body, surf(&body, top));
        assert_eq!(named.len(), 4, "the cap's four rim edges name its plane");
        let cap = cap_at(&body, top, 0.0);
        let swap = || FaceSurface::New {
            surface: cap.clone(),
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };

        let mut stranded = body.clone();
        // Lifts RechartStrandsDescriptions: the stranded state tier 3 reports at rest is the row.
        stranded
            .set_face_surface_unvouched_for_tests(top, swap())
            .unwrap();
        let errs = validate_geometric(&stranded, tol()).unwrap_err();
        let at_rest: Vec<EdgeKey> = errs
            .iter()
            .filter_map(|e| match e {
                ValidationError::DescriptionNotAdjacent { edge } => Some(*edge),
                _ => None,
            })
            .collect();
        assert_eq!(at_rest, named, "tier 3 reports the four at rest: {errs:?}");

        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartStrandsDescriptions {
                door: RechartDoor::SetFaceSurface,
                edges: named.clone(),
            },
            |b| b.set_face_surface(top, swap()).unwrap_err(),
        );
    }

    /// `describe_at_rest` reads where the edge rests off its faces, so
    /// its one key is its argument: a dead edge is the caller's `Stale`
    /// under `edge`, and nothing is written.
    #[test]
    fn describe_at_rest_refuses_a_dead_edge_as_its_argument() {
        let (mut body, _) = brick_and_top();
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::Argument(crate::BadArgument::Stale {
                role: "edge",
                key: EntityId::Edge(EdgeKey::default()),
            }),
            |b| b.describe_at_rest(EdgeKey::default(), tol()).unwrap_err(),
        );
    }

    /// **The describing door re-describes nothing by default.** The same
    /// swap with nothing listed refuses, naming the four rim edges, with
    /// the body untouched. With the stored descriptions
    /// [`Body::carried_redescriptions`] states listed, the four are
    /// re-certified on the new key and the body is valid at rest. Onto a
    /// plane a thousand `eps` above the cap, the first of them does not
    /// certify and the door refuses, naming it, with the body untouched.
    #[test]
    fn the_describing_door_takes_only_what_it_is_handed_and_refuses_where_it_goes_stale() {
        let (mut body, top) = brick_and_top();
        let sense = sense(&body, top);
        let old = surf(&body, top);
        let named = edges_naming(&body, old);
        let onto = |dz: f64, b: &Body<f64>| {
            vec![Rechart::new(
                cap_at(b, top, dz),
                top,
                geom_brep::FaceSense::of_same_sense(sense),
            )]
        };

        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUndescribed {
                door: RechartDoor::SetFaceSurfacesDescribing,
                edges: named.clone(),
            },
            |b| {
                b.set_face_surfaces_describing(onto(0.0, b), &[], tol())
                    .unwrap_err()
            },
        );

        let mut carried = body.clone();
        let specs = Redescription::keeping_curves(
            carried
                .carried_redescriptions(&onto(0.0, &carried))
                .unwrap(),
        );
        assert_eq!(
            specs.iter().map(|(e, _)| *e).collect::<Vec<_>>(),
            named,
            "the helper states the four, in edge-arena order"
        );
        let [new] = carried
            .set_face_surfaces_describing(onto(0.0, &body), &specs, tol())
            .unwrap()[..]
        else {
            panic!("one chart, one key")
        };
        assert_eq!(carried.get_face(top).unwrap().surface, new);
        assert_eq!(edges_naming(&carried, new), named, "all four carried");
        assert!(
            carried.get_surface(old).err() == Some(crate::SurfaceMiss::Stale),
            "the old cap is reaped"
        );
        assert_eq!(validate_geometric(&carried, tol()), Ok(()));

        let eps = tol().eps();
        let before = deep_snapshot(&body);
        let shifted = onto(1000.0 * eps, &body);
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&shifted).unwrap());
        let err = body
            .set_face_surfaces_describing(shifted, &specs, tol())
            .unwrap_err();
        assert!(
            matches!(err, EulerOpError::DescriptionUncertified { edge: crate::EdgeSubject::Keyed(edge), .. } if edge == named[0]),
            "{err:?}"
        );
        assert_eq!(deep_snapshot(&body), before, "body changed on Err");
    }

    /// **A listed spec names the chart by the key the face wears now.**
    /// One rim edge restated as an image in the cap's chart, beside the
    /// carried descriptions of the other three: it lands as a chart
    /// image on the NEW key, and the three as intersections on it.
    #[test]
    fn a_listed_spec_is_stated_against_the_moved_chart_by_its_old_key() {
        let (mut body, top) = brick_and_top();
        let sense = sense(&body, top);
        let old = surf(&body, top);
        let named = edges_naming(&body, old);
        let listed = named[0];
        let spec = Redescription::KeepsCurve(EdgeDescriptionSpec::chart(old));
        let charts = vec![Rechart::new(
            cap_at(&body, top, 0.0),
            top,
            geom_brep::FaceSense::of_same_sense(sense),
        )];
        let mut specs = vec![(listed, spec)];
        specs.extend(
            Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap())
                .into_iter()
                .filter(|(e, _)| *e != listed),
        );
        let [new] = body
            .set_face_surfaces_describing(charts, &specs, tol())
            .unwrap()[..]
        else {
            panic!("one chart, one key")
        };
        assert!(
            matches!(description(&body, listed), EdgeDescription::Chart(c) if c.surface == new),
            "the listed edge is an image in the new chart"
        );
        for &e in &named[1..] {
            assert!(
                matches!(
                    description(&body, e),
                    EdgeDescription::Intersection { pair, .. } if pair.contains(new)
                ),
                "an edge listed from the helper keeps its kind, on the new key"
            );
        }
        // The image is a conventional form on a corner, which tier 3
        // refuses whoever stated it (D2).
        assert_eq!(
            validate_geometric(&body, tol()),
            Err(vec![ValidationError::TransverseNotIntrinsic {
                edge: listed
            }])
        );
    }

    /// **The describing door takes a shared chart too**, so a `Shared`
    /// swap the keys-only door refuses has a way through: the cap onto
    /// a key the body holds with the cap's own payload. The keys-only
    /// door names the four rim edges; the describing door, handed their
    /// carried descriptions, lands them on the shared key, reaps the
    /// cap's old key and leaves the body valid at rest.
    #[test]
    fn a_shared_chart_the_keys_only_door_refuses_goes_through_the_describing_door() {
        let (mut body, top) = brick_and_top();
        let sense = sense(&body, top);
        let old = surf(&body, top);
        let named = edges_naming(&body, old);
        let shared = body.add_surface(cap_at(&body, top, 0.0));
        assert_eq!(
            body.clone().set_face_surface(
                top,
                FaceSurface::Shared {
                    key: shared,
                    sense: geom_brep::FaceSense::of_same_sense(sense)
                }
            ),
            Err(EulerOpError::RechartStrandsDescriptions {
                door: RechartDoor::SetFaceSurface,
                edges: named.clone()
            }),
        );
        let charts = vec![Rechart::shared(
            shared,
            top,
            geom_brep::FaceSense::of_same_sense(sense),
        )];
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
        assert_eq!(
            body.set_face_surfaces_describing(charts, &specs, tol()),
            Ok(vec![shared])
        );
        assert_eq!(surf(&body, top), shared);
        assert_eq!(edges_naming(&body, shared), named);
        assert!(
            body.get_surface(old).err() == Some(crate::SurfaceMiss::Stale),
            "the old cap is reaped"
        );
        assert_eq!(validate_geometric(&body, tol()), Ok(()));
    }

    /// **A swap off the face's own boundary is refused by both doors**
    /// (the review's C1 witness, PR 3580). The inlay's edges are images
    /// in the cap's chart, which the cap still wears, so no edge is
    /// stranded by moving the membrane alone. Onto a plane four units
    /// above, or onto the front face's key, no edge names the key the
    /// membrane would wear: the keys-only door refuses, naming all four,
    /// and the describing door refuses, naming the membrane's first
    /// vertex, each with the body untouched. Through the test-only door
    /// the swap lands, and tier 3 reports the membrane's residuals at
    /// rest.
    #[test]
    fn a_move_off_the_faces_own_boundary_is_refused_by_both_doors() {
        let (mut body, _, membrane) = brick_with_inlay();
        rests_but_for_its_one_plane(&body);
        let sense = sense(&body, membrane);
        let front = face_at(&body, 1, 0.0);
        let far = plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0));
        let rim = edges_of_face(&body, membrane);
        assert_eq!(rim.len(), 4);
        let first_vertex = {
            let LoopBoundary::Cycle { first } = body
                .get_loop(body.get_face(membrane).unwrap().outer)
                .unwrap()
                .boundary
            else {
                panic!("the membrane's loop is a cycle")
            };
            body.get_half_edge(first).unwrap().start
        };

        for (plain, chart) in [
            (
                FaceSurface::New {
                    surface: far.clone(),
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
                Rechart::new(
                    far.clone(),
                    membrane,
                    geom_brep::FaceSense::of_same_sense(sense),
                ),
            ),
            (
                FaceSurface::Shared {
                    key: surf(&body, front),
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
                Rechart::shared(
                    surf(&body, front),
                    membrane,
                    geom_brep::FaceSense::of_same_sense(sense),
                ),
            ),
        ] {
            let mut unvouched = body.clone();
            // Lifts RechartUnvouched: tier 3's verdict on the membrane off its own boundary is the row.
            unvouched
                .set_face_surface_unvouched_for_tests(membrane, plain.clone())
                .unwrap();
            let at_rest = kinds(&unvouched);
            assert!(
                at_rest.contains(&"PlanarFaceResidual".to_string())
                    && at_rest.contains(&"PlanarBoundaryResidual".to_string())
                    && !at_rest.contains(&"DescriptionNotAdjacent".to_string()),
                "{at_rest:?}"
            );
            assert_err_deep_unchanged(
                &mut body,
                &EulerOpError::RechartUnvouched {
                    door: RechartDoor::SetFaceSurface,
                    face: membrane,
                    edges: rim.clone(),
                    chord: false,
                },
                |b| b.set_face_surface(membrane, plain).unwrap_err(),
            );
            assert_err_deep_unchanged(
                &mut body,
                &EulerOpError::RechartOffBoundary {
                    door: RechartDoor::SetFaceSurfacesDescribing,
                    face: membrane,
                    on: EntityId::Vertex(first_vertex),
                },
                |b| {
                    b.set_face_surfaces_describing(vec![chart], &[], tol())
                        .unwrap_err()
                },
            );
        }
    }

    /// **The keys-only door moves a face onto the key its edges name,
    /// and onto no other.** The inlay's membrane, moved by the
    /// describing door onto a copy of the cap's plane, is bounded by
    /// four images in the cap's chart. The keys-only door takes it back
    /// onto the cap's key, which all four name, and the body is valid
    /// at rest. Onto another copy of the same plane it refuses, naming
    /// all four, since a minted key is one no edge names.
    #[test]
    fn the_keys_only_door_moves_a_face_onto_the_key_its_edges_name() {
        let (mut body, top, membrane) = brick_with_inlay();
        let sense = sense(&body, membrane);
        let cap = surf(&body, top);
        let rim = edges_of_face(&body, membrane);
        let [copy] = body
            .set_face_surfaces_describing(
                vec![Rechart::new(
                    cap_at(&body, top, 0.0),
                    membrane,
                    geom_brep::FaceSense::of_same_sense(sense),
                )],
                &[],
                tol(),
            )
            .unwrap()[..]
        else {
            panic!("one chart, one key")
        };
        assert_ne!(copy, cap);
        assert!(
            rim.iter().all(|&e| matches!(
                description(&body, e),
                EdgeDescription::Chart(c) if c.surface == cap
            )),
            "the four still name the cap"
        );
        rests_but_for_its_one_plane(&body);

        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUnvouched {
                door: RechartDoor::SetFaceSurface,
                face: membrane,
                edges: rim.clone(),
                chord: false,
            },
            |b| {
                let again = cap_at(b, top, 0.0);
                b.set_face_surface(
                    membrane,
                    FaceSurface::New {
                        surface: again,
                        sense: geom_brep::FaceSense::of_same_sense(sense),
                    },
                )
                .unwrap_err()
            },
        );
        assert_eq!(
            body.set_face_surface(
                membrane,
                FaceSurface::Shared {
                    key: cap,
                    sense: geom_brep::FaceSense::of_same_sense(sense)
                }
            ),
            Ok(cap)
        );
        assert!(
            body.get_surface(copy).err() == Some(crate::SurfaceMiss::Stale),
            "the copy is reaped"
        );
        rests_but_for_its_one_plane(&body);
    }

    /// **A scaffold vouches for nothing and is not asked, by either
    /// door.** The inlay with one rim edge re-described as a scaffold:
    /// the swap off the cap's plane refuses, naming the three certified
    /// edges and not the scaffold, and the describing door refuses on a
    /// certified edge's residual. With all four scaffolds, nothing is
    /// certified on any chart and both doors take the swap.
    #[test]
    fn a_scaffold_on_the_face_vouches_for_nothing_and_is_not_asked() {
        let (mut body, _, membrane) = brick_with_inlay();
        let sense = sense(&body, membrane);
        let far = plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0));
        let swap = || FaceSurface::New {
            surface: far.clone(),
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };
        let rim = edges_of_face(&body, membrane);
        let scaffold = |b: &mut Body<f64>, edge: EdgeKey| {
            let (p0, p1) = b.edge_endpoints(edge);
            b.set_edge_curve(edge, EdgeCurveSpec::line_between(p0, p1), tol())
                .unwrap();
        };

        scaffold(&mut body, rim[0]);
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUnvouched {
                door: RechartDoor::SetFaceSurface,
                face: membrane,
                edges: rim[1..].to_vec(),
                chord: false,
            },
            |b| b.set_face_surface(membrane, swap()).unwrap_err(),
        );

        let describe = |b: &mut Body<f64>| {
            b.set_face_surfaces_describing(
                vec![Rechart::new(
                    far.clone(),
                    membrane,
                    geom_brep::FaceSense::of_same_sense(sense),
                )],
                &[],
                tol(),
            )
        };
        let before = deep_snapshot(&body);
        let off = describe(&mut body);
        assert!(
            matches!(
                off,
                Err(EulerOpError::RechartOffBoundary { face, on: EntityId::Vertex(_) | EntityId::Edge(_), .. })
                    if face == membrane
            ),
            "{off:?}"
        );
        assert_eq!(deep_snapshot(&body), before, "body changed on Err");

        for &edge in &rim[1..] {
            scaffold(&mut body, edge);
        }
        assert!(describe(&mut body.clone()).is_ok());
        assert!(body.set_face_surface(membrane, swap()).is_ok());
    }

    /// A bilinear NURBS patch over `[-1, 2]²` at height `z`: at `z = 1`,
    /// the cap's plane as a curved-chart payload.
    fn nurbs_plane(z: f64) -> Surface<f64> {
        use geom::surfaces::nurbs::NurbsSurface;
        use geom_core::spline::KnotVector;
        let kv = KnotVector::unit_segment(core::num::NonZeroUsize::new(1).unwrap());
        let control = vec![
            Point3::new(-1.0, -1.0, z),
            Point3::new(-1.0, 2.0, z),
            Point3::new(2.0, -1.0, z),
            Point3::new(2.0, 2.0, z),
        ];
        Surface::Nurbs(std::sync::Arc::new(
            NurbsSurface::new(kv.clone(), kv, control, vec![1.0; 4]).unwrap(),
        ))
    }

    /// The edges of `face`'s outer loop, in its cycle order.
    fn cycle_edges(body: &Body<f64>, face: FaceKey) -> Vec<EdgeKey> {
        outer_cycle(body, face)
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .collect()
    }

    /// **A curved chart no edge names is refused by both doors, and one
    /// its edges are re-described on is taken** (adopted from the PR
    /// 3598 review's `offr_p1_curved_swaps`). The membrane onto a patch
    /// that is the cap's plane, onto the same patch raised to z = 5,
    /// and onto a cylinder off the brick: no door reads a curved
    /// chart's residuals and no edge names the new key, so both refuse
    /// `RechartUnvouched` naming all four rim edges — the keys-only
    /// door in edge-arena order, the describing door in the membrane's
    /// cycle order, ending in its own lever — with the body untouched,
    /// whether or not the boundary lies on the chart. A cylinder wall
    /// onto a fresh copy of its cylinder, its rim restated there
    /// ([`Body::carried_redescriptions`]), is vouched for by the rim.
    #[test]
    fn a_curved_chart_no_edge_names_is_refused_by_both_doors() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(10.0, 10.0, 10.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        for (label, surface) in [
            ("the patch through the cap", nurbs_plane(1.0)),
            ("the patch at z = 5", nurbs_plane(5.0)),
            ("the cylinder off the brick", cylinder),
        ] {
            let (mut body, _, membrane) = brick_with_inlay();
            let sense = sense(&body, membrane);
            let rim = edges_of_face(&body, membrane);
            assert_err_deep_unchanged(
                &mut body,
                &EulerOpError::RechartUnvouched {
                    door: RechartDoor::SetFaceSurface,
                    face: membrane,
                    edges: rim,
                    chord: false,
                },
                |b| {
                    b.set_face_surface(
                        membrane,
                        FaceSurface::New {
                            surface: surface.clone(),
                            sense: geom_brep::FaceSense::of_same_sense(sense),
                        },
                    )
                    .unwrap_err()
                },
            );
            let describing = EulerOpError::RechartUnvouched {
                door: RechartDoor::SetFaceSurfacesDescribing,
                face: membrane,
                edges: cycle_edges(&body, membrane),
                chord: false,
            };
            assert_err_deep_unchanged(&mut body, &describing, |b| {
                b.set_face_surfaces_describing(
                    vec![Rechart::new(
                        surface,
                        membrane,
                        geom_brep::FaceSense::of_same_sense(sense),
                    )],
                    &[],
                    tol(),
                )
                .unwrap_err()
            });
            let text = describing.render(geom_brep::recourse::Reading::Build);
            assert!(
                text.starts_with("set_face_surfaces_describing: ")
                    && text.ends_with("or move the face onto a chart they name"),
                "{label}: {text}"
            );
        }

        let (mut body, seed, [cyl, _, cap], _) = cylinder_seed();
        body.mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(cyl, cap),
            FaceSurface::Shared {
                key: cap,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
        let wall = body.get_surface(cyl).unwrap().clone();
        let charts = vec![Rechart::new(wall, seed.face, geom_brep::FaceSense::ALONG)];
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
        assert_eq!(specs.len(), 1, "the rim, restated on the copy");
        let got = body.set_face_surfaces_describing(charts, &specs, tol());
        assert!(got.is_ok(), "the wall onto a copy of its cylinder: {got:?}");
    }

    /// **A listed re-description names the chart its face moves onto by
    /// the key the face leaves.** A cylinder wall, its rim the
    /// intersection of the wall and a cap, onto a sphere the rim lies
    /// on: handed nothing, the describing door refuses the rim, whose
    /// intersection names the key the wall leaves; handed the rim
    /// spelled with that key, it reads the key as the sphere
    /// ([`Sides::repoint`]), takes the move, and stores the rim naming
    /// the sphere's key.
    #[test]
    fn a_listed_spec_names_the_minted_chart_by_the_key_its_face_leaves() {
        let (mut body, seed, [cyl, _, cap], _) = cylinder_seed();
        body.mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(cyl, cap),
            FaceSurface::Shared {
                key: cap,
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap();
        let edges = cycle_edges(&body, seed.face);
        assert_eq!(edges.len(), 1, "the wall is bounded by its rim alone");
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let charts = || {
            vec![Rechart::new(
                sphere.clone(),
                seed.face,
                geom_brep::FaceSense::ALONG,
            )]
        };
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUndescribed {
                door: RechartDoor::SetFaceSurfacesDescribing,
                edges: edges.clone(),
            },
            |b| {
                b.set_face_surfaces_describing(charts(), &[], tol())
                    .unwrap_err()
            },
        );
        let minted = body
            .set_face_surfaces_describing(
                charts(),
                &[(edges[0], Redescription::TakesCurve(rim(cyl, cap)))],
                tol(),
            )
            .unwrap();
        assert_eq!(
            surf(&body, seed.face),
            minted[0],
            "the wall wears the sphere"
        );
        assert_eq!(
            edges_naming(&body, minted[0]),
            edges,
            "the rim names the sphere's key"
        );
    }

    /// **An empty loop's lone vertex carries no certificate, and neither
    /// door asks it** (the PR 3598 review's probe). An `mvfs` seed at
    /// the origin, moved onto a plane five units up: both doors take
    /// the swap, as both take a scaffold-bounded face's
    /// ([`a_scaffold_on_the_face_vouches_for_nothing_and_is_not_asked`]).
    /// The certificate that later puts the vertex on a chart is the
    /// first edge's, minted against the chart it names.
    #[test]
    fn neither_door_asks_a_lone_vertex() {
        let far = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 5.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        for describing in [false, true] {
            let mut body = Body::<f64>::new();
            let seed = body
                .mvfs(Point3::origin(), geom_brep::FaceSense::ALONG)
                .unwrap();
            let got = if describing {
                body.set_face_surfaces_describing(
                    vec![Rechart::new(
                        far.clone(),
                        seed.face,
                        geom_brep::FaceSense::ALONG,
                    )],
                    &[],
                    tol(),
                )
                .map(|keys| keys[0])
            } else {
                body.set_face_surface(
                    seed.face,
                    FaceSurface::New {
                        surface: far.clone(),
                        sense: geom_brep::FaceSense::ALONG,
                    },
                )
            };
            assert!(got.is_ok(), "describing: {describing}: {got:?}");
        }
    }

    /// **Both keys-only re-chart refusals end in the chart as their
    /// lever** (D4 ¶1 (i)), each on a real raise: the cap onto a copy
    /// of its plane strands its four rim intersections, and the inlay's
    /// membrane onto a plane four units up is vouched for by none of
    /// its four edges.
    #[test]
    fn the_keys_only_rechart_refusals_end_in_the_chart_as_their_lever() {
        let (mut body, top) = brick_and_top();
        let swap = FaceSurface::New {
            surface: cap_at(&body, top, 0.0),
            sense: geom_brep::FaceSense::of_same_sense(sense(&body, top)),
        };
        let strands = body.set_face_surface(top, swap).unwrap_err();
        assert!(
            matches!(strands, EulerOpError::RechartStrandsDescriptions { .. }),
            "{strands:?}"
        );
        let (mut body, _, membrane) = brick_with_inlay();
        let swap = FaceSurface::New {
            surface: plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0)),
            sense: geom_brep::FaceSense::of_same_sense(sense(&body, membrane)),
        };
        let unvouched = body.set_face_surface(membrane, swap).unwrap_err();
        assert!(
            matches!(unvouched, EulerOpError::RechartUnvouched { .. }),
            "{unvouched:?}"
        );
        for (err, lever) in [
            (
                strands,
                "Recourse: leave the face on the chart those edges name, or re-describe them \
                 on the chart it moves onto (set_face_surfaces_describing takes their \
                 re-descriptions under a band, and carried_redescriptions states the stored \
                 ones there)",
            ),
            (
                unvouched,
                "Recourse: move the face onto a chart its certified edges name, or re-describe \
                 them on the new chart (set_face_surfaces_describing certifies each \
                 re-description it is handed against that chart)",
            ),
        ] {
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(text.ends_with(lever), "{text}");
        }
    }

    /// Every vertex at `y == 0` moved to `y = -d`, and at `z == 1` to
    /// `z = 1 + d`: the brick's front and top pushed out by `d`, their
    /// charts not yet moved.
    fn push_out_top_and_front(body: &mut Body<f64>, d: f64) {
        let rows: Vec<_> = body.vertex_points().collect();
        for (v, mut p) in rows {
            if p.y == 0.0 {
                p.y = -d;
            }
            if p.z == 1.0 {
                p.z = 1.0 + d;
            }
            body.move_vertices(&[v], p).unwrap();
        }
    }

    /// `edge` as the line between its endpoints, described as the
    /// intersection of the surfaces its faces wear now.
    fn intersection_line(body: &Body<f64>, edge: EdgeKey) -> EdgeCurveSpec<f64> {
        let (p0, p1) = body.edge_endpoints(edge);
        let [plus, minus] = faces_of(body, edge);
        let mut spec = EdgeCurveSpec::line_between(p0, p1);
        spec.description = EdgeDescriptionSpec::Intersection {
            pair: SurfacePair::new(surf(body, plus), surf(body, minus)),
            selector: geom_brep::CurveSelector::Witness(p0.lerp(p1, 0.5)),
        };
        spec
    }

    /// **Two moving charts move in one call, each face onto its own.**
    /// The brick's top and front pushed out by `d` (after the review's
    /// C3 probe, PR 3580): one call with both charts and every edge of
    /// either face lands each face on its own chart's plane and returns
    /// the keys in `charts` order, whichever order the charts come in.
    /// One chart alone refuses, since the edge the two faces share
    /// certifies on neither mixed pair. Two single-chart calls reach the
    /// same place only through a first call that describes that edge
    /// as a scaffold, and tier 3 refuses that intermediate at rest.
    #[test]
    fn two_moving_charts_move_in_one_call_each_face_onto_its_own() {
        let d = 0.25;
        let mut body = unit_brick();
        let (top, front) = (face_at(&body, 2, 1.0), face_at(&body, 1, 0.0));
        let top_plane = cap_at(&body, top, d);
        let front_plane = plane_moved(&body, front, Vec3::new(0.0, -d, 0.0));
        let (st, sf) = (sense(&body, top), sense(&body, front));
        push_out_top_and_front(&mut body, d);
        // The edges on neither face stay between the charts they were
        // on, and are restated at the endpoints the push gave them.
        let unmoved: Vec<EdgeKey> = body
            .edges()
            .map(|(k, _)| k)
            .filter(|&e| !faces_of(&body, e).iter().any(|f| [top, front].contains(f)))
            .collect();
        for e in unmoved {
            body.set_edge_curve(e, intersection_line(&body, e), tol())
                .unwrap();
        }
        let shared = edges_of_face(&body, top)
            .into_iter()
            .find(|e| faces_of(&body, *e).contains(&front))
            .unwrap();
        let specs_of = |b: &Body<f64>, face: FaceKey| -> Vec<_> {
            edges_of_face(b, face)
                .into_iter()
                .map(|e| (e, Redescription::TakesCurve(intersection_line(b, e))))
                .collect()
        };
        let mut every = specs_of(&body, top);
        every.extend(
            specs_of(&body, front)
                .into_iter()
                .filter(|(e, _)| *e != shared),
        );
        let top_chart = || {
            Rechart::new(
                top_plane.clone(),
                top,
                geom_brep::FaceSense::of_same_sense(st),
            )
        };
        let front_chart = || {
            Rechart::new(
                front_plane.clone(),
                front,
                geom_brep::FaceSense::of_same_sense(sf),
            )
        };

        for flipped in [false, true] {
            let mut both = body.clone();
            let charts = if flipped {
                vec![front_chart(), top_chart()]
            } else {
                vec![top_chart(), front_chart()]
            };
            let keys = both
                .set_face_surfaces_describing(charts, &every, tol())
                .unwrap();
            let (top_key, front_key) = if flipped {
                (keys[1], keys[0])
            } else {
                (keys[0], keys[1])
            };
            assert_eq!(surf(&both, top), top_key, "flipped={flipped}");
            assert_eq!(surf(&both, front), front_key, "flipped={flipped}");
            assert!(
                matches!(both.get_surface(top_key), Ok(Surface::Plane { frame, .. }) if frame.origin().z == 1.0 + d),
                "the top wears the top's plane"
            );
            assert!(
                matches!(both.get_surface(front_key), Ok(Surface::Plane { frame, .. }) if frame.origin().y == -d),
                "the front wears the front's plane"
            );
            assert_eq!(validate_geometric(&both, tol()), Ok(()));
        }

        for (chart, face) in [(top_chart(), top), (front_chart(), front)] {
            let err = body
                .clone()
                .set_face_surfaces_describing(vec![chart], &specs_of(&body, face), tol())
                .unwrap_err();
            assert!(
                matches!(err, EulerOpError::DescriptionUncertified { .. }),
                "one chart alone: {err:?}"
            );
        }

        let mut seq = body.clone();
        let (p0, p1) = seq.edge_endpoints(shared);
        let first: Vec<_> = specs_of(&seq, top)
            .into_iter()
            .map(|(e, s)| {
                (
                    e,
                    if e == shared {
                        Redescription::TakesCurve(EdgeCurveSpec::line_between(p0, p1))
                    } else {
                        s
                    },
                )
            })
            .collect();
        seq.set_face_surfaces_describing(vec![top_chart()], &first, tol())
            .unwrap();
        assert!(
            kinds(&seq).contains(&"ScaffoldAtRest".to_string()),
            "{:?}",
            kinds(&seq)
        );
        let second = specs_of(&seq, front);
        seq.set_face_surfaces_describing(vec![front_chart()], &second, tol())
            .unwrap();
        assert_eq!(validate_geometric(&seq, tol()), Ok(()));
    }

    /// **Where both faces wore a key and move apart, a spec naming it
    /// names the `he_plus` side's chart.** The inlay's membrane and the
    /// cap both wear the cap's key; each moves onto a chart of its own
    /// with the cap's payload, and every edge the move strands is
    /// handed its carried description. Each inlay edge lands as an
    /// image in the chart of the face its `he_plus` half is on.
    #[test]
    fn a_key_both_faces_wore_names_the_he_plus_sides_chart() {
        let (mut body, top, membrane) = brick_with_inlay();
        let plane = cap_at(&body, top, 0.0);
        let charts = vec![
            Rechart::new(
                plane.clone(),
                top,
                geom_brep::FaceSense::of_same_sense(sense(&body, top)),
            ),
            Rechart::new(
                plane,
                membrane,
                geom_brep::FaceSense::of_same_sense(sense(&body, membrane)),
            ),
        ];
        let inlay = edges_of_face(&body, membrane);
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
        for e in &inlay {
            assert!(specs.iter().any(|(s, _)| s == e), "{e:?} is carried");
        }
        body.set_face_surfaces_describing(charts, &specs, tol())
            .unwrap();
        for e in inlay {
            let [plus, _] = faces_of(&body, e);
            assert!(
                matches!(description(&body, e), EdgeDescription::Chart(c) if c.surface == surf(&body, plus)),
                "{e:?} names its he_plus side's chart"
            );
        }
        rests_but_for_its_one_plane(&body);
    }

    /// The describing door's argument refusals, each with the body
    /// untouched: a face moved twice (across charts and within one), an
    /// edge re-described twice, a stale face, a stale shared key, a
    /// sense against the face's own chart (shared onto its own key), a
    /// stale edge, a listed spec
    /// not adjacent on the moved charts, and a listed null edge. After
    /// the review's C3 atomicity rows (PR 3580).
    #[test]
    fn the_describing_doors_argument_refusals_write_nothing() {
        let (mut body, top) = brick_and_top();
        let sense = sense(&body, top);
        let rim = edges_naming(&body, surf(&body, top));
        let edge = rim[0];
        let cap = cap_at(&body, top, 0.0);
        let own_key = surf(&body, top);
        let chart = || Rechart::new(cap.clone(), top, geom_brep::FaceSense::of_same_sense(sense));
        let tol = tol();
        let refuses = |b: &mut Body<f64>,
                       charts: Vec<Rechart<f64>>,
                       specs: &[(EdgeKey, Redescription<f64>)]| {
            b.set_face_surfaces_describing(charts, specs, tol)
                .unwrap_err()
        };

        let moved_twice = EulerOpError::FaceMovedTwice { face: top };
        assert_err_deep_unchanged(&mut body, &moved_twice, |b| {
            refuses(b, vec![chart(), chart()], &[])
        });
        assert_err_deep_unchanged(&mut body, &moved_twice, |b| {
            refuses(
                b,
                vec![chart().with(top, geom_brep::FaceSense::of_same_sense(sense))],
                &[],
            )
        });
        let listed = || Redescription::KeepsCurve(restated(&body, edge).description);
        let twice = vec![(edge, listed()), (edge, listed())];
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::DuplicateRedescription { edge },
            |b| refuses(b, vec![chart()], &twice),
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::Argument(crate::BadArgument::Stale {
                role: "charts",
                key: EntityId::Face(FaceKey::default()),
            }),
            |b| {
                refuses(
                    b,
                    vec![Rechart::new(
                        cap.clone(),
                        FaceKey::default(),
                        geom_brep::FaceSense::of_same_sense(sense),
                    )],
                    &[],
                )
            },
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::Argument(crate::BadArgument::StaleGeometry {
                role: "surface",
                key: crate::GeomRef::Surface(SurfaceKey::default()),
            }),
            |b| {
                refuses(
                    b,
                    vec![Rechart::shared(
                        SurfaceKey::default(),
                        top,
                        geom_brep::FaceSense::of_same_sense(sense),
                    )],
                    &[],
                )
            },
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::SenseContradictsChart {
                face: top,
                stated: !sense,
                derived: sense,
            },
            |b| {
                refuses(
                    b,
                    vec![Rechart::shared(
                        own_key,
                        top,
                        geom_brep::FaceSense::of_same_sense(!sense),
                    )],
                    &[],
                )
            },
        );
        let stale_edge = vec![(
            EdgeKey::default(),
            Redescription::KeepsCurve(restated(&body, edge).description),
        )];
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::Argument(crate::BadArgument::Stale {
                role: "redescriptions",
                key: EntityId::Edge(EdgeKey::default()),
            }),
            |b| refuses(b, vec![chart()], &stale_edge),
        );
        let bottom = surf(&body, face_at(&body, 2, 0.0));
        let front = surf(&body, face_at(&body, 1, 0.0));
        let mut far_pair = restated(&body, edge).description;
        let EdgeDescriptionSpec::Intersection { pair, .. } = &mut far_pair else {
            panic!("the brick's rim is described as intersections")
        };
        *pair = SurfacePair::new(bottom, front);
        let far_pair = vec![(edge, Redescription::KeepsCurve(far_pair))];
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::DescriptionNotAdjacent {
                edge: crate::EdgeSubject::Keyed(edge),
            },
            |b| refuses(b, vec![chart()], &far_pair),
        );

        let v = body.vertices().map(|(k, _)| k).next().unwrap();
        let he = body.get_vertex(v).unwrap().emanating.unwrap();
        let null = body
            .mev_null(
                crate::construction::MevSite::Fan { he1: he, he2: he },
                crate::null::NewVertexSide::Above,
            )
            .unwrap();
        let face = body.face_of_half_edge(null.he_plus).unwrap();
        let (p0, p1) = body.edge_endpoints(null.edge);
        let null_spec = vec![(
            null.edge,
            Redescription::TakesCurve(EdgeCurveSpec::line_between(p0, p1)),
        )];
        let own = body.get_surface(surf(&body, face)).unwrap().clone();
        let face_sense = self::sense(&body, face);
        let curve = body.get_edge(null.edge).unwrap().curve;
        assert_err_deep_unchanged(&mut body, &EulerOpError::NoCarrierCurve { curve }, |b| {
            refuses(
                b,
                vec![Rechart::new(
                    own.clone(),
                    face,
                    geom_brep::FaceSense::of_same_sense(face_sense),
                )],
                &null_spec,
            )
        });
    }

    // -----------------------------------------------------------------
    // The Euler doors' keys-only re-chart refusals (`Body::vouch_move`).
    // -----------------------------------------------------------------

    /// `face`'s outer loop, in cycle order from its first half-edge.
    fn outer_cycle(body: &Body<f64>, face: FaceKey) -> Vec<HalfEdgeKey> {
        let LoopBoundary::Cycle { first } = body
            .get_loop(body.get_face(face).unwrap().outer)
            .unwrap()
            .boundary
        else {
            panic!("the face's outer loop is a cycle")
        };
        body.loop_cycle(first).unwrap()
    }

    fn start_point(body: &Body<f64>, he: HalfEdgeKey) -> Point3<f64> {
        let v = body.get_half_edge(he).unwrap().start;
        *body.get_point(body.get_vertex(v).unwrap().point).unwrap()
    }

    /// The diagonal `mef` across `face`'s four-cornered outer loop: from
    /// its first half-edge's start to the corner two steps on, with a
    /// scaffold chord. Returns the site, the chord, and the two edges of
    /// the run `[he1 .. he2)` the new face takes, in run order.
    fn diagonal(body: &Body<f64>, face: FaceKey) -> (MefSite, EdgeCurveSpec<f64>, Vec<EdgeKey>) {
        let cycle = outer_cycle(body, face);
        assert_eq!(cycle.len(), 4, "a four-cornered loop");
        let (he1, he2) = (cycle[0], cycle[2]);
        let chord = EdgeCurveSpec::line_between(start_point(body, he1), start_point(body, he2));
        let run = cycle[..2]
            .iter()
            .map(|&he| body.get_half_edge(he).unwrap().edge)
            .collect();
        (MefSite::Chords { he1, he2 }, chord, run)
    }

    /// The membrane's loop as a ring of the cap (`kfmrh`), and its four
    /// edges in cycle order.
    fn demoted(body: &mut Body<f64>, top: FaceKey, membrane: FaceKey) -> (LoopKey, Vec<EdgeKey>) {
        let edges: Vec<EdgeKey> = outer_cycle(body, membrane)
            .into_iter()
            .map(|he| body.get_half_edge(he).unwrap().edge)
            .collect();
        let ring = body.kfmrh(top, membrane).unwrap().ring;
        (ring, edges)
    }

    fn tier3_kinds_include(body: &Body<f64>, want: &[&str], label: &str) {
        let at_rest = kinds(body);
        for kind in want {
            assert!(
                at_rest.contains(&(*kind).to_string()),
                "{label}: tier 3 reports {kind} at rest: {at_rest:?}"
            );
        }
    }

    /// **`mef` onto a chart of its own strands the run it moves** (the
    /// row's first witness). Across the brick's top cap between opposite
    /// corners, with `New` holding the cap's own plane, the run's two
    /// rim edges keep `Intersection`s naming the cap's key, which the
    /// new face no longer wears. The door refuses, naming both in run
    /// order, and writes nothing; through the lift the same call lands
    /// and tier 3 reports exactly those two at rest.
    #[test]
    fn mef_across_the_top_cap_onto_a_chart_of_its_own_strands_the_run() {
        let (mut body, top) = brick_and_top();
        let (site, chord, run) = diagonal(&body, top);
        let (cap, sense) = (cap_at(&body, top, 0.0), sense(&body, top));
        let swap = || FaceSurface::New {
            surface: cap.clone(),
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };

        let mut lifted = body.clone();
        // Lifts RechartStrandsDescriptions: the stranded run tier 3 reports at rest is the row.
        lifted
            .lifting_rechart_refusals_for_tests(|b| b.mef(site, chord.clone(), swap(), tol()))
            .unwrap();
        let errs = validate_geometric(&lifted, tol()).unwrap_err();
        let mut at_rest: Vec<EdgeKey> = errs
            .iter()
            .filter_map(|e| match e {
                ValidationError::DescriptionNotAdjacent { edge } => Some(*edge),
                _ => None,
            })
            .collect();
        at_rest.sort();
        let mut want = run.clone();
        want.sort();
        assert_eq!(at_rest, want, "tier 3 reports the run at rest: {errs:?}");

        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartStrandsDescriptions {
                door: RechartDoor::Mef,
                edges: run,
            },
            |b| b.mef(site, chord, swap(), tol()).unwrap_err(),
        );
    }

    /// **`mef` onto a chart its run's edges do not name is refused
    /// unvouched** (the inlay's `mef(Chords)` probe). Across the
    /// membrane between opposite corners onto a plane four units up, a
    /// scaffold chord: the run's two edges are images in the cap's
    /// chart, which the cap still wears, so nothing strands; neither
    /// names the new face's key. The door names both, and not the
    /// scaffold chord, and writes nothing; through the lift the call
    /// lands and tier 3 reports the new face's residuals at rest.
    #[test]
    fn mef_across_the_membrane_onto_a_far_plane_is_refused_unvouched() {
        let (mut body, _, membrane) = brick_with_inlay();
        let (site, chord, run) = diagonal(&body, membrane);
        let far = plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0));
        let sense = sense(&body, membrane);
        let swap = || FaceSurface::New {
            surface: far.clone(),
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };

        let mut lifted = body.clone();
        // Lifts RechartUnvouched: tier 3's verdict on the new face off its own boundary is the row.
        lifted
            .lifting_rechart_refusals_for_tests(|b| b.mef(site, chord.clone(), swap(), tol()))
            .unwrap();
        tier3_kinds_include(
            &lifted,
            &["PlanarFaceResidual", "PlanarBoundaryResidual"],
            "mef",
        );
        assert!(!kinds(&lifted).contains(&"DescriptionNotAdjacent".to_string()));

        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUnvouched {
                door: RechartDoor::Mef,
                face: membrane,
                edges: run,
                chord: false,
            },
            |b| b.mef(site, chord, swap(), tol()).unwrap_err(),
        );
    }

    /// A cylinder seed with a lone vertex on its rim, and two more
    /// shells whose seeds wear a second key on the same cylinder and a
    /// plane key, so every key is worn: the body, the seed, and the
    /// keys `(cylinder, second cylinder, plane)`, with the plane's
    /// payload.
    fn cylinder_seed() -> (
        Body<f64>,
        crate::euler::MvfsCreated,
        [SurfaceKey; 3],
        Surface<f64>,
    ) {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let mut body = Body::<f64>::new();
        let mut wear = |at: Point3<f64>, surface: &Surface<f64>| {
            let seed = body.mvfs(at, geom_brep::FaceSense::ALONG).unwrap();
            let key = body
                .set_face_surface(
                    seed.face,
                    FaceSurface::New {
                        surface: surface.clone(),
                        sense: geom_brep::FaceSense::ALONG,
                    },
                )
                .unwrap();
            (seed, key)
        };
        let (seed, cyl) = wear(Point3::new(1.0, 0.0, 0.0), &cylinder);
        let (_, cyl2) = wear(Point3::new(0.0, 1.0, 0.0), &cylinder);
        let (_, cap) = wear(Point3::new(3.0, 0.0, 0.0), &plane);
        (body, seed, [cyl, cyl2, cap], plane)
    }

    /// The unit rim circle at `z = 0`, described as the intersection of
    /// `s1` and `s2`.
    fn rim(s1: SurfaceKey, s2: SurfaceKey) -> EdgeCurveSpec<f64> {
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(Point3::new(-1.0, 0.0, 0.0)),
            },
            carrier: geom_brep::StatedCurve::new(geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            )),
            param_start: 0.0,
            param_end: core::f64::consts::TAU,
        }
    }

    /// **`mef`'s chord bounding a face on another key is asked the
    /// adjacency question [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) asks, against the two
    /// keys its faces will wear** (one decision, one variant). A lone
    /// vertex on a cylinder seed, its self-loop the rim circle:
    /// described as the cylinder's intersection with the plane, `mef`
    /// mints the cap onto the plane's key (the no-over-refusal half).
    /// Described against a second key on the same cylinder, which the
    /// parent does not wear, `mef` refuses as `set_edge_curve` refuses
    /// the same spec on the edge it minted; and onto a `New` key the
    /// intersection names a key the new face does not wear. Each refusal
    /// writes nothing. After the review's C3 probe (PR 3673).
    #[test]
    fn mefs_chord_is_asked_the_adjacency_question_set_edge_curve_asks() {
        let (mut body, seed, [cyl, cyl2, cap], plane) = cylinder_seed();
        let site = MefSite::Lone {
            r#loop: seed.r#loop,
        };
        let shared = FaceSurface::Shared {
            key: cap,
            sense: geom_brep::FaceSense::ALONG,
        };
        let refused = EulerOpError::DescriptionNotAdjacent {
            edge: crate::EdgeSubject::Minted,
        };

        let mut minted = body.clone();
        let made = minted
            .mef(site, rim(cyl, cap), shared.clone(), tol())
            .unwrap();
        assert_eq!(surf(&minted, made.face), cap);
        assert_err_deep_unchanged(
            &mut minted,
            &EulerOpError::DescriptionNotAdjacent {
                edge: crate::EdgeSubject::Keyed(made.edge),
            },
            |b| {
                b.set_edge_curve(made.edge, rim(cyl2, cap), tol())
                    .unwrap_err()
            },
        );

        assert_err_deep_unchanged(&mut body, &refused, |b| {
            b.mef(site, rim(cyl2, cap), shared.clone(), tol())
                .unwrap_err()
        });
        assert_err_deep_unchanged(&mut body, &refused, |b| {
            b.mef(
                site,
                rim(cyl, cap),
                FaceSurface::New {
                    surface: plane.clone(),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap_err()
        });
    }

    /// **Where the new face keeps the parent's key, `mef` takes a chord
    /// whose description names a key neither face wears, unasked** —
    /// pinned as it stands: the boolean pipeline's chord joins rely on
    /// it (`work/topo/minting-doors-take-a-callers-description-unasked-where-the-new-face-keeps-the-key`).
    /// The rim circle described as the cylinder's intersection with the
    /// plane, under `Inherit`, is `Ok`; and so is the chord across the
    /// described membrane as an image in a second key holding the cap's
    /// plane, which tier 3 reports `DescriptionNotAdjacent` at rest. The
    /// unit that closes this half flips the row. After the review's C3
    /// probe (PR 3673).
    #[test]
    fn under_inherit_mef_takes_a_chord_naming_a_key_neither_face_wears_unasked() {
        let not_adjacent = |body: &Body<f64>| -> Vec<EdgeKey> {
            validate_geometric(body, tol())
                .err()
                .unwrap_or_default()
                .iter()
                .filter_map(|e| match e {
                    ValidationError::DescriptionNotAdjacent { edge } => Some(*edge),
                    _ => None,
                })
                .collect()
        };

        let (mut body, seed, [cyl, _, cap], _) = cylinder_seed();
        let site = MefSite::Lone {
            r#loop: seed.r#loop,
        };
        let made = body.mef(site, rim(cyl, cap), FaceSurface::Inherit, tol());
        assert!(made.is_ok(), "the rim: {made:?}");

        let (mut body, top, membrane) = brick_with_inlay();
        let own = body.add_surface(cap_at(&body, top, 0.0));
        let (site, mut chord, _) = diagonal(&body, membrane);
        chord.description = EdgeDescriptionSpec::chart(own);
        let made = body.mef(site, chord, FaceSurface::Inherit, tol()).unwrap();
        assert_eq!(not_adjacent(&body), vec![made.edge], "the membrane's chord");
    }

    /// **A certified chord that names only the parent's key does not
    /// vouch for a face minted on another** — the chord's two arms of
    /// [`EulerOpError::RechartUnvouched`]. The chord across the
    /// membrane described as an image in the cap's chart is
    /// adjacency-coherent (it names the key the parent keeps), and
    /// names nothing the new face wears four units up. On the scaffold
    /// inlay it is refused alone; on the described inlay with the run's
    /// two edges, which name the cap too. Under `Inherit` it is taken.
    #[test]
    fn a_certified_chord_naming_only_the_parents_key_is_refused_unvouched() {
        for (label, (mut body, top, membrane), run_is_named) in [
            ("scaffold inlay", brick_with_scaffold_inlay(), false),
            ("described inlay", brick_with_inlay(), true),
        ] {
            let (site, mut chord, run) = diagonal(&body, membrane);
            chord.description = EdgeDescriptionSpec::chart(surf(&body, top));
            let far = FaceSurface::New {
                surface: plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0)),
                sense: geom_brep::FaceSense::of_same_sense(sense(&body, membrane)),
            };
            let edges = if run_is_named { run } else { vec![] };
            let (err, named) = if run_is_named {
                (
                    EulerOpError::RechartUnvouched {
                        door: RechartDoor::Mef,
                        face: membrane,
                        edges: edges.clone(),
                        chord: true,
                    },
                    format!("its certified edges {edges:?} and the chord it mints do not name"),
                )
            } else {
                (
                    EulerOpError::RechartUnvouched {
                        door: RechartDoor::Mef,
                        face: membrane,
                        edges: vec![],
                        chord: true,
                    },
                    "the certified chord it mints does not name".to_string(),
                )
            };
            assert!(
                err.render(geom_brep::recourse::Reading::Build)
                    .contains(&named),
                "{label}: {err_at}",
                err_at = err.render(geom_brep::recourse::Reading::Build)
            );
            assert_err_deep_unchanged(&mut body, &err, |b| {
                b.mef(site, chord.clone(), far.clone(), tol()).unwrap_err()
            });
            let made = body.mef(site, chord, FaceSurface::Inherit, tol());
            assert!(made.is_ok(), "{label}: {made:?}");
        }
    }

    /// **`mfkrh` onto a chart the ring's edges do not name is refused at
    /// both doors that take a chart** (the inlay's `mfkrh` probe). The
    /// membrane demoted into the cap (`kfmrh`, one key, so no move),
    /// its ring promoted onto a plane four units up: no edge strands,
    /// none names the new key. `mfkrh` and `mfkrh_minting` each name all
    /// four, in cycle order, and write nothing; through the lift `mfkrh`
    /// lands and tier 3 reports the promoted face's residuals at rest.
    /// `mfkrh_plug` takes the same ring: its new face is pending,
    /// and nothing is asked to vouch on a face with no chart.
    #[test]
    fn mfkrh_onto_a_far_plane_is_refused_unvouched_where_a_chart_is_taken() {
        let (mut body, top, membrane) = brick_with_inlay();
        let sense = sense(&body, membrane);
        let far = plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0));
        let (ring, edges) = demoted(&mut body, top, membrane);
        let swap = || FaceSurface::New {
            surface: far.clone(),
            sense: geom_brep::FaceSense::of_same_sense(sense),
        };
        let want = EulerOpError::RechartUnvouched {
            door: RechartDoor::Mfkrh,
            face: top,
            edges,
            chord: false,
        };

        let mut lifted = body.clone();
        // Lifts RechartUnvouched: tier 3's verdict on the promoted face off its own boundary is the row.
        lifted
            .lifting_rechart_refusals_for_tests(|b| b.mfkrh(ring, swap()))
            .unwrap();
        tier3_kinds_include(
            &lifted,
            &["PlanarFaceResidual", "PlanarBoundaryResidual"],
            "mfkrh",
        );
        assert!(!kinds(&lifted).contains(&"DescriptionNotAdjacent".to_string()));

        assert_err_deep_unchanged(&mut body, &want, |b| b.mfkrh(ring, swap()).unwrap_err());
        assert_err_deep_unchanged(&mut body, &want, |b| {
            b.mfkrh_minting(ring, swap(), tol()).unwrap_err()
        });
        let plugged = body.mfkrh_plug(ring, geom_brep::FaceSense::of_same_sense(sense));
        assert!(
            plugged.is_ok(),
            "the plug's new face is pending, so nothing is asked to vouch on it: {plugged:?}"
        );
    }

    /// **`ring_move` onto a face on a chart the ring's edges do not name
    /// is refused at both doors** (the inlay's `ring_move` probe). The
    /// demoted membrane's ring moved onto the brick's front face: no
    /// edge strands, none names the front's key. Both doors name all
    /// four and write nothing; through the lift the move lands and tier
    /// 3 reports the front's residuals at rest.
    #[test]
    fn ring_move_onto_the_front_face_is_refused_unvouched_at_both_doors() {
        let (mut body, top, membrane) = brick_with_inlay();
        let front = face_at(&body, 1, 0.0);
        let (ring, edges) = demoted(&mut body, top, membrane);
        let want = EulerOpError::RechartUnvouched {
            door: RechartDoor::RingMove,
            face: front,
            edges,
            chord: false,
        };

        let mut lifted = body.clone();
        // Lifts RechartUnvouched: tier 3's verdict on the front face holding a ring off its plane is the row.
        lifted
            .lifting_rechart_refusals_for_tests(|b| b.ring_move(ring, front))
            .unwrap();
        tier3_kinds_include(
            &lifted,
            &["PlanarFaceResidual", "PlanarBoundaryResidual"],
            "ring_move",
        );

        assert_err_deep_unchanged(&mut body, &want, |b| b.ring_move(ring, front).unwrap_err());
        assert_err_deep_unchanged(&mut body, &want, |b| {
            b.ring_move_minting(ring, front, tol()).unwrap_err()
        });
    }

    /// **No over-refusal on scaffolds.** The same three moves on the
    /// inlay before its edges are described: a scaffold carries no
    /// certificate, so it neither strands nor vouches, and every door
    /// takes the move.
    #[test]
    fn the_euler_doors_take_a_move_of_scaffold_edges_onto_any_chart() {
        let (body, top, membrane) = brick_with_scaffold_inlay();
        let far = plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0));
        let sense = sense(&body, membrane);
        let front = face_at(&body, 1, 0.0);

        let mut b = body.clone();
        let (site, chord, _) = diagonal(&b, membrane);
        let made = b.mef(
            site,
            chord,
            FaceSurface::New {
                surface: far.clone(),
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
            tol(),
        );
        assert!(made.is_ok(), "mef: {made:?}");

        let mut b = body.clone();
        let (ring, _) = demoted(&mut b, top, membrane);
        let made = b.mfkrh(
            ring,
            FaceSurface::New {
                surface: far,
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
        );
        assert!(made.is_ok(), "mfkrh: {made:?}");

        let mut b = body;
        let (ring, _) = demoted(&mut b, top, membrane);
        assert_eq!(b.ring_move(ring, front), Ok(()), "ring_move");
    }

    /// **No over-refusal on a certified ring that names its new key.**
    /// The membrane moved onto a key of its own holding the cap's plane,
    /// its four edges re-described as images in that chart (the body is
    /// valid at rest), then demoted into the cap and promoted back onto
    /// that key: every edge names the face it lands on, so `mfkrh`
    /// takes it, and the body is valid at rest again.
    #[test]
    fn mfkrh_takes_a_ring_back_onto_the_key_its_edges_name() {
        let (mut body, top, membrane) = inlay_on_own_key();
        let sense = sense(&body, membrane);
        let own = surf(&body, membrane);
        rests_but_for_its_one_plane(&body);

        // Lifts RechartStrandsDescriptions: a ring on the cap whose edges name `own` is the row's premise.
        let (ring, _) = body.lifting_rechart_refusals_for_tests(|b| demoted(b, top, membrane));
        let made = body
            .mfkrh(
                ring,
                FaceSurface::Shared {
                    key: own,
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
            )
            .unwrap();
        assert_eq!(surf(&body, made.face), own);
        rests_but_for_its_one_plane(&body);
    }

    /// **`kef` between two coplanar faces on distinct keys refuses the
    /// strand, and `kef_describing` carries it.** The top cap split along
    /// its diagonal, the chord described as an image in the cap's chart,
    /// one half moved onto a key of its own holding the same plane with
    /// its rim re-described there (valid at rest); then that half killed
    /// into the other. `kef` refuses naming the two rim edges it would
    /// move, which name the dying half's key; the describing twin
    /// refuses them unlisted, and takes them as
    /// [`Body::kef_carried_redescriptions`](crate::construction::Construct::kef_carried_redescriptions) states them, leaving the body
    /// valid at rest.
    #[test]
    fn kef_between_coplanar_faces_on_distinct_keys_refuses_the_strand_and_the_twin_carries_it() {
        let (mut body, top, half, he_minus) = half_cap_on_own_key();
        assert_ne!(surf(&body, half), surf(&body, top));

        let carried = body.kef_carried_redescriptions(he_minus).unwrap();
        let moved: Vec<EdgeKey> = carried.iter().map(|(e, _)| *e).collect();
        let mut rim = edges_naming(&body, surf(&body, half));
        let mut sorted = moved.clone();
        rim.sort();
        sorted.sort();
        assert_eq!(rim.len(), 2, "the half's two rim edges");
        assert_eq!(
            sorted, rim,
            "the restater carries exactly the stranded rim edges"
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartStrandsDescriptions {
                door: RechartDoor::Kef,
                edges: moved.clone(),
            },
            |b| b.kef(he_minus).unwrap_err(),
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUndescribed {
                door: RechartDoor::KefDescribing,
                edges: moved.clone(),
            },
            |b| b.kef_describing(he_minus, &[], tol()).unwrap_err(),
        );
        body.kef_describing(he_minus, &carried, tol()).unwrap();
        assert_eq!(validate_geometric(&body, tol()), Ok(()));
    }

    /// The 4 × 2 × 2 block with one square through-hole, its faces
    /// described as intersections, and its top face (`z = 2`), which
    /// holds the hole's rim as a ring whose edges name the top's key and
    /// a wall's: a promotion or a move off the top strands every one.
    fn holed_top() -> (Body<f64>, FaceKey, LoopKey) {
        let mut body = crate::test_support_fixtures::holed_block::<f64>(4.0, &[2.0], tol());
        crate::test_support_fixtures::describe_as_intersections(&mut body, tol());
        let top = face_at(&body, 2, 2.0);
        let ring = body.get_face(top).unwrap().rings[0];
        (body, top, ring)
    }

    /// [`brick_with_inlay`] with the membrane moved onto a key of its
    /// own holding the cap's plane, its edges re-described as images in
    /// that chart: valid at rest, and a demotion into the cap strands
    /// every membrane edge.
    fn inlay_on_own_key() -> (Body<f64>, FaceKey, FaceKey) {
        let (mut body, top, membrane) = brick_with_inlay();
        let sense = sense(&body, membrane);
        let own = body.add_surface(cap_at(&body, top, 0.0));
        let specs: Vec<_> = edges_of_face(&body, membrane)
            .into_iter()
            .map(|edge| {
                let on_own = EdgeDescriptionSpec::chart(own);
                (edge, Redescription::KeepsCurve(on_own))
            })
            .collect();
        body.set_face_surfaces_describing(
            vec![Rechart::shared(
                own,
                membrane,
                geom_brep::FaceSense::of_same_sense(sense),
            )],
            &specs,
            tol(),
        )
        .unwrap();
        (body, top, membrane)
    }

    /// The brick with its top cap's back, left and right rim edges
    /// described as images in their walls' charts, and the cap's half
    /// of its front rim edge: a kill of that edge moves the three onto
    /// the front face, which no description of theirs names, and
    /// strands none.
    fn top_over_front() -> (Body<f64>, FaceKey, HalfEdgeKey) {
        let (mut body, top) = brick_and_top();
        let front = face_at(&body, 1, 0.0);
        let mut killed = None;
        for he in outer_cycle(&body, top) {
            let edge = body.get_half_edge(he).unwrap().edge;
            let [plus, minus] = faces_of(&body, edge);
            let wall = if plus == top { minus } else { plus };
            if wall == front {
                killed = Some(he);
                continue;
            }
            let mut spec = restated(&body, edge);
            spec.description = EdgeDescriptionSpec::chart(surf(&body, wall));
            body.set_edge_curve(edge, spec, tol()).unwrap();
        }
        (body, front, killed.unwrap())
    }

    /// **`kfmrh_describing` carries the strand `kfmrh` refuses.** The
    /// membrane on a key of its own, its edges images in that chart,
    /// demoted into the cap: `kfmrh` refuses naming all four, and the
    /// describing twin takes them as
    /// [`Body::kfmrh_carried_redescriptions`](crate::construction::Construct::kfmrh_carried_redescriptions) states them on the cap's
    /// key, reaping the membrane's key, and tier 3 reports none of them
    /// naming a chart neither side wears, where the lifted kill strands
    /// all four. (The demoted ring winds as the outer loop it was, and
    /// its edges bound the cap on both sides, which tier 3 reports
    /// either way.)
    #[test]
    fn kfmrh_describing_carries_the_strand_kfmrh_refuses() {
        let (mut body, top, membrane) = inlay_on_own_key();
        let own = surf(&body, membrane);
        let carried = body.kfmrh_carried_redescriptions(top, membrane).unwrap();
        let moved: Vec<EdgeKey> = carried.iter().map(|(e, _)| *e).collect();
        assert_eq!(moved.len(), 4, "the membrane's four edges");
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartStrandsDescriptions {
                door: RechartDoor::Kfmrh,
                edges: moved.clone(),
            },
            |b| b.kfmrh(top, membrane).unwrap_err(),
        );
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::RechartUndescribed {
                door: RechartDoor::KfmrhDescribing,
                edges: moved[1..].to_vec(),
            },
            |b| {
                b.kfmrh_describing(top, membrane, &carried[..1], tol())
                    .unwrap_err()
            },
        );
        let mut lifted = body.clone();
        // Lifts RechartStrandsDescriptions: the keys-only kill's strands are the contrast the row draws.
        lifted
            .lifting_rechart_refusals_for_tests(|b| b.kfmrh(top, membrane))
            .unwrap();
        let fused = body
            .kfmrh_describing(top, membrane, &carried, tol())
            .unwrap();
        assert_eq!(
            fused.killed_surface,
            Some(own),
            "nothing names the membrane's key"
        );
        let strands = |b: &Body<f64>| {
            validate_geometric(b, tol())
                .unwrap_err()
                .into_iter()
                .filter(|e| match e {
                    ValidationError::DescriptionNotAdjacent { edge } => {
                        let (plus, minus) =
                            crate::readback::edge_sides(b, *edge).unwrap().surfaces();
                        match restated(b, *edge).description {
                            EdgeDescriptionSpec::Chart { surface, .. } => {
                                surface != plus && surface != minus
                            }
                            _ => true,
                        }
                    }
                    _ => false,
                })
                .count()
        };
        assert_eq!(
            (strands(&lifted), strands(&body)),
            (4, 0),
            "the keys-only kill strands all four, the twin none"
        );
    }

    /// **A describing kill re-describes only what it moves, and reads a
    /// plane's residuals where no key vouches.** The cap's back, left
    /// and right rim edges imaged in their walls' charts, the cap killed
    /// into the front face: listing the bottom's edge, which the kill
    /// does not move, is refused; with nothing listed, nothing strands
    /// and the three moved edges lie off the front plane, which the
    /// twin reads and refuses (`RechartOffBoundary`), where the keys-only
    /// kill refuses them unvouched.
    #[test]
    fn a_describing_kill_lists_only_moved_edges_and_reads_a_planes_residuals() {
        let (mut body, front, killed) = top_over_front();
        let bottom = face_at(&body, 2, 0.0);
        let unmoved = edges_of_face(&body, bottom)[0];
        let spec = restated(&body, unmoved).description;
        assert_err_deep_unchanged(
            &mut body,
            &EulerOpError::NotMovedEdge {
                door: RechartDoor::KefDescribing,
                edge: unmoved,
            },
            |b| {
                b.kef_describing(killed, &[(unmoved, spec.clone())], tol())
                    .unwrap_err()
            },
        );
        let refused = body.kef_describing(killed, &[], tol()).unwrap_err();
        assert!(
            matches!(
                refused,
                EulerOpError::RechartOffBoundary {
                    door: RechartDoor::KefDescribing,
                    face,
                    ..
                } if face == front
            ),
            "{refused:?}"
        );
        assert!(
            matches!(
                body.kef(killed),
                Err(EulerOpError::RechartUnvouched {
                    door: RechartDoor::Kef,
                    face,
                    ..
                }) if face == front
            ),
            "the keys-only kill reads no residual"
        );
    }

    /// The brick with every edge of the front face and of the top cap
    /// described as an image in a chart other than the cap's — a wall's,
    /// the bottom's, or the front's for the edge they share — and the
    /// front's half of that shared edge: a kill of it moves the front's
    /// other three edges onto the cap, and strands none.
    fn front_imaged_off_the_cap() -> (Body<f64>, FaceKey, FaceKey, HalfEdgeKey) {
        let (mut body, top) = brick_and_top();
        let front = face_at(&body, 1, 0.0);
        let mut killed = None;
        for he in outer_cycle(&body, front) {
            let edge = body.get_half_edge(he).unwrap().edge;
            if faces_of(&body, edge).contains(&top) {
                killed = Some(he);
            }
        }
        let mut edges = edges_of_face(&body, front);
        edges.extend(edges_of_face(&body, top));
        for edge in edges {
            let [plus, minus] = faces_of(&body, edge);
            let chart = match [plus, minus] {
                [a, b] if [a, b].contains(&top) && [a, b].contains(&front) => front,
                [a, b] if a == top || a == front => b,
                [a, _] => a,
            };
            let mut spec = restated(&body, edge);
            spec.description = EdgeDescriptionSpec::chart(surf(&body, chart));
            body.set_edge_curve(edge, spec, tol()).unwrap();
        }
        (body, top, front, killed.unwrap())
    }

    /// **A kill onto a pending face asks nothing to vouch on it.** The
    /// front face killed into the cap: on the cap's own plane, the
    /// front's three other edges land on a chart none of them names, and
    /// `kef` refuses them unvouched; with the cap first moved onto the
    /// pending slot, which none of its edges names, the
    /// same kill is taken, since nothing vouches on a face with no chart.
    #[test]
    fn a_kill_onto_a_pending_face_asks_nothing_to_vouch_on_it() {
        let (mut body, top, front, killed) = front_imaged_off_the_cap();
        let refused = body.clone().kef(killed);
        assert!(
            matches!(
                refused,
                Err(EulerOpError::RechartUnvouched {
                    door: RechartDoor::Kef,
                    face,
                    ..
                }) if face == top
            ),
            "{refused:?}"
        );
        let sense = sense(&body, top);
        body.set_face_surface(
            top,
            FaceSurface::Pending {
                sense: geom_brep::FaceSense::of_same_sense(sense),
            },
        )
        .unwrap();
        let fused = body.kef(killed).unwrap();
        assert_eq!(fused.killed_face, front);
    }

    /// **Each Euler door's refusals end in its own lever** (D4 ¶1 (i)):
    /// a minting door names the chart it mints the face on, a moving
    /// door the face it moves the loop onto, a kill its describing twin,
    /// and the plug, whose caller picks no chart, the door that takes
    /// one. Each door's strand text and unvouched text is raised for
    /// real, at that door, and pinned apart; the plug's face is
    /// pending, so it raises only the strand.
    #[test]
    fn the_euler_doors_refusals_end_in_their_own_lever() {
        let mint = "Recourse: mint the face on a chart its certified edges name, or mint it on \
                    its parent's chart and move it with set_face_surfaces_describing, which \
                    certifies each re-description it is handed against the new chart";
        let mint_strand = "Recourse: mint the face on the chart those edges name, then move it \
                           onto its own (set_face_surfaces_describing takes their \
                           re-descriptions under a band, and carried_redescriptions states the \
                           stored ones there)";
        let moving = "Recourse: move the loop onto a face on a chart its edges name";
        let moving_strand = "Recourse: move the loop onto a face on the chart its edges name";
        let kill = "Recourse: kill with kef_describing, which certifies each re-description it is \
                    handed against that chart and reads a plane's residuals";
        let kill_strand = "Recourse: kill the edge with kef_describing, which takes their \
                           re-descriptions on the surviving face's chart under a band \
                           (kef_carried_redescriptions states the stored ones there)";
        let fuse = "Recourse: kill with kfmrh_describing, which certifies each re-description \
                    it is handed against that chart and reads a plane's residuals";
        let fuse_strand = "Recourse: kill the face with kfmrh_describing, which takes their \
                           re-descriptions on the surviving face's chart under a band \
                           (kfmrh_carried_redescriptions states the stored ones there)";
        let plug_strand = "Recourse: promote the ring with mfkrh onto the chart those edges name";

        let (mut body, top) = brick_and_top();
        let (site, chord, _) = diagonal(&body, top);
        let new = FaceSurface::New {
            surface: cap_at(&body, top, 0.0),
            sense: geom_brep::FaceSense::of_same_sense(sense(&body, top)),
        };
        let mef_strands = body.mef(site, chord, new, tol()).unwrap_err();

        let (mut body, _, membrane) = brick_with_inlay();
        let (site, chord, _) = diagonal(&body, membrane);
        let far = FaceSurface::New {
            surface: plane_moved(&body, membrane, Vec3::new(0.0, 0.0, 4.0)),
            sense: geom_brep::FaceSense::ALONG,
        };
        let mef = body.mef(site, chord, far.clone(), tol()).unwrap_err();

        let (mut body, top, membrane) = brick_with_inlay();
        let front = face_at(&body, 1, 0.0);
        let (ring, _) = demoted(&mut body, top, membrane);
        let mfkrh = body.mfkrh(ring, far.clone()).unwrap_err();
        let ring_move = body.ring_move(ring, front).unwrap_err();

        let (mut body, _, membrane) = brick_with_inlay();
        let front = face_at(&body, 1, 0.0);
        let kfmrh = body.kfmrh(front, membrane).unwrap_err();
        let (mut body, top, membrane) = inlay_on_own_key();
        let kfmrh_strands = body.kfmrh(top, membrane).unwrap_err();

        let (mut body, _, killed) = top_over_front();
        let kef = body.kef(killed).unwrap_err();
        let (mut body, top) = brick_and_top();
        let (site, chord, _) = diagonal(&body, top);
        let split = body.mef(site, chord, FaceSurface::Inherit, tol()).unwrap();
        let charts = vec![Rechart::new(
            cap_at(&body, top, 0.0),
            split.face,
            geom_brep::FaceSense::of_same_sense(sense(&body, top)),
        )];
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
        body.set_face_surfaces_describing(charts, &specs, tol())
            .unwrap();
        let kef_strands = body.kef(split.he_minus).unwrap_err();

        let (mut body, top, ring) = holed_top();
        let bottom = face_at(&body, 2, 0.0);
        let lid = FaceSurface::New {
            surface: cap_at(&body, top, 1.0),
            sense: geom_brep::FaceSense::of_same_sense(sense(&body, top)),
        };
        let mfkrh_strands = body.mfkrh(ring, lid).unwrap_err();
        let plug_strands = body
            .mfkrh_plug(ring, geom_brep::FaceSense::ALONG)
            .unwrap_err();
        let ring_move_strands = body.ring_move(ring, bottom).unwrap_err();

        for (label, err, door, strands, lever) in [
            ("mef", mef_strands, RechartDoor::Mef, true, mint_strand),
            ("mef", mef, RechartDoor::Mef, false, mint),
            (
                "mfkrh",
                mfkrh_strands,
                RechartDoor::Mfkrh,
                true,
                mint_strand,
            ),
            ("mfkrh", mfkrh, RechartDoor::Mfkrh, false, mint),
            (
                "mfkrh_plug",
                plug_strands,
                RechartDoor::MfkrhPlug,
                true,
                plug_strand,
            ),
            ("kef", kef_strands, RechartDoor::Kef, true, kill_strand),
            ("kef", kef, RechartDoor::Kef, false, kill),
            (
                "kfmrh",
                kfmrh_strands,
                RechartDoor::Kfmrh,
                true,
                fuse_strand,
            ),
            ("kfmrh", kfmrh, RechartDoor::Kfmrh, false, fuse),
            (
                "ring_move",
                ring_move_strands,
                RechartDoor::RingMove,
                true,
                moving_strand,
            ),
            ("ring_move", ring_move, RechartDoor::RingMove, false, moving),
        ] {
            let raised = match err {
                EulerOpError::RechartStrandsDescriptions { door, .. } => (door, true),
                EulerOpError::RechartUnvouched { door, .. } => (door, false),
                _ => panic!("{label}: a re-chart refusal, got {err:?}"),
            };
            assert_eq!(raised, (door, strands), "{label}: {err:?}");
            let text = err.render(geom_brep::recourse::Reading::Build);
            assert!(text.starts_with(&format!("{label}: ")), "{label}: {text}");
            assert!(text.ends_with(lever), "{label}: {text}");
        }
    }

    /// **`mfkrh_plug` refuses only a strand, and its lever is the door
    /// that takes a chart.** The plug refuses a ring its pending face
    /// strands (the hole's rim, whose edges' `Intersection`s name the
    /// top), writing nothing; the move the refusal names, `mfkrh` onto
    /// the chart the ring's edges name — here the demoting face's own,
    /// `Inherit` — is taken. A ring whose edges are images in the cap's
    /// chart (the demoted membrane) strands nothing on the pending face,
    /// and nothing is asked to vouch on a pending face: the plug takes
    /// it, and so does the describing door moving the membrane, so
    /// promoted, onto a pending slot with no re-descriptions.
    #[test]
    fn mfkrh_plug_refuses_a_strand_and_asks_nothing_on_its_pending_face() {
        let (mut body, _, ring) = holed_top();
        let stranded = body
            .mfkrh_plug(ring, geom_brep::FaceSense::ALONG)
            .unwrap_err();
        assert!(
            matches!(
                stranded,
                EulerOpError::RechartStrandsDescriptions {
                    door: RechartDoor::MfkrhPlug,
                    ..
                }
            ),
            "{stranded:?}"
        );
        assert_err_deep_unchanged(&mut body, &stranded, |b| {
            b.mfkrh_plug(ring, geom_brep::FaceSense::ALONG).unwrap_err()
        });
        let made = body.mfkrh(ring, FaceSurface::Inherit);
        assert!(made.is_ok(), "the hole's rim: {made:?}");

        let (mut body, top, membrane) = brick_with_inlay();
        let (ring, _) = demoted(&mut body, top, membrane);
        let mut described = body.clone();
        let plugged = body.mfkrh_plug(ring, geom_brep::FaceSense::ALONG);
        assert!(plugged.is_ok(), "the membrane's images: {plugged:?}");
        let made = described.mfkrh(ring, FaceSurface::Inherit).unwrap();
        let pending = described.add_pending_surface();
        let moved = described.set_face_surfaces_describing(
            vec![Rechart::shared(
                pending,
                made.face,
                geom_brep::FaceSense::of_same_sense(sense(&described, made.face)),
            )],
            &[],
            tol(),
        );
        assert!(
            moved.is_ok(),
            "the describing door asks nothing on a pending face either: {moved:?}"
        );
    }

    /// The cap split on its diagonal, the new half on a key of its own
    /// holding the cap's plane, its two rim edges re-described as images
    /// in that chart: valid at rest, and `kef` of the split's
    /// `he_minus` strands both rim edges onto the cap's key.
    fn half_cap_on_own_key() -> (Body<f64>, FaceKey, FaceKey, HalfEdgeKey) {
        let (mut body, top) = brick_and_top();
        let (site, chord, _) = diagonal(&body, top);
        let sense = sense(&body, top);
        let split = body.mef(site, chord, FaceSurface::Inherit, tol()).unwrap();
        let cap = surf(&body, top);
        let mut spec = restated(&body, split.edge);
        spec.description = EdgeDescriptionSpec::chart(cap);
        body.set_edge_curve(split.edge, spec, tol()).unwrap();
        let charts = vec![Rechart::new(
            cap_at(&body, top, 0.0),
            split.face,
            geom_brep::FaceSense::of_same_sense(sense),
        )];
        let specs = Redescription::keeping_curves(body.carried_redescriptions(&charts).unwrap());
        body.set_face_surfaces_describing(charts, &specs, tol())
            .unwrap();
        rests_but_for_its_one_plane(&body);
        (body, top, split.face, split.he_minus)
    }

    /// Valid at rest but for check 12: the fixture's planar faces either
    /// side of an edge are one plane facing one way, a pair the merge
    /// would make one face, which no door ships and a hand-built fixture
    /// does.
    #[track_caller]
    fn rests_but_for_its_one_plane(body: &Body<f64>) {
        let rest = crate::test_support::but_mergeable_at(
            validate_geometric(body, tol()),
            &crate::test_support::glued_edges(body, geom_core::Tol::witness()),
        );
        assert!(
            rest.is_empty(),
            "valid at rest but for its one plane: {rest:?}"
        );
    }

    /// `op`'s refusal, with the body deep-unchanged by it.
    fn refused(
        body: &mut Body<f64>,
        op: impl FnOnce(&mut Body<f64>) -> EulerOpError,
    ) -> EulerOpError {
        let before = deep_snapshot(body);
        let err = op(body);
        assert_eq!(deep_snapshot(body), before, "body changed on Err: {err:?}");
        err
    }

    /// **A describing kill refuses a stale listing, then a duplicate,
    /// then one not adjacent once the move lands**, at `kef_describing`,
    /// and the first two at `kfmrh_describing`, each writing nothing.
    /// Each listing is otherwise the restater's own, which the door
    /// takes.
    #[test]
    fn a_describing_kill_refuses_a_stale_then_a_duplicate_then_a_non_adjacent_listing() {
        let (mut body, _, _, he) = half_cap_on_own_key();
        let carried = body.kef_carried_redescriptions(he).unwrap();
        let (e0, d0) = carried[0].clone();
        let stale = refused(&mut body, |b| {
            b.kef_describing(he, &[(EdgeKey::default(), d0.clone())], tol())
                .unwrap_err()
        });
        assert!(
            matches!(
                stale,
                EulerOpError::Argument(crate::BadArgument::Stale { .. })
            ),
            "kef_describing, stale: {stale:?}"
        );
        let duplicate = refused(&mut body, |b| {
            b.kef_describing(he, &[(e0, d0.clone()), (e0, d0.clone())], tol())
                .unwrap_err()
        });
        assert_eq!(
            duplicate,
            EulerOpError::DuplicateRedescription { edge: e0 },
            "kef_describing, duplicate"
        );
        let bottom = surf(&body, face_at(&body, 2, 0.0));
        let apart = refused(&mut body, |b| {
            b.kef_describing(he, &[(e0, EdgeDescriptionSpec::chart(bottom))], tol())
                .unwrap_err()
        });
        assert_eq!(
            apart,
            EulerOpError::DescriptionNotAdjacent {
                edge: crate::EdgeSubject::Keyed(e0)
            },
            "kef_describing, not adjacent"
        );

        let (mut body, top, membrane) = inlay_on_own_key();
        let carried = body.kfmrh_carried_redescriptions(top, membrane).unwrap();
        let (e0, d0) = carried[0].clone();
        let stale = refused(&mut body, |b| {
            b.kfmrh_describing(top, membrane, &[(EdgeKey::default(), d0.clone())], tol())
                .unwrap_err()
        });
        assert!(
            matches!(
                stale,
                EulerOpError::Argument(crate::BadArgument::Stale { .. })
            ),
            "kfmrh_describing, stale: {stale:?}"
        );
        let duplicate = refused(&mut body, |b| {
            b.kfmrh_describing(top, membrane, &[(e0, d0.clone()), (e0, d0.clone())], tol())
                .unwrap_err()
        });
        assert_eq!(
            duplicate,
            EulerOpError::DuplicateRedescription { edge: e0 },
            "kfmrh_describing, duplicate"
        );
        body.kfmrh_describing(top, membrane, &carried, tol())
            .unwrap();
    }

    /// **A describing kill refuses a null edge listed**: a null spur
    /// hung in the moving remnant has no certified curve to re-describe,
    /// and the door writes nothing.
    #[test]
    fn a_describing_kill_refuses_a_null_edge_listed() {
        let (mut body, _, half, he) = half_cap_on_own_key();
        let at = outer_cycle(&body, half)[1];
        let null = body
            .mev_null(
                crate::construction::MevSite::Fan { he1: at, he2: at },
                crate::construction::NewVertexSide::Above,
            )
            .unwrap();
        let null_edge = body.get_half_edge(null.he_plus).unwrap().edge;
        let curve = body.get_edge(null_edge).unwrap().curve;
        let chart = EdgeDescriptionSpec::chart(surf(&body, half));
        let err = refused(&mut body, |b| {
            b.kef_describing(he, &[(null_edge, chart)], tol())
                .unwrap_err()
        });
        assert_eq!(err, EulerOpError::NoCarrierCurve { curve });
    }

    /// **A describing kill refuses a listed spec that does not
    /// certify**: a cap edge listed as an image in the front face's
    /// chart, which it does not lie in, is `DescriptionUncertified` naming
    /// that edge, and the door writes nothing.
    #[test]
    fn a_describing_kill_refuses_a_listed_spec_that_does_not_certify() {
        let (mut body, front, killed) = top_over_front();
        let top = face_at(&body, 2, 1.0);
        let killed_edge = body.get_half_edge(killed).unwrap().edge;
        let moved = edges_of_face(&body, top)
            .into_iter()
            .find(|e| *e != killed_edge)
            .unwrap();
        let chart = EdgeDescriptionSpec::chart(surf(&body, front));
        let err = refused(&mut body, |b| {
            b.kef_describing(killed, &[(moved, chart)], tol())
                .unwrap_err()
        });
        assert!(
            matches!(
                err,
                EulerOpError::DescriptionUncertified {
                    edge: crate::EdgeSubject::Keyed(edge),
                    ..
                } if edge == moved
            ),
            "{err:?}"
        );
    }

    /// **A kill onto a curved chart no moved edge names is refused
    /// unvouched at both doors**: the front face killed into the cap
    /// after the cap moves onto a NURBS plane, whose residuals are not
    /// read, so the describing twin listing nothing refuses as `kef`
    /// does, each writing nothing.
    #[test]
    fn a_kill_onto_a_curved_chart_is_refused_unvouched_at_both_doors() {
        let (mut body, top, _, killed) = front_imaged_off_the_cap();
        let sense = sense(&body, top);
        body.lifting_rechart_refusals_for_tests(|b| {
            b.set_face_surface(
                top,
                FaceSurface::New {
                    surface: nurbs_plane(1.0),
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
            )
        })
        .unwrap();
        for (door, err) in [
            (
                RechartDoor::KefDescribing,
                refused(&mut body, |b| {
                    b.kef_describing(killed, &[], tol()).unwrap_err()
                }),
            ),
            (
                RechartDoor::Kef,
                refused(&mut body, |b| b.kef(killed).unwrap_err()),
            ),
        ] {
            assert!(
                matches!(
                    err,
                    EulerOpError::RechartUnvouched { door: d, face, .. } if d == door && face == top
                ),
                "{door:?}: {err:?}"
            );
        }
    }

    /// **A pending landing still asks the strand**: with the cap on
    /// a pending slot, the half's rim edges, images in
    /// the half's own chart, are stranded by the kill all the same, so
    /// `kef` refuses them as stranded and its twin listing nothing
    /// refuses them undescribed.
    #[test]
    fn a_pending_landing_still_asks_the_strand_at_both_kills() {
        let (mut body, top, _, he) = half_cap_on_own_key();
        let sense = sense(&body, top);
        body.lifting_rechart_refusals_for_tests(|b| {
            b.set_face_surface(
                top,
                FaceSurface::Pending {
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                },
            )
        })
        .unwrap();
        assert!(body.key_is_pending(surf(&body, top)));
        let err = refused(&mut body, |b| b.kef(he).unwrap_err());
        assert!(
            matches!(
                err,
                EulerOpError::RechartStrandsDescriptions {
                    door: RechartDoor::Kef,
                    ..
                }
            ),
            "{err:?}"
        );
        let err = refused(&mut body, |b| b.kef_describing(he, &[], tol()).unwrap_err());
        assert!(
            matches!(
                err,
                EulerOpError::RechartUndescribed {
                    door: RechartDoor::KefDescribing,
                    ..
                }
            ),
            "{err:?}"
        );
    }

    /// **The describing door moving a face onto an existing pending
    /// key asks nothing**: the promoted membrane, its edges images in
    /// the cap's chart, shared onto a pending key already in the
    /// arena, listing nothing, lands there.
    #[test]
    fn the_describing_door_onto_a_shared_pending_key_asks_nothing() {
        let (mut body, top, membrane) = brick_with_inlay();
        let (ring, _) = demoted(&mut body, top, membrane);
        let made = body.mfkrh(ring, FaceSurface::Inherit).unwrap();
        let pending = body.add_pending_surface();
        let sense = sense(&body, made.face);
        let moved = body.set_face_surfaces_describing(
            vec![Rechart::shared(
                pending,
                made.face,
                geom_brep::FaceSense::of_same_sense(sense),
            )],
            &[],
            tol(),
        );
        assert!(moved.is_ok(), "{moved:?}");
        assert_eq!(surf(&body, made.face), pending);
    }

    /// **Every re-chart door's refusals render**, each leading with the
    /// door's name and ending in a recourse: a caller can build either
    /// refusal at any door, the describing ones' strand included.
    #[test]
    fn every_rechart_doors_refusals_render() {
        let doors = [
            RechartDoor::SetFaceSurface,
            RechartDoor::Mef,
            RechartDoor::Mfkrh,
            RechartDoor::MfkrhPlug,
            RechartDoor::RingMove,
            RechartDoor::SetFaceSurfacesDescribing,
            RechartDoor::Kef,
            RechartDoor::KefDescribing,
            RechartDoor::Kfmrh,
            RechartDoor::KfmrhDescribing,
        ];
        for door in doors {
            let strands = EulerOpError::RechartStrandsDescriptions {
                door,
                edges: vec![EdgeKey::default()],
            }
            .render(geom_brep::recourse::Reading::Build);
            let unvouched = EulerOpError::RechartUnvouched {
                door,
                face: FaceKey::default(),
                edges: vec![EdgeKey::default()],
                chord: false,
            }
            .render(geom_brep::recourse::Reading::Build);
            for text in [&strands, &unvouched] {
                assert!(
                    text.starts_with(&format!("{}: ", door.name())) && text.contains("Recourse: "),
                    "{door:?}: {text}"
                );
            }
        }
        for (door, restater) in [
            (
                RechartDoor::SetFaceSurfacesDescribing,
                "carried_redescriptions",
            ),
            (RechartDoor::KefDescribing, "kef_carried_redescriptions"),
            (RechartDoor::KfmrhDescribing, "kfmrh_carried_redescriptions"),
        ] {
            let text = EulerOpError::RechartStrandsDescriptions {
                door,
                edges: vec![EdgeKey::default()],
            }
            .render(geom_brep::recourse::Reading::Build);
            assert!(
                text.contains(&format!("({restater} states")),
                "{door:?}: {text}"
            );
        }
    }

    /// Arena entries every orphan pass visits across one door call that
    /// offsets each face of an `n`-gon prism together.
    fn orphan_visits_offsetting_an_ngon_prism(n: usize) -> usize {
        let profile: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let t = core::f64::consts::TAU * k as f64 / n as f64;
                (t.cos(), t.sin())
            })
            .collect();
        let mut body = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol()).body;
        let moves: Vec<crate::ChartMove<f64>> = body
            .faces()
            .map(|(f, _)| crate::ChartMove {
                faces: vec![f],
                distance: 0.01,
            })
            .collect();
        crate::body::ORPHAN_PASS_VISITS.with(|v| v.set(0));
        crate::offset_planes_together(
            &mut body,
            &moves,
            geom_core::Band::linear(tol()).unwrap(),
            tol(),
        )
        .unwrap();
        crate::body::ORPHAN_PASS_VISITS.with(core::cell::Cell::get)
    }

    /// Edges [`Body::rechart_edges`] visits while
    /// [`Body::carried_redescriptions`] and [`Body::stranded_by`] read a
    /// re-chart of one side face of an `n`-gon prism onto a parallel
    /// plane.
    fn rechart_visits_moving_one_side_of_an_ngon_prism(n: usize) -> usize {
        let profile: Vec<(f64, f64)> = (0..n)
            .map(|k| {
                let t = core::f64::consts::TAU * k as f64 / n as f64;
                (t.cos(), t.sin())
            })
            .collect();
        let body = crate::test_support_fixtures::prism::<f64>(&profile, 1.0, tol()).body;
        let side = body
            .faces()
            .map(|(f, _)| f)
            .find(|&f| body.proven_face(f).half_edges().len() == 4)
            .expect("a prism has quadrilateral sides");
        let Ok(&Surface::Plane { frame, .. }) = body.get_surface(surf(&body, side)) else {
            panic!("a prism's side is a plane")
        };
        let normal = frame.axis();
        let charts = vec![Rechart::new(
            plane_moved(&body, side, normal * 0.01),
            side,
            geom_brep::FaceSense::of_same_sense(sense(&body, side)),
        )];
        super::RECHART_EDGE_VISITS.with(|v| v.set(0));
        let carried = body.carried_redescriptions(&charts).unwrap();
        let stranded = body.stranded_by(&charts).unwrap();
        assert!(
            !carried.is_empty() || !stranded.is_empty(),
            "the side's edges are read"
        );
        super::RECHART_EDGE_VISITS.with(core::cell::Cell::get)
    }

    /// **The re-chart's edge walks are driven by the moved faces, not
    /// by the edge arena.** `carried_redescriptions` and `stranded`
    /// walk only the edges with a half on a moved face
    /// (`Body::moved_edges`). Moving one quadrilateral side visits its
    /// four edges in each walk, whatever the prism's size; a walk over
    /// `self.edges.keys()` would visit 3n edges in each and grow
    /// fourfold here.
    #[test]
    fn the_recharts_edge_walk_scales_with_the_moved_faces() {
        let small = rechart_visits_moving_one_side_of_an_ngon_prism(16);
        let large = rechart_visits_moving_one_side_of_an_ngon_prism(64);
        println!("re-chart edge visits: n = 16 -> {small}, n = 64 -> {large}");
        assert_eq!(small, 8, "two walks over the side's four edges");
        assert_eq!(
            large, small,
            "a prism four times as large visits {large} edges in the re-chart walks against \
             {small}: the walks read the arena, not the moved faces"
        );
    }

    /// **The orphan pass is driven by the writes, not by writes × body.**
    /// Offsetting every face of a prism re-describes every edge and
    /// re-charts every face, so a pass that scanned the arenas once per
    /// released key would visit about 4² = 16 times the entries on a
    /// prism four times as large; one batched pass per setter call
    /// visits about 4 times as many. Counted, not timed: the counter is
    /// every arena entry `Body::remove_*_if_orphaned` and the batched
    /// pass read.
    #[test]
    fn orphan_sweep_scales_with_the_writes() {
        let small = orphan_visits_offsetting_an_ngon_prism(16);
        let large = orphan_visits_offsetting_an_ngon_prism(64);
        println!("orphan-pass arena visits: n = 16 -> {small}, n = 64 -> {large}");
        assert!(small > 0, "the door runs an orphan pass");
        assert!(
            large * 10 <= small * 45,
            "a prism four times as large visits {large} arena entries in its orphan passes \
             against {small}: more than 4.5 times as many, so the pass grows faster than the \
             writes"
        );
    }

    /// **A shared row's image follows its wall through a renaming that
    /// turns the pair's key order over**: the pair is held in key order and
    /// the images in the pair's, so renaming the first wall to a key past
    /// the second's moves its image to the second place.
    #[test]
    fn a_renamed_shared_row_keeps_each_image_on_its_wall() {
        use geom_brep::{ChartAxis, ChartLine, CurveSelector, Pcurve, SharedRow, Structural};
        let mut surfaces = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
        let [first, other, last] = [(); 3].map(|()| surfaces.insert(()));
        let column = |value: f64| Pcurve::IsoLine {
            line: ChartLine {
                axis: ChartAxis::U,
                value,
            },
            at0: 0.0,
            rate: 1.0,
        };
        let pair = SurfacePair::new(first, other);
        let row = SharedRow::new(pair, (first, column(0.25)), (other, column(0.75))).unwrap();
        let spec = EdgeDescriptionSpec::Intersection {
            pair,
            selector: CurveSelector::Structural(Structural::SharedRow(row)),
        };
        for renamed in [first, last] {
            let moved = super::rekeyed(spec.clone(), |k| if k == first { renamed } else { k });
            let EdgeDescriptionSpec::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            } = moved
            else {
                panic!("a shared row stays one: {moved:?}");
            };
            assert_eq!(pair, SurfacePair::new(renamed, other));
            for (wall, value) in [(renamed, 0.25), (other, 0.75)] {
                let Some(Pcurve::IsoLine { line, .. }) = row.image_on(pair, wall) else {
                    panic!("{wall:?} has its column");
                };
                assert!((line.value - value).abs() < 1e-15, "{wall:?} on {line:?}");
            }
        }
    }

    /// The two adjacency readings, row by row: the at-rest one adds
    /// face identity to the gate's surface-only one, so they part
    /// exactly on a description whose wrap flag disagrees with the face
    /// count.
    #[test]
    fn the_at_rest_reading_is_the_gates_plus_the_face_count() {
        use super::{Named, Slot};
        use crate::readback::{EdgeSide, EdgeSides};
        let mut faces = slotmap::SlotMap::<FaceKey, ()>::with_key();
        let mut surfaces = slotmap::SlotMap::<SurfaceKey, ()>::with_key();
        let (f1, f2) = (faces.insert(()), faces.insert(()));
        let (s1, s2, s3) = (
            surfaces.insert(()),
            surfaces.insert(()),
            surfaces.insert(()),
        );
        let side = |face, surface| EdgeSide {
            half_edge: HalfEdgeKey::default(),
            face,
            surface,
        };
        let sides = |plus, minus| EdgeSides { plus, minus };
        let two = sides(side(f1, s1), side(f2, s2));
        let two_on_one_surface = sides(side(f1, s1), side(f2, s1));
        let one = sides(side(f1, s1), side(f1, s1));
        let chart = |surface, wrap| Named::Chart { surface, wrap };
        let pair = |a, b| Named::Pair(SurfacePair::new(a, b));
        // (row, description, sides, at rest, gate)
        let rows = [
            ("pair on its two faces", pair(s2, s1), two, true, true),
            (
                "pair naming a third surface",
                pair(s1, s3),
                two,
                false,
                false,
            ),
            ("pair on one face", pair(s1, s1), one, false, true),
            (
                "pair of one surface on two faces of it",
                pair(s1, s1),
                two_on_one_surface,
                true,
                true,
            ),
            (
                "chart on one of two faces",
                chart(s2, false),
                two,
                true,
                true,
            ),
            ("chart on neither face", chart(s3, false), two, false, false),
            (
                "chart between two faces of one surface",
                chart(s1, false),
                two_on_one_surface,
                true,
                true,
            ),
            (
                "non-wrap chart on one face",
                chart(s1, false),
                one,
                false,
                true,
            ),
            ("wrap on its one face", chart(s1, true), one, true, true),
            (
                "wrap on two faces of one surface",
                chart(s1, true),
                two_on_one_surface,
                false,
                true,
            ),
            ("wrap on two surfaces", chart(s1, true), two, false, false),
            ("scaffold on one face", Named::Nothing, one, true, true),
            ("scaffold on two faces", Named::Nothing, two, true, true),
        ];
        for (row, named, sides, at_rest, gate) in rows {
            let (plus, minus) = sides.surfaces();
            assert_eq!(
                named.adjacent_at_rest(sides),
                at_rest,
                "{row}: at-rest reading"
            );
            assert_eq!(
                named.adjacent_by_surfaces([Slot::Kept(plus), Slot::Kept(minus)], Slot::Kept),
                gate,
                "{row}: gate reading"
            );
        }
    }

    /// **A strut whose two halves bound one face reads at rest by its
    /// face count.** `mev` grows a cylinder ruling off the seed face
    /// (both halves on it), described as the cylinder's wrap edge, then
    /// `set_edge_curve` re-describes it as a non-wrap chart of the same
    /// cylinder, which the write gate's surface-only reading admits.
    /// [`Body::stored_description_adjacent`] accepts the wrap form and
    /// refuses the non-wrap one.
    #[test]
    fn stored_adjacency_refuses_a_non_wrap_chart_on_a_one_face_edge() {
        use crate::euler::MevSite;
        let mut body = Body::<f64>::new();
        let (p0, p1) = (Point3::new(1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 1.0));
        let seed = body.mvfs(p0, geom_brep::FaceSense::ALONG).unwrap();
        let cyl = body
            .set_face_surface(
                seed.face,
                FaceSurface::New {
                    surface: Surface::Cylinder {
                        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
                    },
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        let ruling = |description| EdgeCurveSpec {
            description,
            carrier: geom_brep::StatedCurve::new(geom::Curve3::line(
                p0,
                geom_core::UnitVec3::exact_z(),
            )),
            param_start: 0.0,
            param_end: 1.0,
        };
        let edge = body
            .mev(
                MevSite::Lone {
                    r#loop: seed.r#loop,
                },
                p1,
                ruling(EdgeDescriptionSpec::wrap(cyl)),
                tol(),
            )
            .unwrap()
            .edge;
        assert_eq!(
            faces_of(&body, edge),
            [seed.face; 2],
            "both halves bound the seed face"
        );
        assert!(
            body.stored_description_adjacent(edge),
            "the wrap form is coherent at rest"
        );
        let unwrapped = ruling(EdgeDescriptionSpec::chart(cyl));
        body.check_description_adjacent(edge, &unwrapped.description)
            .expect("the gate reads surfaces only and admits the non-wrap chart");
        body.set_edge_curve(edge, unwrapped, tol()).unwrap();
        assert!(
            matches!(description(&body, edge), EdgeDescription::Chart(c) if !c.wrap),
            "the non-wrap chart is stored"
        );
        assert!(
            !body.stored_description_adjacent(edge),
            "a non-wrap chart on a one-face edge is incoherent at rest"
        );
    }
}
