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
//! key rule's ([`kept_of`]) among those that hold. Where none holds, or
//! a record worn outside the class does not, the act refuses typed as
//! the input's ([`ClassUnheld`]). [`Body::one_record`] is the one act
//! that consumes a token; no caller hands it a record. A face the
//! token does not move keeps its record, whatever record it wears.

use std::collections::BTreeSet;

use geom_core::{Band, Decide, Indeterminate, MarginDiag, Real, Sign, Tol};

use crate::SurfaceKey;
use crate::body::Body;
use crate::entity::{EntityId, FaceKey};
use crate::euler::EulerOpError;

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

/// **Whether two faces of one carrier have charts facing one way**,
/// given whether their material sides agree and each face's sense, which
/// turns its material side to its chart's normal: they face one way
/// where the materials agree and the senses do, or where neither does.
/// The one spelling every act's token takes. Reads no value.
pub(crate) fn charts_agree(materials_agree: bool, [a, b]: [bool; 2]) -> bool {
    materials_agree == (a == b)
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

/// **Which side's record a verdict keeps**, the one rule every act's
/// census runs: the side whose record alone is also worn by faces
/// outside those the verdicts leave on one record, else `first`, the
/// first-written side. `worn` is [`worn_outside`] per side, two for a
/// pair, one per record for a merge's run. A key census: it reads no
/// value, so it cannot choose by rounding between two descriptions in
/// band of each other.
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
    /// Whether it is also worn by a face outside the faces the act
    /// leaves on one record ([`worn_outside`]): the key rule's census.
    pub(crate) worn_outside: bool,
    /// Whether the act may keep it. The Boolean's glue offers only the
    /// record its census keeps: its verdict was read over that move.
    pub(crate) may_keep: bool,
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
/// one definitely off, or from a curved one unread,** without reading the
/// sentence. When the façade carries the reading, delete this paragraph
/// and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClassReading {
    /// The cell stands in the band of the record: neither on it nor
    /// definitely off.
    InBand(Indeterminate),
    /// The cell stands definitely off the record, though every link of
    /// the class read Zero.
    Definite(MarginDiag),
    /// The moved face's own description and the record it would land
    /// on have no bound on their distance over the face's region: two
    /// kinds, a kind with none (a spline, a fitted surface), or a face
    /// whose ball does not read. Nothing reads the class and it does not
    /// act.
    Unread(geom::SurfaceKind),
}

/// **A proposed class no record it wears holds**: faces whose links
/// each read one carrier, which the act would leave on one record, but
/// where no record they wear (or a record worn outside the class) holds
/// every cell the act moves within ε. The input's geometry, not a
/// kernel defect: which link to leave unglued would be a guess
/// (DESIGN `[verdicts.consumers]`, `[intrinsic.no-guess]`), so the act
/// refuses, naming the worst cell against the record the key rule would
/// keep ([`kept_of`]), or against a record worn outside the class that
/// does not hold.
#[derive(Clone, Debug, PartialEq)]
pub struct ClassUnheld {
    /// A face wearing the record the worst cell was read against.
    pub kept: FaceKey,
    /// The worst cell: a vertex of a moved face, or an edge of one at an
    /// interior certification sample.
    pub cell: EntityId,
    /// How it read.
    pub reading: ClassReading,
}

/// The lever a class refusal offers.
pub(crate) const CLASS_LEVER: &str = "tighten ε below the gap between the faces, or move the \
     geometry so one face's surface holds every face of the class";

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
            ClassReading::Definite(margin) => {
                format!("stands definitely off it (margin {margin:e})")
            }
            ClassReading::Unread(kind) => {
                format!(
                    "cannot be bounded against it: a {kind:?} description has no bound over a \
                     face's region"
                )
            }
        };
        write!(
            f,
            "faces whose every link reads one carrier would be left on one record, but no \
             record they wear holds every cell the act moves within ε: {cell} {against}, \
             read against the record of face {kept:?}: the input's geometry is to blame. {}",
            geom_core::lever_recourse(CLASS_LEVER, None)
        )
    }
}

impl ClassUnheld {
    /// Its standing to a ladder ([`geom_core::ladder::Refusal`]): the
    /// worst cell's margin in band; in band with no margin where it is
    /// definite, since a tighter tolerance parts a link; a limit where
    /// the record's kind is unread.
    pub(crate) fn refusal(&self) -> geom_core::ladder::Refusal {
        match self.reading {
            ClassReading::InBand(diag) => geom_core::ladder::Refusal::Margin(diag),
            ClassReading::Definite(_) => geom_core::ladder::Refusal::InBand,
            ClassReading::Unread(_) => geom_core::ladder::Refusal::Limit,
        }
    }
}

/// REVIEW R1: runtime-switched mutants (`R1_MUTANT=a,b`); none set is
/// the head's behaviour.
fn r1_mutant(name: &str) -> bool {
    std::env::var("R1_MUTANT").is_ok_and(|v| v.split(',').any(|m| m == name))
}

/// A cell's reading with the size it was read at (the reading's own
/// magnitude, unreported), for choosing which cell a refusal names.
type Read<T> = (EntityId, ClassReading, T);

/// Whether `a` is a worse reading than `b`: unread, then definite, then
/// in band; within a standing, the one whose size is larger, a
/// heuristic's choice of which cell to name (ledger row F49), the
/// earlier kept at a tie.
fn worse<T: Decide>(a: &Read<T>, b: &Read<T>) -> bool {
    let rank = |r: &ClassReading| match *r {
        ClassReading::Unread(_) => 3,
        ClassReading::Definite(_) => 2,
        ClassReading::InBand(_) => 1,
    };
    let (ra, rb) = (rank(&a.1), rank(&b.1));
    ra > rb
        || (ra == rb
            && ra < 3
            && geom_core::k_stats::choose(
                "class_worst_cell",
                geom_core::Margin::of(a.2 - b.2),
                "F49",
            ) == geom_core::k_stats::Pick::Positive)
}

/// **The worst cell of `faces`, all wearing one record, against the
/// `kept` record**, at `band`; none where every reading is Zero. Two
/// readings bound each face over the region it covers:
///
/// - **where it is**: each cell against `kept` (each vertex of its loops,
///   scaffold-chord ends and lone ring vertices included, and each
///   certified edge at its interior certification samples), by the
///   point-to-surface residual ([`geom_brep::implicit_residual`]; a
///   plane's offset);
/// - **what it was**: the face's own description against `kept` over
///   the face's region. Two planes read it at those same points (the
///   own plane's offset there less `kept`'s, its chart turned where
///   `agree` is false): both are affine over the face, so the corners
///   of a face whose edges are straight bound it on the whole region.
///   Two descriptions of one curved kind (sphere, cylinder, cone,
///   torus) read the displacement's closed-form upper bound between
///   them over the ball holding the face
///   ([`geom_brep::carrier_eq::displacement_over`]; ledger row F50),
///   named by the face.
///
/// A pair of two kinds, or a kind with no such bound (a spline or a
/// fitted surface), or a face whose ball does not read, reads nothing
/// and the class does not act ([`ClassReading::Unread`]).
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
    let mut worst: Option<Read<T>> = None;
    let mut read = |name: &'static str, cell: EntityId, margin: T| {
        let reading =
            match geom_core::k_stats::decide_reported(name, geom_core::Margin::of(margin), band) {
                Ok(decided) if decided.sign == Sign::Zero => return,
                Ok(decided) => ClassReading::Definite(decided.margin),
                Err(diag) => ClassReading::InBand(diag),
            };
        let read = (cell, reading, margin.abs());
        if worst.as_ref().is_none_or(|w| worse(&read, w)) {
            worst = Some(read);
        }
    };
    let mut seen = BTreeSet::new();
    for &f in faces {
        let face = body.proven_face(f);
        let record = face.record().surface;
        let own = body.get_surface(record).unwrap_or_else(|miss| {
            unreachable!("the class reading: {f:?} wears {record:?}, which reads {miss:?}")
        });
        let unread = |kind| Some((EntityId::Face(f), ClassReading::Unread(kind), T::zero()));
        // What the face was; then how each cell reads against `kept`:
        // two planes at each point, else by the residual.
        let planes = match (kept_plane, plane(own)) {
            (Some(k), Some(o)) => Some((k, o)),
            (None, None) if own.kind() == kept.kind() => {
                let Some(bound) = region_bound(body, f, own, kept, band) else {
                    return unread(own.kind());
                };
                read("class_description_over_region", EntityId::Face(f), bound);
                None
            }
            (Some(_), _) => return unread(own.kind()),
            (None, _) => return unread(kept.kind()),
        };
        let mut at = |cell: EntityId, p: geom_core::Point3<T>| match planes {
            Some(((ko, kn), (oo, on))) => {
                let k = geom::plane_offset(ko, kn, p);
                let o = geom::plane_offset(oo, on, p);
                if !r1_mutant("nocell") {
                    read("class_cell_on_record", cell, k);
                }
                if !r1_mutant("nodesc") {
                    read(
                        "class_description_on_record",
                        cell,
                        if agree || r1_mutant("agree") {
                            o - k
                        } else {
                            -o - k
                        },
                    );
                }
            }
            None => {
                if !r1_mutant("nocell") {
                    read(
                        "class_cell_on_record",
                        cell,
                        geom_brep::implicit_residual(kept, p),
                    )
                }
            }
        };
        for member in face.boundary() {
            let v = member.vertex();
            if seen.insert(v) && !r1_mutant("novert") {
                let point = crate::readback::vertex_point(body, v).unwrap_or_else(|miss| {
                    unreachable!(
                        "the class reading: {f:?}'s loop holds {v:?}, which reads {miss:?}"
                    )
                });
                at(EntityId::Vertex(v), point);
            }
        }
        for edge in body.run_edges(&face.half_edges()) {
            let Some(curve) = body.proven_edge(edge).certified() else {
                if std::env::var("R1_TRACE").is_ok() {
                    eprintln!(
                        "[r1 trace] moved face {f:?} ({:?} onto {:?}): edge {edge:?} is not \
                         certified, so no interior point of it is read",
                        own.kind(),
                        kept.kind()
                    );
                }
                continue;
            };
            if std::env::var("R1_TRACE").is_ok()
                && planes.is_some()
                && !matches!(curve.carrier(), geom::Curve3::Line(_))
            {
                eprintln!(
                    "[r1 trace] moved PLANE face {f:?}: edge {edge:?} is curved, read at its \
                     {} interior samples only",
                    geom_brep::CERT_SAMPLES - 2
                );
            }
            if r1_mutant("nosamp") {
                continue;
            }
            for i in 1..(geom_brep::CERT_SAMPLES - 1) {
                at(
                    EntityId::Edge(edge),
                    curve.carrier().eval(curve.sample_param(i)),
                );
            }
        }
    }
    worst
}

/// **How far the face `f`'s own description `own` stands from `kept`
/// anywhere over its region**: the displacement's closed-form upper
/// bound between the two descriptions over the ball holding the face
/// ([`geom_brep::carrier_eq::displacement_over`]), the ball its
/// cover's ([`crate::cover::face_cover`]), as a face-pair verdict reads
/// it. `None` where either has no description in the ladder's inventory,
/// the two are of two kinds, or the face's ball does not read.
fn region_bound<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    f: FaceKey,
    own: &geom::Surface<T>,
    kept: &geom::Surface<T>,
    band: Band,
) -> Option<T> {
    let record = body.proven_face(f).record();
    let a = crate::face_normal::carrier_desc_on(record, own)?;
    let b = crate::face_normal::carrier_desc_on(record, kept)?;
    let cover = crate::cover::face_cover(body, f, band).ok()?;
    let ball = geom_brep::ExtentBall::of_cover(&cover).readable()?;
    if r1_mutant("boundnone") {
        return None;
    }
    let bound = geom_brep::carrier_eq::displacement_over(&a, &b, ball);
    if r1_mutant("bound0") {
        return bound.map(|_| T::zero());
    }
    bound
}

/// **The class reading: the one mint of a [`OneRecord`]** (module docs).
/// `class` lists the records a proposed class wears, the first-written
/// first. A record `r` holds where every cell of the faces the act moves
/// when `r` is kept (each other record's [`Wearer::moves`], as they wear
/// it) reads Zero against `r` at `band` ([`worst_cell`]). The kept record
/// is the key rule's ([`kept_of`]) among those that hold and the act may
/// keep, each other record retired with its moved faces.
///
/// Returns none where the class wears one record: nothing moves.
///
/// # Errors
///
/// [`ClassUnheld`] where a record worn outside the class does not hold,
/// naming its worst cell; else where no record the act may keep holds,
/// naming the worst cell against the record the key rule would keep.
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
    let unheld = |i: usize| -> Option<ClassUnheld> {
        let kept = &class[i];
        let surface = body.get_surface(kept.record).unwrap_or_else(|miss| {
            unreachable!(
                "the class reading: face {:?} wears record {:?}, which reads {miss:?}",
                kept.face, kept.record
            )
        });
        class
            .iter()
            .filter(|w| w.record != kept.record)
            .filter_map(|w| {
                let moved: BTreeSet<FaceKey> = w
                    .moves
                    .iter()
                    .copied()
                    .filter(|&f| body.get_face(f).is_some_and(|g| g.surface == w.record))
                    .collect();
                worst_cell(body, &moved, surface, w.facing == kept.facing, band)
            })
            .reduce(|a, b| if worse(&b, &a) { b } else { a })
            .map(|(cell, reading, _)| ClassUnheld {
                kept: kept.face,
                cell,
                reading,
            })
    };
    let read: Vec<Option<ClassUnheld>> = (0..class.len()).map(unheld).collect();
    if let Some(refusal) = class
        .iter()
        .zip(&read)
        .find_map(|(w, r)| r.as_ref().filter(|_| w.worn_outside))
        .filter(|_| !r1_mutant("noworn") && !r1_mutant("keepfirst"))
    {
        return Err(refusal.clone());
    }
    let holding: Vec<usize> = (0..class.len())
        .filter(|&i| class[i].may_keep && (read[i].is_none() || r1_mutant("keepfirst")))
        .collect();
    let Some(&first_holding) = holding.first() else {
        let worn: Vec<(usize, bool)> = (0..class.len())
            .filter(|&i| class[i].may_keep)
            .map(|i| (i, class[i].worn_outside))
            .collect();
        let named = kept_of(&worn, worn.first().map_or(0, |&(i, _)| i));
        let refusal = read[named].clone().unwrap_or_else(|| {
            unreachable!("the class reading: record {named} holds, though none held")
        });
        return Err(refusal);
    };
    let worn: Vec<(usize, bool)> = holding
        .iter()
        .map(|&i| (i, class[i].worn_outside))
        .collect();
    let kept = &class[kept_of(&worn, first_holding)];
    let retired = class
        .iter()
        .filter(|w| w.record != kept.record)
        .map(|w| {
            let wearing: BTreeSet<FaceKey> = w
                .moves
                .iter()
                .copied()
                .filter(|&f| body.get_face(f).is_some_and(|g| g.surface == w.record))
                .collect();
            Retired::new(w.record, w.facing == kept.facing, wearing)
        })
        .collect();
    Ok(Some(OneRecord::retiring(kept.record, retired)))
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
    /// record ([`mint`]), so a boundary that does not certify on the kept
    /// chart is a kernel defect, which the caller types as one.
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

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **The two faces a smooth join was decided across, left on one
    /// record**: the act ([`Body::one_record`]) on the token the class
    /// reading mints over the two faces ([`mint`]), and the row it
    /// records. `verdict` proposes the pair. The kept record is, of the
    /// two that hold every cell the act moves, the one alone also worn by
    /// faces outside the two ([`kept_of`]), else `first`'s, the face the
    /// sweep wrote first; the moved face's closure under same-record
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
        let decided: BTreeSet<FaceKey> = [first, second].into();
        let class: Vec<Wearer> = [first, second]
            .into_iter()
            .map(|f| {
                let record = self.proven_face(f).record();
                Wearer {
                    record: record.surface,
                    face: f,
                    facing: record.sense,
                    worn_outside: worn_outside(self, f, &decided),
                    may_keep: true,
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
        Ok(Some(crate::OwnRow::of_faces(
            [first, second],
            crate::Relation::SameOriented,
            crate::DecisionSite::SmoothJoin,
            margin,
        )))
    }
}

impl<T: Decide + crate::props::AtRestPolicy> Body<T> {
    /// **A merge's run of faces whose links read one carrier, left on one
    /// record**: the act ([`Body::one_record`]) on the token the run's
    /// class reading mints ([`Self::run_token`]), moving every record the
    /// run wears besides the kept one in one move. A curved run whose
    /// surgery the merge's inventory stops stays on that record unmerged.
    ///
    /// # Errors
    ///
    /// [`MergeCoplanarError::ClassUnheld`](crate::MergeCoplanarError::ClassUnheld)
    /// where the reading refuses; the re-chart's
    /// ([`Body::one_record`]) as
    /// [`MergeCoplanarError::OneRecordUncertified`](crate::MergeCoplanarError::OneRecordUncertified).
    pub(crate) fn one_record_of_run(
        &mut self,
        run: &[FaceKey],
        band: Band,
        tol: Tol,
    ) -> Result<(), crate::MergeCoplanarError> {
        if let Some(token) = self
            .run_token(run, band)
            .map_err(|refusal| crate::MergeCoplanarError::ClassUnheld { refusal })?
        {
            self.one_record(crate::policy_lane::KernelSite::OneRecord, &token, tol)
                .map_err(|error| crate::MergeCoplanarError::OneRecordUncertified { error })?;
        }
        Ok(())
    }

    /// **The token [`Self::one_record_of_run`] acts on**, minted by the
    /// run's class reading ([`mint`]): each record the run wears, its
    /// first face in the run first, offered with the closure of its faces
    /// in the run under same-record adjacency and the key rule's census
    /// of faces outside the run. A run faces one way across every edge it
    /// was proposed over, so each record's chart faces as its faces'
    /// senses say. None where the run wears one record.
    ///
    /// # Errors
    ///
    /// [`ClassUnheld`] where no record the run wears holds every cell
    /// the act moves ([`mint`]).
    ///
    /// # Panics
    ///
    /// Where a face of the run does not resolve: the merge hands it the
    /// faces of a run it read.
    pub(crate) fn run_token(
        &self,
        run: &[FaceKey],
        band: Band,
    ) -> Result<Option<OneRecord>, ClassUnheld> {
        let decided: BTreeSet<FaceKey> = run.iter().copied().collect();
        let mut class: Vec<Wearer> = Vec::new();
        for &f in run {
            let record = self.proven_face(f).record();
            if class.iter().any(|w| w.record == record.surface) {
                continue;
            }
            let on: Vec<FaceKey> = run
                .iter()
                .copied()
                .filter(|&g| self.proven_face(g).record().surface == record.surface)
                .collect();
            class.push(Wearer {
                record: record.surface,
                face: f,
                facing: record.sense,
                worn_outside: worn_outside(self, f, &decided),
                may_keep: true,
                moves: moved_closure(self, &on),
            });
        }
        mint(self, &class, band)
    }
}

#[cfg(test)]
#[path = "one_record_rows.rs"]
mod rows;
