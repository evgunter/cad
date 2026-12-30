//! **An edge described from the faces beside it**: the pass that the
//! Boolean's output, the merge door and the split run over the edges whose
//! faces they changed ([`describe_edges`]), and which edges those are where
//! a whole face changed ([`boundary_edges`]).
// census-origin: crates/topo/src/boolean/ops.rs (the pass, moved whole)

use std::collections::BTreeSet;

use geom_core::{Band, Decide, Real, Tol};

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey};
use crate::live::BoundaryMember;
use crate::merge_faces::{DescribeRefusal, EdgeDescribeFailure, edge_on_faces_reading};

/// Every boundary edge of each live face in `faces`, once, with the
/// first listed face that holds it: outer loop then rings, each in
/// cycle order ([`crate::live::FaceView::boundary`]). A face that no longer
/// resolves contributes nothing.
pub(crate) fn boundary_edges<T: Real>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
) -> Vec<(FaceKey, EdgeKey)> {
    let mut seen: BTreeSet<EdgeKey> = BTreeSet::new();
    let mut edges = Vec::new();
    for f in faces {
        let Some(face) = body.face(f) else {
            continue;
        };
        for member in face.boundary() {
            if let BoundaryMember::Edge { edge, .. } = member
                && seen.insert(edge.key())
            {
                edges.push((f, edge.key()));
            }
        }
    }
    edges
}

/// **The faces that `edges` bound, completed**, where their surface is one
/// that `of` takes. The rows the faces hold are current and stand.
pub(crate) fn complete_faces_beside<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    edges: &[EdgeKey],
    of: impl Fn(&geom::Surface<T>) -> bool,
    tol: Tol,
) {
    let faces: BTreeSet<FaceKey> = edges
        .iter()
        .filter_map(|&edge| body.get_edge(edge))
        .flat_map(|edge| [edge.he_plus, edge.he_minus])
        .filter_map(|he| body.face_of_half_edge(he))
        .filter(|&face| {
            body.face(face)
                .is_some_and(|view| view.surface().is_ok_and(&of))
        })
        .collect();
    let faces: Vec<FaceKey> = faces.into_iter().collect();
    // A face whose derivation refuses keeps its gaps, which the finish
    // completes or refuses with every other finding.
    let _gaps = crate::pcurves::complete_faces(body, &faces, tol).err();
}

/// The describer's refusal for `edge` when the attachment gate refuses
/// its description on a carrier of kind `carrier`: the edge's own
/// reading on its faces where
/// [`edge_on_faces_reading`] finds one, and
/// otherwise a failed edge carrying the gate's refusal, ending as a
/// fitted carrier's or the kernel's.
pub(crate) fn of_attachment(
    edge: EdgeKey,
    failure: EdgeDescribeFailure,
    carrier: geom::CurveKind,
    cause: crate::euler::EulerOpError,
) -> DescribeRefusal {
    match edge_on_faces_reading(carrier, &cause) {
        Some(diag) => DescribeRefusal::off_face(edge, diag),
        None => DescribeRefusal::refused(edge, failure, cause, carrier == geom::CurveKind::Nurbs),
    }
}

/// What an edge of a screw's wall states of itself, where its two faces
/// lie on the surfaces that it is read against ([`screw_statement`]).
enum ScrewStatement<T: Real> {
    /// It is no such edge, or states nothing that carries.
    None,
    /// Its statement names the walls that its faces lie on.
    Stands,
    /// The same statement of the same walls, each in the slot that its
    /// face lies on now.
    Moved {
        /// The statement.
        description: geom_brep::EdgeDescriptionSpec<T>,
        /// The edge's carrier's kind.
        kind: geom::CurveKind,
    },
}

/// **What a rim of a screw's wall states of itself, a row of that wall's
/// chart**, kept. An operation that copies a wall into a slot of its own
/// changes neither the wall nor the row, so the statement moves with the
/// wall, and nothing is read along the turns. The door that a moved one is
/// stated through certifies it against the wall named. A strut lies between
/// two walls that no square cut parts, keeps both of them, and is not
/// described again: an edge between two is [`ScrewStatement::None`] here,
/// and reported.
fn screw_statement<T: Decide>(
    body: &Body<T>,
    existing: Option<&geom_brep::EdgeCurve<T>>,
    sides: [(crate::geometry::SurfaceKey, &geom::Surface<T>); 2],
) -> ScrewStatement<T> {
    use geom_brep::{EdgeDescription, EdgeDescriptionSpec};
    let Some((curve, stated)) = existing.and_then(|curve| match curve.description() {
        EdgeDescription::Chart(c) if !c.wrap => Some((curve, c.surface)),
        _ => None,
    }) else {
        return ScrewStatement::None;
    };
    let Some(wall) = home_of(body, stated, sides) else {
        return ScrewStatement::None;
    };
    if wall == stated {
        return ScrewStatement::Stands;
    }
    let mut description = curve.restated_description();
    if let EdgeDescriptionSpec::Chart { surface, .. } = &mut description {
        *surface = wall;
    }
    ScrewStatement::Moved {
        description,
        kind: curve.carrier().kind(),
    }
}

/// The slot of the one screw's wall of `sides`, where it is `stated` or
/// holds the wall that `stated` holds.
fn home_of<T: Decide>(
    body: &Body<T>,
    stated: crate::geometry::SurfaceKey,
    sides: [(crate::geometry::SurfaceKey, &geom::Surface<T>); 2],
) -> Option<crate::geometry::SurfaceKey> {
    let mut walls = sides.into_iter().filter(|(_, s)| s.screw().is_some());
    let (Some((key, wall)), None) = (walls.next(), walls.next()) else {
        return None;
    };
    let same = || {
        body.get_surface(stated)
            .is_ok_and(|was| wall.shares_content_by(was, T::same_value))
    };
    (key == stated || same()).then_some(key)
}

/// What leaves an edge between a spline's face and another with no
/// statement of the pair at this scalar ([`keeps_its_place`]).
#[derive(Clone, Copy)]
enum Unstated<'a> {
    /// The scalar has no spline lane to read the dihedral by
    /// ([`crate::props::AtRestPolicy::nurbs_lane`], a dual).
    NoLane,
    /// The faces are smooth there. The must-carry rule reads a face by its
    /// implicit form, which a spline has not, so it demands no tangency.
    Smooth,
    /// Whether the faces cross or run on at the witness is undecided.
    Undecided,
    /// The attachment gate refused the pair's intersection.
    Refused(&'a crate::euler::EulerOpError),
}

/// **Whether `edge` keeps the place it rests at**, where one of its two
/// faces (`sides`) is a spline's and the other analytic, and the pair cannot
/// be stated as a crossing or a tangency: the one rule of
/// [`describe_edges`] for it. The place is one of the two faces' charts, or
/// the pair of them. Where an edge rests is a lane choice (DESIGN
/// `[verdicts.consumers]`), so a statement that is not certified loses no
/// edge that is shown to lie on both faces.
///
/// It is shown here, over the whole edge, since a merge can have put another
/// plane beside the net than the one the edge was built on: on the analytic
/// face by [`geom_brep::ValueLanes::within_band`], and on the spline by a
/// certified image, unless that spline's chart is the place. In band
/// refuses: no description states less, so the merge that would leave the
/// edge there is the act that refuses.
///
/// `false` for an edge that rests at no such place, for one between two
/// splines ([`inside_one_record`]'s alone), and where the gate's refusal is
/// of the edge itself and not of how the faces cross.
fn keeps_its_place<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    existing: Option<&geom_brep::EdgeCurve<T>>,
    sides: [(
        crate::entity::HalfEdgeKey,
        crate::geometry::SurfaceKey,
        &geom::Surface<T>,
    ); 2],
    unstated: Unstated<'_>,
    band: Band,
) -> Result<bool, DescribeRefusal> {
    use crate::euler::EulerOpError::DescriptionUncertified;
    let is_spline = |s: &geom::Surface<T>| s.spline_chart().is_some();
    // The curve, and whether its place is a spline's chart.
    let Some((curve, on_spline)) = existing.and_then(|curve| match curve.description() {
        geom_brep::EdgeDescription::Chart(c) if !c.wrap => {
            let home = sides.into_iter().find(|&(_, key, _)| key == c.surface);
            home.map(|(_, _, surface)| (curve, is_spline(surface)))
        }
        geom_brep::EdgeDescription::OnPair { pair }
            if *pair == geom_brep::SurfacePair::new(sides[0].1, sides[1].1) =>
        {
            Some((curve, false))
        }
        _ => None,
    }) else {
        return Ok(false);
    };
    let (net, analytic) = match sides {
        [net, other] if is_spline(net.2) && !is_spline(other.2) => (net, other.2),
        [other, net] if is_spline(net.2) && !is_spline(other.2) => (net, other.2),
        _ => return Ok(false),
    };
    let kept = match unstated {
        Unstated::NoLane | Unstated::Smooth | Unstated::Undecided => true,
        Unstated::Refused(DescriptionUncertified { error, .. }) => {
            error.partner_has_width() || error.is_of_the_bound() || error.is_of_the_crossing()
        }
        Unstated::Refused(_) => false,
    };
    if !kept {
        return Ok(false);
    }
    let off = || DescribeRefusal::failed(edge, EdgeDescribeFailure::Pair);
    let (t0, t1) = curve.params();
    match T::within_band(
        geom_brep::Reader::EdgeOperand,
        &curve.carrier().value_view(),
        (t0.without_tangent(), t1.without_tangent()),
        &analytic.value_view(),
        band,
    ) {
        Ok(geom_brep::BandReading::Within { .. }) => {}
        Err(geom_brep::BandRefusal::Gap(diag)) => {
            return Err(DescribeRefusal::off_face(edge, diag));
        }
        Ok(geom_brep::BandReading::Off { .. }) | Err(geom_brep::BandRefusal::Limit(_)) => {
            return Err(off());
        }
    }
    if !on_spline {
        let (half_edge, _, chart) = net;
        let image = crate::pcurves::pcurve_of(body, half_edge, band).map_err(|_| off())?;
        geom_brep::PcurveCache::certify(image, t0, t1, curve.carrier(), chart, band)
            .map_err(|_| off())?;
    }
    Ok(true)
}

/// [`keeps_its_place`] where the faces read smooth, for its rows.
#[cfg(test)]
pub(crate) fn keeps_smooth<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    edge: EdgeKey,
    sides: [(
        crate::entity::HalfEdgeKey,
        crate::geometry::SurfaceKey,
        &geom::Surface<T>,
    ); 2],
    band: Band,
) -> Result<bool, DescribeRefusal> {
    let existing = body.proven_edge(edge).certified();
    keeps_its_place(body, edge, existing, sides, Unstated::Smooth, band)
}

/// Describes each worklist edge from its two faces' surfaces
/// (structural adjacency). One that states a row the two faces' charts
/// share keeps it. Of any other: definitely transverse ⇒ `Intersection`
/// with the chord-midpoint witness; definitely smooth ⇒ the row that two
/// spline walls share, where it is a side of both their charts, and
/// otherwise the must-carry rule over the edge ([`must_carry_reading`]) — the intrinsic
/// `TangentIntersection` where the surfaces determine the locus, else the
/// conventional description (D2's split), which an edge inside one spline
/// record takes unread ([`inside_one_record`]); an undecided reading is
/// stated as the row the two charts share, where they are two that share
/// one and the faces run on to opposite sides of it, and refuses typed
/// elsewhere, as does a seam a corner at one station and smooth at another.
/// An edge between a spline's face and an analytic one keeps the chart of
/// either that it rests on, where the pair cannot be stated
/// ([`keeps_its_place`]).
/// `skipped` is the merge stage's record of the groups it left unglued.
/// Every door that mints an edge or keeps one between other faces describes
/// it here, and words the refusal as its own.
///
/// A worklist edge is a key the caller carries: its miss refuses typed
/// ([`EdgeDescribeFailure::NotWalkable`]).
///
/// # Panics
///
/// Where a record past a resolved worklist edge does not resolve (D2
/// row 4): its halves, their loops and faces, the faces' surfaces, its
/// ends' points and its curve. A torn curve is not an uncertified one,
/// and a torn half's face is not one outside a recorded skip. Both
/// callers run it mid-operation (the boolean's output stage, the merge
/// door's re-description), where links hold by
/// [`crate::live::OPERATORS_KEEP_LINKS`].
pub(crate) fn describe_edges<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    worklist: impl IntoIterator<Item = EdgeKey>,
    skipped: &[crate::merge_faces::SkippedMerge],
    band: Band,
    tol: Tol,
) -> Result<(), DescribeRefusal> {
    // Whether two faces both belong to one recorded merge skip: the
    // licensed cosurface pairs the merge stage ships unglued.
    let recorded_skip = |(f1, f2): (FaceKey, FaceKey)| {
        skipped
            .iter()
            .any(|s| s.faces.contains(&f1) && s.faces.contains(&f2))
    };
    let mut pass = crate::wedge_reach::Describing::of(body);
    for edge in worklist {
        let body = &*pass;
        let corrupt = || DescribeRefusal::failed(edge, EdgeDescribeFailure::NotWalkable);
        let edge_data = body.get_edge(edge).ok_or_else(corrupt)?.clone();
        // An edge whose contact its blend's band states is described
        // already, whatever its faces measure as.
        if crate::edge_wedge::contact_of(body, edge).is_some() {
            continue;
        }
        let sides = crate::readback::edge_sides_of(body, edge, &edge_data);
        let (s1, s2) = sides.surfaces();
        let (v0, v1) = crate::query::edge_ends(body, edge);
        let p0 = body.linked_vertex_point(v0, EntityId::HalfEdge(sides.plus.half_edge), "start");
        let p1 = body.linked_vertex_point(v1, EntityId::HalfEdge(sides.plus.half_edge), "end");
        let surface_of =
            |side: crate::readback::EdgeSide| body.proven_face(side.face).expect_described();
        let (surf1, surf2) = (surface_of(sides.plus), surface_of(sides.minus));
        let existing = body.proven_edge(edge).certified().cloned();
        match screw_statement(body, existing.as_ref(), [(s1, surf1), (s2, surf2)]) {
            ScrewStatement::Stands => continue,
            ScrewStatement::Moved { description, kind } => {
                pass.restate_edge(
                    crate::policy_lane::KernelSite::SeamAtRest,
                    edge,
                    description,
                    tol,
                )
                .map_err(|e| of_attachment(edge, EdgeDescribeFailure::Chart, kind, e))?;
                continue;
            }
            ScrewStatement::None => {
                for wall in [surf1, surf2] {
                    geom::surfaces::screw::screw_took_general_route(wall, "an edge described");
                }
            }
        }
        // A row of both faces' charts is certified on them by incidence
        // alone, so where the two faces still wear those charts nothing
        // about it is asked again.
        if s1 != s2
            && let Some((pair, _)) = existing.as_ref().and_then(|c| c.description().shared_row())
            && pair == geom_brep::SurfacePair::new(s1, s2)
        {
            continue;
        }
        let rests = existing.as_ref();
        let walls = [
            (sides.plus.half_edge, s1, surf1),
            (sides.minus.half_edge, s2, surf2),
        ];
        if T::nurbs_lane().is_none()
            && keeps_its_place(body, edge, rests, walls, Unstated::NoLane, band)?
        {
            continue;
        }
        let draft = crate::pcurves::intersection_draft(
            body,
            [sides.plus.half_edge, sides.minus.half_edge],
            existing.as_ref(),
            (p0, p1),
        );
        let (carrier, interval) = draft.span();
        let reach_read =
            pass.points()
                .wedge_reach([sides.plus.face, sides.minus.face], carrier, interval, band);
        let reach = reach_read.bounds();
        let witness = draft.witness;
        let tangent =
            geom_brep::Station::on(carrier, geom::mid_param(interval.0, interval.1)).tangent();
        let face = |side: crate::readback::EdgeSide, surface| {
            crate::pcurves::seam_face(body, side.half_edge, surface, existing.as_ref(), band)
                .ok_or_else(|| DescribeRefusal::failed(edge, EdgeDescribeFailure::Unplaced))
        };
        let faces = [face(sides.plus, surf1)?, face(sides.minus, surf2)?];
        // An edge whose class is undecided is stated as the row that its
        // two faces' charts share, where they do and the faces run on: it
        // is certified by incidence alone, and nothing rests on its class.
        let undecided_analytic_row = || {
            existing.as_ref()?;
            (s1 != s2 && crate::edge_wedge::edge_faces_run_on(body, edge, band)).then_some(())?;
            let pair = geom_brep::SurfacePair::new(s1, s2);
            let walls = [(s1, surf1), (s2, surf2)];
            let selector = geom_brep::analytic_shared_row(pair, walls, carrier, interval, band)?;
            Some(geom_brep::EdgeDescriptionSpec::Intersection { pair, selector })
        };
        let kind = carrier.kind();
        let refused = |e| of_attachment(edge, EdgeDescribeFailure::Intersection, kind, e);
        let state_row = |pass: &mut crate::wedge_reach::Describing<'_, T>, row| {
            pass.restate_edge(
                crate::policy_lane::KernelSite::SeamIntersection,
                edge,
                row,
                tol,
            )
            .map_err(refused)
        };
        let class = match crate::pcurves::seam_reading(faces, witness, Some(tangent), reach, band) {
            Ok(class) => class,
            Err(crate::pcurves::SeamUnread::Lever(e)) => {
                if let Some(row) = undecided_analytic_row() {
                    state_row(&mut pass, row)?;
                } else if !keeps_its_place(body, edge, rests, walls, Unstated::Undecided, band)? {
                    return Err(DescribeRefusal::undecided(edge, e.into()));
                }
                continue;
            }
            Err(crate::pcurves::SeamUnread::Crease(_)) => {
                return Err(DescribeRefusal::failed(edge, EdgeDescribeFailure::Crease));
            }
            Err(crate::pcurves::SeamUnread::SmoothAtAFit) => {
                return Err(DescribeRefusal::failed(
                    edge,
                    EdgeDescribeFailure::SmoothAtAFit,
                ));
            }
        };
        match class {
            geom_brep::DihedralClass::Transverse => {
                let drafted = crate::pcurves::seam_intersection(body, draft, walls, band);
                let described = pass.describe_intersection(
                    crate::policy_lane::KernelSite::SeamIntersection,
                    edge,
                    drafted,
                    tol,
                );
                if let Err(e) = described {
                    let body = &*pass;
                    let [plus, minus] = [sides.plus, sides.minus]
                        .map(|side| body.proven_face(side.face).expect_described());
                    let walls = [
                        (sides.plus.half_edge, s1, plus),
                        (sides.minus.half_edge, s2, minus),
                    ];
                    if !keeps_its_place(body, edge, rests, walls, Unstated::Refused(&e), band)? {
                        return Err(refused(e));
                    }
                }
            }
            geom_brep::DihedralClass::Smooth
                if keeps_its_place(body, edge, rests, walls, Unstated::Smooth, band)? => {}
            geom_brep::DihedralClass::Smooth => {
                // A row of both spline walls comes before the second order,
                // which it does not need (`crates/topo/README.md`).
                if s1 != s2
                    && let Some(row) = crate::pcurves::spline_seam_row(body, &draft, walls, band)
                {
                    pass.describe_intersection(
                        crate::policy_lane::KernelSite::SeamIntersection,
                        edge,
                        row,
                        tol,
                    )
                    .map_err(refused)?;
                    continue;
                }
                // F1 (the declared-merge SKIP lane): a SURVIVING
                // smooth-adjacency edge whose existing
                // intrinsic or chart description no longer cites
                // its two adjacent faces' surfaces would violate D2
                // adjacency coherence at tier 3 — the glue its
                // description anticipated was skipped (or the merge
                // re-homed its neighbors, or the zip fused it between
                // new faces). Re-describe conventionally where the
                // surfaces under-determine the locus (D2's split).
                let stale = match existing.as_ref().ok_or_else(corrupt)?.description() {
                    geom_brep::EdgeDescription::Intersection { pair, .. }
                    | geom_brep::EdgeDescription::TangentIntersection { pair, .. }
                    | geom_brep::EdgeDescription::OnPair { pair } => {
                        *pair != geom_brep::SurfacePair::new(s1, s2)
                    }
                    // A chart image cites ONE adjacent surface (its
                    // residual chart); stale iff neither side is it
                    // (the attach-door adjacency rule, M6-3) — except
                    // a wrap edge, whose two halves bound one face by
                    // what a wrap edge is (D1).
                    geom_brep::EdgeDescription::Chart(c) if c.wrap => {
                        !(c.surface == s1 && sides.plus.face == sides.minus.face)
                    }
                    geom_brep::EdgeDescription::Chart(c) => !(c.surface == s1 || c.surface == s2),
                    // A scaffold comes to rest here only between the two
                    // faces of a declared pair the merge stage could not
                    // glue and RECORDED (a curved group: DESIGN's
                    // "only a curved group's skip is recorded and
                    // shipped"); it is described where it rests. Any
                    // other scaffold stays one, and tier 3 refuses it.
                    geom_brep::EdgeDescription::Scaffold(_) => recorded_skip(sides.faces()),
                };
                // The D6 smooth ladder (M9-3): a definitely-smooth
                // seam descends one order through the must-carry rule
                // over the edge, at the stations tier 3's must-carry arm
                // re-reads (`must_carry_reading`). A seam that reads a
                // corner at some station and smooth at another is
                // certifiable as neither, and refuses (D2).
                // An edge inside one spline record has no second order to
                // read (`inside_one_record`).
                let curve = existing.as_ref().ok_or_else(corrupt)?;
                let inside =
                    inside_one_record(body, sides, surf1, curve, reach, band).map_err(|bend| {
                        // The wall bends too tightly, for the tolerance, for the
                        // angle there to be measured.
                        let rung = geom_brep::MustCarryRung::Arm;
                        let escalation = geom_brep::MustCarryEscalation::at(rung, bend);
                        DescribeRefusal::undecided(edge, escalation)
                    })?;
                let reading = if inside {
                    SeamReading::Conventional
                } else {
                    let (t0, t1) = curve.params();
                    let (_, [sa, sb]) = geom_brep::SurfacePair::sorted(s1, surf1, s2, surf2);
                    match must_carry_reading(sa, sb, curve.carrier(), t0, t1, reach, band) {
                        Ok(reading) => reading,
                        Err(SeamRefusal::Undecided(escalation)) => {
                            let Some(row) = undecided_analytic_row() else {
                                return Err(DescribeRefusal::undecided(edge, escalation));
                            };
                            state_row(&mut pass, row)?;
                            continue;
                        }
                        Err(SeamRefusal::Mixed(stations)) => {
                            return Err(DescribeRefusal::Mixed { edge, stations });
                        }
                    }
                };
                if reading == SeamReading::Intrinsic {
                    // Mint the intrinsic tangency on the existing
                    // carrier (U2: today's taxonomy, 1:1 onto
                    // (surface, exact-lane pcurve)) — this also
                    // refreshes a stale citation, since the minted
                    // surfaces are the CURRENT adjacency.
                    let c = existing.as_ref().ok_or_else(corrupt)?;
                    let description = geom_brep::EdgeDescriptionSpec::TangentIntersection {
                        pair: geom_brep::SurfacePair::new(s1, s2),
                        witness,
                    };
                    pass.restate_edge(
                        crate::policy_lane::KernelSite::SeamTangency,
                        edge,
                        description,
                        tol,
                    )
                    .map_err(|e| {
                        of_attachment(edge, EdgeDescribeFailure::Tangency, c.carrier().kind(), e)
                    })?;
                } else if stale {
                    // A locus the adjacent surfaces under-determine, of
                    // any carrier kind, rests where it lies
                    // (`crate::rest_locus`), on its UNCHANGED carrier
                    // (only the description moves): the pair of two
                    // distinct surfaces, or an image in the chart of the
                    // one surface both faces lie on.
                    let c = existing.as_ref().ok_or_else(corrupt)?;
                    let rest = crate::rest_locus([s1, s2]);
                    let failure = match rest {
                        geom_brep::RestLocus::Chart(_) => EdgeDescribeFailure::Chart,
                        geom_brep::RestLocus::Pair(_) => EdgeDescribeFailure::Pair,
                    };
                    let description = c.restated_at(rest).description;
                    pass.restate_edge(
                        crate::policy_lane::KernelSite::SeamAtRest,
                        edge,
                        description,
                        tol,
                    )
                    .map_err(|e| of_attachment(edge, failure, c.carrier().kind(), e))?;
                }
            }
        }
    }
    Ok(())
}

/// **Whether an edge read smooth at its witness lies inside the one spline
/// record of `surface` that both its faces are on**, so that it takes the
/// conventional description, resting in that surface's chart
/// ([`crate::rest_locus`]). The two faces are one surface along it, so
/// their contact determines no curve, and no second order is read. One key
/// is the ground: two records that agree within the band are two surfaces.
///
/// [`geom_brep::one_smooth_line`] says where it does, and no station is read for
/// it. An edge that it does not show this of is read as any other smooth seam
/// ([`must_carry_reading`]), which refuses a spline. A surface with an implicit
/// form is not asked here: that reading has its second order, and takes one
/// surface on both sides for a touch.
///
/// # Errors
///
/// A radius read, and not past the band.
fn inside_one_record<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    sides: crate::readback::EdgeSides,
    surface: &geom::Surface<T>,
    curve: &geom_brep::EdgeCurve<T>,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<bool, geom_core::Indeterminate> {
    let (plus, minus) = (sides.plus, sides.minus);
    if plus.surface != minus.surface {
        return Ok(false);
    }
    if surface.spline_chart().is_none() {
        return Ok(false);
    }
    let image = |half_edge| crate::pcurves::pcurve_of(body, half_edge, band).ok();
    let Some((a, b)) = image(plus.half_edge).zip(image(minus.half_edge)) else {
        return Ok(false);
    };
    let bend = T::nurbs_lane().map(geom_brep::NurbsLaneOf::bend_reader);
    let sense = |face| body.proven_face(face).sense();
    let images = [(sense(plus.face), &a), (sense(minus.face), &b)];
    let along = (curve.carrier(), curve.params());
    geom_brep::one_smooth_line(surface, images, along, reach, bend, band)
}

/// Why a seam smooth at its witness has no description: a station
/// undecided, with the reading that raised it and its diagnostics, or
/// one that reads a corner (`seam_must_carry`).
#[derive(Clone, Copy, Debug)]
pub(crate) enum SeamRefusal {
    Undecided(geom_brep::MustCarryEscalation),
    Mixed(Option<geom_brep::MixedStations>),
}

/// What a seam smooth at its witness stores (`seam_must_carry`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SeamReading {
    /// The intrinsic tangency: the surfaces determine the locus.
    Intrinsic,
    /// The conventional pair: the surfaces under-determine it.
    Conventional,
}

/// `seam_must_carry`'s verdict, unworded.
pub(crate) fn must_carry_reading<T: Decide>(
    surf1: &geom::Surface<T>,
    surf2: &geom::Surface<T>,
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    reach: geom_brep::ReachBounds<'_, T>,
    band: Band,
) -> Result<SeamReading, SeamRefusal> {
    use geom_brep::MustCarryVerdict;
    match geom_brep::must_carry_over_edge(surf1, surf2, carrier, t0, t1, reach, band) {
        MustCarryVerdict::JetDeterminate => Ok(SeamReading::Intrinsic),
        MustCarryVerdict::UnderDetermined => Ok(SeamReading::Conventional),
        MustCarryVerdict::Transverse => Err(SeamRefusal::Mixed(None)),
        MustCarryVerdict::Mixed(stations) => Err(SeamRefusal::Mixed(Some(stations))),
        MustCarryVerdict::InBand(escalation) => Err(SeamRefusal::Undecided(escalation)),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod screw_home_rows {
    use geom_core::{Point3, Tol};

    use super::home_of;
    use crate::body::Body;
    use crate::test_support_fixtures::screw_wall;

    /// **A row's statement follows the wall that it names, and no other**:
    /// to the slot that holds that wall's copy, and nowhere where the wall
    /// beside the edge is another, or where two walls are. *Red where* the
    /// first screw's wall beside the edge is taken for the one stated.
    #[test]
    fn a_rows_statement_goes_where_its_own_wall_went() {
        let mut body = Body::<f64>::new();
        let plane =
            crate::fixtures::patch_spanning(Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 1.0, 0.0));
        let tol = Tol::witness();
        let (own, other) = (screw_wall(0.125, tol), screw_wall(0.1875, tol));
        let flat = body.add_surface(plane.clone());
        let [stated, moved, beside] = [&own, &own, &other].map(|s| body.add_slot(s.clone()));
        let [own, other] = [&own, &other].map(|s| s.described().unwrap());
        let home = |sides| home_of(&body, stated, sides);
        assert_eq!(home([(flat, &plane), (stated, own)]), Some(stated));
        assert_eq!(home([(moved, own), (flat, &plane)]), Some(moved));
        assert_eq!(home([(flat, &plane), (beside, other)]), None);
        assert_eq!(home([(moved, own), (beside, other)]), None);
        assert_eq!(home([(flat, &plane), (flat, &plane)]), None);
    }
}
