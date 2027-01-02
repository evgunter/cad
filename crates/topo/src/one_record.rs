//! **A coincidence verdict's token and the one act that consumes it**
//! (DESIGN `[coincidence.door]`, `[verdicts.closeness]`; its mechanics in
//! this crate's README `[topo.one-record]`).
//!
//! Pair verdicts only propose which faces may be one; they never
//! compose. A [`OneRecord`] is minted by one reading alone, the class
//! reading ([`mint`]): of the records the proposed class wears, one
//! that holds within ε every cell the act moves and the description
//! each moved face wore, read over the region each face covers
//! ([`worst_cell`]). The kept record is the
//! first listed that holds. Where none holds, the act refuses typed as
//! the input's ([`ClassUnheld`]). [`Body::one_record`] is the one act
//! that consumes a token; no caller hands it a record. A face the
//! token does not move keeps its record, whatever record it wears.

use std::collections::BTreeSet;

use geom_core::{Band, Decide, Held, Indeterminate, Margin, MarginDiag, Real, Sign, Tol};

use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::euler::EulerOpError;
use geom_brep::plane_gap::{PlaneGap, RegionPiece};

geom_core::decisions! {
    /// Whether a class's record describes every face in it.
    pub enum OneRecordRead {
        /// Which of two cells is the worse described.
        WorstCell,
        /// The record holds over the face's region.
        OverRegion,
        /// A cell is on the record.
        CellOnRecord,
        /// The face's boundary is on the record.
        OnRecord,
    }
}

/// **A class read whole, ready to be acted on**: one kept record, and
/// each record retired onto it ([`Retired`]) with the faces it moves
/// there. Minted only by the class reading ([`mint`]).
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
    /// as the kept one's where `charts_agree`.
    fn new(record: SurfaceKey, charts_agree: bool, moved: BTreeSet<FaceKey>) -> Self {
        Self {
            record,
            charts_agree,
            moved,
        }
    }
}

impl OneRecord {
    /// The token retiring each of `retired` onto `kept`: [`mint`]'s,
    /// once its reading held.
    fn retiring(kept: SurfaceKey, retired: Vec<Retired>) -> Self {
        Self { kept, retired }
    }

    /// The record the moved faces are left on.
    pub(crate) fn kept(&self) -> SurfaceKey {
        self.kept
    }

    /// The records retired, each with the faces it moves.
    #[cfg(test)]
    pub(crate) fn retired(&self) -> impl Iterator<Item = (SurfaceKey, &BTreeSet<FaceKey>)> {
        self.retired.iter().map(|r| (r.record, &r.moved))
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

/// **The edges a merge's act took the curves of**, each with the
/// description it would rest by. While this is held, each such edge has no
/// carrier by type ([`crate::null::NoCarrier::Withheld`]): nothing can read
/// how it was described. [`Body::settle_withheld`] consumes it, at the end
/// of its class's surgery and before any gate: the merge records a curved
/// run's refusing gate as a skip, so a gate that met one of these would
/// lose a merge and say nothing of why.
#[must_use = "each edge is gone after the surgery or refuses: settle it"]
#[derive(Clone, Debug)]
pub(crate) struct Withheld<T: Real> {
    edges: Vec<(crate::entity::EdgeKey, geom_brep::EdgeCurveSpec<T>)>,
}

impl<T: Real> Default for Withheld<T> {
    fn default() -> Self {
        Self { edges: Vec::new() }
    }
}

impl<T: Real> Withheld<T> {
    /// The edges a re-chart withheld.
    pub(crate) fn of(edges: Vec<(crate::entity::EdgeKey, geom_brep::EdgeCurveSpec<T>)>) -> Self {
        Self { edges }
    }

    /// Whether the act withheld none.
    pub(crate) fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    /// The edges, to be settled.
    pub(crate) fn into_edges(self) -> Vec<(crate::entity::EdgeKey, geom_brep::EdgeCurveSpec<T>)> {
        self.edges
    }
}

/// **Whether two faces of one carrier have charts facing one way**,
/// given whether their material sides agree and each face's sense, which
/// turns its material side to its chart's normal: they face one way
/// where the materials agree and the senses do, or where neither does.
/// The one spelling every act's token takes. Reads no value.
pub(crate) fn charts_agree(materials_agree: bool, [a, b]: [geom_brep::FaceSense; 2]) -> bool {
    materials_agree == (a == b)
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

/// **One record a proposed class wears**, as the act proposing the
/// class states it to the reading ([`mint`]).
#[derive(Clone, Debug)]
pub(crate) struct Wearer {
    /// The record.
    pub(crate) record: SurfaceKey,
    /// A face of the class wearing it: the face a refusal naming this
    /// record names.
    pub(crate) face: FaceKey,
    /// How its chart faces, against one material side shared by the
    /// whole class: two records' charts face one way where their
    /// `facing` agree ([`charts_agree`]).
    pub(crate) facing: bool,
    /// The faces wearing it that the act moves where another record is
    /// kept: its decided faces' closure under same-record adjacency
    /// ([`moved_closure`]).
    pub(crate) moves: BTreeSet<FaceKey>,
}

/// **How the worst cell of a class read against a record**
/// ([`ClassUnheld`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it — `pncad` re-exports `topo`
/// whole — and the Python door says which refusal it rides in
/// (`class_unheld`) and carries its sentence, which names the cell, how
/// it stands and the kept face. Publishing it owes the CUR3 property row
/// `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a class in band from
/// one definitely off, from one that only a bound was read of, or from
/// one unread,** without reading the sentence. When the façade carries the reading, delete this paragraph
/// and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClassReading {
    /// How far the cell stands off the record was measured, and is neither
    /// within the band nor past it.
    InBand(Indeterminate),
    /// **The cell's only reading is a bound from above, and it is past ε.**
    /// The cell is not shown to stand on the record, and nothing shows it
    /// off: it may lie on it. The margin runs from zero to the bound.
    Bounded(Indeterminate),
    /// The cell stands definitely off the record, though every link of
    /// the class read Zero.
    Definite(MarginDiag),
    /// Nothing bounds the cell against the record ([`ClassUnread`]):
    /// nothing reads the class and it does not act.
    Unread(ClassUnread),
}

/// **Why the class reading bounds nothing** ([`ClassReading::Unread`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassUnread {
    /// The moved face's own description and the kept record are two
    /// kinds: no closed form bounds one against the other over a region.
    TwoKinds {
        /// The moved face's own description's kind.
        own: geom::SurfaceKind,
        /// The kept record's kind.
        kept: geom::SurfaceKind,
    },
    /// Two descriptions of this one kind that nothing bounds: two splines
    /// whose nets do not compare ([`geom_brep::one_net`]), a fitted
    /// surface, or two cones whose axes do not stand within a right angle.
    NoBound(geom::SurfaceKind),
    /// The region the bound is read over, the moved face's cover ball,
    /// does not read.
    RegionUnread,
    /// A boundary edge of a moved planar face with no cover: its carrier's
    /// reading refused, or an end is not a finite point.
    EdgeUnbounded,
    /// A certified edge of a moved face on which the within-band reader
    /// the edge certificate reads with reaches no verdict against the kept
    /// record: no bound on its carrier's distance from it, or a spline
    /// record.
    EdgeUnread,
    /// An edge that the act would describe again by the kept record and the
    /// surface beside it, one of them a spline, a pair on which nothing
    /// certifies an edge that lies on both ([`unstated`]).
    EdgeUnstated,
}

/// **A proposed class the record it would keep does not hold**: faces
/// whose links each read one carrier (or which a record declared one),
/// which the act would leave on one record, but where no record the
/// class wears holds every cell the act moves within ε. The
/// input's geometry, not a kernel defect: which link to leave unglued
/// would be a guess (DESIGN `[verdicts.consumers]`,
/// `[intrinsic.no-guess]`), so the act refuses, naming the worst cell
/// against the first record the act lists.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassUnheld {
    /// A face wearing the record the worst cell was read against; where
    /// no face of the body wears it (the Boolean's result kept none of
    /// the faces that did), the first face the act would move onto it.
    pub kept: FaceKey,
    /// The worst cell: a vertex of a moved face, an edge of one, or the
    /// face itself where its own description was bounded over its
    /// region.
    pub cell: EntityId,
    /// How it read.
    pub reading: ClassReading,
}

/// The lever a class refusal with a size offers.
pub(crate) const CLASS_LEVER: &str = "tighten ε below the gap between the faces, or move the \
     geometry so one face's surface holds every face of the class";

/// The lever a class refusal with nothing read offers: no tolerance
/// reads what has no bound.
pub(crate) const CLASS_UNREAD_LEVER: &str = "describe the faces the act would leave on one \
     record by one kind the reading bounds (planes, spheres, cylinders, cones, tori, or \
     splines on one net), with edges it bounds, or move the geometry apart so the faces are not proposed as one";

impl core::fmt::Display for ClassUnheld {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            kept,
            cell,
            reading,
        } = self;
        let against = match reading {
            ClassReading::InBand(diag) => {
                format!("stands in band of it (margin {:e})", diag.margin)
            }
            ClassReading::Bounded(diag) => {
                format!("is not shown to stand on it (margin {:e})", diag.margin)
            }
            ClassReading::Definite(margin) => {
                format!("stands definitely off it (margin {margin:e})")
            }
            ClassReading::Unread(ClassUnread::TwoKinds { own, kept }) => format!(
                "cannot be bounded against it: its own {} description and the kept {} \
                 record are two kinds, which no closed form bounds over a region",
                own.name(),
                kept.name()
            ),
            ClassReading::Unread(ClassUnread::NoBound(kind)) => format!(
                "cannot be bounded against it: nothing bounds these two {} descriptions \
                 over a region",
                kind.name()
            ),
            ClassReading::Unread(ClassUnread::RegionUnread) => {
                "cannot be bounded against it: the region it covers does not read".to_owned()
            }
            ClassReading::Unread(ClassUnread::EdgeUnbounded) => {
                "cannot be bounded against it: the edge has no cover to bound it by".to_owned()
            }
            ClassReading::Unread(ClassUnread::EdgeUnread) => {
                "cannot be bounded against it: the edge certificate's within-band reader \
                 reaches no verdict on the edge"
                    .to_owned()
            }
            ClassReading::Unread(ClassUnread::EdgeUnstated) => {
                "cannot be described on it: the edge would lie between the kept record and \
                 the surface beside it, one of them a spline, and nothing certifies it there"
                    .to_owned()
            }
        };
        let (claim, lever) = match reading {
            ClassReading::Unread(_) => (
                "the record it would keep cannot be read against every cell the act moves",
                CLASS_UNREAD_LEVER,
            ),
            ClassReading::Bounded(_) => (
                "the record it would keep cannot be read against every cell the act moves",
                CLASS_LEVER,
            ),
            ClassReading::InBand(_) | ClassReading::Definite(_) => (
                "no record they wear holds every cell the act moves within ε",
                CLASS_LEVER,
            ),
        };
        let blame = match reading {
            ClassReading::Unread(_) | ClassReading::Bounded(_) => {
                "the reading's reach, not the input's geometry"
            }
            ClassReading::InBand(_) | ClassReading::Definite(_) => {
                "the input's geometry is to blame"
            }
        };
        write!(
            f,
            "faces the act would leave on one record (each link read one carrier, or a \
             record declared it one) are no one record: {claim}: {cell} {against}, read against the record of face {kept}: {blame}. {}",
            geom_core::lever_recourse(lever, None)
        )
    }
}

impl ClassUnheld {
    /// Its standing to a ladder ([`geom_core::ladder::Refusal`]): the
    /// worst cell's margin where it is measured in band or only bounded,
    /// since a tolerance the bound fits decides it; in band with no margin
    /// where it is definite, since a tighter tolerance parts a link; a
    /// limit where nothing bounds it.
    pub(crate) fn refusal(&self) -> geom_core::ladder::Refusal {
        match self.reading {
            ClassReading::InBand(diag) | ClassReading::Bounded(diag) => {
                geom_core::ladder::Refusal::Margin(diag)
            }
            ClassReading::Definite(_) => geom_core::ladder::Refusal::InBand,
            ClassReading::Unread(_) => geom_core::ladder::Refusal::Limit,
        }
    }
}

/// A cell's reading with the size it was read at (the reading's own
/// magnitude, unreported), for choosing which cell a refusal names.
type Read<T> = (EntityId, ClassReading, T);

/// Whether `a` is a worse reading than `b`: unread, then definite, then
/// in band, then only bounded, so that a refusal names a cell that was
/// measured where there is one; within a standing, the one whose size is larger, off the log
/// (ledger row F50): the class refuses whichever is named, and each reads
/// as it is said to. The earlier is kept at a tie.
fn worse<T: Decide>(a: &Read<T>, b: &Read<T>) -> bool {
    let rank = |r: &ClassReading| match *r {
        ClassReading::Unread(_) => 3,
        ClassReading::Definite(_) => 2,
        ClassReading::InBand(_) => 1,
        ClassReading::Bounded(_) => 0,
    };
    let (ra, rb) = (rank(&a.1), rank(&b.1));
    ra > rb
        || (ra == rb
            && ra < 3
            && geom_core::k_stats::steer(OneRecordRead::WorstCell, Margin::of(a.2 - b.2), "F50")
                == geom_core::k_stats::Pick::Positive)
}

/// **The worst cell of `faces`, all wearing one record, against the
/// `kept` record**, at `band`; none where every reading is Zero. Two
/// readings bound each face over the region it covers: **where it is**,
/// each cell against `kept`; and **what it was**, the face's own
/// description against `kept`.
///
/// **Where it is** is read with the write gate's own instruments,
/// spelled once for both, so a cell held here passes those readings of
/// it after the act ([`Body::one_record`]):
///
/// - each vertex by the point-to-surface residual
///   ([`geom_brep::implicit_residual`], a plane's offset on a plane);
/// - each certified edge's residual at every certification sample
///   ([`crate::attach::edge_sample_residuals`]): the residual the edge
///   certificate's per-sample check reads of a carried edge's carrier
///   against the kept record, and on a plane the one the re-chart's
///   boundary check reads of an unvouched side's interior;
/// - a carried edge's stored witness by the same residual, as the
///   certificate reads it against the kept record;
/// - each certified edge whole by the within-band reader as the edge
///   certificate reads one operand ([`geom_brep::edge_operand`], through
///   [`geom_brep::ValueLanes::within_band`]): within the band, definitely
///   off it, in its gap (in band), or no verdict
///   ([`ClassUnread::EdgeUnread`]).
///
/// The gate reads each edge by one of these according to how the act
/// restates it, so the class reads every edge by all of them. A null
/// scaffold edge is zero long, its locus its ends, which are read. What
/// the class does not read is listed at [`Body::one_record`].
///
/// **What it was**:
///
/// - **Two planes.** The own plane's offset less `kept`'s (its chart
///   turned where `agree` is false) is affine in the point, so it is read
///   at each vertex of the face's loops (scaffold-chord ends and lone ring
///   vertices included) and over each boundary edge: a line at its
///   carrier's two ends (an affine function on a segment is largest at an
///   end); any other kind at the ends of the function's range over the
///   edge's cover ([`crate::cover::edge_cover`],
///   [`geom::cover::Cover::range_along`]), a sound bound on the whole edge
///   whatever its kind, which past the band shows no point of it off. An affine function's largest magnitude over a
///   planar region is reached on its boundary, so that bounds it on the
///   face's whole region ([`boundary_pieces`], the reader the
///   face-pair door reads two planes' gap by). An edge with no cover
///   reads nothing ([`ClassUnread::EdgeUnbounded`]).
/// - **Two descriptions of one curved kind** (sphere, cylinder, cone,
///   torus). The displacement's closed-form upper bound between them over
///   the ball holding the face
///   ([`geom_brep::carrier_eq::displacement_over`]; ledger row F51), named
///   by the face.
/// - **Two splines.** How far the two nets put the surfaces apart at most,
///   under a map that faces the charts as `agree` says
///   ([`geom_brep::one_net::surfaces_part`]), named by the face. No
///   residual reads a cell against a spline, so **where it is** is bounded
///   by the certificates, once the kept record is chosen
///   ([`spline_cells_hold`]).
///
/// A pair of two kinds, a kind with no bound, or a face whose ball does
/// not read, reads nothing and the class does not act
/// ([`ClassReading::Unread`]).
///
/// # Panics
///
/// Where a face, a link of it or its record does not resolve: the faces
/// are the class the act read off the body.
fn worst_cell<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    kept: &geom::Surface<T>,
    agree: bool,
    band: Band,
) -> Option<Read<T>> {
    let plane = |s: &geom::Surface<T>| match *s {
        geom::Surface::Plane { frame, .. } => Some((frame.origin(), frame.axis())),
        _ => None,
    };
    let kept_plane = plane(kept);
    let kept_value = kept.value_view();
    let mut worst = Worst { band, worst: None };
    let mut seen = BTreeSet::new();
    for &f in faces {
        // The vertices an earlier face read: this face's description is
        // read at the rest.
        let mut before = seen.clone();
        let face = body.proven_face(f);
        let record = face.record().surface;
        let own = body.get_surface(record).unwrap_or_else(|miss| {
            unreachable!("the class reading: {f:?} wears {record:?}, which reads {miss:?}")
        });
        let unread = |cell, why| Some((cell, ClassReading::Unread(why), T::zero()));
        // What the face was: two planes as their gap (the own chart
        // turned where the two face apart), read with the cells below;
        // two curved descriptions over the ball.
        let description = match (kept_plane, plane(own)) {
            (Some((ko, kn)), Some((oo, on))) => {
                let relation = if agree {
                    geom_brep::CarrierRelation::SameOriented
                } else {
                    geom_brep::CarrierRelation::SameOpposite
                };
                Some(PlaneGap::of(
                    &geom_brep::PlaneDesc {
                        origin: ko,
                        normal: kn,
                    },
                    &geom_brep::PlaneDesc {
                        origin: oo,
                        normal: on,
                    },
                    relation,
                ))
            }
            (None, None) if let Some(gap) = spline_gap(own, kept, agree) => {
                let cell = EntityId::Face(f);
                match gap {
                    Some(gap) => worst.read_bound(OneRecordRead::OverRegion, cell, gap),
                    None => return unread(cell, ClassUnread::NoBound(own.kind())),
                }
                seen.extend(face.boundary().map(|member| member.vertex()));
                continue;
            }
            (None, None) if own.kind() == kept.kind() => {
                let bound = match region_bound(body, f, own, kept, band) {
                    Ok(bound) => bound,
                    Err(why) => return unread(EntityId::Face(f), why),
                };
                worst.read_bound(OneRecordRead::OverRegion, EntityId::Face(f), bound);
                None
            }
            _ => {
                return unread(
                    EntityId::Face(f),
                    ClassUnread::TwoKinds {
                        own: own.kind(),
                        kept: kept.kind(),
                    },
                );
            }
        };
        for member in face.boundary() {
            let v = member.vertex();
            if seen.insert(v) {
                let point = crate::readback::vertex_point(body, v).unwrap_or_else(|miss| {
                    unreachable!(
                        "the class reading: {f:?}'s loop holds {v:?}, which reads {miss:?}"
                    )
                });
                let cell = EntityId::Vertex(v);
                worst.read_as(
                    OneRecordRead::CellOnRecord,
                    cell,
                    geom_brep::implicit_residual(kept, point),
                );
            }
        }
        for edge in body.run_edges(&face.half_edges()) {
            let cell = EntityId::Edge(edge);
            if let Some(curve) = body.proven_edge(edge).certified() {
                let (t0, t1) = curve.params();
                let mut size = T::zero();
                for residual in
                    crate::attach::edge_sample_residuals(curve, kept, 0..geom_brep::CERT_SAMPLES)
                {
                    size = size.max(residual.abs());
                    worst.read_as(OneRecordRead::CellOnRecord, cell, residual);
                }
                // A carried edge's description keeps its stored witness
                // verbatim, and the certificate reads it against each
                // surface of the pair it then names.
                if let geom_brep::EdgeDescription::Intersection {
                    selector: geom_brep::CurveSelector::Witness(witness),
                    ..
                }
                | geom_brep::EdgeDescription::TangentIntersection { witness, .. } =
                    curve.description()
                {
                    let residual = geom_brep::implicit_residual(kept, *witness);
                    size = size.max(residual.abs());
                    worst.read_as(OneRecordRead::CellOnRecord, cell, residual);
                }
                match T::within_band(
                    geom_brep::Reader::EdgeOperand,
                    &curve.carrier().value_view(),
                    (t0.without_tangent(), t1.without_tangent()),
                    &kept_value,
                    band,
                ) {
                    Ok(geom_brep::BandReading::Within { .. }) => {}
                    Ok(geom_brep::BandReading::Off { margin }) => {
                        worst.note((cell, ClassReading::Definite(margin), size));
                    }
                    Err(geom_brep::BandRefusal::Gap(diag)) => {
                        worst.note((cell, ClassReading::InBand(diag), size));
                    }
                    Err(geom_brep::BandRefusal::Limit(_)) => {
                        return unread(cell, ClassUnread::EdgeUnread);
                    }
                }
            }
        }
        // The description over the face's boundary, at the vertices this
        // face first read and over every boundary edge.
        if let Some(gap) = description
            && let Err(edge) = boundary_pieces(body, f, &mut before, |cell, piece| {
                let off = gap.at(&piece);
                if piece.is_point() {
                    worst.read_as(OneRecordRead::OnRecord, cell, off);
                } else {
                    worst.read_bound(OneRecordRead::OnRecord, cell, off);
                }
            })
        {
            return unread(EntityId::Edge(edge), ClassUnread::EdgeUnbounded);
        }
    }
    worst.worst
}

/// **An edge that the act would leave described by a pair that nothing
/// certifies**, where it has one: between a face of `moved`, which goes onto
/// `kept` (with its key where this body holds it), and a face that stays. Its
/// description is a chart's image or a pair, neither names the kept record,
/// and the act states it again on the pair of the two
/// ([`Body::one_record`]). A plane and a spline certify an edge that lies on
/// both, and so do two surfaces of closed form. A spline and any other do not.
///
/// An edge with its image on the spline that stays keeps it beside a record of
/// closed form, and a transversal one keeps its intersection.
fn unstated<T: Decide>(
    body: &Body<T>,
    moved: impl Iterator<Item = FaceKey>,
    (key, kept): (Option<SurfaceKey>, &geom::Surface<T>),
) -> Option<Read<T>> {
    let plane = |s: &geom::Surface<T>| matches!(s, geom::Surface::Plane { .. });
    if plane(kept) {
        return None;
    }
    let moved: BTreeSet<FaceKey> = moved.collect();
    let spline = kept.spline_chart().is_some();
    let edges = (moved.iter()).flat_map(|&f| body.run_edges(&body.proven_face(f).half_edges()));
    for edge in edges {
        let [a, b] = crate::wedge_reach::edge_faces(body, edge);
        let stays = match (moved.contains(&a), moved.contains(&b)) {
            (true, false) => b,
            (false, true) => a,
            _ => continue,
        };
        let beside = body.proven_face(stays).record().surface;
        if key == Some(beside) {
            continue;
        }
        let (Ok(other), Some(curve)) =
            (body.get_surface(beside), body.proven_edge(edge).certified())
        else {
            continue;
        };
        let other_spline = other.spline_chart().is_some();
        let kept_as_it_is = match curve.description() {
            geom_brep::EdgeDescription::Chart(c) => {
                key == Some(c.surface) || (c.surface == beside && other_spline && !spline)
            }
            geom_brep::EdgeDescription::OnPair { .. } => false,
            _ => true,
        };
        if !kept_as_it_is && !plane(other) && (spline || other_spline) {
            let why = ClassReading::Unread(ClassUnread::EdgeUnstated);
            return Some((EntityId::Edge(edge), why, T::zero()));
        }
    }
    None
}

/// How far two spline records stand apart at most, their charts facing one
/// way where `agree`: `None` where either is no spline, and `Some(None)`
/// where nothing bounds the two.
#[allow(clippy::option_option)]
fn spline_gap<T: Decide>(
    own: &geom::Surface<T>,
    kept: &geom::Surface<T>,
    agree: bool,
) -> Option<Option<T>> {
    match (own, kept) {
        (geom::Surface::Nurbs(own), geom::Surface::Nurbs(kept)) => {
            Some(geom_brep::one_net::surfaces_part(own, kept, agree))
        }
        _ => None,
    }
}

/// How far two spline records stand apart at most, whichever way their
/// charts face: a point of either is within it of the other. `None` where
/// either is no spline, or where nothing bounds the two.
fn parted_either_way<T: Decide>(a: &geom::Surface<T>, b: &geom::Surface<T>) -> Option<T> {
    [true, false]
        .into_iter()
        .filter_map(|agree| spline_gap(a, b, agree).flatten())
        .reduce(T::min)
}

/// **Every cell of `faces` against the spline record `kept`**, by what the
/// body's certificates hold (the rule of [`worst_cell`]'s two splines).
///
/// - A certified edge whose description names the kept record, by `key`
///   where the faces' body holds it, stands from it within what its own
///   certificate measured and bounded ([`geom_brep::Certificate`]). Any
///   other stands no farther than the two surfaces stand apart plus what it
///   was from its face's: within its certificate's where its description
///   names the face's record, and within its row's on this face
///   ([`crate::PcurveCache`]) otherwise. An edge with none of these whose
///   description names another spline record of the body stands no farther
///   than that record's surface and the kept one stand apart plus its
///   certificate's: so reads the edge between two faces of a class that both
///   leave their records for a third. An edge that names no spline reads
///   nothing.
/// - A vertex was within that of one of the face's edges at it and how far
///   it stands from the edge's end there.
///
/// A key names one surface for as long as the body holds it: nothing
/// restates a live key's surface as another. A certificate is over its
/// edge's whole stored interval, since every door that writes an interval
/// certifies the edge on it. So what a certificate says of the kept key
/// holds of `kept`, over the edge as it stands. A key of another body names
/// nothing here, so [`mint_across`] gives none.
///
/// The certificates are a certifying scalar's alone, so this is a certify
/// half (`geom-core` README, DL5.3): the kept record is chosen before it
/// runs, and nothing is chosen on what it finds.
///
/// # Errors
///
/// The worst cell, where one does not read Zero.
fn spline_cells_hold<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    faces: &BTreeSet<FaceKey>,
    (key, kept): (Option<SurfaceKey>, &geom::Surface<T>),
    agree: bool,
    band: Band,
) -> Result<(), Read<T>> {
    debug_assert!(
        key.is_none_or(|key| body
            .get_surface(key)
            .is_ok_and(|own| core::ptr::eq(own, kept))),
        "the kept record's key names its surface in the faces' body"
    );
    T::certified(SplineCells {
        body,
        faces,
        key,
        kept,
        agree,
        band,
    })?;
    Ok(())
}

/// [`spline_cells_hold`]'s half.
struct SplineCells<'a, T: Real> {
    body: &'a Body<T>,
    faces: &'a BTreeSet<FaceKey>,
    /// The kept record's key, where `body` holds it.
    key: Option<SurfaceKey>,
    kept: &'a geom::Surface<T>,
    agree: bool,
    band: Band,
}

impl<T: geom_brep::ScalarLanes> geom_core::CertifyHalf<T> for SplineCells<'_, T> {
    type Record = ();
    type Finding = Read<T>;

    // bounds: certify-half — 2026-12-03 (PR 8100), the certify half (geom-core README DL5.3): the
    // clause on CertifyHalf::run, which makes a half no function at a dual; reads no bracket
    fn run(self) -> Result<(), Read<T>>
    where
        T: geom_core::Certifies + geom_core::CertifiedBounds,
    {
        let Self {
            body,
            faces,
            key,
            kept,
            agree,
            band,
        } = self;
        let mut worst = Worst { band, worst: None };
        for &f in faces {
            let face = body.proven_face(f);
            let record = face.record().surface;
            let Some(gap) = body
                .get_surface(record)
                .ok()
                .and_then(|own| spline_gap(own, kept, agree))
            else {
                continue;
            };
            let unread = |cell, why| Err((cell, ClassReading::Unread(why), T::zero()));
            let Some(gap) = gap else {
                return unread(EntityId::Face(f), ClassUnread::NoBound(kept.kind()));
            };
            let mut unread_yet: BTreeSet<crate::entity::VertexKey> =
                face.boundary().map(|member| member.vertex()).collect();
            for he in face.half_edges() {
                let edge = crate::live::proven(&body.half_edges, he, EntityId::HalfEdge).edge;
                let data = body.proven_edge(edge);
                // A null scaffold edge is zero long, and its ends are read.
                let Some(curve) = data.certified() else {
                    continue;
                };
                let certificate = T::held(curve.certificate());
                let named = crate::attach::Named::of_description(curve.description());
                let certified = (certificate.max_residual, certificate.limb_sup);
                // How far the surface it was read against stands from the
                // kept one, and the two numbers its certificate holds,
                // each decided: the greater is within where both are.
                let (gap, (was, limb)) = if named.keys().any(|k| Some(k) == key) {
                    (T::zero(), certified)
                } else if named.keys().any(|k| k == record) {
                    (gap, certified)
                } else if let Some(row) = body.pcurve(he) {
                    (gap, row.certificate().limbs())
                } else if let Some(through) = (named.keys())
                    .filter_map(|k| parted_either_way(body.get_surface(k).ok()?, kept))
                    .reduce(T::min)
                {
                    (through, certified)
                } else {
                    return unread(EntityId::Edge(edge), ClassUnread::EdgeUnread);
                };
                // A sum of distances, by the triangle inequality, and a
                // certificate's largest residual is over all that it reads
                // and not over this surface alone. So both are bounds from
                // above, which show a cell on the record and never off it.
                let mut within = |cell, more: T| {
                    let far = gap + more;
                    worst.read_bound(OneRecordRead::CellOnRecord, cell, far + was);
                    let stored = Held::bound_read(far) + Held::bound(limb);
                    worst.read_held(OneRecordRead::CellOnRecord, cell, stored, far);
                };
                within(EntityId::Edge(edge), T::zero());
                let (ends, (t0, t1)) = (crate::query::edge_ends(body, edge), curve.params());
                for (v, t) in [(ends.0, t0), (ends.1, t1)] {
                    if unread_yet.remove(&v) {
                        let point = crate::readback::vertex_point(body, v).unwrap_or_else(|miss| {
                            unreachable!("{f:?}'s loop holds {v:?}, which reads {miss:?}")
                        });
                        within(
                            EntityId::Vertex(v),
                            (point - curve.carrier().eval(t)).norm(),
                        );
                    }
                }
            }
            if let Some(&v) = unread_yet.first() {
                return unread(EntityId::Vertex(v), ClassUnread::EdgeUnread);
            }
        }
        worst.worst.map_or(Ok(()), Err)
    }
}

/// The worst reading so far of [`worst_cell`], at its band.
struct Worst<T: Decide> {
    band: Band,
    worst: Option<Read<T>>,
}

impl<T: Decide> Worst<T> {
    /// Keeps `read` where it is worse than the worst so far ([`worse`]).
    fn note(&mut self, read: Read<T>) {
        if self.worst.as_ref().is_none_or(|w| worse(&read, w)) {
            self.worst = Some(read);
        }
    }

    /// Decides `margin` as `name` at the band, keeping it unless Zero.
    fn read_as<N: geom_core::decision::Names>(&mut self, name: N, cell: EntityId, margin: T) {
        self.read(name, cell, Margin::of(margin), margin, ClassReading::InBand);
    }

    /// [`Self::read_as`] where `most` bounds the cell's distance from above:
    /// past ε it shows nothing ([`ClassReading::Bounded`]).
    fn read_bound<N: geom_core::decision::Names>(&mut self, name: N, cell: EntityId, most: T) {
        self.read_held(name, cell, Held::bound_read(most), most);
    }

    /// [`Self::read_bound`] of a bound that an `f64` went into, `size` its
    /// part at the scalar, for choosing which cell to name.
    fn read_held<N: geom_core::decision::Names>(
        &mut self,
        name: N,
        cell: EntityId,
        most: Held<T>,
        size: T,
    ) {
        let margin = Margin::held(most).upper_bound();
        self.read(name, cell, margin, size, ClassReading::Bounded);
    }

    /// Decides `margin`, `open` the reading it is where it is undecided.
    fn read<N, V, A>(
        &mut self,
        name: N,
        cell: EntityId,
        margin: Margin<V, A>,
        size: T,
        open: impl FnOnce(Indeterminate) -> ClassReading,
    ) where
        N: geom_core::decision::Names,
        V: Decide,
        A: geom_core::predicate::MarginTerms,
    {
        let reading = match geom_core::k_stats::decide_reported(name, margin, self.band) {
            Ok(decided) if decided.sign == Sign::Zero => return,
            Ok(decided) => ClassReading::Definite(decided.margin),
            Err(diag) => open(N::erase(diag)),
        };
        self.note((cell, reading, size.abs()));
    }
}

/// **A planar face's boundary, as its region's pieces**
/// ([`RegionPiece`]): each vertex of `f`'s loops not yet in `seen`
/// (scaffold-chord ends and lone ring vertices included) as a point;
/// each boundary edge that is a line as its carrier's two ends (an
/// affine function on a segment is largest at an end); any other edge
/// as its cover ([`crate::cover::edge_cover`]), which holds the whole
/// edge whatever its kind. A null scaffold edge is zero long, its locus
/// its ends, which are its vertices: it adds no piece. `visit` takes
/// each piece with its cell.
///
/// An affine function's largest magnitude over a planar region is
/// reached on its boundary, so these pieces bound one over the face's
/// whole region ([`PlaneGap::at`]). The class reading reads a moved
/// face's own plane against the kept one by them ([`worst_cell`]), and
/// the face-pair door two planes' gap over the faces it decides
/// ([`crate::carrier_pair::carrier_pair_decided`]).
///
/// # Errors
///
/// The first boundary edge with no cover (its carrier's reading refused,
/// or an end is not a finite point), which bounds nothing.
pub(crate) fn boundary_pieces<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    seen: &mut BTreeSet<crate::entity::VertexKey>,
    mut visit: impl FnMut(EntityId, RegionPiece<T>),
) -> Result<(), crate::entity::EdgeKey> {
    let face = body.proven_face(f);
    for member in face.boundary() {
        let v = member.vertex();
        if seen.insert(v) {
            let point = crate::readback::vertex_point(body, v).unwrap_or_else(|miss| {
                unreachable!("{f:?}'s loop holds {v:?}, which reads {miss:?}")
            });
            visit(EntityId::Vertex(v), RegionPiece::point(point));
        }
    }
    for edge in body.run_edges(&face.half_edges()) {
        if let Some(curve) = body.proven_edge(edge).certified()
            && curve.carrier().as_line().is_some()
        {
            let (t0, t1) = curve.params();
            for p in [t0, t1].map(|t| curve.carrier().eval(t)) {
                visit(EntityId::Edge(edge), RegionPiece::point(p));
            }
            continue;
        }
        // cover-reader: refuses — a planar face's curved boundary edge is a piece of the face's region as its cover (geom_brep::plane_gap::RegionPiece), over which the class reading and the face-pair door read one plane gap (geom_brep::plane_gap::PlaneGap): a looser cover reads the edge farther off, so the class refuses sooner and the door's gap leaves Zero sooner, which refuses the pair (the gap decides only Zero or an undecided straddle), never holds either the edge leaves
        match crate::cover::edge_cover(body, edge) {
            Ok(cover) => visit(EntityId::Edge(edge), RegionPiece::cover(cover)),
            Err(crate::cover::EdgeUncovered::Scaffold) => {}
            Err(_) => return Err(edge),
        }
    }
    Ok(())
}

/// **How far the face `f`'s own description `own` stands from `kept`
/// anywhere over its region**: the displacement's closed-form upper
/// bound between the two descriptions over the ball holding the face
/// ([`geom_brep::carrier_eq::displacement_over`]), the ball a
/// face-pair verdict reads ([`crate::face_balls::face_ball`]). A bigger
/// ball raises the bound, so it refuses more classes and never holds one
/// wrongly.
///
/// # Errors
///
/// [`ClassUnread::RegionUnread`] where the face's ball does not read;
/// [`ClassUnread::NoBound`] where either has no description in the
/// ladder's inventory or no closed form bounds the pair.
fn region_bound<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    own: &geom::Surface<T>,
    kept: &geom::Surface<T>,
    band: Band,
) -> Result<T, ClassUnread> {
    let record = body.proven_face(f).record();
    let ball = crate::face_balls::face_ball(body, f, band).ok_or(ClassUnread::RegionUnread)?;
    let no_bound = ClassUnread::NoBound(own.kind());
    let a = crate::face_normal::carrier_desc_on(record, own).ok_or(no_bound)?;
    let b = crate::face_normal::carrier_desc_on(record, kept).ok_or(no_bound)?;
    geom_brep::carrier_eq::displacement_over(&a, &b, ball).ok_or(no_bound)
}

/// **The class reading: the one mint of a [`OneRecord`]** (module docs).
/// `class` lists the records a proposed class wears in the act's order:
/// a Boolean's operand A's records before B's, then the merge runs'
/// records; a merge's run in arena order (its arena-first member's
/// record first); a half revolve's caps as it names them. A record `r`
/// holds where every cell of the faces the act moves when `r` is kept
/// (each other record's [`Wearer::moves`], as they wear it) reads Zero
/// against `r` at `band` ([`worst_cell`]). The kept record is the first
/// listed that holds (DESIGN `[operations.operators]`), each other
/// record retired with its moved faces; a face that wears a retired
/// record and is not moved keeps it. A kept spline is then read against
/// every cell the act moves ([`spline_cells_hold`]), whose refusal is the
/// class's: no later record is tried on it
/// (`work/sectarms/a-class-refused-by-a-certificate-does-not-try-its-next-record.md`).
///
/// Returns none where the class wears one record: nothing moves.
///
/// # Errors
///
/// [`ClassUnheld`] where no record holds, naming the worst cell against
/// the first listed.
///
/// # Panics
///
/// As [`worst_cell`]; where a record does not resolve to a described
/// surface: a face of the class wears it.
pub(crate) fn mint<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    class: &[Wearer],
    band: Band,
) -> Result<Option<OneRecord>, ClassUnheld> {
    let [first, ..] = class else {
        return Ok(None);
    };
    if class.iter().all(|w| w.record == first.record) {
        return Ok(None);
    }
    let kept = &class[first_that_holds(0, 1..class.len(), |i| {
        read_as_kept(body, class, i, band).map_or(Ok(i), Err)
    })?];
    for w in class.iter().filter(|w| w.record != kept.record) {
        spline_cells_hold(
            body,
            &wearing(body, w),
            (Some(kept.record), described(body, kept)),
            agree(w, kept),
            band,
        )
        .map_err(|(cell, reading, _)| ClassUnheld {
            kept: kept.face,
            cell,
            reading,
        })?;
    }
    let retired = class
        .iter()
        .filter(|w| w.record != kept.record)
        .map(|w| Retired::new(w.record, agree(w, kept), wearing(body, w)))
        .collect();
    Ok(Some(OneRecord::retiring(kept.record, retired)))
}

/// The faces of `w`'s [`Wearer::moves`] that still wear its record.
fn wearing<T: Real>(body: &Body<T>, w: &Wearer) -> BTreeSet<FaceKey> {
    w.moves
        .iter()
        .copied()
        .filter(|&f| body.get_face(f).is_some_and(|g| g.surface == w.record))
        .collect()
}

/// Whether the charts of the two records face one way.
fn agree(w: &Wearer, kept: &Wearer) -> bool {
    w.facing == kept.facing
}

/// `w`'s record's surface.
///
/// # Panics
///
/// Where it does not resolve to a described surface: a face of the class
/// wears it.
fn described<'b, T: Real>(body: &'b Body<T>, w: &Wearer) -> &'b geom::Surface<T> {
    body.get_surface(w.record).unwrap_or_else(|miss| {
        unreachable!(
            "the class reading: face {:?} wears record {:?}, which reads {miss:?}",
            w.face, w.record
        )
    })
}

/// **The class read against its `i`th record**: the worst cell of the
/// faces the act moves were that record kept (every other record's
/// [`Wearer::moves`] still wearing it), where one does not read Zero
/// against its description at `band` ([`worst_cell`]); none where the
/// record holds them all. [`mint`]'s reading of each candidate.
///
/// # Panics
///
/// As [`worst_cell`]; where the record does not resolve to a described
/// surface: a face of the class wears it.
pub(crate) fn read_as_kept<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    class: &[Wearer],
    i: usize,
    band: Band,
) -> Option<ClassUnheld> {
    let kept = &class[i];
    let surface = described(body, kept);
    class
        .iter()
        .filter(|w| w.record != kept.record)
        .filter_map(|w| worst_cell(body, &wearing(body, w), surface, agree(w, kept), band))
        .chain(unstated(
            body,
            (class.iter())
                .filter(|w| w.record != kept.record)
                .flat_map(|w| wearing(body, w)),
            (Some(kept.record), surface),
        ))
        .reduce(|a, b| if worse(&b, &a) { b } else { a })
        .map(|(cell, reading, _)| ClassUnheld {
            kept: kept.face,
            cell,
            reading,
        })
}

/// **Which record of a class is kept** (`[topo.one-record.kept]`), the class
/// given as its `first` listed record and the `rest`: the first listed that
/// `read` holds the class on, with what the reading proved of it. Read in
/// list order and no further. The one statement of the order, for every act
/// that leaves several records on one: an import takes it over the file's
/// records, before there is a body. What it is for a record to hold the
/// class is each act's own `read`.
///
/// # Errors
///
/// None holding, the refusal of the first listed. A later record's is
/// dropped.
pub fn first_that_holds<C, H, R>(
    first: C,
    rest: impl IntoIterator<Item = C>,
    mut read: impl FnMut(C) -> Result<H, R>,
) -> Result<H, R> {
    read(first).or_else(|refusal| rest.into_iter().find_map(|c| read(c).ok()).ok_or(refusal))
}

/// **A class read whole across several bodies**: the n-ary fold's
/// members, read before any fold step (DESIGN `[operations.operators]`).
/// Each record is a [`Wearer`] of one body, by its index; the moved
/// faces and the face named are that body's.
pub(crate) type Seated = (usize, Wearer);

/// **The kept description of a class read across bodies, and the act
/// that leaves each body's faces of the class on it**
/// ([`mint_across`]).
#[derive(Clone, Debug)]
pub(crate) struct Across<T: Real> {
    /// The body that wears the kept record, and the record.
    kept: (usize, SurfaceKey),
    /// Its slot: the record its other bodies take, carried with any
    /// certificate it holds.
    slot: crate::SurfaceSlot<T>,
    /// How the kept record's chart faces ([`Wearer::facing`]).
    facing: bool,
    /// Every other record of the class, by body.
    retired: Vec<Seated>,
}

/// **A class read across bodies that no record holds**: the body whose
/// face the refusal names and the body of its worst cell, as
/// [`ClassUnheld`] reads in one.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ClassUnheldAcross {
    /// The body whose face wears the record read against.
    pub(crate) kept: usize,
    /// The body whose cell is the worst.
    pub(crate) member: usize,
    /// The reading, in those bodies' keys.
    pub(crate) refusal: ClassUnheld,
}

/// **The class reading across bodies** ([`mint`]'s, over `class`'s
/// records each in its own body of `bodies`): a record holds where every
/// cell of every other record's moved faces, in their own body, reads
/// Zero against its description at `band` ([`worst_cell`]); the kept
/// record is chosen as [`mint`] chooses. Its description is carried to
/// every other body that wears a record of the class
/// ([`Across::act_on`]). None where the class wears one record of one
/// body.
///
/// # Errors
///
/// [`ClassUnheldAcross`] where no record holds, as [`mint`]'s.
///
/// # Panics
///
/// As [`worst_cell`]; where a record does not resolve in its body.
pub(crate) fn mint_across<T: geom_brep::ScalarLanes>(
    bodies: &[&Body<T>],
    class: &[Seated],
    band: Band,
) -> Result<Option<Across<T>>, ClassUnheldAcross> {
    let [(b0, w0), ..] = class else {
        return Ok(None);
    };
    if class.iter().all(|(b, w)| b == b0 && w.record == w0.record) {
        return Ok(None);
    }
    let unheld = |i: usize| -> Option<ClassUnheldAcross> {
        let (kb, kept) = &class[i];
        let surface = described(bodies[*kb], kept);
        class
            .iter()
            .filter(|(b, w)| (b, w.record) != (kb, kept.record))
            .filter_map(|(b, w)| {
                let body = bodies[*b];
                worst_cell(body, &wearing(body, w), surface, agree(w, kept), band)
                    .map(|read| (*b, read))
            })
            .chain(bodies.iter().enumerate().filter_map(|(b, body)| {
                let moved = (class.iter())
                    .filter(|(c, w)| *c == b && (c, w.record) != (kb, kept.record))
                    .flat_map(|(_, w)| wearing(body, w));
                let key = (b == *kb).then_some(kept.record);
                unstated(body, moved, (key, surface)).map(|read| (b, read))
            }))
            .reduce(|a, b| if worse(&b.1, &a.1) { b } else { a })
            .map(|(member, (cell, reading, _))| ClassUnheldAcross {
                kept: *kb,
                member,
                refusal: ClassUnheld {
                    kept: kept.face,
                    cell,
                    reading,
                },
            })
    };
    let k = first_that_holds(0, 1..class.len(), |i| unheld(i).map_or(Ok(i), Err))?;
    let (kb, kept) = &class[k];
    for (b, w) in (class.iter()).filter(|(b, w)| (b, w.record) != (kb, kept.record)) {
        let (body, surface) = (bodies[*b], described(bodies[*kb], kept));
        spline_cells_hold(
            body,
            &wearing(body, w),
            (None, surface),
            agree(w, kept),
            band,
        )
        .map_err(|(cell, reading, _)| ClassUnheldAcross {
            kept: *kb,
            member: *b,
            refusal: ClassUnheld {
                kept: kept.face,
                cell,
                reading,
            },
        })?;
    }
    Ok(Some(Across {
        kept: (*kb, kept.record),
        slot: bodies[*kb]
            .surface_slot(kept.record)
            .cloned()
            .unwrap_or_else(|| unreachable!("the kept record {:?} resolves", kept.record)),
        facing: kept.facing,
        retired: class
            .iter()
            .filter(|(b, w)| (b, w.record) != (kb, kept.record))
            .cloned()
            .collect(),
    }))
}

impl<T: Real> Across<T> {
    /// The body that wears the kept record.
    pub(crate) fn kept_member(&self) -> usize {
        self.kept.0
    }

    /// Whether the act moves any face of body `member`.
    pub(crate) fn moves_in(&self, member: usize) -> bool {
        self.retired.iter().any(|(b, _)| *b == member)
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Across<T> {
    /// **Leaves `body`, body `member` of the class's bodies, on the kept
    /// description** ([`Body::one_record`]): each of its records the class
    /// retires, with the faces it moves, onto the kept record where
    /// `body` wears it, else onto a record of the kept description added
    /// to `body`. Nothing where the class retires none of its records.
    ///
    /// # Errors
    ///
    /// The re-chart's ([`Body::one_record`]).
    pub(crate) fn act_on(
        &self,
        member: usize,
        body: &mut Body<T>,
        tol: Tol,
    ) -> Result<(), EulerOpError> {
        let retired: Vec<Retired> = self
            .retired
            .iter()
            .filter(|(b, _)| *b == member)
            .map(|(_, w)| Retired::new(w.record, w.facing == self.facing, wearing(body, w)))
            .collect();
        if retired.is_empty() {
            return Ok(());
        }
        let kept = if self.kept.0 == member {
            self.kept.1
        } else {
            body.add_slot(self.slot.clone())
        };
        let token = OneRecord::retiring(kept, retired);
        body.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
    }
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
    /// certified on the kept chart at the ordinary write gate. A face
    /// the token does not move keeps its record. Reads no value.
    ///
    /// # Errors
    ///
    /// The re-chart door's
    /// ([`Body::set_face_surfaces_describing`](crate::construction::Construct::set_face_surfaces_describing)).
    /// The token's reading held every cell it moves within ε of the kept
    /// record, read with the gate's own instruments ([`mint`]), so where a
    /// boundary does not certify on the kept chart by one of those
    /// readings, the two disagree: a kernel defect, which the caller types
    /// as one. A refusal of a reading that the class does not take is the
    /// kernel's limit ([`EulerOpError::past_the_class_reading`]). Those
    /// are, of the edge certificate on the kept chart:
    ///
    /// - a collapsed edge's chart arm (`geom_brep::EnvelopeRead::MapResidual`,
    ///   `|C(t) − S(P(t))|` on the chart the act derives), whose image's
    ///   rounding the class's residual does not hold. It is a limit in
    ///   band, and a defect past it, which no rounding reaches;
    /// - a chart image the gate has no lane to derive
    ///   (`geom_brep::CertifyError::NoGeneralLane`: none written for the
    ///   pair, or none that images this pose, as a circle through a
    ///   sphere's pole), or whose derivation reads in band
    ///   (`geom_brep::CertCheck::GeneralLane`): the class's residual asks
    ///   for no image;
    /// - an edge left between two faces of one spline record: no image is
    ///   derived on a spline chart, so it is certified by the image it had
    ///   on the record it leaves, where that lies on the kept one, or
    ///   refuses. A merge does not ask this of it here
    ///   ([`Body::one_record_before_surgery`]);
    /// - a carried edge's new pair, read again whole: its transversality
    ///   at the interior samples, a tangent edge's touch and orientation,
    ///   the uniqueness tube, and a spline carrier's composite;
    /// - its reading against the edge's other face. The edge passed it
    ///   before the act, so a miss there is still typed a defect.
    ///
    /// The refusals that carry this one point here for the list.
    pub(crate) fn one_record(
        &mut self,
        site: crate::policy_lane::KernelSite,
        token: &OneRecord,
        tol: Tol,
    ) -> Result<(), EulerOpError> {
        self.recharted_onto(site, token, tol)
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
        T: crate::props::AtRestPolicy,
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
        let (verdict, description) = crate::edge_wedge::edge_wedge_read(
            &crate::wedge_reach::FacePoints::of(self),
            edge,
            band,
        )
        .ok_or_else(stale)?;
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

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **The two faces a smooth join was decided across, left on one
    /// record**: the act ([`Body::one_record`]) on the token the class
    /// reading mints over the two faces ([`mint`]), and the row it
    /// records. `verdict` proposes the pair. The kept record is, of the
    /// two, `first`'s where it holds every cell the act moves (the face
    /// the sweep wrote first), else the other's; the moved face's closure under same-record
    /// adjacency moves with it ([`moved_closure`]). A smooth join that is
    /// no slit faces one way across the edge, so the two faces' material
    /// sides agree.
    ///
    /// Returns the row, its cells the two faces, `first`'s first; `None`,
    /// and nothing written, where they already wear one record.
    ///
    /// # Errors
    ///
    /// [`BadArgument::Stale`](crate::euler::BadArgument::Stale) where the
    /// verdict's edge no longer joins its two faces or `first` is not one
    /// of them; [`EulerOpError::ClassUnheld`] where neither record holds
    /// the other face's cells ([`mint`]); the re-chart's
    /// ([`Body::one_record`]).
    // pcurve-posture: Transfers — `set_face_surfaces_describing`'s move of a smooth join's moved
    // faces onto the kept record (`one_record`), on its terms: the moved faces' rows are dropped
    // where the two charts differ, for the caller's re-mint
    // tier1: survives — a setter declaring the tier-1 postcondition: reads its verdict's edge and
    // two faces' keys and writes only through `one_record`, whose re-chart
    // (`set_face_surfaces_certifying`, `set_face_surfaces_describing`'s body) declares the tier-1
    // postcondition
    pub fn one_record_across(
        &mut self,
        verdict: SmoothAcross,
        first: FaceKey,
        tol: Tol,
    ) -> Result<Option<crate::OwnRow>, EulerOpError> {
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
            return Err(stale("verdict", f));
        }
        let second = match faces {
            [a, b] if a == first => b,
            [a, b] if b == first => a,
            _ => return Err(stale("first", first)),
        };
        let (k1, k2) = (
            self.proven_face(first).record().surface,
            self.proven_face(second).record().surface,
        );
        if k1 == k2 {
            return Ok(None);
        }
        let class: Vec<Wearer> = [first, second]
            .into_iter()
            .map(|f| {
                let record = self.proven_face(f).record();
                Wearer {
                    record: record.surface,
                    face: f,
                    facing: record.sense.same_sense(),
                    moves: moved_closure(self, &[f]),
                }
            })
            .collect();
        let band = Band::linear(tol).map_err(EulerOpError::Band)?;
        let Some(token) =
            mint(self, &class, band).map_err(|refusal| EulerOpError::ClassUnheld { refusal })?
        else {
            return Ok(None);
        };
        self.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)?;
        self.rest_plane_on(token.kept, margin);
        Ok(Some(crate::OwnRow::of_faces(
            [first, second],
            crate::Relation::SameOriented,
            crate::DecisionSite::SmoothJoin,
            margin,
        )))
    }

    /// **The plane at `kept` as the record both faces wear while `join`
    /// is zero** ([`Decide::resting_on`]): it is the moved face's own only
    /// then. The recorded row's site is one the coincidence lint does not
    /// read ([`crate::DecisionSite::SmoothJoin`]), so the record itself
    /// carries the Zero to whatever reads the plane.
    fn rest_plane_on(&mut self, kept: SurfaceKey, join: MarginDiag) {
        let Some(slot) = self.surfaces.get_mut(kept) else {
            return;
        };
        if let Ok(plane @ geom::Surface::Plane { .. }) = slot.described() {
            *slot = crate::euler::plain_resolved(geom_core::scalar_map::resting_on(plane, join));
        }
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **The token a merge's run alone mints**: the run's class with no
    /// glued class ([`Self::class_token`]).
    ///
    /// # Errors
    ///
    /// [`ClassUnheld`] where no record the run wears holds every cell
    /// the act moves ([`mint`]).
    ///
    /// # Panics
    ///
    /// As [`Self::class_token`].
    #[cfg(test)]
    pub(crate) fn run_token(
        &self,
        run: &[FaceKey],
        band: Band,
    ) -> Result<Option<OneRecord>, ClassUnheld> {
        self.class_token(run, &[], band)
    }

    /// **The token one class read whole mints** ([`mint`]): the records
    /// each of `glued` lists, in its order, each with the faces it moves
    /// that are still live and still wear it; then each record `run`
    /// wears that none of them lists, its first face in the run first. A
    /// record listed twice is one candidate, offered with every face it
    /// moves in either: the closure of its faces in the run under
    /// same-record adjacency ([`moved_closure`]) and the faces a glued
    /// class lowered onto it. A run faces one way across every edge it
    /// was proposed over, so each record only the run lists faces as its
    /// faces' senses say; a glued class states its own records' facing.
    /// None where the class wears one record.
    ///
    /// # Errors
    ///
    /// [`ClassUnheld`] where no record the class wears holds every cell
    /// the act moves ([`mint`]).
    ///
    /// # Panics
    ///
    /// Where a face of the run does not resolve: the merge hands it the
    /// faces of a run it read.
    pub(crate) fn class_token(
        &self,
        run: &[FaceKey],
        glued: &[&[Wearer]],
        band: Band,
    ) -> Result<Option<OneRecord>, ClassUnheld> {
        let wears =
            |f: FaceKey, record: SurfaceKey| self.get_face(f).is_some_and(|g| g.surface == record);
        let mut class: Vec<Wearer> = Vec::new();
        for w in glued.iter().flat_map(|c| c.iter()) {
            let moves: BTreeSet<FaceKey> = w
                .moves
                .iter()
                .copied()
                .filter(|&f| wears(f, w.record))
                .collect();
            if let Some(listed) = class.iter_mut().find(|c| c.record == w.record) {
                listed.moves.extend(moves);
                continue;
            }
            if self.get_surface(w.record).is_err() {
                continue;
            }
            let face = Some(w.face)
                .filter(|&f| wears(f, w.record))
                .or_else(|| moves.first().copied())
                .or_else(|| {
                    self.faces()
                        .find(|(_, g)| g.surface == w.record)
                        .map(|(f, _)| f)
                });
            let Some(face) = face else {
                continue;
            };
            class.push(Wearer {
                face,
                moves,
                ..w.clone()
            });
        }
        for &f in run {
            let record = self.proven_face(f).record();
            let on: Vec<FaceKey> = run
                .iter()
                .copied()
                .filter(|&g| self.proven_face(g).record().surface == record.surface)
                .collect();
            match class.iter_mut().find(|w| w.record == record.surface) {
                Some(listed) => listed.moves.extend(moved_closure(self, &on)),
                None => class.push(Wearer {
                    record: record.surface,
                    face: f,
                    facing: record.sense.same_sense(),
                    moves: moved_closure(self, &on),
                }),
            }
        }
        mint(self, &class, band)
    }
}

impl EulerOpError {
    /// **Whether the act's gate refused by a reading that the class reading
    /// does not take** ([`Body::one_record`] lists them), so the two do not
    /// disagree and the refusal is the kernel's limit: how the edge's two
    /// surfaces meet ([`geom_brep::CertifyError::of_the_pair`]), a chart
    /// image that rounding tips into the band, a chart image the gate has no
    /// lane to derive (whatever its [`geom_brep::LaneGap`]) or reads in
    /// band, and an edge that outlives a merge. Any other refusal of the act
    /// is a defect.
    pub(crate) fn past_the_class_reading(&self) -> bool {
        match self {
            Self::OutlivesMerge { .. } => true,
            Self::DescriptionUncertified { error, .. } => {
                error.of_the_pair()
                    || matches!(error, geom_brep::CertifyError::NoGeneralLane { .. })
                    || matches!(
                        error.decision(),
                        Some((
                            geom_brep::CertCheck::ChartResidual | geom_brep::CertCheck::GeneralLane,
                            geom_brep::recourse::RefusedArm::Undecided(_)
                        ))
                    )
            }
            _ => false,
        }
    }
}

#[cfg(test)]
#[path = "one_record_rows.rs"]
mod rows;
