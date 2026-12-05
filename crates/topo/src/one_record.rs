//! **A coincidence verdict's token and the one act that consumes it**
//! (DESIGN `[coincidence.door]`, its mechanics in this crate's README
//! `[topo.one-record]`).
//!
//! A verdict that faces lie on one carrier ends with them on one
//! surface record. Which record is the rule's ([`first_held`]): the
//! first candidate, in the act's written order, that every face moving
//! onto it reads Zero against, over that face; an undecided reading
//! passes a candidate over. Holding it mints a [`OneRecord`]: the kept
//! record, and each record it retires onto it with the faces it moves
//! there ([`moved_closure`]). [`Body::one_record`] is the one act that
//! consumes a token; no caller hands it a record. A face the token does
//! not move keeps its record, whatever record it wears.

use std::collections::BTreeSet;

use geom_core::{Decide, Real, Tol};

use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::FaceKey;
use crate::euler::EulerOpError;

/// **Value-decided coincidence verdicts, ready to be acted on**: one
/// kept record, and each record retired onto it ([`Retired`]) with the
/// faces it moves there. Minted from the rule's holding
/// ([`Self::retiring`], which takes a [`Held`]).
#[derive(Clone, Debug)]
pub(crate) struct OneRecord {
    /// The record the moved faces are left on.
    kept: SurfaceKey,
    /// The records retired onto it.
    retired: Vec<Retired>,
}

/// **One record a token retires onto its kept record**: the faces it
/// moves, and whether its chart faces as the kept one's does.
#[derive(Clone, Debug)]
pub(crate) struct Retired {
    /// The record the moved faces leave.
    record: SurfaceKey,
    /// Whether its chart faces as the kept one's does: a moved face's
    /// sense is restated where it does not, so its material side is
    /// unchanged.
    charts_agree: bool,
    /// The faces that wear this record and move: each decided face on
    /// it, every fragment of one, and their closure under same-record
    /// adjacency ([`moved_closure`]).
    moved: BTreeSet<FaceKey>,
}

impl Retired {
    /// `record`'s faces `moved` onto the kept record, their chart facing
    /// as the kept one's where `charts_agree`. Its callers: the one
    /// grouping ([`retirements`]); the Boolean's result, retiring the
    /// copy's key the graft carries (`boolean::ops::OneRecordTokens::of_result`,
    /// one record, read by key); a fold step's given census (interim 1,
    /// which stage 2 of `one-record-per-set-of-faces-is-built` deletes);
    /// and a merge row's stated token (`merge_faces`, tests only).
    pub(crate) fn new(record: SurfaceKey, charts_agree: bool, moved: BTreeSet<FaceKey>) -> Self {
        Self {
            record,
            charts_agree,
            moved,
        }
    }
}

/// **That the rule held a record** (`[topo.one-record.kept]`), and
/// which: what a token's mint takes its kept record from, so a token is
/// minted from the rule's readings and from nothing else. Only
/// [`first_held`] makes one, for the candidate it held;
/// [`Held::copied_into`] carries it into another arena.
#[derive(Clone, Debug)]
pub(crate) struct Held {
    /// The record the rule held.
    kept: SurfaceKey,
}

impl Held {
    /// **The holding carried to `key`, the same record in another
    /// arena**: the kept description cloned bit for bit into it (the
    /// glue door's act, `boolean::glue::KeptSet::act`), or a body that
    /// carries the record under that key (the Boolean's result, through
    /// the graft, `boolean::ops::OneRecordTokens::of_result`). Those two
    /// are its callers; the key is theirs to vouch for.
    pub(crate) fn copied_into(&self, key: SurfaceKey) -> Self {
        Self { kept: key }
    }
}

/// **One candidate record** of a set the rule reads
/// (`[topo.one-record.kept]`): the record, the face that wears it
/// first in written order (the face every reading is taken against),
/// and the side that face is on (an operand, or `()` on one body).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Candidate<S> {
    /// The side `witness` is on.
    pub(crate) side: S,
    /// The record.
    pub(crate) record: SurfaceKey,
    /// The face that wears it first.
    pub(crate) witness: FaceKey,
}

/// **The candidates of a set, in written order**: each `(side, record,
/// face)` of `faces`, in their order, whose record that side has not
/// yet named, with that face its witness. Keys only.
pub(crate) fn candidates<S: Copy + PartialEq>(
    faces: impl IntoIterator<Item = (S, SurfaceKey, FaceKey)>,
) -> Vec<Candidate<S>> {
    let mut out: Vec<Candidate<S>> = Vec::new();
    for (side, record, witness) in faces {
        if !out.iter().any(|c| c.side == side && c.record == record) {
            out.push(Candidate {
                side,
                record,
                witness,
            });
        }
    }
    out
}

/// **One candidate's readings** (`[topo.one-record.kept]`): each face of
/// `closure`, the faces that would move onto it, `read` against it over
/// that face. A definite reading rules the candidate out at once; an
/// undecided one rules it out once every face is read, unless a
/// definite one follows. The one loop every act's rule runs.
///
/// # Errors
///
/// The candidate's ruling.
pub(crate) fn read_closure<F: Copy, V>(
    closure: impl IntoIterator<Item = F>,
    mut read: impl FnMut(F) -> Result<V, RuledOut>,
) -> Result<Vec<(F, V)>, RuledOut> {
    let mut ruling: Option<RuledOut> = None;
    let mut out = Vec::new();
    for f in closure {
        match read(f) {
            Ok(v) => out.push((f, v)),
            Err(RuledOut::Definite) => return Err(RuledOut::Definite),
            Err(RuledOut::Undecided) => ruling = Some(RuledOut::Undecided),
        }
    }
    ruling.map_or(Ok(out), Err)
}

/// **The records a holding retires, with the faces each moves**: `moved`
/// grouped by the record each face wears, in record order, each with
/// whether its chart faces as the kept record's does, from its first
/// face's reading (`aligned`) and that face's sense against
/// `sense_kept`, the kept witness's ([`charts_agree`]). The one grouping
/// every act's token takes.
pub(crate) fn retirements(
    moved: impl IntoIterator<Item = Moved>,
    sense_kept: bool,
) -> Vec<Retired> {
    let mut out: std::collections::BTreeMap<SurfaceKey, (bool, BTreeSet<FaceKey>)> =
        std::collections::BTreeMap::new();
    for m in moved {
        out.entry(m.record)
            .or_insert_with(|| {
                (
                    charts_agree(m.aligned, [m.sense, sense_kept]),
                    BTreeSet::new(),
                )
            })
            .1
            .insert(m.face);
    }
    out.into_iter()
        .map(|(record, (agree, moved))| Retired::new(record, agree, moved))
        .collect()
}

/// **One face a holding moves**, as [`retirements`] groups it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Moved {
    /// The face.
    pub(crate) face: FaceKey,
    /// The record it wears.
    pub(crate) record: SurfaceKey,
    /// Its sense.
    pub(crate) sense: bool,
    /// Whether its reading against the kept record found the two
    /// faces' material sides agreeing.
    pub(crate) aligned: bool,
}

impl OneRecord {
    /// The token retiring each of `retired` onto the record the rule
    /// `held`.
    pub(crate) fn retiring(retired: Vec<Retired>, held: &Held) -> Self {
        Self {
            kept: held.kept,
            retired,
        }
    }

    /// **The token a fold step's given pair mints**, on the census of
    /// keys its glue reads (`boolean::glue::GlueCensus`), with no reading
    /// in the step.
    pub(crate) fn of_given_census(kept: SurfaceKey, retired: Vec<Retired>) -> Self {
        Self { kept, retired }
    }

    /// A row's token, stated with no reading.
    #[cfg(test)]
    pub(crate) fn stated_for_tests(kept: SurfaceKey, retired: Vec<Retired>) -> Self {
        Self { kept, retired }
    }

    /// The record the moved faces are left on.
    pub(crate) fn kept(&self) -> SurfaceKey {
        self.kept
    }

    /// Every face the token moves, whichever record it retires.
    pub(crate) fn moved(&self) -> BTreeSet<FaceKey> {
        self.retired
            .iter()
            .flat_map(|r| r.moved.iter().copied())
            .collect()
    }

    /// Whether `record`'s chart faces as the kept one's does, where the
    /// token retires it; none where it does not.
    pub(crate) fn charts_agree(&self, record: SurfaceKey) -> Option<bool> {
        self.retired
            .iter()
            .find(|r| r.record == record && record != self.kept)
            .map(|r| r.charts_agree)
    }

    /// Whether the token retires `record`.
    pub(crate) fn retires(&self, record: SurfaceKey) -> bool {
        self.retired.iter().any(|r| r.record == record)
    }
}

/// **Whether two faces of one carrier have charts facing one way**,
/// given whether their material sides agree and each face's sense, which
/// turns its material side to its chart's normal: they face one way
/// where the materials agree and the senses do, or where neither does.
/// The one spelling every act's token takes. Reads no value.
pub(crate) fn charts_agree(materials_agree: bool, [a, b]: [bool; 2]) -> bool {
    materials_agree == (a == b)
}

/// **Why a candidate record does not hold** the faces that would move
/// onto it (`[topo.one-record.kept]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RuledOut {
    /// A face read apart from it, or of a kind no reading compares: a
    /// definite reading.
    Definite,
    /// No face read apart, and one read neither Zero nor apart: in band,
    /// or unread.
    Undecided,
}

/// **The kept record**: the first of `candidates`, in the act's written
/// order, that `holds` (every face that would move onto it reads Zero
/// against it, over that face), with what holding it read. Where none
/// holds, the ruling: [`RuledOut::Definite`] where every candidate is ruled
/// out by a definite reading, [`RuledOut::Undecided`] where one is ruled
/// out by undecided readings alone. Values only rule a candidate out:
/// between two that hold the order chooses.
///
/// # Errors
///
/// That ruling.
pub(crate) fn first_held<S, R>(
    candidates: impl IntoIterator<Item = Candidate<S>>,
    mut holds: impl FnMut(&Candidate<S>) -> Result<R, RuledOut>,
) -> Result<(Candidate<S>, R, Held), RuledOut> {
    let mut ruling = RuledOut::Definite;
    for candidate in candidates {
        match holds(&candidate) {
            Ok(read) => {
                let held = Held {
                    kept: candidate.record,
                };
                return Ok((candidate, read, held));
            }
            Err(RuledOut::Undecided) => ruling = RuledOut::Undecided,
            Err(RuledOut::Definite) => {}
        }
    }
    Err(ruling)
}

/// **Whether `face`'s record is also worn by a face of `body` outside
/// `decided`**, the faces the verdicts leave on one record: the census
/// [`kept_of`] reads on each side. Keys only.
pub(crate) fn worn_outside<T: Real>(
    body: &Body<T>,
    face: FaceKey,
    decided: &BTreeSet<FaceKey>,
) -> bool {
    let Some(record) = body.get_face(face).map(|f| f.surface) else {
        return false;
    };
    body.faces()
        .any(|(f, g)| g.surface == record && f != face && !decided.contains(&f))
}

/// **Which side's record a fold step's given pair keeps**, the census
/// of keys `boolean::glue::GlueCensus` runs for it, with no reading in
/// the step: the side whose record alone is also worn by faces outside
/// those the verdicts leave on one record, else `first`, the
/// first-written side. `worn` is [`worn_outside`] per side.
pub(crate) fn kept_of<S: Copy>(worn: &[(S, bool)], first: S) -> S {
    let mut outside = worn.iter().filter(|&&(_, w)| w);
    match (outside.next(), outside.next()) {
        (Some(&(side, _)), None) => side,
        _ => first,
    }
}

/// **The faces a verdict moves, from those it decided on the moving
/// side**: `decided`, and every face joined to one of these by an edge
/// across which the two wear one record, to closure. The closure stays
/// on the record each starts from and never follows an edge both of
/// whose sides are one face (a seam, a strut). Keys only.
///
/// # Panics
///
/// Where a face's loop does not walk: a link, which every door keeps
/// live.
pub(crate) fn moved_closure<T: Real>(body: &Body<T>, decided: &[FaceKey]) -> BTreeSet<FaceKey> {
    let mut out: BTreeSet<FaceKey> = decided
        .iter()
        .copied()
        .filter(|&f| body.get_face(f).is_some())
        .collect();
    let mut pending: Vec<FaceKey> = out.iter().copied().collect();
    while let Some(f) = pending.pop() {
        let key = body.proven_face(f).record().surface;
        for he in body.proven_face(f).half_edges() {
            let Some(mate) = body.mate(he).and_then(|m| body.face_of_half_edge(m)) else {
                continue;
            };
            if mate == f || out.contains(&mate) {
                continue;
            }
            if body.get_face(mate).is_some_and(|m| m.surface == key) {
                out.insert(mate);
                pending.push(mate);
            }
        }
    }
    out
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **Leaves the faces a verdict decided one carrier on one record**
    /// (module docs): each face of `token`'s moved set that still wears
    /// its other record is re-pointed onto the kept one through the
    /// describing re-chart ([`crate::attach::Rechart::shared`]), its
    /// sense restated so its material side is unchanged. The edges the
    /// move strands are restated: a description naming the other record
    /// names the kept one ([`Body::carried_redescriptions`]), and one
    /// naming the pair of them between two faces now both on the kept
    /// record rests in its chart. Every moved face's boundary is
    /// certified on the kept chart at the ordinary write gate, and the
    /// rows of every half of every edge it bounds are minted on the chart
    /// it is left on, through the site mint
    /// ([`Body::site_mint_read`], [`Body::plan_site_mint_read`],
    /// [`crate::pcurves::apply_site_rows`]), the faces read as the act
    /// finds them: the re-chart drops a moved face's rows, and a reader
    /// of its chart window (a cover, a lift) reads them. A neighbour
    /// keeps its halves' rows: the edges the act re-describes keep their
    /// carriers and intervals, which is all a row is stated over. A face the token does not
    /// move keeps its record. Reads no value.
    ///
    /// # Errors
    ///
    /// The site mint's, and the re-chart door's
    /// ([`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)).
    /// After a verdict decided Zero over every face it moves, a boundary
    /// that does not certify on the kept chart is a kernel defect, which
    /// the caller types as one.
    pub(crate) fn one_record(
        &mut self,
        site: crate::policy_lane::KernelSite,
        token: &OneRecord,
        tol: Tol,
    ) -> Result<(), EulerOpError> {
        let moved: Vec<FaceKey> = token
            .moved()
            .into_iter()
            .filter(|&f| self.get_face(f).is_some())
            .collect();
        // The faces are read as the act finds them, before the re-chart
        // drops their rows: a moved face it empties stores none after it,
        // and the site mint re-mints only a face that stores one.
        let found = self.site_mint_read(moved);
        self.recharted_onto(site, token, tol)?;
        let rows = self.plan_site_mint_read(
            found,
            |body, found| {
                Ok(found
                    .iter()
                    .map(|(face, from)| {
                        let rewired: Vec<_> = from
                            .rows
                            .loops
                            .iter()
                            .map(|(lk, cycle)| {
                                let cycle = cycle
                                    .iter()
                                    .copied()
                                    .map(crate::pcurves::SiteHalf::Existing)
                                    .collect();
                                (*lk, cycle)
                            })
                            .collect();
                        let mut site = body.site_face(*face, &rewired, None);
                        // Its loops come onto a chart their rows do not
                        // stand on: one a spline chart holds is left as
                        // found, as every door that moves a minted loop
                        // leaves it.
                        site.moved = true;
                        site
                    })
                    .collect())
            },
            crate::pcurves::SiteCarriers::Existing,
            Some(tol),
        )?;
        crate::pcurves::apply_site_rows(self, rows, None);
        Ok(())
    }
}

/// **What a sweep's reading of an edge's wedge decided across it**
/// ([`Body::dihedral_across`]).
#[derive(Debug)]
pub struct DihedralAcross<T: Real> {
    /// What the wedge demands the edge store
    /// ([`crate::edge_wedge_description`]).
    pub description: geom_brep::MustCarryDescription<T>,
    /// Two planes meeting at the π seam are one plane: the verdict that
    /// the two faces are one carrier. `None` for every other wedge and
    /// every other pair of kinds.
    pub one_carrier: Option<SmoothAcross>,
}

/// **The verdict that the two faces either side of an edge are one
/// carrier**, as the wedge reading across it decided two planes' join
/// the π seam.
/// Only that reading constructs one ([`Body::dihedral_across`]), and only
/// the act consumes it ([`Body::one_record_across`]): no caller states a
/// coincidence from an edge and a face.
///
/// ```compile_fail,E0451
/// let _ = topo::SmoothAcross {
///     edge: Default::default(),
///     faces: Default::default(),
///     margin: unimplemented!(),
/// };
/// ```
#[derive(Debug)]
#[must_use]
pub struct SmoothAcross {
    edge: crate::entity::EdgeKey,
    faces: [FaceKey; 2],
    margin: geom_core::MarginDiag,
}

impl SmoothAcross {
    /// The margin the reading decided the join smooth on.
    #[must_use]
    pub fn margin(&self) -> geom_core::MarginDiag {
        self.margin
    }
}

impl<T: Decide> Body<T> {
    /// **The wedge across `edge` between its faces' records
    /// `surfaces`**: the whole-edge fold over its walk, levered at its
    /// faces' extent, and what it demands the edge store
    /// ([`crate::edge_wedge_description`]), the reading a sweep takes at
    /// an edge it wrote. Two planes at the π seam come back with the
    /// verdict that its two faces are one carrier ([`SmoothAcross`]), on
    /// the margin the fold decided the first station's class smooth on
    /// (`geom_brep::WedgeClass::Seam`).
    ///
    /// # Errors
    ///
    /// [`BadArgument::Stale`](crate::euler::BadArgument::Stale) where
    /// `edge` does not resolve, carries no certified curve, or
    /// `surfaces` are not its two faces' records; the inner `Err` is the
    /// wedge's refusal.
    pub fn dihedral_across(
        &self,
        edge: crate::entity::EdgeKey,
        surfaces: [SurfaceKey; 2],
        band: geom_core::Band,
    ) -> Result<Result<DihedralAcross<T>, geom_brep::WedgeRefusal>, EulerOpError>
    where
        T: geom_brep::ScalarLanes,
    {
        self.stored_curve(edge)?;
        let stale = || {
            EulerOpError::Argument(crate::euler::BadArgument::Stale {
                role: "surfaces",
                key: crate::entity::EntityId::Edge(edge),
            })
        };
        let sides = crate::wedge_reach::edge_faces(self, edge);
        let wearing = |s: SurfaceKey| {
            sides
                .into_iter()
                .find(|&f| self.get_face(f).is_some_and(|face| face.surface == s))
        };
        let (Some(f1), Some(f2)) = (wearing(surfaces[0]), wearing(surfaces[1])) else {
            return Err(stale());
        };
        if f1 == f2 {
            return Err(stale());
        }
        // A pending face is no plane.
        let surface = |s: SurfaceKey| match self.get_surface(s) {
            Err(crate::SurfaceMiss::Stale) => Err(stale()),
            read => Ok(read.ok()),
        };
        let (s1, s2) = (surface(surfaces[0])?, surface(surfaces[1])?);
        let (verdict, description) =
            crate::edge_wedge::edge_wedge_read(self, edge, band).ok_or_else(stale)?;
        let description = match description {
            Ok(description) => description,
            Err(refusal) => return Ok(Err(refusal)),
        };
        let planes = matches!(
            (s1, s2),
            (
                Some(geom::Surface::Plane { .. }),
                Some(geom::Surface::Plane { .. })
            )
        );
        let one_carrier = match verdict {
            geom_brep::WedgeClass::Seam {
                margin: Some(margin),
                ..
            } if planes => Some(SmoothAcross {
                edge,
                faces: [f1, f2],
                margin,
            }),
            _ => None,
        };
        Ok(Ok(DihedralAcross {
            description,
            one_carrier,
        }))
    }
}

/// **Why the two faces a smooth join was decided across are not left
/// on one record** ([`Body::one_record_across`]).
#[derive(Debug)]
pub enum AcrossRefusal {
    /// Neither face's record holds the other face, read against it over
    /// that face (this crate's README `[topo.one-record.kept]`).
    Unheld {
        /// Whether a record was passed over on an undecided reading
        /// alone (else each was ruled out by a reading apart).
        undecided: bool,
    },
    /// The verdict's keys, or the re-chart ([`Body::one_record`]).
    Op(EulerOpError),
}

impl From<EulerOpError> for AcrossRefusal {
    fn from(error: EulerOpError) -> Self {
        Self::Op(error)
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **The two faces a smooth join was decided across, left on one
    /// record**: the dihedral reading decided the edge smooth
    /// ([`SmoothAcross`]); the kept record is the rule's
    /// (`[topo.one-record.kept]`): `first`'s record, the face the sweep
    /// wrote first, where the other face and its closure under
    /// same-record adjacency ([`moved_closure`]) each read Zero against
    /// it over itself, else the other's where `first` and its closure
    /// read Zero against that. The act ([`Body::one_record`]) moves the
    /// closure onto it on the token those readings mint, and the row is
    /// recorded. A smooth join that is no slit faces one way across the
    /// edge, so the two faces' material sides agree.
    ///
    /// Returns the row, its cells the two faces, `first`'s first; `None`,
    /// and nothing written, where they already wear one record.
    ///
    /// # Errors
    ///
    /// [`AcrossRefusal::Unheld`] where neither record holds; and
    /// [`BadArgument::Stale`](crate::euler::BadArgument::Stale) where the
    /// verdict's edge no longer joins its two faces or `first` is not one
    /// of them, and the re-chart's ([`Body::one_record`]), as
    /// [`AcrossRefusal::Op`].
    pub fn one_record_across(
        &mut self,
        verdict: SmoothAcross,
        first: FaceKey,
        band: geom_core::Band,
        tol: Tol,
    ) -> Result<Option<crate::Coincidence>, AcrossRefusal>
    where
        T: geom_brep::ScalarLanes,
    {
        let SmoothAcross {
            edge,
            faces,
            margin,
        } = verdict;
        crate::live::lookup(
            &self.edges,
            edge,
            crate::entity::EntityId::Edge,
            crate::live::Arg("edge"),
        )?;
        let sides = crate::wedge_reach::edge_faces(self, edge);
        let stale = |role, face| {
            EulerOpError::Argument(crate::euler::BadArgument::Stale {
                role,
                key: crate::entity::EntityId::Face(face),
            })
        };
        if let Some(&f) = faces.iter().find(|f| !sides.contains(f)) {
            return Err(stale("verdict", f).into());
        }
        let second = match faces {
            [a, b] if a == first => b,
            [a, b] if b == first => a,
            _ => return Err(stale("first", first).into()),
        };
        // The two faces as a run in the order the sweep wrote them: the
        // rule keeps by `[topo.one-record.kept]` in the first cap's order.
        // No in-box body reaches a ruling-out here (measured 2026-12-05):
        // the end cap's plane is the start cap's turned by π, about
        // 1.2e-16 rad off, far below ε over a box-sized extent, so a
        // mutant that skips the reading survives every real input. The
        // reading stays because it is the rule's, and it mints the token.
        let Some(token) =
            self.held_run(&[first, second], band)
                .map_err(|ruling| AcrossRefusal::Unheld {
                    undecided: ruling == RuledOut::Undecided,
                })?
        else {
            return Ok(None);
        };
        self.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)?;
        Ok(Some(crate::Coincidence {
            cells: [first, second].map(crate::census::result_face),
            more: [None; 3],
            relation: crate::Relation::SameOriented,
            site: crate::DecisionSite::SmoothJoin,
            margin,
            discharge: crate::Discharge::of(margin),
        }))
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **A merge's run of faces its margins decided one carrier, left on
    /// one record without the surgery** (`[topo.one-record.kept]`): the
    /// run's records in its face order (the body's) are its candidates,
    /// and the kept one is the first that every face of the run off it,
    /// with that face's closure under same-record adjacency
    /// ([`moved_closure`]), reads Zero against, each over itself. The act
    /// ([`Body::one_record`]) moves them onto it in one move. A run faces
    /// one way across every edge it was decided over, so each record's
    /// charts face as its faces' senses say. A run on one record moves
    /// nothing and reads nothing.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::RunUnheld`](crate::MergeCoplanarError::RunUnheld)
    /// where no record holds the run;
    /// [`MergeCoplanarError::OneRecordUncertified`](crate::MergeCoplanarError::OneRecordUncertified),
    /// the re-chart's refusal.
    ///
    /// # Panics
    ///
    /// Where a face of the run does not resolve: the merge hands it the
    /// faces of a run it read.
    pub(crate) fn one_record_of_run(
        &mut self,
        run: &[FaceKey],
        band: geom_core::Band,
        tol: Tol,
    ) -> Result<(), crate::MergeCoplanarError>
    where
        T: geom_brep::ScalarLanes,
    {
        let Some(token) =
            self.held_run(run, band)
                .map_err(|ruling| crate::MergeCoplanarError::RunUnheld {
                    faces: run.to_vec(),
                    undecided: ruling == RuledOut::Undecided,
                })?
        else {
            return Ok(());
        };
        self.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
            .map_err(|error| crate::MergeCoplanarError::OneRecordUncertified { error })
    }

    /// **The rule on a run of one body's faces** (`[topo.one-record.kept]`):
    /// the run's records in its order are the candidates, and the kept
    /// one is the first that every face of the run off it, with that
    /// face's closure under same-record adjacency ([`moved_closure`]),
    /// reads Zero against, each over itself. The token it mints; `None`
    /// where the run wears one record.
    ///
    /// # Errors
    ///
    /// The ruling where no record holds the run.
    ///
    /// # Panics
    ///
    /// Where a face of `run` does not resolve.
    fn held_run(
        &self,
        run: &[FaceKey],
        band: geom_core::Band,
    ) -> Result<Option<OneRecord>, RuledOut>
    where
        T: geom_brep::ScalarLanes,
    {
        let record = |f: FaceKey| self.proven_face(f).record().surface;
        let candidates = candidates(run.iter().map(|&f| ((), record(f), f)));
        if candidates.len() < 2 {
            return Ok(None);
        }
        let (kept, read, held) = first_held(candidates, |c| {
            let moving: Vec<FaceKey> = run
                .iter()
                .copied()
                .filter(|&f| record(f) != c.record)
                .collect();
            read_closure(moved_closure(self, &moving), |f| {
                crate::record_reading::zero_against((self, f), (self, c.witness), band)
            })
        })?;
        let sense_kept = self.proven_face(kept.witness).record().sense;
        let moved = read.into_iter().map(|(face, read)| {
            let f = self.proven_face(face).record();
            Moved {
                face,
                record: f.surface,
                sense: f.sense,
                aligned: read.aligned,
            }
        });
        Ok(Some(OneRecord::retiring(
            retirements(moved, sense_kept),
            &held,
        )))
    }

    /// Whether every face of `run` wears one record.
    pub(crate) fn wears_one_record(&self, run: &[FaceKey]) -> bool {
        let mut records = run.iter().map(|&f| self.proven_face(f).record().surface);
        let first = records.next();
        records.all(|r| Some(r) == first)
    }
}

#[cfg(test)]
#[path = "one_record_rows.rs"]
mod rows;
