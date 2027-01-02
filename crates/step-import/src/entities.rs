//! AP214 entity resolution (Leg B): the typed walk from parsed
//! records to kernel-typed geometry and a shell/face/loop/edge
//! description ready for assembly.
//!
//! The mapping reads each record as the kernel description it is
//! evidence of, at the file's band ([`crate::interpret`]): every
//! `axis2_placement_3d` becomes a kernel frame, its two directions kept
//! as the file states them where `build_axes` brings them no nearer
//! square and built by it otherwise;
//! every elementary surface and conic becomes its kernel twin, a length
//! a construction takes only positive read as one; control points,
//! knots and weights are exact. A cone placed at its base circle is
//! moved to its apex. Units and uncertainty are *read* (parsed, not
//! assumed), refusing typed on anything the subset does not cover.

use std::collections::BTreeMap;

mod said;

use geom::{Curve3, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Affine3, Point3, Vec3, stored_point};

use crate::chart;
use crate::error::StepImportError;
use crate::geometry;
use crate::interpret;
use crate::interpret::{Frame, Reading};
use crate::normalize;
use crate::origin::{Made, MadeEdge, SingularPoint};
use crate::parse::{Instance, Record, StepFile, Value};
use crate::recognize;
use crate::recognize_curve;
use crate::signed_zero;
use crate::units::{self, Scale, UnitKind};
use crate::{
    CurvePromotion, FaceCensus, NormalizationKind, PassedOver, PromotedCurveKind,
    StructureNormalization,
};
use geom_core::work::{Allowed, Cap, Counted, Counter};

/// A resolved model: the shape content plus the ε_in each part of it was
/// read at (D7).
#[derive(Debug)]
pub(crate) struct Model {
    /// The ε_in each solid was read at, in kernel metres, by the solid's
    /// index in `shape`: the caller's override, else what the part's own
    /// representation context declares. One entry for a wireframe.
    pub(crate) eps_in: Vec<f64>,
    /// What the data section carries.
    pub(crate) shape: Shape,
    /// The structure normalizations minted during resolution, as data.
    pub(crate) normalizations: Vec<StructureNormalization>,
    /// The D7 stage-1 curve promotions (#327) applied during
    /// resolution, by ascending curve entity id and deduplicated — a
    /// carrier shared by several edges is read once per edge and is
    /// ONE promotion.
    pub(crate) curve_promotions: Vec<CurvePromotion>,
    /// What the file states beside its shape that was not read
    /// ([`PassedOver`]).
    pub(crate) passed_over: Vec<PassedOver>,
    /// **What the file asks to be MATERIALIZED**, in resolution order:
    /// one entry per placed instance of a solid or of a wireframe's curve
    /// (M8 instancing), or — for a file whose assembly places nothing —
    /// one unplaced entry each. Every entry's `item` indexes the
    /// `shape`'s vector.
    pub(crate) instances: Vec<Instanced>,
}

/// One materialization of one `MANIFOLD_SOLID_BREP`, or of one curve of a
/// `GEOMETRIC_CURVE_SET`: which, and the rigid frame the assembly places
/// that copy in.
///
/// A component representation named by three
/// `NEXT_ASSEMBLY_USAGE_OCCURRENCE`s yields three of these over the
/// same `item` index with three different maps — the copies are made
/// at materialization (each its own body, each mapped through
/// [`topo::transform_rigid`] and grafted in), never by sharing
/// topology.
#[derive(Clone, Debug)]
pub(crate) struct Instanced {
    /// Index into the vector of the model's [`Shape`].
    pub(crate) item: usize,
    /// The shape representation that NAMES this instance's item —
    /// the component representation for an assembly, and the
    /// representation the item resolved under otherwise. The key of
    /// the A7 association (component → instances → solids).
    pub(crate) component: u64,
    /// What the ASSEMBLY says about this copy, or `None` for a file
    /// whose assembly places nothing. Every entity id inside names a
    /// real record — an unplaced instance carries no ids at all rather
    /// than a sentinel, so a refusal can never point at `#0`.
    pub(crate) placed: Option<Placed>,
}

/// The assembly's statement about one instance (see
/// [`Instanced::placed`]).
#[derive(Clone, Debug)]
pub(crate) struct Placed {
    /// The rigid motion, composed along the placement chain — `None` is
    /// the identity (the component is where its own representation
    /// says it is).
    pub(crate) map: Option<geom_core::RigidMotion<f64>>,
    /// The `ITEM_DEFINED_TRANSFORMATION` of this instance's OWN
    /// (innermost) placement — the record a refusal names.
    pub(crate) transform: u64,
    /// The `REPRESENTATION_RELATIONSHIP` complex that states this
    /// occurrence.
    pub(crate) relationship: u64,
    /// The `NEXT_ASSEMBLY_USAGE_OCCURRENCE` the relationship is linked
    /// to through `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` /
    /// `PRODUCT_DEFINITION_SHAPE`, where the file states one.
    pub(crate) occurrence: Option<u64>,
    /// The placements of the assemblies that hold this one, the nearest
    /// first ([`crate::PlacedInstance::within`]).
    pub(crate) within: Vec<crate::HeldBy>,
}

/// The shape content of the data section.
#[derive(Debug)]
pub(crate) enum Shape {
    /// Solid records, in entity-id order (the writer's emission order).
    Solids(Vec<SolidRecord>),
    /// A `GEOMETRIC_CURVE_SET` wireframe (curve-only file): the
    /// reconstructed carriers, in set order.
    Wireframe(Vec<crate::WireframeCurve>),
}

/// The keywords a solid record is spelled with: a
/// `MANIFOLD_SOLID_BREP`, or its subtype `BREP_WITH_VOIDS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SolidKeyword {
    /// `MANIFOLD_SOLID_BREP(name, #closed_shell)`.
    Manifold,
    /// `BREP_WITH_VOIDS(name, #closed_shell, (voids))`.
    WithVoids,
}

impl SolidKeyword {
    /// The solid record `keyword` spells, if it spells one.
    fn of(keyword: &str) -> Option<Self> {
        match keyword {
            "MANIFOLD_SOLID_BREP" => Some(Self::Manifold),
            "BREP_WITH_VOIDS" => Some(Self::WithVoids),
            _ => None,
        }
    }
}

/// One solid record: its outer shell, and the shells of its cavities
/// (empty for a `MANIFOLD_SOLID_BREP`). A void is a shell, never a
/// solid record, so it has no voids of its own.
#[derive(Debug)]
pub(crate) struct SolidRecord {
    /// The record's entity id.
    pub(crate) id: u64,
    /// The outer shell.
    pub(crate) outer: SolidSpec,
    /// The void shells, in the file's order.
    pub(crate) voids: Vec<SolidSpec>,
}

/// One closed shell of a solid record, to assemble.
#[derive(Debug)]
pub(crate) struct SolidSpec {
    /// The solid record's entity id; for a void, its
    /// `ORIENTED_CLOSED_SHELL`'s.
    pub(crate) id: u64,
    /// The shell's faces, in `CLOSED_SHELL` order, each as the solid
    /// uses it (a void's orientation composed in).
    pub(crate) faces: Vec<FaceSpec>,
    /// Every edge referenced by this shell's loops, keyed by
    /// `EDGE_CURVE` id (deterministic order).
    pub(crate) edges: BTreeMap<u64, EdgeSpec>,
    /// Every vertex referenced, keyed by `VERTEX_POINT` id.
    pub(crate) vertices: BTreeMap<u64, Point3<f64>>,
    /// The shell's surface records, each worn by every face that names
    /// it (`[import]`, "Records follow the file"): a surface entity the
    /// file states, keyed by its entity id, or a record a normalization
    /// mints, keyed by a minted id. While the shell is read it may hold a
    /// record no face wears any more (one a join emptied, a split's
    /// source); the finished shell holds exactly the records its faces
    /// wear.
    pub(crate) surfaces: BTreeMap<u64, SurfaceRecord>,
    /// What the import added to the shell: each edge and vertex it minted,
    /// and each edge it divided.
    pub(crate) made: Made,
}

impl SolidSpec {
    /// The surface face `fi` wears.
    pub(crate) fn surface(&self, fi: usize) -> &Surface<f64> {
        self.surface_of(&self.faces[fi])
    }

    /// The surface `face` wears.
    pub(crate) fn surface_of(&self, face: &FaceSpec) -> &Surface<f64> {
        &self.surfaces[&face.record].surface
    }

    /// Where record `record` stands in the file, the order "earlier"
    /// reads: its position in the DATA section, then its id.
    pub(crate) fn order(&self, record: u64) -> (usize, u64) {
        (self.surfaces[&record].position, record)
    }

    /// A new record of `surface`, minted from record `from` under the
    /// fresh id `id`: it stands where `from` stands in the file.
    pub(crate) fn mint_record(&mut self, id: u64, from: u64, surface: Surface<f64>) {
        let SurfaceRecord {
            position, healed, ..
        } = self.surfaces[&from];
        self.surfaces.insert(
            id,
            SurfaceRecord {
                surface,
                position,
                healed,
            },
        );
    }
}

/// A test shell's record table: each `(id, surface)` a record, standing
/// in the file in the order given.
#[cfg(test)]
pub(crate) fn records_of(
    stated: impl IntoIterator<Item = (u64, Surface<f64>)>,
) -> BTreeMap<u64, SurfaceRecord> {
    stated
        .into_iter()
        .enumerate()
        .map(|(position, (id, surface))| {
            (
                id,
                SurfaceRecord {
                    surface,
                    position,
                    healed: false,
                },
            )
        })
        .collect()
}

/// One surface record of a shell ([`SolidSpec::surfaces`]).
#[derive(Clone, Debug)]
pub(crate) struct SurfaceRecord {
    /// The interpreted kernel surface: its placement built by
    /// `build_axes`.
    pub(crate) surface: Surface<f64>,
    /// Where its entity stands in the DATA section, the order "earlier"
    /// reads; a minted record's is the record it was minted from.
    pub(crate) position: usize,
    /// **Whether import moved it off what the file states for a face that
    /// wears it, by more than the run's ε** ([`interpret::FileBand::moves`]):
    /// a spline read as an analytic surface, a second record joined into it
    /// ([`crate::one_record`]), or a relation made exact ([`crate::snap`]).
    /// A join passes the mark on: the record kept is off what the file
    /// states for the faces it takes wherever the one they wore was.
    /// What such a surface reads at the run's band is import's doing, and
    /// not the file's word.
    pub(crate) healed: bool,
}

/// One `ADVANCED_FACE`.
#[derive(Debug)]
pub(crate) struct FaceSpec {
    /// The `ADVANCED_FACE` entity instance this face came from (a
    /// normalization's minted faces keep the id of the face they
    /// replace, so a reported census mapping names a real record).
    pub(crate) id: u64,
    /// The surface record it wears, a key of [`SolidSpec::surfaces`].
    pub(crate) record: u64,
    /// `same_sense`, honored verbatim as [`topo::Face::sense`].
    pub(crate) sense: bool,
    /// The bounds, each with its [`BoundRole`]: the outer one, or a
    /// seamless band's two rims, and then the rings in stored order.
    pub(crate) loops: Vec<LoopSpec>,
}

impl FaceSpec {
    /// The outer bound; `None` for a seamless band, which has none.
    pub(crate) fn outer(&self) -> Option<&LoopSpec> {
        self.loops.iter().find(|l| l.role == BoundRole::Outer)
    }

    /// The way round the face's boundary runs in its surface's chart.
    pub(crate) fn drawn(&self) -> geom_brep::PolygonOrientation {
        geom_brep::PolygonOrientation::of_face(geom_brep::FaceSense::of_same_sense(self.sense))
    }
}

/// One `FACE_BOUND` / `FACE_OUTER_BOUND` as read: what the file said
/// about outerness (before the inference decides), the loop's uses
/// with the bound's own orientation already composed in, and — for a
/// `VERTEX_LOOP` — the single vertex that bounds a closed face.
#[derive(Debug)]
pub(crate) struct BoundSpec {
    /// The bound's record.
    pub(crate) id: u64,
    /// True iff the record was a `FACE_OUTER_BOUND`.
    pub(crate) stated_outer: bool,
    /// The oriented edge uses, in traversal order (empty for a vertex
    /// loop).
    pub(crate) uses: Vec<EdgeUse>,
    /// The `VERTEX_POINT` id, for a `VERTEX_LOOP` bound.
    pub(crate) vertex_loop: Option<u64>,
}

/// What a bound is to its face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BoundRole {
    /// The one bound that holds the face.
    Outer,
    /// One of the two bounds of a SEAMLESS periodic band, each wrapping
    /// the chart's full u period with no seam generator between them. Such
    /// a face has two and no outer bound; `normalize::band_seam` joins them
    /// into its outer one by a minted seam, so none reaches assembly.
    Rim,
    /// A bound inside the face.
    Ring,
}

/// One face bound's edge loop.
#[derive(Debug)]
pub(crate) struct LoopSpec {
    /// What it is to its face.
    pub(crate) role: BoundRole,
    /// The oriented edge uses, in cycle order.
    pub(crate) uses: Vec<EdgeUse>,
}

/// One `ORIENTED_EDGE`: which edge, traversed which way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EdgeUse {
    /// The `EDGE_CURVE` entity id.
    pub(crate) edge: u64,
    /// The orientation flag: `true` traverses start → end (the
    /// carrier's increasing parameter — the edge's plus half).
    pub(crate) forward: bool,
}

/// The edges and vertices a shell's faces read into it, and what the
/// import adds to them.
type Cells<'c> = (
    &'c mut BTreeMap<u64, EdgeSpec>,
    &'c mut BTreeMap<u64, Point3<f64>>,
    &'c mut Made,
);

/// One `EDGE_CURVE`: vertices, exact carrier, and the derived
/// carrier-parameter interval.
#[derive(Clone, Debug)]
pub(crate) struct EdgeSpec {
    /// Start `VERTEX_POINT` id (the plus half's start).
    pub(crate) start: u64,
    /// End `VERTEX_POINT` id.
    pub(crate) end: u64,
    /// The mapped kernel carrier, exact.
    pub(crate) carrier: Curve3<f64>,
    /// Carrier parameter at `start` (derived — the file carries no
    /// trim parameters in this subset; [`geometry::endpoint_params`],
    /// and [`geometry::spline_trim`] on a spline).
    pub(crate) t0: f64,
    /// Carrier parameter at `end`; `t0 < t1`, periodic carriers
    /// normalized to the increasing-parameter arc (full period for a
    /// self-loop).
    pub(crate) t1: f64,
    /// True when the record's `same_sense` was `.F.` and `start`/`end`
    /// above are therefore the file's END and START (M7-4 Leg E). The
    /// carrier is untouched; this bit composes into the orientation of
    /// every `ORIENTED_EDGE` that uses the edge.
    pub(crate) reversed: bool,
    /// The curve entity the file states as the carrier, for an edge the
    /// file states or a piece of one; `None` for an edge the import
    /// mints. It keys the curve's promotion record, which the ledger
    /// keeps only where the body holds the promoted carrier.
    pub(crate) curve: Option<u64>,
}

/// The resolver: the parsed file plus typed accessors that turn
/// dangling references and shape mismatches into named errors.
pub(crate) struct Resolver<'a> {
    file: &'a StepFile,
    /// Each context's unit asked about so far.
    units: std::cell::RefCell<BTreeMap<(u64, Quantity), Option<Scale>>>,
    /// Each representation asked about so far.
    representations: std::cell::RefCell<BTreeMap<u64, std::rc::Rc<Representation>>>,
    /// What entities were read as, by how they were read
    /// ([`Resolver::read_in`]).
    kept: std::cell::RefCell<std::collections::HashMap<HowRead, std::rc::Rc<Kept>>>,
    /// The run's tolerance, which the snap catalogue reads an exact
    /// relation at ([`crate::snap`]).
    tol: geom_core::Tol,
    /// The next unused entity id, for the structure normalizations that
    /// mint topology the file does not carry (Leg C's edge-free
    /// sphere). Seeded past every id in the file, so a minted vertex or
    /// edge can never collide with a stated one.
    next_id: std::cell::Cell<u64>,
    /// The least id a mint takes, past every id the file states.
    first_minted: u64,
    /// The normalizations minted so far, carried out as data
    /// ([`crate::StructureNormalization`]) — never silent.
    normalizations: std::cell::RefCell<Vec<StructureNormalization>>,
    /// The curve promotions fired so far, keyed by carrier entity id and
    /// kind, so a carrier read once per incident edge records once, and
    /// one that two parts read as two kinds once for each
    /// ([`crate::CurvePromotion`]) — never silent.
    curve_promotions: std::cell::RefCell<BTreeMap<(u64, PromotedCurveKind), CurvePromotion>>,
    /// What was passed over so far ([`said`]).
    passed_over: std::cell::RefCell<Vec<PassedOver>>,
}

/// **A representation being read**: the one place a length or an angle is
/// read from, since [`Self::as_length`] and [`Self::as_angle`] need the
/// units that this holds. Made by [`Resolver::read_in`].
///
/// It derefs to the [`Resolver`], which reads whatever has no unit.
struct Within<'r, 'a> {
    resolver: &'r Resolver<'a>,
    /// The context that states the units.
    context: u64,
    /// ε_in in kernel metres and the band that this representation is read
    /// at: the interpretation budget, spent by every reading that decides
    /// what the file means ([`interpret`]).
    band: interpret::FileBand,
    /// The units, and what else keys what is kept.
    how: HowRead,
    kept: std::rc::Rc<Kept>,
}

impl<'a> std::ops::Deref for Within<'_, 'a> {
    type Target = Resolver<'a>;
    fn deref(&self) -> &Resolver<'a> {
        self.resolver
    }
}

/// **All that decides what a record is read as**, beside the record: the
/// units and the band. Two representations that agree in it read a record
/// they share alike.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct HowRead {
    length: Stated,
    angle: Stated,
    /// ε_in's bits.
    eps_in: u64,
}

/// What entities were read as in one way of reading them ([`HowRead`]).
#[derive(Debug, Default)]
struct Kept {
    /// The promotions whose carrier covers PART of its analytic curve
    /// (an open arc, a chord), by the curve's entity id: the analytic
    /// curve's parameter range it covers, which bounds every edge's trim
    /// on it ([`Within::edge`]) and is a wireframe curve's span
    /// ([`Within::curve_set`]).
    partial_promotions: std::cell::RefCell<BTreeMap<u64, (f64, f64)>>,
    /// Each surface entity as interpretation reads it, keyed by entity
    /// id: recognition acts on the record, once, whichever faces cite it.
    interpreted: std::cell::RefCell<BTreeMap<u64, Interpreted>>,
    /// The surface entities whose promotion
    /// ([`NormalizationKind::SurfacePromotion`]) is reported, once, against
    /// the first face that wears it.
    promotions_reported: std::cell::RefCell<std::collections::BTreeSet<u64>>,
    /// The surface entities whose healed sides
    /// ([`NormalizationKind::CollapsedSideMadeOne`]) are reported, likewise.
    healings_reported: std::cell::RefCell<std::collections::BTreeSet<u64>>,
}

/// One surface entity as interpretation reads it: the kernel surface,
/// and what stage-1 recognition made of a spline.
#[derive(Clone, Debug)]
struct Interpreted {
    surface: Surface<f64>,
    /// Whether the file's normal of the surface is the kernel chart's
    /// reversed ([`Within::swept_against`]), composed into each citing
    /// face's sense.
    opposed: bool,
    /// How far each net side healing made one point moved
    /// ([`recognize::heal_collapsed_sides`]), before recognition.
    healed: Vec<f64>,
    /// The promotion, its residual, and whether it turned the chart
    /// over (composed into each citing face's sense).
    promoted: Option<(recognize::PromotedKind, f64, bool)>,
    /// The spline a promotion was read from, which a shell whose faces run
    /// past the kind's one period wears instead ([`Citing`]).
    spline: Option<Surface<f64>>,
}

/// **The faces of one shell by the surface entity they cite**, and what
/// their edges say of its promotion. A shell's faces wear one record of an
/// entity, so they decide together: it is its kind where every edge of
/// every one of them has an image on the kind's chart, and stays the spline
/// the file states for all of them where one has none
/// ([`recognize::runs_past_a_period`]).
#[derive(Debug, Default)]
struct Citing {
    faces: BTreeMap<u64, Vec<u64>>,
    /// Whether an edge runs past a period, by surface entity, once asked.
    past: BTreeMap<u64, bool>,
}

impl<'a> Resolver<'a> {
    /// **Reads what follows as `rep` states it**: in the units of its own
    /// context, at `band`. A surface or curve that two parts share is read,
    /// and reported, once for each way that they read it.
    fn read_in<'r>(
        &'r self,
        from: u64,
        rep: u64,
        band: interpret::FileBand,
    ) -> Result<Within<'r, 'a>, StepImportError> {
        let context = self.representation(from, rep)?.context;
        let stated = |quantity| match self.context_unit(context, quantity) {
            Ok(Some(unit)) => Stated::Unit(unit),
            Ok(None) => Stated::None,
            Err(_) => Stated::Refused { context },
        };
        let how = HowRead {
            length: stated(Quantity::Length),
            angle: stated(Quantity::Angle),
            eps_in: band.eps_in().to_bits(),
        };
        let kept = self
            .kept
            .borrow_mut()
            .entry(how.clone())
            .or_default()
            .clone();
        Ok(Within {
            resolver: self,
            context,
            band,
            how,
            kept,
        })
    }

    /// The representation `id`: its items, and its context. A complex
    /// instance is one by its `REPRESENTATION` part, and a simple one by
    /// the shape that every subtype's record begins with, since not all
    /// their names say so (`SHAPE_REPRESENTATION_WITH_PARAMETERS`).
    fn representation(
        &self,
        from: u64,
        id: u64,
    ) -> Result<std::rc::Rc<Representation>, StepImportError> {
        if let Some(known) = self.representations.borrow().get(&id) {
            return Ok(known.clone());
        }
        let expected = "a representation (name, (items), #context)";
        let args = match self.instance(from, id)?.records.as_slice() {
            [(_, args)] if matches!(args.as_slice(), [_, Value::List(_), Value::Ref(_), ..]) => {
                args
            }
            records => records
                .iter()
                .find_map(|(kw, args)| (kw == "REPRESENTATION").then_some(args))
                .ok_or_else(|| StepImportError::WrongEntityType {
                    id,
                    expected,
                    found: instance_name(records),
                })?,
        };
        let [_, items, context, ..] = args.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let context = as_ref(id, context, expected)?;
        let read = std::rc::Rc::new(Representation {
            items: as_list(id, items, expected)?
                .iter()
                .filter_map(|item| match item {
                    Value::Ref(item) => Some(*item),
                    _ => None,
                })
                .collect(),
            context,
        });
        self.representations.borrow_mut().insert(id, read.clone());
        Ok(read)
    }

    /// Puts `what` on the report of what was not read.
    fn pass_over(&self, what: PassedOver) {
        self.passed_over.borrow_mut().push(what);
    }

    /// Records one move that reading the pair `id` made, as the row that
    /// `kind` makes of the pair and its move, once: the farthest of its
    /// readings', where two representations state one pair in two units.
    fn report_placement(
        &self,
        id: u64,
        moved_by: f64,
        kind: impl Fn(u64, f64) -> NormalizationKind,
    ) {
        let mut normalizations = self.normalizations.borrow_mut();
        let row = std::mem::discriminant(&kind(id, moved_by));
        for n in normalizations.iter_mut() {
            if n.face == id
                && std::mem::discriminant(&n.kind) == row
                && let NormalizationKind::PlacementSnappedToIdentity { moved_by: said, .. }
                | NormalizationKind::PlacementReadAsStated { moved_by: said, .. } = &mut n.kind
            {
                *said = said.max(moved_by);
                return;
            }
        }
        normalizations.push(StructureNormalization {
            face: id,
            kind: kind(id, moved_by),
            file_census: FaceCensus::EMPTY,
            kernel_census: FaceCensus::EMPTY,
        });
    }

    /// The instance behind `id`, or a dangling-reference error naming
    /// the referencing instance `from`.
    fn instance(&self, from: u64, id: u64) -> Result<&'a Instance, StepImportError> {
        self.file
            .data
            .get(&id)
            .ok_or(StepImportError::DanglingReference { from, to: id })
    }

    /// The single record of a **simple** instance, checked against
    /// `expected` keyword.
    fn simple(
        &self,
        from: u64,
        id: u64,
        expected: &'static str,
    ) -> Result<&'a [Value], StepImportError> {
        let instance = self.instance(from, id)?;
        match instance.records.as_slice() {
            [(kw, args)] if kw == expected => Ok(args),
            records => Err(StepImportError::WrongEntityType {
                id,
                expected,
                found: instance_name(records),
            }),
        }
    }
}

/// An instance's display name: a simple one's keyword, and a complex
/// one's component keywords joined.
fn instance_name(records: &[Record]) -> String {
    if let [(kw, _)] = records {
        return kw.clone();
    }
    let mut out = String::from("complex(");
    for (i, (kw, _)) in records.iter().enumerate() {
        if i > 0 {
            out.push(' ');
        }
        out.push_str(kw);
    }
    out.push(')');
    out
}

// ---- Value accessors: shape mismatches become named errors. --------

/// `value` as an entity reference.
fn as_ref(id: u64, value: &Value, expected: &'static str) -> Result<u64, StepImportError> {
    match value {
        Value::Ref(r) => Ok(*r),
        _ => Err(StepImportError::MalformedRecord { id, expected }),
    }
}

/// `value` as a real (`str::parse::<f64>`, which reads the writer's
/// printer back exactly), with **negative zero normalized to `+0.0`**
/// through [`crate::signed_zero`], which carries the argument. This is
/// the only normalization the numeric path performs. A real too large
/// for an f64 parses to infinity, and refuses here as the record's
/// ([`in_kernel_units`]).
fn as_real(id: u64, value: &Value, expected: &'static str) -> Result<f64, StepImportError> {
    match value {
        Value::Number(raw) => {
            let real = raw
                .parse::<f64>()
                .map_err(|_| StepImportError::MalformedReal {
                    id,
                    token: raw.clone(),
                })?;
            in_kernel_units(id, value, signed_zero::fold_signed_zero(real))
        }
        _ => Err(StepImportError::MalformedRecord { id, expected }),
    }
}

/// `read`, what the kernel holds of the number `value` states, where it
/// is finite: every real of the file passes here as parsed, and a length
/// or an angle again once its unit has scaled it, so no number read from
/// the file is an infinity. What is computed from two finite numbers can
/// still overflow, and is read where it is computed
/// ([`crate::interpret::Refusal`]).
fn in_kernel_units(id: u64, value: &Value, read: f64) -> Result<f64, StepImportError> {
    match value {
        Value::Number(raw) if !read.is_finite() => Err(StepImportError::MalformedReal {
            id,
            token: raw.clone(),
        }),
        _ => Ok(read),
    }
}

/// `value` as a nonnegative integer (degrees, multiplicities).
fn as_usize(id: u64, value: &Value, expected: &'static str) -> Result<usize, StepImportError> {
    match value {
        Value::Number(raw) => raw
            .parse()
            .map_err(|_| StepImportError::MalformedRecord { id, expected }),
        _ => Err(StepImportError::MalformedRecord { id, expected }),
    }
}

/// `value` as a list slice.
fn as_list<'v>(
    id: u64,
    value: &'v Value,
    expected: &'static str,
) -> Result<&'v [Value], StepImportError> {
    match value {
        Value::List(items) => Ok(items),
        _ => Err(StepImportError::MalformedRecord { id, expected }),
    }
}

/// `value` as a BOOLEAN enum (`.T.` / `.F.`).
fn as_bool(id: u64, value: &Value, expected: &'static str) -> Result<bool, StepImportError> {
    match value {
        Value::Enum(name) if name == "T" => Ok(true),
        Value::Enum(name) if name == "F" => Ok(false),
        _ => Err(StepImportError::MalformedRecord { id, expected }),
    }
}

impl Within<'_, '_> {
    /// The band this representation is read at.
    fn budget(&self) -> interpret::FileBand {
        self.band
    }

    /// `value` as a **length**, in kernel metres by the unit of the context
    /// being read. A context that states no length unit refuses.
    fn as_length(
        &self,
        id: u64,
        value: &Value,
        expected: &'static str,
    ) -> Result<f64, StepImportError> {
        let raw = as_real(id, value, expected)?;
        in_kernel_units(id, value, self.in_unit(raw, Quantity::Length)?)
    }

    /// `value` as an **angle**, in kernel radians by the unit of the
    /// context being read. The one slot of the subset that states an angle
    /// is a `CONICAL_SURFACE`'s `semi_angle`, so a context that states no
    /// angle unit refuses there alone.
    fn as_angle(
        &self,
        id: u64,
        value: &Value,
        expected: &'static str,
    ) -> Result<f64, StepImportError> {
        let raw = as_real(id, value, expected)?;
        in_kernel_units(id, value, self.in_unit(raw, Quantity::Angle)?)
    }

    /// `raw` times the factor of the context's unit for `quantity`: its
    /// decimal times the exact factor, rounded once, and the bits
    /// themselves at a factor of 1. A context that states no such unit, or
    /// none that can be read, refuses here, where one is needed.
    fn in_unit(&self, raw: f64, quantity: Quantity) -> Result<f64, StepImportError> {
        let stated = match quantity {
            Quantity::Length => &self.how.length,
            Quantity::Angle => &self.how.angle,
        };
        if let Stated::Unit(unit) = stated {
            return Ok(unit.apply(raw));
        }
        Ok(self.required_unit(self.context, quantity)?.apply(raw))
    }

    /// A fresh entity id for minted topology (module docs).
    fn mint_id(&self) -> u64 {
        let id = self.next_id.get();
        self.next_id.set(id + 1);
        id
    }

    /// A length the file states, in metres, as a root a kernel
    /// construction takes only positive (a radius, a semi-axis), read at
    /// the file's band
    /// ([`interpret::FileBand::positive_length`]) before anything reads it.
    fn root_length(
        &self,
        id: u64,
        value: &Value,
        expected: &'static str,
        what: &'static str,
    ) -> Result<geom_core::Size<f64>, StepImportError> {
        let length = self.as_length(id, value, expected)?;
        self.budget().positive_length(id, what, length)
    }

    /// A cylinder's or a sphere's radius the file states, in metres: its
    /// surface's witness, minted at the file's band
    /// ([`interpret::FileBand::radius`]).
    fn root_radius(
        &self,
        id: u64,
        value: &Value,
        expected: &'static str,
        what: &'static str,
    ) -> Result<geom::Radius<f64>, StepImportError> {
        let length = self.as_length(id, value, expected)?;
        self.budget().radius(id, what, length)
    }

    /// `CARTESIAN_POINT('', (x, y, z))` → kernel point, exact.
    fn point(&self, from: u64, id: u64) -> Result<Point3<f64>, StepImportError> {
        let args = self.simple(from, id, "CARTESIAN_POINT")?;
        let [_, coords] = args else {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "CARTESIAN_POINT(name, (x, y, z))",
            });
        };
        let expected = "three coordinates";
        let [x, y, z] = as_list(id, coords, expected)? else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        Ok(Point3::new(
            self.as_length(id, x, expected)?,
            self.as_length(id, y, expected)?,
            self.as_length(id, z, expected)?,
        ))
    }

    /// `DIRECTION('', (x, y, z))` → the ratio triple as the file states
    /// it, which its consumer normalizes by its own construction.
    fn direction(&self, from: u64, id: u64) -> Result<Vec3<f64>, StepImportError> {
        let args = self.simple(from, id, "DIRECTION")?;
        let [_, ratios] = args else {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "DIRECTION(name, (x, y, z))",
            });
        };
        let expected = "three direction ratios";
        let [x, y, z] = as_list(id, ratios, expected)? else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let ratios = Vec3::new(
            as_real(id, x, expected)?,
            as_real(id, y, expected)?,
            as_real(id, z, expected)?,
        );
        // A `direction` is a ratio triple (ISO 10303-42), with no
        // normalization requirement: its consumers normalize it by their
        // own construction ([`Self::placement`]'s `build_axes`, a line's
        // unit direction). Only a triple that names no direction refuses.
        if ratios.checked_direction().is_err() {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "three direction ratios that are not all zero and are finite \
                           (a zero triple names no direction)",
            });
        }
        Ok(ratios)
    }

    /// `AXIS2_PLACEMENT_3D('', #location, #axis, #ref_direction)` →
    /// the kernel frame `(origin, axis, u_ref)`, built by ISO 10303-42's
    /// `build_axes` from the file's ratio vectors
    /// ([`geom_core::RigidMotion::from_stated_directions`]): the axis
    /// normalized, the reference direction projected perpendicular to it
    /// and normalized. That is what the fields mean, not a heal, so every
    /// placement is read so; one that it brings no nearer square keeps its
    /// fields' bits. So the first import can move a frame by rounding, and
    /// exporting and importing it again moves nothing. An unset axis is
    /// `(0, 0, 1)` and an unset reference the first coordinate axis not parallel to the
    /// axis (`first_proj_axis`). Only a degenerate pair refuses: a
    /// reference parallel to its axis states no frame.
    fn placement(&self, from: u64, id: u64) -> Result<geom::Frame<f64>, StepImportError> {
        Ok(geom::Frame::of_motion(&self.placement_motion(from, id)?))
    }

    /// [`Self::placement`] as the rigid motion it is.
    fn placement_motion(
        &self,
        from: u64,
        id: u64,
    ) -> Result<geom_core::RigidMotion<f64>, StepImportError> {
        let args = self.simple(from, id, "AXIS2_PLACEMENT_3D")?;
        let expected = "AXIS2_PLACEMENT_3D(name, #location, #axis, #ref_direction)";
        let [_, location, axis, ref_dir] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let origin = self.point(id, as_ref(id, location, expected)?)?;
        let axis = match axis {
            Value::Null => Vec3::new(0.0, 0.0, 1.0),
            _ => self.direction(id, as_ref(id, axis, expected)?)?,
        };
        let reference = match ref_dir {
            Value::Null => first_proj_axis(axis),
            _ => self.direction(id, as_ref(id, ref_dir, expected)?)?,
        };
        // The two directions' lengths are read at the least band, as an
        // exact comparison would: a ratio vector's length is no distance
        // for the file's band to read, so only a vanishing one (a reference
        // exactly along its axis) is degenerate.
        geom_core::RigidMotion::from_stated_directions(
            origin,
            axis,
            reference,
            Frame::PlacementAxes,
            geom_core::Band::least(),
        )
        .map_err(|_| StepImportError::MalformedRecord {
            id,
            expected: "AXIS2_PLACEMENT_3D(name, #location, #axis, #ref_direction) \
                       whose reference direction is not parallel to its axis (a \
                       parallel pair states no frame)",
        })
    }

    /// An `ADVANCED_FACE`'s surface reference → the kernel surface, its
    /// placement built ([`Self::placement`]) and its lengths read as
    /// positive ([`Self::root_length`]). A plane's and a cylinder's point
    /// is the file's only where the session box holds it, and is otherwise
    /// brought into the box ([`geom_core::stored_point`]). Covers
    /// the five elementary kinds, a conic's `SURFACE_OF_LINEAR_EXTRUSION`,
    /// and the writer's two NURBS arms
    /// (M7-3): the non-rational simple `B_SPLINE_SURFACE_WITH_KNOTS`
    /// and the `RATIONAL_B_SPLINE_SURFACE` complex instance — the
    /// curve twin ([`Self::curve`]/[`Self::rational_bspline`]) one
    /// dimension up. Anything else refuses typed.
    fn surface(&self, from: u64, id: u64) -> Result<Surface<f64>, StepImportError> {
        let instance = self.instance(from, id)?;
        if instance.records.len() > 1 {
            return self.rational_bspline_surface(id, &instance.records);
        }
        let [(kw, args)] = instance.records.as_slice() else {
            return Err(StepImportError::UnsupportedEntity {
                id,
                keyword: instance_name(&instance.records),
            });
        };
        match kw.as_str() {
            "PLANE" => {
                let expected = "PLANE(name, #placement)";
                let [_, placement] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let carrier_frame = self.placement(id, as_ref(id, placement, expected)?)?;
                let (location, axis) = (carrier_frame.origin(), carrier_frame.axis());
                Ok(Surface::Plane {
                    frame: carrier_frame.with_origin(stored_point::of_plane(location, axis)),
                })
            }
            "CYLINDRICAL_SURFACE" => {
                let expected = "CYLINDRICAL_SURFACE(name, #placement, radius)";
                let [_, placement, radius] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let carrier_frame = self.placement(id, as_ref(id, placement, expected)?)?;
                let (location, axis) = (carrier_frame.origin(), carrier_frame.axis());
                Ok(Surface::Cylinder {
                    frame: carrier_frame.with_origin(stored_point::of_line(location, axis)),
                    radius: self.root_radius(id, radius, expected, CYLINDER_RADIUS)?,
                })
            }
            "CONICAL_SURFACE" => {
                // Two placement conventions, one kernel surface.
                //
                // The kernel's own writer places the cone AT its apex
                // (`radius = 0.0`), where the placement location IS the
                // kernel apex and the mapping is an identity. Open
                // CASCADE - every FreeCAD file - places it at the BASE
                // circle instead, `radius` being that circle's radius;
                // an apex-form cone never appears there. STEP's
                // parameterization is `S(u, v) = location + axis*v +
                // radial(u)*(radius + v*tan a)`, so the apex is its
                // `v = -radius/tan a` point:
                //
                //     apex = location - axis*(radius / tan a)
                //
                // - a DERIVATION, not an identity, and stated as one:
                // a computation on the file's own numbers (one divide,
                // one multiply-add), which the vertices the file states
                // on the same surface then pin through the kernel's own
                // certification gates. A cone the file already places
                // at its apex still takes the identity path bit for
                // bit: `radius == 0.0` short-circuits the arithmetic.
                //
                // STEP's axial v vs the kernel's slant-arc-length v
                // (the fixed cos a factor) still has nothing to act on:
                // no trim parameters or pcurves cross the wire, and the
                // surface LOCUS fields are what adoption consumes.
                let expected = "CONICAL_SURFACE(name, #placement, radius >= 0, \
                     semi_angle in (0, pi/2))";
                let [_, placement, radius, semi_angle] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let radius = self.as_length(id, radius, expected)?;
                let half_angle = self.as_angle(id, semi_angle, expected)?;
                if !(radius.is_finite() && radius >= 0.0) {
                    return Err(self.budget().refused(
                        id,
                        interpret::Refusal::InvalidRoot {
                            what: "a cone's base radius, which must be finite and not negative",
                            value: radius,
                            unit: "m",
                        },
                    ));
                }
                // The file states an angle, and the surface holds its
                // tangent.
                let slope = geom::ConeSlope::from_half_angle(half_angle).map_err(|refusal| {
                    self.budget()
                        .refused(id, interpret::Refusal::HalfAngle { refusal })
                })?;
                let carrier_frame = self.placement(id, as_ref(id, placement, expected)?)?;
                let (location, axis) = (carrier_frame.origin(), carrier_frame.axis());
                let apex = if radius == 0.0 {
                    location
                } else {
                    location - axis * (radius / slope.get())
                };
                // The placement's own frame, moved to the apex.
                Ok(Surface::Cone(geom::Cone::at_apex(
                    carrier_frame.with_origin(apex),
                    slope,
                )))
            }
            "SPHERICAL_SURFACE" => {
                let expected = "SPHERICAL_SURFACE(name, #placement, radius)";
                let [_, placement, radius] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let carrier_frame = self.placement(id, as_ref(id, placement, expected)?)?;
                Ok(Surface::Sphere {
                    frame: carrier_frame,
                    radius: self.root_radius(id, radius, expected, SPHERE_RADIUS)?,
                })
            }
            // Both radii are roots no construction takes unless
            // positive, and D3's ring convention `R > r` is one too: a
            // spindle or horn torus is no surface the kernel builds. All
            // three are refused here, at the record, before any
            // certification reads them; `R − r` reads as a length at the
            // file's band like any other, so a tube the band cannot tell
            // from the axis is no ring either. The surface holds the ring
            // minted here (`geom::RingTorus`), and no reader decides it
            // again.
            "TOROIDAL_SURFACE" => {
                let expected = "TOROIDAL_SURFACE(name, #placement, major, minor)";
                let [_, placement, major, minor] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let carrier_frame = self.placement(id, as_ref(id, placement, expected)?)?;
                let major_radius = self.as_length(id, major, expected)?;
                let minor_radius = self.as_length(id, minor, expected)?;
                Ok(Surface::Torus {
                    frame: carrier_frame,
                    ring: self.budget().ring(
                        id,
                        [TORUS_MAJOR_RADIUS, TORUS_MINOR_RADIUS, TORUS_RING],
                        (major_radius, minor_radius),
                    )?,
                })
            }
            // `surface_of_linear_extrusion`: S(u, v) = C(u) + v·V. A conic
            // sweeps the cylinder over its shadow square to the vector,
            // circular or elliptic by the kernel's door for the wall,
            // at any lean; the vector's length is a parameter's and no
            // parameter crosses the wire. Any other swept curve refuses,
            // named with the surface.
            "SURFACE_OF_LINEAR_EXTRUSION" => {
                let expected = "SURFACE_OF_LINEAR_EXTRUSION(name, #swept_curve, #vector)";
                let [_, swept, vector] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let of = as_ref(id, swept, expected)?;
                let swept = self.curve(id, of)?;
                let along = self.vector_direction(id, as_ref(id, vector, expected)?)?;
                match swept.conic() {
                    Some(conic) => self.budget().swept_wall(id, conic, along),
                    None => {
                        // A curve of several records is the rational spline
                        // ([`Self::curve`]).
                        let of = match self.instance(id, of)?.records.as_slice() {
                            [(kw, _)] => kw.as_str(),
                            _ => "RATIONAL_B_SPLINE_CURVE",
                        };
                        Err(StepImportError::UnsupportedEntity {
                            id,
                            keyword: format!("{kw} of a {of}"),
                        })
                    }
                }
            }
            "QUASI_UNIFORM_SURFACE" => {
                let expected = "QUASI_UNIFORM_SURFACE(name, u_degree, v_degree, \
                                ((points)), form, u_closed, v_closed, self_intersect)";
                let [_, du, dv, points, _, _, _, _] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let (nu, nv, control) = self.control_net(id, points, expected)?;
                let weights = vec![1.0; control.len()];
                let ku = quasi_uniform_knots(id, as_usize(id, du, expected)?, nu)?;
                let kv = quasi_uniform_knots(id, as_usize(id, dv, expected)?, nv)?;
                self.nurbs_surface(id, ku, kv, control, weights)
            }
            "B_SPLINE_SURFACE_WITH_KNOTS" => {
                let expected = "B_SPLINE_SURFACE_WITH_KNOTS(name, u_degree, v_degree, \
                                ((points)), form, u_closed, v_closed, self_intersect, \
                                (u_mults), (v_mults), (u_knots), (v_knots), spec)";
                let [
                    _,
                    du,
                    dv,
                    points,
                    _,
                    _,
                    _,
                    _,
                    u_mults,
                    v_mults,
                    u_knots,
                    v_knots,
                    _,
                ] = args.as_slice()
                else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let (nu, nv, control) = self.control_net(id, points, expected)?;
                let weights = vec![1.0; control.len()];
                let ku = self.knot_vector(id, du, u_mults, u_knots, nu, expected)?;
                let kv = self.knot_vector(id, dv, v_mults, v_knots, nv, expected)?;
                self.nurbs_surface(id, ku, kv, control, weights)
            }
            other => Err(StepImportError::UnsupportedEntity {
                id,
                keyword: other.to_owned(),
            }),
        }
    }

    /// The `RATIONAL_B_SPLINE_SURFACE` complex instance (weights ≠ 1):
    /// components in alphabetical order, the writer's emission —
    /// degrees and the control net on `B_SPLINE_SURFACE`, knots on
    /// `B_SPLINE_SURFACE_WITH_KNOTS`, the weight net on
    /// `RATIONAL_B_SPLINE_SURFACE` ([`Self::rational_bspline`]'s
    /// layout one dimension up).
    fn rational_bspline_surface(
        &self,
        id: u64,
        records: &[Record],
    ) -> Result<Surface<f64>, StepImportError> {
        let expected = "the RATIONAL_B_SPLINE_SURFACE complex instance (B_SPLINE_SURFACE \
                        B_SPLINE_SURFACE_WITH_KNOTS BOUNDED_SURFACE \
                        GEOMETRIC_REPRESENTATION_ITEM RATIONAL_B_SPLINE_SURFACE \
                        REPRESENTATION_ITEM SURFACE)";
        let mut base: Option<&[Value]> = None;
        let mut with_knots: Option<&[Value]> = None;
        let mut rational: Option<&[Value]> = None;
        for (kw, args) in records {
            match kw.as_str() {
                "B_SPLINE_SURFACE" => base = Some(args),
                "B_SPLINE_SURFACE_WITH_KNOTS" => with_knots = Some(args),
                "RATIONAL_B_SPLINE_SURFACE" => rational = Some(args),
                "BOUNDED_SURFACE"
                | "SURFACE"
                | "GEOMETRIC_REPRESENTATION_ITEM"
                | "REPRESENTATION_ITEM" => {}
                other => {
                    return Err(StepImportError::UnsupportedEntity {
                        id,
                        keyword: format!("complex-instance component {other}"),
                    });
                }
            }
        }
        let (Some(base), Some(wk), Some(rational)) = (base, with_knots, rational) else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [du, dv, points, _, _, _, _] = base else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [u_mults, v_mults, u_knots, v_knots, _] = wk else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [weight_net] = rational else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let (nu, nv, control) = self.control_net(id, points, expected)?;
        let mut weights = Vec::with_capacity(control.len());
        for row in as_list(id, weight_net, expected)? {
            let row = as_list(id, row, expected)?;
            if row.len() != nv {
                return Err(StepImportError::MalformedRecord { id, expected });
            }
            for w in row {
                weights.push(as_real(id, w, expected)?);
            }
        }
        if weights.len() != control.len() {
            return Err(StepImportError::MalformedRecord { id, expected });
        }
        let ku = self.knot_vector(id, du, u_mults, u_knots, nu, expected)?;
        let kv = self.knot_vector(id, dv, v_mults, v_knots, nv, expected)?;
        self.nurbs_surface(id, ku, kv, control, weights)
    }

    /// A LIST OF LIST control-net reference → `(nu, nv, points)` in
    /// the kernel's row-major `iu·nv + iv` layout (outer index u — the
    /// writer's emission, row for row). Ragged or empty nets refuse.
    fn control_net(
        &self,
        id: u64,
        points: &Value,
        expected: &'static str,
    ) -> Result<(usize, usize, Vec<Point3<f64>>), StepImportError> {
        let rows = as_list(id, points, expected)?;
        let mut out = Vec::new();
        let mut nv = None;
        for row in rows {
            let row = as_list(id, row, expected)?;
            if *nv.get_or_insert(row.len()) != row.len() {
                return Err(StepImportError::MalformedRecord { id, expected });
            }
            for p in row {
                out.push(self.point(id, as_ref(id, p, expected)?)?);
            }
        }
        match nv {
            Some(nv) if nv > 0 => Ok((rows.len(), nv, out)),
            _ => Err(StepImportError::MalformedRecord { id, expected }),
        }
    }

    /// A validated kernel NURBS surface from exact components
    /// ([`Self::nurbs`] one dimension up).
    fn nurbs_surface(
        &self,
        id: u64,
        knots_u: KnotVector,
        knots_v: KnotVector,
        control: Vec<Point3<f64>>,
        weights: Vec<f64>,
    ) -> Result<Surface<f64>, StepImportError> {
        NurbsSurface::new(knots_u, knots_v, control, weights)
            .map(|payload| Surface::Nurbs(std::sync::Arc::new(payload)))
            .map_err(|_| StepImportError::MalformedRecord {
                id,
                expected: "a structurally valid B-spline surface (control net matching \
                           the knot vectors' counts, weights positive)",
            })
    }

    /// The 3-D curve an `EDGE_CURVE`'s curve reference states: the
    /// `curve_3d` of a `SURFACE_CURVE` or one of its two subtypes (Open
    /// CASCADE's default dialect), and any other reference itself.
    ///
    /// The record's associated geometry (the curve again, as a pcurve
    /// on each surface) and its `master_representation` are not read.
    /// The importer mints its own pcurves and certifies the 3-D curve on
    /// the edge's two faces, so a file whose 3-D curve is off its
    /// surfaces refuses there, whatever its pcurves say.
    fn edge_curve_3d(&self, from: u64, id: u64) -> Result<u64, StepImportError> {
        let instance = self.instance(from, id)?;
        let [(kw, args)] = instance.records.as_slice() else {
            return Ok(id);
        };
        if !matches!(
            kw.as_str(),
            "SURFACE_CURVE" | "SEAM_CURVE" | "INTERSECTION_CURVE"
        ) {
            return Ok(id);
        }
        let expected = "SURFACE_CURVE(name, #curve_3d, (associated_geometry), \
                        master_representation), or its SEAM_CURVE or \
                        INTERSECTION_CURVE subtype";
        let [_, curve_3d, _, _] = args.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        as_ref(id, curve_3d, expected)
    }

    /// **A `VECTOR`'s direction, unit**: a line's, or an extruded
    /// surface's.
    fn vector_direction(
        &self,
        from: u64,
        vec_id: u64,
    ) -> Result<geom_core::UnitVec3<f64>, StepImportError> {
        let vargs = self.simple(from, vec_id, "VECTOR")?;
        let vexpected = "VECTOR(name, #direction, magnitude > 0) — the line's \
                         direction must be a direction";
        let [_, dir_ref, magnitude] = vargs else {
            return Err(StepImportError::MalformedRecord {
                id: vec_id,
                expected: vexpected,
            });
        };
        // **Any positive magnitude (M7-4 Leg C).** The file's
        // line parameter is not arc length — ST-Developer
        // writes `10.`, an inch translator `25.4` — and the
        // kernel's is. Both facts survive together because the
        // magnitude has nowhere to go: no trim parameters
        // cross the wire, so the parameter interval is
        // re-derived from the two vertices against the carrier
        // ([`geometry::endpoint_params`]), and re-deriving it
        // against the UNIT direction is exactly the rescaling.
        // What the magnitude must not do is silently survive
        // into a non-unit `dir`, which would make the kernel's
        // t neither arc length nor the file's parameter — so
        // the direction is made a unit vector, and the wild's
        // non-unit `DIRECTION` ratios (an inch file's
        // `(0.0393700787402, 0., 0.)`) come out right by the
        // same division.
        let magnitude = as_real(vec_id, magnitude, vexpected)?;
        if !(magnitude.is_finite() && magnitude > 0.0) {
            return Err(StepImportError::MalformedRecord {
                id: vec_id,
                expected: "VECTOR(name, #direction, magnitude) with a finite, \
                           strictly positive magnitude (a zero or non-finite \
                           one describes no line)",
            });
        }
        let ratios = self.direction(vec_id, as_ref(vec_id, dir_ref, vexpected)?)?;
        line_direction(ratios).ok_or(StepImportError::MalformedRecord {
            id: vec_id,
            expected: vexpected,
        })
    }

    /// An `EDGE_CURVE`'s (or curve set's) curve reference → the kernel
    /// carrier, exact. Covers the writer's four printers — `LINE`,
    /// `CIRCLE`, `ELLIPSE`, `B_SPLINE_CURVE_WITH_KNOTS` (simple
    /// non-rational form and the `RATIONAL_B_SPLINE_CURVE` complex
    /// instance) — plus the knots-implied `QUASI_UNIFORM_CURVE`
    /// sub-type ([`quasi_uniform_knots`]), which the writer never
    /// emits but I-DEAS-lineage translators do.
    fn curve(&self, from: u64, id: u64) -> Result<Curve3<f64>, StepImportError> {
        let instance = self.instance(from, id)?;
        if instance.records.len() > 1 {
            return self.rational_bspline(id, &instance.records);
        }
        let [(kw, args)] = instance.records.as_slice() else {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "a curve record",
            });
        };
        match kw.as_str() {
            "LINE" => {
                let expected = "LINE(name, #point, #vector)";
                let [_, point, vector] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let origin = self.point(id, as_ref(id, point, expected)?)?;
                let dir = self.vector_direction(id, as_ref(id, vector, expected)?)?;
                Ok(Curve3::Line(geom::Line { origin, dir }))
            }
            "CIRCLE" => {
                let expected = "CIRCLE(name, #placement, radius)";
                let [_, placement, radius] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let frame = self.placement(id, as_ref(id, placement, expected)?)?;
                Ok(Curve3::Circle(geom::Circle::new(
                    frame,
                    self.root_length(id, radius, expected, CIRCLE_RADIUS)?,
                )))
            }
            "ELLIPSE" => {
                let expected = "ELLIPSE(name, #placement, semi_axis_1, semi_axis_2)";
                let [_, placement, major, minor] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let frame = self.placement(id, as_ref(id, placement, expected)?)?;
                let (semi_u, semi_v) = (
                    self.root_length(id, major, expected, ELLIPSE_SEMI_AXIS)?,
                    self.root_length(id, minor, expected, ELLIPSE_SEMI_AXIS)?,
                );
                // Each semi-axis read apart from zero at the file's band
                // above (`positive_length`), on the placement's own frame.
                Ok(Curve3::Ellipse(geom::Ellipse::new(frame, semi_u, semi_v)))
            }
            "QUASI_UNIFORM_CURVE" => {
                let expected = "QUASI_UNIFORM_CURVE(name, degree, (points), form, \
                                closed, self_intersect)";
                let [_, degree, points, _, _, _] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let control = self.control_points(id, points, expected)?;
                let knots =
                    quasi_uniform_knots(id, as_usize(id, degree, expected)?, control.len())?;
                let weights = vec![1.0; control.len()];
                self.nurbs(id, knots, control, weights)
            }
            "B_SPLINE_CURVE_WITH_KNOTS" => {
                let expected = "B_SPLINE_CURVE_WITH_KNOTS(name, degree, (points), \
                                form, closed, self_intersect, (mults), (knots), spec)";
                let [_, degree, points, _, _, _, mults, knots, _] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                let control = self.control_points(id, points, expected)?;
                let weights = vec![1.0; control.len()];
                let knots = self.knot_vector(id, degree, mults, knots, control.len(), expected)?;
                self.nurbs(id, knots, control, weights)
            }
            other => Err(StepImportError::UnsupportedEntity {
                id,
                keyword: other.to_owned(),
            }),
        }
    }

    /// The `RATIONAL_B_SPLINE_CURVE` complex instance (weights ≠ 1):
    /// components in alphabetical order, the writer's emission —
    /// degree and control points on `B_SPLINE_CURVE`, knots on
    /// `B_SPLINE_CURVE_WITH_KNOTS`, weights on
    /// `RATIONAL_B_SPLINE_CURVE`.
    fn rational_bspline(
        &self,
        id: u64,
        records: &[Record],
    ) -> Result<Curve3<f64>, StepImportError> {
        let expected = "the RATIONAL_B_SPLINE_CURVE complex instance (BOUNDED_CURVE \
                        B_SPLINE_CURVE B_SPLINE_CURVE_WITH_KNOTS CURVE \
                        GEOMETRIC_REPRESENTATION_ITEM RATIONAL_B_SPLINE_CURVE \
                        REPRESENTATION_ITEM)";
        let mut base: Option<&[Value]> = None;
        let mut with_knots: Option<&[Value]> = None;
        let mut rational: Option<&[Value]> = None;
        for (kw, args) in records {
            match kw.as_str() {
                "B_SPLINE_CURVE" => base = Some(args),
                "B_SPLINE_CURVE_WITH_KNOTS" => with_knots = Some(args),
                "RATIONAL_B_SPLINE_CURVE" => rational = Some(args),
                "BOUNDED_CURVE"
                | "CURVE"
                | "GEOMETRIC_REPRESENTATION_ITEM"
                | "REPRESENTATION_ITEM" => {}
                other => {
                    return Err(StepImportError::UnsupportedEntity {
                        id,
                        keyword: format!("complex-instance component {other}"),
                    });
                }
            }
        }
        let (Some(base), Some(wk), Some(rational)) = (base, with_knots, rational) else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [degree, points, _, _, _] = base else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [mults, knots, _] = wk else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let [weight_list] = rational else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let control = self.control_points(id, points, expected)?;
        let mut weights = Vec::new();
        for w in as_list(id, weight_list, expected)? {
            weights.push(as_real(id, w, expected)?);
        }
        let knots = self.knot_vector(id, degree, mults, knots, control.len(), expected)?;
        self.nurbs(id, knots, control, weights)
    }

    /// A control-point reference list → kernel points.
    fn control_points(
        &self,
        id: u64,
        points: &Value,
        expected: &'static str,
    ) -> Result<Vec<Point3<f64>>, StepImportError> {
        let mut out = Vec::new();
        for p in as_list(id, points, expected)? {
            out.push(self.point(id, as_ref(id, p, expected)?)?);
        }
        Ok(out)
    }

    /// The refusal text for a knot-multiplicity list that does not
    /// sum to the count ISO 10303-42 fixes ([`Within::knot_vector`]).
    const MULT_BUDGET: &'static str = "knot multiplicities summing to \
         control_points + degree + 1 — ISO 10303-42's count for a clamped \
         B-spline. A larger sum describes a different curve, and expanding \
         it before checking would let the file choose this reader's \
         allocation size";

    /// The `(multiplicities) / (knots)` pair → the kernel's flat
    /// clamped knot vector, exact (run-length decode is the inverse of
    /// the writer's exact-equality encode; no ε enters).
    ///
    /// # The multiplicity budget, checked BEFORE the expansion
    ///
    /// Run-length decoding means the FILE states how much memory this
    /// reader is about to allocate, and it is reachable from an
    /// ordinary `EDGE_CURVE`. `(2000000000, 2000000000)` asks for
    /// 16 GB, and the allocator's answer to that is `abort` — strictly
    /// worse than a panic, because no `catch_unwind` can see it, so
    /// the crate's own "every file comes back with a RESULT" row
    /// cannot catch the class at all. (Found by the M7-4 review's
    /// hostile-knot probe; the defect is older than this unit and is
    /// fixed here because this unit is what made the promise.)
    ///
    /// The bound is not an arbitrary cap. ISO 10303-42's
    /// `b_spline_curve_with_knots` fixes the total exactly: a clamped
    /// curve of degree `d` over `n` control points has `n + d + 1`
    /// knots, and that is the whole allocation. A file whose
    /// multiplicities sum to anything else is not describing this
    /// curve, whether it overshot by one or by two billion — so one
    /// typed refusal covers the honest malformation and the hostile
    /// one alike, and it is reached without allocating anything. The
    /// running sum is checked arithmetic, because the overflow is
    /// reachable too.
    fn knot_vector(
        &self,
        id: u64,
        degree: &Value,
        mults: &Value,
        knots: &Value,
        control_points: usize,
        expected: &'static str,
    ) -> Result<KnotVector, StepImportError> {
        let degree = as_usize(id, degree, expected)?;
        let mults = as_list(id, mults, expected)?;
        let values = as_list(id, knots, expected)?;
        if mults.len() != values.len() {
            return Err(StepImportError::MalformedRecord { id, expected });
        }
        // The degree is the file's number too, and it is in the budget:
        // a spline has more control points than its degree, and the
        // points are records the file holds, so this bounds the budget
        // by the file's own size.
        if control_points <= degree {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "a B-spline with more control points than its degree \
                           (fewer describe no spline of that degree)",
            });
        }
        let budget = control_points.saturating_add(degree).saturating_add(1);
        let mut total: usize = 0;
        for m in mults {
            total = match total.checked_add(as_usize(id, m, expected)?) {
                Some(t) if t <= budget => t,
                _ => {
                    return Err(StepImportError::MalformedRecord {
                        id,
                        expected: Self::MULT_BUDGET,
                    });
                }
            };
        }
        if total != budget {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: Self::MULT_BUDGET,
            });
        }
        let mut flat = Vec::with_capacity(total);
        for (m, v) in mults.iter().zip(values) {
            let m = as_usize(id, m, expected)?;
            let v = as_real(id, v, expected)?;
            flat.extend(std::iter::repeat_n(v, m));
        }
        KnotVector::clamped(flat, degree).map_err(|_| StepImportError::MalformedRecord {
            id,
            expected: "a clamped knot vector (degree+1 end multiplicities, \
                       nondecreasing interior knots, each within half the largest \
                       finite number)",
        })
    }

    /// A validated kernel NURBS carrier from exact components — and
    /// the **D7 stage-1 CURVE recognition site** (#327).
    ///
    /// Every NURBS carrier the file states passes through here (the
    /// `B_SPLINE_CURVE_WITH_KNOTS` arm, the `QUASI_UNIFORM_CURVE` arm,
    /// and the `RATIONAL_B_SPLINE_CURVE` complex), and each is tested
    /// for promotion to an analytic kind exactly as every NURBS
    /// SURFACE is tested at [`Self::face`]: on the WHOLE carrier, before
    /// the C⁰-knot split or any edge reads it, so every edge's printed
    /// carrier is the promoted curve where it certifies, and an edge's
    /// trim is read against the range it covers ([`Self::edge`]). The
    /// build reads the printed carrier as evidence for the edge's
    /// description, not as its carrier: each edge is built from its
    /// description and the printed carrier read on it (`on_built::printed_on`:
    /// certified by locus for every pair of kinds), so no build reader
    /// chooses its arm by the promoted kind. Where the build carries the edge on a wall's own column
    /// (`build::column_match`), the body holds that spline, and the
    /// curve's promotion record is dropped from the ledger.
    ///
    /// The promotion is read as a HINT by the passes that run before any
    /// description is chosen, because each moves topology the selection
    /// then reads: the C⁰-knot split (`crate::knot_split`; `[ev]` PR 6014,
    /// promotion first, then the exact split), the seamless band's rim
    /// re-mint and its rim classifier (`crate::normalize`), and the
    /// singularity pass's cut of a line or circle (`normalize::singularity`).
    ///
    /// Promotion is verified-not-trusted ([`crate::recognize_curve`]):
    /// it fires iff the locus and coverage certificates hold at ε_in,
    /// the file's own form flag is never consulted, and a carrier that
    /// certifies nowhere stays NURBS silently. It is reported as data
    /// through [`crate::CurvePromotion`].
    fn nurbs(
        &self,
        id: u64,
        knots: KnotVector,
        control: Vec<Point3<f64>>,
        weights: Vec<f64>,
    ) -> Result<Curve3<f64>, StepImportError> {
        NurbsCurve3::new(knots, control, weights)
            .map(
                |payload| match recognize_curve::recognize(&payload, self.budget()) {
                    recognize_curve::CurveRecognition::Promoted {
                        curve,
                        residual,
                        kind,
                        covers,
                    } => {
                        if let Some(covers) = covers {
                            self.kept.partial_promotions.borrow_mut().insert(id, covers);
                        }
                        // One record for a curve that two parts read as one
                        // kind, its residual the larger of theirs.
                        let mut promotions = self.curve_promotions.borrow_mut();
                        let of = (id, kind);
                        if promotions.get(&of).is_none_or(|p| p.residual < residual) {
                            promotions.insert(
                                of,
                                CurvePromotion {
                                    curve: id,
                                    kind,
                                    residual,
                                },
                            );
                        }
                        curve
                    }
                    // Both non-promoting outcomes stay NURBS. The
                    // ill-conditioned one has no escalation site for
                    // curves (recognizer docs): no gate needs a curve
                    // promotion in order to import at all, so the honest
                    // answer is the same one a refuted carrier gets.
                    recognize_curve::CurveRecognition::StaysNurbs
                    | recognize_curve::CurveRecognition::IllConditioned { .. } => {
                        Curve3::Nurbs(std::sync::Arc::new(payload))
                    }
                },
            )
            .map_err(|_| StepImportError::MalformedRecord {
                id,
                expected: "a structurally valid B-spline (control/weight/knot counts \
                           consistent, weights positive)",
            })
    }

    /// `VERTEX_POINT('', #point)` → the vertex position.
    fn vertex(&self, from: u64, id: u64) -> Result<Point3<f64>, StepImportError> {
        let args = self.simple(from, id, "VERTEX_POINT")?;
        let expected = "VERTEX_POINT(name, #point)";
        let [_, point] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        self.point(id, as_ref(id, point, expected)?)
    }

    /// **Whether an extruded conic's file normal points at its axis**. ISO
    /// 10303-42's `surface_of_linear_extrusion` has the normal `C′ × V`,
    /// away from the axis exactly where the conic winds the vector's own
    /// way round; the kernel's cylinder of either kind has it away from the
    /// axis always. `false` for every other surface, whose chart is the
    /// file's.
    fn swept_against(&self, from: u64, id: u64) -> Result<bool, StepImportError> {
        let instance = self.instance(from, id)?;
        let [(kw, args)] = instance.records.as_slice() else {
            return Ok(false);
        };
        let ("SURFACE_OF_LINEAR_EXTRUSION", [_, Value::Ref(swept), Value::Ref(vector)]) =
            (kw.as_str(), args.as_slice())
        else {
            return Ok(false);
        };
        let swept = self.curve(id, *swept)?;
        let along = self.vector_direction(id, *vector)?;
        // The surface was read, so the vector is decided out of the
        // conic's plane and this sign is clear of zero.
        Ok(swept
            .conic()
            .is_some_and(|conic| conic.axis().dot(along.get()) < 0.0))
    }

    /// Surface entity `surface_id` as interpretation reads it, cited by
    /// face `face`: read and tested for promotion the first time a face
    /// cites it, the same reading answered to every later one.
    fn interpreted(&self, face: u64, surface_id: u64) -> Result<Interpreted, StepImportError> {
        if let Some(known) = self.kept.interpreted.borrow().get(&surface_id) {
            return Ok(known.clone());
        }
        let mut surface = self.surface(face, surface_id)?;
        // **A net side read one point at the file's band is made that
        // point** (`[import]` healing), before recognition reads the
        // patch's collapsed side as its pole.
        let mut healed = Vec::new();
        if let Surface::Nurbs(ref patch) = surface
            && let Some((made_one, sides)) =
                recognize::heal_collapsed_sides(patch.as_ref(), self.budget())
                    .map_err(|refusal| self.budget().refused(face, refusal))?
        {
            healed = sides.into_iter().map(|(_, moved_by)| moved_by).collect();
            surface = Surface::Nurbs(std::sync::Arc::new(made_one));
        }
        let mut read = Interpreted {
            opposed: self.swept_against(face, surface_id)?,
            surface,
            healed: healed.clone(),
            promoted: None,
            spline: None,
        };
        if let Surface::Nurbs(ref patch) = read.surface {
            match recognize::recognize(patch.as_ref(), self.budget()) {
                recognize::Recognition::Promoted {
                    surface: promoted,
                    residual,
                    kind,
                } => {
                    let flipped = recognize::chart_flipped(patch.as_ref(), &promoted);
                    read = Interpreted {
                        surface: promoted,
                        opposed: false,
                        healed,
                        promoted: Some((kind, residual, flipped)),
                        spline: Some(read.surface),
                    };
                }
                recognize::Recognition::StaysNurbs
                | recognize::Recognition::IllConditioned { .. } => {}
            }
        }
        self.kept
            .interpreted
            .borrow_mut()
            .insert(surface_id, read.clone());
        Ok(read)
    }

    /// Whether an edge of a face citing `surface_id` runs past a period of
    /// `kind` ([`Citing`]). The faces' edges are read into the shell's own
    /// tables, where each face finds them; one that refuses is passed over
    /// here, and refuses again when its face is read.
    fn runs_past(
        &self,
        surface_id: u64,
        kind: &Surface<f64>,
        citing: &mut Citing,
        (edges, vertices): (
            &mut BTreeMap<u64, EdgeSpec>,
            &mut BTreeMap<u64, Point3<f64>>,
        ),
    ) -> bool {
        if let Some(&known) = citing.past.get(&surface_id) {
            return known;
        }
        let mut bounds = Vec::new();
        for &face in citing.faces.get(&surface_id).into_iter().flatten() {
            let stated = self.simple(face, face, "ADVANCED_FACE");
            let Ok([_, Value::List(refs), ..]) = stated else {
                continue;
            };
            bounds.extend(refs.iter().filter_map(|r| {
                let id = as_ref(face, r, "a bound").ok()?;
                self.bound(face, id, edges, vertices, citing).ok()
            }));
        }
        let mut asked = std::collections::BTreeSet::new();
        let past = bounds.iter().flat_map(|b| &b.uses).any(|u| {
            asked.insert(u.edge)
                && edges.get(&u.edge).is_some_and(|e| {
                    let trim = self.taken(u.edge, e, vertices);
                    recognize::runs_past_a_period(kind, &e.carrier, trim, self.budget())
                })
        });
        citing.past.insert(surface_id, past);
        past
    }

    /// The surfaces of the shell's faces that edge `id` bounds. One that does not
    /// read is passed over, and refuses when its face is read. A promoted one is
    /// its analytic kind, which holds the patch, unless nothing measures a point
    /// from it.
    fn walls_of(&self, id: u64, citing: &Citing) -> Vec<Surface<f64>> {
        let refs = |value: &Value| -> Vec<u64> {
            let Value::List(items) = value else {
                return Vec::new();
            };
            items
                .iter()
                .filter_map(|r| as_ref(id, r, "an entity").ok())
                .collect()
        };
        let bounds = |face: u64| match self.simple(face, face, "ADVANCED_FACE") {
            Ok([_, bounds, ..]) => refs(bounds),
            _ => Vec::new(),
        };
        let uses = |bound: u64| {
            let [(_, args)] = self.instance(bound, bound).ok()?.records.as_slice() else {
                return None;
            };
            let around = as_ref(bound, args.get(1)?, "a loop").ok()?;
            let [_, uses] = self.simple(bound, around, "EDGE_LOOP").ok()? else {
                return None;
            };
            Some(refs(uses))
        };
        let of = |oriented: u64| match self.simple(oriented, oriented, "ORIENTED_EDGE") {
            Ok([_, _, _, edge, _]) => as_ref(oriented, edge, "an edge").ok(),
            _ => None,
        };
        let bounded = |&face: &u64| {
            let mut uses = bounds(face).into_iter().filter_map(uses).flatten();
            uses.any(|oriented| of(oriented) == Some(id))
        };
        citing
            .faces
            .iter()
            .filter_map(|(&surface, faces)| {
                let face = *faces.iter().find(|face| bounded(face))?;
                let read = self.interpreted(face, surface).ok()?;
                let measured =
                    geom_brep::curve_face::carrier_distance::foot(&read.surface, Point3::origin());
                Some(match (measured, read.spline) {
                    (None, Some(spline)) => spline,
                    _ => read.surface,
                })
            })
            .collect()
    }

    /// The stretch of its carrier that edge `id` runs over once, which is a part
    /// of a spline that it is trimmed out of ([`geometry::spline_trim`]).
    fn taken(&self, id: u64, e: &EdgeSpec, vertices: &BTreeMap<u64, Point3<f64>>) -> (f64, f64) {
        let ends = vertices.get(&e.start).zip(vertices.get(&e.end));
        let once = match (&e.carrier, ends) {
            (Curve3::Nurbs(n), Some((&start, &end))) => {
                let ends = [(e.start, start), (e.end, end)];
                // Where the walls chose its run, that is what it was read at.
                let read = geometry::spline_trim(id, n, ends, &|_| false, self.budget());
                read.ok().map(|covered| covered.once)
            }
            _ => None,
        };
        once.unwrap_or((e.t0, e.t1))
    }

    /// One `ADVANCED_FACE`, its bounds and their loops, accumulating
    /// shared vertices/edges into the shell tables.
    ///
    /// Answers a **list** of faces: normally one, but a closed face
    /// with no edges (a whole sphere under a `VERTEX_LOOP`) is not
    /// representable as one kernel face and adopts as the kernel's own
    /// canonical splitting, reported as data
    /// ([`crate::StructureNormalization`]).
    ///
    /// Outerness (M7-2 Leg B): `FACE_OUTER_BOUND` is honored where the
    /// file states it and cross-checked against the geometric
    /// inference; where the file states only `FACE_BOUND`s — every
    /// FreeCAD face — outerness is inferred ([`crate::chart`]) with a
    /// single bound outer by definition.
    fn face(
        &self,
        from: u64,
        id: u64,
        (edges, vertices, made): Cells<'_>,
        surfaces: &mut BTreeMap<u64, SurfaceRecord>,
        citing: &mut Citing,
    ) -> Result<Vec<FaceSpec>, StepImportError> {
        let args = self.simple(from, id, "ADVANCED_FACE")?;
        let expected = "ADVANCED_FACE(name, (bounds), #surface, same_sense)";
        let [_, bounds, surface_ref, same_sense] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let surface_id = as_ref(id, surface_ref, expected)?;
        let mut read = self.interpreted(id, surface_id)?;
        let mut past = None;
        if let Some(spline) = read.spline.take()
            && self.runs_past(surface_id, &read.surface, citing, (edges, vertices))
        {
            read.surface = spline;
            past = read.promoted.take().map(|(kind, ..)| kind);
        }
        let Interpreted {
            surface,
            opposed,
            healed,
            promoted,
            spline: _,
        } = read;
        let mut sense = as_bool(id, same_sense, expected)?;
        let mut bound_specs = Vec::new();
        for bound in as_list(id, bounds, expected)? {
            let bound_id = as_ref(id, bound, expected)?;
            bound_specs.push(self.bound(id, bound_id, edges, vertices, citing)?);
        }
        if bound_specs.is_empty() {
            return Err(StepImportError::Topology {
                id,
                what: "an ADVANCED_FACE with no bounds",
            });
        }
        // **D7 stage-1 surface recognition (ruling #256).** Every NURBS
        // surface is tested for promotion HERE — at the face, before
        // the multi-bound gate below, which is exactly the gate a
        // promoted plane's trim rings must reach as a Plane (a
        // normalize-level pass would be too late; the refusal fires in
        // this function). Promotion is verified-not-trusted: it fires
        // iff the recognizer's residual certifies at ε_in, and a patch
        // that certifies nowhere stays NURBS silently — the state
        // whose import behavior this crate already documents. The
        // promotion is reported through the normalizations channel
        // (census identity; the recorded residual bounds the motion),
        // and the face's `same_sense` composes with the chart
        // orientation so the promoted chart means what the NURBS chart
        // meant. The surface entity is read once ([`Self::interpreted`]),
        // so every face citing it wears one record, and what reading it
        // did (a net side made one point, a promotion) is reported once,
        // against the first face citing it.
        if opposed || matches!(promoted, Some((_, _, true))) {
            sense = !sense;
        }
        let moved = promoted.is_some_and(|(_, residual, _)| self.budget().moves(residual));
        let first = |reported: &std::cell::RefCell<std::collections::BTreeSet<u64>>| {
            reported.borrow_mut().insert(surface_id)
        };
        let healings = first(&self.kept.healings_reported).then_some(healed);
        let promotion = promoted.filter(|_| first(&self.kept.promotions_reported));
        let census = bounds_census(&bound_specs, edges);
        let healings = healings
            .into_iter()
            .flatten()
            .map(|moved_by| NormalizationKind::CollapsedSideMadeOne { moved_by });
        let promotion = promotion
            .map(|(kind, residual, _)| NormalizationKind::SurfacePromotion { to: kind, residual });
        for kind in healings.chain(promotion) {
            self.normalizations
                .borrow_mut()
                .push(StructureNormalization {
                    face: id,
                    kind,
                    file_census: census,
                    kernel_census: census,
                });
        }
        if let std::collections::btree_map::Entry::Vacant(slot) = surfaces.entry(surface_id) {
            let position = self.instance(id, surface_id)?.position;
            slot.insert(SurfaceRecord {
                surface: surface.clone(),
                position,
                healed: moved,
            });
        }
        // The edge-free closed face: one VERTEX_LOOP and nothing else.
        if bound_specs.iter().any(|b| b.vertex_loop.is_some()) {
            return self.edge_free_face(
                id,
                (surface_id, surface),
                sense,
                &bound_specs,
                (edges, vertices, made),
            );
        }

        // **Several bounds on a curved face.** Which one is outer is read
        // off how each winds the surface's period ([`curved_bounds`]).
        let curved = surface.kind() != geom::SurfaceKind::Plane;
        let bounds = if bound_specs.len() > 1 && curved {
            // One whose promotion its own edges rule out is said to be that.
            if let Some(kind) = past {
                return Err(StepImportError::Topology {
                    id,
                    what: goes_round_again(kind),
                });
            }
            curved_bounds(&surface, &bound_specs, edges, self.budget().band())
                .map_err(|what| StepImportError::Topology { id, what })?
        } else {
            CurvedBounds::Nested
        };
        // A torus's one bound with a seam in it is no ring.
        if let [only] = bound_specs.as_slice()
            && curved
            && (1..only.uses.len())
                .all(|i| only.uses[..i].iter().all(|u| u.edge != only.uses[i].edge))
            && chart::outside_the_ring(
                &surface,
                sense,
                &ring_samples(&only.uses, edges)?,
                self.budget(),
            )
        {
            return Err(chart::OuternessRefusal::RoundTheTorus.refused(
                id,
                &[only.id],
                self.budget(),
            ));
        }
        let outer = match bounds {
            CurvedBounds::Nested => CurvedBounds::Outer(self.outer_bound_index(
                id,
                &surface,
                &bound_specs,
                (edges, vertices),
            )?),
            decided => decided,
        };
        let role = |i: usize| match outer {
            CurvedBounds::Outer(at) if i == at => BoundRole::Outer,
            CurvedBounds::Band(rims) if rims.contains(&i) => BoundRole::Rim,
            _ => BoundRole::Ring,
        };
        // A bound the file states outer is no ring where the bounds' winding
        // says which is. On a sphere it says no such thing: any bound of a
        // face there may be stated outer, and which winds is the placement's.
        if !matches!(
            (bounds, &surface),
            (CurvedBounds::Nested, _) | (_, Surface::Sphere { .. })
        ) {
            let stated = |ring: bool| {
                bound_specs
                    .iter()
                    .enumerate()
                    .any(|(i, b)| b.stated_outer && (role(i) == BoundRole::Ring) == ring)
            };
            if stated(true) && !stated(false) {
                let what = match outer {
                    CurvedBounds::Band(_) => {
                        "a seamless periodic band whose stated FACE_OUTER_BOUND is an \
                         interior ring and neither of its rims: the file contradicts itself"
                    }
                    _ => {
                        "a curved ADVANCED_FACE whose stated FACE_OUTER_BOUND is an interior \
                         ring, beside a bound that goes round the surface's axis: the file \
                         contradicts itself"
                    }
                };
                return Err(StepImportError::Topology { id, what });
            }
        }
        // A body is measured before it is given back, so a wall that no rule
        // measures once a second bound trims it is refused here, and not when
        // the whole body has been built. It is asked after the bounds are
        // read: a file that contradicts itself is told so first, and a wall
        // gone round is told to be stated in parts, which a rule may measure.
        if let Surface::Nurbs(wall) = &surface
            && bound_specs.len() > 1
            && !geom_brep::props::quad::trimmed_lane_reads(wall)
        {
            return Err(StepImportError::NotYetSupported {
                entity: crate::BuiltEntity::Face,
                id,
                what: format!(
                    "the area and the volume of a face with more than one bound on a spline \
                     surface of degree {} in its second parameter",
                    wall.knot_values_v().degree()
                ),
                lane: UNMEASURED_LANE,
                file: geom_core::FileCoincidence::new(self.budget().band().zero()),
            });
        }
        // The outer bound, or a band's rims, lead.
        let mut loops: Vec<LoopSpec> = bound_specs
            .into_iter()
            .enumerate()
            .map(|(i, b)| LoopSpec {
                role: role(i),
                uses: b.uses,
            })
            .collect();
        match outer {
            CurvedBounds::Band(_) => loops.sort_by_key(|l| l.role == BoundRole::Ring),
            CurvedBounds::Outer(at) => loops.swap(0, at),
            CurvedBounds::Nested => {}
        }
        Ok(vec![FaceSpec {
            id,
            record: surface_id,
            sense,
            loops,
        }])
    }

    /// Which bound is outer (module docs' Leg B rule; the inference
    /// itself is [`crate::chart::infer_outer`]).
    fn outer_bound_index(
        &self,
        id: u64,
        surface: &Surface<f64>,
        bounds: &[BoundSpec],
        (edges, vertices): (&BTreeMap<u64, EdgeSpec>, &BTreeMap<u64, Point3<f64>>),
    ) -> Result<usize, StepImportError> {
        let stated: Vec<usize> = bounds
            .iter()
            .enumerate()
            .filter_map(|(i, b)| b.stated_outer.then_some(i))
            .collect();
        // A single bound is outer BY DEFINITION: there is nothing for
        // it to be inside of. Stated, because it is a definition and
        // not a measurement. (Several bounds all stated outer on a
        // ONE-bound face is not reachable — the list has one entry.)
        if bounds.len() == 1 {
            return Ok(0);
        }
        let ids: Vec<u64> = bounds.iter().map(|b| b.id).collect();
        let rings: Vec<chart::Ring> = bounds
            .iter()
            .map(|b| ring_samples(&b.uses, edges))
            .collect::<Result<_, _>>()?;
        let mut inferred = chart::infer_outer(surface, &rings, self.budget());
        // **A cone's chart has no azimuth at the apex**, and a bound through
        // it or close by it is read along the axis instead. Where that does
        // not answer either, what the chart said of the bounds stands; and so
        // does the one bound that the file states outer, which only another
        // found to be outer contradicts.
        if let Some(along) = chart::AlongTheAxis::of(surface)
            && inferred.as_ref().is_err_and(|e| !e.decided())
        {
            let taken = |id, e: &EdgeSpec| self.taken(id, e, vertices);
            let fine = |along: Option<&chart::AlongTheAxis>| -> Result<Vec<_>, _> {
                let ring = |b: &BoundSpec| {
                    sampled(&b.uses, edges, (PER_EDGE_ALONG_THE_AXIS, along), taken)
                };
                bounds.iter().map(ring).collect()
            };
            let (rings, seen) = (fine(None)?, fine(Some(&along))?);
            match chart::outer_along_the_axis(surface, (&rings, &seen), self.budget()) {
                Err(refusal) if stated.len() == 1 || !refusal.decided() => {}
                read => inferred = read,
            }
        }
        // **On a sphere no bound is outer by the geometry**: each has a disc
        // on either side, so a file may state any, or none, and which one
        // the kernel's face leads with is the import's to choose. The one
        // that holds the rest in the chart leads where one does.
        if matches!(surface, Surface::Sphere { .. }) {
            return match inferred {
                Ok(read) => Ok(read.outer),
                Err(refusal @ chart::OuternessRefusal::OrientationContradicts) => {
                    Err(refusal.refused(id, &ids, self.budget()))
                }
                Err(_) => Ok(stated.first().copied().unwrap_or(0)),
            };
        }
        // **Several stated outer bounds** are no statement of which is
        // outer (some writers mark every bound so): the geometry says,
        // and where it cannot, taking one of them would be a guess. A
        // geometry that rules each of them out is a contradiction.
        if stated.len() > 1 {
            return match inferred {
                Ok(read) if stated.contains(&read.outer) => Ok(read.outer),
                Ok(read) if stated.iter().all(|&s| read.ruled_out[s]) => {
                    Err(StepImportError::Topology {
                        id,
                        what: "an ADVANCED_FACE with several FACE_OUTER_BOUNDs, none of \
                               which is the bound its own geometry makes outer — the file \
                               contradicts itself",
                    })
                }
                Ok(_) => {
                    Err(chart::OuternessRefusal::BetweenSamples.refused(id, &ids, self.budget()))
                }
                Err(refusal) => Err(refusal.refused(id, &ids, self.budget())),
            };
        }
        match (stated.first().copied(), inferred) {
            // The kernel's own dialect: honored AND cross-checked. A
            // disagreement between what the file says and what its own
            // geometry says is a typed error, not a preference.
            (Some(s), Ok(read)) if !read.ruled_out[s] => Ok(s),
            (Some(_), Ok(_)) => Err(StepImportError::Topology {
                id,
                what: "an ADVANCED_FACE whose stated FACE_OUTER_BOUND is not the bound \
                       its own geometry makes outer — the file contradicts itself",
            }),
            (None, Ok(read)) => Ok(read.outer),
            // A stated outer bound stands where the inference cannot
            // answer: the file said it, and refusing there would narrow the
            // subset the kernel's own writer emits. One the geometry
            // decides against is a contradiction as above.
            (Some(s), Err(refusal)) if !refusal.decided() => Ok(s),
            (_, Err(refusal)) => Err(refusal.refused(id, &ids, self.budget())),
        }
    }

    /// **The edge-free closed face** (M7-2 Leg C): a whole sphere
    /// arrives as one `ADVANCED_FACE` whose only bound is a
    /// `VERTEX_LOOP` — Open CASCADE drops the seam and both degenerate
    /// pole edges on export, so the file states 1 face / 0 edges /
    /// 1 vertex.
    ///
    /// The kernel's half-edge structure has no such state: a face's
    /// boundary is a cycle of half-edges, and a closed face with none
    /// is not a body the Euler operators can reach. What IS fully
    /// determined is the **locus** — the sphere record explains every
    /// point of it — so the adoption is D7 stage-3 repair in its
    /// letter: the locus is adopted whole and only the boundary-graph
    /// tessellation is re-minted, as the kernel's own canonical
    /// splitting of a ball (the census a natively revolved sphere
    /// carries: 1 face / 1 edge / 2 vertices, a vertex at each pole and
    /// one wrap edge between them). The mapping is
    /// carried out on the import record as data
    /// ([`crate::StructureNormalization`]) — a reported normalization,
    /// never a silent one. Volume and validity are exact as always.
    ///
    /// The vertex loop's own point must lie ON the sphere within the
    /// interpretation budget; it is the file's one statement about this
    /// face's boundary, and a point elsewhere would mean the file is
    /// describing something the sphere record does not.
    fn edge_free_face(
        &self,
        id: u64,
        (record, surface): (u64, Surface<f64>),
        sense: bool,
        bounds: &[BoundSpec],
        (edges, vertices, made): Cells<'_>,
    ) -> Result<Vec<FaceSpec>, StepImportError> {
        let [bound] = bounds else {
            return Err(StepImportError::Topology {
                id,
                what: "an ADVANCED_FACE mixing a VERTEX_LOOP with other bounds — a \
                       vertex loop bounds a CLOSED face, which has no room for rings",
            });
        };
        let Some(vertex_id) = bound.vertex_loop else {
            return Err(StepImportError::Topology {
                id,
                what: "internal: an edge-free face without its vertex loop",
            });
        };
        let Surface::Sphere { frame, radius } = surface else {
            return Err(StepImportError::Topology {
                id,
                what: "an ADVANCED_FACE bounded by a VERTEX_LOOP on a surface that is \
                       not a sphere — the sphere is the one closed locus this kernel \
                       can re-tessellate from a single point, so anything else \
                       refuses rather than guessing a splitting",
            });
        };
        let (center, axis) = (frame.origin(), frame.axis_unit());
        // The file's one statement about this closed face's boundary
        // must lie on its surface, read at the file's band.
        let p = self.vertex(id, vertex_id)?;
        self.budget().agree_at(
            vertex_id,
            Reading::VertexLoopOnSphere,
            (p - center).norm() - radius.get(),
        )?;

        // The kernel's own ball: a vertex at each pole (v = ±π/2) and
        // one wrap edge between them, the surface's meridian at its
        // u_ref azimuth (`geom::pole_form`), starting AT the north pole
        // (angle 0) and reaching the south at angle π. The face's loop
        // walks it down and back up; a loop that is all wrap edge bounds
        // nothing, so the face is the whole sphere, its side the one its
        // `same_sense` names.
        let [(_, north), (_, south)] = geom_brep::chart_singularity::sphere_poles(
            geom::Line {
                origin: center,
                dir: axis,
            },
            radius.get(),
        );
        let (north, south) = (
            signed_zero::plus_zero_point(north),
            signed_zero::plus_zero_point(south),
        );
        let (nv, sv) = (self.mint_id(), self.mint_id());
        vertices.insert(nv, north);
        vertices.insert(sv, south);
        made.singular(nv, id, SingularPoint::North);
        made.singular(sv, id, SingularPoint::South);
        let meridian = self.mint_id();
        made.edge(meridian, MadeEdge::Meridian { face: id });
        let carrier = signed_zero::plus_zero_curve(geom::pole_form::sphere_meridian(
            center,
            radius.size(),
            axis,
            frame.u_ref_unit(),
        ));
        let (t0, t1) = geometry::endpoint_params(meridian, &carrier, north, south, false)?;
        edges.insert(
            meridian,
            EdgeSpec {
                start: nv,
                end: sv,
                carrier,
                t0,
                t1,
                // A minted edge: the importer states its own
                // start → end, so there is no sense to compose.
                reversed: false,
                curve: None,
            },
        );
        let faces = vec![FaceSpec {
            id,
            record,
            sense,
            loops: vec![LoopSpec {
                role: BoundRole::Outer,
                uses: vec![
                    EdgeUse {
                        edge: meridian,
                        forward: true,
                    },
                    EdgeUse {
                        edge: meridian,
                        forward: false,
                    },
                ],
            }],
        }];
        self.normalizations
            .borrow_mut()
            .push(StructureNormalization {
                face: id,
                kind: NormalizationKind::EdgeFreeSphere,
                file_census: FaceCensus {
                    faces: 1,
                    edges: 0,
                    vertices: 1,
                },
                kernel_census: FaceCensus {
                    faces: 1,
                    edges: 1,
                    vertices: 2,
                },
            });
        Ok(faces)
    }

    /// One `FACE_OUTER_BOUND` / `FACE_BOUND` and its loop.
    fn bound(
        &self,
        from: u64,
        id: u64,
        edges: &mut BTreeMap<u64, EdgeSpec>,
        vertices: &mut BTreeMap<u64, Point3<f64>>,
        citing: &Citing,
    ) -> Result<BoundSpec, StepImportError> {
        let instance = self.instance(from, id)?;
        let [(kw, args)] = instance.records.as_slice() else {
            return Err(StepImportError::WrongEntityType {
                id,
                expected: "FACE_OUTER_BOUND or FACE_BOUND",
                found: instance_name(&instance.records),
            });
        };
        let outer = match kw.as_str() {
            "FACE_OUTER_BOUND" => true,
            "FACE_BOUND" => false,
            other => {
                return Err(StepImportError::WrongEntityType {
                    id,
                    expected: "FACE_OUTER_BOUND or FACE_BOUND",
                    found: other.to_owned(),
                });
            }
        };
        let expected = "FACE_BOUND(name, #loop, orientation)";
        let [_, loop_ref, orientation] = args.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        // Orientation, HONORED (M7-2 Leg B): `.F.` means the bound
        // traverses its loop against the loop's own stated cycle, so
        // the loop is reversed — the sequence turned around AND every
        // oriented edge's direction flipped, which is exactly the
        // reversal of the cycle as a closed walk. It is composed into
        // the realized half-edge directions here, once, rather than
        // carried as a second flag the whole pipeline must remember.
        //
        // It is NOT redundant with the owning face's `same_sense`: the
        // measured corpus has 4 planar caps with face `.F.` and bound
        // `.T.` (cylinder/cone caps and a fillet-corner face), so the
        // two flags carry independent meaning and healing them into a
        // pair would silently reverse those four faces' material side.
        let forward_bound = as_bool(id, orientation, expected)?;
        let loop_id = as_ref(id, loop_ref, expected)?;
        // A VERTEX_LOOP bounds a closed face by a single point (the
        // whole-sphere case); it carries no edges at all.
        if let [(kw, vargs)] = self.instance(id, loop_id)?.records.as_slice()
            && kw == "VERTEX_LOOP"
        {
            let vexpected = "VERTEX_LOOP(name, #vertex)";
            let [_, vertex_ref] = vargs.as_slice() else {
                return Err(StepImportError::MalformedRecord {
                    id: loop_id,
                    expected: vexpected,
                });
            };
            let vid = as_ref(loop_id, vertex_ref, vexpected)?;
            // Read (so a malformed vertex refuses right here) but NOT
            // recorded: no edge uses it, and the shell tables hold only
            // vertices the assembled complex reaches.
            self.vertex(loop_id, vid)?;
            return Ok(BoundSpec {
                id,
                stated_outer: outer,
                uses: Vec::new(),
                vertex_loop: Some(vid),
            });
        }
        let largs = self.simple(id, loop_id, "EDGE_LOOP")?;
        let lexpected = "EDGE_LOOP(name, (oriented edges))";
        let [_, oriented] = largs else {
            return Err(StepImportError::MalformedRecord {
                id: loop_id,
                expected: lexpected,
            });
        };
        let mut uses = Vec::new();
        for oe in as_list(loop_id, oriented, lexpected)? {
            let oe_id = as_ref(loop_id, oe, lexpected)?;
            let oargs = self.simple(loop_id, oe_id, "ORIENTED_EDGE")?;
            let oexpected = "ORIENTED_EDGE(name, *, *, #edge_curve, orientation)";
            let [_, _, _, edge_ref, orientation] = oargs else {
                return Err(StepImportError::MalformedRecord {
                    id: oe_id,
                    expected: oexpected,
                });
            };
            let edge_id = as_ref(oe_id, edge_ref, oexpected)?;
            let forward = as_bool(oe_id, orientation, oexpected)?;
            let spec = match edges.entry(edge_id) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    slot.insert(self.edge(oe_id, edge_id, vertices, citing)?)
                }
                std::collections::btree_map::Entry::Occupied(entry) => entry.into_mut(),
            };
            // Leg E's composition: an `EDGE_CURVE` read from its other
            // end (`same_sense` `.F.`) flips what "forward" means for
            // every use of it. The two orientation statements — the
            // edge's and the use's — multiply, exactly once, here.
            let reversed = spec.reversed;
            uses.push(EdgeUse {
                edge: edge_id,
                forward: forward != reversed,
            });
        }
        if uses.is_empty() {
            return Err(StepImportError::Topology {
                id: loop_id,
                what: "an EDGE_LOOP with no oriented edges — an empty loop is a \
                       mid-construction state, not part of a finished solid",
            });
        }
        if !forward_bound {
            uses.reverse();
            for u in &mut uses {
                u.forward = !u.forward;
            }
        }
        Ok(BoundSpec {
            id,
            stated_outer: outer,
            uses,
            vertex_loop: None,
        })
    }

    /// One `EDGE_CURVE`: vertices, carrier, and the derived parameter
    /// interval.
    fn edge(
        &self,
        from: u64,
        id: u64,
        vertices: &mut BTreeMap<u64, Point3<f64>>,
        citing: &Citing,
    ) -> Result<EdgeSpec, StepImportError> {
        let args = self.simple(from, id, "EDGE_CURVE")?;
        let expected = "EDGE_CURVE(name, #start, #end, #curve, same_sense)";
        let [_, start_ref, end_ref, curve_ref, same_sense] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        // **`same_sense` .F. (M7-4 Leg E).** The flag says whether the
        // carrier's increasing parameter runs start → end. The kernel's
        // `he_plus` always does, so a `.F.` edge is the SAME edge read
        // from the other end, and that is how it is taken: the two
        // vertices swap, the derived interval comes out `t0 < t1` on
        // the carrier exactly as stated, and the reversal rides on the
        // spec for every `ORIENTED_EDGE` that uses this edge to compose
        // into its own orientation flag.
        //
        // What this deliberately does NOT do is reverse the carrier.
        // Negating a line's direction or flipping a circle's frame
        // would move bits the file printed, break the export fixed
        // point, and put a curve in the body that no record states.
        // Composing into the half-edge direction moves nothing — it is
        // bookkeeping about traversal, which is where orientation lives
        // in a half-edge structure anyway.
        let same_sense = as_bool(id, same_sense, expected)?;
        let (start_ref, end_ref) = if same_sense {
            (start_ref, end_ref)
        } else {
            (end_ref, start_ref)
        };
        let start = as_ref(id, start_ref, expected)?;
        let end = as_ref(id, end_ref, expected)?;
        // The entry that resolves a vertex also yields its point, so
        // no second lookup re-answers a presence this arm just proved.
        let mut resolve_point = |v: u64| -> Result<Point3<f64>, StepImportError> {
            Ok(match vertices.entry(v) {
                std::collections::btree_map::Entry::Vacant(slot) => {
                    *slot.insert(self.vertex(id, v)?)
                }
                std::collections::btree_map::Entry::Occupied(entry) => *entry.get(),
            })
        };
        let p_start = resolve_point(start)?;
        let p_end = resolve_point(end)?;
        let curve_id = self.edge_curve_3d(id, as_ref(id, curve_ref, expected)?)?;
        let carrier = self.curve(id, curve_id)?;
        let (t0, t1) = match &carrier {
            Curve3::Nurbs(n) if start != end => {
                let walls = std::cell::OnceCell::new();
                let off_walls = |p| {
                    let walls = walls.get_or_init(|| self.walls_of(id, citing));
                    walls
                        .iter()
                        .any(|wall| geometry::off_wall(wall, p, self.budget()))
                };
                let ends = [(start, p_start), (end, p_end)];
                geometry::spline_trim(id, n, ends, &off_walls, self.budget())?.trim
            }
            _ => geometry::endpoint_params(id, &carrier, p_start, p_end, start == end)?,
        };
        // A carrier promoted from a spline that covers part of its
        // analytic curve: the edge's trim is the stated spline's only
        // where it lies inside what the spline covers, in order.
        let covers = self
            .kept
            .partial_promotions
            .borrow()
            .get(&curve_id)
            .copied();
        let (t0, t1) = match covers {
            Some(covers) => geometry::trim_within(id, &carrier, (t0, t1), covers, self.budget())?,
            None => (t0, t1),
        };
        Ok(EdgeSpec {
            start,
            end,
            carrier,
            t0,
            t1,
            reversed: !same_sense,
            curve: Some(curve_id),
        })
    }

    /// One solid record: a `MANIFOLD_SOLID_BREP` and its `CLOSED_SHELL`,
    /// or a `BREP_WITH_VOIDS`, its outer `CLOSED_SHELL` and its voids.
    ///
    /// A void is an `ORIENTED_CLOSED_SHELL`, which IS its
    /// `closed_shell_element` with every face reversed where its
    /// orientation is `.F.` (ISO 10303-42), the form `brep_with_voids`
    /// requires and every writer measured states. The orientation is
    /// honored either way, composed into the faces once
    /// ([`reverse_face`]); whether the shell then bounds a cavity in the
    /// outer shell's material is the at-rest gate's to decide, as for
    /// every other statement the file makes.
    fn solid(
        &self,
        id: u64,
        keyword: SolidKeyword,
        args: &[Value],
    ) -> Result<SolidRecord, StepImportError> {
        let (shell_ref, void_list, expected) = match (keyword, args) {
            (SolidKeyword::Manifold, [_, shell_ref]) => {
                (shell_ref, None, "MANIFOLD_SOLID_BREP(name, #closed_shell)")
            }
            (SolidKeyword::WithVoids, [_, shell_ref, voids]) => (
                shell_ref,
                Some(voids),
                "BREP_WITH_VOIDS(name, #closed_shell, (voids))",
            ),
            (SolidKeyword::Manifold, _) => {
                return Err(StepImportError::MalformedRecord {
                    id,
                    expected: "MANIFOLD_SOLID_BREP(name, #closed_shell)",
                });
            }
            (SolidKeyword::WithVoids, _) => {
                return Err(StepImportError::MalformedRecord {
                    id,
                    expected: "BREP_WITH_VOIDS(name, #closed_shell, (voids))",
                });
            }
        };
        let outer = self.shell(id, as_ref(id, shell_ref, expected)?, false)?;
        let mut voids = Vec::new();
        for void_ref in void_list.map_or(Ok(&[][..]), |list| as_list(id, list, expected))? {
            let void_id = as_ref(id, void_ref, expected)?;
            let vexpected = "ORIENTED_CLOSED_SHELL(name, *, #closed_shell, orientation)";
            let vargs = self.simple(id, void_id, "ORIENTED_CLOSED_SHELL")?;
            let [_, _, element, orientation] = vargs else {
                return Err(StepImportError::MalformedRecord {
                    id: void_id,
                    expected: vexpected,
                });
            };
            let reversed = !as_bool(void_id, orientation, vexpected)?;
            let element = as_ref(void_id, element, vexpected)?;
            voids.push(self.shell(void_id, element, reversed)?);
        }
        if keyword == SolidKeyword::WithVoids && voids.is_empty() {
            return Err(StepImportError::Topology {
                id,
                what: "a BREP_WITH_VOIDS with no voids (its void set is 1..*)",
            });
        }
        Ok(SolidRecord { id, outer, voids })
    }

    /// One `CLOSED_SHELL` as the solid `id` uses it, every face
    /// `reversed` where an `ORIENTED_CLOSED_SHELL` says so.
    fn shell(&self, id: u64, shell_id: u64, reversed: bool) -> Result<SolidSpec, StepImportError> {
        let sargs = self.simple(id, shell_id, "CLOSED_SHELL")?;
        let sexpected = "CLOSED_SHELL(name, (faces))";
        let [_, face_list] = sargs else {
            return Err(StepImportError::MalformedRecord {
                id: shell_id,
                expected: sexpected,
            });
        };
        let mut edges = BTreeMap::new();
        let mut vertices = BTreeMap::new();
        let mut surfaces = BTreeMap::new();
        let mut faces = Vec::new();
        let mut made = Made::past(self.first_minted);
        let mut citing = Citing::default();
        for face_ref in as_list(shell_id, face_list, sexpected)? {
            let face = as_ref(shell_id, face_ref, sexpected)?;
            if let Ok([_, _, surface, _]) = self.simple(shell_id, face, "ADVANCED_FACE")
                && let Ok(surface) = as_ref(face, surface, "a surface")
            {
                citing.faces.entry(surface).or_default().push(face);
            }
        }
        for face_ref in as_list(shell_id, face_list, sexpected)? {
            let face_id = as_ref(shell_id, face_ref, sexpected)?;
            faces.extend(self.face(
                shell_id,
                face_id,
                (&mut edges, &mut vertices, &mut made),
                &mut surfaces,
                &mut citing,
            )?);
        }
        if reversed {
            faces.iter_mut().for_each(reverse_face);
        }
        if faces.is_empty() {
            return Err(StepImportError::Topology {
                id: shell_id,
                what: "a CLOSED_SHELL with no faces",
            });
        }
        // Manifold precondition: every edge is used exactly twice,
        // once forward and once reversed (across all loops of the
        // shell). Anything else cannot assemble as a closed oriented
        // 2-manifold and refuses before any surgery starts.
        let mut counts: BTreeMap<u64, (usize, usize)> = BTreeMap::new();
        for face in &faces {
            for lp in &face.loops {
                for use_ in &lp.uses {
                    let entry = counts.entry(use_.edge).or_insert((0, 0));
                    if use_.forward {
                        entry.0 += 1;
                    } else {
                        entry.1 += 1;
                    }
                }
            }
        }
        for (edge_id, (fwd, rev)) in counts {
            if (fwd, rev) != (1, 1) {
                return Err(StepImportError::Topology {
                    id: edge_id,
                    what: "an EDGE_CURVE must be traversed exactly twice per shell, \
                           once each way (closed oriented 2-manifold); this one is not",
                });
            }
        }
        let mut solid = SolidSpec {
            id,
            faces,
            edges,
            vertices,
            surfaces,
            made,
        };
        // Two records the file's faces read as one locus become one,
        // before anything is built.
        crate::one_record::one_record(
            &mut solid,
            self.budget(),
            &mut self.normalizations.borrow_mut(),
        )?;
        // Each relation the file band reads Zero between two surfaces,
        // made exact by the snap catalogue.
        crate::snap::snap(
            &mut solid,
            self.budget(),
            self.tol,
            &mut self.normalizations.borrow_mut(),
        )?;
        // The reported structure normalizations for periodic faces the
        // kernel cannot represent as stated (Leg C).
        normalize::normalize_shell(
            &mut solid,
            self.budget(),
            &mut || self.mint_id(),
            &mut self.normalizations.borrow_mut(),
        )?;
        // A record a join or a split left unworn is no surface of the
        // shell.
        let worn: std::collections::BTreeSet<u64> = solid.faces.iter().map(|f| f.record).collect();
        solid.surfaces.retain(|id, _| worn.contains(id));
        Ok(solid)
    }

    /// A `GEOMETRIC_CURVE_SET`'s curves, in set order, each with the span
    /// of its carrier the file states.
    fn curve_set(
        &self,
        id: u64,
        args: &[Value],
    ) -> Result<Vec<crate::WireframeCurve>, StepImportError> {
        let expected = "GEOMETRIC_CURVE_SET(name, (elements))";
        let [_, elements] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        // A carrier promoted to an analytic curve it covers part of
        // carries that part: the bare curve would claim an extent the
        // file did not state.
        let mut curves = Vec::new();
        for element in as_list(id, elements, expected)? {
            let curve_id = as_ref(id, element, expected)?;
            let carrier = self.curve(id, curve_id)?;
            let span = self
                .kept
                .partial_promotions
                .borrow()
                .get(&curve_id)
                .copied();
            curves.push(crate::WireframeCurve { carrier, span });
        }
        Ok(curves)
    }
}

/// `face` with its material side turned over: `same_sense` negated and
/// every bound walked the other way, which keeps each bound
/// counterclockwise about the reversed normal (outer) or clockwise
/// (rings) — the reversal a `.F.` orientation states.
fn reverse_face(face: &mut FaceSpec) {
    face.sense = !face.sense;
    for bound in &mut face.loops {
        bound.uses.reverse();
        for use_ in &mut bound.uses {
            use_.forward = !use_.forward;
        }
    }
}

/// The boundary-graph census a face's stated bounds contribute — the
/// identity census a surface promotion records on both sides of its
/// mapping (the promotion changes the surface DESCRIPTION, never the
/// tessellation). Distinct edges and distinct vertices over every
/// bound; a `VERTEX_LOOP` bound contributes its one vertex.
fn bounds_census(bounds: &[BoundSpec], edges: &BTreeMap<u64, EdgeSpec>) -> FaceCensus {
    let mut edge_ids = std::collections::BTreeSet::new();
    let mut vertex_ids = std::collections::BTreeSet::new();
    for bound in bounds {
        if let Some(v) = bound.vertex_loop {
            vertex_ids.insert(v);
        }
        for u in &bound.uses {
            edge_ids.insert(u.edge);
            // A use's edge always resolves: `bound` inserts the edge's
            // spec into `edges` before it pushes the use, and the
            // resolver phase — which is where this census runs, at
            // face resolution, before any normalize-phase surgery —
            // never removes one. A census that skipped a use's
            // endpoints would understate the identity it exists to
            // certify, so the impossibility is asserted rather than
            // tolerated.
            let Some(spec) = edges.get(&u.edge) else {
                unreachable!("an EdgeUse's edge is inserted into `edges` before the use is built")
            };
            vertex_ids.insert(spec.start);
            vertex_ids.insert(spec.end);
        }
    }
    FaceCensus {
        faces: 1,
        edges: edge_ids.len(),
        vertices: vertex_ids.len(),
    }
}

/// The implied clamped knot vector of a `QUASI_UNIFORM_CURVE` /
/// `QUASI_UNIFORM_SURFACE` record, synthesized closed-form.
///
/// ISO 10303-42's `quasi_uniform_knots` states the SHAPE, not the
/// values: end knots at multiplicity `degree + 1`, interior knots at
/// multiplicity 1, evenly spaced. Any even spacing describes the same
/// locus up to an affine reparameterization (which nothing downstream
/// observes — parameter intervals are re-derived against the carrier,
/// pcurves are re-minted), so the synthesis fixes integer spacing
/// `0, 1, …, control_points − degree` as the canonical instance. No ε
/// enters: the knots are exact small integers.
fn quasi_uniform_knots(
    id: u64,
    degree: usize,
    control_points: usize,
) -> Result<KnotVector, StepImportError> {
    let expected = "a quasi-uniform B-spline with more control points than its \
                    degree (fewer describe no spline of that degree)";
    if control_points <= degree {
        return Err(StepImportError::MalformedRecord { id, expected });
    }
    let spans = control_points - degree;
    let mut flat = Vec::with_capacity(control_points + degree + 1);
    flat.extend(std::iter::repeat_n(0.0, degree + 1));
    for k in 1..spans {
        flat.push(k as f64);
    }
    flat.extend(std::iter::repeat_n(spans as f64, degree + 1));
    KnotVector::clamped(flat, degree).map_err(|_| StepImportError::MalformedRecord {
        id,
        expected: "a clamped knot vector synthesized from the quasi-uniform shape",
    })
}

/// A run of uses' samples, in traversal order: each edge's
/// carrier sampled over its own interval, the far endpoint left to the
/// next edge (the ring closes on itself). A spline carrier that runs far from
/// the straight side between two samples is sampled again between them.
pub(crate) fn ring_samples(
    uses: &[EdgeUse],
    edges: &BTreeMap<u64, EdgeSpec>,
) -> Result<chart::Ring, StepImportError> {
    /// Samples per edge. Enough that a full-circle edge's azimuth
    /// steps stay well inside the chart unwrapper's quarter-period
    /// window (τ/16 there), so a wrap is detected as a wrap.
    const PER_EDGE: usize = 16;
    sampled(uses, edges, (PER_EDGE, None), |_, e| (e.t0, e.t1))
}

/// Samples per edge of a cone's bound seen along its axis
/// ([`chart::outer_along_the_axis`]), where a rim is an arc: a full turn in
/// one edge stands off its polygon by 1e-4 of its radius.
const PER_EDGE_ALONG_THE_AXIS: usize = 256;

/// [`ring_samples`] at `per_edge` to an edge, each over its `span`, and more
/// where a side between two does not follow a spline ([`chart::Ring::followed`]):
/// the run itself, or as it is seen `along` a cone's axis.
fn sampled(
    uses: &[EdgeUse],
    edges: &BTreeMap<u64, EdgeSpec>,
    (per_edge, along): (usize, Option<&chart::AlongTheAxis>),
    span: impl Fn(u64, &EdgeSpec) -> (f64, f64),
) -> Result<chart::Ring, StepImportError> {
    /// How many times a side between two samples is halved.
    const HALVINGS: usize = 4;
    let mut ring = chart::Ring {
        points: Vec::with_capacity(uses.len() * per_edge),
        arcs: Vec::with_capacity(uses.len() * per_edge),
    };
    for use_ in uses {
        // The miss is impossible (`bound` inserts every use's edge), but
        // its surfacing stays a typed refusal — the conservative choice
        // for an internal invariant.
        let spec = edges.get(&use_.edge).ok_or(StepImportError::Topology {
            id: use_.edge,
            what: "internal: an edge use without a resolved edge",
        })?;
        let (t0, t1) = span(use_.edge, spec);
        // A spline is seen as the spline of its control points so seen.
        let spline = match (&spec.carrier, along) {
            (geom::Curve3::Nurbs(n), Some(along)) => {
                Some(std::sync::Arc::new(n.map_points(|p| along.point(p))))
            }
            (geom::Curve3::Nurbs(n), None) => Some(std::sync::Arc::clone(n)),
            _ => None,
        };
        let eval = |t: f64| match (&spline, along) {
            (Some(spline), _) => spline.eval(t),
            (None, Some(along)) => along.point(spec.carrier.eval(t)),
            (None, None) => spec.carrier.eval(t),
        };
        let at = |k: usize| {
            #[allow(clippy::cast_precision_loss)]
            let f = k as f64 / per_edge as f64;
            // Traversal order: the reversed use walks the interval
            // backwards, so the polygon is the loop's own cycle.
            let f = if use_.forward { f } else { 1.0 - f };
            t0 + (t1 - t0) * f
        };
        for k in 0..per_edge {
            // The sides still to walk, the next one last.
            let mut sides = vec![(at(k), at(k + 1), 0)];
            while let Some((a, b, halved)) = sides.pop() {
                let from = eval(a);
                let chord = from.distance(eval(b));
                let arc = match (&spline, &spec.carrier) {
                    (Some(n), _) => n.length_upper_bound(a, b),
                    // None longer than the run itself is seen.
                    (None, geom::Curve3::Periodic(n)) => n.length_upper_bound(a, b),
                    // A conic's sixteenth is followed by its side.
                    _ => chord,
                };
                if !chart::Ring::followed(chord, arc) && halved < HALVINGS {
                    let mid = geom::mid_param(a, b);
                    sides.push((mid, b, halved + 1));
                    sides.push((a, mid, halved + 1));
                    continue;
                }
                ring.points.push(from);
                ring.arcs.push(arc);
            }
        }
    }
    Ok(ring)
}

/// The lane that would measure a trimmed spline wall of high degree.
const UNMEASURED_LANE: &str = "the trimmed lane's composite inner rule \
    (`work/curve/trimmed-lane-inner-rule-has-no-composite-arm.md`)";

/// Why a face with several bounds is refused on a spline that lies on
/// `kind`, where an edge of it goes round further than the kind's chart.
fn goes_round_again(kind: recognize::PromotedKind) -> &'static str {
    use recognize::PromotedKind as K;
    macro_rules! of {
        ($kind:literal) => {
            concat!(
                "a face with more than one bound on a spline surface that lies on a ",
                $kind,
                ", where an edge of a face on that surface goes round it more than once: \
                 the surface is not read as the ",
                $kind,
                ", whose chart is one turn, and which bound is outer is not read on a \
                 spline that goes round again"
            )
        };
    }
    match kind {
        // A plane has no period to run past.
        K::Plane => of!("plane"),
        K::Cylinder => of!("cylinder"),
        K::Cone => of!("cone"),
        K::Sphere => of!("sphere"),
        K::Torus => of!("torus"),
    }
}

/// What a curved face's several bounds are to one another
/// ([`curved_bounds`]).
#[derive(Clone, Copy)]
enum CurvedBounds {
    /// None is known to go round the surface: the outer one holds the
    /// rest in the chart ([`crate::chart::infer_outer`]), or is the one
    /// the file states.
    Nested,
    /// This one is outer, whatever the containment.
    Outer(usize),
    /// A seamless periodic band: these two are its rims, in file order,
    /// and every other bound is a ring in it.
    Band([usize; 2]),
}

/// **How a curved face's bounds stand to one another**, read off how
/// often each winds the surface's azimuth. A bound is read as its chart
/// image: an edge walked out and straight back (a wrap edge to a pole or
/// an apex) winds nothing and is dropped.
///
/// - **None winds**: each bounds a region of the chart, and the outer
///   one holds the others. A bound that is wrap edges alone bounds
///   nothing, so no ring is inside it or it inside a ring; it carries
///   the poles the face holds, and is outer.
/// - **Two wind, opposite ways**: a full turn of the wall stated without
///   its seam. Its rims are not inside one another
///   ([`crate::normalize`] mints the seam that makes them one loop).
/// - **One winds**, on a sphere or a cone: the rim of a cap, whose face
///   runs to the pole or the apex. A ring's region of the chart cannot
///   hold a bound that goes all the way round, so the rim is outer.
///
/// Any other count bounds no region of the surface, and a bound that
/// winds a torus's tube, or a spline wall that closes on itself, has no
/// re-mint: each refuses. On a spline wall a bound that is wrap edges
/// alone is read as any other. A bound whose place in the chart is not read
/// ([`crate::chart::image`]), or whose samples are too sparse to
/// unwrap, reads no winding. Where no other winds it is left to
/// [`CurvedBounds::Nested`], which refuses it unless the file states one
/// outer bound; beside one that does, what the two bound is not read, and
/// the face refuses.
fn curved_bounds(
    surface: &Surface<f64>,
    bounds: &[BoundSpec],
    edges: &BTreeMap<u64, EdgeSpec>,
    band: geom_core::Band,
) -> Result<CurvedBounds, &'static str> {
    let spline = matches!(surface, Surface::Nurbs(_));
    let mut slits = Vec::new();
    let mut winding = Vec::new();
    let mut unread = false;
    for (i, bound) in bounds.iter().enumerate() {
        let kept = geom_brep::chart_image::without_reversals(&bound.uses, |a, b| {
            a.edge == b.edge && a.forward != b.forward
        });
        if kept.is_empty() && !spline {
            slits.push(i);
            continue;
        }
        let read = ring_samples(&kept, edges)
            .ok()
            .and_then(|ring| chart::image(surface, &ring, band).ok());
        match read.map(|image| image.winding) {
            Some((0, 0)) => {}
            Some(_) if spline => {
                return Err(
                    "a face with more than one bound on a spline wall that closes on itself, one \
                            of which goes all the way round it: a band or a cap of such a wall is \
                            not read. Recourse: state the wall in parts, none going all the way \
                            round",
                );
            }
            Some((u, 0)) if u.abs() == 1 => winding.push((i, u)),
            Some(_) => {
                return Err(
                    "a torus face with more than one bound, one of which goes round \
                            the tube: a band between two tube circles stated without a seam \
                            has no re-mint (only a band between two circles about the \
                            surface's axis has one)",
                );
            }
            None => unread = true,
        }
    }
    match (winding.as_slice(), slits.as_slice()) {
        ([], [slit]) if !unread => Ok(CurvedBounds::Outer(*slit)),
        ([], _) => Ok(CurvedBounds::Nested),
        ([(a, ua), (b, ub)], []) if ua * ub < 0 && !unread => Ok(CurvedBounds::Band([*a, *b])),
        ([(rim, _)], [])
            if !unread && matches!(surface, Surface::Cone(_) | Surface::Sphere { .. }) =>
        {
            Ok(CurvedBounds::Outer(*rim))
        }
        _ if unread => Err(
            "a curved ADVANCED_FACE with a bound that goes round the surface's axis \
                  beside one whose own winding is not read (it passes through a pole or an \
                  apex, leaves the surface, or its samples are too sparse to follow): which part of the \
                  surface the face covers is not decided. Recourse: state the wall with a \
                  seam edge",
        ),
        _ => Err(
            "a curved ADVANCED_FACE whose bounds go round the surface's axis in a \
                  way that bounds no one region: one bound goes round it alone on a \
                  cylinder or a torus, two go round it the same way, or more than two do",
        ),
    }
}

/// How deep a chain of `CONVERSION_BASED_UNIT`s may nest before the
/// resolver calls it pathological. One level is the whole wild corpus
/// (inch over millimetre, degree over radian); a few more cost
/// nothing; an unbounded walk over a file that defines a unit in terms
/// of itself would not terminate, and a cyclic file is malformed
/// rather than merely deep.
const CONVERSION_DEPTH_LIMIT: u32 = 8;

impl Resolver<'_> {
    /// One `CONVERSION_BASED_UNIT(name, #factor)` complex → its
    /// [`UnitKind`] (M7-4 Leg B).
    ///
    /// The factor is a `*_MEASURE_WITH_UNIT` naming a value and the
    /// base unit that value is stated in, and BOTH come from the file:
    /// `INCH` resolves as `25.4 × (whatever #17 is)`, so a file whose
    /// inch is declared over metres and one whose inch is declared
    /// over millimetres both import at their own arithmetic. Nothing
    /// here consults a table of unit names — the `'INCH'` label is
    /// documentation, and this resolver never reads it.
    fn conversion_unit(
        &self,
        id: u64,
        records: &[Record],
        args: &[Value],
        depth: u32,
    ) -> Result<UnitKind, StepImportError> {
        let found = || instance_name(records);
        if depth >= CONVERSION_DEPTH_LIMIT {
            return Err(StepImportError::UnsupportedUnit {
                id,
                found: format!(
                    "{} at the end of a {CONVERSION_DEPTH_LIMIT}-deep conversion chain \
                     (a unit defined in terms of itself has no factor)",
                    found()
                ),
            });
        }
        // The quantity the complex claims to be: its NAMED_UNIT
        // subtype component. Exactly one must be present — a complex
        // claiming to be both a length and an angle states no unit.
        let quantities: Vec<&str> = records
            .iter()
            .map(|(kw, _)| kw.as_str())
            .filter(|kw| {
                kw.ends_with("_UNIT") && *kw != "CONVERSION_BASED_UNIT" && *kw != "NAMED_UNIT"
            })
            .collect();
        let [declared] = quantities.as_slice() else {
            return Err(StepImportError::UnsupportedUnit { id, found: found() });
        };
        let [_, factor_ref] = args else {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "CONVERSION_BASED_UNIT(name, #conversion_factor)",
            });
        };
        let (value, base) = self.measure_with_unit(
            id,
            as_ref(
                id,
                factor_ref,
                "the conversion factor of a CONVERSION_BASED_UNIT",
            )?,
            depth,
        )?;
        units::conversion_kind(id, declared, value, base, found)
    }

    /// One `*_MEASURE_WITH_UNIT(MEASURE(value), #unit)` → the raw
    /// value and the unit it is stated in. This is the conversion
    /// expression a `CONVERSION_BASED_UNIT` points at; the measure's
    /// own keyword is not pinned here (the schema pairs it with the
    /// unit subtype, and [`units::conversion_kind`] checks that the
    /// resolved base agrees with the quantity claimed) — what IS
    /// pinned is that it is a measure with a unit at all.
    fn measure_with_unit(
        &self,
        from: u64,
        id: u64,
        depth: u32,
    ) -> Result<(f64, UnitKind), StepImportError> {
        let instance = self.instance(from, id)?;
        let expected = "a *_MEASURE_WITH_UNIT(MEASURE(value), #unit) conversion factor";
        let [(kw, args)] = instance.records.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        if !kw.ends_with("_MEASURE_WITH_UNIT") {
            return Err(StepImportError::WrongEntityType {
                id,
                expected,
                found: kw.clone(),
            });
        }
        let [Value::Typed(measure, inner), unit_ref] = args.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        if !measure.ends_with("_MEASURE") {
            return Err(StepImportError::MalformedRecord { id, expected });
        }
        let [value] = inner.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let base_id = as_ref(id, unit_ref, expected)?;
        let base = self.instance(id, base_id)?;
        let kind = check_unit(self, base_id, &base.records, depth + 1)?;
        Ok((as_real(id, value, expected)?, kind))
    }
}

/// Reads one unit component of the `GLOBAL_UNIT_ASSIGNED_CONTEXT` into
/// its [`UnitKind`]: an `SI_UNIT(prefix, name)` whose name is
/// `.METRE.` / `.RADIAN.` / `.STERADIAN.`, with a resolved
/// [`units`] prefix factor on lengths (M7-2 Leg A — `.MILLI.` is what
/// FreeCAD writes, and the prefix is table data, not a special case).
/// Parsed, not assumed (M7-1 spec Leg B) — anything else (a prefixed
/// angle, a mass) refuses typed.
///
/// **M7-4 Leg B** adds the wild's dominant form beside it: a
/// `CONVERSION_BASED_UNIT` resolves through the conversion expression
/// the FILE states ([`Resolver::conversion_unit`]), so an inch is
/// 25.4 of whatever base the file names and never 25.4 by assumption.
fn check_unit(
    r: &Resolver<'_>,
    id: u64,
    records: &[Record],
    depth: u32,
) -> Result<UnitKind, StepImportError> {
    for (kw, args) in records {
        if kw == "CONVERSION_BASED_UNIT" {
            return r.conversion_unit(id, records, args, depth);
        }
        if kw == "SI_UNIT" {
            let found = || instance_name(records);
            let [prefix, name] = args.as_slice() else {
                return Err(StepImportError::UnsupportedUnit { id, found: found() });
            };
            let prefix = match prefix {
                Value::Null => None,
                Value::Enum(p) => Some(p.as_str()),
                _ => return Err(StepImportError::UnsupportedUnit { id, found: found() }),
            };
            let Value::Enum(name) = name else {
                return Err(StepImportError::UnsupportedUnit { id, found: found() });
            };
            return units::si_unit_kind(id, prefix, name, found);
        }
    }
    Err(StepImportError::UnsupportedUnit {
        id,
        found: instance_name(records),
    })
}

/// The representation contexts the file's own **geometry roots** name
/// (M7-4 Leg B): for every representation that holds a
/// `MANIFOLD_SOLID_BREP` or a `GEOMETRIC_CURVE_SET`, its context
/// reference.
///
/// This runs before a single coordinate is read — it looks only at
/// keywords and reference slots — because the uncertainties those contexts
/// declare decide the band a coordinate is read at. It is deliberately narrower than "every
/// `GEOMETRIC_REPRESENTATION_CONTEXT` in the file": Open CASCADE emits
/// one dimensionless `GEOMETRIC_REPRESENTATION_CONTEXT(2)
/// PARAMETRIC_REPRESENTATION_CONTEXT()` per pcurve
/// `DEFINITIONAL_REPRESENTATION` (145 in one measured file), which
/// declares no length unit and needs none — it is a chart domain, not
/// model space — and translators leave whole unreferenced 3D contexts
/// behind. Neither states the solid's units, so neither is consulted.
///
/// An empty answer is not an error here: the shape pass owns the
/// "nothing to import" refusal and names the defect better.
fn content_roots(r: &Resolver<'_>, file: &StepFile) -> Result<ContentRoots, StepImportError> {
    let mut out = ContentRoots::default();
    for (&id, instance) in &file.data {
        let [(kw, args)] = instance.records.as_slice() else {
            continue;
        };
        if !kw.ends_with("SHAPE_REPRESENTATION") {
            continue;
        }
        let expected = "a shape representation (name, (items), #context)";
        let [_, items, context] = args.as_slice() else {
            continue;
        };
        let mut carries_content = false;
        for item in as_list(id, items, expected)? {
            let item_id = as_ref(id, item, expected)?;
            if let [(k, _)] = r.instance(id, item_id)?.records.as_slice()
                && (SolidKeyword::of(k).is_some() || k == "GEOMETRIC_CURVE_SET")
            {
                carries_content = true;
            }
        }
        if carries_content {
            let cid = as_ref(id, context, expected)?;
            let context = r.instance(id, cid)?;
            if !context
                .records
                .iter()
                .any(|(kw, _)| kw == "GEOMETRIC_REPRESENTATION_CONTEXT")
            {
                return Err(StepImportError::WrongEntityType {
                    id: cid,
                    expected: "a GEOMETRIC_REPRESENTATION_CONTEXT (the context a solid's \
                               coordinates are stated in)",
                    found: instance_name(&context.records),
                });
            }
            out.reps.insert(id, cid);
            out.contexts.insert(cid);
        }
    }
    Ok(out)
}

impl Resolver<'_> {
    /// One `ITEM_DEFINED_TRANSFORMATION(name, description,
    /// #placement_1, #placement_2)` as the rigid map carrying the
    /// first frame onto the second — `None` when the two frames are
    /// the identity of one another at ε_in (M7-4 Leg D).
    ///
    /// Each frame is minted from the file's fields by the standard's
    /// `build_axes`: the axis normalized as the third axis, the reference
    /// direction projected perpendicular to it and normalized as the
    /// first, and the second their cross product. The map is then the
    /// motion `B ∘ A⁻¹`, composed as motions, so it is rigid by
    /// construction and nothing re-derives that from its entries. A
    /// `ref_direction` parallel to the axis leaves no frame at all and
    /// refuses. Where the pair reads as the identity and moves some point
    /// of the session box, the snap is reported
    /// ([`NormalizationKind::PlacementSnappedToIdentity`]), and where the
    /// lists have the pair crosswise and both ways to read it are one at the
    /// file's band, how far apart they stand is
    /// ([`NormalizationKind::PlacementReadAsStated`]).
    ///
    /// **The pair straddles two representations** (ISO 10303-43): its first
    /// placement is an item of `rep`, the representation placed, and its
    /// second of `into`, the one holding it, so each is read in its own
    /// one's unit. Where the two units differ and a representation does not
    /// list its placement, nothing says which unit the placement is stated
    /// in, and the pair refuses.
    fn item_defined_transformation(
        &self,
        from: u64,
        id: u64,
        [rep, into]: [u64; 2],
        band: interpret::FileBand,
    ) -> Result<Option<geom_core::RigidMotion<f64>>, StepImportError> {
        // The schema's `transformation` SELECT also admits a
        // `functionally_defined_transformation` —
        // `CARTESIAN_TRANSFORMATION_OPERATOR_3D` and friends — and THAT
        // is where a file can state a mirror or a scale: an operator
        // carries a scale factor and three independent axes, so its
        // determinant is whatever the file wrote. A placement PAIR
        // cannot say either thing (see the determinant note below), so
        // this is the refusal Leg D's mirror clause actually lives in,
        // and it names the operator.
        let instance = self.instance(from, id)?;
        if !instance
            .records
            .iter()
            .any(|(kw, _)| kw == "ITEM_DEFINED_TRANSFORMATION")
        {
            return Err(StepImportError::Structure {
                id,
                what: "an assembly transformation stated as an operator rather than a \
                       pair of placements — an operator can carry a scale factor and a \
                       mirrored (determinant −1) axis triple, which change what the \
                       component IS rather than where it sits, and which way a mirrored \
                       solid's faces then point is the file's intent, not this reader's \
                       to guess",
            });
        }
        let args = self.simple(from, id, "ITEM_DEFINED_TRANSFORMATION")?;
        let expected = "ITEM_DEFINED_TRANSFORMATION(name, description, #placement_1, \
                        #placement_2)";
        let [_, _, from_ref, to_ref] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let refuse = |what: &'static str| StepImportError::Structure { id, what };
        let (placed, holder) = (
            self.representation(from, rep)?,
            self.representation(from, into)?,
        );
        let (one, two) = (
            as_ref(id, from_ref, expected)?,
            as_ref(id, to_ref, expected)?,
        );
        let listed = PairListed::of([&placed.items, &holder.items], [one, two]);
        if listed == PairListed::Neither
            && self.required_unit(placed.context, Quantity::Length)?
                != self.required_unit(holder.context, Quantity::Length)?
        {
            return Err(refuse(
                "an assembly transform between representations that state no one length unit, whose \
                 first placement is no item of the representation placed or whose second is \
                 no item of the one it is placed into — nothing says which unit that \
                 placement is stated in",
            ));
        }
        let motion = self.placed_pair(id, (rep, one), (into, two), band)?;
        // **The record and the lists say two things** where the lists have
        // the pair crosswise. The two are one motion where no point of the
        // session box, so no point of any part, is told apart between them
        // (equal frames, half a turn about one axis), and then nothing is in
        // doubt. Short of that the file has to say which it means. The choice
        // is reported where any point tells them apart.
        match listed {
            PairListed::Crosswise => {
                let other = self.placed_pair(id, (rep, two), (into, one), band)?;
                let apart = in_box_displacement(&motion.to_affine(), &other.to_affine());
                if band.read(Reading::PlacementReadings, apart) != interpret::Read::Zero {
                    return Err(StepImportError::PlacementsCrossed {
                        id,
                        first: one,
                        second: two,
                        placed: rep,
                        holder: into,
                    });
                }
                if apart != 0.0 {
                    self.report_placement(id, apart, |transform, moved_by| {
                        NormalizationKind::PlacementReadAsStated {
                            transform,
                            moved_by,
                        }
                    });
                }
            }
            PairListed::AsStated | PairListed::Neither => {}
        }
        let (identity, displacement) = as_identity(&motion, band);
        // The snap is reported where it moves any point.
        if identity && displacement != 0.0 {
            self.report_placement(id, displacement, |transform, moved_by| {
                NormalizationKind::PlacementSnappedToIdentity {
                    transform,
                    moved_by,
                }
            });
        }
        Ok((!identity).then_some(motion))
    }

    /// The motion that carries placement `one`, an item of representation
    /// `rep`, onto placement `two` of `into`, each read in its own one's
    /// unit. `id` states the pair.
    fn placed_pair(
        &self,
        id: u64,
        (rep, one): (u64, u64),
        (into, two): (u64, u64),
        band: interpret::FileBand,
    ) -> Result<geom_core::RigidMotion<f64>, StepImportError> {
        let ma = self.read_in(id, rep, band)?.placement_motion(id, one)?;
        let mb = self.read_in(id, into, band)?.placement_motion(id, two)?;
        // B ∘ A⁻¹, composed as motions: `A⁻¹` is `A`'s transpose, and
        // the product is `Affine3`'s own, bit for bit.
        ma.inverse()
            .and_then(|ai| mb.compose(ai))
            .map_err(|_| StepImportError::Structure {
                id,
                what: "an assembly transform whose composed origin is not a finite number — \
                       its placements stand too far from the origin to compose",
            })
    }
}

/// **Whether `motion` places anything** — a lane choice: the farthest a
/// point of the session box moves under it, read at the file's band. Zero
/// takes the identity (no motion), in band and apart the motion itself. With
/// it, that farthest move (metres).
fn as_identity(motion: &geom_core::RigidMotion<f64>, band: interpret::FileBand) -> (bool, f64) {
    let displacement = in_box_displacement(&motion.to_affine(), &Affine3::identity());
    let identity = band.read(Reading::PlacementIdentity, displacement) == interpret::Read::Zero;
    (identity, displacement)
}

/// How the two representations of an assembly transform list its pair of
/// placements, whose first belongs to the one placed and whose second to its
/// holder.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PairListed {
    /// Each lists its own. An origin that both list is each one's own.
    AsStated,
    /// Each lists the other's, and not each its own.
    Crosswise,
    /// A placement is in neither list, or one list has both.
    Neither,
}

impl PairListed {
    /// `items` are the lists of the representation placed and of its holder.
    fn of(
        [placed, holder]: [&std::collections::BTreeSet<u64>; 2],
        [first, second]: [u64; 2],
    ) -> Self {
        let fits = |a, b| placed.contains(a) && holder.contains(b);
        if fits(&first, &second) {
            Self::AsStated
        } else if fits(&second, &first) {
            Self::Crosswise
        } else {
            Self::Neither
        }
    }
}

/// A cylinder's radius, as an invalid root names it.
const CYLINDER_RADIUS: &str = "a cylinder's radius, which must be positive";
/// A sphere's radius, as an invalid root names it.
const SPHERE_RADIUS: &str = "a sphere's radius, which must be positive";
/// A torus's minor radius, as an invalid root names it.
const TORUS_MINOR_RADIUS: &str = "a torus's minor radius, which must be positive";
/// A torus's major radius, as an invalid root names it.
const TORUS_MAJOR_RADIUS: &str = "a torus's major radius, which must be positive";
/// A torus's major radius less its minor, as an invalid root names it.
const TORUS_RING: &str = "a torus's major radius less its minor radius, which must be \
                          positive: a ring torus (D3), since a spindle or horn torus is no \
                          surface the kernel builds";
/// A circle's radius, as an invalid root names it.
const CIRCLE_RADIUS: &str = "a circle's radius, which must be positive";
/// An ellipse's semi-axis, as an invalid root names it.
const ELLIPSE_SEMI_AXIS: &str = "an ellipse's semi-axis, which must be positive";

/// ISO 10303-42's `first_proj_axis` for an unset reference: the first
/// coordinate axis `axis` is not parallel to (`x̂`, or `ŷ` where `axis`
/// lies along `x̂`).
fn first_proj_axis(axis: Vec3<f64>) -> Vec3<f64> {
    if axis.y == 0.0 && axis.z == 0.0 {
        Vec3::new(0.0, 1.0, 0.0)
    } else {
        Vec3::new(1.0, 0.0, 0.0)
    }
}

/// **A line's direction from the file's ratio triple**, of any length:
/// decided to have one, on the least band.
/// `None` for a triple that names no direction.
fn line_direction(ratios: Vec3<f64>) -> Option<geom_core::UnitVec3<f64>> {
    geom_core::UnitVec3::new(ratios, Frame::LineDirectionUnit, geom_core::Band::least()).ok()
}

/// **The farthest a point of the session box moves between two maps**:
/// `max |p·(L₁ − L₂) + (t₁ − t₂)|` over `|pᵢ| ≤`
/// [`geom_core::tolerance::SESSION_BOX_EXTENT`], read at the box's eight
/// corners — the norm of an affine function of `p` is convex, so its
/// maximum over the box is at one of them.
fn in_box_displacement(one: &Affine3<f64>, other: &Affine3<f64>) -> f64 {
    let e = geom_core::tolerance::SESSION_BOX_EXTENT;
    let mut farthest = 0.0_f64;
    for corner in 0..8_u8 {
        let at = |bit: u8| if corner & bit == 0 { -e } else { e };
        let p = Point3::new(at(1), at(2), at(4));
        farthest = geom_core::interval::max_bound(
            farthest,
            (one.transform_point(p) - other.transform_point(p)).norm(),
        );
    }
    farthest
}

/// The file's geometry roots: which representations hold the solids /
/// curve sets, and which contexts those representations name.
#[derive(Debug, Default)]
struct ContentRoots {
    /// The representations that hold model content, each with the context
    /// it names.
    reps: std::collections::BTreeMap<u64, u64>,
    /// The contexts those representations name.
    contexts: std::collections::BTreeSet<u64>,
}

/// A quantity whose unit a representation's context states.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Quantity {
    Length,
    /// A plane angle.
    Angle,
}

impl Quantity {
    /// The part of a unit's record that claims this quantity.
    fn claim(self) -> &'static str {
        match self {
            Self::Length => "LENGTH_UNIT",
            Self::Angle => "PLANE_ANGLE_UNIT",
        }
    }

    /// The factor into the kernel's unit, of a unit of this quantity.
    fn factor(self, unit: UnitKind) -> Option<Scale> {
        match (self, unit) {
            (Self::Length, UnitKind::Length(f)) | (Self::Angle, UnitKind::Angle(f)) => Some(f),
            _ => None,
        }
    }

    /// What a context that states no such unit lacks.
    fn missing(self) -> &'static str {
        match self {
            Self::Length => {
                "a representation context that states a length unit (a metre, prefixed or \
                 not, or a conversion based on one), which the lengths of its representation \
                 are read in"
            }
            Self::Angle => {
                "a representation context that states a plane-angle unit (a radian, or a \
                 conversion based on one), which the half-angle of a cone in its \
                 representation is read in"
            }
        }
    }

    /// What a context that states two of them does.
    fn second(self) -> &'static str {
        match self {
            Self::Length => {
                "a second, different length unit in one representation context (two make \
                 every coordinate stated in it ambiguous)"
            }
            Self::Angle => {
                "a second, different plane-angle unit in one representation context (two \
                 make every angle stated in it ambiguous)"
            }
        }
    }
}

/// What a context says of one quantity's unit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Stated {
    /// The unit's factor into the kernel's.
    Unit(Scale),
    None,
    /// It states two, or one that is not read. A value that needs it
    /// refuses ([`Within::in_unit`]), and a file that needs none does not.
    Refused {
        context: u64,
    },
}

/// One representation, as far as the units of its items need it.
#[derive(Debug)]
struct Representation {
    /// The entities it lists.
    items: std::collections::BTreeSet<u64>,
    /// The context they are stated in.
    context: u64,
}

impl Resolver<'_> {
    /// **The unit that context `id` states for `quantity`**, by
    /// resolution, or `None`. Two different ones leave its items' meaning
    /// ambiguous and refuse, as does one that this reader cannot carry
    /// ([`check_unit`]).
    ///
    /// It answers what it is asked: a unit of another quantity (a mass, a
    /// time, a ratio) says nothing about this one and is passed over.
    fn context_unit(&self, id: u64, quantity: Quantity) -> Result<Option<Scale>, StepImportError> {
        if let Some(known) = self.units.borrow().get(&(id, quantity)) {
            return Ok(known.clone());
        }
        let mut stated: Option<Scale> = None;
        for (kw, args) in &self.instance(id, id)?.records {
            if kw != "GLOBAL_UNIT_ASSIGNED_CONTEXT" {
                continue;
            }
            let expected = "GLOBAL_UNIT_ASSIGNED_CONTEXT((unit references))";
            let [units] = args.as_slice() else {
                return Err(StepImportError::MalformedRecord { id, expected });
            };
            for unit in as_list(id, units, expected)? {
                let uid = as_ref(id, unit, expected)?;
                let records = &self.instance(id, uid)?.records;
                let Some(factor) = self.unit_of(uid, records, quantity)? else {
                    continue;
                };
                if stated.as_ref().is_some_and(|first| *first != factor) {
                    return Err(StepImportError::UnsupportedUnit {
                        id: uid,
                        found: quantity.second().to_owned(),
                    });
                }
                stated = Some(factor);
            }
        }
        self.units
            .borrow_mut()
            .insert((id, quantity), stated.clone());
        Ok(stated)
    }

    /// The factor of the unit `records` into the kernel's, or `None` where
    /// it is no unit of `quantity`. One that claims the quantity has to
    /// resolve to it: a `LENGTH_UNIT` composed with a radian is malformed.
    fn unit_of(
        &self,
        id: u64,
        records: &[Record],
        quantity: Quantity,
    ) -> Result<Option<Scale>, StepImportError> {
        let claims = records.iter().any(|(kw, _)| kw == quantity.claim());
        match check_unit(self, id, records, 0) {
            Ok(unit) => match quantity.factor(unit) {
                None if claims => Err(StepImportError::UnsupportedUnit {
                    id,
                    found: instance_name(records),
                }),
                factor => Ok(factor),
            },
            Err(refused) if claims => Err(refused),
            Err(_) => Ok(None),
        }
    }

    /// [`Self::context_unit`], refusing where the context states none.
    fn required_unit(&self, id: u64, quantity: Quantity) -> Result<Scale, StepImportError> {
        self.context_unit(id, quantity)?
            .ok_or(StepImportError::MalformedRecord {
                id,
                expected: quantity.missing(),
            })
    }

    /// Whether a solid stated in both contexts would be two solids: their
    /// lengths scale apart, or their angles where both state a unit.
    fn contradict(&self, one: u64, other: u64) -> Result<bool, StepImportError> {
        let angles = (
            self.context_unit(one, Quantity::Angle)?,
            self.context_unit(other, Quantity::Angle)?,
        );
        Ok(self.required_unit(one, Quantity::Length)?
            != self.required_unit(other, Quantity::Length)?
            || matches!(angles, (Some(a), Some(b)) if a != b))
    }
}

/// The uncertainty each of the `governing` contexts declares, in kernel
/// metres, by context id: a `LENGTH_MEASURE` in the unit its own record
/// names. A context that declares none has no entry.
fn context_uncertainties(
    r: &Resolver<'_>,
    governing: &std::collections::BTreeSet<u64>,
    overridden: bool,
) -> Result<BTreeMap<u64, f64>, StepImportError> {
    let mut uncertainty: BTreeMap<u64, f64> = BTreeMap::new();
    for &id in governing {
        for (kw, args) in &r.instance(id, id)?.records {
            if kw != "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT" {
                continue;
            }
            let expected = "GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((uncertainty references))";
            let [list] = args.as_slice() else {
                return Err(StepImportError::MalformedRecord { id, expected });
            };
            for entry in as_list(id, list, expected)? {
                let uid = as_ref(id, entry, expected)?;
                let value = r.uncertainty_value(id, uid)?;
                // A coincidence distance is a length no less
                // than zero; a declaration that is negative or
                // not finite is no budget any band reads.
                if !(value.is_finite() && value >= 0.0) {
                    return Err(interpret::FileBand::unread().refused(
                        uid,
                        interpret::Refusal::InvalidRoot {
                            what: "the file's declared uncertainty (its coincidence \
                                   distance ε_in), which must be a finite length no \
                                   less than zero",
                            value,
                            unit: "m",
                        },
                    ));
                }
                // Each context states its own part's ε_in. Two
                // distinct values inside ONE context give that part
                // no honest single default: ambiguity is a typed
                // refusal (D7), unless the caller states ε_in.
                let declared = *uncertainty.entry(id).or_insert(value);
                if !overridden && declared.to_bits() != value.to_bits() {
                    return Err(StepImportError::MalformedRecord {
                        id: uid,
                        expected: "a single distance_accuracy_value (one \
                                   representation context declaring several is \
                                   ambiguous)",
                    });
                }
            }
        }
    }
    Ok(uncertainty)
}

impl<'a> Resolver<'a> {
    /// One `UNCERTAINTY_MEASURE_WITH_UNIT` in kernel metres, by
    /// resolution: the value must be a `LENGTH_MEASURE`, and the record
    /// names the unit it is stated in, which is its own and need not be
    /// its context's.
    fn uncertainty_value(&self, from: u64, id: u64) -> Result<f64, StepImportError> {
        let args = self.simple(from, id, "UNCERTAINTY_MEASURE_WITH_UNIT")?;
        let expected = "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE(value), #unit, \
                        name, description)";
        let [Value::Typed(measure, inner), unit_ref, ..] = args else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        if measure != "LENGTH_MEASURE" {
            return Err(StepImportError::MalformedRecord { id, expected });
        }
        let [value] = inner.as_slice() else {
            return Err(StepImportError::MalformedRecord { id, expected });
        };
        let uid = as_ref(id, unit_ref, expected)?;
        let unit_instance = self.instance(id, uid)?;
        let Some(factor) = self.unit_of(uid, &unit_instance.records, Quantity::Length)? else {
            return Err(StepImportError::UnsupportedUnit {
                id: uid,
                found: instance_name(&unit_instance.records),
            });
        };
        Ok(factor.apply(as_real(id, value, expected)?))
    }
}

/// The file's placements: the edges of its assembly graph.
fn placements(
    r: &Resolver<'_>,
    file: &StepFile,
    bands: &PartBands<'_>,
) -> Result<Vec<Edge>, StepImportError> {
    // One edge of the assembly graph, in relationship-entity-id order:
    // (relationship id, rep_1 = the placed representation, rep_2 = the
    // representation it is placed INTO, transform id, the map).
    let mut relationships: Vec<Edge> = Vec::new();
    for (&id, instance) in &file.data {
        let mut related: Option<(u64, u64)> = None;
        let mut transform: Option<u64> = None;
        for (kw, args) in &instance.records {
            match kw.as_str() {
                "REPRESENTATION_RELATIONSHIP" => {
                    let expected = "REPRESENTATION_RELATIONSHIP(name, description, \
                                    #rep_1, #rep_2)";
                    let [_, _, rep_1, rep_2] = args.as_slice() else {
                        return Err(StepImportError::MalformedRecord { id, expected });
                    };
                    // BOTH ends. `rep_2` is what makes the chain
                    // visible: a nested assembly's inner relationship
                    // places a component into a SUB-ASSEMBLY, and only
                    // `rep_2` says so.
                    related = Some((as_ref(id, rep_1, expected)?, as_ref(id, rep_2, expected)?));
                }
                "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION" => {
                    let expected = "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(\
                                    #item_defined_transformation)";
                    let [t] = args.as_slice() else {
                        return Err(StepImportError::MalformedRecord { id, expected });
                    };
                    transform = Some(as_ref(id, t, expected)?);
                }
                _ => {}
            }
        }
        let Some(tid) = transform else { continue };
        // A transform that relates nothing places nothing, and reading
        // it as "the whole file" is the guess this pass exists to stop.
        let Some((rep, into)) = related else {
            return Err(StepImportError::MalformedRecord {
                id,
                expected: "a REPRESENTATION_RELATIONSHIP beside the \
                           _WITH_TRANSFORMATION half (the transform names no \
                           representation to place)",
            });
        };
        let map = r.item_defined_transformation(id, tid, [rep, into], bands.of_placed(rep)?)?;
        relationships.push(Edge {
            id,
            rep,
            into,
            tid,
            map,
        });
    }
    Ok(relationships)
}

/// The **assembly layer** — resolved into the instance list the
/// materializer works from (M7-2 Leg D → M7-4 Leg D → M8 instancing).
///
/// FreeCAD's `Import.export` path (what GUI users hit) and every AP214
/// assembly translator wrap multi-body content in the same vocabulary:
/// `NEXT_ASSEMBLY_USAGE_OCCURRENCE` links product to component,
/// `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION` links the component's own
/// representation to the assembly root through a complex
/// `( REPRESENTATION_RELATIONSHIP('', '', #rep_1, #rep_2) …
/// REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION(#t)
/// SHAPE_REPRESENTATION_RELATIONSHIP() )`, and `#t` is an
/// `ITEM_DEFINED_TRANSFORMATION` naming two placements: the
/// component's own frame and where THIS OCCURRENCE sits in the
/// assembly.
///
/// **The association was always right there.** `rep_1` is the
/// component representation and `rep_2` the assembly root, so the
/// complex record says *which content* the transform places — one
/// occurrence, one map, one component. M7-2 traversed these and
/// accepted only the identity; M7-4 Leg D added the one RIGID map, but
/// insisted it cover ALL of the file's content, because a placed body
/// was placed by transforming the finished body once and there was
/// nowhere to put a second frame. This pass reads the same records the
/// same way and keeps the per-relationship association instead of
/// collapsing it:
///
/// - each relationship contributes **one instance per solid of the
///   representation it names**, carrying that relationship's map;
/// - a component representation named by three occurrences therefore
///   materializes three times, each copy mapped by its own frame
///   ([`Instanced`]);
/// - a pair that reads as the identity at the file's band is carried as
///   `None` — nothing moves, and the snap is on the ledger where it
///   moves any point — and an identity-placed component is
///   still RECORDED as covered (the coverage bug M8 fixed: the old
///   pass `continue`d past its own bookkeeping, so an identity
///   component read as never placed at all);
/// - a mirror (det = −1) or any scaling refuses typed at
///   [`Resolver::item_defined_transformation`], naming the transform.
///   A mirror is not a placement — it reverses handedness, and which
///   way a mirrored solid's faces then point is a question about the
///   file's intent that an importer must not answer by guessing.
///
/// **Order** is the relationship entity's id, ascending (`file.data`
/// is a `BTreeMap`), and within one relationship the solids in the
/// order [`resolve_shape`] found them — entity-id order end to end,
/// D9's determinism, and what `Shape::Solids` has always documented.
///
/// **What still refuses**: content the assembly does not place at all,
/// beside components it does. A solid the file never places would
/// otherwise ride along at its stated coordinates while its neighbours
/// move — placing only some of a file's content, guessed. And a
/// representation whose content ANOTHER representation already claims
/// (the same `MANIFOLD_SOLID_BREP` named twice, deduplicated at
/// resolution) cannot be placed independently: its map would have
/// nowhere to land, so it refuses rather than being dropped.
fn resolve_instances(
    file: &StepFile,
    roots: &ContentRoots,
    relationships: &[Edge],
    owners: &std::collections::BTreeMap<u64, Vec<usize>>,
    copied: &Copied,
) -> Result<Vec<Instanced>, StepImportError> {
    let occurrences = said::linked(file);
    // A file whose assembly places nothing — no relationship carries a
    // transform at all — materializes exactly its solids, unplaced, in
    // the order they resolved. This is every own-corpus and most wild
    // files, and it is the same body it has always been.
    if relationships.is_empty() {
        let mut out = Vec::with_capacity(copied.sizes.len());
        for (&rep, mine) in owners {
            for &item in mine {
                out.push(Instanced {
                    item,
                    component: rep,
                    placed: None,
                });
            }
        }
        // `owners` is keyed by representation id, so the walk above is
        // representation order, not item order; the model's contract
        // is the ITEMS' own resolution order (D9, entity-id).
        out.sort_by_key(|i| i.item);
        debug_assert_eq!(
            out.len(),
            copied.sizes.len(),
            "every item materializes once"
        );
        return Ok(out);
    }
    // An identity-placed component is covered by the assembly too.
    let placed_reps: std::collections::BTreeSet<u64> =
        relationships.iter().map(|e| e.rep).collect();
    // Every representation that carries model content must be placed by
    // the assembly; one it never names would ride along at its stated
    // coordinates while its neighbours move.
    if let Some(&stray) = roots.reps.keys().find(|id| !placed_reps.contains(id)) {
        return Err(StepImportError::Structure {
            id: stray,
            what: "a shape representation the assembly's placements do not cover, \
                   beside components they do — placing only some of a file's content \
                   is a guess about the rest, refused",
        });
    }

    // **The chain walk.** An assembly is a GRAPH of representations:
    // each relationship is an edge `rep_1 → rep_2` carrying a map, a
    // component's own relationship places it into whatever holds it,
    // and a NESTED assembly places that holder into something else
    // again. One instance is therefore one PATH from a component
    // representation up to a representation nothing places — and its
    // frame is the composition of that path's maps, outermost last.
    //
    // Reading only the first edge is exactly the silent-wrong-geometry
    // hole this walk exists to close: a sub-assembly's own frame would
    // be dropped and its parts would import at their sub-assembly
    // coordinates, which is a plausible body at the wrong place.
    let mut from: std::collections::BTreeMap<u64, Vec<usize>> = std::collections::BTreeMap::new();
    for (i, e) in relationships.iter().enumerate() {
        from.entry(e.rep).or_default().push(i);
    }
    // One path is one instance, and a representation placed twice into its
    // holder doubles the paths, so the file could ask for any number of
    // them. They are counted before one is walked.
    count_walks(relationships, &from, owners, copied)?;
    let mut out = Vec::new();
    let mut used = vec![false; relationships.len()];
    for (start, e) in relationships.iter().enumerate() {
        let Some(mine) = owners.get(&e.rep) else {
            // Not a component's own edge. Either an intermediate one
            // (walked below, as the continuation of some component's
            // path) or the deduplication case, refused next.
            //
            // A content representation whose solids another
            // representation already claims (the same MSB named twice
            // — deduplicated at resolution, so it materializes under
            // the FIRST namer) cannot also be placed here: this map
            // has nowhere to land.
            if roots.reps.contains_key(&e.rep) {
                return Err(StepImportError::Structure {
                    id: e.id,
                    what: "a placed representation whose solids another representation \
                           already names — one body cannot take two independent \
                           assembly frames, refused rather than silently dropping one",
                });
            }
            continue;
        };
        // Each entry is an edge still to walk and the motion of the path up
        // to it. Continuations go on in descending id order, so that they
        // come off ascending: the instances are in the file's own order.
        //
        // `holders` is the path up to the edge being walked, less the
        // component's own edge: each entry says how much of it is its own.
        let mut stack: Vec<(usize, Option<geom_core::RigidMotion<f64>>, usize)> =
            vec![(start, None, 0)];
        let mut holders: Vec<crate::HeldBy> = Vec::new();
        while let Some((edge, inner, depth)) = stack.pop() {
            used[edge] = true;
            let Edge {
                id, into, map, tid, ..
            } = relationships[edge];
            // Compose outermost-last: a point of the component goes
            // through its own frame first, then through each holder's.
            let map =
                match (inner, map) {
                    (m, None) | (None, m) => m,
                    (Some(inner), Some(outer)) => Some(outer.compose(inner).map_err(|_| {
                        StepImportError::Structure {
                            id,
                            what: "an assembly placement chain whose composed origin is not a \
                               finite number — its placements stand too far from the \
                               origin to compose",
                        }
                    })?),
                };
            if let Some(above) = depth.checked_sub(1) {
                holders.truncate(above);
                holders.push(crate::HeldBy {
                    relationship: id,
                    transform: tid,
                    occurrence: occurrences.get(&id).copied(),
                });
            }
            if let Some(next) = from.get(&into) {
                stack.extend(next.iter().rev().map(|&edge| (edge, map, depth + 1)));
                continue;
            }
            for &item in mine {
                out.push(Instanced {
                    item,
                    component: e.rep,
                    placed: Some(Placed {
                        map,
                        transform: e.tid,
                        relationship: e.id,
                        occurrence: occurrences.get(&e.id).copied(),
                        within: holders.clone(),
                    }),
                });
            }
        }
    }
    // Every stated placement must have PLACED something. A relationship
    // no component's chain reaches states a frame that governs no
    // geometry — which is either a file this reader misunderstands or a
    // component it failed to find, and both are refusals rather than a
    // body assembled around a transform nobody applied.
    if let Some(i) = used.iter().position(|u| !u) {
        return Err(StepImportError::Structure {
            id: relationships[i].id,
            what: "an assembly placement no component's placement chain reaches — its \
                   transform would govern no geometry, refused rather than importing \
                   a body around a frame nobody applied",
        });
    }
    Ok(out)
}

/// One edge of the assembly graph (see [`resolve_instances`]).
#[derive(Clone, Copy, Debug)]
struct Edge {
    /// The `REPRESENTATION_RELATIONSHIP` complex's entity id.
    id: u64,
    /// `rep_1` — the representation this edge PLACES.
    rep: u64,
    /// `rep_2` — the representation it is placed into.
    into: u64,
    /// The `ITEM_DEFINED_TRANSFORMATION`'s entity id.
    tid: u64,
    /// The motion, `None` at the identity.
    map: Option<geom_core::RigidMotion<f64>>,
}

/// The copies that one file's assembly may make of its solids.
///
/// The size is where an import stops being worth starting: each copy is a
/// body of its own, checked against the rest, so the time grows as their
/// square. Copies of a cube take 3 s at 2¹⁰ and 50 s at 2¹² (a release
/// build), which is three to four hours at 2¹⁶, and few solids are
/// smaller.
// work-bound: cap — nothing is instanced, and the bound is named (`StepImportError::AssemblySpent`)
const ASSEMBLY_COPIES: Cap = Cap::new(
    &Counted {
        name: "assembly_copies",
        unit: "copies of a solid that the file's assembly places",
    },
    1 << 16,
);

/// The copies that one file's assembly may make of its wireframe, each
/// curve counted by its size ([`Copied::of`]).
///
/// A copy of a curve is moved and not checked against the rest, so what
/// bounds the copies is the memory that they are handed back in. A unit of
/// size is a stored point, which with its weight and its knots takes some 90
/// bytes, so 2²² hold some 380 megabytes.
// work-bound: cap — nothing is instanced, and the bound is named (`StepImportError::AssemblySpent`)
const WIREFRAME_COPIES: Cap = Cap::new(
    &Counted {
        name: "wireframe_copies",
        unit: "points and records of a wireframe's curves that the file's assembly copies",
    },
    1 << 22,
);

/// The size of a curve's record, in points: with its instance's it is some
/// 330 bytes, the placements above it apart ([`ASSEMBLY_STEPS`]).
const CURVE_RECORD: usize = 4;

/// What a curve that stores points adds to [`CURVE_RECORD`], in points: the
/// lists that hold them are some 500 bytes, however few they are.
const POINT_LISTS: usize = 6;

/// A curve's size in [`WIREFRAME_COPIES`]: its points and its records.
fn curve_size(curve: &crate::WireframeCurve) -> usize {
    match curve.stored_points() {
        0 => CURVE_RECORD,
        points => points.saturating_add(CURVE_RECORD + POINT_LISTS),
    }
}

/// What the copies of a file's items cost: each item's size, and the cap
/// that they share.
struct Copied {
    sizes: Vec<usize>,
    cap: Cap,
}

impl Copied {
    /// A solid's size is one, and a curve's its points and its record.
    fn of(shape: &Shape) -> Self {
        match shape {
            Shape::Solids(solids) => Self {
                sizes: vec![1; solids.len()],
                cap: ASSEMBLY_COPIES,
            },
            Shape::Wireframe(curves) => Self {
                sizes: curves.iter().map(curve_size).collect(),
                cap: WIREFRAME_COPIES,
            },
        }
    }
}

/// The placements above the copies of one file's parts, a copy at a time.
///
/// A copy has one placement for each level above it, so few copies far
/// down cost as many copies near the root do. Each is composed, in some 100
/// ns (a release build), and is held in the copy's record in 32 bytes
/// ([`crate::PlacedInstance::within`]), which the import holds once, so the
/// size is 128 MB of them. No
/// assembly that is worth reading nears it: 2¹⁶ copies reach it at 64
/// levels.
// work-bound: cap — nothing is instanced, and the bound is named (`StepImportError::AssemblySpent`)
const ASSEMBLY_STEPS: Cap = Cap::new(
    &Counted {
        name: "assembly_steps",
        unit: "placements composed along the paths of the file's assembly",
    },
    1 << 22,
);

/// What the walk up from one representation comes to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Walk {
    /// The paths to a representation that nothing places, each one copy of
    /// what the representation holds.
    paths: usize,
    /// The placements along them, one that several paths share counted for
    /// each.
    steps: usize,
}

/// **Holds the walks from `owners`, the representations with content, to
/// the cap on copies of what they hold and to [`ASSEMBLY_STEPS`]**, summed
/// over the file.
///
/// # Errors
///
/// A cycle anywhere in the assembly, ahead of either bound: what it states
/// is no assembly, however few copies the rest asks for.
fn count_walks(
    edges: &[Edge],
    from: &BTreeMap<u64, Vec<usize>>,
    owners: &BTreeMap<u64, Vec<usize>>,
    copied: &Copied,
) -> Result<(), StepImportError> {
    let mut counted = BTreeMap::new();
    for &rep in from.keys() {
        walk_above(edges, from, rep, &mut counted)?;
    }
    let mut copies = Counter::new(Allowed::fixed(copied.cap));
    let mut steps = Counter::new(Allowed::fixed(ASSEMBLY_STEPS));
    for (&rep, mine) in owners {
        let walk = walk_above(edges, from, rep, &mut counted)?;
        let size = mine
            .iter()
            .fold(0_usize, |sum, &item| sum.saturating_add(copied.sizes[item]));
        let made = walk.paths.saturating_mul(size);
        // The paths are walked once though nothing is copied along them.
        let above = walk.steps.saturating_mul(mine.len().max(1));
        for (work, cost) in [(&mut copies, made), (&mut steps, above)] {
            if !work.admits(cost) {
                return Err(StepImportError::AssemblySpent {
                    id: rep,
                    out: work.ran_out(),
                });
            }
            work.spend(cost);
        }
    }
    Ok(())
}

/// **What the walk up from representation `rep` comes to**, saturating
/// where a count passes a `usize`. Each representation is counted once
/// (`counted`), so this costs the relationships it reaches and not the
/// paths.
///
/// # Errors
///
/// A cycle refuses typed: a representation that (transitively) places
/// itself states no finite set of instances, and unrolling it to some
/// depth would be a guess.
fn walk_above(
    edges: &[Edge],
    from: &BTreeMap<u64, Vec<usize>>,
    rep: u64,
    counted: &mut BTreeMap<u64, Option<Walk>>,
) -> Result<Walk, StepImportError> {
    // A placement into a holder adds the holder's walk, and itself to each
    // of its paths.
    let add = |walk: &mut Walk, holder: Walk| {
        walk.paths = walk.paths.saturating_add(holder.paths);
        walk.steps = (walk.steps)
            .saturating_add(holder.steps)
            .saturating_add(holder.paths);
    };
    if let Some(Some(known)) = counted.get(&rep) {
        return Ok(*known);
    }
    // The path of representations being counted, each with its edges still
    // to follow and its count so far. `None` in `counted` marks one on it.
    let out_of = |rep: u64| from.get(&rep).map_or(&[][..], Vec::as_slice).iter();
    let mut path = vec![(rep, out_of(rep), Walk::default())];
    counted.insert(rep, None);
    let mut last = Walk::default();
    while let Some((at, rest, walk)) = path.last_mut() {
        let Some(&edge) = rest.next() else {
            last = *walk;
            // Nothing places it: a path ends here.
            last.paths = last.paths.max(1);
            counted.insert(*at, Some(last));
            path.pop();
            if let Some((_, _, below)) = path.last_mut() {
                add(below, last);
            }
            continue;
        };
        let into = edges[edge].into;
        match counted.get(&into) {
            Some(Some(known)) => add(walk, *known),
            Some(None) => {
                return Err(StepImportError::Structure {
                    id: edges[edge].id,
                    what: "an assembly placement chain that returns to a representation \
                           it already places — a representation that places itself states \
                           no finite set of instances, refused rather than unrolled to a \
                           guessed depth",
                });
            }
            None => {
                counted.insert(into, None);
                path.push((into, out_of(into), Walk::default()));
            }
        }
    }
    Ok(last)
}

/// What [`resolve_shape`] reads.
struct ResolvedShape {
    shape: Shape,
    /// The solids that each representation owns.
    owners: BTreeMap<u64, Vec<usize>>,
    /// The ε_in that each solid was read at.
    eps_in: Vec<f64>,
    /// The solid and curve-set records that the shape is of.
    records: Vec<u64>,
}

/// A representation whose items [`resolve_shape`] reads, or refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReadAs {
    Solids,
    Wireframe,
}

impl ReadAs {
    /// How the representation `instance` is read, if it is one of these.
    fn of(instance: &Instance) -> Option<Self> {
        let [(kw, _)] = instance.records.as_slice() else {
            return None;
        };
        match kw.as_str() {
            "ADVANCED_BREP_SHAPE_REPRESENTATION" | "SHAPE_REPRESENTATION" => Some(Self::Solids),
            "GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION" => Some(Self::Wireframe),
            _ => None,
        }
    }
}

/// Shape content **by resolution** (M7-1 review MINOR-4): solids come
/// from `ADVANCED_BREP_SHAPE_REPRESENTATION` items and the wireframe
/// from `GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION` items —
/// never from a bare keyword scan — and every `MANIFOLD_SOLID_BREP` /
/// `GEOMETRIC_CURVE_SET` in the data section must be referenced by
/// one of them (an orphan is refused rather than guessed to be model
/// content or silently dropped). Mixed solid+wireframe content and a
/// second curve set are outside the subset, refused typed.
///
/// What the rest of the file states of a shape refuses or is reported, once
/// the assembly's placements are known ([`said::unread`]).
fn resolve_shape(
    r: &Resolver<'_>,
    file: &StepFile,
    bands: &PartBands<'_>,
) -> Result<ResolvedShape, StepImportError> {
    let mut solids = Vec::new();
    // The ε_in each solid is read at: that of the representation that
    // owns it.
    let mut eps_in = Vec::new();
    // Which representation NAMED each solid, as `rep -> solid indices`.
    // The assembly layer places representations, so materialization
    // needs the association resolution already establishes; a solid
    // named twice (a NIST translator writes the same MSB into both an
    // `ADVANCED_BREP_SHAPE_REPRESENTATION` and a plain
    // `SHAPE_REPRESENTATION`) belongs to the FIRST namer in entity-id
    // order — the same one `referenced` already dedupes it to.
    let mut owners: std::collections::BTreeMap<u64, Vec<usize>> = std::collections::BTreeMap::new();
    let mut wireframe: Option<(u64, Vec<crate::WireframeCurve>)> = None;
    let mut referenced: BTreeMap<u64, u64> = BTreeMap::new();
    for (&id, instance) in &file.data {
        let ([(_, args)], Some(read_as)) = (instance.records.as_slice(), ReadAs::of(instance))
        else {
            continue;
        };
        match read_as {
            // Solid roots. `ADVANCED_BREP_SHAPE_REPRESENTATION` is the
            // AP214 form for a B-rep, and the only one the kernel's own
            // writer emits. Plain `SHAPE_REPRESENTATION` is what Open
            // CASCADE writes for a COMPOUND of solids (and for an
            // assembly's root), holding the MANIFOLD_SOLID_BREPs
            // directly. M7-1 refused those solids as orphans; M7-2
            // narrows that refusal deliberately — it still fires for a
            // genuinely unreferenced solid, which is what it was for.
            ReadAs::Solids => {
                let expected = "a shape representation (name, (items), #context)";
                let [_, items, _] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                for item in as_list(id, items, expected)? {
                    let item_id = as_ref(id, item, expected)?;
                    let item_instance = r.instance(id, item_id)?;
                    match item_instance.records.as_slice() {
                        // One solid, however many representations name
                        // it. A NIST translator writes the same
                        // `MANIFOLD_SOLID_BREP` into both an
                        // `ADVANCED_BREP_SHAPE_REPRESENTATION` and a
                        // plain `SHAPE_REPRESENTATION`; resolving it
                        // per reference imported the part twice, as two
                        // coincident solids — a body no file describes.
                        [(k, sargs)] if let Some(keyword) = SolidKeyword::of(k) => {
                            if let Some(&first) = referenced.get(&item_id) {
                                let (first, this) =
                                    (r.representation(id, first)?, r.representation(id, id)?);
                                if r.contradict(first.context, this.context)? {
                                    return Err(StepImportError::Structure {
                                        id: item_id,
                                        what: "a solid that two representations hold, in two \
                                               different units — its coordinates state a solid \
                                               of one size in the one and of another in the \
                                               other",
                                    });
                                }
                            } else {
                                referenced.insert(item_id, id);
                                owners.entry(id).or_default().push(solids.len());
                                let within = r.read_in(id, id, bands.of(id)?)?;
                                eps_in.push(within.budget().eps_in());
                                solids.push(within.solid(item_id, keyword, sargs)?);
                            }
                        }
                        // The representation's own placement item.
                        [(k, _)] if k == "AXIS2_PLACEMENT_3D" => {}
                        records => {
                            return Err(StepImportError::UnsupportedEntity {
                                id: item_id,
                                keyword: instance_name(records),
                            });
                        }
                    }
                }
            }
            ReadAs::Wireframe => {
                let expected = "GEOMETRICALLY_BOUNDED_WIREFRAME_SHAPE_REPRESENTATION(\
                                name, (items), #context)";
                let [_, items, _] = args.as_slice() else {
                    return Err(StepImportError::MalformedRecord { id, expected });
                };
                for item in as_list(id, items, expected)? {
                    let item_id = as_ref(id, item, expected)?;
                    let item_instance = r.instance(id, item_id)?;
                    match item_instance.records.as_slice() {
                        [(k, sargs)] if k == "GEOMETRIC_CURVE_SET" => {
                            if wireframe.is_some() {
                                return Err(StepImportError::Structure {
                                    id: item_id,
                                    what: "a second GEOMETRIC_CURVE_SET — the subset \
                                           carries at most one wireframe",
                                });
                            }
                            referenced.insert(item_id, id);
                            let within = r.read_in(id, id, bands.of(id)?)?;
                            eps_in.push(within.budget().eps_in());
                            let curves = within.curve_set(item_id, sargs)?;
                            owners.insert(id, (0..curves.len()).collect());
                            wireframe = Some((item_id, curves));
                        }
                        [(k, _)] if k == "AXIS2_PLACEMENT_3D" => {}
                        records => {
                            return Err(StepImportError::UnsupportedEntity {
                                id: item_id,
                                keyword: instance_name(records),
                            });
                        }
                    }
                }
            }
        }
    }
    // Orphan check (fail-loud: a shape item no representation
    // references would otherwise vanish or be guessed into the model).
    // Beside a shape that was read, one that a representation of another
    // kind holds is [`said::unread`]'s to judge.
    let elsewhere = if referenced.is_empty() {
        std::collections::BTreeSet::new()
    } else {
        said::stated(file)
    };
    for (&id, instance) in &file.data {
        if let [(kw, _)] = instance.records.as_slice()
            && (SolidKeyword::of(kw).is_some() || kw == "GEOMETRIC_CURVE_SET")
            && !referenced.contains_key(&id)
            && !elsewhere.contains(&id)
        {
            return Err(StepImportError::Structure {
                id,
                what: "a solid/curve-set no shape representation references — \
                       refusing rather than guessing whether it is model content",
            });
        }
    }
    let (shape, owners, eps_in) = match (solids.is_empty(), wireframe) {
        (false, None) => Ok((Shape::Solids(solids), owners, eps_in)),
        (true, Some((_, curves))) => Ok((Shape::Wireframe(curves), owners, eps_in)),
        (true, None) => Err(StepImportError::NothingToImport),
        (false, Some((wid, _))) => Err(StepImportError::Structure {
            id: wid,
            what: "solid and wireframe content in one file is outside the subset",
        }),
    }?;
    Ok(ResolvedShape {
        shape,
        owners,
        eps_in,
        records: referenced.into_keys().collect(),
    })
}

/// A resolver over `file`, its minted ids
/// starting at `next_id`.
fn resolver(file: &StepFile, tol: geom_core::Tol, next_id: u64) -> Resolver<'_> {
    Resolver {
        file,
        units: std::cell::RefCell::new(BTreeMap::new()),
        representations: std::cell::RefCell::new(BTreeMap::new()),
        kept: std::cell::RefCell::default(),
        tol,
        next_id: std::cell::Cell::new(next_id),
        first_minted: next_id,
        normalizations: std::cell::RefCell::new(Vec::new()),
        curve_promotions: std::cell::RefCell::new(BTreeMap::new()),
        passed_over: std::cell::RefCell::default(),
    }
}

/// **The band each part of the file is read at** (`[import]`): the
/// caller's ε_in for every part where one is given, else what the part's
/// own representation context declares. A context that declares none takes
/// the one value the others declare, and refuses where they declare
/// several.
///
/// No reading asks two parts one question at ε_in: each is built and gated
/// alone, and the assembled body's contacts are decided at the run's ε. So
/// nothing combines two parts' values.
struct PartBands<'u> {
    given: Option<f64>,
    declared: &'u BTreeMap<u64, f64>,
    /// Each content representation's context.
    contexts: &'u BTreeMap<u64, u64>,
    tol: geom_core::Tol,
}

impl PartBands<'_> {
    /// The ε_in of `rep`'s content.
    fn eps_in(&self, rep: u64) -> Result<f64, StepImportError> {
        if let Some(given) = self.given {
            return Ok(given);
        }
        let context = self.contexts.get(&rep).copied().unwrap_or(rep);
        if let Some(&own) = self.declared.get(&context) {
            return Ok(own);
        }
        let mut others = self.declared.values().copied();
        // A file that declares none is read at the run's own band:
        // `MissingUncertainty` is raised after the shape pass, which
        // refuses first when there is nothing to import.
        let Some(first) = others.next() else {
            return Ok(0.0);
        };
        if others.all(|v| v.to_bits() == first.to_bits()) {
            return Ok(first);
        }
        Err(StepImportError::MalformedRecord {
            id: context,
            expected: "a declared uncertainty (the file's other parts declare several, so \
                       none of them is this one's)",
        })
    }

    /// The band `rep`'s content is read at.
    fn of(&self, rep: u64) -> Result<interpret::FileBand, StepImportError> {
        interpret::FileBand::of_import(self.eps_in(rep)?, self.given.is_some(), self.tol)
    }

    /// The band the placement of `rep` is read at: the part's own, or, for
    /// a representation that only holds others, the finest any part is read
    /// at, since a placement read as none moves every part under it.
    fn of_placed(&self, rep: u64) -> Result<interpret::FileBand, StepImportError> {
        if self.contexts.contains_key(&rep) {
            return self.of(rep);
        }
        let mut finest: Option<f64> = None;
        for &part in self.contexts.keys() {
            let eps = self.eps_in(part)?;
            finest = Some(finest.map_or(eps, |f| f.min(eps)));
        }
        interpret::FileBand::of_import(finest.unwrap_or(0.0), self.given.is_some(), self.tol)
    }
}

/// Resolves the parsed file into a [`Model`] (module docs).
///
/// `eps_override` is [`crate::ImportOptions::eps_in`], plumbed to the
/// resolver so the per-call override governs INTERPRETATION — D7's
/// contract for ε_in (every reading of the file's statements is taken at
/// its band, [`crate::interpret::FileBand`]). Without one, each part is
/// read at the uncertainty its own context declares ([`PartBands`]).
pub(crate) fn resolve(
    file: &StepFile,
    eps_override: Option<f64>,
    tol: geom_core::Tol,
) -> Result<Model, StepImportError> {
    // The header must declare a schema (Part 21's FILE_SCHEMA). The
    // subset does not pin the schema NAME — the entities themselves
    // are checked record by record — but a headerless file is not an
    // exchange file.
    if !file.header.iter().any(|(kw, _)| kw == "FILE_SCHEMA") {
        return Err(StepImportError::Syntax {
            line: 1,
            expected: "a FILE_SCHEMA record in the HEADER section",
        });
    }

    // Minted topology is numbered past every id the file states, so the
    // greatest one leaves room to count: at the top of the format a mint
    // would land on a stated id or overflow.
    let greatest = file.data.keys().next_back().copied().unwrap_or(0);
    if greatest > u64::MAX / 2 {
        return Err(StepImportError::MalformedRecord {
            id: greatest,
            expected: "an entity id below 2^63 (topology the import adds is numbered past \
                       the greatest id the file states)",
        });
    }

    // Past every stated id, so minted topology cannot collide.
    let r = resolver(file, tol, greatest + 1);
    let roots = content_roots(&r, file)?;
    let declared = context_uncertainties(&r, &roots.contexts, eps_override.is_some())?;
    let bands = PartBands {
        given: eps_override,
        declared: &declared,
        contexts: &roots.reps,
        tol,
    };
    let ResolvedShape {
        shape,
        owners,
        eps_in,
        records,
    } = resolve_shape(&r, file, &bands)?;
    let edges = placements(&r, file, &bands)?;
    let instances = resolve_instances(file, &roots, &edges, &owners, &Copied::of(&shape))?;
    said::unread(&said::Read {
        r: &r,
        file,
        roots: &roots,
        bands: &bands,
        shapes: &records,
        edges: &edges,
    })?;
    if declared.is_empty() {
        return Err(StepImportError::MissingUncertainty);
    }
    Ok(Model {
        instances,
        eps_in,
        shape,
        normalizations: r.normalizations.into_inner(),
        curve_promotions: r.curve_promotions.into_inner().into_values().collect(),
        passed_over: r.passed_over.into_inner(),
    })
}

/// **R1 review probe (PR #264, C2c)** — review branch only: the
/// QUASI_UNIFORM implied-knot synthesis, multi-span shape, must be
/// bit-identical to the stated-knots form (integer spacing, clamped).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod r1_review_probes {
    use super::quasi_uniform_knots;
    use geom_core::spline::KnotVector;

    #[test]
    fn quasi_uniform_synthesis_matches_stated_integer_knots_bitwise() {
        // degree 2, 5 control points → spans = 3 → [0,0,0,1,2,3,3,3].
        let synth = quasi_uniform_knots(1, 2, 5).unwrap();
        let stated = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0], 2).unwrap();
        assert_eq!(
            format!("{synth:?}"),
            format!("{stated:?}"),
            "synthesized vs stated multi-span knots"
        );
        // dm1's actual shape: degree 1, 2 points → [0,0,1,1].
        let dm1 = quasi_uniform_knots(1, 1, 2).unwrap();
        let dm1_stated = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        assert_eq!(format!("{dm1:?}"), format!("{dm1_stated:?}"));
        // Degenerate: control_points == degree refuses.
        assert!(quasi_uniform_knots(1, 2, 2).is_err());
    }
}

/// Which band each part is read at ([`PartBands`]), where a file fixture
/// would need three parts.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod part_bands {
    use super::{BTreeMap, PartBands, StepImportError, resolver};

    /// Parts #1, #2 and #3 in contexts #11, #12 and #13, of which the first
    /// two declare 1e-6 and 1e-8 m; #9 holds others.
    fn eps(given: Option<f64>, rep: u64, placed: bool) -> Result<f64, StepImportError> {
        let declared = BTreeMap::from([(11, 1e-6), (12, 1e-8)]);
        let contexts = if rep == 3 {
            BTreeMap::from([(1, 11), (2, 12), (3, 13)])
        } else {
            BTreeMap::from([(1, 11), (2, 12)])
        };
        let bands = PartBands {
            given,
            declared: &declared,
            contexts: &contexts,
            tol: geom_core::Tol::witness(),
        };
        let band = if placed {
            bands.of_placed(rep)
        } else {
            bands.of(rep)
        };
        band.map(|b| b.eps_in())
    }

    #[test]
    fn a_part_reads_its_own_and_a_holder_the_finest() {
        assert_eq!(eps(None, 1, false).unwrap(), 1e-6);
        assert_eq!(eps(None, 2, false).unwrap(), 1e-8);
        assert_eq!(eps(None, 1, true).unwrap(), 1e-6);
        assert_eq!(eps(None, 9, true).unwrap(), 1e-8);
        assert_eq!(eps(Some(1e-7), 9, true).unwrap(), 1e-7);
    }

    #[test]
    fn a_part_declaring_none_among_several_refuses_naming_its_context() {
        assert!(matches!(
            eps(None, 3, false),
            Err(StepImportError::MalformedRecord { id: 13, .. })
        ));
        assert_eq!(eps(Some(1e-7), 3, false).unwrap(), 1e-7);
    }

    /// What an entity was read as at one part's band is not carried to a
    /// part read at another.
    #[test]
    fn a_shared_entity_is_read_again_at_the_next_parts_band() {
        let tol = geom_core::Tol::witness();
        let file = crate::parse::parse_file(include_bytes!(
            "../tests/fixtures/freecad/twobody_importexport.step"
        ))
        .unwrap();
        let r = resolver(&file, tol, 1_000);
        let band = |e| crate::interpret::FileBand::new(e, tol).unwrap();
        let read = |rep, e| {
            let within = r.read_in(rep, rep, band(e)).unwrap();
            let kept = (
                within.kept.interpreted.borrow().len(),
                within.kept.partial_promotions.borrow().len(),
            );
            (within, kept)
        };
        let (sphere, _) = read(205, 1e-6);
        sphere
            .kept
            .partial_promotions
            .borrow_mut()
            .insert(1, (0.0, 1.0));
        sphere.interpreted(208, 213).unwrap();
        assert_eq!(read(205, 1e-6).1, (1, 1));
        // The cube's context is another one, in the same units.
        assert_eq!(read(36, 1e-6).1, (1, 1));
        assert_eq!(read(205, 1e-8).1, (0, 0));
    }

    /// The copies are summed over a part's solids and over the parts, and
    /// the levels are bounded apart from them. A cycle is told first,
    /// whichever part it is above.
    #[test]
    fn an_assemblys_copies_and_steps_are_counted_over_the_whole_file() {
        use super::{ASSEMBLY_COPIES, Copied, Edge, count_walks};
        // `(rep, into)` for each placement, and each part's solids.
        let count = |placed: &[(u64, u64)], parts: &[(u64, usize)]| {
            let mut from = BTreeMap::<u64, Vec<usize>>::new();
            let edges: Vec<_> = (0..)
                .zip(placed)
                .map(|(id, &(rep, into))| Edge {
                    id,
                    rep,
                    into,
                    tid: id,
                    map: None,
                })
                .collect();
            for (i, edge) in edges.iter().enumerate() {
                from.entry(edge.rep).or_default().push(i);
            }
            let owners = parts.iter().map(|&(rep, n)| (rep, vec![0; n])).collect();
            let copied = Copied {
                sizes: vec![1],
                cap: ASSEMBLY_COPIES,
            };
            match count_walks(&edges, &from, &owners, &copied) {
                Ok(()) => "laid out".to_owned(),
                Err(StepImportError::AssemblySpent { id, out }) => {
                    format!("{} at #{id}", out.cap().name())
                }
                Err(StepImportError::Structure { id, .. }) => format!("cycle at #{id}"),
                Err(other) => other.render(),
            }
        };
        // #1 and #2 each placed into #100, which doubles 15 times.
        let mut tower = vec![(1, 100), (2, 100)];
        tower.extend((100..115).flat_map(|k| [(k, k + 1); 2]));
        assert_eq!(count(&tower, &[(1, 1)]), "laid out");
        assert_eq!(count(&tower, &[(1, 2)]), "laid out");
        assert_eq!(count(&tower, &[(1, 3)]), "assembly_copies at #1");
        assert_eq!(count(&tower, &[(1, 1), (2, 1)]), "laid out");
        assert_eq!(count(&tower, &[(1, 1), (2, 2)]), "assembly_copies at #2");
        // Depth is no copy, and 2¹⁵ copies under 70,000 levels are too many steps.
        let mut deep = tower.clone();
        deep.extend((115..70_000).map(|k| (k, k + 1)));
        assert_eq!(count(&deep, &[(1, 1)]), "assembly_steps at #1");
        // As many where the copies part at the top, over a chain they share:
        // each holds the whole of it.
        let mut shared: Vec<_> = (1..100).map(|k| (k, k + 1)).collect();
        shared.push((99, 100));
        shared.extend((100..115).flat_map(|k| [(k, k + 1); 2]));
        assert_eq!(count(&shared, &[(1, 1)]), "assembly_steps at #1");
        let chain: Vec<_> = (1..70_000).map(|k| (k, k + 1)).collect();
        assert_eq!(count(&chain, &[(1, 1)]), "laid out");
        // A cycle above the last part, the first being past the copies.
        tower.extend([(3, 4), (4, 3)]);
        assert_eq!(
            count(&tower, &[(1, 3), (3, 1)]),
            format!("cycle at #{}", tower.len() - 1)
        );
    }

    /// A record that parts share is read by each one's units, and what is
    /// said of it once for all of them is the worst any of them read: a
    /// cone in radians and in degrees, and a spline in metres and inches.
    #[test]
    fn a_shared_record_is_read_in_each_units_and_said_at_its_worst() {
        let tol = geom_core::Tol::witness();
        let band = crate::interpret::FileBand::new(1e-6, tol).unwrap();
        let with = |text: &str, records: &str| {
            let at = text.rfind("ENDSEC;").unwrap();
            let text = format!("{}{records}{}", &text[..at], &text[at..]);
            crate::parse::parse_file(text.as_bytes()).unwrap()
        };
        let cone = with(
            include_str!("../tests/fixtures/freecad/cone_trunc.step"),
            "#901 = SHAPE_REPRESENTATION('',(),#902);\n\
             #902 = ( GLOBAL_UNIT_ASSIGNED_CONTEXT((#69,#903)) REPRESENTATION_CONTEXT('','') );\n\
             #903 = ( CONVERSION_BASED_UNIT('DEGREE',#904) NAMED_UNIT(#905) PLANE_ANGLE_UNIT() );\n\
             #904 = PLANE_ANGLE_MEASURE_WITH_UNIT(PLANE_ANGLE_MEASURE(0.0174532925),#70);\n\
             #905 = DIMENSIONAL_EXPONENTS(0.,0.,0.,0.,0.,0.,0.);\n",
        );
        let id = |file: &crate::parse::StepFile, kind: &str| {
            let of = |i: &crate::parse::Instance| i.records.iter().any(|(kw, _)| kw == kind);
            *file.data.iter().find(|(_, i)| of(i)).unwrap().0
        };
        let r = resolver(&cone, tol, 1_000);
        let wall = id(&cone, "CONICAL_SURFACE");
        let read = |rep| {
            let within = r.read_in(rep, rep, band).unwrap();
            format!("{:?}", within.interpreted(wall, wall).unwrap().surface)
        };
        let (radians, degrees) = (read(10), read(901));
        assert_ne!(radians, degrees);
        assert_eq!((read(10), read(901)), (radians, degrees));

        let circle = with(
            include_str!("../tests/fixtures/curveset_rational_circle.step"),
            "#901 = SHAPE_REPRESENTATION('',(),#902);\n\
             #902 = ( GLOBAL_UNIT_ASSIGNED_CONTEXT((#903)) REPRESENTATION_CONTEXT('','') );\n\
             #903 = ( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT(.CENTI.,.METRE.) );\n",
        );
        let residual = |reps: &[u64]| {
            let r = resolver(&circle, tol, 1_000);
            for &rep in reps {
                r.read_in(rep, rep, band).unwrap().curve(9, 8).unwrap();
            }
            let promotions = r.curve_promotions.borrow();
            assert_eq!(promotions.len(), 1, "one kind, one record");
            promotions[&(8, crate::PromotedCurveKind::Circle)].residual
        };
        let (metres, centimetres) = (residual(&[19]), residual(&[901]));
        assert!(metres > centimetres, "{metres:e} against {centimetres:e}");
        assert_eq!(residual(&[19, 901]), metres);
        assert_eq!(residual(&[901, 19]), metres);

        // One placement's moves likewise.
        for moves in [[2.0, 1.0], [1.0, 2.0]] {
            let r = resolver(&circle, tol, 1_000);
            for by in moves {
                r.report_placement(13, by, |transform, moved_by| {
                    crate::NormalizationKind::PlacementSnappedToIdentity {
                        transform,
                        moved_by,
                    }
                });
            }
            let said: Vec<_> = r
                .normalizations
                .take()
                .into_iter()
                .map(|n| n.kind)
                .collect();
            assert!(
                matches!(
                    said.as_slice(),
                    [crate::NormalizationKind::PlacementSnappedToIdentity { moved_by: 2.0, .. }]
                ),
                "{said:?}"
            );
        }
    }

    /// A surface two parts share is reported for each part's reading of
    /// it, whichever part is read first: a wall that bulges 0.1 mm off its
    /// plane is a plane at a band of 1 mm, and at 1 µm a cylinder.
    #[test]
    fn a_shared_surface_is_reported_as_each_part_reads_it() {
        use crate::PromotedKind::{Cylinder, Plane};
        let tol = geom_core::Tol::witness();
        let flat = include_str!("../../step-export/tests/fixtures/loft_prism.step");
        let mut bulged = flat.to_owned();
        for (id, x) in [(82, "-1.75"), (85, "1.75")] {
            let row = |y| format!("#{id} = CARTESIAN_POINT('', ({x}, {y}, 1.0));");
            assert_eq!(bulged.matches(&row("-1.0")).count(), 1);
            bulged = bulged.replace(&row("-1.0"), &row("-1.0002"));
        }
        let file = crate::parse::parse_file(bulged.as_bytes()).unwrap();
        let (fine, coarse) = ((1e-6, Cylinder), (1e-3, Plane));
        for readings in [[fine, coarse], [coarse, fine]] {
            let r = resolver(&file, tol, 1_000);
            for (eps, _) in readings {
                let band = crate::interpret::FileBand::new(eps, tol).unwrap();
                r.read_in(168, 168, band)
                    .unwrap()
                    .face(
                        157,
                        104,
                        (
                            &mut BTreeMap::new(),
                            &mut BTreeMap::new(),
                            &mut crate::origin::Made::default(),
                        ),
                        &mut BTreeMap::new(),
                        &mut super::Citing::default(),
                    )
                    .unwrap();
            }
            let reported: Vec<_> = r
                .normalizations
                .borrow()
                .iter()
                .map(|n| match n.kind {
                    crate::NormalizationKind::SurfacePromotion { to, .. } => (n.face, Some(to)),
                    _ => (n.face, None),
                })
                .collect();
            assert_eq!(reported, readings.map(|(_, to)| (104, Some(to))));
        }
    }
}
