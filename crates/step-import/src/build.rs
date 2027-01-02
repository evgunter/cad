//! **The build** (`[import]`, D7 step 2): every edge's description chosen
//! at the file's band, and every cache built from it by the kernel's own
//! constructions.
//!
//! Interpretation hands this pass a shell whose surfaces are descriptions
//! and whose edges are still the file's statements: a printed carrier, its
//! derived interval, and printed vertex points ([`SolidSpec`], the
//! evidence). The pass answers the interpreted model ([`Shell`]), which
//! holds no value the file printed as a cache:
//!
//! 1. **Selection.** Each edge's description is read off its two faces'
//!    surfaces at the file band ([`FileBand`]), the printed carrier only
//!    choosing the component: a spline wall's boundary column or row it
//!    repeats, or runs along a piece of where a second wall's does too, the
//!    section of two distinct surfaces, their tangency, a
//!    periodic face's wrap edge, or a curve one surface holds.
//! 2. **Carriers.** Each description's carrier is constructed at the run's
//!    ε: the section nearest the printed carrier ([`topo::section_near`],
//!    the pair section for the pairs it serves), or before it a line or
//!    circle in closed form that the two share, tangent along it or not
//!    ([`geom_brep::shared_curves()`], [`SharedBeside`]),
//!    the wall's own iso ([`geom_brep::boundary_iso_u`]), the surface's own
//!    seam generator, or, between two faces of one round surface, a generator
//!    of it or its section by a plane through the built ends
//!    ([`plane_section`]). The printed carrier is then read on the built one
//!    over its trim, certified by locus for every pair of kinds
//!    ([`crate::on_built::printed_on`]). A
//!    printed carrier the file band reads off the built one is read once
//!    more where the two walls cross at a small angle, as the edge in its
//!    own right: within the band of both walls, and naming the piece of
//!    their section that was built, fitted or in closed form
//!    ([`own_piece`]); and so at any angle where a wall is a spline, the
//!    section told apart on its chart ([`beside_a_wall`]). One that is not
//!    refuses as the file's (D7: data no description satisfies within
//!    ε_in); a description the kernel cannot construct, or whose distance
//!    from the printed carrier its certificate cannot resolve, refuses
//!    not-yet-supported, naming the lane; one whose reading reached a cap
//!    refuses as spent.
//! 3. **Vertices.** Each vertex is the root of a surface around it along
//!    a built carrier through it that the surface does not hold
//!    ([`topo::root_along`]), or the end of a wall's side that it stands
//!    at; or, where only a spline wall or a spline edge fixes it, their
//!    crossing, proved within ε of every surface around it ([`crossed`]);
//!    else the foot of the printed point on its one carrier. Its move
//!    from the printed point is read at the file band and reported where
//!    it passes rounding.
//! 4. **Parameters.** Each edge's interval is its built ends read on its
//!    built carrier by the carrier's own inverse.
//!
//! Certification at ε is the adoption's ([`crate::adopt`]), through the
//! doors a native build uses.

use std::collections::BTreeMap;

use geom::{Curve3, Surface};
use geom_brep::section_domain::{
    Standing, clears_its_cuts, read_past_an_edge, read_widening, reads_the_domain, seed_shares,
};
use geom_brep::{ChartLine, Pcurve, SectionDomain};
use geom_core::interval::max_bound;
use geom_core::k_stats::decide;
use geom_core::work::RanOut;
use geom_core::{Margin, Point3, Sign, Tol, Vec3};

use crate::entities::{EdgeSpec, FaceSpec, SolidSpec, SurfaceRecord};
use crate::error::{BuildQuestion, BuiltEntity, StepImportError};
use crate::interpret::{AgreesAt, Reading, Rest};
use crate::interpret::{FileBand, Read};
use crate::on_built::printed_on;
use crate::stand_off::StandOff;
use crate::{FaceCensus, NormalizationKind, StructureNormalization};

/// One of an edge's two uses: the forward use's face (`Plus`, the
/// half-edge `he_plus` assembly realizes) or the reverse use's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Side {
    /// The forward use's face.
    Plus,
    /// The reverse use's face.
    Minus,
}

/// **An edge's description as selection chose it**, keyed by side rather
/// than by surface key: adoption names the keys.
#[derive(Clone, Debug)]
pub(crate) enum Description {
    /// The transverse section of the two surfaces, the component through
    /// the built carrier's middle.
    Intersection,
    /// The tangential contact of the two surfaces.
    Tangent,
    /// The section circle two walls of a pipe touch along, or the ruling two
    /// of a bar do, a row of both their charts
    /// ([`geom_brep::SharedCurveTag::Touching`]).
    SharedRow,
    /// A spline wall's iso, a boundary column or row or an interior row
    /// a plane holds ([`level_iso`]): its chart image on the built
    /// carrier's parameter.
    Iso {
        /// The wall.
        wall: Side,
        /// The image, boxed: an image is large beside the other variants.
        image: Box<Pcurve<f64>>,
    },
    /// A periodic face's wrap edge: its surface's own seam generator.
    Wrap,
    /// A curve one chart holds: in the plane of a plane × spline wall pair
    /// (the native rim's description), or inside the one surface two
    /// faces share.
    Chart {
        /// The chart.
        chart: Side,
    },
}

/// **One edge of the interpreted model**: its ends, its description, and
/// the caches built from it.
#[derive(Clone, Debug)]
pub(crate) struct Edge {
    /// The start vertex (the plus half's start).
    pub(crate) start: u64,
    /// The end vertex.
    pub(crate) end: u64,
    /// The description.
    pub(crate) description: Description,
    /// The built carrier, running start → end in increasing parameter.
    pub(crate) carrier: Curve3<f64>,
    /// The parameter at `start`.
    pub(crate) t0: f64,
    /// The parameter at `end`.
    pub(crate) t1: f64,
}

/// **One shell of the interpreted model** (module docs): the faces as
/// interpretation left them (each a kernel surface interpreted from its
/// record, and its loops by entity id), every edge's description and
/// built caches, and every built vertex point. No edge carrier, interval
/// or vertex holds a value the file printed; a vertex no edge ends at is
/// no vertex of the model and is left out.
#[derive(Debug)]
pub(crate) struct Shell<'a> {
    /// The solid record's entity id; for a void, its shell's.
    pub(crate) id: u64,
    /// The faces, in `CLOSED_SHELL` order.
    pub(crate) faces: &'a [FaceSpec],
    /// The surface records the faces wear.
    pub(crate) surfaces: &'a BTreeMap<u64, SurfaceRecord>,
    /// Every edge, keyed by `EDGE_CURVE` id.
    pub(crate) edges: BTreeMap<u64, Edge>,
    /// Every vertex's built point, keyed by `VERTEX_POINT` id.
    pub(crate) vertices: BTreeMap<u64, Point3<f64>>,
    /// What the edges on each printed curve entity hold
    /// ([`CurveHolders`]), which decides its `CurvePromoted` record.
    pub(crate) holders: CurveHolders,
}

/// **What the edges on each printed curve hold**, keyed by curve entity
/// and by the kind the edge's part reads it as (two parts may read one
/// spline as two kinds), over the edges whose printed carrier is analytic
/// (a promotion's, or a `LINE` or `CIRCLE` the file states): `spline` where such an edge's
/// built carrier is a spline the body holds instead (a wall's column,
/// [`column_match`]), `analytic` where it is ANY analytic carrier —
/// the printed one, or one the build constructed in its place (a
/// section's line, a re-anchored line). A promotion is reported where an
/// edge carries it (`crate::promotion_carried`).
#[derive(Clone, Debug, Default)]
pub(crate) struct CurveHolders {
    /// Curves an edge carries as a spline the body holds.
    pub(crate) spline: std::collections::BTreeSet<(u64, geom::CurveKind)>,
    /// Curves an edge carries as their analytic curve.
    pub(crate) analytic: std::collections::BTreeSet<(u64, geom::CurveKind)>,
}

impl CurveHolders {
    /// Both sets of `other` added to this one's.
    pub(crate) fn extend(&mut self, other: CurveHolders) {
        self.spline.extend(other.spline);
        self.analytic.extend(other.analytic);
    }
}

/// An edge mid-build: its description and carrier, before its ends are
/// built.
struct Chosen {
    description: Description,
    /// The built carrier; `None` while it waits on its ends
    /// ([`Deferred`]).
    carrier: Option<Curve3<f64>>,
    /// What builds the carrier from the edge's built ends, for an edge
    /// whose description is fixed by them.
    deferred: Option<Deferred>,
    /// Whether the carrier was built from both surfaces (a section, a
    /// tangency, a wall's iso, a seam): a vertex is rooted along such a
    /// carrier first.
    intrinsic: bool,
    /// For a wall's iso on a straight carrier: the wall parameter `a + b·t`
    /// at carrier parameter `t`, and whether the image is a column.
    iso: Option<IsoMap>,
    /// A straight edge whose carrier is the segment between its built
    /// ends.
    between_ends: bool,
    /// How far the printed carrier was certified to stand off `carrier`
    /// ([`printed_on`]), and the band that was read in, where the choice
    /// read it.
    stands: Option<Stands>,
}

/// How far a printed carrier was certified to stand off the built one.
#[derive(Clone, Copy, Debug)]
struct Stands {
    /// The distance, metres: a certified bound.
    off: f64,
    /// The band the two curves are read against each other in, where the
    /// printed one is the edge in its own right ([`own_piece`]); the file's
    /// where this is `None`.
    own: Option<geom_core::Band>,
}

impl Chosen {
    /// An edge described as `wall`'s iso `map`, carried on `carrier`, the
    /// whole iso ([`cap_row`], [`level_iso`]).
    fn wall_iso(wall: Side, carrier: Curve3<f64>, map: IsoMap) -> Self {
        Self {
            iso: Some(map),
            ..Self::built(
                Description::Iso {
                    wall,
                    image: Box::new(map.whole()),
                },
                carrier,
            )
        }
    }

    /// An edge whose description builds its carrier now.
    fn built(description: Description, carrier: Curve3<f64>) -> Self {
        Self {
            description,
            carrier: Some(carrier),
            deferred: None,
            intrinsic: true,
            iso: None,
            between_ends: false,
            stands: None,
        }
    }

    /// The choice with its certified distance from the printed carrier.
    fn standing(self, off: f64) -> Self {
        Self {
            stands: Some(Stands { off, own: None }),
            ..self
        }
    }
}

/// **A carrier its built ends fix**: a curve one surface holds, built once
/// the vertices it runs between are.
#[derive(Clone, Copy, Debug)]
enum Deferred {
    /// The surface's own generator through a built end, between two faces of
    /// one record.
    Generator,
    /// The same where one face stands on both sides: its seam, which runs
    /// where a period of the chart closes.
    Seam,
    /// The segment between the built ends, inside one plane.
    Segment,
    /// The section of the one surface by a plane through the built ends
    /// ([`plane_section`]), between two faces of one record, where no
    /// generator is the edge: the normal of the printed curve's own plane
    /// ([`printed_normal`]).
    Section(geom_core::UnitVec3<f64>),
}

/// A wall iso's image as a map of the carrier's parameter.
#[derive(Clone, Copy, Debug)]
struct IsoMap {
    /// The fixed chart coordinate: `u` of a column, `v` of a row.
    fixed: f64,
    /// Column (`u` fixed) or row (`v` fixed).
    column: bool,
    /// The running chart coordinate at carrier parameter `t`.
    running: Running,
}

/// **The running chart coordinate of a wall iso at carrier parameter
/// `t`.**
#[derive(Clone, Copy, Debug)]
enum Running {
    /// The carrier is the iso on its own parameter: `t`.
    Own,
    /// A straight carrier on its arc length: `from` at `t = 0`, `to` at
    /// `t = len`, each end exactly.
    Chord {
        /// The coordinate at `t = 0`.
        from: f64,
        /// The coordinate at `t = len`.
        to: f64,
        /// The chord's length.
        len: f64,
    },
    /// The carrier is the iso run back, reflected through 0
    /// (`geom::NurbsCurve3::reversed`): `−t`, exactly.
    Mirror,
}

/// **Builds one shell** (module docs). `moves` receives a record for each
/// vertex the build moved off its printed point, and for each edge whose
/// built carrier is not the printed one.
///
/// # Errors
///
/// An interpretation refusal where the file's statements are no
/// description at its band ([`StepImportError::Interpretation`]),
/// [`StepImportError::NotYetSupported`] where the kernel constructs none,
/// [`StepImportError::BuildEscalated`] where the run's band does not
/// decide a construction, and [`StepImportError::BuildSpent`] where a cap
/// of the kernel's is reached reading one.
pub(crate) fn build<'a>(
    solid: &'a SolidSpec,
    tol: Tol,
    file: FileBand,
    moves: &mut Vec<StructureNormalization>,
) -> Result<Shell<'a>, StepImportError> {
    let sides = edge_faces(solid)?;
    let mut chosen = choose_all(solid, &sides, tol, file)?;
    let vertices = build_vertices(solid, &sides, &mut chosen, tol, file, moves)?;
    let mut edges = BTreeMap::new();
    let mut holders = CurveHolders::default();
    for (
        id,
        Chosen {
            description,
            carrier,
            iso,
            between_ends,
            stands,
            ..
        },
    ) in chosen
    {
        let spec = &solid.edges[&id];
        let (p_start, p_end) = (vertices[&spec.start], vertices[&spec.end]);
        let Some(carrier) = carrier else {
            return Err(StepImportError::Topology {
                id,
                what: "internal: an edge whose carrier waits on ends the build did not reach",
            });
        };
        let (carrier, stands) = match between_ends {
            true => rebuilt_in_surface((carrier, stands), (p_start, p_end), spec, file),
            false => (carrier, stands),
        };
        let carrier = crate::signed_zero::plus_zero_curve(carrier);
        let moved_by = |carrier: &Curve3<f64>| {
            stands.map_or_else(|| printed_on(spec, carrier, file).sup, |stands| stands.off)
        };
        let moved_by =
            (carrier_sig(&carrier) != carrier_sig(&spec.carrier)).then(|| moved_by(&carrier));
        let whole = matches!(description, Description::Iso { .. });
        let (carrier, t0, t1) = params(
            id,
            carrier,
            (p_start, p_end),
            spec.start == spec.end,
            whole,
            (tol, file),
        )?;
        let own = stands.and_then(|stands| stands.own);
        let apart = cover_each_other(id, spec, (&carrier, (t0, t1)), own, file)?;
        let moved_by = moved_by.map(|by| by.max(apart));
        let description = match (description, iso) {
            (Description::Iso { wall, .. }, Some(map)) => Description::Iso {
                wall,
                image: Box::new(map.image(t0, t1)),
            },
            (other, _) => other,
        };
        if let Some(curve) = spec.curve
            && !matches!(spec.carrier, Curve3::Nurbs(_))
        {
            if matches!(carrier, Curve3::Nurbs(_)) {
                holders.spline.insert((curve, spec.carrier.kind()));
            } else {
                holders.analytic.insert((curve, spec.carrier.kind()));
            }
        }
        // Reported where the built carrier is not the printed one, by
        // value; the move is measured only then.
        if let Some(moved_by) = moved_by {
            moves.push(StructureNormalization {
                face: id,
                kind: NormalizationKind::CarrierBuilt { moved_by },
                file_census: FaceCensus::EMPTY,
                kernel_census: FaceCensus::EMPTY,
            });
        }
        edges.insert(
            id,
            Edge {
                start: spec.start,
                end: spec.end,
                description,
                carrier,
                t0,
                t1,
            },
        );
    }
    Ok(Shell {
        id: solid.id,
        faces: &solid.faces,
        surfaces: &solid.surfaces,
        edges,
        vertices,
        holders,
    })
}

impl IsoMap {
    fn image(self, t0: f64, t1: f64) -> Pcurve<f64> {
        // A chord's coordinate is held to the iso's own ends where the
        // map lands one unit of the last place past one: its arithmetic
        // rounds, so its image may step one place past the end, and that
        // step is the end. A coordinate farther out is left as it lands,
        // and certification reads it.
        let held = |x: f64, a: f64, b: f64| {
            let (lo, hi) = (a.min(b), a.max(b));
            if x < lo && x >= lo.next_down() {
                lo
            } else if x > hi && x <= hi.next_up() {
                hi
            } else {
                x
            }
        };
        let line = if self.column {
            ChartLine::column(self.fixed)
        } else {
            ChartLine::row(self.fixed)
        };
        // The carrier's own parameter and its reflection through 0 are
        // the maps `t` and `0 − t`, stated: neither reads the span.
        let (from, to, len) = match self.running {
            Running::Own => {
                return Pcurve::IsoLine {
                    line,
                    at0: 0.0,
                    rate: 1.0,
                };
            }
            Running::Mirror => {
                return Pcurve::IsoLine {
                    line,
                    at0: 0.0,
                    rate: -1.0,
                };
            }
            Running::Chord { from, to, len } => (from, to, len),
        };
        let at = |t: f64| held(from + (to - from) * (t / len), from, to);
        if self.column {
            Pcurve::iso_column(self.fixed, (at(t0), at(t1)), (t0, t1))
        } else {
            Pcurve::iso_row(self.fixed, (at(t0), at(t1)), (t0, t1))
        }
    }

    /// The image over the carrier's whole run, which an edge's
    /// description states until its ends are built and
    /// [`Self::image`] reads its span: a chord's `[0, len]`. The
    /// carrier's own parameter and its reflection do not read a span.
    fn whole(self) -> Pcurve<f64> {
        match self.running {
            Running::Own | Running::Mirror => self.image(0.0, 0.0),
            Running::Chord { len, .. } => self.image(0.0, len),
        }
    }
}

/// Each edge's two faces, by index: the forward use's, then the reverse
/// use's.
fn edge_faces(solid: &SolidSpec) -> Result<BTreeMap<u64, (usize, usize)>, StepImportError> {
    let mut found: BTreeMap<u64, (Option<usize>, Option<usize>)> = BTreeMap::new();
    for (fi, face) in solid.faces.iter().enumerate() {
        for l in &face.loops {
            for u in &l.uses {
                let slot = found.entry(u.edge).or_default();
                if u.forward {
                    slot.0 = Some(fi);
                } else {
                    slot.1 = Some(fi);
                }
            }
        }
    }
    solid
        .edges
        .keys()
        .map(|&id| match found.get(&id) {
            Some(&(Some(p), Some(m))) => Ok((id, (p, m))),
            _ => Err(StepImportError::Topology {
                id,
                what: "internal: an edge without one forward and one reverse use at the build",
            }),
        })
        .collect()
}

/// A section reading at the file's band that escalated, as edge `id`'s
/// refusal ([`crate::interpret::Refusal::section_in_band`]), or as
/// the build's escalation where its margin is no point value.
fn ambiguous(id: u64, source: &geom_core::Indeterminate, file: FileBand) -> StepImportError {
    match crate::interpret::Refusal::section_in_band(source, file.run_eps()) {
        Some(refusal) => file.refused(id, refusal),
        None => escalated(file, id, *source),
    }
}

/// The not-yet-supported refusal of edge `id`, read at the import door of
/// a file declaring `eps_in`.
pub(crate) fn unbuilt(
    file: FileBand,
    id: u64,
    what: String,
    lane: &'static str,
) -> StepImportError {
    not_yet(file, (BuiltEntity::Edge, id), what, lane)
}

/// [`unbuilt`] for an entity of either kind.
fn not_yet(
    file: FileBand,
    (entity, id): (BuiltEntity, u64),
    what: String,
    lane: &'static str,
) -> StepImportError {
    StepImportError::NotYetSupported {
        entity,
        id,
        what,
        lane,
        file: geom_core::FileCoincidence::new(file.eps_in()),
    }
}

/// The refusal of edge `id` whose construction `what` was being read when
/// a cap of the kernel's was reached.
pub(crate) fn spent(file: FileBand, id: u64, what: String, out: RanOut) -> StepImportError {
    spent_on(file, (BuiltEntity::Edge, id), what, out)
}

/// [`spent`] for an entity of either kind.
fn spent_on(
    file: FileBand,
    (entity, id): (BuiltEntity, u64),
    what: String,
    out: RanOut,
) -> StepImportError {
    StepImportError::BuildSpent {
        entity,
        id,
        what,
        out,
        file: geom_core::FileCoincidence::new(file.eps_in()),
    }
}

/// The refusal of edge `id` whose `what`, a construction read off a
/// section, the section refused as `e` for no escalation: a cap reached
/// as itself ([`spent`]), and every other cause as the lane that would
/// construct it ([`unbuilt`]). The causes are named one by one, so one the
/// section gains is placed here before it is told as a lane not written.
fn section_refused(
    file: FileBand,
    id: u64,
    what: String,
    lane: &'static str,
    e: geom_brep::SectionError,
) -> StepImportError {
    use geom_brep::SectionError as E;
    match e {
        E::Spent(out) => spent(file, id, what, out),
        E::Escalated(_)
        | E::ApexStandOff(_)
        | E::CoincidentSurfaces
        | E::WrongLane { .. }
        | E::DegenerateOperand { .. }
        | E::ConeAtTheBand { .. }
        | E::RoutesToGeneralRung { .. }
        | E::NoRegion { .. }
        | E::Carrier(_)
        | E::Size { .. }
        | E::Spiric(_)
        | E::Pinched { .. }
        | E::Unordered { .. }
        | E::NoMarch { .. }
        | E::Unaccounted { .. } => unbuilt(file, id, format!("{what}: {e}"), lane),
    }
}

/// The build's escalation at the run's band, for edge `id`.
fn escalated(file: FileBand, id: u64, source: geom_core::Indeterminate) -> StepImportError {
    escalated_at(
        file,
        (BuiltEntity::Edge, id),
        BuildQuestion::Meeting,
        source,
    )
}

/// The escalation at the run's band of a reading that edge `id`'s
/// surfaces touch along it.
fn untouched(file: FileBand, id: u64, source: geom_core::Indeterminate) -> StepImportError {
    escalated_at(
        file,
        (BuiltEntity::Edge, id),
        BuildQuestion::Tangency,
        source,
    )
}

/// The escalation at the run's band of a reading that edge `id`'s
/// surfaces meet along the circle that it is an arc of. Where they do, and
/// whether they touch there is what is undecided, either answer is one, and
/// it is the build's own question.
fn unshared(file: FileBand, id: u64, source: geom_core::Indeterminate) -> StepImportError {
    if source.predicate == geom_brep::SectionCircleRead::FlareTouch.erased() {
        return escalated(file, id, source);
    }
    escalated_at(
        file,
        (BuiltEntity::Edge, id),
        BuildQuestion::SharedCircle,
        source,
    )
}

/// The build's escalation of `question` for an entity of either kind.
fn escalated_at(
    file: FileBand,
    (entity, id): (BuiltEntity, u64),
    question: BuildQuestion,
    source: geom_core::Indeterminate,
) -> StepImportError {
    StepImportError::BuildEscalated {
        entity,
        id,
        question,
        source,
        file: geom_core::FileCoincidence::new(file.eps_in()),
    }
}

/// The pair `(a, b)` as the refusals name it: `its {a} and its {b}`.
fn pair_names(a: &Surface<f64>, b: &Surface<f64>) -> String {
    format!("its {} and its {}", a.kind().name(), b.kind().name())
}

/// The lane an edge between two records of one surface that
/// `crate::one_record` does not join waits on.
const ONE_LOCUS_LANE: &str = "one record of a surface stated twice that one_record does not join \
     (`work/importgate/an-edge-between-two-records-of-one-surface-one-record-does-not-join-refuses.md`)";

/// The refusal of edge `id` between two records of `surface`.
fn stated_twice(id: u64, surface: &Surface<f64>, file: FileBand) -> StepImportError {
    unbuilt(
        file,
        id,
        format!(
            "an edge between two records of one {}, a curve inside one surface the two records \
             state twice",
            surface.kind().name()
        ),
        ONE_LOCUS_LANE,
    )
}

/// Whether `band` reads the two walls as one surface.
fn one_locus(
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    region: &geom_brep::Reach<f64>,
    band: geom_core::Band,
) -> bool {
    matches!(
        geom_brep::pair_section(
            sa,
            sb,
            Some(region.ball()),
            Some(geom_brep::SsiLane::marched()),
            band
        ),
        Err(geom_brep::SectionError::CoincidentSurfaces)
    )
}

/// The lane a pair with no section construction waits on.
const SECTION_LANE: &str = "a section construction for this pair \
                            (`work/importgate/an-imported-edge-on-a-pair-the-c5-table-does-not-build-refuses.md`)";

/// The lane a vertex only an unsupported root fixes waits on.
const ROOT_LANE: &str = "a crossing of a spline wall, or along a spline edge, proved within ε of \
                         every surface around the vertex \
                         (`work/importgate/a-vertex-only-a-spline-wall-fixes-refuses-not-yet-supported.md`)";

/// The lane an edge whose printed curve is not certified beside the section
/// built for it waits on.
const BESIDE_LANE: &str = "a printed curve certified beside a spline wall's section \
                           (`geom_brep`'s `runs_beside`)";

/// The lane an edge printed near both its round walls, whose section has no
/// arc told apart beside it, waits on.
const TUBE_LANE: &str = "the tube about a printed curve that holds one arc of its walls' section \
                         (`geom_brep`'s `analytic_tube_radius`)";

/// The lane a curve inside one surface, no generator of it, waits on.
const ONE_SURFACE_LANE: &str = "a construction of a curve inside one surface \
                                (`work/importgate/a-curve-inside-one-wall-that-no-plane-cuts-refuses-at-import.md`)";

/// The lane a rim that its cap holds at the file's band alone waits on.
const RIM_LANE: &str = "an edge that is a wall's own end row, off its cap by less than ε_in and \
                        more than ε \
                        (`work/importgate/a-rounded-rim-that-crosses-its-cap-is-refused-as-a-file-that-misses-by-the-edges-length.md`)";

/// The lane a tangency with no closed-form locus waits on.
const TANGENT_LANE: &str = "a C7 tangent-locus construction for this pose \
                            (`work/importgate/an-imported-tangency-with-no-closed-form-locus-refuses.md`)";

/// **Every edge's description and carrier** ([`choose`]). A file is
/// imported at one ε_in, so where an edge's printed curve misses its
/// description the rest are read for theirs, and the first is refused with
/// the ε_in that reads every miss found as one ([`widen`]).
fn choose_all(
    solid: &SolidSpec,
    sides: &BTreeMap<u64, (usize, usize)>,
    tol: Tol,
    file: FileBand,
) -> Result<BTreeMap<u64, Chosen>, StepImportError> {
    let mut chosen = BTreeMap::new();
    let mut missed: Option<StepImportError> = None;
    for (&id, spec) in &solid.edges {
        match (choose(solid, id, spec, sides[&id], tol, file), &mut missed) {
            (Ok(choice), _) => {
                chosen.insert(id, choice);
            }
            (Err(refused), Some(first)) => widen(first, refused),
            (Err(mut refused), None) => {
                if found_miss(&mut refused).is_none() {
                    return Err(refused);
                }
                missed = Some(refused);
            }
        }
    }
    missed.map_or(Ok(chosen), Err)
}

/// The ε_in that `refused` offers for the misses found, and what it stands
/// before; `None` where it offers none.
fn found_miss(refused: &mut StepImportError) -> Option<(&mut f64, &mut Rest)> {
    match refused {
        StepImportError::Interpretation { refusal, .. } => refusal.found(),
        _ => None,
    }
}

/// `first`, a miss that is told in place of `other`: its ε_in reads that
/// one's miss as one too, and it says where that one is another refusal, or
/// a miss for which no ε_in is offered.
fn widen(first: &mut StepImportError, mut other: StepImportError) {
    let Some((eps_in, rest)) = found_miss(first) else {
        return;
    };
    let unoffered = match is_printed_miss(&other) {
        true => Rest::Miss,
        false => Rest::Refusal,
    };
    let held = match found_miss(&mut other) {
        Some((at, held)) => {
            *eps_in = max_bound(*eps_in, *at);
            *held
        }
        None => unoffered,
    };
    *rest = held.max(*rest);
}

/// Whether `refused` is a printed curve's proved miss of its edge's
/// description.
fn is_printed_miss(refused: &StepImportError) -> bool {
    matches!(refused, StepImportError::Interpretation { refusal, .. } if refusal.is_printed_miss())
}

/// `refused`, the first refusal of a file, and where it offers an ε_in the
/// one that the edges of `later` need too: the shells of the file that no
/// reading has come to, each with its ε_in. Only a refusal pays for it, and
/// no edge is read twice.
pub(crate) fn widened<'a>(
    mut refused: StepImportError,
    later: impl Iterator<Item = (&'a SolidSpec, f64)>,
    tol: Tol,
) -> StepImportError {
    if found_miss(&mut refused).is_none() {
        return refused;
    }
    for (shell, eps_in) in later {
        let read = FileBand::of_import(eps_in, false, tol)
            .and_then(|file| choose_all(shell, &edge_faces(shell)?, tol, file));
        if let Err(other) = read {
            widen(&mut refused, other);
        }
    }
    refused
}

/// **What a rung of the choice could not settle of an edge**, kept while the
/// rungs after it are read. A rung passes an edge on where its printed curve
/// is proved off the rung's own, and also where a bound or a search settled
/// neither way, which is no evidence of the file's: where no rung takes the
/// edge, and none proves that the file misses, that is the reason said
/// ([`Self::or`]).
struct Unread {
    id: u64,
    file: FileBand,
    /// The printed point of the edge's first vertex, where the edge is a
    /// shell's.
    vertex: Option<Point3<f64>>,
    why: Option<StepImportError>,
}

impl Unread {
    fn of(id: u64, file: FileBand) -> Self {
        Self {
            id,
            file,
            vertex: None,
            why: None,
        }
    }

    /// The first thing left unsettled, or `refused` where nothing was, or
    /// where it is a miss proved of the file: a proof is said before what is
    /// not known, and its ε_in with it.
    fn or(self, refused: StepImportError) -> StepImportError {
        match self.why {
            Some(why) if !is_printed_miss(&refused) => why,
            _ => refused,
        }
    }

    /// The printed carrier's certified distance from `built` over its whole
    /// trim, where that lies within the file's band ([`printed_on`]).
    fn lies_on(&mut self, spec: &EdgeSpec, built: &Curve3<f64>) -> Option<f64> {
        let off = printed_on(spec, built, self.file);
        let reads = |gap| self.file.read(Reading::EdgeOnDescription, gap) == Read::Zero;
        if reads(off.sup) {
            return Some(off.sup);
        }
        if reads(off.proved) {
            let why = || unsettled(self.file, self.id, PRINTED_FROM_BUILT, off);
            self.why.get_or_insert_with(why);
        }
        None
    }

    /// Whether the printed edge runs along a wall's iso at its middle.
    fn runs_along(&mut self, iso: &geom::NurbsCurve3<f64>, spec: &EdgeSpec) -> bool {
        let way = self.way(|p, band| spline_param(iso, p, band), |t| iso.deriv(t), spec);
        way == Some(Sign::Positive)
    }

    /// Which way the printed edge runs along a curve at its middle, zero
    /// where it runs across: the cosine of their tangents there, read at the
    /// file's band. The curve is given by the parameter of a point's foot on
    /// it, and by its derivative.
    fn way(
        &mut self,
        foot: impl FnOnce(Point3<f64>, geom_core::Band) -> Result<Option<f64>, RanOut>,
        deriv: impl FnOnce(f64) -> Vec3<f64>,
        spec: &EdgeSpec,
    ) -> Option<Sign> {
        let (mid, tangent) = spec.carrier.ders1(geom::mid_param(spec.t0, spec.t1));
        let along = match foot(mid, self.file.band()) {
            Ok(t) => deriv(t?),
            Err(out) => {
                let why = || spent(self.file, self.id, FOOT_READ.to_owned(), out);
                self.why.get_or_insert_with(why);
                return None;
            }
        };
        let cosine = along.dot(tangent) / (along.norm() * tangent.norm());
        decide(Reading::BuiltSense, Margin::of(cosine), self.file.band()).ok()
    }
}

/// [`choose_by`], refused with what a rung left unsettled where no rung
/// takes the edge.
fn choose(
    solid: &SolidSpec,
    id: u64,
    spec: &EdgeSpec,
    faces: (usize, usize),
    tol: Tol,
    file: FileBand,
) -> Result<Chosen, StepImportError> {
    let mut unread = Unread {
        vertex: solid.vertices.get(&spec.start).copied(),
        ..Unread::of(id, file)
    };
    choose_by(solid, spec, faces, tol, &mut unread).map_err(|refused| unread.or(refused))
}

/// **Selection and the carrier's construction** for one edge (module
/// docs, steps 1 and 2). Which description an edge is comes from its two
/// faces' surfaces, read at the file's band; the printed carrier only
/// picks the component.
fn choose_by(
    solid: &SolidSpec,
    spec: &EdgeSpec,
    (plus, minus): (usize, usize),
    tol: Tol,
    unread: &mut Unread,
) -> Result<Chosen, StepImportError> {
    let (id, file) = (unread.id, unread.file);
    let (sa, sb) = (solid.surface(plus), solid.surface(minus));
    let p_start = solid.vertices[&spec.start];
    let p_end = solid.vertices[&spec.end];
    let one_record = solid.faces[plus].record == solid.faces[minus].record;
    if let Some(chosen) = iso_of_wall(spec, (sa, sb), (p_start, p_end), one_record, unread)? {
        return Ok(chosen);
    }
    if one_record {
        return one_surface(id, sa, plus == minus, file);
    }
    let eps_band = geom_core::Band::linear(tol).map_err(|_| StepImportError::Topology {
        id,
        what: "the run's tolerance makes no band to build at",
    })?;
    let (region, extent) = posed(solid, id, spec, (plus, minus))?;
    let spline = |s: &Surface<f64>| s.spline_chart().is_some();
    if spline(sa) || spline(sb) {
        return spline_pair(
            spec,
            (sa, sb),
            (p_start, p_end),
            &region,
            extent,
            eps_band,
            unread,
        );
    }
    // Where the build finds no curve between two faces undecided as one
    // locus, what would decide the edge is whether they are one. A printed
    // curve off the one it found, and on no row that the walls share, keeps
    // its own refusal.
    let healed = [plus, minus]
        .iter()
        .any(|&fi| solid.surfaces[&solid.faces[fi].record].healed);
    let pair = (sa, sb);
    analytic_pair(spec, pair, healed, &region, extent, eps_band, unread).or_else(|refused| {
        let one = crate::one_record::undecided(solid, (plus, minus), file);
        if one.is_none()
            && !in_one_surface(&refused)
            && let Some(row) = shared_row(spec, pair, eps_band)
        {
            return Ok(row);
        }
        if is_printed_miss(&refused) {
            return Err(refused);
        }
        Err(one.unwrap_or(refused))
    })
}

/// **What the pose readings of edge `id`'s section are levered at**: the
/// region of its printed carrier over its trim, and how far its two faces
/// run.
fn posed(
    solid: &SolidSpec,
    id: u64,
    spec: &EdgeSpec,
    (plus, minus): (usize, usize),
) -> Result<(geom_brep::Reach<f64>, geom_brep::LeverBounds<f64>), StepImportError> {
    let (sa, sb) = (solid.surface(plus), solid.surface(minus));
    let span = (spec.t0, spec.t1);
    let region =
        geom_brep::Reach::of_span(&spec.carrier, span).map_err(|_| StepImportError::Topology {
            id,
            what: "an edge whose printed carrier has no region over its interval",
        })?;
    // The pose readings are levered at how far the edge's two faces run,
    // from below for a reading that builds on its definite sign and from
    // above for one that builds on its Zero ([`crate::reach::faces_run`]).
    let run = crate::reach::faces_run(solid, &[plus, minus]).map_err(|unread| match unread {
        crate::reach::NoRegion::Edge(edge) => StepImportError::Topology {
            id: edge,
            what: "an edge whose printed carrier has no region over its interval",
        },
        crate::reach::NoRegion::Face(face) => StepImportError::Topology {
            id: face,
            what: "a face whose surface reads no region of its boundary",
        },
        crate::reach::NoRegion::NoFace => {
            unreachable!("an edge's two faces were named")
        }
    })?;
    // A cone's pose readings are levered from its apex (the station of a
    // coaxial cylinder's circles is a distance from it): no diameter is a
    // reach from there, so each bound takes in the edge's reach from the
    // apex on its own side ([`geom_brep::edge_reach_bounds`]). Only the
    // half from below is consumed: no reader of `above` has a cone arm.
    let apexes = [sa, sb].into_iter().filter_map(|s| match *s {
        Surface::Cone(cone) => Some(cone.apex()),
        _ => None,
    });
    let extent = apexes.fold(run, |extent, apex| {
        // cover-reader: two-sided — the edge's reach from a cone's apex is read as bounds and each joins its side of the faces' run: the half from below levers readings that build on a definite sign and refuse on Zero, and on a line or a circle arc it is the cover's far distance itself, so a bigger cover there would decide a reading the band holds; on every other kind that half is the samples' and a bigger cover raises only the half from above
        let reach =
            geom_brep::edge_reach_bounds(&spec.carrier, span, apex, region.lever_from(apex));
        geom_brep::LeverBounds::Between {
            below: extent.below().max(reach.below()),
            above: extent.above().max(reach.above()),
        }
    });
    Ok((region, extent))
}

/// **An edge printed along a row of both its walls' charts**, where the
/// pair's own readings build no curve: two walls that meet a hair off
/// tangent are neither decided to cross nor to touch, and the edge a native
/// body stores there states the row, certified on both walls by incidence
/// alone ([`geom_brep::analytic_shared_row`]). The printed carrier is that
/// row, also where the build reads the walls tangent and finds the curve
/// that they touch along beside it. `None` where it does not certify on a
/// wall at the run's ε, and for two planes, whose line the build finds
/// wherever it reads them as two.
fn shared_row(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    eps_band: geom_core::Band,
) -> Option<Chosen> {
    if Surface::are_planes([sa, sb]) {
        return None;
    }
    let (t0, t1) = (spec.t0, spec.t1);
    let images = geom_brep::analytic_row_images([sa, sb], &spec.carrier, (t0, t1), eps_band)?;
    images
        .into_iter()
        .zip([sa, sb])
        .all(|(image, wall)| {
            geom_brep::PcurveCache::certify(image, t0, t1, &spec.carrier, wall, eps_band).is_ok()
        })
        .then_some(())?;
    Some(Chosen::built(Description::SharedRow, spec.carrier.clone()))
}

/// Whether `refused` is of an edge between two records of one surface.
fn in_one_surface(refused: &StepImportError) -> bool {
    matches!(refused, StepImportError::NotYetSupported { lane, .. } if *lane == ONE_LOCUS_LANE)
}

/// [`topo::section_near`] of the pair at `band`, through the printed
/// carrier: the section's component nearest it, or the verdict that
/// builds none.
fn read_section(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    region: &geom_brep::Reach<f64>,
    extent: geom_core::Lever<f64>,
    band: geom_core::Band,
) -> Result<Result<Curve3<f64>, topo::SectionVerdict>, geom_core::Indeterminate> {
    // Two planes meet in one line, which the section anchors at the plane
    // across it through its seed's middle: seeded at the world origin
    // along the printed direction, the anchor is the line's own point
    // nearest the origin, which the two planes alone fix, so the line's
    // construction reads no digit the file printed but its sense
    // ([`at_its_stored_point`]).
    let canonical;
    let planes = plane_normals(sa, sb).is_some();
    let seed = if planes {
        // A printed line's own direction, which its import adopted
        // (`unit_direction`); another carrier's tangent, its sense
        // all the seed reads.
        let dir = match &spec.carrier {
            Curve3::Line(line) => line.dir,
            other => geom_core::UnitVec3::along(other.deriv(geom::mid_param(spec.t0, spec.t1))),
        };
        canonical = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir,
        });
        (&canonical, (0.0, 0.0))
    } else {
        (&spec.carrier, (spec.t0, spec.t1))
    };
    let near = |(carrier, span): (&Curve3<f64>, (f64, f64)), wide| {
        let domain = SectionDomain::wider(region.ball(), wide);
        let over = topo::SectionOver { region, domain };
        let lane = Some(topo::SectionLane::f64());
        topo::section_near(lane, (sa, sb), (carrier, span), over, extent, band)
    };
    // A verdict answers: it is the section's own, and `served_pair` reads it.
    let section = if [sa, sb].iter().any(|s| s.spline_chart().is_some()) {
        // A spline wall's section takes no ball and is marched from the seed's
        // middle: a step's margin in the band is that march's, so it is asked
        // from another place on the edge.
        let from = |share: f64| {
            let (t0, t1) = (spec.t0, spec.t1);
            let half = (t1 - t0) * share.min(1.0 - share);
            let at = t0 + (t1 - t0) * share;
            let about = if share == 0.5 {
                (t0, t1)
            } else {
                (at - half, at + half)
            };
            near((&spec.carrier, about), 1.0)
        };
        read_widening(&seed_shares(), from, |got| match got {
            Ok(Err(verdict)) if verdict.march_in_band() => Standing::PassedOver,
            Ok(_) | Err(_) => Standing::Answers,
        })
    } else {
        read_past_an_edge(
            |wide| near(seed, wide),
            |got| match got {
                Err(source) if reads_the_domain(source) => Standing::PassedOver,
                Ok(_) | Err(_) => Standing::Answers,
            },
        )
    }?;
    Ok(section.map(|carrier| match carrier {
        Curve3::Line(line) if planes => Curve3::Line(at_its_stored_point(line)),
        carrier => carrier,
    }))
}

/// **A line that its surfaces state, held at the point stored for it, in the
/// session box** ([`geom_core::stored_point::of_line`]). The session-box
/// door asks a line's stored point
/// ([`geom_brep::session_box::stored_past_reach`]), and a slender cone's
/// apex, a cylinder's axis point moved out to its wall or the point nearest
/// the origin of a line past a corner can stand outside the box while the
/// edge is in it; a line with an edge in the box has a point there.
fn at_its_stored_point(line: geom::Line<f64>) -> geom::Line<f64> {
    geom::Line {
        origin: geom_core::stored_point::of_line(line.origin, line.dir.get()),
        dir: line.dir,
    }
}

/// A spline wall in the pair: against a round surface
/// [`round_against_wall`]'s, and otherwise the plane × wall or wall × wall
/// section, selected at the file's band and built at the run's, as an analytic
/// pair's is ([`analytic_pair`]). A cap's rim that is the wall's own
/// boundary row is that row ([`iso_of_wall`], taken before this).
fn spline_pair(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    ends: (Point3<f64>, Point3<f64>),
    region: &geom_brep::Reach<f64>,
    extent: geom_brep::LeverBounds<f64>,
    eps_band: geom_core::Band,
    unread: &mut Unread,
) -> Result<Chosen, StepImportError> {
    use topo::SectionVerdict as V;
    let (id, file) = (unread.id, unread.file);
    let plane = matches!(sa, Surface::Plane { .. }) || matches!(sb, Surface::Plane { .. });
    let both_spline = sa.spline_chart().is_some() && sb.spline_chart().is_some();
    if !plane && !both_spline {
        return round_against_wall(spec, (sa, sb), extent, eps_band, unread);
    }
    // **A cap's rim is the wall's own row**, so it is known in advance and
    // is stated as that row (`[edges]`), before a section is asked for one.
    // A section owes the proof that nothing else of the pair runs beside it,
    // which a wall that folds over its own rim, or meets the cap nearly
    // flat, does not give. The row is taken where the cap holds it at the
    // run's band, since the edge is built and certified there: a file that
    // rounds can print a wall that runs a little past its cap, whose rim is
    // the section and not the row. Where no section builds, the row that
    // the cap holds at the file's band is what is left.
    if let Some(rim) = cap_row(spec, (sa, sb), ends, eps_band, unread)? {
        return Ok(rim);
    }
    // The section builds on its pose readings' definite signs.
    let read = |band| read_section(spec, (sa, sb), region, extent.below(), band);
    // An escalation at the file's band is the file's ambiguity: its
    // statements do not decide the reading at their own precision.
    match read(file.band()).map_err(|source| ambiguous(id, &source, file))? {
        Ok(_) => {}
        Err(V::Tangent) => {
            return Err(unbuilt(
                file,
                id,
                format!(
                    "a tangency of {}, read at the file's band",
                    pair_names(sa, sb)
                ),
                TANGENT_LANE,
            ));
        }
        Err(verdict) => {
            if let Some(rim) = cap_row(spec, (sa, sb), ends, file.band(), unread)? {
                return Ok(rim);
            }
            return Err(unbuilt(
                file,
                id,
                format!(
                    "the section of {} near it, read at the file's band: {verdict}",
                    pair_names(sa, sb)
                ),
                SECTION_LANE,
            ));
        }
    }
    let carrier = match read(eps_band) {
        Ok(Ok(carrier)) => carrier,
        Ok(Err(verdict)) => {
            return Err(unbuilt(
                file,
                id,
                format!(
                    "the section of {} builds at the file's band and not at the run's: \
                     {verdict}",
                    pair_names(sa, sb)
                ),
                crate::snap::UNCATALOGUED_LANE,
            ));
        }
        Err(source) => return Err(escalated(file, id, source)),
    };
    if let Some(iso) = level_iso(spec, (sa, sb), extent.below(), eps_band, unread)? {
        return Ok(iso);
    }
    // A straight section is the line it is, where its spline reads as the
    // straight map ([`crate::recognize_curve::straight_map`]) at the run's
    // band: the line stands on the walls at the run, where a short piece of
    // a bowed section reads straight at a coarse file's band and its chord
    // leaves the wall. No committed row reaches this read with a re-timed
    // straight section: measured, a re-timed straight boundary row in a
    // cap plane — the case where a section IS a wall's row — refuses
    // first at the plane × wall section's limb 2
    // (`work/exch/a-retimed-straight-row-in-a-cap-plane-refuses-at-the-section.md`),
    // and the map reading is the gate here, not a row.
    let built = file.of_the_build();
    let carrier = match &carrier {
        Curve3::Nurbs(n) => {
            crate::recognize_curve::straight_map(n, built).map_or(carrier.clone(), |(line, _)| line)
        }
        _ => carrier,
    };
    let stands = on_wall_section(spec, (sa, sb), &carrier, extent.below(), unread)
        .map_err(|refused| rim_off_its_cap((id, spec), (sa, sb), refused, file))?;
    // A spline section the recognition does not certify straight at the
    // band (a marched branch's fit) is the segment between its built ends
    // where the section holds that chord ([`rebuilt_in_surface`]).
    let between_ends = matches!(carrier, Curve3::Nurbs(_));
    Ok(Chosen {
        between_ends,
        stands: Some(stands),
        ..Chosen::built(Description::Intersection, carrier)
    })
}

/// **The printed curve lies on the section built of a spline wall and
/// another surface** ([`on_description`]), or is the edge in its own right
/// ([`beside_a_wall`]): both are splines within ε of the section, so they
/// stand up to 2ε apart.
fn on_wall_section(
    spec: &EdgeSpec,
    walls: (&Surface<f64>, &Surface<f64>),
    built: &Curve3<f64>,
    extent: geom_core::Lever<f64>,
    unread: &Unread,
) -> Result<Stands, StepImportError> {
    let (id, file) = (unread.id, unread.file);
    match on_description(id, spec, built, file) {
        Ok(off) => Ok(Stands { off, own: None }),
        Err(refused) => beside_a_wall(id, spec, walls, built, extent, file)?.ok_or(refused),
    }
}

/// **The printed curve read as the edge itself** ([`own_piece`]) where a wall
/// is a spline, whose section is told apart on its chart.
///
/// **What it proves alone**: the printed trim lies within the file's band of
/// both surfaces and runs beside one arc of their section, the arc that the
/// built curve runs beside there too
/// ([`geom_brep::ImplicitSection::runs_beside`]); and the printed trim is
/// within the answered distance of `built`, which is inside the file's band's
/// escalation: a curve farther off than that is a miss, whatever it runs
/// beside. As for [`own_piece`], which stretch of `built` the edge is, and which
/// way it runs, is [`cover_each_other`]'s. An edge that is a whole loop is read
/// round the whole of both curves.
///
/// `None` where the printed curve is not the edge in its own right: it is no
/// spline, stands farther off than that, is not proved near both surfaces, or
/// runs beside another arc. [`on_description`]'s refusal says how far off it
/// is.
///
/// # Errors
///
/// What kept the question from an answer: a search that ran out, or a section
/// or a certificate not read, in its own words.
fn beside_a_wall(
    id: u64,
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    built: &Curve3<f64>,
    extent: geom_core::Lever<f64>,
    file: FileBand,
) -> Result<Option<Stands>, StepImportError> {
    let trim = (spec.t0, spec.t1);
    let middle = spec.carrier.mid_point(spec.t0, spec.t1);
    let on = |wall: &geom::NurbsSurface<f64>| wall_domain(wall, middle, extent);
    let (Curve3::Nurbs(printed), Curve3::Nurbs(section)) = (&spec.carrier, built) else {
        return Ok(None);
    };
    let Some(off) = lies_within(spec, built, printed_on(spec, built, file)) else {
        return Ok(None);
    };
    let zero = max_bound(off, file.band().zero());
    let Ok(own) = geom_core::Band::new(zero, file.band().escalate()) else {
        return Ok(None);
    };
    let not_read = |why: String| {
        let what = format!(
            "an edge whose printed curve stands up to {off:e} m off the curve built for it, and \
             is not read as the edge in its own right: {why}"
        );
        unbuilt(file, id, what, BESIDE_LANE)
    };
    // Which stretch is only where the built curve is certified, so its ends
    // are read as widely as the edge's cover is.
    let stretch = match span_on(built, spec, widely(own)) {
        Ok(Some(stretch)) => stretch,
        Ok(None) => return Err(not_read("its ends have no foot on that curve".to_owned())),
        Err(out) => return Err(spent(file, id, FOOT_READ.to_owned(), out)),
    };
    let refused = |e: geom_brep::SsiError| match e.ran_out() {
        Some(out) => {
            let what = format!("the section of {} beside it", pair_names(sa, sb));
            spent(file, id, what, out)
        }
        None => not_read(e.to_string()),
    };
    let (printed, section) = ((printed.as_ref(), trim), (section.as_ref(), stretch));
    let chart = geom_brep::ChartedNurbs::mint;
    let band = file.band();
    let (stated, fitted) = match (sa, sb) {
        (Surface::Nurbs(a), Surface::Nurbs(b)) => {
            let read = geom_brep::Section::of_charted((a, chart), (b, chart), on(a), band);
            let read = read.map_err(refused)?;
            (
                read.runs_beside(printed, middle),
                read.runs_beside(section, middle),
            )
        }
        (Surface::Nurbs(wall), other) | (other, Surface::Nurbs(wall)) => {
            let read = geom_brep::ImplicitSection::of_charted(other, (wall, chart), on(wall), band);
            let read = read.map_err(refused)?;
            (
                read.runs_beside(printed, middle),
                read.runs_beside(section, middle),
            )
        }
        _ => return Ok(None),
    };
    let beside = match stated {
        Err(e) if refused_off_the_walls(&e) => false,
        stated => stated.map_err(refused)? && fitted.map_err(refused)?,
    };
    Ok(beside.then_some(Stands {
        off,
        own: Some(own),
    }))
}

/// Whether a certificate refused a curve for its distance from the surfaces,
/// past the band or in it, and not for the arcs beside it.
const fn refused_off_the_walls(e: &geom_brep::SsiError) -> bool {
    use geom_brep::{SsiError, SsiLimb};
    match e {
        SsiError::WallImage(geom_brep::WallImageStop::OffWall { .. }) => true,
        SsiError::CertificateLimb { limb, .. } | SsiError::CertificateEscalated { limb, .. } => {
            !matches!(limb, SsiLimb::Tube | SsiLimb::ImageMiss)
        }
        _ => false,
    }
}

/// A band past the whole of `band`, for a foot that only places a point known
/// to stand within `band` of the curve.
fn widely(band: geom_core::Band) -> geom_core::Band {
    geom_core::Band::new(band.escalate(), 2.0 * band.escalate()).unwrap_or(band)
}

/// The domain a section on `wall` is read over about `mid`: the wall's
/// rectangle bounds the search and the slab is only checked, so it is the
/// ball about the middle that holds the wall's net.
fn wall_domain(
    wall: &geom::NurbsSurface<f64>,
    mid: Point3<f64>,
    extent: geom_core::Lever<f64>,
) -> geom_brep::SsiDomain {
    let reach = wall.control().iter().map(|p| p.distance(mid));
    geom_brep::SsiDomain {
        center: mid,
        half_extent: reach.fold(0.0, max_bound),
        extent: extent.length(),
        floor_scale: 1.0,
    }
}

/// **An edge between a spline wall and a cylinder, a cone, a sphere or a
/// torus** is the one branch of their section through the printed middle
/// ([`geom_brep::ImplicitSection::read_about`]), certified on the wall's
/// chart at the file's band and then built at the run's. The branch's chart
/// tube holds the middle's own state on the section, so no other branch is
/// taken for it however near it runs, and none of the others is read.
fn round_against_wall(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    extent: geom_brep::LeverBounds<f64>,
    eps_band: geom_core::Band,
    unread: &mut Unread,
) -> Result<Chosen, StepImportError> {
    let (id, file) = (unread.id, unread.file);
    let what = || format!("the section of {}", pair_names(sa, sb));
    let (side, wall, round) = match (sa, sb) {
        (Surface::Nurbs(wall), round) => (Side::Plus, wall, round),
        (round, Surface::Nurbs(wall)) => (Side::Minus, wall, round),
        _ => return Err(unbuilt(file, id, what(), SECTION_LANE)),
    };
    // The section of a surface that holds a side of the wall runs along that
    // side, where the wall ends and no branch is traced: the ring between two
    // spans of a loft, one of them read as a cone.
    if let Some(chosen) = side_piece(spec, &[(side, wall.as_ref())], unread)? {
        return Ok(chosen);
    }
    let mid = spec.carrier.mid_point(spec.t0, spec.t1);
    let domain = wall_domain(wall, mid, extent.below());
    let read = |band| {
        let wall = (wall.as_ref(), geom_brep::ChartedNurbs::mint);
        geom_brep::ImplicitSection::read_about(round, wall, domain, band, mid).flatten()
    };
    let refused = |e: geom_brep::SsiError, at_file: bool| match e {
        geom_brep::SsiError::Escalated { cause, .. } if at_file => ambiguous(id, &cause, file),
        e => march_refused(file, id, what(), e),
    };
    if file.band() != eps_band {
        read(file.band()).map_err(|e| refused(e, true))?;
    }
    match read(eps_band).map_err(|e| refused(e, false))? {
        geom_brep::SectionAt::Branch(branch) => {
            // The feet read here only place the printed curve on the branch:
            // how far it may stand from it is `on_wall_section`'s to say.
            let placing = widely(file.band());
            let built = running_placed(id, branch.carrier().clone(), spec, (file, placing))?;
            let carrier = of_one_turn(id, built, (spec, unread.vertex), (file, placing))?;
            let stands = on_wall_section(spec, (sa, sb), &carrier, extent.below(), unread)?;
            Ok(Chosen {
                stands: Some(stands),
                ..Chosen::built(Description::Intersection, carrier)
            })
        }
        geom_brep::SectionAt::Region(_) => Err(unbuilt(
            file,
            id,
            format!(
                "{}, which runs within the band of the wall's own side",
                what()
            ),
            SECTION_LANE,
        )),
    }
}

/// The refusal of edge `id` whose section `what` was not traced: the
/// build's escalation, a cap reached as itself, and every other cause as
/// the section's own lane.
fn march_refused(file: FileBand, id: u64, what: String, e: geom_brep::SsiError) -> StepImportError {
    match (e.ran_out(), e) {
        (_, geom_brep::SsiError::Escalated { cause, .. }) => {
            escalated_at(file, (BuiltEntity::Edge, id), BuildQuestion::Meeting, cause)
        }
        (Some(out), _) => spent(file, id, format!("the march of {what}"), out),
        (None, e) => unbuilt(file, id, format!("{what}: {e}"), SECTION_LANE),
    }
}

/// **A plane × wall section that is the wall's own iso** is stated as
/// that iso: where the wall's net is level in the plane's normal, the
/// section is the wall's row at the plane's root
/// ([`topo::plane_wall_level_row`]), known in advance, so the edge is
/// described as it ([`Description::Iso`]) and carried on the whole row,
/// on its own parameter or run back, uncut, as a cap's rim is
/// ([`cap_row`]). `None` where the section is no such row, or the row
/// reads as the straight map (the line rung below states it), or the
/// edge runs along it in neither sense.
///
/// **The ε concession.** "Level" is decided at the band, not bit for
/// bit (a placed net is level only to its rounding), so the iso is the
/// wall's exactly but lies within the band of the plane, not on it.
/// The readers that compare exactly read the iso against the *wall*:
/// QUAD, `spline_known` and [`iso_end`] compare its held coordinate
/// with the wall's domain sides, a chart fact the iso holds by
/// construction (a boundary row is held at its own coordinate, the
/// root at an exact end being that end). Its agreement with the plane
/// is read nowhere exactly: it is the edge's gap to its other face,
/// which the file's band already concedes for every section it states,
/// an `Intersection` as much as this.
fn level_iso(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    extent: geom_core::Lever<f64>,
    eps_band: geom_core::Band,
    unread: &mut Unread,
) -> Result<Option<Chosen>, StepImportError> {
    let (id, file) = (unread.id, unread.file);
    let (wall, plane, net) = match (sa, sb) {
        (Surface::Nurbs(net), Surface::Plane { frame, .. }) => (Side::Plus, *frame, net),
        (Surface::Plane { frame, .. }, Surface::Nurbs(net)) => (Side::Minus, *frame, net),
        _ => return Ok(None),
    };
    let middle = spec.carrier.mid_point(spec.t0, spec.t1);
    let Some(Ok(topo::LevelRow { fixed, at, row })) =
        topo::plane_wall_level_row(plane, net, middle, extent, eps_band)
            .map_err(|source| escalated(file, id, source))?
    else {
        return Ok(None);
    };
    if crate::recognize_curve::straight_map(&row, file.of_the_build()).is_some() {
        return Ok(None);
    }
    let Some((carrier, running)) = column_carrier(row, spec, unread) else {
        return Ok(None);
    };
    let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
    let off = on_description(id, spec, &carrier, file)?;
    let map = IsoMap {
        fixed: at,
        column: matches!(fixed, geom_brep::ChartAxis::U),
        running,
    };
    Ok(Some(Chosen::wall_iso(wall, carrier, map).standing(off)))
}

/// Two distinct analytic surfaces: a closed-form curve that they share and
/// the edge lies on ([`SharedBeside`]), or else their section, which the file
/// band chooses, crossing or tangency and the component, and the run builds.
/// `healed` says whether import moved either of the two
/// ([`crate::entities::SurfaceRecord::healed`]); nothing here moves one.
fn analytic_pair(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    healed: bool,
    region: &geom_brep::Reach<f64>,
    extent: geom_brep::LeverBounds<f64>,
    eps_band: geom_core::Band,
    unread: &mut Unread,
) -> Result<Chosen, StepImportError> {
    use topo::SectionVerdict as V;
    let (id, file) = (unread.id, unread.file);
    let shared = SharedBeside::of(spec, (sa, sb), healed, region, extent.above(), unread);
    match shared.holding_the_edge(eps_band) {
        Ok(Some(chosen)) => return Ok(chosen),
        Ok(None) => {}
        // Walls that the file reads as one surface touch everywhere, and
        // moving them to touch is no answer.
        Err(refused) => {
            let twice = !is_printed_miss(&refused) && one_locus((sa, sb), region, file.band());
            return Err(if twice {
                stated_twice(id, sa, file)
            } else {
                refused
            });
        }
    }
    // The section builds on its pose readings' definite signs.
    let read = |band| read_section(spec, (sa, sb), region, extent.below(), band);
    let section = || {
        // An escalation at the file's band is the file's ambiguity: its
        // statements do not decide the reading at their own precision.
        let at_file = read(file.band()).map_err(|source| ambiguous(id, &source, file))?;
        match at_file {
            // The file band builds the section; a run that builds another
            // verdict (a tangency, a pose it does not read coaxial) reads
            // apart a relation the file states that the snap catalogue
            // (`crate::snap`), run before this, did not make exact.
            Ok(_) => match read(eps_band) {
                Ok(Ok(carrier)) => {
                    let carrier = running_with(id, carrier, spec, file)?;
                    let stands = match on_description(id, spec, &carrier, file) {
                        Ok(off) => Stands { off, own: None },
                        // Two surfaces that cross at a small angle hold a
                        // curve near both a long way from their section.
                        Err(refused) => {
                            let own = own_piece((id, spec), (sa, sb), (&carrier, None), file)?;
                            let (off, band) = own.ok_or(refused)?;
                            Stands {
                                off,
                                own: Some(band),
                            }
                        }
                    };
                    Ok(Chosen {
                        stands: Some(stands),
                        ..Chosen::built(Description::Intersection, carrier)
                    })
                }
                Ok(Err(verdict)) => Err(unbuilt(
                    file,
                    id,
                    format!(
                        "the section of {} builds at the file's band and not at the run's: \
                         {verdict}",
                        pair_names(sa, sb)
                    ),
                    crate::snap::UNCATALOGUED_LANE,
                )),
                Err(source) => Err(escalated(file, id, source)),
            },
            // Any other answer is the section reading's consumer's to read;
            // a pair the reading reads elsewhere is its door's.
            Err(verdict) => served_pair(
                (id, spec, unread.vertex),
                (sa, sb),
                region,
                (file, eps_band),
                &shared,
                |door| {
                    match verdict {
                        V::Tangent => shared.tangent(eps_band),
                        // Two planes the file's band reads parallel meet in no
                        // line: the file's statements are no description there.
                        V::Unsupported { .. }
                            if matches!(door, geom_brep::ClosedDoor::PlanePlane)
                                && let Some(normals) = plane_normals(sa, sb) =>
                        {
                            let crossing =
                                normals.0.cross(normals.1).norm() * extent.below().length();
                            Err(file.refused(id, file.touching(Reading::PlanesCross, crossing)))
                        }
                        verdict => Err(unbuilt(
                            file,
                            id,
                            format!(
                                "the section of {} near it, read at the file's band: {verdict}",
                                pair_names(sa, sb)
                            ),
                            SECTION_LANE,
                        )),
                    }
                },
            ),
        }
    };
    section().map_err(|refused| shared.or_parted(refused))
}

/// A closed-form curve that an edge's two walls may share, and how far the
/// edge's printed carrier stands off it.
struct Candidate<'a> {
    curve: geom_brep::SharedCurve<'a, f64>,
    off: StandOff,
}

/// **The closed-form curves that an edge's walls may share**
/// ([`geom_brep::shared_curves()`]), as its printed carrier stands to them.
/// **The edge is read on a curve before the walls are asked whether they
/// share it**, so that a pair in the band refuses no edge that runs
/// elsewhere, and no curve goes before another but by how near the print
/// stands to it. All of it is read off the whole printed carrier
/// ([`joint_circle`]), so the arcs of one joint choose one curve.
///
/// **The run's band says whether the walls share a curve, also where the
/// file's leaves that open.** `[import]` refuses data that is ambiguous at
/// ε_in's scale where an interpretation has to be chosen and the geometry
/// moved to make it true. Here nothing is chosen and nothing moves: the
/// walls as the file prints them share the curve to the run's own ε, and
/// the printed edge lies on it. **That rests on no step between the file and
/// this reading moving a wall.** Where one did, the file's own band has to
/// read the curve too ([`Self::read`]).
struct SharedBeside<'a> {
    spec: &'a EdgeSpec,
    walls: (&'a Surface<f64>, &'a Surface<f64>),
    /// Whether import moved either wall.
    healed: bool,
    id: u64,
    file: FileBand,
    /// The curves that the printed carrier lies on at the file's band, those
    /// left undecided among them. One it is read to lie on goes before one
    /// that is undecided, then one that the walls alone place before one that
    /// stands where the edge is printed, and then the nearest first.
    on: Vec<Candidate<'a>>,
    /// The others, the nearest first: those it is clear of, and those that
    /// it is not settled whether it lies on.
    off: Vec<Candidate<'a>>,
}

impl<'a> SharedBeside<'a> {
    fn of(
        spec: &'a EdgeSpec,
        walls: (&'a Surface<f64>, &'a Surface<f64>),
        healed: bool,
        region: &geom_brep::Reach<f64>,
        extent: geom_core::Lever<f64>,
        unread: &mut Unread,
    ) -> Self {
        let (id, file) = (unread.id, unread.file);
        let whole = joint_circle(spec);
        // Halfway across a circle from the edge's start is its centre.
        let start = whole.carrier.eval(whole.t0);
        let across = whole.carrier.mid_point(whole.t0, whole.t1) - start;
        let beside = geom_brep::Beside {
            center: start + across * 0.5,
            line: spec.carrier.as_line(),
            middle: spec.carrier.mid_point(spec.t0, spec.t1),
        };
        let mut on = Vec::new();
        let mut off = Vec::new();
        for curve in geom_brep::shared_curves(walls.0, walls.1, &beside, region.ball(), extent) {
            let straight = |c: &Curve3<f64>| matches!(c, Curve3::Line(_));
            let round = |c: &Curve3<f64>| matches!(c, Curve3::Circle(_));
            // No circle lies along a line, so neither is measured.
            let apart = (straight(&spec.carrier) && round(curve.curve()))
                || (round(&spec.carrier) && straight(curve.curve()));
            if apart {
                off.push(Candidate {
                    curve,
                    off: StandOff {
                        sup: f64::INFINITY,
                        proved: 0.0,
                        ran_out: None,
                    },
                });
                continue;
            }
            let candidate = Candidate {
                off: printed_on(&whole, curve.curve(), file),
                curve,
            };
            if lies_on(candidate.off, unread) {
                on.push(candidate);
            } else {
                off.push(candidate);
            }
        }
        on.sort_by(|a, b| {
            let late = |c: &Candidate<'_>| {
                let read = file.read(Reading::EdgeOnDescription, c.off.sup) == Read::Zero;
                (!read, c.curve.as_printed())
            };
            (late(a).cmp(&late(b))).then(a.off.sup.total_cmp(&b.off.sup))
        });
        off.sort_by(|a, b| a.off.sup.total_cmp(&b.off.sup));
        Self {
            spec,
            walls,
            healed,
            id,
            file,
            on,
            off,
        }
    }

    /// `candidate` read at `band`, the run's. A wall that import moved is not
    /// the file's word, so a curve of one is read at the file's band as well:
    /// what that leaves undecided is, and what it reads apart is not shared.
    fn read(
        &self,
        candidate: &Candidate<'a>,
        band: geom_core::Band,
    ) -> Result<Option<(Curve3<f64>, geom_brep::SharedCurveTag)>, geom_brep::CurveUnread> {
        let read = candidate.curve.read(band)?;
        if self.healed && read.is_some() && candidate.curve.read(self.file.band())?.is_none() {
            return Ok(None);
        }
        Ok(read)
    }

    /// The edge on the first of the curves it lies on that the run reads the
    /// walls to share, or on the circle that they cross in as two cones about
    /// one axis, wherever it is printed: the two meet in no other curve on
    /// those nappes, so the edge misses it and the file is told by how much.
    /// `None` where the run reads that they share none of
    /// them.
    ///
    /// # Errors
    ///
    /// The first left undecided, where none is read; the printed edge off
    /// the one that is.
    fn holding_the_edge(&self, band: geom_core::Band) -> Result<Option<Chosen>, StepImportError> {
        if let Some(chosen) = self.first(self.on.iter(), band)? {
            return Ok(Some(chosen));
        }
        let cones = |c: &&Candidate<'_>| {
            c.curve.kind() == geom_brep::CurveKind::ConesCircle
                && matches!(self.read(c, band), Ok(Some(_)))
        };
        self.first(self.off.iter().filter(cones), band)
    }

    /// The edge on the first of `curves` that `band` reads the walls to
    /// share. A curve left undecided does not end the search, and is the
    /// answer where no other is read.
    fn first<'c>(
        &self,
        curves: impl Iterator<Item = &'c Candidate<'a>>,
        band: geom_core::Band,
    ) -> Result<Option<Chosen>, StepImportError>
    where
        'a: 'c,
    {
        use geom_brep::SharedCurveTag;
        let mut undecided = None;
        for candidate in curves {
            match self.read(candidate, band) {
                Ok(Some((curve, meeting))) => {
                    let description = match meeting {
                        SharedCurveTag::Sided | SharedCurveTag::SidedBeside => Description::Tangent,
                        SharedCurveTag::Touching => Description::SharedRow,
                        SharedCurveTag::Crossing => Description::Intersection,
                    };
                    let carrier = running_with(self.id, curve, self.spec, self.file)?;
                    let off = on_description(self.id, self.spec, &carrier, self.file)?;
                    return Ok(Some(Chosen::built(description, carrier).standing(off)));
                }
                Ok(None) => {}
                Err(why) => {
                    undecided.get_or_insert((candidate, why));
                }
            }
        }
        undecided.map_or(Ok(None), |(candidate, why)| {
            Err(self.unread(candidate, why, band))
        })
    }

    /// The refusal of an edge on a curve that the run does not read.
    fn unread(
        &self,
        candidate: &Candidate<'_>,
        why: geom_brep::CurveUnread,
        band: geom_core::Band,
    ) -> StepImportError {
        use geom_brep::CurveKind;
        let (id, file) = (self.id, self.file);
        let source = match why {
            geom_brep::CurveUnread::Undecided(source) => source,
            geom_brep::CurveUnread::Refused(e) => {
                return section_refused(
                    file,
                    id,
                    format!("the tangency of {}", pair_names(self.walls.0, self.walls.1)),
                    TANGENT_LANE,
                    e,
                );
            }
        };
        // Undecided at the file's own precision as well, it is the file that
        // does not say, where a finer one could.
        let of_the_file = || match candidate.curve.read(file.band()) {
            Err(geom_brep::CurveUnread::Undecided(source)) => Some(ambiguous(id, &source, file)),
            _ => None,
        };
        match candidate.curve.kind() {
            // A finer tolerance tells two cones' axes apart, and two rulings
            // that the walls cross in this close beside each other.
            CurveKind::ConesCircle => of_the_file().unwrap_or_else(|| escalated(file, id, source)),
            CurveKind::ConeRuling if cross_there(self.walls, band) => {
                of_the_file().unwrap_or_else(|| escalated(file, id, source))
            }
            CurveKind::Ruling | CurveKind::EllipticRuling | CurveKind::Parallel(_) => {
                of_the_file().unwrap_or_else(|| untouched(file, id, source))
            }
            // Read finer, these only stand further apart: touching alone
            // joins them.
            CurveKind::ConeRuling | CurveKind::Leg => untouched(file, id, source),
            CurveKind::Joint => unshared(file, id, source),
        }
    }

    /// Whether the edge is printed on a curve of its walls' own: one that
    /// they alone place, or one that stands where the edge is printed and
    /// that the file reads them to share there, or leaves undecided.
    fn on_its_own(&self) -> bool {
        self.on
            .iter()
            .any(|c| !c.curve.as_printed() || !matches!(c.curve.read(self.file.band()), Ok(None)))
    }

    /// **The edge of walls whose section the file's band reads tangent**,
    /// where it lies on no curve that the run reads them to share. It is
    /// refused by what they are along the curve that it lies on, or along
    /// the nearest where it lies on none, and is told how far it misses that
    /// one where they touch there. **Another that they touch along says
    /// nothing of it.** Walls that touch along neither are a pair that the
    /// snap catalogue (`crate::snap`), run before this, has no construction
    /// for, or one with no closed form.
    fn tangent(&self, eps_band: geom_core::Band) -> Result<Chosen, StepImportError> {
        use geom_brep::CurveKind;
        let own = self.on_its_own();
        // Of a kind that walls are only ever tangent along.
        let touches = |c: &&Candidate<'_>| match c.curve.kind() {
            CurveKind::Ruling
            | CurveKind::EllipticRuling
            | CurveKind::Parallel(_)
            | CurveKind::Leg
            | CurveKind::ConeRuling => true,
            CurveKind::Joint | CurveKind::ConesCircle => false,
        };
        let nearest = self.off.iter().find(touches).filter(|_| !own);
        if let Some(chosen) = self.first(nearest.into_iter(), eps_band)? {
            return Ok(chosen);
        }
        let (id, file) = (self.id, self.file);
        let mut at_file = false;
        for candidate in self.on.iter().chain(nearest) {
            match candidate.curve.read(file.band()) {
                Ok(shared) => at_file |= shared.is_some(),
                Err(geom_brep::CurveUnread::Undecided(source)) => {
                    return Err(ambiguous(id, &source, file));
                }
                Err(geom_brep::CurveUnread::Refused(_)) => {}
            }
        }
        let names = pair_names(self.walls.0, self.walls.1);
        let legs = geom_brep::curve_kinds(self.walls.0.kind(), self.walls.1.kind())
            .contains(&CurveKind::Leg);
        let (what, lane) = if at_file {
            (
                format!("{names} read tangent at the file's band and not at the run's"),
                crate::snap::UNCATALOGUED_LANE,
            )
        } else if legs {
            (
                format!(
                    "a tangency of {names} along no circle of theirs (they read neither as \
                     tangent about one axis nor as sharing a section circle)"
                ),
                TANGENT_LANE,
            )
        } else if [self.walls.0, self.walls.1].map(|s| s.section_radii().is_some()) == [true; 2]
            && (self.on.iter()).any(|c| c.curve.kind() == CurveKind::EllipticRuling)
        {
            // The edge may lie on a second touch, which the reading of the one
            // line says nothing of. A plane touches a wall along one line only.
            (
                format!(
                    "a tangency of {names}, which may touch along more than the one line that is \
                     read"
                ),
                TANGENT_LANE,
            )
        } else if own || nearest.is_some() {
            (
                format!("a tangency of {names} along no curve that the edge lies on"),
                TANGENT_LANE,
            )
        } else {
            (
                format!("a tangency of {names} with no closed-form locus"),
                TANGENT_LANE,
            )
        };
        Err(unbuilt(file, id, what, lane))
    }

    /// `refused`, the section's, or what a curve that the edge lies on says
    /// where the run reads the walls not to share it: the file's own
    /// ambiguity, where its band leaves that undecided, or that two cones the
    /// file reads on one axis are apart at the run's. A miss proved of the
    /// file is said first.
    fn or_parted(&self, refused: StepImportError) -> StepImportError {
        if is_printed_miss(&refused) {
            return refused;
        }
        let said = |candidate: &Candidate<'_>| match candidate.curve.read(self.file.band()) {
            Err(geom_brep::CurveUnread::Undecided(source)) => {
                Some(ambiguous(self.id, &source, self.file))
            }
            Ok(Some(_)) if candidate.curve.kind() == geom_brep::CurveKind::ConesCircle => {
                Some(unbuilt(
                    self.file,
                    self.id,
                    format!(
                        "the circle that {} cross in is theirs at the file's band and not at \
                         the run's",
                        pair_names(self.walls.0, self.walls.1)
                    ),
                    crate::snap::UNCATALOGUED_LANE,
                ))
            }
            _ => None,
        };
        self.on.iter().find_map(said).unwrap_or(refused)
    }
}

/// Whether the printed edge, `off` a candidate, lies on it, read at the
/// file's band; not where it is clear of it, and not where the distance is
/// settled neither way: the readings after this one answer, and where they
/// do not, that is why.
fn lies_on(off: StandOff, unread: &mut Unread) -> bool {
    match standing_on(unread.id, off, unread.file) {
        Err(
            why @ (StepImportError::NotYetSupported { .. } | StepImportError::BuildSpent { .. }),
        ) => {
            unread.why.get_or_insert(why);
            false
        }
        Err(StepImportError::Interpretation {
            refusal: crate::interpret::Refusal::EvidenceMiss { .. },
            ..
        }) => false,
        // An edge that the file leaves undecided on a curve is refused only
        // on one that the walls share.
        _ => true,
    }
}

/// Whether walls whose shared ruling is undecided might be joined by
/// crossing on it, and so by a finer tolerance: the refusal's lever and no
/// more. An apex in the band stands off the wall, which a finer one only
/// reads further off, so only touching joins those.
fn cross_there((sa, sb): (&Surface<f64>, &Surface<f64>), band: geom_core::Band) -> bool {
    matches!(geom_brep::may_cross_on_a_ruling(sa, sb, band), Ok(true))
}

/// **What a joint is read by: the whole printed circle that `spec` is an
/// arc of**, and the edge itself where it is printed on none. The arcs of one
/// joint are one circle's, so they answer alike, as two built on two circles
/// would part; an arc alone may stand nearer to a circle than its neighbour.
fn joint_circle(spec: &EdgeSpec) -> std::borrow::Cow<'_, EdgeSpec> {
    match spec.carrier.period() {
        Some(turn) => std::borrow::Cow::Owned(EdgeSpec {
            t1: spec.t0 + turn.length(),
            ..spec.clone()
        }),
        None => std::borrow::Cow::Borrowed(spec),
    }
}

/// The two normals of a pair of planes; `None` for any other pair.
fn plane_normals(a: &Surface<f64>, b: &Surface<f64>) -> Option<(Vec3<f64>, Vec3<f64>)> {
    match (a, b) {
        (
            Surface::Plane {
                frame: plane_frame_2,
                ..
            },
            Surface::Plane {
                frame: plane_frame, ..
            },
        ) => {
            let n1 = plane_frame_2.axis();
            let n2 = plane_frame.axis();
            Some((n1, n2))
        }
        _ => None,
    }
}

/// A pair the offset's closed forms do not carry: the pair section's
/// classification at the file band, and the run's carried component
/// through the printed middle. The edge is the pair's tangency only where
/// a tangency decided the arm and the printed middle lies on no crossing
/// component. It reads every refusal of the offset's lane on a pair the
/// section value builds, a miss or a tie among them. A pair the section
/// value reads elsewhere is `elsewhere`'s, handed the door it named.
fn served_pair(
    (id, spec, vertex): (u64, &EdgeSpec, Option<Point3<f64>>),
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    region: &geom_brep::Reach<f64>,
    (file, eps_band): (FileBand, geom_core::Band),
    shared: &SharedBeside<'_>,
    elsewhere: impl FnOnce(geom_brep::ClosedDoor) -> Result<Chosen, StepImportError>,
) -> Result<Chosen, StepImportError> {
    let lane = || Some(geom_brep::SsiLane::marched());
    let over = |wide, band| {
        let ball = region.ball();
        geom_brep::pair_section_listed(
            sa,
            sb,
            (ball, SectionDomain::wider(ball, wide)),
            lane(),
            band,
        )
    };
    let refused = |refusal: &geom_brep::SectionError| match refusal {
        geom_brep::SectionError::Escalated(margin) if reads_the_domain(&margin.reading()) => {
            Standing::PassedOver
        }
        _ => Standing::Answers,
    };
    let classified = |section: Result<_, geom_brep::SectionError>,
                      at_file: bool|
     -> Result<geom_brep::SectionRead<f64>, StepImportError> {
        match section {
            Ok(read) => Ok(read),
            Err(geom_brep::SectionError::Escalated(source)) if at_file => {
                Err(ambiguous(id, &source, file))
            }
            Err(geom_brep::SectionError::Escalated(margin)) => {
                Err(escalated(file, id, margin.reading()))
            }
            Err(geom_brep::SectionError::CoincidentSurfaces) => Err(stated_twice(id, sa, file)),
            Err(e) => Err(section_refused(
                file,
                id,
                format!("the section of {}", pair_names(sa, sb)),
                SECTION_LANE,
                e,
            )),
        }
    };
    let section = read_past_an_edge(
        |wide| over(wide, file.band()),
        |got| got.as_ref().map_or_else(refused, |_| Standing::Answers),
    );
    let at_file = match classified(section, true)? {
        geom_brep::SectionRead::Built(section) => section,
        geom_brep::SectionRead::Elsewhere(door) => return elsewhere(door),
    };
    let tangency = at_file
        .decided()
        .iter()
        .any(|z| matches!(z.decision, geom_brep::SectionDecision::Tangency(_)));
    let mid = spec.carrier.mid_point(spec.t0, spec.t1);
    // Which component the printed middle lies on.
    let on_crossing = |carried: &geom_brep::CarriedSection<f64>| match carried
        .site(mid, file.band())
    {
        Ok(geom_brep::SiteReading::OnArc(foot)) => Some(foot.component),
        // A joint is a spline wall's, whose edges another reader chooses.
        Ok(geom_brep::SiteReading::AtNode(_) | geom_brep::SiteReading::AtJoint(_)) | Err(_) => None,
    };
    let (section, carried) = read_past_an_edge(
        |wide| {
            let section = over(wide, eps_band);
            let carried = match &section {
                Ok(geom_brep::SectionRead::Built(section)) => {
                    let carried = section.carry(lane(), eps_band);
                    let on_it = carried.as_ref().ok().and_then(&on_crossing);
                    Some((carried, on_it))
                }
                _ => None,
            };
            (section, carried)
        },
        |(section, carried)| match (section, carried) {
            (Err(e), _) => refused(e),
            (Ok(_), Some((Ok(carried), Some(at)))) => {
                let component = carried.components()[*at].carrier().curve();
                match cut_beside(component, spec, file) {
                    true => Standing::Cut,
                    false => Standing::Answers,
                }
            }
            // A branch that does not certify can fail past the edge, where two
            // walls run on toward a tangency.
            (Ok(_), Some((Err(_), _))) => Standing::PassedOver,
            (Ok(_), _) => Standing::Answers,
        },
    );
    let (geom_brep::SectionRead::Built(_), Some((carried, on_it))) =
        (classified(section, false)?, carried)
    else {
        return Err(unbuilt(
            file,
            id,
            format!(
                "the section of {} builds at the file's band and not at the run's",
                pair_names(sa, sb)
            ),
            crate::snap::UNCATALOGUED_LANE,
        ));
    };
    let on_it = on_it.and_then(|at| Some(&carried.as_ref().ok()?.components()[at]));
    let Some(found) = on_it else {
        if tangency {
            return shared.tangent(eps_band);
        }
        return Err(match carried {
            Err(geom_brep::CarryError::Refused(geom_brep::CarryRefusal::March(
                geom_brep::SsiError::Escalated { cause, .. },
            ))) => escalated_at(file, (BuiltEntity::Edge, id), BuildQuestion::Meeting, cause),
            Err(geom_brep::CarryError::Escalated(source)) => escalated(file, id, source.reading()),
            Err(e) => match e.ran_out() {
                Some(out) => spent(
                    file,
                    id,
                    format!("the march of the section of {}", pair_names(sa, sb)),
                    out,
                ),
                None => unbuilt(
                    file,
                    id,
                    format!(
                        "the section of {} carries no component: {e}",
                        pair_names(sa, sb)
                    ),
                    SECTION_LANE,
                ),
            },
            Ok(carried) => {
                // The printed middle proved past the file's band from every
                // component: the file's statements are no description there.
                let least = |a: f64, b: f64| geom_core::interval::min_bound(a, b);
                let read = carried
                    .components()
                    .iter()
                    .map(|c| (c.carrier().curve(), distance_to(c.carrier(), mid, file)));
                let read: Vec<_> = read.collect();
                let proved = read
                    .iter()
                    .fold(f64::INFINITY, |lower, (_, off)| least(lower, off.lower));
                let nearest = read
                    .iter()
                    .min_by(|(_, a), (_, b)| a.upper.total_cmp(&b.upper));
                proved_off(id, proved, file, || {
                    nearest.map_or(AgreesAt::NotOffered, |&(carrier, off)| {
                        let off = StandOff {
                            sup: off.upper,
                            proved: off.lower,
                            ran_out: None,
                        };
                        agrees_at(spec, carrier, off, file)
                    })
                })?;
                unbuilt(
                    file,
                    id,
                    format!(
                        "the printed carrier's middle names no one component of the section of \
                         {}",
                        pair_names(sa, sb)
                    ),
                    SECTION_LANE,
                )
            }
        });
    };
    let component = found.carrier().curve();
    let refused = match running_with(id, component.clone(), spec, file)
        .and_then(|built| of_one_turn(id, built, (spec, vertex), (file, file.band())))
        .and_then(|carrier| Ok((on_description(id, spec, &carrier, file)?, carrier)))
    {
        Ok((off, carrier)) => {
            return Ok(Chosen::built(Description::Intersection, carrier).standing(off));
        }
        Err(refused) => refused,
    };
    let tube = found
        .certificate()
        .and_then(|proof| proof.limbs()?.tube.radius());
    let own = match tube {
        Some(tube) => own_piece((id, spec), (sa, sb), (component, Some(tube)), file)?,
        None => None,
    };
    let Some((off, band)) = own else {
        return Err(refused);
    };
    let Some(built) = running_beside(component, spec, band) else {
        return Err(refused);
    };
    let Ok(carrier) = of_one_turn(id, built, (spec, vertex), (file, band)) else {
        return Err(refused);
    };
    let stands = Some(Stands {
        off,
        own: Some(band),
    });
    Ok(Chosen {
        stands,
        ..Chosen::built(Description::Intersection, carrier)
    })
}

/// A marched loop is periodic, and its edge is an arc of it, read on a
/// clamped spline of one turn ([`opened`]); any other curve as it is.
fn of_one_turn(
    id: u64,
    built: Curve3<f64>,
    printed: (&EdgeSpec, Option<Point3<f64>>),
    (file, band): (FileBand, geom_core::Band),
) -> Result<Curve3<f64>, StepImportError> {
    let Curve3::Periodic(p) = built else {
        return Ok(built);
    };
    let turn = opened(id, &p, printed, (file, band, crate::stand_off::tubes))?;
    Ok(Curve3::Nurbs(std::sync::Arc::new(turn)))
}

/// **The printed curve read as the edge itself** (D7 step 2): an edge of
/// two surfaces is described by the two and by which piece of their section
/// it is, so a printed curve near both walls and naming that piece is
/// near what it describes, however far it stands from `built`. Where the
/// walls cross at a small angle, two curves each within the band of both
/// stand apart by the band over the angle's sine.
///
/// **What it proves alone**: the printed trim lies within the file's band
/// of both walls; one arc of their section runs it from end to end in its
/// tube ([`geom_brep::analytic_tube_radius`]); that arc is of the piece that
/// `built` stands for; and the printed trim is within the answered distance of
/// `built`. The answered band has that distance for its zero, and lies whole
/// inside the printed tube.
///
/// **Which piece `built` stands for** is read by what it is:
///
/// - a whole component of the section, fitted, and alone with it in a tube of
///   the radius `round_built`: the piece with a point in both tubes
///   ([`one_piece`]);
/// - the section itself, in closed form, where `round_built` is `None`: its own
///   points beside the printed trim are points of the section in the printed
///   tube, so of its one arc. The printed curve then stands inside the file's
///   band's escalation of it too: a curve farther off a known section than that
///   is a miss, however small the angle.
///
/// **It says nothing of which stretch of `built` the edge is**, nor which
/// way it runs: two arcs of a loop join the same two ends.
/// [`cover_each_other`] reads that, of the trim once it is cut.
///
/// `None` where the printed curve is no spline, is not proved near both walls,
/// or stands for another piece, or farther off than that.
///
/// # Errors
///
/// What kept the arcs beside a curve near both walls from being told apart, in
/// the certificate's words.
fn own_piece(
    (id, spec): (u64, &EdgeSpec),
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    (built, round_built): (&Curve3<f64>, Option<f64>),
    file: FileBand,
) -> Result<Option<(f64, geom_core::Band)>, StepImportError> {
    let Curve3::Nurbs(printed) = &spec.carrier else {
        return Ok(None);
    };
    let turn = match built {
        Curve3::Periodic(p) => Curve3::Nurbs(std::sync::Arc::new(p.base_opening())),
        other => other.clone(),
    };
    let trim = (spec.t0, spec.t1);
    let round_printed = match geom_brep::analytic_tube_radius(printed, trim, sa, sb, file.band()) {
        Ok(radius) => radius,
        Err(e) if tube_off_the_walls(&e) => return Ok(None),
        Err(e) => {
            let what = format!(
                "an edge whose printed curve is near {} and off the curve built for it, and is \
                 not read as the edge in its own right: {e}",
                pair_names(sa, sb)
            );
            return Err(unbuilt(file, id, what, TUBE_LANE));
        }
    };
    let Some(within) = lies_within(spec, &turn, printed_on(spec, &turn, file)) else {
        return Ok(None);
    };
    // Read once more at a band of its own size, which settles how loose
    // the bound is.
    let off = crate::on_built::printed_within(spec, &turn, within)
        .sup
        .min(within);
    let zero = max_bound(off, file.band().zero());
    let past = match round_built {
        Some(_) => zero * file.band().k(),
        None => file.band().escalate(),
    };
    let Ok(band) = geom_core::Band::new(zero, past.min(round_printed)) else {
        return Ok(None);
    };
    let middle = spec.carrier.mid_point(spec.t0, spec.t1);
    let one =
        round_built.is_none_or(|round| one_piece(middle, (round_printed, round), off, (sa, sb)));
    Ok(one.then_some((off, band)))
}

/// Whether [`geom_brep::analytic_tube_radius`] refused a curve for its
/// distance from the walls, past the band, in it, or not bounded inside it or
/// at all, and not for the arcs beside it: nothing is proved near both walls
/// there, and the curve's own miss is what there is to say.
const fn tube_off_the_walls(e: &geom_brep::AnalyticRung3Refusal) -> bool {
    use geom_brep::AnalyticRung3Refusal as A;
    matches!(
        e,
        A::Limb { .. }
            | A::KernelLimit { .. }
            | A::Stalled { .. }
            | A::NoOffsetBound { .. }
            | A::CarrierEnclosure(_)
            | A::PastReach { .. }
            | A::Escalated {
                operand: Some(_),
                ..
            }
    )
}

/// **Whether two curves, each alone with one arc of the walls' section in a
/// tube of its own radius, stand for one piece of it**: a point of the
/// section is proved in both tubes, about `at`, a point of the first curve
/// within `off` of the second. That the first curve's tube holds the second
/// does not say it: the second's arc is known only to be in the second's
/// tube, which may reach past the first's.
fn one_piece(
    at: Point3<f64>,
    (round_first, round_second): (f64, f64),
    off: f64,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
) -> bool {
    let both = round_first.min(-geom_core::interval::add_up(-round_second, off));
    geom_brep::section_point_within(at, both, sa, sb)
}

/// **`built` turned to run with the printed edge**, read off the places on it
/// of three of the edge's points, at its start, a third along and two thirds
/// along: which way round a loop they come in that order. A tangent of the
/// printed curve says no such thing where the curve turns back on itself.
/// `None` where a foot does not resolve at `band`.
fn running_beside(
    built: &Curve3<f64>,
    spec: &EdgeSpec,
    band: geom_core::Band,
) -> Option<Curve3<f64>> {
    let foot = |third: f64| {
        let t = spec.t0 + (spec.t1 - spec.t0) * third / 3.0;
        param_at(built, spec.carrier.eval(t), band).ok().flatten()
    };
    let start = foot(0.0)?;
    let along = |t: f64| match built.period() {
        Some(period) => (t - start).rem_euclid(period.length()),
        None => t - start,
    };
    let forward = along(foot(1.0)?) < along(foot(2.0)?);
    Some(if forward {
        built.clone()
    } else {
        built.reversed()
    })
}

/// Whether `component` is a branch its domain cuts too close to the printed
/// edge ([`clears_its_cuts`]). A loop is cut nowhere, and a closed form is no
/// fit. An end with no foot on it is off the branch and beside no cut: what
/// holds the edge to the branch ([`on_description`]) refuses it.
fn cut_beside(component: &Curve3<f64>, spec: &EdgeSpec, file: FileBand) -> bool {
    let Curve3::Nurbs(branch) = component else {
        return false;
    };
    let foot = |t| spline_param(branch, spec.carrier.eval(t), file.band());
    match (foot(spec.t0), foot(spec.t1)) {
        (Ok(Some(from)), Ok(Some(to))) => !clears_its_cuts(branch, (from, to)),
        _ => false,
    }
}

/// **One turn of a marched loop, opened off the edge**: cut at the middle
/// of the loop's part the printed edge leaves out, or at the edge's vertex
/// where the edge is the whole loop, so the edge never crosses the cut.
/// The loop runs with the printed edge. Where an end has no foot on the
/// loop the turn is the one from its own start: the edge does not lie on
/// it, and [`on_description`] refuses it. A foot is read at `band`. Where
/// the search for an end's foot ran out, whether it has one is not known,
/// and no cut is chosen.
///
/// **A whole loop is cut at the knot beside its vertex** ([`knot_beside`]), the
/// printed one, since none is built yet.
///
/// # Errors
///
/// [`StepImportError::BuildSpent`] where that search ran out.
fn opened(
    id: u64,
    p: &geom::PeriodicNurbs3<f64>,
    (spec, vertex): (&EdgeSpec, Option<Point3<f64>>),
    (file, band, tubes): (FileBand, geom_core::Band, fn() -> geom_core::work::Counter),
) -> Result<geom::NurbsCurve3<f64>, StepImportError> {
    let turn = p.base_opening();
    let foot = |t: f64| {
        foot_within(&turn, spec.carrier.eval(t), band, &mut tubes())
            .map_err(|out| spent(file, id, FOOT_READ.to_owned(), out))
    };
    let period = p.period();
    let cut_at = |t: f64| p.clamped_view((t, t + period)).ok();
    let cut = match (foot(spec.t0)?, foot(spec.t1)?) {
        (Some(from), _) if spec.start == spec.end => knot_beside(&turn, from, vertex, file)
            .and_then(cut_at)
            .or_else(|| cut_at(from)),
        (Some(from), Some(to)) => cut_at(from - 0.5 * (period - (to - from).rem_euclid(period))),
        _ => None,
    };
    Ok(cut.unwrap_or(turn))
}

/// **One surface record on both sides** (a closed spline patch's seam is
/// taken by [`iso_of_wall`]): a curve the surface holds, which its built
/// ends fix. A periodic surface's is its own generator through them (a
/// face's wrap edge, or a meridian, parallel, ruling or tube circle
/// between two faces of the record); a plane's is the segment between
/// them. Its carrier waits on its ends ([`Deferred`]).
fn one_surface(
    id: u64,
    surface: &Surface<f64>,
    one_face: bool,
    file: FileBand,
) -> Result<Chosen, StepImportError> {
    let description = if one_face {
        Description::Wrap
    } else {
        Description::Chart { chart: Side::Plus }
    };
    let deferred = match surface {
        Surface::Plane { .. } => Deferred::Segment,
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
            if one_face =>
        {
            Deferred::Seam
        }
        Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Cone(_)
        | Surface::Sphere { .. }
        | Surface::Torus { .. } => Deferred::Generator,
        _ => {
            return Err(unbuilt(
                file,
                id,
                format!(
                    "a curve inside one {} two of its faces share, which is no generator of \
                     the surface",
                    surface.kind().name()
                ),
                ONE_SURFACE_LANE,
            ));
        }
    };
    Ok(Chosen {
        description,
        carrier: None,
        deferred: Some(deferred),
        intrinsic: !matches!(deferred, Deferred::Segment),
        iso: None,
        between_ends: false,
        stands: None,
    })
}

/// **A line direction the import built from a file's geometry, as the
/// kernel's direction** ([`geom_core::UnitVec3::stated`]), or where the
/// numbers name none a typed refusal naming `id`, as other bad file data
/// refuses: the file boundary never hands the kernel a direction to poison.
fn unit_direction(
    id: u64,
    dir: geom_core::Vec3<f64>,
) -> Result<geom_core::UnitVec3<f64>, StepImportError> {
    geom_core::UnitVec3::stated(dir).ok_or(StepImportError::MalformedRecord {
        id,
        expected: "a line direction of finite, nonzero length",
    })
}

/// What [`deferred_carrier`] makes of an edge.
enum Deferral {
    /// Its carrier.
    Built(Curve3<f64>),
    /// None yet: what the edge waits on now.
    Waits(Deferred),
}

/// **A deferred carrier built through its edge's built ends**: the
/// segment between them, or the surface's generator through one of them
/// that the printed carrier lies on over its whole trim. Of the two through
/// a point, an edge shorter than the file's band lies on both, and is the
/// one it runs along where it runs across the other. Where no built end names a generator (both stand on the
/// axis), the generator through the printed middle's own foot on the
/// surface: the ends leave the azimuth free, and the printed value chooses
/// among equally valid models. Where no generator is an edge between two
/// faces and its printed curve lies in a plane, the edge is left to
/// [`plane_section`].
fn deferred_carrier(
    id: u64,
    spec: &EdgeSpec,
    surface: &Surface<f64>,
    deferred: Deferred,
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    file: FileBand,
) -> Result<Deferral, StepImportError> {
    if matches!(deferred, Deferred::Segment) {
        let Ok((dir, _)) = (p_end - p_start).checked_direction() else {
            return Err(StepImportError::Topology {
                id,
                what: "an edge inside one plane whose built ends coincide",
            });
        };
        // The plane's curve between two points is the segment; the printed
        // carrier only has to lie on it.
        let segment = Curve3::line(p_start, unit_direction(id, dir)?);
        let mut unread = Unread::of(id, file);
        if unread.lies_on(spec, &segment).is_none() {
            return Err(unread.or(unbuilt(
                file,
                id,
                "a curve inside one plane two of its faces share that is not the segment \
                 between its built ends"
                    .to_owned(),
                ONE_SURFACE_LANE,
            )));
        }
        return Ok(Deferral::Built(segment));
    }
    let mid = spec.carrier.mid_point(spec.t0, spec.t1);
    // The first of the built ends, then the printed middle, whose
    // generators hold the printed edge: a point a rounding off the axis
    // names an azimuth no generator of the edge runs at.
    let mut unread = Unread::of(id, file);
    let mut on: Vec<Curve3<f64>> = [p_start, p_end, mid]
        .into_iter()
        .map(|p| {
            let [column, row] = generators_through(surface, p);
            // Only a torus's chart closes round its rows' own station too.
            let seam = matches!(deferred, Deferred::Seam);
            let closes = !seam || matches!(surface, Surface::Torus { .. });
            [column, row.filter(|_| closes)]
                .into_iter()
                .flatten()
                .filter(|g| unread.lies_on(spec, g).is_some())
                .collect::<Vec<_>>()
        })
        .find(|held| !held.is_empty())
        .unwrap_or_default();
    if on.len() > 1 {
        let along: Vec<_> = on
            .iter()
            .map(|g| unread.way(|p, band| param_at(g, p, band), |t| g.deriv(t), spec))
            .collect();
        if let [Some(Sign::Zero), Some(Sign::Positive | Sign::Negative)]
        | [Some(Sign::Positive | Sign::Negative), Some(Sign::Zero)] = along[..]
        {
            on.swap_remove(usize::from(along[1] == Some(Sign::Zero)));
        }
    }
    let generator = match <[Curve3<f64>; 1]>::try_from(on) {
        Ok([g]) => g,
        Err(on) if on.is_empty() => {
            let between_faces = matches!(deferred, Deferred::Generator);
            if let Some(normal) = printed_normal(spec, file).filter(|_| between_faces) {
                return Ok(Deferral::Waits(Deferred::Section(normal)));
            }
            return Err(unread.or(unbuilt(
                file,
                id,
                format!(
                    "a curve inside one {} that no generator of it through its ends holds at \
                     the file's band",
                    surface.kind().name()
                ),
                ONE_SURFACE_LANE,
            )));
        }
        // Two generators the printed middle lies on: it stands where they
        // cross, and the file's band does not say which one the edge runs
        // along.
        Err(on) => {
            let gap = on
                .iter()
                .map(|g| printed_on(spec, g, file).sup)
                .fold(0.0_f64, max_bound);
            return Err(file.refused(id, file.touching(Reading::EdgeOnDescription, gap)));
        }
    };
    let carrier = running_with(id, generator, spec, file)?;
    on_description(id, spec, &carrier, file)?;
    Ok(Deferral::Built(carrier))
}

/// **An edge inside one surface as the section of it by a plane**: an
/// ellipse between two bands of one cylinder, a conic between two of a cone,
/// or a leaning circle between two of a sphere. The edge is a curve of the surface's chart ([`Description::Chart`],
/// `[edges]`), which three numbers fix, and a plane states them. The plane
/// is a step of the construction and no datum of the model.
///
/// It goes through the built ends, which the curve has to hold, and leans as
/// the printed curve does ([`printed_normal`]). Where the printed plane
/// through the first end holds the second at the run's band, it is that
/// plane: the chord of two ends close by is mostly the rounding of its ends,
/// and a plane leaned to it would carry that along the whole curve. Otherwise
/// the normal's part along the chord is removed. Where the file's band does
/// not tell the ends apart, the chord has no direction to give, and the plane
/// is the printed one through the first; whether the second is on the curve
/// is read later, by the edge's own certificate.
///
/// An ellipse or a circle is built whole, and a parabola or a hyperbola as
/// its arc over the region the printed curve covers, so the print is read on
/// the section over its whole trim.
///
/// Answers the carrier, and how far the print was certified to stand off it.
fn plane_section(
    solid: &SolidSpec,
    (id, spec): (u64, &EdgeSpec),
    faces: (usize, usize),
    printed: geom_core::UnitVec3<f64>,
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    eps_band: geom_core::Band,
    file: FileBand,
) -> Result<(Curve3<f64>, f64), StepImportError> {
    let surface = solid.surface(faces.0);
    let within = |what: &str| {
        let what = format!("a curve inside one {} {what}", surface.kind().name());
        unbuilt(file, id, what, ONE_SURFACE_LANE)
    };
    let chord = p_end - p_start;
    let ends_apart = file.read(Reading::RecognizedClosure, chord.norm()) == Read::Apart;
    let end_off = printed.get().dot(chord);
    let holds_both =
        FileBand::read_at(Reading::PrintedPlaneAtTheEnd, end_off, eps_band) == Read::Zero;
    let normal = if ends_apart && !holds_both {
        let along = printed.get().dot(chord) / chord.dot(chord);
        let within_plane = printed.get() - chord * along;
        if within_plane.checked_direction().is_err() {
            return Err(within("whose ends stand across its printed plane"));
        }
        geom_core::UnitVec3::along(within_plane)
    } else {
        printed
    };
    let frame =
        geom_core::RigidMotion::aimed(p_start, normal).map_err(|_| StepImportError::Topology {
            id,
            what: "an edge whose built ends and printed normal make no frame",
        })?;
    let plane = Surface::Plane {
        frame: geom::Frame::of_motion(&frame),
    };
    let (region, extent) = posed(solid, id, spec, faces)?;
    let whole = read_section(spec, (surface, &plane), &region, extent.below(), eps_band)
        .map_err(|source| escalated(file, id, source))?;
    let not_built =
        |why: &dyn core::fmt::Display| within(&format!("whose section is not built: {why}"));
    let section = whole.map_err(|verdict| not_built(&verdict))?;
    // A print that lies on the wall and off this section is no miss of the
    // file's: a helix is a curve inside one wall too.
    let mut unread = Unread::of(id, file);
    let Some(off) = unread.lies_on(spec, &section) else {
        return Err(unread.or(within(
            "that neither a generator of it nor its section by a plane through the edge's ends \
             holds at the file's band",
        )));
    };
    Ok((running_with(id, section, spec, file)?, off))
}

/// **The normal of the plane an edge's printed curve lies in**: a conic
/// states it. Any other curve's is the area vector of the polygon through
/// points spread over the whole trim, which reads every one of them. Where
/// they stand off a line by no more than the file's band tells, they fix no
/// plane, and a spline is read over all of it: the file states a short arc
/// on the whole curve that it is cut from. `None` where that fixes none either.
/// It only proposes the plane: the edge is read against the section it cuts.
fn printed_normal(spec: &EdgeSpec, file: FileBand) -> Option<geom_core::UnitVec3<f64>> {
    match &spec.carrier {
        Curve3::Circle(circle) => return Some(circle.axis_unit()),
        Curve3::Ellipse(ellipse) => return Some(ellipse.axis_unit()),
        _ => {}
    }
    let whole = match &spec.carrier {
        Curve3::Nurbs(n) => Some(n.domain()),
        _ => None,
    };
    let mut stretches = [Some((spec.t0, spec.t1)), whole].into_iter().flatten();
    stretches.find_map(|stretch| normal_over(&spec.carrier, stretch, file))
}

/// [`printed_normal`] of `carrier` between `t0` and `t1`.
fn normal_over(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    file: FileBand,
) -> Option<geom_core::UnitVec3<f64>> {
    const PIECES: u32 = 16;
    let start = carrier.eval(t0);
    let spread: Vec<Vec3<f64>> = (1..=PIECES)
        .map(|i| {
            let part = f64::from(i) / f64::from(PIECES);
            carrier.eval(t0 + (t1 - t0) * part) - start
        })
        .collect();
    let farthest = spread
        .iter()
        .copied()
        .max_by(|a, b| a.norm().total_cmp(&b.norm()))?;
    let (line, _) = farthest.checked_direction().ok()?;
    let width = spread
        .iter()
        .map(|q| q.cross(line).norm())
        .fold(0.0_f64, max_bound);
    if file.read(Reading::PrintedPlane, width) != Read::Apart {
        return None;
    }
    let area = spread
        .windows(2)
        .fold(Vec3::new(0.0, 0.0, 0.0), |sum, two| {
            sum + two[0].cross(two[1])
        });
    area.checked_direction()
        .is_ok()
        .then(|| geom_core::UnitVec3::along(area))
}

/// **A round surface's own generators through `p`**: its chart's two isos
/// there, the column at the azimuth of `p` (a ruling, a meridian or a tube
/// circle) and the row at its station (the parallel, a circle about the
/// axis, or an oval wall's section). Every kind has both, and this is the one place that says which
/// they are. None where `p` stands on the axis, where no azimuth is read, or
/// on a surface with no axis. A parallel whose radius is no size
/// ([`geom_core::Size::new`]: a sphere's at a pole, where the station's
/// cosine underflows, a cone's at its apex, or a torus's past the floats) is
/// not offered: it is no curve.
///
/// A ruling is held at the point the surface states, the cylinder's axis
/// point moved out to the wall or the cone's apex, or in the session box
/// where that is outside it ([`at_its_stored_point`]): `p` gives its azimuth
/// and no part of its anchor.
fn generators_through(surface: &Surface<f64>, p: Point3<f64>) -> [Option<Curve3<f64>>; 2] {
    // A cone's rulings run from its apex.
    let about = match surface.cone() {
        Some(cone) => Some(cone.apex_frame()),
        None => surface.frame(),
    };
    let Some(frame) = about else {
        return [None, None];
    };
    let axis = frame.axis();
    let off = p - frame.origin();
    let along = off.dot(axis);
    let across = off - axis * along;
    let Ok((radial, rho)) = across.checked_direction() else {
        return [None, None];
    };
    let ruling = |origin, dir| Curve3::Line(at_its_stored_point(geom::Line { origin, dir }));
    // The column, and the parallel's radius and its height along the axis.
    let (column, (radius, height)) = match *surface {
        Surface::Cylinder { radius, .. } => {
            let radius = radius.get();
            let column = ruling(frame.origin() + radial * radius, frame.axis_unit());
            (Some(column), (radius, along))
        }
        Surface::Cone(cone) => {
            // The ruling from the apex to `p`: along `+axis` on the nappe
            // that opens that way, against it on the mirror nappe (the
            // kernel's cone is the complete double-nappe locus).
            let (s, c) = cone.slope().sin_cos();
            let c = if along < 0.0 { -c } else { c };
            // How far along the ruling `p` stands.
            let slant = along * c + rho * s;
            let dir = geom_core::UnitVec3::along(axis * c + radial * s);
            (Some(ruling(frame.origin(), dir)), (slant * s, slant * c))
        }
        Surface::Sphere { radius, .. } => {
            // The station's direction in the meridian half-plane, read as
            // the unit vector it is.
            let Ok((dir, _)) = Vec3::new(rho, along, 0.0).checked_direction() else {
                return [None, None];
            };
            let meridian = geom::pole_form::sphere_meridian(
                frame.origin(),
                radius.size(),
                frame.axis_unit(),
                geom_core::UnitVec3::along(radial),
            );
            (Some(meridian), (radius.get() * dir.x, radius.get() * dir.y))
        }
        Surface::Torus { ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            // The tube's direction at `p` in the meridian half-plane,
            // (cos v, sin v) read as the unit vector it is, not an angle.
            let Ok((tube, _)) = Vec3::new(rho - major_radius, along, 0.0).checked_direction()
            else {
                return [None, None];
            };
            // The tube circle at `p`'s azimuth on the torus chart's own
            // seam, as normalize's band-seam tube circle reads it: `θ = 0`
            // at the radial point, `θ = π/2` along the axis, its normal
            // `radial × axis`, unit by the pair's squareness.
            let tube_circle = Curve3::Circle(geom::Circle::new(
                geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                    frame.origin() + radial * major_radius,
                    geom_core::UnitVec3::along(radial.cross(axis)),
                    radial,
                )),
                ring.minor(),
            ));
            let row = (major_radius + minor_radius * tube.x, minor_radius * tube.y);
            (Some(tube_circle), row)
        }
        // The ruling at `p`'s own eccentric anomaly: the point of the wall
        // on its ray from the axis. The row is the section at `p`'s height.
        Surface::EllipticCylinder { section, .. } => {
            let (x, y) = section.unit_of(&frame, across);
            let column = ruling(
                frame.origin() + across / libm::hypot(x, y),
                frame.axis_unit(),
            );
            let at = frame.with_origin(frame.origin() + axis * along);
            return [Some(column), Some(Curve3::Ellipse(section.ellipse(&at)))];
        }
        Surface::Plane { .. }
        | Surface::Spheroid { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => return [None, None],
    };
    let row = geom_core::Size::new(radius).ok().map(|size| {
        let frame = frame.with_origin(frame.origin() + axis * height);
        Curve3::Circle(geom::Circle::new(frame, size))
    });
    [column, row]
}

/// **A built carrier turned to run with the printed one**: its sense is
/// the printed carrier's at the printed middle, read where the built one
/// passes nearest. A built carrier crossing the printed one there is not
/// its component, and refuses as the file's.
fn running_with(
    id: u64,
    built: Curve3<f64>,
    spec: &EdgeSpec,
    file: FileBand,
) -> Result<Curve3<f64>, StepImportError> {
    running_placed(id, built, spec, (file, file.band()))
}

/// [`running_with`], the foot of the printed middle read at `placing`: past
/// the file's band where the caller reads the distance itself.
fn running_placed(
    id: u64,
    built: Curve3<f64>,
    spec: &EdgeSpec,
    (file, placing): (FileBand, geom_core::Band),
) -> Result<Curve3<f64>, StepImportError> {
    let half = geom::mid_param(spec.t0, spec.t1);
    let (mid, tangent) = spec.carrier.ders1(half);
    let at = match param_at(&built, mid, placing) {
        Ok(Some(at)) => at,
        read => {
            // A printed middle proved to stand off the built carrier is the
            // file's miss; one that is not, with no foot read, is the
            // projection's.
            let off = distance_to(&built, mid, file);
            let off = StandOff {
                sup: off.upper,
                proved: off.lower,
                ran_out: None,
            };
            proved_off(id, off.proved, file, || agrees_at(spec, &built, off, file))?;
            return Err(match read {
                Err(out) => spent(file, id, FOOT_READ.to_owned(), out),
                _ => unbuilt(
                    file,
                    id,
                    "a built spline carrier the printed carrier's middle does not project onto, \
                     so its sense is not read"
                        .to_owned(),
                    "the spline foot's projection (`geom::NurbsCurve3::project`)",
                ),
            });
        }
    };
    let along = built.deriv(at);
    let cosine = along.dot(tangent) / (along.norm() * tangent.norm());
    match decide(Reading::BuiltSense, Margin::of(cosine), file.band()) {
        Ok(Sign::Positive) => Ok(built),
        Ok(Sign::Negative) => Ok(built.reversed()),
        Ok(Sign::Zero) | Err(_) => {
            Err(file.refused(id, file.ambiguous(Reading::BuiltSense, cosine)))
        }
    }
}

/// **The parameter of a built spline's end `p`**, projected.
/// An end the run's band reads at a domain end is that end: a projection
/// lands a hair inside it, and an interval a hair short of an iso's own
/// domain is no iso of the wall. A stated edge's part of its printed spline
/// is `crate::geometry::spline_trim`'s, which says why the two differ.
///
/// The edge runs with the spline, so on one that closes, whose two domain ends
/// are one point, an edge that starts there starts at the low one and an edge
/// that ends there ends at the high one: `ends_it` says which `p` is.
fn spline_end_param(
    id: u64,
    n: &geom::NurbsCurve3<f64>,
    (p, ends_it): (Point3<f64>, bool),
    band: geom_core::Band,
) -> Result<f64, StepImportError> {
    let (lo, hi) = n.domain();
    for end in if ends_it { [hi, lo] } else { [lo, hi] } {
        let gap = n.eval(end).distance(p);
        if decide(Reading::AtDomainEnd, Margin::of(gap), band).is_ok_and(|s| s.is_zero()) {
            return Ok(end);
        }
    }
    // The end is cut at its foot's parameter, so the foot is read on
    // the point: its distance decides zero at the file's band too.
    geom_brep::stopped_foot::foot_on(n.project(p), band, Reading::SplineEnd)
        .map(|f| f.iterate().t)
        .map_err(|_| StepImportError::Topology {
            id,
            what: "a built spline carrier whose end does not project onto it",
        })
}

/// The parameter of `p`'s foot on `c`: the closed-form inverse of an
/// analytic carrier, the projection of a spline one read at `band`
/// ([`spline_param`]). A loop's is on the turn from its base knot.
fn param_at(c: &Curve3<f64>, p: Point3<f64>, band: geom_core::Band) -> Result<Option<f64>, RanOut> {
    match c {
        Curve3::Nurbs(n) => spline_param(n, p, band),
        Curve3::Periodic(n) => spline_param(&n.base_opening(), p, band),
        _ => Ok(c.param_near(p, 0.0)),
    }
}

/// What a search for a point's foot that runs out of its work
/// ([`crate::stand_off::tubes`]) was reading: it says neither that the foot
/// is on the point nor that it is not.
const FOOT_READ: &str = "the foot of a point of the printed curve on the curve built for it";

/// **The parameter of `p`'s foot on a spline carrier**, read at `band`
/// as a foot on the point ([`geom_brep::stopped_foot::foot_on`]). A
/// parameter is structure later reads build on (a sense, a span, a
/// root's seed), so an iterate the band does not place on the point is
/// no foot.
fn spline_param(
    n: &geom::NurbsCurve3<f64>,
    p: Point3<f64>,
    band: geom_core::Band,
) -> Result<Option<f64>, RanOut> {
    foot_within(n, p, band, &mut crate::stand_off::tubes())
}

/// [`spline_param`], its search allowed `tubes`.
fn foot_within(
    n: &geom::NurbsCurve3<f64>,
    p: Point3<f64>,
    band: geom_core::Band,
    tubes: &mut geom_core::work::Counter,
) -> Result<Option<f64>, RanOut> {
    let whole = Curve3::Nurbs(std::sync::Arc::new(n.clone()));
    let near = geom::NearestOn::whole(&whole).nearest(included(p), None, band.zero() / 64.0, tubes);
    if near.ran_out {
        return Err(tubes.ran_out());
    }
    let foot = n.project_from_seed(p, near.t);
    let foot = geom_brep::stopped_foot::foot_on(foot, band, Reading::SplineFoot);
    Ok(foot.ok().map(|f| f.iterate().t))
}

/// **The printed edge as a span of `carrier`**: between the feet of its two
/// ends on `carrier`, and where `carrier` repeats, the one of the two arcs
/// between them that holds the foot of the edge's middle (the whole period
/// where the ends' feet are one). A spline carrier has no period, and one of
/// an edge that is a whole loop is the loop, cut at its vertex ([`opened`]),
/// so its span is its domain. `None` where a foot does not resolve.
///
/// # Errors
///
/// Where the search for one ran out.
fn span_on(
    carrier: &Curve3<f64>,
    spec: &EdgeSpec,
    band: geom_core::Band,
) -> Result<Option<(f64, f64)>, RanOut> {
    if let (Curve3::Nurbs(turn), true) = (carrier, spec.start == spec.end) {
        return Ok(Some(turn.domain()));
    }
    let foot = |t: f64| param_at(carrier, spec.carrier.eval(t), band);
    let middle = geom::mid_param(spec.t0, spec.t1);
    let feet = (foot(spec.t0)?, foot(spec.t1)?, foot(middle)?);
    let (Some(a), Some(b), Some(middle)) = feet else {
        return Ok(None);
    };
    let (lo, hi) = (a.min(b), a.max(b));
    Ok(Some(match carrier.period() {
        None => (lo, hi),
        Some(period) => {
            let period = period.length();
            if lo + (middle - lo).rem_euclid(period) <= hi {
                (lo, hi)
            } else {
                (hi, lo + period)
            }
        }
    }))
}

/// `p`'s distance from the whole of `c`, from both sides
/// ([`geom::NearestOn`]), read for the file's band. Each bound holds where
/// the work runs out, and a lower one that proves nothing leaves its reader
/// without an answer.
fn distance_to(c: &Curve3<f64>, p: Point3<f64>, file: FileBand) -> geom::NearestFound {
    let within = file.band().zero() / 64.0;
    let mut tubes = crate::stand_off::tubes();
    geom::NearestOn::whole(c).nearest(included(p), None, within, &mut tubes)
}

/// `p`, exact, at the certified scalar.
pub(crate) fn included(p: Point3<f64>) -> Point3<geom_core::Interval> {
    geom_core::scalar_map::Included::included(&p)
}

/// A stretch of the printed curve, and the stretch of the built edge that it
/// is read against.
type Paired = ((f64, f64), (f64, f64));

/// **The printed curve between the built edge's ends, against the built
/// edge**: a file may print a spline that runs on past its vertices, and its
/// trim is the whole of it. An end of the trim within `past` of its vertex is
/// kept, so a curve that passes a vertex and comes back to it is read whole;
/// any other is cut at the vertex's foot.
///
/// **A closed print is read across its own start.** The edge runs from its
/// start to its end as the printed parameter grows, so where the end's foot
/// comes first the edge passes the print's start: two stretches, each against
/// the built edge on its side of the point there. The order says which of the
/// two arcs is meant: the other one runs from the end to the start.
///
/// The trim as printed, against the whole edge, where the feet do not
/// resolve, or stand out of order on a print that is not closed, or where
/// what is left of the print runs the edge a second time
/// ([`runs_again`]).
fn between_vertices(
    spec: &EdgeSpec,
    (built, (b0, b1)): crate::stand_off::Trim<'_>,
    past: f64,
) -> Vec<Paired> {
    let (t0, t1) = (spec.t0, spec.t1);
    let whole = vec![((t0, t1), (b0, b1))];
    let Ok(band) = geom_core::Band::new(past, 2.0 * past) else {
        return whole;
    };
    let at = |end: f64, vertex: Point3<f64>| {
        if spec.carrier.eval(end).distance(vertex) <= past {
            return Some(end);
        }
        let foot = param_at(&spec.carrier, vertex, band).ok().flatten();
        foot.filter(|foot| (t0..=t1).contains(foot))
    };
    let (Some(from), Some(to)) = (at(t0, built.eval(b0)), at(t1, built.eval(b1))) else {
        return whole;
    };
    let (read, left) = if from < to {
        (vec![((from, to), (b0, b1))], vec![(t0, from), (to, t1)])
    } else {
        let seam = spec.carrier.eval(t0);
        let closed = spec.carrier.eval(t1).distance(seam) <= past;
        let foot = param_at(built, seam, band).ok().flatten();
        let foot = foot.map(|foot| match built.period() {
            Some(turn) => b0 + (foot - b0).rem_euclid(turn.length()),
            None => foot,
        });
        match foot.filter(|&foot| closed && b0 < foot && foot < b1) {
            Some(foot) => (
                vec![((from, t1), (b0, foot)), ((t0, to), (foot, b1))],
                vec![(to, from)],
            ),
            None => return whole,
        }
    };
    if runs_again(&spec.carrier, &left, (built, (b0, b1)), past) {
        return whole;
    }
    read
}

/// **Whether what is `left` of the printed curve runs the built edge once
/// more**, as a print that goes round its circle twice does: the points a
/// third and two thirds along the edge both stand within `past` of it. One
/// point alone may be where a curve crosses itself. An edge too short for
/// the two to stand clear of its vertices is not asked.
pub(crate) fn runs_again(
    printed: &Curve3<f64>,
    left: &[(f64, f64)],
    (built, (b0, b1)): crate::stand_off::Trim<'_>,
    past: f64,
) -> bool {
    let ends = [b0, b1].map(|t| built.eval(t));
    let inner = [1.0, 2.0].map(|third| built.eval(b0 + (b1 - b0) * third / 3.0));
    let clear = |p: &Point3<f64>| ends.iter().all(|end| end.distance(*p) > 2.0 * past);
    if !inner.iter().all(clear) {
        return false;
    }
    let mut left: Vec<geom::NearestOn> = left
        .iter()
        .filter(|(lo, hi)| lo < hi)
        .map(|&stretch| geom::NearestOn::over(printed, stretch))
        .collect();
    inner.into_iter().all(|p| {
        left.iter_mut().any(|on| {
            let mut tubes = crate::stand_off::tubes();
            let found = on.nearest(included(p), None, past / 64.0, &mut tubes);
            found.lower <= past
        })
    })
}

/// **The printed edge and the built one cover each other**: the printed
/// curve between the built ends ([`between_vertices`]), and the built trim.
/// Every point of each is proved within `own`'s escalation of the other, or
/// within the file band's where that is `None`; `own` is what [`own_piece`]
/// answers. A printed end may stand off its built vertex by more than the
/// band's zero, never by that.
///
/// **What it proves alone**: the built edge is the stretch of its carrier
/// that the printed one runs. The printed trim near the whole carrier says
/// nothing of that. A stretch of the built edge may be one that the printed
/// curve cuts across, as a bulb behind a neck narrower than the band; and
/// the built edge may be the wrong one of the two arcs between its ends of a
/// loop, a circle or an ellipse, where the printed curve steps back at the
/// middle its sense is read at. It says nothing of the walls, nor of other
/// pieces of their section.
///
/// **It leaves open which way a closed edge runs**: the two ways round it are
/// one set of points. One built backwards is refused by the finished body's
/// own check.
///
/// **It reads a built carrier of every kind**, so no answer of it stands for
/// a reading not made.
///
/// Refused as the file's where a point of either is proved farther from the
/// other, and as not settled ([`unsettled`]) where it is proved neither past
/// that nor within it.
///
/// Answers how far the two stand apart: at an edge's own band, a certified
/// bound on the distance of every point of each from the other; at the
/// file's, a distance that a point of the built edge is proved to stand off
/// the printed one, and no bound: zero where a closed form proves the two
/// within the band ([`crate::on_built::one_kind_apart`]) or the printed curve
/// repeats the built one.
fn cover_each_other(
    id: u64,
    spec: &EdgeSpec,
    built: crate::stand_off::Trim<'_>,
    own: Option<geom_core::Band>,
    file: FileBand,
) -> Result<f64, StepImportError> {
    let past = own.unwrap_or(file.band()).escalate();
    // Two lines or two conics are read in one evaluation, and searched only
    // where that settles nothing.
    let whole = (&spec.carrier, (spec.t0, spec.t1));
    if own.is_none() && crate::on_built::one_kind_apart(whole, built).is_some_and(|d| d <= past) {
        return Ok(0.0);
    }
    // Such a copy stands no farther off at any one parameter than the move
    // already certified, so only what it runs on past the built ends is left
    // to read.
    let copied = crate::on_built::repeats(spec, built, file.band().zero());
    let pairs = between_vertices(spec, built, past);
    let apart = |from: crate::stand_off::Trim<'_>,
                 to: crate::stand_off::Trim<'_>,
                 (what, miss): (&str, AgreesAt)| {
        let read = |zero| crate::stand_off::stand_off(from, to.0, Some(to.1), zero);
        // The distance is reported, so it is read as near as the band's zero
        // where it is within that.
        let apart = own
            .map(|own| read(own.zero()))
            .filter(|apart| apart.sup <= past)
            .unwrap_or_else(|| read(past));
        if apart.proved > past {
            // How far one runs out behind the other is a length of the
            // edge's, and no ε_in is offered to swallow it.
            proved_off(id, apart.proved, file, || miss)?;
        }
        if apart.sup > past {
            return Err(unsettled(file, id, what, apart));
        }
        Ok(apart)
    };
    let ran_back = ("the built curve from the printed one", AgreesAt::NotOffered);
    let ran_out = (
        "the printed curve from the built edge",
        AgreesAt::LeavesItsEnds,
    );
    if copied && let [((start, end), _)] = pairs[..] {
        for (from, to) in [(start, built.1.0), (built.1.1, end)] {
            if from < to {
                let end = (&spec.carrier, (from, to));
                apart(end, built, ran_out)?;
            }
        }
        return Ok(0.0);
    }
    let mut stands: f64 = 0.0;
    for (on, over) in pairs {
        let (printed, built) = ((&spec.carrier, on), (built.0, over));
        let out = apart(printed, built, ran_out)?;
        let back = apart(built, printed, ran_back)?;
        stands = stands.max(match own {
            Some(_) => max_bound(back.sup, out.sup),
            None => back.proved,
        });
    }
    Ok(stands)
}

/// What decides a distance between two curves that its bounds leave open
/// with work to spare.
const STAND_OFF_LANE: &str =
    "the certified distance between two curves (`step_import`'s `stand_off`)";

/// The distance that [`printed_on`] reads, as a refusal says it.
const PRINTED_FROM_BUILT: &str = "the printed curve from the curve built for it";

/// The refusal of edge `id` where the distance of `what`, one curve from
/// another, is settled by neither bound: the cap that was reached, where one
/// stopped the reading, and the certificate's own resolution where none did.
fn unsettled(file: FileBand, id: u64, what: &str, off: StandOff) -> StepImportError {
    let read = format!(
        "the distance of {what}, certified within {:e} m and proved at least {:e} m,",
        off.sup, off.proved
    );
    match off.ran_out {
        Some(out) => spent(file, id, read, out),
        None => unbuilt(
            file,
            id,
            format!("{read} which the certificate resolves no nearer"),
            STAND_OFF_LANE,
        ),
    }
}

/// **D7 step 2's verification**: the printed carrier lies on the built one
/// within the file's band over its whole trim ([`printed_on`]), and the
/// distance certified is answered. A printed point proved past the band
/// refuses as the file's: its statements are no description there. A
/// distance neither proves is no answer ([`unsettled`]).
fn on_description(
    id: u64,
    spec: &EdgeSpec,
    built: &Curve3<f64>,
    file: FileBand,
) -> Result<f64, StepImportError> {
    let off = printed_on(spec, built, file);
    // A proof stops at the miss, so what ε_in the curve does lie within at
    // is read once more, at a band about the miss.
    proved_off(id, off.proved, file, || agrees_at(spec, built, off, file))?;
    standing_on(id, off, file)
}

/// **The ε_in offered for an edge whose printed curve misses `built`**: past
/// a bound on how far it stands off over its whole trim ([`lies_within`]).
/// None where no bound settles, or where the escalation of its band would
/// reach the edge's own length: such a miss is no want of exactness.
fn agrees_at(spec: &EdgeSpec, built: &Curve3<f64>, off: StandOff, file: FileBand) -> AgreesAt {
    let start = spec.carrier.eval(spec.t0);
    // Two points of the edge are as far apart as this at least.
    let run = [geom::mid_param(spec.t0, spec.t1), spec.t1]
        .map(|t| spec.carrier.eval(t).distance(start))
        .into_iter()
        .fold(0.0, max_bound);
    match lies_within(spec, built, off).map(offered) {
        Some(eps_in) if eps_in * file.band().k() < run => AgreesAt::Found {
            eps_in,
            rest: Rest::Nothing,
        },
        Some(_) => AgreesAt::AsLongAsTheEdge,
        None => AgreesAt::NotOffered,
    }
}

/// A bound on how far the printed curve stands off `built`, read for a band
/// about what `off` proves of it; `None` where none settles.
fn lies_within(spec: &EdgeSpec, built: &Curve3<f64>, off: StandOff) -> Option<f64> {
    /// How many times the band is widened to hold the curve: each doubles
    /// it, and the first is a quarter past the proof.
    const WIDER: usize = 4;
    let mut zero = off.proved * 1.25;
    for _ in 0..WIDER {
        let read = crate::on_built::printed_within(spec, built, zero);
        if read.sup <= zero {
            return Some(read.sup);
        }
        zero = 2.0 * max_bound(read.proved, zero);
    }
    None
}

/// An ε_in to offer for a curve certified within `sup`: past it by the share
/// the certificate leaves undecided about a band's zero, and rounded up to
/// two figures.
pub(crate) fn offered(sup: f64) -> f64 {
    let past = sup * (1.0 + 1.0 / 32.0);
    if !(past.is_finite() && past > 0.0) {
        return sup;
    }
    let read = |text: &str| text.parse::<f64>().ok();
    // Read as a decimal, so it is the number it is said as.
    let text = format!("{past:.1e}");
    let next = || {
        let (figures, decade) = text.split_once('e')?;
        let tenths = read(&figures.replace('.', ""))? + 1.0;
        read(&format!("{tenths}e{}", decade.parse::<i32>().ok()? - 1))
    };
    read(&text)
        .filter(|&near| near >= past)
        .or_else(next)
        .unwrap_or(past)
}

/// Refuses edge `id` as the file's where its printed curve is proved to
/// stand `least` at least off its description and that is past the band's
/// zero, with the ε_in that `agrees_at` offers.
fn proved_off(
    id: u64,
    least: f64,
    file: FileBand,
    agrees_at: impl FnOnce() -> AgreesAt,
) -> Result<(), StepImportError> {
    file.agree_within(Reading::EdgeOnDescription, least, agrees_at)
        .map_err(|refusal| file.refused(id, refusal))
}

/// [`on_description`], of the two bounds already read, a miss offering no
/// ε_in.
fn standing_on(id: u64, off: StandOff, file: FileBand) -> Result<f64, StepImportError> {
    if file.read(Reading::EdgeOnDescription, off.sup) == Read::Zero {
        return Ok(off.sup);
    }
    proved_off(id, off.proved, file, || AgreesAt::NotOffered)?;
    Err(unsettled(file, id, PRINTED_FROM_BUILT, off))
}

/// **A spline wall's own boundary column or row the printed carrier
/// lies along** (the iso rung): matched by locus ([`column_match`]), and
/// carried on the column itself, or on the straight line its ends span
/// where the column reads as that straight map; the image is on the
/// carrier's own parameter. An edge that is a piece of a side two walls
/// share is matched after every whole one ([`side_piece`]).
fn iso_of_wall(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    one_record: bool,
    unread: &mut Unread,
) -> Result<Option<Chosen>, StepImportError> {
    let id = unread.id;
    let walls: Vec<(Side, &geom::NurbsSurface<f64>)> = [(Side::Plus, sa), (Side::Minus, sb)]
        .into_iter()
        .filter_map(|(side, s)| match s {
            Surface::Nurbs(p) => Some((side, p.as_ref())),
            _ => None,
        })
        .collect();
    if walls.is_empty() {
        return Ok(None);
    }
    let structure = |source| StepImportError::WallColumnStructure { id, source };
    // A column the printed carrier repeats, beside any surface; a row
    // only between two walls, or on one: beside an analytic face a row is
    // the pair's section, or a cap's rim.
    let both = walls.len() == 2 || one_record;
    let chosen = |wall, carrier, map: IsoMap| Chosen {
        iso: Some(map),
        ..Chosen::built(
            Description::Iso {
                wall,
                image: Box::new(map.whole()),
            },
            carrier,
        )
    };
    for column in [true, false] {
        for end in [false, true] {
            for &(wall, net) in &walls {
                let WallSide {
                    iso,
                    own,
                    runs: (r0, r1),
                } = WallSide::of(net, column, end).map_err(structure)?;
                // A spline row is matched between two walls only: beside an
                // analytic face the row is a section.
                if !(column || both) {
                    continue;
                }
                match column_match(spec, &iso, (p_start, p_end), unread) {
                    Some(ColumnMatch::Column(off)) => {
                        if let Some((carrier, running)) = column_carrier(iso, spec, unread) {
                            let map = IsoMap { running, ..own };
                            let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
                            return Ok(Some(Chosen {
                                stands: off.map(|off| Stands { off, own: None }),
                                ..chosen(wall, carrier, map)
                            }));
                        }
                    }
                    Some(ColumnMatch::Line {
                        origin,
                        chord,
                        forward,
                    }) => {
                        let (dir, len) = chord.direction_and_length();
                        let (from, to) = if forward { (r0, r1) } else { (r1, r0) };
                        let map = IsoMap {
                            running: Running::Chord { from, to, len },
                            ..own
                        };
                        let line = Curve3::line(origin, unit_direction(id, dir)?);
                        return Ok(Some(chosen(wall, line, map)));
                    }
                    None => {}
                }
            }
        }
    }
    if walls.len() == 2 && !one_record {
        return side_piece(spec, &walls, unread);
    }
    Ok(None)
}

/// A side of a spline wall: its curve, as the wall's iso on its own
/// parameter, and the domain that parameter runs over.
struct WallSide {
    iso: geom::NurbsCurve3<f64>,
    own: IsoMap,
    runs: (f64, f64),
}

impl WallSide {
    /// The boundary column (`column`) or row of `net` at the start or the
    /// `end` of the coordinate it holds.
    fn of(
        net: &geom::NurbsSurface<f64>,
        column: bool,
        end: bool,
    ) -> Result<Self, geom_core::spline::Built<geom_core::spline::SplineError>> {
        let (u, v) = (net.knot_values_u().domain(), net.knot_values_v().domain());
        let (iso, held, runs) = if column {
            (geom_brep::boundary_iso_u(net, end)?, u, v)
        } else {
            (geom_brep::boundary_iso_v(net, end)?, v, u)
        };
        Ok(Self {
            iso,
            own: IsoMap {
                fixed: if end { held.1 } else { held.0 },
                column,
                running: Running::Own,
            },
            runs,
        })
    }
}

/// **An edge that is a piece of a side its spline walls hold**, two walls or
/// the one beside a round surface: the sides
/// of a loft's wall end at its corners, and an edge on one ends also where
/// the two walls turn from convex to concave. The printed carrier lies on a
/// side of each wall over its trim, read at the file's band
/// ([`Unread::lies_on`]), and the edge is described as the first wall's and
/// carried on the whole of it, as an edge that spans the side is: on its
/// line where the side reads as the straight map, else on the side itself.
///
/// **Every spline wall holds the edge on a side, or it is the section's.** One
/// wall's side that runs through the inside of the other is a crossing of
/// the two or a touch, which the section reads. A side that closes on
/// itself is withheld: lying on it does not say which way round the edge
/// runs.
///
/// The edge can stand off the second wall's side by anything up to the
/// file's band, as an iso can off the plane that holds it ([`level_iso`]).
/// The description says only that it is the first wall's iso. How far it is
/// from the second wall is stated by that wall's certificate, which is held
/// at ε, so an edge further off than that refuses. A round surface beside the
/// one wall is held the same way.
fn side_piece(
    spec: &EdgeSpec,
    walls: &[(Side, &geom::NurbsSurface<f64>)],
    unread: &mut Unread,
) -> Result<Option<Chosen>, StepImportError> {
    let id = unread.id;
    let held = walls.iter().map(|&(wall, net)| {
        for (column, end) in [(true, false), (true, true), (false, false), (false, true)] {
            let side = WallSide::of(net, column, end)
                .map_err(|source| StepImportError::WallColumnStructure { id, source })?;
            let (a, b) = side.iso.domain();
            let across = side.iso.eval(a).distance(side.iso.eval(b));
            if unread.file.read(Reading::RecognizedClosure, across) != Read::Apart {
                continue;
            }
            let whole = Curve3::Nurbs(std::sync::Arc::new(side.iso.clone()));
            if let Some(off) = unread.lies_on(spec, &whole) {
                return Ok(Some((wall, side, off)));
            }
        }
        Ok(None)
    });
    let held = held.collect::<Result<Vec<_>, StepImportError>>()?;
    let held: Option<Vec<_>> = held.into_iter().collect();
    let Some((wall, side, off)) = held.and_then(|held| held.into_iter().next()) else {
        return Ok(None);
    };
    let WallSide {
        iso,
        own,
        runs: (r0, r1),
    } = side;
    let straight = crate::recognize_curve::straight_map(&iso, unread.file.of_the_build()).is_some();
    let (from, to) = (iso.eval(r0), iso.eval(r1));
    let Some((carrier, running)) = column_carrier(iso, spec, unread) else {
        return Ok(None);
    };
    if straight {
        let ((origin, end), (from, to)) = match running {
            Running::Mirror => ((to, from), (r1, r0)),
            _ => ((from, to), (r0, r1)),
        };
        let (dir, len) = (end - origin).direction_and_length();
        let line = Curve3::line(origin, unit_direction(id, dir)?);
        let map = IsoMap {
            running: Running::Chord { from, to, len },
            ..own
        };
        return Ok(unread
            .lies_on(spec, &line)
            .map(|off| Chosen::wall_iso(wall, line, map).standing(off)));
    }
    let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
    let map = IsoMap { running, ..own };
    Ok(Some(Chosen::wall_iso(wall, carrier, map).standing(off)))
}

/// **A cap's rim that is the wall's own boundary row**, rational or
/// polynomial, straight or curved: beside a plane, the boundary row
/// or column the plane holds (every control in it at the band `held`, so
/// the rational iso lies in it) and the printed edge lies on, read at the
/// file's band over its trim ([`printed_on`]). The wall's exact iso is the
/// carrier, on its own parameter, or reflected through 0 ([`Running::Mirror`]) where the
/// edge runs against it.
fn cap_row(
    spec: &EdgeSpec,
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    held: geom_core::Band,
    unread: &mut Unread,
) -> Result<Option<Chosen>, StepImportError> {
    let (id, file) = (unread.id, unread.file);
    let chosen = Chosen::wall_iso;
    for row in cap_rows(id, sa, sb) {
        let CapRow {
            wall,
            net,
            column,
            end,
            iso,
            off_cap,
        } = row?;
        if FileBand::read_at(Reading::IsoInPlane, off_cap, held) != Read::Zero {
            continue;
        }
        let (fixed_domain, running_domain) = if column {
            (net.knot_values_u().domain(), net.knot_values_v().domain())
        } else {
            (net.knot_values_v().domain(), net.knot_values_u().domain())
        };
        let fixed = if end { fixed_domain.1 } else { fixed_domain.0 };
        // A straight rim (the iso straight at the band, its ends the
        // edge's) is the line its ends span, on the chord's arc
        // length, as a straight column is: read off the iso, not
        // the printed carrier's type, which only has to lie on it.
        // The chord's affine image holds only where the iso reads as
        // the straight MAP (INV-C5, [`line_on_column`]); a re-timed
        // straight row is carried on itself, below.
        let straight = line_on_column(&iso, (p_start, p_end), file);
        if let Some(LineOnColumn::Chord {
            origin,
            chord,
            forward,
        }) = straight
        {
            let (dir, len) = chord.direction_and_length();
            let line = Curve3::line(origin, unit_direction(id, dir)?);
            if unread.lies_on(spec, &line).is_none() {
                continue;
            }
            let (r0, r1) = running_domain;
            let (from, to) = if forward { (r0, r1) } else { (r1, r0) };
            let map = IsoMap {
                fixed,
                column,
                running: Running::Chord { from, to, len },
            };
            return Ok(Some(chosen(wall, line, map)));
        }
        let whole = Curve3::Nurbs(std::sync::Arc::new(iso.clone()));
        let Some(off) = unread.lies_on(spec, &whole) else {
            continue;
        };
        let Some((carrier, running)) = column_carrier(iso, spec, unread) else {
            continue;
        };
        let map = IsoMap {
            fixed,
            column,
            running,
        };
        let carrier = Curve3::Nurbs(std::sync::Arc::new(carrier));
        return Ok(Some(chosen(wall, carrier, map).standing(off)));
    }
    Ok(None)
}

/// An end row or column of a spline wall whose edge's other surface is a
/// plane, its cap.
struct CapRow<'a> {
    wall: Side,
    net: &'a geom::NurbsSurface<f64>,
    /// Whether it is the wall's `u` that is fixed on it, and whether at the
    /// domain's far end.
    column: bool,
    end: bool,
    iso: geom::NurbsCurve3<f64>,
    /// How far its control points stand off the cap at most, which bounds
    /// how far it does.
    off_cap: f64,
}

/// Every end row and column of the wall that a plane caps: none where
/// neither surface is a plane, or neither a spline wall.
fn cap_rows<'a>(
    id: u64,
    sa: &'a Surface<f64>,
    sb: &'a Surface<f64>,
) -> impl Iterator<Item = Result<CapRow<'a>, StepImportError>> {
    let capped = match (sa, sb) {
        (Surface::Nurbs(net), Surface::Plane { frame, .. }) => Some((Side::Plus, net, frame)),
        (Surface::Plane { frame, .. }, Surface::Nurbs(net)) => Some((Side::Minus, net, frame)),
        _ => None,
    };
    let capped = capped.and_then(|(wall, net, frame)| {
        let (normal, _) = frame.axis().checked_direction().ok()?;
        Some((wall, net.as_ref(), frame.origin(), normal))
    });
    capped
        .into_iter()
        .flat_map(move |(wall, net, origin, normal)| {
            let ends = [(true, false), (true, true), (false, false), (false, true)];
            ends.map(move |(column, end)| {
                let iso = if column {
                    geom_brep::boundary_iso_u(net, end)
                } else {
                    geom_brep::boundary_iso_v(net, end)
                }
                .map_err(|source| StepImportError::WallColumnStructure { id, source })?;
                let off_cap = iso
                    .control()
                    .iter()
                    .map(|q| (*q - origin).dot(normal).abs())
                    .fold(0.0_f64, max_bound);
                Ok(CapRow {
                    wall,
                    net,
                    column,
                    end,
                    iso,
                    off_cap,
                })
            })
        })
}

/// **What is said of a rim that the wall and its cap do not meet along**,
/// where it is `refused` as a miss from their section. A wall that stops short
/// of its cap along a part of the rim has a section along the rest alone, and
/// how far the rim stands from *that* is no distance between two of the file's
/// statements. Those are the rim's from the wall's end row and from the cap.
///
/// Where both are within the file's band the file is sound, and the edge is
/// one that this run does not build. Otherwise the file misses, by the less of
/// what is proved of the two readings: `refused` keeps its own where the rim
/// is no nearer an end row, as an edge that is none is not.
fn rim_off_its_cap(
    (id, spec): (u64, &EdgeSpec),
    (sa, sb): (&Surface<f64>, &Surface<f64>),
    refused: StepImportError,
    file: FileBand,
) -> StepImportError {
    let StepImportError::Interpretation { refusal, .. } = &refused else {
        return refused;
    };
    let (Some((miss, agrees_at)), Some(off_cap)) =
        (refusal.printed_miss(), printed_off_plane(spec, sa, sb))
    else {
        return refused;
    };
    // The end row that the rim is proved least far from.
    let near = cap_rows(id, sa, sb)
        .filter_map(Result::ok)
        .map(|row| {
            let iso = Curve3::Nurbs(std::sync::Arc::new(row.iso));
            (printed_on(spec, &iso, file), row.off_cap)
        })
        .min_by(|(a, _), (b, _)| a.proved.total_cmp(&b.proved));
    let Some((off_row, row_off_cap)) = near else {
        return refused;
    };
    let least = max_bound(off_row.proved, off_cap);
    if least >= miss {
        return refused;
    }
    // A miss this near is no longer the edge's own length.
    let agrees_at = match agrees_at {
        AgreesAt::AsLongAsTheEdge => AgreesAt::NotOffered,
        other => other,
    };
    if let Err(nearer) = file.agree_within(Reading::EdgeOnDescription, least, || agrees_at) {
        return file.refused(id, nearer);
    }
    if file.read(Reading::EdgeOnDescription, off_row.sup) != Read::Zero {
        return unsettled(
            file,
            id,
            "the printed curve from the wall's end row",
            off_row,
        );
    }
    unbuilt(
        file,
        id,
        format!(
            "an edge between {} that is the wall's own end row, within {:e} m, where that row is \
             within {row_off_cap:e} m of the plane and not within the run's ε, and the section \
             of the two surfaces does not run along all of it",
            pair_names(sa, sb),
            off_row.sup
        ),
        RIM_LANE,
    )
}

/// The farthest that the printed edge is seen to stand off the plane of
/// `sa` and `sb`, of points spread evenly over its trim: proved of the edge,
/// and no bound on it. `None` where neither is a plane.
fn printed_off_plane(spec: &EdgeSpec, sa: &Surface<f64>, sb: &Surface<f64>) -> Option<f64> {
    /// How many stretches of the trim the points part. More would only bring
    /// the distance said nearer to the greatest.
    const STRETCHES: u32 = 16;
    let ((Surface::Plane { frame, .. }, _) | (_, Surface::Plane { frame, .. })) = (sa, sb) else {
        return None;
    };
    let (normal, _) = frame.axis().checked_direction().ok()?;
    let off = |i: u32| {
        let share = f64::from(i) / f64::from(STRETCHES);
        let at = spec.carrier.eval(spec.t0 + share * (spec.t1 - spec.t0));
        (at - frame.origin()).dot(normal).abs()
    };
    Some((0..=STRETCHES).map(off).fold(0.0, max_bound))
}

/// **A wall's boundary column or row as the edge's carrier**, on the
/// column's own parameter where the edge runs with it, or on the column
/// run back (`geom::NurbsCurve3::reversed`), whose parameter `t` is the
/// wall's running coordinate `−t` ([`Running::Mirror`]), where the edge
/// runs against it. The one home of that choice for every rung that
/// carries an edge on a column (the iso rung, a cap's rim). `None` where
/// the edge runs along neither.
fn column_carrier(
    iso: geom::NurbsCurve3<f64>,
    spec: &EdgeSpec,
    unread: &mut Unread,
) -> Option<(geom::NurbsCurve3<f64>, Running)> {
    if unread.runs_along(&iso, spec) {
        return Some((iso, Running::Own));
    }
    let back = iso.reversed();
    unread
        .runs_along(&back, spec)
        .then_some((back, Running::Mirror))
}

/// How the edge on a wall's column is carried ([`column_match`]).
enum ColumnMatch {
    /// The column itself ([`column_carrier`]), with the printed carrier's
    /// certified distance from it where that was read.
    Column(Option<f64>),
    /// The line from `origin` along `chord`, its chart image affine in
    /// the line's parameter (`forward` where the edge starts at the
    /// column's start).
    Line {
        origin: Point3<f64>,
        chord: Vec3<f64>,
        forward: bool,
    },
}

/// **The iso rung's one LOCUS match** of an edge to a wall's column, and
/// what the edge is then carried on. The column's own law chooses the
/// carrier, and the printed carrier, of whatever kind, has only to lie on
/// that carrier over its trim, certified ([`crate::on_built`]) and read
/// Zero at the file's band; the printed carrier's kind chooses nothing:
///
/// - a printed spline the column repeats bit for bit is the column;
/// - a column whose ends are the edge's vertices and that reads as the
///   straight MAP ([`line_on_column`], INV-C5) carries the edge on its
///   line, with the affine chart image that map certifies;
/// - one straight at the band but re-timed along it is the segment as a
///   locus, carried on itself, as is a curved one whose two ends the
///   band reads apart: a printed carrier that lies on the column and runs
///   between its ends covers it;
/// - a curved one that closes on itself is certified against a circle, on
///   which the turn it covers is read: the printed one, or, under a
///   printed spline, the column's own as a witness, with the spline
///   certified on the arc the column covers ([`circle_column_match`]). Any
///   other printed carrier on a closed column is withheld, since lying on
///   it does not say that it runs once round.
///
/// The edge is carried on the column itself ([`column_carrier`]) but for
/// the straight map. `None` withholds the column, and `unread` keeps why
/// where that is no proof that the edge is off it.
fn column_match(
    spec: &EdgeSpec,
    iso: &geom::NurbsCurve3<f64>,
    ends: (Point3<f64>, Point3<f64>),
    unread: &mut Unread,
) -> Option<ColumnMatch> {
    let file = unread.file;
    if let Curve3::Nurbs(n) = &spec.carrier
        && crate::on_built::bitwise_twin(n, iso)
    {
        return Some(ColumnMatch::Column(Some(0.0)));
    }
    let mut on_column = || unread.lies_on(spec, &Curve3::Nurbs(std::sync::Arc::new(iso.clone())));
    match line_on_column(iso, ends, file) {
        Some(LineOnColumn::Chord {
            origin,
            chord,
            forward,
        }) => {
            let line = Curve3::line(origin, geom_core::UnitVec3::chord(chord).0);
            unread.lies_on(spec, &line).map(|_| ColumnMatch::Line {
                origin,
                chord,
                forward,
            })
        }
        Some(LineOnColumn::Locus) => on_column().map(|off| ColumnMatch::Column(Some(off))),
        None if open_between(iso, ends, file) => {
            on_column().map(|off| ColumnMatch::Column(Some(off)))
        }
        None => match &spec.carrier {
            Curve3::Circle(circle) => circle_column_match(iso, circle, ends, None, file)
                .then_some(ColumnMatch::Column(None)),
            Curve3::Nurbs(printed) => {
                let witness = column_circle(iso, ends, file)?;
                circle_column_match(iso, &witness, ends, Some((printed, spec)), file)
                    .then_some(ColumnMatch::Column(None))
            }
            _ => None,
        },
    }
}

/// Whether a column runs between the edge's two printed vertices, one at
/// each of its ends ([`ends_order`]), and does not close on itself.
fn open_between(
    iso: &geom::NurbsCurve3<f64>,
    ends: (Point3<f64>, Point3<f64>),
    file: FileBand,
) -> bool {
    let (Some(&first), Some(&last)) = (iso.control().first(), iso.control().last()) else {
        return false;
    };
    file.read(Reading::RecognizedClosure, first.distance(last)) == Read::Apart
        && ends_order((first, last), ends, file).is_some()
}

/// What a straight column is to the edge whose ends it spans
/// ([`line_on_column`]).
enum LineOnColumn {
    /// The straight MAP: the line from `origin` along `chord`, its chart
    /// image affine (`forward` where the edge starts at the column's
    /// start).
    Chord {
        origin: Point3<f64>,
        chord: Vec3<f64>,
        forward: bool,
    },
    /// The segment as a locus only: a column straight at the band but
    /// re-timed along it, carried on itself.
    Locus,
}

/// **A wall's column whose ends are the edge's printed vertex pair, read
/// as a line** — the one home of the line arm, for the iso rung and a
/// cap's rim. The ends read Zero against the vertices, either way round
/// ([`Reading::IsoEnds`]). Where the column reads as the straight MAP
/// ([`crate::recognize_curve::straight_map`]: its Greville hull, which
/// bounds the column's distance from the affine chord map everywhere and
/// so its straightness too) it is [`LineOnColumn::Chord`]; otherwise,
/// where every control lies on the end-to-end segment at the band
/// ([`Reading::IsoStraight`], one constant weight), it is the segment as a
/// locus, [`LineOnColumn::Locus`]. `None` withholds it.
fn line_on_column(
    iso: &geom::NurbsCurve3<f64>,
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    file: FileBand,
) -> Option<LineOnColumn> {
    let control = iso.control();
    let (first, last) = (*control.first()?, *control.last()?);
    let chord = last - first;
    let len2 = chord.dot(chord);
    if !(len2.is_finite() && len2 > 0.0) {
        return None;
    }
    let zero = |name, gap: f64| file.read(name, gap) == Read::Zero;
    let order = ends_order((first, last), (p_start, p_end), file)?;
    let (origin, chord, forward) = if order.forward {
        (first, chord, true)
    } else {
        (last, -chord, false)
    };
    if crate::recognize_curve::straight_map(iso, file.of_the_build()).is_some() {
        return Some(LineOnColumn::Chord {
            origin,
            chord,
            forward,
        });
    }
    iso.constant_weight()?;
    let (line, length) = geom::Line::chord(first, last);
    control
        .iter()
        .all(|&p| {
            line.param(p).is_finite()
                && zero(Reading::IsoStraight, line.distance_within(p, (0.0, length)))
        })
        .then_some(LineOnColumn::Locus)
}

/// **A wall's column whose locus and coverage are certified against a
/// circle**: the edge's printed circle (a promoted spline's, or a `CIRCLE`
/// the file states), or, for a printed spline, the column's own circle as
/// a witness ([`column_circle`]); its ends the edge's printed vertices
/// ([`ends_order`]). The column's distance from the ARC of that circle it
/// covers ([`crate::recognize_curve::arc_residual`], the promotion's own
/// certificate) reads Zero at the file's band
/// ([`Reading::IsoCircle`]), and it turns about the circle's axis in the
/// edge's sense, or against it where its ends are the vertices the
/// other way round (then it is about the axis reversed, and
/// [`column_carrier`] carries the edge on the reversed column); a closed
/// column on a self-loop is read both ways.
///
/// A printed spline (`printed`) must also cover the same arc: its own
/// arc residual against the circle, turning from the edge's start in the
/// circle's sense over its whole domain, summed with the column's, reads
/// Zero ([`Reading::EdgeOnDescription`]). The column covers the arc within
/// its residual (its azimuth runs continuously over the arc), so every
/// printed point lies within the sum of the column.
///
/// **What carrying the edge on the column moves.** A printed circle lies
/// on the arc the column covers within the column's residual; a promoted
/// spline lies within its promotion residual of that circle besides, and
/// a printed spline read here within the sum above. The edge's
/// `CarrierBuilt` reports the move certified on the column itself
/// ([`printed_on`]), not either bound.
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn circle_column_match(
    iso: &geom::NurbsCurve3<f64>,
    circle: &geom::Circle<f64>,
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    printed: Option<(&geom::NurbsCurve3<f64>, &EdgeSpec)>,
    file: FileBand,
) -> bool {
    let (Some(&first), Some(&last)) = (iso.control().first(), iso.control().last()) else {
        return false;
    };
    let Some(order) = ends_order((first, last), (p_start, p_end), file) else {
        return false;
    };
    let closed = file.read(Reading::RecognizedClosure, first.distance(last)) == Read::Zero;
    // A closed column's ends read both ways round: it runs with the edge
    // about the circle's axis or against it about the reversed one.
    [
        (order.forward, circle.axis()),
        (order.reversed, -circle.axis()),
    ]
    .into_iter()
    .filter(|&(holds, _)| holds)
    .any(|(_, axis)| {
        let arc = |curve: &geom::NurbsCurve3<f64>, axis: Vec3<f64>| {
            crate::recognize_curve::arc_residual(
                curve,
                (
                    circle.frame().origin(),
                    axis,
                    circle.u_ref(),
                    circle.radius(),
                ),
                closed,
            )
            .map(|(residual, _)| residual)
        };
        let Some(column) =
            arc(iso, axis).filter(|&r| file.read(Reading::IsoCircle, r) == Read::Zero)
        else {
            return false;
        };
        // A printed spline turns from the edge's start in the circle's
        // own sense, over its whole domain.
        printed.is_none_or(|(spline, spec)| {
            let (lo, hi) = spline.domain();
            spec.t0 <= lo
                && spec.t1 >= hi
                && arc(spline, circle.axis()).is_some_and(|own| {
                    let gap = geom_core::interval::add_up(own, column);
                    file.read(Reading::EdgeOnDescription, gap) == Read::Zero
                })
        })
    })
}

/// **The circle a curved column is certified against where the printed
/// carrier is no circle**: the curve recognizer's estimate of the column
/// ([`crate::recognize_curve::try_circle`]), a witness frame only, wound
/// in the edge's sense (its axis reversed where the column runs from the
/// edge's end). Both the column and the printed spline are then certified
/// against it ([`circle_column_match`]). `None` where the column reads as
/// no circle at the band.
fn column_circle(
    iso: &geom::NurbsCurve3<f64>,
    ends: (Point3<f64>, Point3<f64>),
    file: FileBand,
) -> Option<geom::Circle<f64>> {
    let (&first, &last) = (iso.control().first()?, iso.control().last()?);
    let order = ends_order((first, last), ends, file)?;
    let Ok(Some((Curve3::Circle(circle), _, _))) = crate::recognize_curve::try_circle(iso, file)
    else {
        return None;
    };
    if order.forward {
        return Some(circle);
    }
    Some(circle.placed(geom::Frame::reversed))
}

/// Which way round a wall's column's ends `(first, last)` are the edge's
/// printed vertices, each end read Zero at the file's band
/// ([`Reading::IsoEnds`]): `forward` where the column starts at the edge's
/// start, `reversed` where it starts at its end — both for a closed
/// column on a self-loop. The one reading of a column's ends for every
/// arm of the iso rung. `None` where neither holds.
fn ends_order(
    (first, last): (Point3<f64>, Point3<f64>),
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    file: FileBand,
) -> Option<EndsOrder> {
    let on = |a: Point3<f64>, b: Point3<f64>| {
        file.read(Reading::IsoEnds, a.distance(p_start)) == Read::Zero
            && file.read(Reading::IsoEnds, b.distance(p_end)) == Read::Zero
    };
    let order = EndsOrder {
        forward: on(first, last),
        reversed: on(last, first),
    };
    (order.forward || order.reversed).then_some(order)
}

/// [`ends_order`]'s answer.
#[derive(Clone, Copy)]
struct EndsOrder {
    /// The column starts at the edge's start.
    forward: bool,
    /// The column starts at the edge's end.
    reversed: bool,
}

/// **A carrier's exact structural signature**: variant tag and field
/// bits. Two carriers are the same
/// value exactly where their signatures are equal (the ledger's
/// `CarrierBuilt` test). A periodic spline is its own variant read through
/// its debug form, which prints every datum round-trip exact; no import
/// path prints one.
fn carrier_sig(carrier: &Curve3<f64>) -> Vec<u64> {
    use geom::CurveData;
    let p = |p: &Point3<f64>| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()];
    match carrier.data() {
        CurveData::Analytic(data) => {
            let tag: u64 = match carrier {
                Curve3::Line(_) => 0,
                Curve3::Circle(_) => 1,
                Curve3::Ellipse(_) => 2,
                Curve3::Spiric { .. } => 3,
                Curve3::Nurbs(_) | Curve3::Periodic(_) => {
                    unreachable!("a spline carrier's data is not analytic")
                }
            };
            // An ellipse stores its centre or its anchor, and the two
            // read as one value: an anchor's walk is three scalars
            // longer, its phase, and a signature is compared whole.
            core::iter::once(tag)
                .chain(
                    data.into_iter()
                        .flat_map(|(_, value)| value.scalars())
                        .map(f64::to_bits),
                )
                .collect()
        }
        CurveData::Nurbs(n) => {
            let knots = n.knot_values();
            let runs: Vec<(f64, usize)> = knots.runs().collect();
            let mut sig = vec![
                4,
                knots.degree() as u64,
                runs.len() as u64,
                n.control().len() as u64,
            ];
            sig.extend(runs.iter().flat_map(|&(k, m)| [k.to_bits(), m as u64]));
            sig.extend(n.control().iter().flat_map(p));
            sig.extend(n.weights().iter().map(|w| w.to_bits()));
            sig
        }
        CurveData::Periodic(n) => core::iter::once(5)
            .chain(format!("{n:?}").bytes().map(u64::from))
            .collect(),
    }
}

/// **Every vertex built** (module docs, step 3), and every deferred
/// carrier with it.
///
/// - **Fixed**: a vertex the description fixes is an end of a wall's whole
///   iso it stands at ([`iso_end`]), the root of a surface around it along
///   a built carrier through it that the surface does not hold
///   ([`rooted`]), or a sphere's pole or a cone's apex its generators cross
///   at ([`singular_point`]), or the crossing of a spline wall, or along a
///   spline edge, that no root is solved for ([`crossed`]), which is asked too
///   where the root found is contradicted by the file or stands off a surface
///   around the vertex. A root the run's band does not decide refuses
///   [`StepImportError::BuildEscalated`]; a vertex every root asked of
///   answers unsupported refuses [`StepImportError::NotYetSupported`], or
///   [`StepImportError::BuildSpent`] where a cap is why.
/// - **Free**: a vertex the description leaves free along one built
///   carrier (a seam's end on a rim, a split along one locus) is the foot
///   of its printed point on that kernel-built carrier: the printed value
///   choosing among equally valid models, not a cache. Certification reads
///   it at ε on every incident carrier.
/// - A deferred carrier is built through its built ends once they are
///   ([`deferred_carrier`]), and may fix the vertices it reaches.
///
/// The worklist roots every vertex it can, builds every deferred carrier
/// whose ends are built, and only then foots one free vertex, in id
/// order; a vertex no built carrier reaches refuses. Every move off the
/// printed point is read at the file's band and reported.
fn build_vertices(
    solid: &SolidSpec,
    sides: &BTreeMap<u64, (usize, usize)>,
    chosen: &mut BTreeMap<u64, Chosen>,
    tol: Tol,
    file: FileBand,
    moves: &mut Vec<StructureNormalization>,
) -> Result<BTreeMap<u64, Point3<f64>>, StepImportError> {
    let eps_band = geom_core::Band::linear(tol).map_err(|_| StepImportError::Topology {
        id: solid.id,
        what: "the run's tolerance makes no band to build at",
    })?;
    // Each vertex's edges and the faces around it.
    let mut around: BTreeMap<u64, (Vec<u64>, Vec<usize>)> = BTreeMap::new();
    for (&id, spec) in &solid.edges {
        let (plus, minus) = sides[&id];
        for v in [spec.start, spec.end] {
            let slot = around.entry(v).or_default();
            if !slot.0.contains(&id) {
                slot.0.push(id);
            }
            for f in [plus, minus] {
                if !slot.1.contains(&f) {
                    slot.1.push(f);
                }
            }
        }
    }
    // A vertex no edge ends at is no vertex of the model: assembly reaches
    // a vertex only through its edges, and a vertex loop's vertex is
    // never recorded (the whole sphere it bounds is built with its own
    // poles). It is left out, so no printed point stands in the model.
    let mut built: BTreeMap<u64, Point3<f64>> = BTreeMap::new();
    let place = |v: u64,
                 point: Point3<f64>,
                 built: &mut BTreeMap<u64, Point3<f64>>,
                 moves: &mut Vec<StructureNormalization>|
     -> Result<(), StepImportError> {
        let printed = solid.vertices[&v];
        let moved = point.distance(printed);
        file.agree_at(v, Reading::VertexBuilt, moved)?;
        if moved > 0.0 {
            moves.push(StructureNormalization {
                face: v,
                kind: NormalizationKind::VertexBuilt { moved_by: moved },
                file_census: FaceCensus::EMPTY,
                kernel_census: FaceCensus::EMPTY,
            });
        }
        built.insert(v, crate::signed_zero::plus_zero_point(point));
        Ok(())
    };
    loop {
        let mut progress = false;
        for (&v, (edges, faces)) in &around {
            if built.contains_key(&v) {
                continue;
            }
            let printed = solid.vertices[&v];
            if let Some(point) = iso_end(chosen, edges, printed, file) {
                place(v, point, &mut built, moves)?;
                progress = true;
                continue;
            }
            let corner = Corner {
                solid,
                chosen,
                edges,
                sides,
                faces,
                id: v,
                printed,
                file,
                band: eps_band,
            };
            let fixed = match rooted(&corner) {
                Ok(Rooted::At(point)) => Some(root_or_crossing(&corner, point)?),
                Ok(Rooted::Unfixed) => singular_point(solid, faces, printed, file)?,
                // What the reading contradicts is built from the file, so
                // the vertex's record is what is reported.
                Ok(Rooted::Fault(what)) => {
                    return Err(StepImportError::Topology { id: v, what });
                }
                Ok(Rooted::Unsupported(what, out)) => {
                    match singular_point(solid, faces, printed, file)?
                        .or_else(|| straight_iso_end(chosen, edges, printed, file))
                    {
                        Some(point) => Some(point),
                        // The crossings are asked last, so a vertex another
                        // construction fixes is built as it is without them.
                        None => match crossed(&corner)? {
                            Some(point) => Some(point),
                            None => return Err(unrooted(file, v, &what, out)),
                        },
                    }
                }
                Err(source) => {
                    return Err(escalated_at(
                        file,
                        (BuiltEntity::Vertex, v),
                        BuildQuestion::Meeting,
                        source,
                    ));
                }
            };
            if let Some(point) = fixed {
                place(v, point, &mut built, moves)?;
                progress = true;
            }
        }
        for (&id, c) in chosen.iter_mut() {
            let (Some(deferred), None) = (c.deferred, &c.carrier) else {
                continue;
            };
            let spec = &solid.edges[&id];
            let ends = (built.get(&spec.start), built.get(&spec.end));
            let ready = match deferred {
                Deferred::Segment | Deferred::Section(_) => matches!(ends, (Some(_), Some(_))),
                Deferred::Generator | Deferred::Seam => !matches!(ends, (None, None)),
            };
            if !ready {
                continue;
            }
            // A generator through one built end: the other end is fixed
            // on it, or footed there, by the next pass.
            let (a, b) = match ends {
                (Some(&a), Some(&b)) => (a, b),
                (Some(&a), None) => (a, a),
                (None, Some(&b)) => (b, b),
                (None, None) => continue,
            };
            let surface = solid.surface(sides[&id].0);
            let made = match deferred {
                Deferred::Section(normal) => {
                    let (edge, faces) = ((id, spec), sides[&id]);
                    // question-mark: not-a-search — every edge of the shell needs its carrier.
                    let (section, off) =
                        plane_section(solid, edge, faces, normal, (a, b), eps_band, file)?;
                    c.stands = Some(Stands { off, own: None });
                    Deferral::Built(section)
                }
                _ => deferred_carrier(id, spec, surface, deferred, (a, b), file)?,
            };
            match made {
                Deferral::Built(carrier) => c.carrier = Some(carrier),
                Deferral::Waits(on) => c.deferred = Some(on),
            }
            progress = true;
        }
        if progress {
            continue;
        }
        // Nothing fixed: foot the first free vertex on a built carrier
        // through it, intrinsic carriers first; or, where only carriers
        // waiting on it reach it (a whole torus's one vertex), on the one
        // surface around it.
        let unplaced = || around.iter().filter(|(v, _)| !built.contains_key(*v));
        let free = unplaced()
            .find_map(|(&v, (edges, _))| {
                footed(chosen, edges, solid.vertices[&v], file.band()).map(|p| (v, p))
            })
            .or_else(|| {
                unplaced().find_map(|(&v, (_, faces))| {
                    one_surface_around(solid, faces)
                        .and_then(|surface| surface.foot(solid.vertices[&v]))
                        .map(|p| (v, p))
                })
            });
        match free {
            Some((v, point)) => place(v, point, &mut built, moves)?,
            None => break,
        }
    }
    if let Some((&v, (edges, _))) = around.iter().find(|(v, _)| !built.contains_key(*v)) {
        let foot = |e: &u64| {
            let carrier = chosen[e].carrier.as_ref()?;
            param_at(carrier, solid.vertices[&v], file.band()).err()
        };
        if let Some(out) = edges.iter().find_map(foot) {
            let what = "the foot of a vertex on the curve built for an edge ending at it";
            return Err(spent_on(
                file,
                (BuiltEntity::Vertex, v),
                what.to_owned(),
                out,
            ));
        }
        return Err(not_yet(
            file,
            (BuiltEntity::Vertex, v),
            "a vertex no built carrier reaches: every edge ending at it waits on it".to_owned(),
            ONE_SURFACE_LANE,
        ));
    }
    Ok(built)
}

/// The refusal of vertex `v`, which its description fixes and no
/// construction read ([`Rooted::Unsupported`]): the cap that was reached,
/// where that is why, and the root the kernel does not solve where not.
fn unrooted(file: FileBand, v: u64, what: &str, out: Option<RanOut>) -> StepImportError {
    let (vertex, what) = (
        (BuiltEntity::Vertex, v),
        format!("a vertex its description fixes: {what}"),
    );
    match out {
        Some(out) => spent_on(file, vertex, what, out),
        None => not_yet(file, vertex, what, ROOT_LANE),
    }
}

/// The one surface record every face around a vertex lies on, if they
/// share one.
fn one_surface_around<'a>(solid: &'a SolidSpec, faces: &[usize]) -> Option<&'a Surface<f64>> {
    let (&first, rest) = faces.split_first()?;
    let record = solid.faces[first].record;
    rest.iter()
        .all(|&f| solid.faces[f].record == record)
        .then_some(solid.surface(first))
}

/// **A chart singularity the vertex's faces' generators cross at**: a
/// sphere's pole or a cone's apex, where the printed point stands at the
/// file's band and every face around the vertex is that one surface.
fn singular_point(
    solid: &SolidSpec,
    faces: &[usize],
    printed: Point3<f64>,
    file: FileBand,
) -> Result<Option<Point3<f64>>, StepImportError> {
    let Some(surface) = one_surface_around(solid, faces) else {
        return Ok(None);
    };
    let point = match *surface {
        Surface::Cone(cone) => cone.apex(),
        Surface::Sphere {
            frame: carrier_frame,
            radius,
            ..
        } => {
            let center = carrier_frame.origin();
            let Some(frame) = surface.frame() else {
                return Ok(None);
            };
            let axis = frame.axis();
            let side = if (printed - center).dot(axis) >= 0.0 {
                radius.get()
            } else {
                -radius.get()
            };
            center + axis * side
        }
        _ => return Ok(None),
    };
    Ok((file.read(Reading::VertexBuilt, point.distance(printed)) == Read::Zero).then_some(point))
}

/// **An end of a wall's iso a vertex stands at**: an edge described as
/// a spline wall's iso (a boundary column or row, or an interior row a
/// plane holds) is carried on the whole iso, whose domain ends are fixed
/// by the description: where the iso meets the wall's own boundary (the
/// corner of a knot-split wall's piece among them, where a crease line
/// meets the wall's rim). The edge need not span the whole iso (an
/// interior row may end at a third face), so this reads only the iso's
/// ends: the one the printed point reads Zero against at the file's
/// band, which the file cannot tell from the vertex; none where both do
/// (a closed iso) or neither, and a vertex inside the iso's domain is
/// [`rooted`].
fn iso_end(
    chosen: &BTreeMap<u64, Chosen>,
    edges: &[u64],
    printed: Point3<f64>,
    file: FileBand,
) -> Option<Point3<f64>> {
    edges.iter().find_map(|e| {
        let c = &chosen[e];
        let (Description::Iso { .. }, Some(Curve3::Nurbs(iso))) = (&c.description, &c.carrier)
        else {
            return None;
        };
        let (lo, hi) = iso.domain();
        end_at([lo, hi].map(|t| iso.eval(t)), printed, file)
    })
}

/// **An end of a straight iso a vertex stands at**: [`iso_end`] of an edge
/// carried on the line that a wall's side is, whose ends are the side's. A
/// line has roots with the other surfaces at the vertex, so this is asked
/// where those have no construction: at a corner where only spline walls
/// meet, which is an end of a side of each.
fn straight_iso_end(
    chosen: &BTreeMap<u64, Chosen>,
    edges: &[u64],
    printed: Point3<f64>,
    file: FileBand,
) -> Option<Point3<f64>> {
    edges.iter().find_map(|e| {
        let Chosen {
            carrier: Some(line @ Curve3::Line(_)),
            iso:
                Some(IsoMap {
                    running: Running::Chord { len, .. },
                    ..
                }),
            ..
        } = &chosen[e]
        else {
            return None;
        };
        end_at([line.eval(0.0), line.eval(*len)], printed, file)
    })
}

/// The one of an iso's two ends the printed point reads Zero against at
/// the file's band ([`iso_end`]).
fn end_at(ends: [Point3<f64>; 2], printed: Point3<f64>, file: FileBand) -> Option<Point3<f64>> {
    let [lo, hi] = ends
        .map(|p| (file.read(Reading::VertexBuilt, p.distance(printed)) == Read::Zero).then_some(p));
    match (lo, hi) {
        (Some(p), None) | (None, Some(p)) => Some(p),
        _ => None,
    }
}

/// **A vertex to place**: the surfaces and the edges around it, and the point
/// the file prints for it.
struct Corner<'a> {
    solid: &'a SolidSpec,
    chosen: &'a BTreeMap<u64, Chosen>,
    /// The edges ending at the vertex.
    edges: &'a [u64],
    /// Each edge's two faces.
    sides: &'a BTreeMap<u64, (usize, usize)>,
    /// The faces around the vertex.
    faces: &'a [usize],
    id: u64,
    printed: Point3<f64>,
    file: FileBand,
    /// The run's band.
    band: geom_core::Band,
}

impl Corner<'_> {
    /// Whether the file agrees that the vertex is at `p`.
    fn agrees(&self, p: Point3<f64>) -> bool {
        self.file
            .read(Reading::VertexBuilt, p.distance(self.printed))
            == Read::Zero
    }

    /// The greatest distance that `p` is proved to stand within of a surface
    /// around the vertex, and that surface's face.
    fn farthest(&self, p: Point3<f64>) -> (f64, u64) {
        self.faces
            .iter()
            .map(|&f| {
                let off = off_surface(self.solid.surface(f), p, self.band);
                (off, self.solid.faces[f].id)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f64::INFINITY, self.id))
    }

    /// Whether `p` is proved within the run's ε of every surface around it.
    fn proves(&self, p: Point3<f64>) -> bool {
        self.farthest(p).0 <= self.band.zero()
    }

    /// The greatest distance read of `p` from a carrier built for an edge
    /// ending at the vertex. Where two surfaces cross at almost no angle, a
    /// point near both can stand far along one of their edges from another
    /// one's carrier. It chooses between points and proves nothing of one: a
    /// carrier is itself a fit.
    fn off_carriers(&self, p: Point3<f64>) -> f64 {
        let built = self.edges.iter().map(|e| &self.chosen[e]);
        let built = built.filter(|c| c.intrinsic);
        built
            .filter_map(|c| c.carrier.as_ref())
            .map(|carrier| {
                let foot = match carrier {
                    Curve3::Nurbs(n) => n.project(p).best.map(|foot| foot.t),
                    _ => carrier.param_near(p, 0.0),
                };
                foot.map_or(f64::INFINITY, |t| carrier.eval(t).distance(p))
            })
            .fold(0.0, max_bound)
    }

    /// The faces whose surface edge `e` does not run on.
    fn across(&self, e: u64) -> impl Iterator<Item = (u64, &Surface<f64>)> {
        let (plus, minus) = self.sides[&e];
        let held = [plus, minus].map(|f| self.solid.faces[f].record);
        self.faces
            .iter()
            .filter(move |&&f| !held.contains(&self.solid.faces[f].record))
            .map(|&f| (self.solid.faces[f].id, self.solid.surface(f)))
    }
}

/// The order of two points by their coordinates: a choice between two that
/// nothing else tells apart, and that the file's order does not make.
fn by_place(a: Point3<f64>, b: Point3<f64>) -> std::cmp::Ordering {
    a.x.total_cmp(&b.x)
        .then(a.y.total_cmp(&b.y))
        .then(a.z.total_cmp(&b.z))
}

/// What the fixing constructions around a vertex answered ([`rooted`]).
enum Rooted {
    /// A definite root: the vertex.
    At(Point3<f64>),
    /// No construction fixes the vertex here: none was asked, or one read
    /// a definite no-root, a decided graze, or a reading in the band at a
    /// tangency, which fixes the vertex no better than a graze. The vertex
    /// is free.
    Unfixed,
    /// Every construction asked answered that it does not solve this
    /// root (a surface with no normal where it is sought among them): the
    /// vertex is fixed by a construction the kernel does not have, or by
    /// one whose cap was reached first.
    Unsupported(String, Option<RanOut>),
    /// A construction's reading contradicts itself, in words: nothing
    /// decided reads past it.
    Fault(&'static str),
}

/// The root of a face's surface along a built intrinsic carrier ending at the
/// vertex that the surface does not hold. A carrier that the surface crosses
/// at almost no angle has its root far along it, so the first root, in edge
/// then face order, is taken where the file agrees with it and it is within the
/// run's ε of every surface around the vertex, proved, and of every carrier
/// built there. Where none is, every root is read, and the file's agreement,
/// that proof, and then the least distance from the carriers choose, in that
/// order.
///
/// The vertex's tangent edges are asked first: any other carrier through a
/// vertex on a tangency grazes one of its two surfaces there, where a root
/// is square-root-conditioned on the tangency's gap. A reading the run's band
/// does not decide is kept and the search goes on, as a climb keeps what it
/// passes over: a definite root answers, and the first escalation refuses only
/// where none does.
///
/// **Every verdict ends.** A definite no-root and a decided graze say the
/// surface does not fix the vertex along that carrier, and so does the
/// spline lane's escalation (`CornerVerdict::Undecided`: a tangency's band
/// reading, an end window beside a found root, or the storing door's band
/// readings of a transverse root), which fixes it at no root the kernel
/// read and admitted.
/// A vertex left free is footed from its printed point and read at ε on
/// every incident carrier; where a free vertex is a corner of a plane
/// face (the tangent third face among them), the at-rest gate's check 3
/// reads it on that plane (`topo::validate_geometric`, planar-face
/// corners, `ValidationError::PlanarFaceResidual`; its row is `topo`'s
/// `tier3_tests::offset_plane_at_rest_fails_planar_residuals`). An unsupported
/// root (among them a surface with no normal where the root is sought: a
/// spline surface has no implicit form to read one from) says nothing:
/// where every construction
/// asked answers so, the vertex is [`Rooted::Unsupported`], never footed.
fn rooted(corner: &Corner<'_>) -> Result<Rooted, geom_core::Indeterminate> {
    let (chosen, edges) = (corner.chosen, corner.edges);
    let (printed, band) = (corner.printed, corner.band);
    let placing = widely(corner.file.band());
    let mut least: Option<((bool, bool, f64), Point3<f64>)> = None;
    let mut unsettled = None;
    let mut unsupported = None;
    let mut decided = false;
    let tangent_first = edges
        .iter()
        .filter(|e| matches!(chosen[e].description, Description::Tangent))
        .chain(
            edges
                .iter()
                .filter(|e| !matches!(chosen[e].description, Description::Tangent)),
        );
    for &e in tangent_first {
        let c = &chosen[&e];
        let Some(carrier) = c.carrier.as_ref().filter(|_| c.intrinsic) else {
            continue;
        };
        let spec = &corner.solid.edges[&e];
        for (face, surface) in corner.across(e) {
            // The edge as the carrier the root's sine is read on holds it;
            // where its ends' feet on that carrier do not resolve, the
            // printed edge it stands in for. No file in the test suite
            // takes that fallback: a foot fails to resolve only where a
            // spline carrier's projection runs out its Newton budget (or
            // on a periodic carrier, which the build has made a spline by
            // here), and a valid file's printed edge stands within its
            // tolerance of the carrier it is read on.
            let printed_edge = (&spec.carrier, (spec.t0, spec.t1));
            // Where the search for a foot ran out the printed edge stands in
            // too, and only a root found is believed of it.
            let (edge, out) = match span_on(carrier, spec, placing) {
                Ok(span) => (span.map_or(printed_edge, |span| (carrier, span)), None),
                Err(out) => (printed_edge, Some(out)),
            };
            let at = || format!("face #{face}'s surface along edge #{e}");
            let read = root_read(
                root_on(surface, carrier, printed, edge, (placing, band)),
                at,
            );
            match levered(read, out, at) {
                RootRead::At(point) => {
                    let (agreed, proved) = (corner.agrees(point), corner.proves(point));
                    let off = corner.off_carriers(point);
                    if agreed && proved && off <= band.zero() {
                        return Ok(Rooted::At(point));
                    }
                    // Agreed before not, and proved before not.
                    let nearer = least.is_none_or(|((agreed_was, proved_was, was), at)| {
                        agreed_was
                            .cmp(&agreed)
                            .then(proved_was.cmp(&proved))
                            .then(off.total_cmp(&was))
                            .then_with(|| by_place(point, at))
                            .is_lt()
                    });
                    if nearer {
                        least = Some(((agreed, proved, off), point));
                    }
                }
                RootRead::Fault(what) => return Ok(Rooted::Fault(what)),
                RootRead::Unsupported(what, out) => {
                    unsupported.get_or_insert((what, out));
                }
                RootRead::Decided => decided = true,
                RootRead::Unsettled(source) => {
                    unsettled.get_or_insert(source);
                }
            }
        }
    }
    if let Some((_, point)) = least {
        return Ok(Rooted::At(point));
    }
    if let Some(source) = unsettled {
        return Err(source);
    }
    Ok(match unsupported {
        Some((what, out)) if !decided => Rooted::Unsupported(what, out),
        _ => Rooted::Unfixed,
    })
}

/// The kinds of carrier [`crossed`] takes a vertex along, the most exact
/// first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CarrierKind {
    /// An analytic curve.
    Exact,
    /// A wall's own iso.
    Iso,
    /// A section's fitted spline, which stands off its surfaces by up to the
    /// run's ε, and by more along itself where the third surface crosses it at
    /// a small angle.
    Fitted,
}

impl CarrierKind {
    const ORDER: [Self; 3] = [Self::Exact, Self::Iso, Self::Fitted];

    fn of(c: &Chosen, carrier: &Curve3<f64>) -> Self {
        match carrier {
            Curve3::Nurbs(_) | Curve3::Periodic(_)
                if matches!(c.description, Description::Iso { .. }) =>
            {
                Self::Iso
            }
            Curve3::Nurbs(_) | Curve3::Periodic(_) => Self::Fitted,
            _ => Self::Exact,
        }
    }
}

/// **A vertex only a spline wall or a spline edge fixes**, where
/// [`topo::root_along`] solves none of its roots ([`topo::solves_root`]): the
/// crossing of a surface around it with a carrier through it
/// ([`topo::crossing_along`]), proved to stand within the run's ε of every
/// surface around it. `None` where every pair asked for is read and none
/// crosses at the vertex: it may touch there, which fixes no point.
///
/// The carrier is chosen by its kind ([`CarrierKind`]), and among the
/// crossings of one kind the one whose greatest distance from the surfaces is
/// least is taken, so the file's order chooses nothing. A crossing that a
/// surface is not proved to hold, or that the file contradicts, gives way to
/// one that is proved and that the file agrees with, of its kind or a later
/// one: a carrier that grazes the surface is near it far from the vertex.
///
/// # Errors
///
/// A crossing the printed point does not single out, one that a surface
/// around the vertex is not proved to hold, a fault of the reading, and,
/// where no crossing is read, the first one that was asked for and not read,
/// with why.
fn crossed(corner: &Corner<'_>) -> Result<Option<Point3<f64>>, StepImportError> {
    let (file, band) = (corner.file, corner.band);
    let vertex = (BuiltEntity::Vertex, corner.id);
    let (mut unread, mut unproved, mut astray) = (None, None, None);
    for kind in CarrierKind::ORDER {
        let mut read = Vec::new();
        for &e in corner.edges {
            let c = &corner.chosen[&e];
            let Some(carrier) = c.carrier.as_ref().filter(|_| c.intrinsic) else {
                continue;
            };
            if CarrierKind::of(c, carrier) != kind {
                continue;
            }
            for (face, surface) in corner.across(e) {
                if topo::solves_root(surface, carrier) {
                    continue;
                }
                let at = || format!("face #{face}'s surface along edge #{e}");
                match crossing_on(surface, carrier, &corner.solid.edges[&e], corner, at)? {
                    RootRead::At(point) => read.push(point),
                    RootRead::Fault(what) => {
                        return Err(StepImportError::Topology {
                            id: corner.id,
                            what,
                        });
                    }
                    RootRead::Unsupported(what, out) => {
                        unread.get_or_insert_with(|| unrooted(file, corner.id, &what, out));
                    }
                    RootRead::Decided => {}
                    RootRead::Unsettled(source) => {
                        unread.get_or_insert_with(|| {
                            escalated_at(file, vertex, BuildQuestion::Meeting, source)
                        });
                    }
                }
            }
        }
        let read = read.into_iter().map(|p| (p, corner.farthest(p)));
        let best = read.min_by(|(p, (off, _)), (q, (than, _))| {
            let astray = corner.agrees(*q).cmp(&corner.agrees(*p));
            astray
                .then(off.total_cmp(than))
                .then_with(|| by_place(*p, *q))
        });
        let Some((point, (off, face))) = best else {
            continue;
        };
        if off <= band.zero() {
            if corner.agrees(point) {
                return Ok(Some(point));
            }
            astray.get_or_insert(point);
            continue;
        }
        let what = format!(
            "a vertex a spline wall fixes, whose crossing is not proved within ε of face \
             #{face}'s surface (it stands up to {off:e} m off)"
        );
        unproved.get_or_insert_with(|| not_yet(file, vertex, what, ROOT_LANE));
    }
    if let Some(refused) = unproved {
        return Err(refused);
    }
    match (astray, unread) {
        (None, Some(refused)) => Err(refused),
        (astray, _) => Ok(astray),
    }
}

/// **The vertex of a corner whose root is `root`.** A root the file
/// contradicts, or one off a surface around the vertex, may be one at a graze,
/// far along its carrier: a crossing the file agrees with is better placed, and
/// where none is found the root stands, for the file to be held to.
///
/// # Errors
///
/// The refusal of a crossing not read, where the file contradicts the root: the
/// root is then no answer to hold the file to. A root the file agrees with is
/// certified with its edges, so such a crossing takes nothing from it.
fn root_or_crossing(
    corner: &Corner<'_>,
    root: Point3<f64>,
) -> Result<Point3<f64>, StepImportError> {
    let agreed = corner.agrees(root);
    if agreed && corner.proves(root) {
        return Ok(root);
    }
    match crossed(corner) {
        Err(refused) if !agreed => Err(refused),
        crossing => {
            let better = crossing.ok().flatten();
            Ok(better.filter(|&p| corner.agrees(p)).unwrap_or(root))
        }
    }
}

/// The crossing of `surface` with the carrier of the edge `spec` that the
/// vertex's printed point names ([`topo::crossing_along`]), `at` wording where
/// it was asked. The edge's span and the point's foot only place the crossing,
/// so they are read past the band the printed curve is within of its carrier.
///
/// # Errors
///
/// A second crossing the printed point does not tell from the first.
fn crossing_on(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    spec: &EdgeSpec,
    corner: &Corner<'_>,
    at: impl Fn() -> String,
) -> Result<RootRead, StepImportError> {
    let (file, wide) = (corner.file, widely(corner.file.band()));
    let feet = span_on(carrier, spec, wide)
        .and_then(|span| Ok(span.zip(param_at(carrier, corner.printed, wide)?)));
    let (span, seed) = match feet {
        Ok(Some(feet)) => feet,
        Ok(None) => {
            let what = format!("{}: the edge has no foot on its carrier", at());
            return Ok(RootRead::Unsupported(what, None));
        }
        Err(out) => {
            let what = format!("{}: the edge's span on its carrier", at());
            return Ok(RootRead::Unsupported(what, Some(out)));
        }
    };
    let stated = (corner.printed, seed, file.band().zero());
    let placed = match topo::crossing_along(surface, carrier, stated, span, corner.band) {
        Ok(Ok(topo::Crossing::At(t))) => Ok(Ok(carrier.eval(t))),
        Ok(Ok(topo::Crossing::Ambiguous { apart })) => {
            return Err(file.refused(corner.id, file.ambiguous(Reading::VertexBuilt, apart)));
        }
        Ok(Err(verdict)) => Ok(Err(Unrooted::Verdict(verdict))),
        Err(source) => Err(source),
    };
    Ok(root_read(placed, at))
}

/// A distance `p` is proved to stand within of `surface`: that of the
/// surface's own point at `p`'s chart image, in enclosures. Infinite where no
/// image is read.
fn off_surface(surface: &Surface<f64>, p: Point3<f64>, band: geom_core::Band) -> f64 {
    let uv = match surface {
        Surface::Nurbs(wall) => wall.project(p).best.map(|foot| (foot.u, foot.v)),
        _ => {
            let read = surface.chart_point(p, band).ok();
            read.map(|read| (read.uv.x, read.uv.y))
        }
    };
    uv.map_or(f64::INFINITY, |(u, v)| {
        let at = |x| geom_core::Interval::from_bounds(x, x);
        let surface = geom_core::scalar_map::Included::included::<geom_core::Interval>(surface);
        geom_core::interval::certified_hi(surface.eval(at(u), at(v)).distance(included(p)))
    })
}

/// What one construction's root read says of the vertex ([`root_read`]).
#[derive(Debug)]
enum RootRead {
    /// A definite root: the vertex.
    At(Point3<f64>),
    /// A reading that contradicts itself, in words: nothing decided reads
    /// past it.
    Fault(&'static str),
    /// The construction does not fix the vertex here, in words: it does
    /// not solve this root, or its reading did not run to an answer or
    /// keep the crossing it found; with the cap, where one was reached.
    Unsupported(String, Option<RanOut>),
    /// A definite no-root, a decided graze, or the spline lane's escalation
    /// (`CornerVerdict::Undecided`, `topo::root_along`'s three kinds): the
    /// vertex is free of it. Nothing of the undecided reading is admitted or used as a
    /// value; it says only that this construction does not fix the vertex.
    Decided,
    /// A reading in the band.
    Unsettled(geom_core::Indeterminate),
}

/// **One construction's root answer, read** ([`rooted`]): `at` words
/// where it was asked. A fault fails loud; a limit of the reading (an
/// unread stretch, a crossing the door could not keep) fixes nothing and
/// decides nothing; only a definite no-root or a graze is decided.
fn root_read(
    answer: Result<Result<Point3<f64>, Unrooted>, geom_core::Indeterminate>,
    at: impl FnOnce() -> String,
) -> RootRead {
    use topo::CornerVerdict as C;
    let verdict = match answer {
        Ok(Ok(point)) => return RootRead::At(point),
        Ok(Err(Unrooted::Spent(out))) => {
            let what = format!("{}: its foot on the edge's carrier", at());
            return RootRead::Unsupported(what, Some(out));
        }
        Ok(Err(Unrooted::Verdict(verdict))) => verdict,
        Err(source) => return RootRead::Unsettled(source),
    };
    match verdict {
        C::Fault { what } => RootRead::Fault(what),
        C::Unsupported { what } => RootRead::Unsupported(format!("{}: {what}", at()), None),
        C::Unread { .. } | C::Unstored { .. } | C::PathUnread { .. } => {
            RootRead::Unsupported(format!("{}: {verdict}", at()), None)
        }
        C::ReturnUnread { spent } => {
            RootRead::Unsupported(format!("{}: {verdict}", at()), Some(spent))
        }
        // The spline lane's escalation (`root_along`'s three kinds: a
        // tangency's band reading, an end window beside a found root, the
        // door's band readings of a transverse root) fixes the vertex at
        // no root the kernel read and admitted, so it fixes nothing.
        C::NoRoot | C::ComesBack { .. } | C::Graze { .. } | C::Undecided { .. } => {
            RootRead::Decided
        }
    }
}

/// `read`, whose edge's span on its carrier was not found where `out` says
/// that the search for it ran out: a root is one all the same, and nothing
/// else read on the printed edge in its place decides.
fn levered(read: RootRead, out: Option<RanOut>, at: impl FnOnce() -> String) -> RootRead {
    match (read, out) {
        (RootRead::Decided | RootRead::Unsettled(_), Some(out)) => {
            let what = format!("{}: the edge's span on its carrier", at());
            RootRead::Unsupported(what, Some(out))
        }
        (read, _) => read,
    }
}

/// Why [`root_on`] answers no root.
#[derive(Debug)]
enum Unrooted {
    /// What the root door said.
    Verdict(topo::CornerVerdict<f64>),
    /// The search for the seed, the point's foot on the carrier, ran out.
    Spent(RanOut),
}

/// **The root of `surface` along `carrier` from `printed`, settled**
/// ([`settled`]): Newton seeded at its own root again, so building the
/// vertex from its own point gives it back. `None` where no root lies
/// along the carrier there. `edge` is the edge as a span of `carrier`
/// ([`span_on`]; the printed edge where its feet do not resolve), whose
/// reach from each point a graze is read at levers it
/// ([`topo::root_along`]). The seed is `printed`'s foot, read at `placing`:
/// it only places the search, and the file may print the point far coarser than
/// `band`.
fn root_on(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    printed: Point3<f64>,
    edge: (&Curve3<f64>, (f64, f64)),
    (placing, band): (geom_core::Band, geom_core::Band),
) -> Result<Result<Point3<f64>, Unrooted>, geom_core::Indeterminate> {
    let mut verdict = None;
    let root = |p: Point3<f64>| -> Result<Option<Point3<f64>>, geom_core::Indeterminate> {
        let seed = match param_at(carrier, p, placing) {
            Ok(Some(seed)) => seed,
            Ok(None) => return Ok(None),
            Err(out) => {
                verdict.get_or_insert(Unrooted::Spent(out));
                return Ok(None);
            }
        };
        Ok(
            match topo::root_along(surface, carrier, seed, edge, band)? {
                Ok(t) => Some(carrier.eval(t)),
                Err(v) => {
                    verdict.get_or_insert(Unrooted::Verdict(v));
                    None
                }
            },
        )
    };
    Ok(match settled(printed, root)? {
        Some(point) => Ok(point),
        None => Err(verdict.unwrap_or(Unrooted::Verdict(topo::CornerVerdict::NoRoot))),
    })
}

/// The printed point's foot on the first built carrier ending at the
/// vertex, intrinsic carriers first.
fn footed(
    chosen: &BTreeMap<u64, Chosen>,
    edges: &[u64],
    printed: Point3<f64>,
    band: geom_core::Band,
) -> Option<Point3<f64>> {
    let by_rank = edges
        .iter()
        .filter(|e| chosen[*e].intrinsic)
        .chain(edges.iter().filter(|e| !chosen[*e].intrinsic));
    by_rank
        .into_iter()
        .find_map(|e| settled_foot(chosen[e].carrier.as_ref()?, printed, band))
}

/// How many times [`settled`] re-reads before it reads the cycle it has
/// entered.
const SETTLE: usize = 8;

/// **A construction of a point from a point, settled**: `make` read again
/// on its own output until a point repeats, and the least point of the
/// cycle it entered (by its coordinates' total order). A foot or a root
/// computed from a seed lands within rounding of the locus, and computing
/// it again from that point may step back (a circle whose frame sits a
/// rounding off its plane alternates between two feet; Newton from either
/// of two seeds lands on the other): the settled point is the one point
/// every member of the cycle returns, so building it again from it gives
/// it back. The build's output is the next import's input, and its
/// export a fixed point.
fn settled(
    start: Point3<f64>,
    mut make: impl FnMut(Point3<f64>) -> Result<Option<Point3<f64>>, geom_core::Indeterminate>,
) -> Result<Option<Point3<f64>>, geom_core::Indeterminate> {
    let key = |p: &Point3<f64>| (p.x.to_bits(), p.y.to_bits(), p.z.to_bits());
    let Some(first) = make(start)? else {
        return Ok(None);
    };
    let mut seen = vec![first];
    for _ in 0..SETTLE {
        let Some(next) = make(seen[seen.len() - 1])? else {
            break;
        };
        if let Some(at) = seen.iter().position(|q| key(q) == key(&next)) {
            return Ok(seen[at..].iter().copied().min_by(|a, b| by_place(*a, *b)));
        }
        seen.push(next);
    }
    Ok(seen.last().copied())
}

/// The foot of `printed` on `c`, settled ([`settled`]).
fn settled_foot(
    c: &Curve3<f64>,
    printed: Point3<f64>,
    band: geom_core::Band,
) -> Option<Point3<f64>> {
    let foot = |p: Point3<f64>| {
        let at = param_at(c, p, band).ok().flatten();
        Ok(at.map(|t| c.eval(t)))
    };
    settled(printed, foot).ok().flatten()
}

/// A section the band does not certify straight, with the printed
/// carrier's distance from it, rebuilt between its built ends: the segment
/// between them, where the whole segment lies on the section at the run's
/// band ([`FileBand::of_the_build`]) and the printed carrier on the
/// segment's line at the file's, each certified ([`printed_on`]). Every
/// other carrier as built.
fn rebuilt_in_surface(
    section: (Curve3<f64>, Option<Stands>),
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    spec: &EdgeSpec,
    file: FileBand,
) -> (Curve3<f64>, Option<Stands>) {
    let Ok((dir, len)) = (p_end - p_start).checked_direction() else {
        return section;
    };
    let line = Curve3::line(p_start, geom_core::UnitVec3::along(dir));
    let segment = EdgeSpec {
        carrier: line.clone(),
        t0: 0.0,
        t1: len,
        ..*spec
    };
    // A segment not settled to lie there leaves the section, which claims
    // nothing.
    let mut held = Unread::of(0, file.of_the_build());
    match Unread::of(0, file).lies_on(spec, &line) {
        Some(off) if held.lies_on(&segment, &section.0).is_some() => {
            (line, Some(Stands { off, own: None }))
        }
        _ => section,
    }
}

/// **The knot of `curve` that a cut at `t` is made at**: the nearest, where it
/// is within a sixteenth of the run's ε. A cut beside a knot leaves a span
/// between the two, and on one a few 1e-12 m long the rounding of its poles is
/// all that its derivatives say.
///
/// `None` where no knot is that near, and where the run's band reads `t` at the
/// `vertex` that the edge ends at and the knot not: the edge's own end would
/// refuse there.
fn knot_beside(
    curve: &geom::NurbsCurve3<f64>,
    t: f64,
    vertex: Option<Point3<f64>>,
    file: FileBand,
) -> Option<f64> {
    let at = curve.eval(t);
    let knots = curve.knot_values().breakpoints();
    let knot = knots
        .min_by(|a, b| (a - t).abs().total_cmp(&(b - t).abs()))
        .filter(|&knot| curve.eval(knot).distance(at) <= file.run_eps() / 16.0)?;
    let run = file.of_the_build();
    let ends_there = |t: f64| {
        vertex
            .is_none_or(|v| run.read(Reading::EndAtVertex, curve.eval(t).distance(v)) == Read::Zero)
    };
    (ends_there(knot) || !ends_there(t)).then_some(knot)
}

/// **The built interval**: the built ends read on the built carrier by its
/// own inverse ([`crate::geometry::endpoint_params`] for an analytic
/// carrier, the projection for a spline). A spline carrier is cut, as the
/// kernel cuts a section's ([`geom::NurbsCurve3::cut_to`]), at the edge's own
/// built ends, or at a knot beside one ([`knot_beside`]), so it is the edge's
/// span of the section and nothing past it. A wall's own
/// iso (`whole`) is not cut: its image is on its own parameter, which the
/// interval is read on.
fn params(
    id: u64,
    carrier: Curve3<f64>,
    (p_start, p_end): (Point3<f64>, Point3<f64>),
    self_loop: bool,
    whole: bool,
    (tol, file): (Tol, FileBand),
) -> Result<(Curve3<f64>, f64, f64), StepImportError> {
    let Curve3::Nurbs(n) = &carrier else {
        let (t0, t1) = crate::geometry::endpoint_params(id, &carrier, p_start, p_end, self_loop)?;
        return Ok((carrier, t0, t1));
    };
    if self_loop {
        let (lo, hi) = n.domain();
        return Ok((carrier, lo, hi));
    }
    let band = geom_core::Band::linear(tol).map_err(|_| StepImportError::Topology {
        id,
        what: "the run's tolerance makes no band to build at",
    })?;
    let t0 = spline_end_param(id, n, (p_start, false), band)?;
    let t1 = spline_end_param(id, n, (p_end, true), band)?;
    if t1 <= t0 {
        // A wall's whole iso runs with the edge as its middle does.
        return Err(if whole {
            unbuilt(
                file,
                id,
                "an edge on a wall's own curve whose printed curve runs back along it at its \
                 middle, where its sense is read"
                    .to_owned(),
                "an edge's sense read from its ends",
            )
        } else {
            StepImportError::Topology {
                id,
                what: "an edge whose printed curve runs against its own ends: its end reads at \
                       or before its start on the curve the import builds, which runs with the \
                       printed one. Recourse: re-export the file",
            }
        });
    }
    if whole {
        return Ok((carrier, t0, t1));
    }
    // Each end at the knot beside it, unless the edge is no longer than that.
    let held = |t, p| knot_beside(n, t, Some(p), file).unwrap_or(t);
    let ends = (held(t0, p_start), held(t1, p_end));
    let ends = if ends.0 < ends.1 { ends } else { (t0, t1) };
    let (piece, (t0, t1)) = n.cut_to(ends).ok_or(StepImportError::Topology {
        id,
        what: "a built spline carrier that does not cut at its edge's end",
    })?;
    Ok((Curve3::Nurbs(std::sync::Arc::new(piece)), t0, t1))
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod unit_direction_rows {
    use super::{StepImportError, unit_direction};
    use geom_core::Vec3;

    /// **A built line direction is any vector with a length, and one with
    /// none is refused typed, naming the entity**: the file boundary never
    /// hands the kernel a direction to poison. A chord reads as the unit
    /// vector along it; a zero vector and a NaN refuse as
    /// `MalformedRecord` on the entity.
    #[test]
    fn a_built_direction_is_adopted_or_refused_typed() {
        let d = Vec3::new(0.6, 0.8, 0.0);
        let got = unit_direction(7, d * 5.0).unwrap().get();
        assert_eq!(
            [got.x.to_bits(), got.y.to_bits()],
            [d.x.to_bits(), d.y.to_bits()]
        );
        for v in [Vec3::new(0.0, 0.0, 0.0), Vec3::new(f64::NAN, 0.0, 1.0)] {
            assert!(
                matches!(
                    unit_direction(42, v),
                    Err(StepImportError::MalformedRecord { id: 42, .. })
                ),
                "{v:?} refuses typed on its entity"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::spline::KnotVector;

    /// A bend, and a ball that it crosses along the circle of radius 0.25
    /// about the origin in `z = 0`: as wide as the tube, but for `off`, where
    /// the spine leaves the origin along the ball's tangent.
    fn bend_and_ball(off: f64) -> (Surface<f64>, Surface<f64>) {
        let tol = geom_core::Tol::witness();
        let bend = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(1.0, 0.0, 0.0),
                Vec3::unit_y(),
                Vec3::unit_x() * -1.0,
            ),
            ring: geom::RingTorus::fixture(1.0, 0.25, tol),
        };
        let ball = Surface::Sphere {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -0.1), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.25_f64.hypot(0.1) + off, tol),
        };
        (bend, ball)
    }

    /// An edge over a radian of the circle of `radius` about the `z` axis at
    /// height `z`.
    fn arc_edge(z: f64, radius: f64) -> EdgeSpec {
        EdgeSpec {
            start: 1,
            end: 2,
            carrier: Curve3::circle(
                Point3::new(0.0, 0.0, z),
                Vec3::unit_z(),
                geom_core::Size::fixture(radius),
                Vec3::unit_x(),
            ),
            t0: 0.0,
            t1: 1.0,
            reversed: false,
            curve: None,
        }
    }

    /// **A printed curve is the piece it runs beside, and not the one that
    /// passes near it**: two crossing cylinders of nearly one radius meet in
    /// two loops, a fifth of a metre apart at their nearest. Red if a printed
    /// curve near both walls and alone in its tube is taken for whichever
    /// piece was built.
    #[test]
    fn a_printed_curve_names_the_piece_it_runs_beside() {
        const NARROW: f64 = 0.49;
        let tol = geom_core::Tol::witness();
        let about = |axis, radius| Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_z()),
            radius: geom::Radius::fixture(radius, tol),
        };
        let walls = (about(Vec3::unit_y(), 0.5), about(Vec3::unit_x(), NARROW));
        let piece = |side: f64| {
            let at = |k: u32| {
                let (z, y) = (core::f64::consts::TAU * f64::from(k) / 512.0).sin_cos();
                let (z, y) = (NARROW * z, NARROW * y);
                Point3::new(side * (0.25 - z * z).sqrt(), y, z)
            };
            let points: Vec<_> = (0..512).map(at).collect();
            geom::PeriodicNurbs3::interpolate(&points).unwrap()
        };
        let mut spec = arc_edge(0.0, 1.0);
        let printed = piece(1.0).base_opening();
        // Half the loop, past the other's nearest point.
        (spec.t0, spec.t1) = (
            printed.domain().0,
            geom::mid_param(printed.domain().0, printed.domain().1),
        );
        spec.carrier = Curve3::Nurbs(std::sync::Arc::new(printed));
        let file = FileBand::test(1e-6);
        let own = |side| {
            let built = Curve3::Periodic(std::sync::Arc::new(piece(side)));
            own_piece((7, &spec), (&walls.0, &walls.1), (&built, Some(1e-2)), file).unwrap()
        };
        let (off, band) = own(1.0).expect("its own piece");
        assert!(off < 1e-9 && band.zero() >= off);
        assert!(own(-1.0).is_none(), "the other piece");
    }

    /// The edge that the spline through `points` is printed as.
    fn printed_through(points: &[Point3<f64>], ends: (u64, u64)) -> EdgeSpec {
        let printed = geom::NurbsCurve3::interpolate(points, 3).unwrap();
        let (t0, t1) = printed.domain();
        EdgeSpec {
            start: ends.0,
            end: ends.1,
            t0,
            t1,
            carrier: Curve3::Nurbs(std::sync::Arc::new(printed)),
            reversed: false,
            curve: None,
        }
    }

    /// **A curve printed within the file's ε of a plane and a cylinder is
    /// their edge, though it stands past ε from the ellipse that they cross
    /// in**, and what is reported is how far off it stands. The two cross at a
    /// sine of 0.3 at the ellipse's far end, where a step between their
    /// normals leaves each by 0.15 of itself. One past ε of the two refuses, and
    /// so does one within it at a tenth of a radian, where it stands past the
    /// band's escalation; and so does one that runs back at its middle, where
    /// its sense is read, or runs its arc three times or on
    /// round the ellipse again.
    ///
    /// Mutants: the ellipse asked alone; the tube's refusal for a curve past
    /// the band let through; the escalation not asked; the stretch not read
    /// (`cover_each_other`).
    #[test]
    fn a_curve_near_a_plane_and_a_cylinder_is_their_ellipse_within_the_escalation() {
        const R: f64 = 0.4;
        let tol = Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let near = eps_band.zero().max(1e-6);
        let file = FileBand::test(near);
        let rod = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(R, tol),
        };
        // How far the edge printed through the ellipse at the angles `at`, off
        // the plane and the rod by `by` of the file's ε, is said to stand off.
        let read = |lean: f64, at: &[f64], by: f64| {
            let (sine, cosine) = lean.sin_cos();
            let plane = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(cosine, 0.0, sine),
                    Vec3::unit_y(),
                ),
            };
            let on = |t: f64| {
                let (y, x) = t.sin_cos();
                Point3::new(R * x, R * y, -R * x * cosine / sine)
            };
            let between = Vec3::new((0.5 * lean).sin(), 0.0, -(0.5 * lean).cos());
            let step = between * (by * near / (0.5 * lean).sin());
            let points: Vec<_> = at.iter().map(|&t| on(t) + step).collect();
            let (first, last) = (at[0], at[at.len() - 1]);
            let turns = (last - first) / core::f64::consts::TAU;
            let one = (turns - turns.round()).abs() < 1e-9;
            let spec = printed_through(&points, (1, if one { 1 } else { 2 }));
            let walls = (&plane, &rod);
            let region = geom_brep::Reach::of_span(&spec.carrier, (spec.t0, spec.t1)).unwrap();
            let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
            let mut unread = Unread::of(7, file);
            let chosen =
                analytic_pair(&spec, walls, false, &region, extent, eps_band, &mut unread)?;
            let stands = chosen.stands.unwrap();
            let ends = (on(first), on(last));
            let carrier = chosen.carrier.unwrap();
            assert!(matches!(carrier, Curve3::Ellipse(_)), "{carrier:?}");
            let (built, t0, t1) = params(7, carrier, ends, one, false, (tol, file))?;
            cover_each_other(7, &spec, (&built, (t0, t1)), stands.own, file)?;
            Ok::<_, StepImportError>((stands.off / near, stands.own.is_some()))
        };
        let run = |from: f64, to: f64| -> Vec<f64> {
            (0..=400)
                .map(|k| from + (to - from) * f64::from(k) / 400.0)
                .collect()
        };
        let turn = core::f64::consts::TAU;
        let (short, long) = (run(-0.3, 0.3), run(0.3, turn - 0.3));
        let turned = |at: &[f64]| at.iter().rev().copied().collect::<Vec<_>>();
        for at in [
            &short,
            &long,
            &turned(&short),
            &turned(&long),
            &run(1.0, 1.0 + turn),
        ] {
            let (off, own) = read(0.3, at, 0.0).unwrap_or_else(|e| panic!("{}", e.render()));
            assert!(off < 0.5 && !own, "{off}");
            let (off, own) = read(0.3, at, 0.9).unwrap_or_else(|e| panic!("{}", e.render()));
            // 0.9 over the sine of half the angle.
            assert!((5.8..6.5).contains(&off) && own, "{off}");
        }
        let folded = |at: &[f64], by: f64| {
            let mut at = at.to_vec();
            let mid = at[200];
            let on = (at[399] - at[1]).signum() * by;
            at.splice(200..=200, [mid + on, mid - on]);
            at
        };
        let mut thrice = short.clone();
        thrice.extend(turned(&short).into_iter().skip(1));
        thrice.extend(short.iter().skip(1));
        let false_prints = [
            ("past the band", 0.3, short.clone(), 1.3),
            ("past the escalation", 0.1, run(-0.1, 0.1), 0.9),
            ("a short arc run back", 0.3, folded(&short, 0.01), 0.9),
            ("a long arc run back", 0.3, folded(&long, 0.05), 0.9),
            ("run three times", 0.3, thrice, 0.9),
            ("round again", 0.3, run(0.3, 0.9 + turn), 0.9),
        ];
        for (what, lean, at, by) in false_prints {
            let refused = read(lean, &at, by).map_err(|e| e.render());
            assert!(refused.is_err(), "{what}: {refused:?}");
        }
    }

    /// **A curve on one branch of a conic is not the other, however near**: a
    /// rod cut beside its side, in two lines, and a cone cut beside its apex, in
    /// the two branches of a hyperbola. Where the two are 8 ε apart, inside the
    /// band's escalation, the curve is taken for neither, and beside the lines
    /// it says that no tube holds one of them alone; where they are 200 ε apart
    /// it is its own.
    ///
    /// The lines are the section itself, and a hyperbola is built as a fit.
    ///
    /// Mutants: a curve near both walls taken for the one built with its tube not
    /// asked; the band answered let past the tube.
    #[test]
    fn a_curve_on_one_branch_of_a_conic_is_not_the_other() {
        let tol = Tol::witness();
        let eps = 1e-4;
        let file = FileBand::test(eps);
        let read = |half: f64, cone: bool, side: f64| {
            let (cut, wall) = if cone {
                let slope = geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4);
                let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
                (half, Surface::Cone(geom::Cone::at_apex(frame, slope)))
            } else {
                let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
                let radius = geom::Radius::fixture(1.25 * half, tol);
                (0.75 * half, Surface::Cylinder { frame, radius })
            };
            let plane = Surface::Plane {
                frame: geom::Frame::new(Point3::new(cut, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            };
            // Through the branch's points over eight times `half` each way, moved
            // by `by` in the plane, across the branch.
            let print = |side: f64, by: f64| {
                let at = |k: i32| {
                    let s = 8.0 * f64::from(k - 100) / 100.0;
                    let up = side * half * (1.0 + s * s).sqrt();
                    match cone {
                        true => Point3::new(cut, half * s, up + by),
                        false => Point3::new(cut, side * half + by, half * s),
                    }
                };
                printed_through(&(0..=200).map(at).collect::<Vec<_>>(), (1, 2))
            };
            let (spec, walls) = (print(1.0, 0.9 * eps), (&plane, &wall));
            let other = print(side, 0.0);
            if cone {
                return own_piece((7, &spec), walls, (&other.carrier, Some(0.1 * half)), file);
            }
            let region = geom_brep::Reach::of_span(&spec.carrier, (spec.t0, spec.t1)).unwrap();
            let lever = geom_core::Lever::curvature_radius(1.0);
            let run = geom_core::Band::linear(tol).unwrap();
            let line = read_section(&other, walls, &region, lever, run);
            let line = line.unwrap().unwrap();
            own_piece((7, &spec), walls, (&line, None), file)
        };
        for cone in [false, true] {
            for side in [1.0, -1.0] {
                let read = read(4.0 * eps, cone, side).map_err(|e| e.render());
                assert!(!matches!(read, Ok(Some(_))), "{cone}, {side}: {read:?}");
                let said = |e: &String| e.contains("uniqueness tube");
                assert!(cone || read.as_ref().is_err_and(said), "{read:?}");
            }
            let far = 100.0 * eps;
            let (off, _) = read(far, cone, 1.0).unwrap().expect("its own branch");
            assert!((0.89 * eps..1.1 * eps).contains(&off), "{off:e}");
            assert!(read(far, cone, -1.0).unwrap().is_none(), "the other branch");
        }
        // The lines 18 ε apart leave a tube of 9 ε, short of the escalation at
        // 10, and the band answered ends with the tube.
        for (half, ends) in [(9.0, 9.0), (12.0, 10.0)] {
            let (_, band) = read(half * eps, false, 1.0).unwrap().expect("its own line");
            let reached = band.escalate() / eps;
            assert!((reached - ends).abs() < 0.1, "{half}: {reached}");
        }
    }

    /// **Two tubes name one piece by a point of the section in both, and not
    /// by one reaching past the other's curve.** Red if the first tube
    /// holding the second curve is taken for it.
    #[test]
    fn two_tubes_are_of_one_piece_where_a_point_of_it_is_in_both() {
        let tol = geom_core::Tol::witness();
        let about = |axis, radius| Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_z()),
            radius: geom::Radius::fixture(radius, tol),
        };
        let (a, b) = (about(Vec3::unit_y(), 0.5), about(Vec3::unit_x(), 0.4));
        let one = |at, tubes, off| one_piece(at, tubes, off, (&a, &b));
        let on = Point3::new(0.3, 0.0, 0.4);
        assert!(one(on, (1e-2, 1e-2), 1e-3));
        assert!(!one(on, (1e-2, 1e-3), 5e-3), "off the second's tube");
        let clear = Point3::new(0.32, 0.0, 0.4);
        assert!(!one(clear, (1e-2, 1e-2), 1e-3), "no section by it");
    }

    /// **A printed trim and the built one cover each other, or refuse**: on a
    /// round loop, printed on the built spline itself and on another through
    /// it. Red if either is asked only to lie near the other: the short arc
    /// between two near ends is not the long one, whichever was built.
    /// Red too if a curve printed on past its vertices is read past them.
    #[test]
    fn a_built_edge_is_the_stretch_the_printed_one_runs() {
        let ring = |n: u32| {
            let at = |k: u32| {
                let (y, x) = (core::f64::consts::TAU * f64::from(k) / f64::from(n)).sin_cos();
                Point3::new(x, y, 0.0)
            };
            let points: Vec<_> = (0..n).map(at).collect();
            let turn = geom::PeriodicNurbs3::interpolate(&points).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(turn.base_opening()))
        };
        let forward = ring(256);
        let back = forward.reversed();
        let file = FileBand::test(1e-6);
        let own = Some(geom_core::Band::new(1e-4, 1e-3).unwrap());
        let (whole, long, short) = ((0.0, 1.0), (0.01, 1.0), (0.0, 0.01));
        let over = |c: &Curve3<f64>, (a, b): (f64, f64)| {
            let Curve3::Nurbs(n) = c else { unreachable!() };
            let (lo, hi) = n.domain();
            (lo + a * (hi - lo), lo + b * (hi - lo))
        };
        for printed in [forward.clone(), ring(300)] {
            for band in [None, own] {
                let read = |on: (f64, f64), built: &Curve3<f64>, trim: (f64, f64)| {
                    let mut spec = arc_edge(0.0, 1.0);
                    (spec.t0, spec.t1) = over(&printed, on);
                    spec.carrier = printed.clone();
                    let cut = (built, over(built, trim));
                    cover_each_other(7, &spec, cut, band, file).map_err(|e| e.render())
                };
                let kept = [(whole, whole), (long, long), (short, short)];
                for (on, trim) in kept
                    .into_iter()
                    .chain([(whole, short), (whole, (0.2, 0.7))])
                {
                    let apart = read(on, &forward, trim).unwrap();
                    assert!(apart < 1e-5, "{on:?}, {trim:?}: {apart:e}");
                }
                // The other way round between the same two ends.
                let refused = read(long, &back, (0.99, 1.0)).unwrap_err();
                assert!(refused.contains("runs past one of the edge's"), "{refused}");
                let refused = read(short, &back, (0.0, 0.99)).unwrap_err();
                assert!(refused.contains("EdgeOnDescription"), "{refused}");
            }
        }
    }

    /// **Two arcs of one kind are read in one evaluation, and the other way
    /// round is not taken for this one.** Red if the bound reads the circles
    /// and not their arcs.
    #[test]
    fn two_arcs_or_two_segments_stand_apart_by_a_closed_bound() {
        let circle = |radius: f64, normal: f64, z: f64| {
            Curve3::circle(
                Point3::new(0.0, 0.0, z),
                Vec3::unit_z() * normal,
                geom_core::Size::fixture(radius),
                Vec3::unit_x(),
            )
        };
        let read = |p: (&Curve3<f64>, (f64, f64)), q: (&Curve3<f64>, (f64, f64))| {
            crate::on_built::one_kind_apart(p, q)
        };
        let turn = core::f64::consts::TAU;
        let (on, back) = (circle(2.0, 1.0, 0.0), circle(2.0, -1.0, 0.0));
        let arc = (&on, (0.0, 5.0));
        assert!(read(arc, (&on, (0.0, 5.0))).unwrap() < 1e-14);
        assert!(read(arc, (&back, (0.0, turn - 5.0))).unwrap() > 3.9);
        let raised = circle(2.0 + 1e-3, 1.0, 1e-3);
        let off = read(arc, (&raised, (0.0, 5.0 + 1e-3))).unwrap();
        assert!((1e-3..1e-2).contains(&off), "{off:e}");
        let line = |z: f64| {
            Curve3::line(
                Point3::new(0.0, 0.0, z),
                geom_core::UnitVec3::stated(Vec3::unit_x()).unwrap(),
            )
        };
        let off = read((&line(0.0), (0.0, 1.0)), (&line(1e-3), (0.0, 1.5))).unwrap();
        assert!((0.5..0.51).contains(&off), "{off}");
        assert!(read((&line(0.0), (0.0, 1.0)), arc).is_none());
    }

    /// **An edge's sense is read from its run and not from its middle's
    /// tangent**: nearly all of a round loop, printed to step back at its
    /// middle. Red if the tangent there is what says it.
    #[test]
    fn an_edge_that_steps_back_at_its_middle_runs_as_its_ends_do() {
        let at = |angle: f64| {
            let (y, x) = angle.sin_cos();
            Point3::new(x, y, 0.0)
        };
        let half = core::f64::consts::PI;
        let loop_: Vec<_> = (0..256).map(|k| at(half * f64::from(k) / 128.0)).collect();
        let ring = geom::PeriodicNurbs3::interpolate(&loop_).unwrap();
        let ring = Curve3::Periodic(std::sync::Arc::new(ring));
        let mut angles: Vec<f64> = (1..=100).map(|k| half * f64::from(k) / 101.0).collect();
        angles.extend([half + 1e-3, half - 1e-3]);
        angles.extend((1..=100).map(|k| half + half * f64::from(k) / 101.0));
        let printed: Vec<_> = angles.into_iter().map(at).collect();
        let printed = geom::NurbsCurve3::interpolate(&printed, 3).unwrap();
        let mut spec = arc_edge(0.0, 1.0);
        (spec.t0, spec.t1) = printed.domain();
        spec.carrier = Curve3::Nurbs(std::sync::Arc::new(printed));
        let along = spec.carrier.deriv(geom::mid_param(spec.t0, spec.t1));
        assert!(along.y > 0.0, "the middle runs back: {along:?}");
        let band = geom_core::Band::new(1e-3, 1e-2).unwrap();
        for built in [ring.clone(), ring.reversed()] {
            let turned = running_beside(&built, &spec, band).expect("three feet");
            let along = turned.deriv(param_at(&turned, at(1.0), band).unwrap().unwrap());
            assert!(along.x < 0.0, "{along:?}");
        }
    }

    /// **A marched loop is cut clear of its edge, and not at all where the
    /// search for the edge's ends ran out**: the turn that holds an arc
    /// across the loop's start starts half round from it. Red if a search
    /// that ran out leaves the loop its own start, which such an edge
    /// crosses.
    #[test]
    fn a_loop_is_opened_off_its_edge_or_refused_unread() {
        fn few() -> geom_core::work::Counter {
            use geom_core::work::{Allowed, Cap, Counted, Counter};
            const FEW: Counted = Counted {
                name: "few",
                unit: "tubes",
            };
            Counter::new(Allowed::fixed(Cap::new(&FEW, 1)))
        }
        let round = |k: u32| {
            let (y, x) = (core::f64::consts::TAU * f64::from(k) / 64.0).sin_cos();
            Point3::new(x, y, 0.0)
        };
        let points: Vec<_> = (0..64).map(round).collect();
        let ring = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        // From one fitted point before the loop's start to one after it.
        let mut spec = arc_edge(0.0, 1.0);
        let step = core::f64::consts::TAU / 64.0;
        (spec.t0, spec.t1) = (-step, step);
        let file = FileBand::test(1e-9);
        let turn = opened(
            7,
            &ring,
            (&spec, None),
            (file, file.band(), crate::stand_off::tubes),
        )
        .unwrap();
        let (lo, hi) = turn.domain();
        let foot = |t: f64| {
            spline_param(&turn, spec.carrier.eval(t), file.band())
                .unwrap()
                .unwrap()
        };
        let (from, to) = (foot(spec.t0), foot(spec.t1));
        let clear = 0.4 * (hi - lo);
        assert!(
            lo + clear < from && from < to && to < hi - clear,
            "{lo} {from} {to} {hi}"
        );
        let refused = opened(7, &ring, (&spec, None), (file, file.band(), few))
            .map(|_| ())
            .unwrap_err();
        assert!(
            matches!(&refused, StepImportError::BuildSpent { .. }),
            "{refused}"
        );
    }

    /// **A whole loop opened at a vertex beside one of its knots is cut at the
    /// knot**, and has no span shorter than the loop's own; at a vertex past the
    /// share of ε it is cut at the vertex. A knot past ε from the printed vertex
    /// is left for the foot where the foot is within ε of it, and not where the
    /// two are both past it.
    #[test]
    fn a_whole_loop_is_cut_at_the_knot_its_vertex_is_beside() {
        let round = |k: u32| {
            let (y, x) = (core::f64::consts::TAU * f64::from(k) / 64.0).sin_cos();
            Point3::new(x, y, 0.0)
        };
        let points: Vec<_> = (0..64).map(round).collect();
        let ring = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        let file = FileBand::with_run(1e-9, 1e-9, Tol::witness().k()).unwrap();
        let shortest = |n: &geom::NurbsCurve3<f64>| {
            let at: Vec<_> = n.knot_values().breakpoints().collect();
            at.windows(2).map(|w| w[1] - w[0]).fold(1.0, f64::min)
        };
        let own = shortest(&ring.base_opening());
        let eps = file.run_eps();
        // The curve's start past the knot, the vertex past that start, and
        // whether the cut is at the knot.
        for (beside, past, whole) in [
            (0.0, 0.0, true),
            (eps / 50.0, 0.0, true),
            (eps / 4.0, 0.0, false),
            (eps / 20.0, 0.9 * eps, true),
            (eps / 20.0, 0.99 * eps, false),
            (eps / 20.0, 1.2 * eps, true),
        ] {
            // The unit circle's own parameter is its length.
            let mut spec = arc_edge(0.0, 1.0);
            let from = core::f64::consts::TAU * 5.0 / 64.0 + beside;
            (spec.t0, spec.t1) = (from, from + core::f64::consts::TAU);
            spec.end = spec.start;
            let tubes = crate::stand_off::tubes;
            let vertex = Some(spec.carrier.eval(from + past));
            let turn = opened(7, &ring, (&spec, vertex), (file, file.band(), tubes)).unwrap();
            assert_eq!(shortest(&turn) > 0.9 * own, whole, "{beside:e} {past:e}");
            let (lo, _) = turn.domain();
            let off = turn.eval(lo).distance(spec.carrier.eval(from));
            assert!(off <= eps / 16.0 + 1e-14, "{beside:e}: {off:e}");
        }
    }

    /// **An arc is cut at the knot beside either of its ends**, past the knot or
    /// short of it, and keeps no span shorter than the curve's own; an end past
    /// the share of ε is cut at its vertex. So is one whose knot is past ε from a
    /// vertex that the end is within ε of.
    ///
    /// Mutants: either end cut where it is; the vertex not asked.
    #[test]
    fn an_arc_is_cut_at_the_knot_beside_either_end() {
        let tol = Tol::witness();
        // The unit circle's own parameter is its length.
        let on = |t: f64| {
            let (y, x) = t.sin_cos();
            Point3::new(x, y, 0.0)
        };
        let step = core::f64::consts::TAU / 64.0;
        let points: Vec<_> = (0..64).map(|k| on(step * f64::from(k))).collect();
        let round = geom::PeriodicNurbs3::interpolate(&points).unwrap();
        let round = round.base_opening();
        let file = FileBand::with_run(1e-9, 1e-9, tol.k()).unwrap();
        let eps = file.run_eps();
        let shortest = |n: &geom::NurbsCurve3<f64>| {
            let at: Vec<_> = n.knot_values().breakpoints().collect();
            at.windows(2).map(|w| w[1] - w[0]).fold(1.0, f64::min)
        };
        let own = shortest(&round);
        // How far past its knot each end is, how far the vertices stand off the
        // curve, and whether the cut is at the knots.
        for (from, to, off, at_knots) in [
            (0.0, 0.0, 0.0, true),
            (-eps / 50.0, 0.0, 0.0, true),
            (0.0, eps / 50.0, 0.0, true),
            (-eps / 50.0, eps / 50.0, 0.9 * eps, true),
            (-eps / 4.0, 0.0, 0.0, false),
            (0.0, eps / 4.0, 0.0, false),
        ] {
            let ends = (on(5.0 * step + from), on(20.0 * step + to));
            let up = Vec3::new(0.0, 0.0, off);
            let ends = (ends.0 + up, ends.1 + up);
            let carrier = Curve3::Nurbs(std::sync::Arc::new(round.clone()));
            let (built, t0, t1) = params(7, carrier, ends, false, false, (tol, file))
                .unwrap_or_else(|e| panic!("{from:e} {to:e}: {}", e.render()));
            let Curve3::Nurbs(piece) = &built else {
                panic!("a spline stays one: {built:?}")
            };
            assert_eq!(shortest(piece) > 0.9 * own, at_knots, "{from:e} {to:e}");
            for (t, end) in [(t0, ends.0), (t1, ends.1)] {
                assert!(built.eval(t).distance(end) <= eps, "{from:e} {to:e}");
            }
        }
        // An end a twentieth of ε past a knot, and a vertex further along the curve.
        let knot = round
            .knot_values()
            .breakpoints()
            .nth(5)
            .expect("a knot inside");
        let beside = knot + (eps / 20.0) / round.deriv(knot).norm();
        let along = round.deriv(knot) / round.deriv(knot).norm();
        for (past, cut) in [(0.9, Some(knot)), (0.99, None), (1.2, Some(knot))] {
            let vertex = round.eval(beside) + along * (past * eps);
            assert_eq!(
                knot_beside(&round, beside, Some(vertex), file),
                cut,
                "{past}"
            );
        }
    }

    /// **A reading that its cap stopped is told as that, and as no lane not
    /// written**: a distance that neither bound settles, and a vertex whose
    /// foot was not found. With work to spare each is a limit of what the
    /// kernel constructs.
    #[test]
    fn a_spent_reading_is_told_as_spent() {
        let file = FileBand::test(1e-9);
        let zero = file.band().zero();
        let out = crate::stand_off::tubes().ran_out();
        let stands = |sup: f64, proved: f64, ran_out| StandOff {
            sup,
            proved,
            ran_out,
        };
        let on = |off| standing_on(7, off, file);
        let cut_short = on(stands(3.0 * zero, 0.0, Some(out)));
        let unresolved = on(stands(3.0 * zero, 0.0, None));
        assert!(
            matches!(cut_short, Err(StepImportError::BuildSpent { id: 7, .. })),
            "{cut_short:?}"
        );
        assert!(
            matches!(
                unresolved,
                Err(StepImportError::NotYetSupported { id: 7, .. })
            ),
            "{unresolved:?}"
        );
        let vertex = |answer| match root_read(Ok(Err(answer)), || "here".to_owned()) {
            RootRead::Unsupported(what, out) => unrooted(file, 9, &what, out),
            other => panic!("no construction read it: {other:?}"),
        };
        let spent = vertex(Unrooted::Spent(out));
        assert!(
            matches!(
                spent,
                StepImportError::BuildSpent {
                    entity: BuiltEntity::Vertex,
                    id: 9,
                    ..
                }
            ),
            "{spent}"
        );
        let unsolved = vertex(Unrooted::Verdict(topo::CornerVerdict::Unsupported {
            what: "no solver",
        }));
        assert!(
            matches!(unsolved, StepImportError::NotYetSupported { id: 9, .. }),
            "{unsolved}"
        );
    }

    /// **The ε_in offered is past the bound, at two figures**, across a
    /// decade too; a bound that is no length is offered as it is.
    #[test]
    fn an_offered_uncertainty_is_two_figures_past_the_bound() {
        for (sup, want) in [
            (1.76e-7, 1.9e-7),
            (1.0, 1.1),
            (9.8e-3, 1.1e-2),
            (9.65e-3, 1.0e-2),
            (160.0, 170.0),
        ] {
            let got = offered(sup);
            assert!(got == want && got > sup * 1.02, "{sup:e}: {got:e}");
        }
        assert!(offered(0.0) == 0.0 && offered(f64::INFINITY).is_infinite());
    }

    /// **A printed middle off the curve built for it is the file's miss, by
    /// what is proved of it**: a spline that runs back beside itself, and a
    /// printed arc whose middle stands a tenth off its nearer run. Red if a
    /// distance that a search found is said, or none.
    #[test]
    fn a_middle_off_its_built_spline_is_refused_by_the_proved_distance() {
        let built = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 2.0, 3.0, 3.0], 1).unwrap(),
            [(0.0, 0.0), (1.0, 0.0), (1.0, 0.3), (0.0, 0.3)]
                .map(|(x, y)| Point3::new(x, y, 0.0))
                .to_vec(),
            vec![1.0; 4],
        )
        .unwrap();
        let mut spec = arc_edge(0.0, 0.2);
        let mid = spec.carrier.mid_point(spec.t0, spec.t1);
        let to = Vec3::new(0.5, 0.2, 0.0) - (mid - Point3::origin());
        spec.carrier = spec.carrier.translated(to).unwrap();
        let built = Curve3::Nurbs(std::sync::Arc::new(built));
        let refused = running_with(7, built, &spec, FileBand::test(1e-9)).unwrap_err();
        let StepImportError::Interpretation {
            refusal: crate::interpret::Refusal::EvidenceMiss { miss, .. },
            ..
        } = &refused
        else {
            panic!("the file's miss: {refused}");
        };
        assert!(*miss <= 0.1 && *miss > 0.099, "{refused}");
        assert!(refused.to_string().contains("by at least"), "{refused}");
    }

    /// The edge on a closed-form curve that `walls` share, as the build asks
    /// for it.
    fn on_a_shared_curve(
        spec: &EdgeSpec,
        walls: (&Surface<f64>, &Surface<f64>),
        eps_band: geom_core::Band,
        unread: &mut Unread,
    ) -> Result<Option<(Description, Curve3<f64>)>, StepImportError> {
        let region = geom_brep::Reach::of_span(&arc_edge(0.0, 0.25).carrier, (0.0, 1.0)).unwrap();
        let extent = geom_core::test_support::fixture_lever(0.25);
        SharedBeside::of(spec, walls, false, &region, extent, unread)
            .holding_the_edge(eps_band)
            .map(|chosen| chosen.map(|c| (c.description, c.carrier.unwrap())))
    }

    /// **An edge is left to the section's other readings by a proof that it
    /// is clear of the circle**: a hair past the band's escalation, where a
    /// hair short of it refuses undecided. Red if a bound from above, or a
    /// reading in the band, leaves it.
    #[test]
    fn an_edge_proved_clear_of_a_section_circle_is_left_to_the_other_readings() {
        let eps_band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let file = FileBand::test(1e-9);
        let past = file.band().escalate();
        let (bend, ball) = bend_and_ball(0.0);
        let read = |off: f64| {
            let spec = arc_edge(0.0, 0.25 + off);
            let stands = printed_on(&spec, &arc_edge(0.0, 0.25).carrier, file);
            let mut unread = Unread::of(7, file);
            let circle = on_a_shared_curve(&spec, (&bend, &ball), eps_band, &mut unread);
            (stands, circle)
        };
        let (stands, circle) = read(1.1 * past);
        assert!(stands.proved > past, "{stands:?}");
        assert!(matches!(circle, Ok(None)), "{circle:?}");
        let (stands, circle) = read(0.9 * past);
        assert!(
            stands.proved > file.band().zero() && stands.proved < past,
            "{stands:?}"
        );
        assert!(
            matches!(circle, Err(StepImportError::Interpretation { .. })),
            "{circle:?}"
        );
    }

    /// **An edge neither bound settles is left to them too**: a hair past
    /// the band's zero, nearer than a proof resolves, it is certified past
    /// the zero and proved no farther. Red if the bound from above alone
    /// refuses it.
    #[test]
    fn an_edge_unsettled_on_a_section_circle_is_left_to_the_other_readings() {
        let eps_band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let file = FileBand::test(1e-9);
        let zero = file.band().zero();
        let (bend, ball) = bend_and_ball(0.0);
        let spec = arc_edge(0.0, 0.25 + zero * (1.0 + 2e-7));
        let stands = printed_on(&spec, &arc_edge(0.0, 0.25).carrier, file);
        assert!(stands.sup > zero && stands.proved <= zero, "{stands:?}");
        let mut unread = Unread::of(7, file);
        let circle = on_a_shared_curve(&spec, (&bend, &ball), eps_band, &mut unread);
        assert!(matches!(circle, Ok(None)), "{circle:?}");
        let why = unread.or(StepImportError::Topology { id: 7, what: "" });
        assert!(why.to_string().contains("certified within"), "{why}");
    }

    /// **An edge shorter than the file's band is the iso it runs along**, of
    /// the two that it lies on, and one that runs along neither is the
    /// file's ambiguity. A cylinder's seam is its ruling alone, since its
    /// chart closes round its axis and not along it.
    #[test]
    fn an_edge_shorter_than_the_band_is_the_iso_it_runs_along() {
        let file = FileBand::test(1e-6);
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
        };
        let start = Point3::new(0.5, 0.0, 0.2);
        let built = |dir: Vec3<f64>, deferred: Deferred| {
            let printed = EdgeSpec {
                start: 1,
                end: 2,
                carrier: Curve3::line(start, geom_core::UnitVec3::along(dir)),
                t0: 0.0,
                t1: 4e-7,
                reversed: false,
                curve: None,
            };
            deferred_carrier(7, &printed, &cylinder, deferred, (start, start), file).map(|made| {
                match made {
                    Deferral::Built(carrier) => carrier,
                    Deferral::Waits(on) => panic!("no generator holds the edge: {on:?}"),
                }
            })
        };
        let up = Vec3::unit_z();
        let round = Vec3::new(0.0, 1.0, 0.0);
        for sense in [1.0, -1.0] {
            let ruling = built(up * sense, Deferred::Generator).unwrap();
            assert!(matches!(ruling, Curve3::Line(_)), "{ruling:?}");
            let parallel = built(round * sense, Deferred::Generator).unwrap();
            assert!(matches!(parallel, Curve3::Circle(_)), "{parallel:?}");
        }
        assert!(matches!(
            built(up + round, Deferred::Generator),
            Err(StepImportError::Interpretation { .. })
        ));
        assert!(built(up, Deferred::Seam).is_ok());
        assert!(built(round, Deferred::Seam).is_err());
    }

    /// **What the kernel could not settle is not said of the file**: a
    /// printed bow whose crown stands a hair past the band's zero off the
    /// segment between its built ends, nearer it than the certificate
    /// resolves, is told as a distance left open. One proved off it is told
    /// as not that segment.
    #[test]
    fn a_segment_not_settled_is_not_told_as_another_curve() {
        let file = FileBand::test(1e-9);
        let zero = file.band().zero();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let ends = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        let refused = |off: f64| {
            let printed = EdgeSpec {
                start: 1,
                end: 2,
                carrier: Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                        vec![ends.0, Point3::new(0.5, 2.0 * off, 0.0), ends.1],
                        vec![1.0; 3],
                    )
                    .unwrap(),
                )),
                t0: 0.0,
                // So that no halving of the trim lands on the crown.
                t1: 0.9,
                reversed: false,
                curve: None,
            };
            deferred_carrier(7, &printed, &plane, Deferred::Segment, ends, file)
                .map(|_| ())
                .unwrap_err()
                .to_string()
        };
        let open = refused(zero * (1.0 + 1e-7));
        assert!(
            open.contains("certified within") && !open.contains("is not the segment"),
            "{open}"
        );
        let off = refused(3.0 * zero);
        assert!(off.contains("is not the segment"), "{off}");
    }

    /// **A proved miss is said before what a rung left unsettled**, with
    /// the ε_in that it offers; any other refusal gives way to it.
    #[test]
    fn a_proved_miss_is_told_before_an_unsettled_rung() {
        let file = FileBand::test(1e-9);
        let zero = file.band().zero();
        let unread = || Unread {
            why: Some(unbuilt(file, 7, "left open".to_owned(), STAND_OFF_LANE)),
            ..Unread::of(7, file)
        };
        let found = || AgreesAt::Found {
            eps_in: 3.0 * zero,
            rest: Rest::Nothing,
        };
        let miss = proved_off(7, 2.0 * zero, file, found).unwrap_err();
        let mut told = unread().or(miss);
        assert_eq!(
            found_miss(&mut told).map(|(eps_in, _)| *eps_in),
            Some(3.0 * zero),
            "{told}"
        );
        let other = unbuilt(file, 7, "no section".to_owned(), SECTION_LANE);
        let told = unread().or(other);
        assert!(told.to_string().contains("left open"), "{told}");
    }

    /// **A root read on the printed edge, where the search for the edge's
    /// span on its carrier ran out, is believed only where it is one**: a
    /// graze or a band reading levered there decides nothing.
    #[test]
    fn a_root_levered_on_a_stand_in_decides_only_where_it_is_found() {
        let out = crate::stand_off::tubes().ran_out();
        let read = |read, out| levered(read, out, || "here".to_owned());
        assert!(matches!(
            read(RootRead::Decided, Some(out)),
            RootRead::Unsupported(_, Some(_))
        ));
        assert!(matches!(read(RootRead::Decided, None), RootRead::Decided));
        assert!(matches!(
            read(RootRead::At(Point3::origin()), Some(out)),
            RootRead::At(_)
        ));
    }

    /// **A spent sweep is no construction the kernel lacks.** Two walls of
    /// radii near 2.7 and 2.6, inscribed within 5e-6 and tilted 3e-9: their
    /// section is built, and here its ruling sweep runs out of its cells
    /// ([`geom_brep::SectionError::Spent`]). A cap reached is not "not
    /// yet", so the import door may not name the lane that would write the
    /// construction. Red where the pair's catch-all takes it.
    #[test]
    fn a_spent_sweep_is_not_told_as_a_construction_not_written() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let file = FileBand::test(1e-9);
        let wall = |x: f64, axis: Vec3<f64>, u: Vec3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(x, 0.0, 0.0), axis, u),
            radius: geom::Radius::fixture(r, tol),
        };
        let a = wall(0.0, Vec3::unit_z(), Vec3::unit_x(), 2.727864781707204);
        let b = wall(
            0.1671662956178414,
            Vec3::new(2.9356737829949397e-9, 9.178174983701108e-10, 1.0),
            Vec3::new(1.0, 0.0, -2.9356737829949397e-9),
            2.5606984262791084,
        );
        let spec = EdgeSpec {
            start: 1,
            end: 2,
            carrier: Curve3::Line(geom::Line {
                origin: Point3::new(2.727864781707204, 0.0, 0.0),
                dir: geom_core::UnitVec3::along(Vec3::unit_z()),
            }),
            t0: 0.0,
            t1: 1.0,
            reversed: false,
            curve: None,
        };
        let ball = geom_brep::ExtentBall::fixture(
            Point3::new(2.727864781707204, 0.0, 0.0),
            2.9069246489806835,
        );
        let region = geom_brep::Reach::Ball(ball);
        let extent = geom_core::Lever::curvature_radius(1.0);
        let mut unread = Unread::of(7, file);
        let shared = SharedBeside::of(&spec, (&a, &b), false, &region, extent, &mut unread);
        let got = served_pair(
            (7, &spec, None),
            (&a, &b),
            &region,
            (file, eps_band),
            &shared,
            |door| panic!("read elsewhere: {door:?}"),
        );
        let e = match got {
            Err(e @ StepImportError::BuildSpent { .. }) => e,
            Err(e) => panic!("the sweep runs out, and is told as that: {e:?}"),
            Ok(_) => panic!("the sweep runs out"),
        };
        assert!(
            e.render().ends_with(geom_core::KERNEL_LIMIT_RECOURSE),
            "{}",
            e.render()
        );
        assert!(
            !e.to_string().contains(geom_core::KERNEL_LIMIT_RECOURSE),
            "the bare text ends at its payload: {e}"
        );
    }

    /// A wall over `[-1, 1]²` with a bulge at its middle, each net point put
    /// where `place` says.
    fn bulged(place: fn(f64, f64, f64) -> Point3<f64>) -> Surface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let bulge = [[0.0, 0.1, 0.05], [0.2, 0.9, 0.1], [0.0, 0.15, 0.0]];
        let control = (0..9).map(|i| {
            let (i, j) = (i / 3, i % 3);
            place(i as f64 - 1.0, j as f64 - 1.0, bulge[i][j])
        });
        let net = geom::NurbsSurface::new(k(), k(), control.collect(), vec![1.0; 9]);
        Surface::Nurbs(std::sync::Arc::new(net.unwrap()))
    }

    /// A flat bilinear wall on the parallelogram from `at` by `u` and `v`.
    fn flat(at: Point3<f64>, u: Vec3<f64>, v: Vec3<f64>) -> Surface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let net = vec![at, at + v, at + u, at + u + v];
        let net = geom::NurbsSurface::new(k(), k(), net, vec![1.0; 4]).unwrap();
        Surface::Nurbs(std::sync::Arc::new(net))
    }

    /// **An edge between a spline wall and a round surface is the branch its
    /// printed middle is on**, for a cylinder, a cone, a sphere and a torus
    /// whose two loops are on the wall at once. The printed curves are arcs of
    /// the section read whole, each loop's own; one read against a surface
    /// moved by 100 ε refuses.
    ///
    /// Mutants: the branch read about a point other than the printed middle;
    /// the printed curve not held to the branch.
    #[test]
    fn an_edge_on_a_spline_wall_is_the_branch_its_printed_middle_is_on() {
        let eps_band = geom_core::Band::linear(Tol::witness()).unwrap();
        let file = FileBand::test(eps_band.zero());
        let wall = bulged(Point3::new);
        let about =
            |z| geom::Frame::new(Point3::new(0.05, 0.02, z), Vec3::unit_z(), Vec3::unit_x());
        let tol = Tol::witness();
        let radius = |r| geom::Radius::fixture(r, tol);
        let rounds = [
            (
                Surface::Cylinder {
                    frame: about(0.0),
                    radius: radius(0.4),
                },
                1,
            ),
            (
                Surface::Cone(geom::Cone::at_apex(
                    about(-0.6),
                    geom::ConeSlope::fixture_half_angle(0.5),
                )),
                1,
            ),
            (
                Surface::Sphere {
                    frame: about(0.2),
                    radius: radius(0.5),
                },
                1,
            ),
            (
                Surface::Torus {
                    frame: about(0.2),
                    ring: geom::RingTorus::fixture(0.5, 0.25, tol),
                },
                2,
            ),
        ];
        let lane = Some(geom_brep::SsiLane::marched());
        let ball = geom_brep::ExtentBall::fixture(Point3::origin(), 2.0);
        for (round, loops) in rounds {
            let mut off = round.clone();
            let frame = off.frame_mut().unwrap();
            *frame = frame.translated(Vec3::unit_x() * (100.0 * eps_band.zero()));
            let read = geom_brep::pair_section(&wall, &round, Some(ball), lane, eps_band).unwrap();
            let geom_brep::SectionRead::Built(section) = read else {
                panic!("a wall's section is the section value's")
            };
            let section = section.read_whole(lane, eps_band).unwrap();
            let carried = section.carry(lane, eps_band).unwrap();
            assert_eq!(carried.components().len(), loops, "{round:?}");
            for component in carried.components() {
                let Curve3::Periodic(turn) = component.carrier().curve() else {
                    panic!("a loop inside the wall")
                };
                let turn = turn.base_opening();
                let (t0, t1) = turn.domain();
                let spec = EdgeSpec {
                    start: 1,
                    end: 2,
                    t0: t0 + 0.1 * (t1 - t0),
                    t1: t0 + 0.7 * (t1 - t0),
                    carrier: Curve3::Nurbs(std::sync::Arc::new(turn)),
                    reversed: false,
                    curve: None,
                };
                let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
                let read = |spec: &EdgeSpec, pair| {
                    round_against_wall(spec, pair, extent, eps_band, &mut Unread::of(7, file))
                };
                for pair in [(&wall, &round), (&round, &wall)] {
                    let chosen = read(&spec, pair).unwrap_or_else(|e| panic!("{e:?}"));
                    assert!(matches!(chosen.description, Description::Intersection));
                    let built = chosen.carrier.unwrap();
                    let mid = spec.carrier.mid_point(spec.t0, spec.t1);
                    let off = distance_to(&built, mid, file).upper;
                    assert!(off < 10.0 * eps_band.zero(), "{off:e} off its own loop");
                }
                let missed = read(&spec, (&wall, &off));
                assert!(
                    matches!(missed, Err(StepImportError::Interpretation { .. })),
                    "{:?}",
                    missed.map(|c| c.carrier)
                );
            }
        }
    }

    /// **Of a hole's loop on a spline wall, split at two vertices, each edge
    /// is the arc its printed curve runs**, whichever way it runs. The long one
    /// printed to step back at its middle refuses: the edge's sense is read off
    /// the printed middle, so the arc built for it is the short one. Red if a
    /// built edge is asked only to lie near its printed one.
    #[test]
    fn a_split_hole_in_a_spline_wall_is_its_two_arcs_and_neither_the_other() {
        let tol = Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        // Wide enough for a cubic through the fold's points to keep to.
        let file = FileBand::test((10.0 * eps_band.zero()).max(1e-4));
        let wall = bulged(Point3::new);
        let drill = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.05, 0.02, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.4, tol),
        };
        let lane = Some(geom_brep::SsiLane::marched());
        let ball = geom_brep::ExtentBall::fixture(Point3::origin(), 2.0);
        let read = geom_brep::pair_section(&wall, &drill, Some(ball), lane, eps_band).unwrap();
        let geom_brep::SectionRead::Built(section) = read else {
            panic!("a wall's section is the section value's")
        };
        let section = section.read_whole(lane, eps_band).unwrap();
        let carried = section.carry(lane, eps_band).unwrap();
        let [component] = carried.components() else {
            panic!("one loop")
        };
        let Curve3::Periodic(turn) = component.carrier().curve() else {
            panic!("a loop inside the wall")
        };
        let turn = Curve3::Periodic(std::sync::Arc::clone(turn));
        let round = turn.period().unwrap().length();
        // The spline through the loop's points at these shares of a turn.
        let through = |shares: &[f64]| {
            let points: Vec<_> = shares.iter().map(|s| turn.eval(s * round)).collect();
            let printed = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
            let (t0, t1) = printed.domain();
            EdgeSpec {
                start: 1,
                end: 2,
                t0,
                t1,
                carrier: Curve3::Nurbs(std::sync::Arc::new(printed)),
                reversed: false,
                curve: None,
            }
        };
        let evenly = |from: f64, to: f64| -> Vec<f64> {
            (0..=400)
                .map(|k| from + (to - from) * f64::from(k) / 400.0)
                .collect()
        };
        let (short, long) = (evenly(0.2, 0.3), evenly(0.3, 1.2));
        let mut folded = long.clone();
        folded.splice(200..=200, [0.75 + 2e-4, 0.75 - 2e-4]);
        let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
        // The edge built for `shares`, and `printed` read against it.
        let covered = |shares: &[f64], printed: &[f64]| {
            let spec = through(shares);
            let mut unread = Unread::of(7, file);
            let chosen = round_against_wall(&spec, (&wall, &drill), extent, eps_band, &mut unread)?;
            let ends = [shares[0], shares[shares.len() - 1]].map(|s| turn.eval(s * round));
            let ends = (ends[0], ends[1]);
            let (built, t0, t1) =
                params(7, chosen.carrier.unwrap(), ends, false, false, (tol, file))?;
            cover_each_other(7, &through(printed), (&built, (t0, t1)), None, file)
        };
        let turned = |shares: &[f64]| shares.iter().rev().copied().collect::<Vec<_>>();
        for shares in [&short, &long] {
            for shares in [shares.clone(), turned(shares)] {
                let read = covered(&shares, &shares);
                assert!(read.is_ok(), "{:?}", read.map_err(|e| e.render()));
            }
        }
        // The two arcs share both ends, so each read as the other's refuses.
        let others = [(&short, turned(&long)), (&long, turned(&short))];
        let stepped = [
            (&folded, folded.clone()),
            (&turned(&folded), turned(&folded)),
        ];
        for (built, printed) in others.into_iter().chain(stepped) {
            let refused = covered(built, &printed).unwrap_err().render();
            assert!(refused.contains("EdgeOnDescription"), "{refused}");
        }
    }

    /// The section of a bulged wall and `other` through `seed`, as the build
    /// fits it.
    fn fitted_section(wall: &Surface<f64>, other: &Surface<f64>, seed: Point3<f64>) -> Curve3<f64> {
        let eps_band = geom_core::Band::linear(Tol::witness()).unwrap();
        let Surface::Nurbs(net) = wall else {
            panic!("a spline wall")
        };
        let chart = geom_brep::ChartedNurbs::mint;
        let domain = wall_domain(net, seed, geom_core::Lever::curvature_radius(1.0));
        let branch = match other {
            Surface::Nurbs(b) => {
                geom_brep::Section::branch_about((net, chart), (b, chart), domain, eps_band, seed)
                    .unwrap()
                    .unwrap()
            }
            _ => {
                let read = geom_brep::ImplicitSection::read_about(
                    other,
                    (net, chart),
                    domain,
                    eps_band,
                    seed,
                );
                let geom_brep::SectionAt::Branch(branch) = read.unwrap().unwrap() else {
                    panic!("a branch")
                };
                *branch
            }
        };
        match branch.carrier() {
            Curve3::Periodic(turn) => Curve3::Nurbs(std::sync::Arc::new(turn.base_opening())),
            other => other.clone(),
        }
    }

    /// `curve` moved by `by`, over a tenth of its domain about `at`.
    fn moved_stretch(curve: &Curve3<f64>, at: f64, by: Vec3<f64>) -> EdgeSpec {
        let Curve3::Nurbs(n) = curve else {
            panic!("a fitted section")
        };
        let (lo, hi) = n.domain();
        let moved = n.control().iter().map(|&p| p + by).collect();
        let moved =
            geom::NurbsCurve3::new(n.knot_values().clone(), moved, n.weights().to_vec()).unwrap();
        EdgeSpec {
            start: 1,
            end: 2,
            t0: at - 0.05 * (hi - lo),
            t1: at + 0.05 * (hi - lo),
            carrier: Curve3::Nurbs(std::sync::Arc::new(moved)),
            reversed: false,
            curve: None,
        }
    }

    /// **A curve printed within ε of both walls is their edge, though it
    /// stands past ε from the import's own fit of the section**: on a spline
    /// wall against a plane, a cylinder and a second spline wall. One 5 ε off
    /// the section refuses.
    ///
    /// Mutants: the printed curve read against the fit alone; a curve in the
    /// file's band of the walls, and not within it, let through.
    #[test]
    fn a_curve_near_both_walls_is_their_edge_whatever_the_fit_beside_it() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let file = FileBand::test(eps);
        let wall = bulged(Point3::new);
        let others = [
            Surface::Plane {
                frame: geom::Frame::new(Point3::new(0.4, 0.0, 0.0), Vec3::unit_x(), Vec3::unit_y()),
            },
            Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(0.4, tol),
            },
            bulged(|x, y, z| Point3::new(0.3 + 0.1 * z, 1.2 * x, 1.3 * y)),
        ];
        for other in &others {
            let built = fitted_section(&wall, other, Point3::new(0.4, 0.0, 0.3));
            let Curve3::Nurbs(n) = &built else {
                unreachable!("a fitted section")
            };
            let (lo, hi) = n.domain();
            let at = lo + 0.45 * (hi - lo);
            // The walls cross near square, so a step midway between their
            // normals, or a normal and the other turned round where the two
            // lean together, leaves each by at most 0.71 of itself.
            let p = built.eval(at);
            let normal = |s: &Surface<f64>| match s {
                Surface::Nurbs(net) => {
                    let foot = net.project(p).best.unwrap();
                    s.normal(foot.u, foot.v).normalize()
                }
                Surface::Cylinder { .. } => Vec3::new(p.x, p.y, 0.0).normalize(),
                _ => Vec3::unit_x(),
            };
            let (a, b) = (normal(&wall), normal(other));
            let between = if a.dot(b) > 0.0 { a - b } else { a + b }.normalize();
            let read = |by: f64| {
                let spec = moved_stretch(&built, at, between * by);
                let extent = geom_core::Lever::curvature_radius(1.0);
                on_wall_section(&spec, (&wall, other), &built, extent, &Unread::of(7, file))
            };
            let near = read(0.5 * eps).unwrap();
            assert!(near.own.is_none() && near.off <= eps);
            let past = read(1.2 * eps).unwrap_or_else(|e| panic!("{}", e.render()));
            assert!(past.own.is_some() && past.off > eps && past.off < 1.3 * eps);
            for by in [5.0, 50.0] {
                let refused = read(by * eps).map(|s| s.off).unwrap_err().render();
                assert!(refused.contains("EdgeOnDescription"), "{refused}");
            }
        }
    }

    /// **A drill's mouth in a wall, one whole loop, is read as the edge in its
    /// own right as an arc is**: printed in the file's band of both walls and
    /// past it from the curve built, it imports; waved farther or stepped back,
    /// it refuses.
    ///
    /// Mutant: the loop's span of its built curve read between its ends' feet,
    /// which are one.
    #[test]
    fn a_whole_loop_near_both_walls_is_their_edge() {
        let tol = Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        // The fits are the run's, and the file is coarser than them.
        let near = (100.0 * eps_band.zero()).max(1e-6);
        let file = FileBand::test(near);
        let drill = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.05, 0.02, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.4, tol),
        };
        let bulge = bulged(Point3::new);
        let mouth = match fitted_section(&bulge, &drill, Point3::new(0.45, 0.02, 0.3)) {
            Curve3::Nurbs(n) => n,
            other => panic!("a loop: {other:?}"),
        };
        // The loop through the mouth's points at these shares, each moved by `by`
        // out from the drill's axis and down, along the wall's fall.
        let printed = |shares: &dyn Fn(f64) -> f64, by: &dyn Fn(f64) -> f64| {
            let (lo, hi) = mouth.domain();
            let points: Vec<_> = (0..=400)
                .map(|k| {
                    let x = f64::from(k) / 400.0;
                    let share = shares(x);
                    let p = mouth.eval(lo + (hi - lo) * share);
                    let out = Vec3::new(p.x - 0.05, p.y - 0.02, 0.0).normalize();
                    p + (out - Vec3::unit_z()) * by(x)
                })
                .collect();
            let printed = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
            let (t0, t1) = printed.domain();
            EdgeSpec {
                start: 1,
                end: 1,
                t0,
                t1,
                carrier: Curve3::Nurbs(std::sync::Arc::new(printed)),
                reversed: false,
                curve: None,
            }
        };
        let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
        let read = |spec: &EdgeSpec| {
            let mut unread = Unread::of(7, file);
            let chosen = round_against_wall(spec, (&bulge, &drill), extent, eps_band, &mut unread)?;
            let own = chosen.stands.and_then(|s| s.own);
            let at = spec.carrier.eval(spec.t0);
            let (built, t0, t1) = params(
                7,
                chosen.carrier.unwrap(),
                (at, at),
                true,
                false,
                (tol, file),
            )?;
            cover_each_other(7, spec, (&built, (t0, t1)), own, file)?;
            Ok::<_, StepImportError>(own.is_some())
        };
        let round = |x: f64| x;
        let back = |x: f64| 1.0 - x;
        let wave = |size: f64| move |x: f64| size * near * (6.0 * core::f64::consts::PI * x).sin();
        let honest = read(&printed(&back, &|_| 0.0));
        assert!(matches!(honest, Ok(false)), "{honest:?}");
        // Off the drill and the wall by 0.9 of the file's ε at the most, and
        // off their section by more than one.
        let own = read(&printed(&round, &wave(0.9)));
        assert!(matches!(own, Ok(true)), "{:?}", own.map_err(|e| e.render()));
        let step = |x: f64| {
            let u = (x - 0.4) / 0.01;
            x - 0.02 * u * (-u * u).exp()
        };
        let refused = [
            ("waved", printed(&round, &wave(3.0))),
            ("stepped back", printed(&step, &wave(0.9))),
        ];
        for (what, spec) in refused {
            let read = read(&spec);
            assert!(
                matches!(
                    read,
                    Err(StepImportError::Interpretation { .. }
                        | StepImportError::NotYetSupported { .. })
                ),
                "{what}: {read:?}"
            );
        }
    }

    /// **Where along the edge the print stands off does not matter**: a bump
    /// that keeps within the file's ε of a spline wall and of the drill that
    /// crosses it at a small angle, and is past it from their section, is the
    /// edge beside its middle and at it, and at the vertex of a whole loop. One
    /// that leaves the surfaces is a miss at each.
    ///
    /// Mutants: the foot of the printed middle read at the file's band, and
    /// those of the ends that open a loop.
    #[test]
    fn a_curve_off_its_section_at_its_middle_is_their_edge_too() {
        let tol = Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let near = (100.0 * eps_band.zero()).max(1e-6);
        let file = FileBand::test(near);
        let drill = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.05, 0.02, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.4, tol),
        };
        let bulge = bulged(Point3::new);
        let mouth = match fitted_section(&bulge, &drill, Point3::new(0.45, 0.02, 0.3)) {
            Curve3::Nurbs(n) => n,
            other => panic!("a loop: {other:?}"),
        };
        let on_mouth = |turn: f64| {
            let (t0, t1) = mouth.domain();
            mouth.eval(t0 + (t1 - t0) * turn.rem_euclid(1.0))
        };
        // The part of the mouth from `lo` to `hi` of its turn, bumped by `by`
        // about `at` of the way along it.
        let printed = |(lo, hi): (f64, f64), at: f64, by: f64| {
            let points: Vec<_> = (0..=160)
                .map(|k| {
                    let x = f64::from(k) / 160.0;
                    let p = on_mouth(lo + (hi - lo) * x);
                    let out = Vec3::new(p.x - 0.05, p.y - 0.02, 0.0).normalize();
                    // A loop's bump at its vertex is on both its ends.
                    let from = (x - at).abs();
                    let from = if hi - lo < 1.0 {
                        from
                    } else {
                        from.min(1.0 - from)
                    };
                    p + (out - Vec3::unit_z()) * (by * (-(from / 0.09).powi(2)).exp())
                })
                .collect();
            let printed = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
            let (t0, t1) = printed.domain();
            EdgeSpec {
                start: 1,
                end: if hi - lo < 1.0 { 2 } else { 1 },
                t0,
                t1,
                carrier: Curve3::Nurbs(std::sync::Arc::new(printed)),
                reversed: false,
                curve: None,
            }
        };
        let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
        for (part, at) in [
            ((0.1, 0.4), 0.2),
            ((0.1, 0.4), 0.5),
            ((0.3, 1.3), 0.5),
            ((0.3, 1.3), 0.0),
        ] {
            let read = |by: f64| {
                let spec = printed(part, at, by * near);
                let mut unread = Unread::of(7, file);
                let walls = (&bulge, &drill);
                let chosen = round_against_wall(&spec, walls, extent, eps_band, &mut unread)?;
                let own = chosen.stands.and_then(|s| s.own);
                let (built, t0, t1) = params(
                    7,
                    chosen.carrier.unwrap(),
                    (on_mouth(part.0), on_mouth(part.1)),
                    spec.start == spec.end,
                    false,
                    (tol, file),
                )?;
                let from = built.eval(t0).distance(on_mouth(part.0));
                assert!(from < near, "{part:?} {at}: {from:e} from its vertex");
                cover_each_other(7, &spec, (&built, (t0, t1)), own, file)?;
                Ok::<_, StepImportError>(own.is_some())
            };
            let own = read(0.9);
            assert!(matches!(own, Ok(true)), "{part:?} {at}: {own:?}");
            for by in [3.0, 100.0] {
                let miss = read(by);
                assert!(
                    matches!(miss, Err(StepImportError::Interpretation { .. })),
                    "{part:?} {at} {by}: {miss:?}"
                );
            }
        }
    }

    /// **A curve near both walls stands no farther from the curve built than
    /// the file's band reaches**: where they cross at a sine of 0.05, one half
    /// an ε off both walls and 10.6 along them is a miss.
    ///
    /// Mutant: the band the two curves are read in widened past the file's.
    #[test]
    fn a_curve_past_the_files_band_from_its_section_is_a_miss_beside_both_walls() {
        let eps = Tol::witness().eps();
        let file = FileBand::test(eps);
        let wall = flat(
            Point3::new(-1.0, -1.0, -0.05),
            Vec3::unit_x() * 2.0,
            Vec3::new(0.0, 2.0, 0.1),
        );
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let built = fitted_section(&wall, &plane, Point3::origin());
        let Curve3::Nurbs(n) = &built else {
            unreachable!("a fitted section")
        };
        let middle = geom::mid_param(n.domain().0, n.domain().1);
        let read = |by: f64| {
            let spec = moved_stretch(&built, middle, Vec3::new(0.0, by, 0.025 * by));
            let extent = geom_core::Lever::curvature_radius(1.0);
            on_wall_section(&spec, (&wall, &plane), &built, extent, &Unread::of(7, file))
        };
        let near = read(8.0 * eps).unwrap_or_else(|e| panic!("{}", e.render()));
        assert!(near.own.is_some());
        let miss = read(10.6 * eps).map(|s| s.off).unwrap_err().render();
        assert!(miss.contains("EdgeOnDescription"), "{miss}");
    }

    /// **A curve on one branch is not taken for the branch beside it**, five
    /// of the file's ε away: a plane across a narrow trough, which it meets
    /// in two lines. Red if a printed curve near both walls is taken for
    /// whichever branch was built within the band.
    #[test]
    fn a_curve_beside_a_wall_names_its_own_branch() {
        let k = |ends: usize| {
            let knots = [vec![0.0; ends + 1], vec![1.0; ends + 1]].concat();
            KnotVector::clamped(knots, ends).unwrap()
        };
        // `z = 400 (y² − 0.0025²)`, over `y` within 0.05 of 0: steep enough
        // that each line is certified in a tube of its own at the file's band.
        let rows = [(-0.05, 1.0), (0.0, -1.0), (0.05, 1.0)];
        let low = 400.0 * 0.0025 * 0.0025;
        let control = [0.0, 1.0].into_iter();
        let control = control.flat_map(|x| rows.map(|(y, z)| Point3::new(x, y, z - low)));
        let wall = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k(1), k(2), control.collect(), vec![1.0; 6]).unwrap(),
        ));
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let [own, beside] =
            [0.0025, -0.0025].map(|y| fitted_section(&wall, &plane, Point3::new(0.5, y, 0.0)));
        let file = FileBand::test(1e-3);
        let read = |built: &Curve3<f64>| {
            let Curve3::Nurbs(n) = &own else {
                unreachable!("a fitted section")
            };
            let middle = geom::mid_param(n.domain().0, n.domain().1);
            let spec = moved_stretch(&own, middle, Vec3::unit_z() * 0.0);
            let extent = geom_core::Lever::curvature_radius(1.0);
            on_wall_section(&spec, (&wall, &plane), built, extent, &Unread::of(7, file))
        };
        assert!(read(&own).is_ok());
        let refused = read(&beside).map(|s| s.off).unwrap_err().render();
        assert!(refused.contains("EdgeOnDescription"), "{refused}");
    }

    /// **A section circle takes only the edge that lies on it**: where the
    /// walls hold one, or are three ε from holding it, an edge clear of it
    /// or with no bound on how far it stands off is left to the section's
    /// other readings; an edge on it is its arc, or refuses undecided.
    ///
    /// Mutants: the printed edge not asked; the circle's own reading asked
    /// before the edge.
    #[test]
    fn a_section_circle_takes_only_the_edge_that_lies_on_it() {
        let eps_band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let e = eps_band.zero();
        let file = FileBand::test(1e-9);
        let arc = arc_edge;
        let unbounded = arc(f64::NAN, 0.25);
        let read = |spec: &EdgeSpec, off: f64| {
            let (bend, ball) = bend_and_ball(off);
            on_a_shared_curve(spec, (&bend, &ball), eps_band, &mut Unread::of(7, file))
        };
        for off in [0.0, 3.0 * e] {
            for (name, spec) in [
                ("off along the ball", &arc(-0.2, 0.25)),
                ("another component's", &arc(0.0, 0.1)),
                ("unbounded", &unbounded),
            ] {
                let circle = read(spec, off);
                assert!(
                    matches!(circle, Ok(None)),
                    "{name}, {off:e} wide: {circle:?}"
                );
            }
        }
        // Near the circle at the file's band, which the walls do not share.
        let near = read(&arc(0.0, 0.25 + 3e-9), 1e4 * e);
        assert!(
            matches!(near, Ok(None)),
            "near a circle of neither: {near:?}"
        );
        assert!(matches!(
            read(&arc(0.0, 0.25 + 3e-9), 0.0),
            Err(StepImportError::Interpretation { .. })
        ));
        let on = arc(0.0, 0.25);
        assert!(matches!(
            read(&on, 0.0),
            Ok(Some((Description::Intersection, Curve3::Circle(_))))
        ));
        assert!(matches!(
            read(&on, 3.0 * e),
            Err(StepImportError::BuildEscalated {
                question: BuildQuestion::SharedCircle,
                ..
            })
        ));
    }

    /// **A curve left undecided does not hide one that is read, and is the
    /// answer where none is**: two bends of one size turned by 3 ε from each
    /// other about the pipe they both run into, whose planes are too near one
    /// to say where the circle they share stands, though they share it where
    /// it is printed; and a bend against a ball 3 ε wider than its tube.
    ///
    /// Mutants: the search ended by the first undecided; the undecided
    /// dropped.
    #[test]
    fn an_undecided_curve_ends_no_search_and_is_the_answer_where_none_is_read() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let hair = 3.0 * eps_band.zero();
        let file = FileBand::new(eps_band.zero(), tol).unwrap();
        let (bend, _) = bend_and_ball(0.0);
        let toward = Vec3::new(hair.cos(), hair.sin(), 0.0);
        let turned = Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin() + toward,
                Vec3::unit_z().cross(toward),
                -toward,
            ),
            ring: geom::RingTorus::fixture(1.0, 0.25, tol),
        };
        let wider = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(0.25 + hair, tol),
        };
        let spec = arc_edge(0.0, 0.25);
        let read = |other: &Surface<f64>| {
            [(&bend, other), (other, &bend)].map(|walls| {
                let mut unread = Unread::of(7, file);
                on_a_shared_curve(&spec, walls, eps_band, &mut unread)
            })
        };
        for on in read(&turned) {
            assert!(
                matches!(on, Ok(Some((Description::SharedRow, _)))),
                "{on:?}"
            );
        }
        for on in read(&wider) {
            let Err(StepImportError::BuildEscalated { source, .. }) = on else {
                panic!("undecided, got {on:?}");
            };
            let margin = geom_core::test_support::upper(source.margin);
            assert!((0.9 * hair..1.1 * hair).contains(&margin), "{margin}");
        }
    }

    /// **An edge printed off the circle that two cones cross in is told how
    /// far it misses**, by a hair or by far, where the section of two cones on
    /// one axis would only march.
    #[test]
    fn an_edge_off_the_circle_of_two_cones_is_told_its_miss() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let file = FileBand::new(eps_band.zero(), tol).unwrap();
        let cone = |apex: f64, up: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, 0.0, apex),
                    Vec3::unit_z() * up,
                    Vec3::unit_x(),
                ),
                geom::ConeSlope::fixture_half_angle(0.25_f64.atan()),
            ))
        };
        // Both are 0.25 from the axis at the origin.
        let (up, down) = (cone(-1.0, 1.0), cone(1.0, -1.0));
        for off in [0.0, 40.0 * eps_band.zero(), 0.01] {
            for walls in [(&up, &down), (&down, &up)] {
                let mut unread = Unread::of(7, file);
                let on = on_a_shared_curve(&arc_edge(off, 0.25), walls, eps_band, &mut unread);
                if off == 0.0 {
                    assert!(
                        matches!(on, Ok(Some((Description::Intersection, _)))),
                        "{on:?}"
                    );
                } else {
                    assert!(
                        matches!(&on, Err(refused) if is_printed_miss(refused)),
                        "{off}: {on:?}"
                    );
                }
            }
        }
    }

    /// **Two cones that the file reads on one axis and the run reads apart are
    /// told so**: their axes 40 ε apart, in a file 300 times less exact than
    /// the run, with the edge printed on the circle they would cross in.
    ///
    /// Mutant: the section's own refusal left to stand.
    #[test]
    fn two_cones_on_one_axis_in_the_file_alone_are_told_the_run_parts_them() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let eps = eps_band.zero();
        let file = FileBand::new(300.0 * eps, tol).unwrap();
        let cone = |aside: f64, apex: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    Point3::new(0.0, aside, apex),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                geom::ConeSlope::fixture_half_angle(0.25_f64.atan()),
            ))
        };
        let spec = arc_edge(0.0, 0.25);
        let region = geom_brep::Reach::of_span(&spec.carrier, (spec.t0, spec.t1)).unwrap();
        let extent = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
        let (one, other) = (cone(0.0, -1.0), cone(40.0 * eps, 1.0));
        for walls in [(&one, &other), (&other, &one)] {
            let mut unread = Unread::of(7, file);
            let refused =
                analytic_pair(&spec, walls, false, &region, extent, eps_band, &mut unread);
            assert!(
                matches!(&refused, Err(StepImportError::NotYetSupported { what, .. })
                    if what.contains("at the file's band and not at the run's")),
                "{:?}",
                refused.map(|chosen| chosen.description)
            );
        }
    }

    /// **An edge on one nappe's circle is refused by how the walls stand
    /// there, and by nothing of the other's**: a ring in a cone's wedge, `on`
    /// ε off the nappe that the edge is printed on and `other` ε off the one
    /// that it is not, which it touches, or all but touches from either side.
    ///
    /// Mutant: the curves that the edge is clear of asked after its own.
    #[test]
    fn an_edge_off_its_own_nappe_is_not_refused_by_the_other() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let eps = eps_band.zero();
        let (half, ring) = (0.7_f64, 1.5_f64);
        let frame =
            |z: f64| geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
        let cone = Surface::Cone(geom::Cone::at_apex(
            frame(0.0),
            geom::ConeSlope::fixture_half_angle(half),
        ));
        let print = Curve3::circle(
            Point3::new(0.0, 0.0, ring * half.sin() * half.cos()),
            Vec3::unit_z(),
            geom_core::Size::fixture(ring * half.sin().powi(2)),
            Vec3::unit_x(),
        );
        let spec = EdgeSpec {
            carrier: print,
            ..arc_edge(0.0, 0.25)
        };
        let region = geom_brep::Reach::of_span(&spec.carrier, (spec.t0, spec.t1)).unwrap();
        let extent = geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(1.0));
        for (on, other, wide) in [
            (100.0, 0.0, 1000.0),
            (100.0, 3.0, 1000.0),
            (100.0, -3.0, 1000.0),
            (40.0, 0.0, 1.0),
        ] {
            let tube = ring * half.cos() - 0.5 * (on + other) * eps;
            let torus = Surface::Torus {
                frame: frame(-0.5 * (on - other) * eps / half.sin()),
                ring: geom::RingTorus::fixture(ring, tube, tol),
            };
            let file = FileBand::new(wide * eps, tol).unwrap();
            for walls in [(&cone, &torus), (&torus, &cone)] {
                let mut unread = Unread::of(7, file);
                let refused =
                    analytic_pair(&spec, walls, false, &region, extent, eps_band, &mut unread)
                        .map(|chosen| chosen.description);
                let own = if wide > 1.0 {
                    "at the file's band and not at the run's"
                } else {
                    "along no curve that the edge lies on"
                };
                assert!(
                    matches!(&refused, Err(StepImportError::NotYetSupported { what, .. })
                        if what.contains(own)),
                    "{on}, {other}, {wide}: {refused:?}"
                );
            }
        }
    }

    /// **Every arc of one printed circle takes one curve, however unequal the
    /// arcs**: a ball that crosses a bend in two circles 0.6 mm apart, in a
    /// file that states an uncertainty of 2 mm, so that the print lies on
    /// both. The print leans between them, nearer one all round and nearer
    /// the other on one side, and its arcs are from a thousandth of a radian
    /// to all but one.
    ///
    /// Mutant: the arc read alone, and not its circle.
    #[test]
    fn the_arcs_of_one_circle_take_one_curve_however_unequal() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let (bend, _) = bend_and_ball(0.0);
        // The ball's centre outside the spine by what puts its two circles
        // `half` to either side of the origin: 0.3 mm, and at a coarse ε
        // what makes the ball a hundred ε wider than the tube.
        let tube = 0.25_f64;
        let half = (200.0 * eps_band.zero() * tube).sqrt().max(3e-4);
        let file = FileBand::new(7.0 * half, tol).unwrap();
        let ball = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::new(1.0 - 1f64.hypot(half), 0.0, 0.0),
                Vec3::unit_z(),
                Vec3::unit_x(),
            ),
            radius: geom::Radius::fixture(tube.hypot(half), tol),
        };
        let lean = Vec3::new(1.2 * half, 0.0, 1.0);
        let print = Curve3::circle(
            Point3::new(0.0, 0.0, 0.1 * half),
            geom_core::UnitVec3::along(lean).get(),
            geom_core::Size::fixture(tube),
            Vec3::unit_y(),
        );
        let turn = core::f64::consts::TAU;
        let cuts = [0.0, 1e-3, 0.8, 0.802, 2.5, 2.6, 4.7, 4.701, turn];
        let arcs = cuts.windows(2).map(|w| (w[0], w[1]));
        let mut taken: Vec<bool> = Vec::new();
        let mut alone: Vec<bool> = Vec::new();
        for (t0, t1) in arcs.chain([(1e-3, turn), (0.0, turn)]) {
            let spec = EdgeSpec {
                t0,
                t1,
                carrier: print.clone(),
                ..arc_edge(0.0, tube)
            };
            for walls in [(&bend, &ball), (&ball, &bend)] {
                let mut unread = Unread::of(7, file);
                let on = on_a_shared_curve(&spec, walls, eps_band, &mut unread);
                let Ok(Some((Description::Intersection, circle))) = on else {
                    panic!("{t0} to {t1}: {on:?}");
                };
                let above = |c: &Curve3<f64>| {
                    let start = c.eval(0.0);
                    (start + (c.eval(core::f64::consts::PI) - start) * 0.5).z > 0.0
                };
                taken.push(above(&circle));
            }
            let middle = spec.carrier.mid_point(t0, t1);
            alone.push(middle.z > 0.0);
        }
        assert!(
            alone.contains(&true) && alone.contains(&false),
            "the arcs stand to both sides: {alone:?}"
        );
        assert!(
            taken.iter().all(|&side| side == taken[0]),
            "one circle takes one curve: {taken:?}"
        );
    }

    /// **A ball of the tube's own radius joins a bend on the tube's section**,
    /// its centre a fraction of ε to any side of the spine: the circles that
    /// the two may cross along stand clear of the edge there, however little
    /// the centre is outside the spine, so they ask nothing of it.
    #[test]
    fn a_ball_that_rests_in_a_bend_joins_it() {
        let tol = geom_core::Tol::witness();
        let eps_band = geom_core::Band::linear(tol).unwrap();
        let file = FileBand::new(1e-9, tol).unwrap();
        for (ring, tube) in [(1.0, 0.25), (1.0, 0.9), (3.0, 0.1)] {
            let bend = Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(ring, 0.0, 0.0),
                    Vec3::unit_y(),
                    Vec3::unit_x() * -1.0,
                ),
                ring: geom::RingTorus::fixture(ring, tube, tol),
            };
            let spec = EdgeSpec {
                start: 1,
                end: 2,
                carrier: Curve3::circle(
                    Point3::origin(),
                    Vec3::unit_z(),
                    geom_core::Size::fixture(tube),
                    Vec3::unit_x(),
                ),
                t0: 0.0,
                t1: 1.0,
                reversed: false,
                curve: None,
            };
            let region = geom_brep::Reach::of_span(&spec.carrier, (0.0, 1.0)).unwrap();
            let extent =
                geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(tube));
            for (name, to) in [
                ("out", Vec3::unit_x() * -1.0),
                ("in", Vec3::unit_x()),
                ("along", Vec3::unit_z()),
                ("above", Vec3::unit_y()),
            ] {
                for part in [0.0, 0.1, 0.3, 0.5, 0.7, 0.9] {
                    let ball = Surface::Sphere {
                        frame: geom::Frame::new(
                            Point3::origin() + to * (part * eps_band.zero()),
                            Vec3::unit_z(),
                            Vec3::unit_x(),
                        ),
                        radius: geom::Radius::fixture(tube, tol),
                    };
                    for walls in [(&bend, &ball), (&ball, &bend)] {
                        let built = {
                            let mut unread = Unread::of(7, file);
                            analytic_pair(
                                &spec,
                                walls,
                                false,
                                &region,
                                extent,
                                eps_band,
                                &mut unread,
                            )
                        };
                        assert!(
                            matches!(&built, Ok(c) if matches!(c.description, Description::SharedRow)),
                            "ring {ring}, tube {tube}, {part} ε {name}: {:?}",
                            built.err()
                        );
                    }
                }
            }
        }
    }

    /// **A short edge of a flat spline takes the plane of the whole of it**,
    /// though it is too straight to fix one.
    #[test]
    fn a_short_edge_leans_as_its_whole_flat_spline_does() {
        let net = [(0.0, 0.0), (0.5, 0.0), (1.0, 0.5), (1.0, 1.0)];
        let net = net.map(|(x, y)| Point3::new(x, y, 0.0)).to_vec();
        let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0].to_vec();
        let knots = geom_core::spline::KnotVector::clamped(knots, 3).unwrap();
        let net = geom::NurbsCurve3::new(knots, net, vec![1.0; 4]).unwrap();
        let mut spec = arc_edge(0.0, 1.0);
        spec.carrier = Curve3::Nurbs(std::sync::Arc::new(net));
        (spec.t0, spec.t1) = (0.5, 0.5005);
        let file = FileBand::test(1e-6);
        assert!(normal_over(&spec.carrier, (spec.t0, spec.t1), file).is_none());
        let flat = printed_normal(&spec, file).unwrap();
        assert!(1.0 - flat.get().z.abs() < 1e-12, "{flat:?}");
    }

    /// **A spline edge's root against a plane, read as an import reads it**
    /// (`root_read(root_on(..))`): a quadratic touching the plane `z = 0`,
    /// the touch moved 10ε below it (two roots the band does not part),
    /// and a carrier 5ε off it along its length each fix no root, and the
    /// vertex is free: the table proves the touch, and reads the other two
    /// in the band, which the import decides on as a graze. So does a touch
    /// at the carrier's end, with a crossing farther from the printed point. A
    /// transverse crossing is the root, and is beside a touch farther off.
    ///
    /// Mutants: the spline lane's band reading left an escalation (the
    /// second and third read unsettled, and the import fails); a proved
    /// touch answered as a limit of the reading (both touches read
    /// unsupported).
    #[test]
    fn a_spline_edges_band_reading_against_a_plane_frees_the_vertex() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let eps = band.zero();
        let spline = |z: &[f64]| {
            let degree = z.len() - 1;
            let mut knots = vec![0.0; z.len()];
            knots.resize(2 * z.len(), 1.0);
            let kv = KnotVector::clamped(knots, degree).unwrap();
            let x = |i: usize| 2.0 * i as f64 / degree as f64 - 1.0;
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                    (z.iter().enumerate())
                        .map(|(i, &z)| Point3::new(x(i), 0.0, z))
                        .collect(),
                    vec![geom_core::Real::one(); z.len()],
                )
                .unwrap(),
            ))
        };
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let a = 0.1;
        let read = |carrier: &Curve3<f64>, at: f64| {
            let printed = carrier.eval(at);
            root_read(
                root_on(
                    &plane,
                    carrier,
                    printed,
                    (carrier, (0.0, 1.0)),
                    (band, band),
                ),
                || "here".to_owned(),
            )
        };
        // t²(0.6 − t)
        let both = &[0.0, 0.0, 0.2, -0.4][..];
        for (name, z, at) in [
            ("a touch", &[a, -a, a][..], 0.5),
            ("a touch at the start, nearer than a crossing", both, 0.2),
            (
                "two roots 10ε below a touch",
                &[a - 10.0 * eps, -a - 10.0 * eps, a - 10.0 * eps],
                0.5,
            ),
            ("a carrier 5ε off the plane", &[5.0 * eps; 3], 0.5),
        ] {
            let got = read(&spline(z), at);
            assert!(
                matches!(got, RootRead::Decided),
                "{name}: the vertex is free: {got:?}"
            );
        }
        let got = read(&spline(&[-a, 0.0, a]), 0.5);
        assert!(
            matches!(got, RootRead::At(p) if p.z.abs() <= eps && p.x.abs() <= eps),
            "a transverse crossing is the root: {got:?}"
        );
        let got = read(&spline(both), 0.5);
        assert!(
            matches!(got, RootRead::At(p) if p.z.abs() <= eps && (p.x - 0.2).abs() <= 10.0 * eps),
            "a crossing nearer than a touch is the root: {got:?}"
        );
    }

    /// **A transverse root beside an end window frees the vertex**: a cubic
    /// crossing the plane `z = 0` transversally near `x = 0.13`, its far
    /// end 3ε off the plane. The end window sits in the band's gap beside
    /// the found root, so which root the corner takes is not read: the
    /// spline lane escalates, and the import takes it as fixing nothing
    /// (`topo::root_along`'s second kind). The same crossing with the end
    /// half a unit off, or 3ε on the other side, is the root.
    ///
    /// Mutant: the spline lane's escalation left an escalation (the first
    /// reads unsettled).
    #[test]
    fn a_transverse_root_beside_an_end_window_frees_the_vertex() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let eps = band.zero();
        let cubic = |end: f64| {
            let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
            let z = [-0.1, 0.2, 0.2, end];
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(
                    geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64),
                    (0..4u8)
                        .map(|i| Point3::new(f64::from(i) / 3.0, 0.0, z[usize::from(i)]))
                        .collect(),
                    vec![geom_core::Real::one(); 4],
                )
                .unwrap(),
            ))
        };
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let read = |end: f64| {
            let c = cubic(end);
            root_read(
                root_on(&plane, &c, c.eval(0.2), (&c, (0.0, 1.0)), (band, band)),
                || "here".to_owned(),
            )
        };
        assert!(
            matches!(read(3.0 * eps), RootRead::Decided),
            "the end 3ε off: the vertex is free: {:?}",
            read(3.0 * eps)
        );
        for end in [0.5, -3.0 * eps] {
            let got = read(end);
            assert!(
                matches!(got, RootRead::At(p) if p.z.abs() <= eps),
                "the end at {end:e}: the transverse crossing is the root: {got:?}"
            );
        }
    }

    /// **A construction's root answer is read by what it is**: a kernel
    /// fault fails loud, a limit of the reading (an unread stretch, a
    /// crossing the door could not keep) decides nothing, a reading in the
    /// band at a tangency is decided as not fixing the vertex, like a
    /// graze, and an escalation of the construction is unsettled.
    ///
    /// Mutants: a fault read as decided or unsupported; `Unread` or
    /// `Unstored` read as decided; `Undecided` read as unsettled.
    #[test]
    fn a_root_answer_is_read_by_what_it_is() {
        use geom_brep::curve_face::{CrossWhy, Door, StoreRefusal};
        use geom_brep::curve_pair::MeetFault;
        use topo::CornerVerdict as C;
        let at = || "here".to_owned();
        let diag = geom_core::k_stats::decide(
            Reading::EdgeOnDescription,
            geom_core::Margin::of(0.5e-9),
            geom_core::Band::new(1e-10, 1e-9).unwrap(),
        )
        .unwrap_err()
        .erased();
        let read = |v: C<f64>| root_read(Ok(Err(Unrooted::Verdict(v))), at);
        assert!(
            matches!(read(C::Fault { what: "x" }), RootRead::Fault("x")),
            "a fault fails loud"
        );
        let unread = C::Unread {
            why: CrossWhy::Method {
                door: Door::SplineComposite,
                fault: MeetFault::Unsettled(geom_brep::roots::Unsettled::Reach),
            },
        };
        assert!(
            matches!(read(unread), RootRead::Unsupported(_, None)),
            "an unread stretch decides nothing"
        );
        assert!(
            matches!(
                read(C::Unstored {
                    why: StoreRefusal::NoFoot
                }),
                RootRead::Unsupported(_, None)
            ),
            "a crossing not kept decides nothing"
        );
        assert!(
            matches!(read(C::NoRoot), RootRead::Decided),
            "a definite no-root"
        );
        assert!(
            matches!(read(C::Undecided { source: diag }), RootRead::Decided),
            "the spline lane's escalation fixes the vertex at no root"
        );
        assert!(
            matches!(root_read(Err(diag), at), RootRead::Unsettled(_)),
            "an escalation is unsettled"
        );
    }

    /// **A carrier's signature parts an ellipse held at a point as its
    /// centre from one held there on its arc**: one frame and one pair of
    /// semi-axes, two ellipses a semi-axis apart, two signatures. Red
    /// where the signature reads fewer scalars than the walk yields.
    #[test]
    fn a_carriers_signature_parts_a_centre_from_an_anchor() {
        let (at, axis, u) = (Point3::new(0.3, -1.2, 2.5), Vec3::unit_z(), Vec3::unit_x());
        let centred = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(at, axis, u),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.75),
        ));
        let anchored = Curve3::Ellipse(geom::Ellipse::anchored(
            at,
            axis,
            u,
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(0.75),
        ));
        assert!(centred.eval(1.0).distance(anchored.eval(1.0)) > 0.5);
        assert_ne!(carrier_sig(&centred), carrier_sig(&anchored));
        assert_eq!(carrier_sig(&anchored), carrier_sig(&anchored.clone()));
        assert_eq!(
            carrier_sig(&anchored).len(),
            carrier_sig(&centred).len() + 3
        );
    }

    /// **The line arm's selection table** ([`line_on_column`]): forward
    /// vertex order answers the column's start control and its chord,
    /// reversed answers its end control and the chord turned; a column
    /// that reads as the straight MAP is a chord, one straight but
    /// re-timed along its line is the segment as a locus only, and every
    /// structural miss withholds the column: a curved column, a varying
    /// weight vector, a vertex the file band reads apart from the
    /// column's end. Writer noise inside the band keeps it: a vertex
    /// record and a wall's control record are different writer objects.
    #[test]
    fn a_straight_column_matches_by_its_ends_and_reads_its_map() {
        let file = FileBand::test(1e-6);
        type Key = Option<Option<([f64; 3], [f64; 3], bool)>>;
        let key = |m: Option<LineOnColumn>| -> Key {
            m.map(|m| match m {
                LineOnColumn::Chord {
                    origin: o,
                    chord: c,
                    forward,
                } => Some(([o.x, o.y, o.z], [c.x, c.y, c.z], forward)),
                LineOnColumn::Locus => None,
            })
        };
        let chord = |o: Point3<f64>, c: Vec3<f64>, f: bool| -> Key {
            Some(Some(([o.x, o.y, o.z], [c.x, c.y, c.z], f)))
        };
        let (a, b) = (Point3::new(0.1, 0.2, 0.3), Point3::new(0.1, 0.2, 0.9));
        let column = |w: f64| {
            let knots = KnotVector::clamped(vec![2.0, 2.0, 5.0, 5.0], 1).unwrap();
            geom::NurbsCurve3::new(knots, vec![a, b], vec![w, w]).unwrap()
        };
        assert_eq!(
            key(line_on_column(&column(1.0), (a, b), file)),
            chord(a, b - a, true),
            "the forward reading"
        );
        assert_eq!(
            key(line_on_column(&column(1.0), (b, a), file)),
            chord(b, a - b, false),
            "a reversed vertex order starts at the column's end"
        );
        assert_eq!(
            key(line_on_column(&column(0.5), (a, b), file)),
            chord(a, b - a, true),
            "a constant weight cancels: the polynomial ruling is the map"
        );
        let varying = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![a, b],
            vec![1.0, 0.5],
        )
        .unwrap();
        assert!(
            line_on_column(&varying, (a, b), file).is_none(),
            "a varying weight withholds"
        );
        let ulp_off = Point3::new(0.1, 0.2, 0.9 + 1e-15);
        assert!(
            line_on_column(&column(1.0), (a, ulp_off), file).is_some(),
            "writer noise inside the band keeps the column"
        );
        let far_off = Point3::new(0.1, 0.2, 0.9 + 3e-6);
        assert!(
            line_on_column(&column(1.0), (a, far_off), file).is_none(),
            "a vertex the band does not read on the column's end withholds it"
        );
        let deg2 = |mid: f64| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            geom::NurbsCurve3::new(knots, vec![a, Point3::new(0.1, 0.2, mid), b], vec![1.0; 3])
                .unwrap()
        };
        assert_eq!(
            key(line_on_column(&deg2(0.6), (a, b), file)),
            chord(a, b - a, true),
            "a straight degree-2 column at its Greville middle is the map"
        );
        assert_eq!(
            key(line_on_column(&deg2(0.4), (a, b), file)),
            Some(None),
            "a straight degree-2 column re-timed along its line is the locus only"
        );
        let curved = {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
            geom::NurbsCurve3::new(knots, vec![a, Point3::new(0.4, 0.2, 0.6), b], vec![1.0; 3])
                .unwrap()
        };
        assert!(
            line_on_column(&curved, (a, b), file).is_none(),
            "a column bent past the band is not straight"
        );
        // Bent by less than a coarse file says and by more than the run
        // does: the segment as the file's locus, and never the line, which
        // the run holds to the wall.
        let coarse = FileBand::with_run(1e-5, 1e-9, 10.0).unwrap();
        let bent = |by: f64| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let middle = Point3::new(0.1 + by, 0.2, 0.6);
            geom::NurbsCurve3::new(knots, vec![a, middle, b], vec![1.0; 3]).unwrap()
        };
        assert_eq!(key(line_on_column(&bent(5e-6), (a, b), coarse)), Some(None));
        assert_eq!(
            key(line_on_column(&bent(5e-10), (a, b), coarse)),
            chord(a, b - a, true)
        );
    }

    /// **The circle arm matches a column against the PRINTED circle**
    /// ([`circle_column_match`]), never an estimate against an estimate:
    /// a metre-scale (R = 30 m) 90° arc of nine rational-quadratic spans,
    /// promoted, and the piece of it a C⁰-knot split cuts at its first
    /// joint, read at a 1e-12 m band — where two independently estimated
    /// frames of the arc and the piece differ by more than the band. The
    /// piece matches forward; its ends the other way round name the
    /// complement on the printed circle, and the piece run against the
    /// edge on the circle printed with its axis reversed; the piece moved
    /// off the circle by 1e-9 m does not match, and neither does the
    /// piece read against the vertices of a different stretch.
    #[test]
    fn a_column_matches_the_printed_circle_at_a_metre_scale_band() {
        let file = FileBand::test(1e-12);
        let radius = 30.0f64;
        let spans = 9usize;
        #[allow(clippy::cast_precision_loss)]
        let h = core::f64::consts::FRAC_PI_2 / spans as f64;
        let on = |t: f64| Point3::new(radius * t.cos(), radius * t.sin(), 0.0);
        let mut control = vec![on(0.0)];
        let mut weights = vec![1.0];
        let mut knots = vec![0.0; 3];
        for k in 0..spans {
            #[allow(clippy::cast_precision_loss)]
            let (a, b) = (h * k as f64, h * (k + 1) as f64);
            let c = (h / 2.0).cos();
            let m = (a + b) / 2.0;
            control.push(Point3::new(radius / c * m.cos(), radius / c * m.sin(), 0.0));
            weights.push(c);
            control.push(on(b));
            weights.push(1.0);
            if k + 1 < spans {
                #[allow(clippy::cast_precision_loss)]
                knots.extend([(k + 1) as f64; 2]);
            }
        }
        #[allow(clippy::cast_precision_loss)]
        knots.extend([spans as f64; 3]);
        let kv = KnotVector::clamped(knots, 2).unwrap();
        let lifted_arc = geom::NurbsCurve3::new(
            kv.clone(),
            control
                .iter()
                .map(|p| *p + Vec3::new(0.0, 0.0, 1e-9))
                .collect(),
            weights.clone(),
        )
        .unwrap();
        let arc = geom::NurbsCurve3::new(kv, control, weights).unwrap();
        let Ok(Some((Curve3::Circle(circle), _, _))) =
            crate::recognize_curve::try_circle(&arc, file)
        else {
            panic!("the arc promotes");
        };
        let (piece, _) = arc.split_at(1.0).unwrap();
        let kv_piece = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let (p0, p1) = (piece.eval(0.0), piece.eval(1.0));
        assert!(
            circle_column_match(&piece, &circle, (p0, p1), None, file),
            "the split piece matches the printed circle"
        );
        // The same ends the other way round, on the circle as printed, name
        // the long way round from `p1` to `p0`: not the piece.
        assert!(
            !circle_column_match(&piece, &circle, (p1, p0), None, file),
            "the complement is not the piece"
        );
        // On the circle printed the other way round (its axis reversed),
        // the edge from `p1` to `p0` IS the piece, run against it.
        let reversed = circle.placed(geom::Frame::reversed);
        assert!(
            circle_column_match(&piece, &reversed, (p1, p0), None, file),
            "a column run against the edge matches the reversed circle"
        );
        let (lifted, _) = lifted_arc.split_at(1.0).unwrap();
        assert!(
            !circle_column_match(&lifted, &circle, (p0, p1), None, file),
            "a column off the circle past the band does not match"
        );
        // Bowed: the piece's ends ON the circle, its middle control pushed
        // 1e-9 m outward, so only the column's interior is off the circle —
        // the ends read Zero and the turning holds, and the deciding read
        // is the residual's.
        let mut bowed_net = piece.control().to_vec();
        let mid = bowed_net[1] - circle.frame().origin();
        bowed_net[1] = bowed_net[1] + mid * (1e-9 / mid.norm());
        let bowed =
            geom::NurbsCurve3::new(kv_piece.clone(), bowed_net, piece.weights().to_vec()).unwrap();
        assert!(
            !circle_column_match(&bowed, &circle, (p0, p1), None, file),
            "a column bowed off the circle between its ends does not match"
        );
        assert!(
            !circle_column_match(&piece, &circle, (on(4.0 * h), on(5.0 * h)), None, file),
            "nor one whose ends are not the edge's"
        );
    }

    /// **An edge on a piece of a side that two spline walls share is the
    /// first wall's iso there**, whichever way it runs, straight or curved;
    /// and it is read so only where a side of each wall holds it. The second
    /// wall's side half an ε off is the file's precision and the edge stays
    /// the first wall's; three ε off, clear of the edge, or run through the
    /// inside of the second wall, the edge is the section's to read. So is
    /// one on a side that closes on itself.
    #[test]
    fn a_piece_of_a_side_is_an_iso_only_where_both_walls_hold_it() {
        let tol = Tol::witness();
        let file = FileBand::new(1e-9, tol).unwrap();
        let eps = file.band().zero();
        let knots = |degree: usize| {
            let ends = [0.0, 1.0].map(|t| vec![t; degree + 1]).concat();
            KnotVector::clamped(ends, degree).unwrap()
        };
        // Ruled from the side through `side` along `up`, starting `from` up.
        let wall = |side: &[Point3<f64>], up: Vec3<f64>, from: f64| {
            let control = side
                .iter()
                .flat_map(|&p| [p + up * from, p + up * (from + 1.0)])
                .collect();
            let weights = vec![1.0; 2 * side.len()];
            geom::NurbsSurface::new(knots(side.len() - 1), knots(1), control, weights).unwrap()
        };
        let p = Point3::new;
        let straight = [p(0.0, 0.0, 0.0), p(2.0, 0.0, 0.0)];
        let bowed = [p(0.0, 0.0, 0.0), p(1.0, 1.0, 0.0), p(2.0, 0.0, 0.0)];
        let closed = [
            p(0.0, 0.0, 0.0),
            p(2.0, 2.0, 0.0),
            p(-2.0, 2.0, 0.0),
            p(0.0, 0.0, 0.0),
        ];
        let (up, down) = (Vec3::new(0.0, 0.1, 1.0), Vec3::new(0.0, 0.2, -1.0));
        let read = |side: &[Point3<f64>], back: bool, off: f64, from: f64| {
            let first = wall(side, up, 0.0);
            // The curve cut to the edge, so that it repeats no side whole.
            let curve = geom_brep::boundary_iso_v(&first, false).unwrap();
            let curve = curve.split_at(0.25).unwrap().1.split_at(0.6).unwrap().0;
            let (carrier, t0, t1) = match (side.len(), back) {
                (2, false) => (
                    Curve3::line(side[0], geom_core::UnitVec3::exact_x()),
                    0.5,
                    1.2,
                ),
                (2, true) => (
                    Curve3::line(side[1], -geom_core::UnitVec3::exact_x()),
                    0.8,
                    1.5,
                ),
                (_, false) => (Curve3::Nurbs(std::sync::Arc::new(curve)), 0.25, 0.6),
                (_, true) => (
                    Curve3::Nurbs(std::sync::Arc::new(curve.reversed())),
                    -0.6,
                    -0.25,
                ),
            };
            let moved: Vec<_> = side.iter().map(|&q| q + Vec3::unit_z() * off).collect();
            let second = Surface::Nurbs(std::sync::Arc::new(wall(&moved, down, from)));
            let ends = (carrier.eval(t0), carrier.eval(t1));
            let spec = EdgeSpec {
                start: 1,
                end: 2,
                carrier,
                t0,
                t1,
                reversed: false,
                curve: None,
            };
            let first = Surface::Nurbs(std::sync::Arc::new(first));
            let mut unread = Unread::of(7, file);
            iso_of_wall(&spec, (&first, &second), ends, false, &mut unread)
                .unwrap()
                .map(|chosen| {
                    let wall = match chosen.description {
                        Description::Iso { wall, .. } => wall,
                        other => panic!("an iso: {other:?}"),
                    };
                    // The wall's point at each end of the edge's image.
                    let (map, built) = (chosen.iso.unwrap(), chosen.carrier.unwrap());
                    let kind = matches!(built, Curve3::Line(_));
                    let (_, lo, hi) = params(7, built, ends, false, true, (tol, file)).unwrap();
                    let image = map.image(lo, hi);
                    let at = [lo, hi].map(|t| first.eval(image.eval(t).x, image.eval(t).y));
                    let gap = at[0].distance(ends.0).max(at[1].distance(ends.1));
                    (wall, kind, gap <= eps)
                })
        };
        for back in [false, true] {
            for (side, line) in [(&straight[..], true), (&bowed[..], false)] {
                for off in [0.0, 0.5 * eps] {
                    assert_eq!(
                        read(side, back, off, 0.0),
                        Some((Side::Plus, line, true)),
                        "back {back}, line {line}, {off} off"
                    );
                }
                for (off, from) in [(3.0 * eps, 0.0), (20.0 * eps, 0.0), (0.0, -0.5)] {
                    assert_eq!(read(side, back, off, from), None, "{off} off, from {from}");
                }
            }
            assert_eq!(read(&closed, back, 0.0, 0.0), None, "a closed side");
        }
    }

    /// **A vertex only unsupported roots fix refuses, never footed**
    /// (A4, m1): a vertex where a spline wall meets two cylinders, whose
    /// three fixing roots are the wall along the cylinders' carrier (a
    /// sine that is no number: the wall has no implicit form) and each
    /// cylinder along the other's spline section with the wall (a root
    /// the kernel solves for a plane only). Every construction asked says
    /// nothing, so the vertex refuses not-yet-supported, naming the root
    /// lane; it does not drop to the printed point's foot.
    #[test]
    fn a_vertex_only_unsupported_roots_fix_refuses_naming_the_root_lane() {
        let wall = {
            let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let control = vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(0.0, 0.0, 2.0),
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, 0.0, 2.0),
            ];
            Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
            ))
        };
        let cylinder = |origin: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, u_ref),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let face = |id: u64| FaceSpec {
            id,
            record: id + 100,
            sense: true,
            loops: Vec::new(),
        };
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let stated = [
            (10, wall),
            (11, cylinder(Point3::new(0.5, 1.0, 0.0), z, x)),
            (12, cylinder(Point3::new(0.0, 1.0, 1.0), x, y)),
        ];
        let faces = stated.iter().map(|&(id, _)| face(id)).collect();
        let surfaces = crate::entities::records_of(stated.into_iter().map(|(id, s)| (id + 100, s)));
        let p = Point3::new(0.5, 0.0, 1.0);
        let segment = |a: Point3<f64>, b: Point3<f64>| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(knots, vec![a, b], vec![1.0, 1.0]).unwrap(),
            ))
        };
        // Edge 1 on the cylinders, edges 2 and 3 on the wall and one
        // cylinder each, all from vertex 1 at `p`.
        let carriers = [
            (
                1,
                (1, 2),
                Curve3::line(p, geom::stated_direction(z)),
                (0.0, 1.0),
                Point3::new(0.5, 0.0, 2.0),
            ),
            (
                2,
                (0, 1),
                segment(p, Point3::new(0.5, 0.0, 2.0)),
                (0.0, 1.0),
                Point3::new(0.5, 0.0, 2.0),
            ),
            (
                3,
                (0, 2),
                segment(p, Point3::new(1.0, 0.0, 1.0)),
                (0.0, 1.0),
                Point3::new(1.0, 0.0, 1.0),
            ),
        ];
        let mut vertices = BTreeMap::from([(1, p)]);
        let mut edges = BTreeMap::new();
        let mut sides = BTreeMap::new();
        let mut chosen = BTreeMap::new();
        for (id, side, carrier, (t0, t1), far) in carriers {
            vertices.insert(id + 1, far);
            edges.insert(
                id,
                EdgeSpec {
                    start: 1,
                    end: id + 1,
                    carrier: carrier.clone(),
                    t0,
                    t1,
                    reversed: false,
                    curve: None,
                },
            );
            sides.insert(id, side);
            chosen.insert(id, Chosen::built(Description::Intersection, carrier));
        }
        let solid = SolidSpec {
            id: 1,
            faces,
            edges,
            vertices,
            surfaces,
            made: crate::origin::Made::default(),
        };
        let mut moves = Vec::new();
        let refused = build_vertices(
            &solid,
            &sides,
            &mut chosen,
            Tol::witness(),
            FileBand::test(1e-6),
            &mut moves,
        );
        match refused {
            Err(StepImportError::NotYetSupported {
                entity: BuiltEntity::Vertex,
                id: 1,
                lane,
                ..
            }) => assert_eq!(lane, ROOT_LANE, "the refusal names the root lane"),
            other => panic!("the vertex refuses not-yet-supported, never footed: {other:?}"),
        }
    }

    /// **A vertex along a fitted section that a third surface crosses at a
    /// small angle** is taken where the crossing is proved within ε of every
    /// surface around it. The section is the line of a wall and a cylinder,
    /// stood `off` them; the third surface is a cylinder it crosses at a sine
    /// of 0.05. One half an ε off is built, one 3 ε off refuses, and a printed
    /// point stated no closer than the two crossings stand refuses as the
    /// file's.
    ///
    /// Mutants: the crossing not proved on the surfaces; the crossing nearest
    /// the printed point taken where the file does not tell the two apart.
    #[test]
    fn a_vertex_on_a_fitted_section_is_proved_on_every_surface_around_it() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let bilinear = |corners: [Point3<f64>; 4]| {
            let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let net = geom::NurbsSurface::new(k(), k(), corners.to_vec(), vec![1.0; 4]);
            Surface::Nurbs(std::sync::Arc::new(net.unwrap()))
        };
        let cylinder = |origin, axis, u_ref| Surface::Cylinder {
            frame: geom::Frame::new(origin, axis, u_ref),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        };
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let half = 0.05_f64;
        let records = [
            bilinear([
                Point3::new(-1.0, 0.0, -1.0),
                Point3::new(-1.0, 0.0, 3.0),
                Point3::new(2.0, 0.0, -1.0),
                Point3::new(2.0, 0.0, 3.0),
            ]),
            cylinder(Point3::new(0.0, 0.6, 0.0), x, y),
            cylinder(Point3::new(0.5, (1.0 - half * half).sqrt(), 0.0), z, x),
        ];
        let at = Point3::new(0.5 + half, 0.0, 0.8);
        let vertex = |off: f64, file: FileBand| {
            let (a, b) = (Point3::new(0.2, off, 0.8), Point3::new(1.0, off, 0.8));
            let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let line = geom::NurbsCurve3::new(knots, vec![a, b], vec![1.0, 1.0]).unwrap();
            let carrier = Curve3::Nurbs(std::sync::Arc::new(line));
            let faces = (0..3).map(|k| FaceSpec {
                id: 10 + k,
                record: 20 + k,
                sense: true,
                loops: Vec::new(),
            });
            let stated = records.iter().cloned().zip(20..).map(|(s, id)| (id, s));
            let spec = EdgeSpec {
                start: 1,
                end: 2,
                carrier: carrier.clone(),
                t0: 0.0,
                t1: 1.0,
                reversed: false,
                curve: None,
            };
            let solid = SolidSpec {
                id: 1,
                faces: faces.collect(),
                edges: BTreeMap::from([(1, spec)]),
                vertices: BTreeMap::from([(1, at), (2, b)]),
                surfaces: crate::entities::records_of(stated),
                made: crate::origin::Made::default(),
            };
            let built = Chosen::built(Description::Intersection, carrier);
            let corner = Corner {
                solid: &solid,
                chosen: &BTreeMap::from([(1, built)]),
                edges: &[1],
                sides: &BTreeMap::from([(1, (0, 1))]),
                faces: &[0, 1, 2],
                id: 1,
                printed: at,
                file,
                band,
            };
            crossed(&corner)
        };
        // Coarse enough to place the printed point on a section 3 ε off it.
        let file = FileBand::test((100.0 * eps).max(1e-6));
        let built = vertex(0.5 * eps, file).unwrap().expect("a crossing");
        for surface in &records[1..] {
            let off = geom_brep::implicit_residual(surface, built).abs();
            assert!(off <= eps, "{off:e} off");
        }
        assert!(built.y.abs() <= eps && built.distance(at) < 40.0 * eps);
        let slid = vertex(3.0 * eps, file);
        assert!(
            matches!(slid, Err(StepImportError::NotYetSupported { lane, .. }) if lane == ROOT_LANE),
            "{slid:?}"
        );
        let coarse = vertex(0.0, FileBand::test(3.0 * half));
        assert!(
            matches!(coarse, Err(StepImportError::Interpretation { .. })),
            "{coarse:?}"
        );
    }

    /// An edge of [`one_corner`]: its carrier, its span and its two faces.
    type CornerEdge = (Curve3<f64>, (f64, f64), (usize, usize));

    /// What [`one_corner`] makes: the solid, its edges' faces, and what each
    /// edge is built as.
    type OneCorner = (
        SolidSpec,
        BTreeMap<u64, (usize, usize)>,
        BTreeMap<u64, Chosen>,
    );

    /// A solid of these surfaces, a face to each, whose edges `1..` start at
    /// vertex 1, printed at `at`, on these carriers over these spans, each
    /// between two of the faces: what [`Corner`] reads.
    fn one_corner(surfaces: &[Surface<f64>], at: Point3<f64>, edges: Vec<CornerEdge>) -> OneCorner {
        let faces = (0..surfaces.len() as u64).map(|k| FaceSpec {
            id: 10 + k,
            record: 20 + k,
            sense: true,
            loops: Vec::new(),
        });
        let mut solid = SolidSpec {
            id: 1,
            faces: faces.collect(),
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(1, at)]),
            surfaces: crate::entities::records_of((20..).zip(surfaces.iter().cloned())),
            made: crate::origin::Made::default(),
        };
        let (mut sides, mut chosen) = (BTreeMap::new(), BTreeMap::new());
        for (id, (carrier, (t0, t1), held)) in (1..).zip(edges) {
            solid.vertices.insert(1 + id, carrier.eval(t1));
            let spec = EdgeSpec {
                start: 1,
                end: 1 + id,
                carrier: carrier.clone(),
                t0,
                t1,
                reversed: false,
                curve: None,
            };
            solid.edges.insert(id, spec);
            sides.insert(id, held);
            chosen.insert(id, Chosen::built(Description::Intersection, carrier));
        }
        (solid, sides, chosen)
    }

    /// The straight spline from `a` to `b`.
    fn straight(a: Point3<f64>, b: Point3<f64>) -> Curve3<f64> {
        let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let line = geom::NurbsCurve3::new(knots, vec![a, b], vec![1.0, 1.0]).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(line))
    }

    fn cylinder(at: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(at, axis, u_ref),
            radius: geom::Radius::fixture(1.0, Tol::witness()),
        }
    }

    /// **A vertex's root is the same whatever order the file numbers its edges
    /// in**, where one of them crosses the third surface at almost no angle:
    /// two planes 5e-4 rad apart, cut by a cylinder, whose fitted section with
    /// the one stands half an ε off it and so crosses the other a thousand ε
    /// from the vertex. That root is within ε of every surface there, and the
    /// file agrees with it; the planes' own line places the vertex.
    ///
    /// Mutant: the first root the file agrees with taken.
    #[test]
    fn a_vertexs_root_is_the_same_whatever_order_its_edges_are_in() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let lean = 5e-4;
        let plane = |axis: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), axis, Vec3::unit_z()),
        };
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let surfaces = [
            plane(y),
            plane(Vec3::new(-lean, 1.0, 0.0).normalize()),
            cylinder(Point3::new(0.0, 0.0, -1.0), x, y),
        ];
        let off = 0.5 * eps;
        let section = (
            straight(Point3::new(-0.5, off, 0.0), Point3::new(0.5, off, 0.0)),
            (0.5, 1.0),
            (0, 2),
        );
        let line = Curve3::line(Point3::origin(), geom::stated_direction(z));
        let line = (line, (0.0, -1.0), (0, 1));
        let file = FileBand::test(4000.0 * eps);
        let roots = [vec![section.clone(), line.clone()], vec![line, section]].map(|edges| {
            let (solid, sides, chosen) = one_corner(&surfaces, Point3::origin(), edges);
            let corner = Corner {
                solid: &solid,
                chosen: &chosen,
                edges: &[1, 2],
                sides: &sides,
                faces: &[0, 1, 2],
                id: 1,
                printed: Point3::origin(),
                file,
                band,
            };
            let Ok(Rooted::At(root)) = rooted(&corner) else {
                panic!("the vertex has a root")
            };
            root
        });
        for root in roots {
            assert!(root.distance(Point3::origin()) <= eps, "{root:?}");
        }
    }

    /// **A root is sought from the printed point wherever the file's band lets
    /// it stand**: fifty ε off a section, in a file stated to a hundred, the
    /// point still places the search.
    ///
    /// Mutant: the point's foot on the carrier read at the run's band.
    #[test]
    fn a_point_printed_off_its_edge_still_places_the_root() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let plane = |axis: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), axis, u),
        };
        let surfaces = [plane(y, z), plane(z, x), plane(x, y)];
        let section = straight(Point3::new(-0.5, 0.0, 0.0), Point3::new(0.5, 0.0, 0.0));
        let printed = Point3::origin() + z * (50.0 * eps);
        let edges = vec![(section, (0.5, 1.0), (0, 1))];
        let (solid, sides, chosen) = one_corner(&surfaces, printed, edges);
        let corner = Corner {
            solid: &solid,
            chosen: &chosen,
            edges: &[1],
            sides: &sides,
            faces: &[0, 1, 2],
            id: 1,
            printed,
            file: FileBand::test(100.0 * eps),
            band,
        };
        let Ok(Rooted::At(root)) = rooted(&corner) else {
            panic!("the vertex has a root")
        };
        assert!(root.distance(Point3::origin()) <= eps, "{root:?}");
    }

    /// **Of a vertex's crossings, one along an exact carrier goes before one
    /// along a fitted section, and one the file agrees with before a nearer one
    /// it contradicts.** On a flat wall, a cylinder crosses the wall's section at
    /// a sine of 0.05: that section, half an ε off, crosses it ten ε along from
    /// the vertex, within ε of every surface there. A line, or a second section
    /// 0.8 ε off its plane, runs into the wall at the vertex.
    ///
    /// Mutants: the kinds of carrier read in the other order; the file's
    /// agreement not asked before the distance from the surfaces.
    #[test]
    fn a_crossing_is_chosen_by_its_carrier_and_by_the_file() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let eps = band.zero();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let half = 0.05_f64;
        let at = Point3::new(0.5 + half, 0.0, 0.8);
        let plane = |axis: Vec3<f64>, u: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(at, axis, u),
        };
        let surfaces = [
            flat(Point3::new(-1.0, 0.0, -1.0), x * 3.0, z * 4.0),
            cylinder(Point3::new(0.0, 0.6, 0.0), x, y),
            cylinder(Point3::new(0.5, (1.0 - half * half).sqrt(), 0.0), z, x),
            plane(Vec3::new(0.05, 0.0, 1.0).normalize(), y),
            plane(z, x),
        ];
        let off = 0.5 * eps;
        let slid = straight(Point3::new(0.2, off, 0.8), Point3::new(1.0, off, 0.8));
        let slid = (slid, ((at.x - 0.2) / 0.8, 1.0), (0, 1));
        let placed = |file: FileBand, into: Curve3<f64>, t: f64| {
            let edges = vec![slid.clone(), (into, (t, t + 0.4), (3, 4))];
            let (solid, sides, chosen) = one_corner(&surfaces, at, edges);
            let corner = Corner {
                solid: &solid,
                chosen: &chosen,
                edges: &[1, 2],
                sides: &sides,
                faces: &[0, 1, 2, 3, 4],
                id: 1,
                printed: at,
                file,
                band,
            };
            crossed(&corner).unwrap().expect("a crossing")
        };
        let line = Curve3::line(at, geom::stated_direction(y));
        let exact = placed(FileBand::test(100.0 * eps), line, 0.0);
        assert!(exact.distance(at) < 0.1 * eps, "{exact:?}");
        let up = z * (0.8 * eps);
        let second = straight(at + up - y * 0.5, at + up + y * 0.5);
        let agreed = placed(FileBand::test(2.0 * eps), second, 0.5);
        assert!(agreed.distance(at) < 2.0 * eps, "{agreed:?}");
    }

    /// **A crossing that is not read says so**: a section that runs 3 ε from
    /// a cylinder at its nearest neither touches it nor clears it, and that is
    /// the vertex's refusal, never that nothing crosses there.
    ///
    /// It is the refusal of a corner whose root the file contradicts too, and
    /// takes nothing from a root the file agrees with.
    ///
    /// Mutants: what a crossing's reading refused for dropped; the root the file
    /// contradicts answered in its place; the refusal taken over a root the file
    /// agrees with.
    #[test]
    fn a_crossing_not_read_is_the_vertexs_refusal() {
        let band = geom_core::Band::linear(Tol::witness()).unwrap();
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let at = Point3::new(0.5, 0.0, 0.8);
        let surfaces = [
            flat(Point3::new(-1.0, 0.0, -1.0), x * 3.0, z * 4.0),
            cylinder(Point3::new(0.0, 0.6, 0.0), x, y),
            cylinder(Point3::new(0.5, 1.0 + 3.0 * band.zero(), 0.0), z, x),
        ];
        let section = straight(Point3::new(0.0, 0.0, 0.8), Point3::new(1.0, 0.0, 0.8));
        let (solid, sides, chosen) = one_corner(&surfaces, at, vec![(section, (0.5, 1.0), (0, 1))]);
        let corner = Corner {
            solid: &solid,
            chosen: &chosen,
            edges: &[1],
            sides: &sides,
            faces: &[0, 1, 2],
            id: 1,
            printed: at,
            file: FileBand::test(band.zero()),
            band,
        };
        let far = at + x * (100.0 * band.zero());
        for refused in [crossed(&corner), root_or_crossing(&corner, far).map(Some)] {
            assert!(
                matches!(
                    refused,
                    Err(StepImportError::BuildEscalated { .. }
                        | StepImportError::NotYetSupported { .. })
                ),
                "{refused:?}"
            );
        }
        // Agreed with, and off the third surface by 3 ε.
        assert!(!corner.proves(at));
        assert!(root_or_crossing(&corner, at).unwrap().equals_exactly(at));
    }

    /// **A section is read at the file's band before the run's**: a drill's
    /// section with a narrow trough is two arcs 5e-3 apart. A file stated to
    /// less than that has its edge on one of them, and one stated to no better
    /// than 0.1 does not say which. A curve that
    /// leaves the arc by five of the file's ε is not its edge.
    ///
    /// Mutants: the section read at the run's band alone; the printed curve not
    /// held to the arc.
    #[test]
    fn a_section_the_file_does_not_tell_apart_refuses() {
        let k = |degree: usize| {
            let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
            KnotVector::clamped(knots, degree).unwrap()
        };
        let low = 400.0 * 0.0025 * 0.0025;
        let rows = [(-0.05, 1.0), (0.0, -1.0), (0.05, 1.0)];
        let control = [-0.5, 0.5].into_iter();
        let control = control.flat_map(|x| rows.map(|(y, z)| Point3::new(x, y, z - low)));
        let wall = Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(k(1), k(2), control.collect(), vec![1.0; 6]).unwrap(),
        ));
        let drill = cylinder(Point3::new(0.0, 0.0, -1.0), Vec3::unit_x(), Vec3::unit_y());
        let built = fitted_section(&wall, &drill, Point3::new(0.0, 0.0025, 0.0));
        let Curve3::Nurbs(n) = &built else {
            unreachable!("a fitted section")
        };
        let middle = geom::mid_param(n.domain().0, n.domain().1);
        let spec = moved_stretch(&built, middle, Vec3::unit_z() * 0.0);
        let eps_band = geom_core::Band::linear(Tol::witness()).unwrap();
        let read = |spec: &EdgeSpec, stated: f64| {
            let extent = geom_brep::LeverBounds::Exact(geom_core::Lever::curvature_radius(1.0));
            let mut unread = Unread::of(7, FileBand::test(stated));
            round_against_wall(spec, (&wall, &drill), extent, eps_band, &mut unread)
        };
        assert!(read(&spec, 1e-5).is_ok());
        assert!(read(&spec, 0.1).is_err());
        // On the arc at its middle, and running with it there.
        let points: Vec<_> = (-20..=20)
            .map(|k| {
                let x = f64::from(k) / 20.0;
                let t = geom::mid_param(spec.t0, spec.t1) + 0.5 * x * (spec.t1 - spec.t0);
                built.eval(t) + Vec3::unit_z() * (5e-5 * x * x)
            })
            .collect();
        let bent = geom::NurbsCurve3::interpolate(&points, 3).unwrap();
        let bent = EdgeSpec {
            t0: bent.domain().0,
            t1: bent.domain().1,
            carrier: Curve3::Nurbs(std::sync::Arc::new(bent)),
            ..spec.clone()
        };
        assert!(read(&bent, 1e-5).is_err());
    }

    /// **A root far along a graze gives way to the crossing the file agrees
    /// with**: where a flat side runs smoothly into a rounded corner, a drill's
    /// section with the corner touches the side's plane, so its fit, within ε
    /// of the corner, crosses that plane some √ε from the vertex. The edge the
    /// side and the corner share places the vertex. The numbers are a drilled
    /// loft's at ε 1e-9, whose root is 2.1e-5 m off; at another ε the fit is
    /// another, and its root may read as none.
    ///
    /// Mutant: a root that the file contradicts taken.
    #[test]
    fn a_root_at_a_graze_gives_way_to_the_edge_two_walls_touch_along() {
        let tol = Tol::witness();
        let p = |x: f64, y: f64, z: f64| Point3::new(x, y, z);
        let k = |degree: usize| {
            let knots = [vec![0.0; degree + 1], vec![1.0; degree + 1]].concat();
            KnotVector::clamped(knots, degree).unwrap()
        };
        let net = vec![
            p(0.2819564154973866, 0.5809800499817037, -0.35929167185314337),
            p(
                0.05746513830376487,
                0.6183790090449879,
                -0.40849683382170915,
            ),
            p(
                0.27721394946192657,
                0.6128312422206571,
                -0.39072430726380764,
            ),
            p(0.061356919948823196, 0.65263376256725, -0.4374185539772644),
            p(0.2940135308083125, 0.5848017620360509, -0.4216617006117763),
            p(0.07815650129520912, 0.624604282382644, -0.46835594732523306),
        ];
        let half = core::f64::consts::FRAC_1_SQRT_2;
        let along = geom::NurbsCurve3::new(k(1), vec![net[4], net[5]], vec![1.0; 2]).unwrap();
        let shared = Curve3::Nurbs(std::sync::Arc::new(along));
        let weights = vec![1.0, 1.0, half, half, 1.0, 1.0];
        let corner = geom::NurbsSurface::new(k(2), k(1), net, weights).unwrap();
        let corner = Surface::Nurbs(std::sync::Arc::new(corner));
        let v = |x: f64, y: f64, z: f64| Vec3::new(x, y, z);
        let drill = Surface::Cylinder {
            frame: geom::Frame::new(
                p(
                    -0.032814514357990876,
                    -0.22818723178775058,
                    -0.19081169660250144,
                ),
                v(0.24494445729209186, 0.9336725453204573, -0.2612619202193484),
                v(0.3017002491286172, -0.3294940361457226, -0.8946567161879084),
            ),
            radius: geom::Radius::fixture(0.021111415606057716, tol),
        };
        let side = Surface::Plane {
            frame: geom::Frame::new(
                p(
                    0.21130063798676113,
                    0.5626316895495214,
                    -0.49144483914245385,
                ),
                v(0.26613326474174404, 0.7818351050491437, -0.5638323810412942),
                v(
                    0.37332402991968733,
                    -0.6228773374356922,
                    -0.6874976299548584,
                ),
            ),
        };
        let at = p(0.18342438050168952, 0.605193624719979, -0.4455843733173948);
        let over = p(0.1826443204920326, 0.6116556751056896, -0.4041634510316054);
        let section = fitted_section(&corner, &drill, over);
        let start = |c: &Curve3<f64>| {
            let band = geom_core::Band::new(1e-6, 1e-5).unwrap();
            param_at(c, at, band).unwrap().expect("the vertex is on it")
        };
        let end = |c: &Curve3<f64>, p: Point3<f64>| {
            let Curve3::Nurbs(n) = c else {
                unreachable!("a spline")
            };
            n.project(p).best.unwrap().t
        };
        let edges = [
            (
                Description::Tangent,
                end(&shared, p(0.078, 0.625, -0.468)),
                shared,
                (0, 2),
            ),
            (
                Description::Intersection,
                end(&section, over),
                section,
                (1, 2),
            ),
        ];
        let mut solid = SolidSpec {
            id: 1,
            faces: (0..3)
                .map(|k| FaceSpec {
                    id: 10 + k,
                    record: 20 + k,
                    sense: true,
                    loops: Vec::new(),
                })
                .collect(),
            edges: BTreeMap::new(),
            vertices: BTreeMap::from([(1, at)]),
            surfaces: crate::entities::records_of([(20, side), (21, drill), (22, corner)]),
            made: crate::origin::Made::default(),
        };
        let (mut sides, mut chosen) = (BTreeMap::new(), BTreeMap::new());
        for (id, (description, t1, carrier, faces)) in (1..).zip(edges) {
            let spec = EdgeSpec {
                start: 1,
                end: 1 + id,
                carrier: carrier.clone(),
                t0: start(&carrier),
                t1,
                reversed: false,
                curve: None,
            };
            solid.vertices.insert(1 + id, carrier.eval(t1));
            solid.edges.insert(id, spec);
            sides.insert(id, faces);
            chosen.insert(id, Chosen::built(description, carrier));
        }
        let file = FileBand::test(tol.eps());
        let built = build_vertices(&solid, &sides, &mut chosen, tol, file, &mut Vec::new());
        let built = built.unwrap_or_else(|e| panic!("{}", e.render()))[&1];
        assert!(built.distance(at) <= tol.eps(), "{built:?}");
    }

    /// Two unit discs folded by `fold` along a chord `2w` long that each
    /// is cut back to: face 0 in the plane `z = 0`, face 1 in the plane
    /// turned `fold` about the chord, and edge 1, the chord. The faces'
    /// only vertices are the chord's two ends; each face runs a whole
    /// disc past them.
    fn folded_discs(fold: f64) -> SolidSpec {
        let w = 0.01_f64;
        let c0 = (1.0 - w * w).sqrt();
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let (low, high) = (Point3::new(c0, -w, 0.0), Point3::new(c0, w, 0.0));
        let phi = w.asin();
        let pi = core::f64::consts::PI;
        // The folded plane's normal, and its direction away from the chord.
        let n = Vec3::new(fold.sin(), 0.0, fold.cos());
        let away = Vec3::new(fold.cos(), 0.0, -fold.sin());
        let disc = |centre: Point3<f64>, axis: Vec3<f64>, u_ref: Vec3<f64>| {
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(centre, axis, u_ref),
                geom_core::Size::fixture(1.0),
            ))
        };
        let edges = [
            (
                1,
                (1, 2),
                Curve3::line(low, geom::stated_direction(y)),
                (0.0, 2.0 * w),
            ),
            (
                2,
                (2, 1),
                disc(Point3::origin(), z, x),
                (phi, 2.0 * pi - phi),
            ),
            (
                3,
                (1, 2),
                disc(Point3::new(c0, 0.0, 0.0) + away * c0, n, away),
                (phi - pi, pi - phi),
            ),
        ]
        .into_iter()
        .map(|(id, (start, end), carrier, (t0, t1))| {
            (
                id,
                EdgeSpec {
                    start,
                    end,
                    carrier,
                    t0,
                    t1,
                    reversed: false,
                    curve: None,
                },
            )
        })
        .collect();
        let face = |id: u64, arc: u64| FaceSpec {
            id,
            record: id,
            sense: true,
            loops: vec![crate::entities::LoopSpec {
                role: crate::entities::BoundRole::Outer,
                uses: [1, arc]
                    .into_iter()
                    .map(|edge| crate::entities::EdgeUse {
                        edge,
                        forward: true,
                    })
                    .collect(),
            }],
        };
        SolidSpec {
            id: 1,
            faces: vec![face(10, 2), face(11, 3)],
            edges,
            vertices: BTreeMap::from([(1, low), (2, high)]),
            surfaces: crate::entities::records_of([(10, z), (11, n)].map(|(id, normal)| {
                let frame = geom::Frame::new(Point3::new(c0, 0.0, 0.0), normal, y);
                (id, Surface::Plane { frame })
            })),
            made: crate::origin::Made::default(),
        }
    }

    /// **A crease between two faces is read over the faces' run, from
    /// below, not over their vertices.** Two unit discs folded along a
    /// 2 cm chord have the chord's ends for their only vertices, and
    /// stand `2 + 2c₀ ≈ 4` m across, rim to rim. Folded by `1e-5` they
    /// are `2e-5` apart at their far side, twenty times the file's
    /// `1e-6`: two planes, and the chord is their crease. Folded by
    /// `1e-7` they are one plane to the file over that run, and the
    /// refusal's gap is the fold over it: never more than the fold over
    /// the faces' true diameter, and most of it. Red against the
    /// vertices or the edge's own length for the reach (the `1e-5` fold
    /// then refuses as parallel planes), against one face's boundary for
    /// both (a gap of `2e-7`), and against the region's box diagonal, a
    /// bound from above, for the gap (`4.47e-7`) or for the decision.
    #[test]
    fn a_crease_is_read_over_its_faces_run() {
        let read = |fold: f64| {
            let solid = folded_discs(fold);
            choose(
                &solid,
                1,
                &solid.edges[&1],
                (0, 1),
                Tol::witness(),
                FileBand::test(1e-6),
            )
        };
        match read(1e-5) {
            Ok(Chosen {
                description: Description::Intersection,
                carrier: Some(Curve3::Line(line)),
                ..
            }) => assert!(
                line.dir.get().cross(Vec3::new(0.0, 1.0, 0.0)).norm() < 1e-12,
                "the crease runs along the chord: {line:?}"
            ),
            other => panic!(
                "two planes the faces' run tells apart meet in their crease: {:?}",
                other.map(|c| c.carrier)
            ),
        }
        // Folded by `4e-6` the discs' far rims stand `8e-6` off each
        // other's plane, undecided as one locus, and their planes still
        // cross definitely over the run: the edge decides, and builds.
        assert!(
            crate::one_record::undecided(&folded_discs(4e-6), (0, 1), FileBand::test(1e-6))
                .is_some(),
            "the discs are undecided as one locus"
        );
        assert!(
            matches!(
                read(4e-6),
                Ok(Chosen {
                    description: Description::Intersection,
                    ..
                })
            ),
            "a crease the faces' run decides is built"
        );
        // Printed a millimetre off that crease, the edge is told so, and
        // not that the two faces may be one.
        let mut off = folded_discs(4e-6);
        let edge = off.edges.get_mut(&1).unwrap();
        edge.carrier = match &edge.carrier {
            Curve3::Line(line) => Curve3::line(line.origin + Vec3::new(1e-3, 0.0, 0.0), line.dir),
            other => panic!("a chord: {other:?}"),
        };
        let refused = choose(
            &off,
            1,
            &off.edges[&1],
            (0, 1),
            Tol::witness(),
            FileBand::test(1e-6),
        )
        .map(|c| c.carrier);
        assert!(
            matches!(
                refused,
                Err(StepImportError::Interpretation {
                    refusal: crate::interpret::Refusal::EvidenceMiss {
                        reading: Reading::EdgeOnDescription,
                        ..
                    },
                    ..
                })
            ),
            "a printed curve off its crease keeps its own refusal: {refused:?}"
        );
        match read(1e-7) {
            Err(StepImportError::Interpretation {
                refusal: crate::interpret::Refusal::Touching { reading, gap, .. },
                ..
            }) => {
                assert_eq!(reading, Reading::PlanesCross);
                let across = 2.0 + 2.0 * (1.0 - 1e-4_f64).sqrt();
                assert!(
                    gap <= 1e-7 * across * (1.0 + 1e-9) && gap >= 1e-7 * 0.95 * across,
                    "the fold over the two discs' run, never past their {across} m: {gap:e}"
                );
            }
            other => panic!(
                "one plane to the file over the faces' run: {:?}",
                other.map(|c| c.carrier)
            ),
        }
        // Folded by `2.4e-7` the planes read one within the file's band
        // over the run from below (`9.6e-7`), where the region's box
        // diagonal would read them in the band (`1.07e-6`).
        assert!(
            matches!(
                read(2.4e-7),
                Err(StepImportError::Interpretation {
                    refusal: crate::interpret::Refusal::Touching { .. },
                    ..
                })
            ),
            "decided at the run from below"
        );
    }

    /// **A pair of faces with no region refuses naming the edge at
    /// fault**, whichever edge asked: with edge 2's interval unreadable,
    /// edge 1, whose own carrier and interval are sound, answers with
    /// edge 2's refusal. Red against the asking edge named.
    #[test]
    fn a_face_pair_with_no_region_names_the_edge_whose_carrier_does_not_read() {
        let mut solid = folded_discs(1e-5);
        solid.edges.get_mut(&2).unwrap().t0 = f64::NAN;
        let refused = choose(
            &solid,
            1,
            &solid.edges[&1],
            (0, 1),
            Tol::witness(),
            FileBand::test(1e-6),
        );
        assert!(
            matches!(refused, Err(StepImportError::Topology { id: 2, .. })),
            "{:?}",
            refused.map(|c| c.carrier)
        );
    }

    /// **A plane's cut of a spline wall is read over the faces' run from
    /// below.** The folded discs with the folded face's surface a
    /// bilinear wall in its plane, 30 m long past the chord: the faces'
    /// boundaries stand 4 m across and their region, which holds the
    /// wall's net, over 30. The wall's column crosses the plane at the
    /// fold, and the section's row is built on that crossing's definite
    /// sign: a fold of `1e-6` is `4e-6` over the boundaries' run, in the
    /// file's `1e-6` band, and refuses; a fold of `1e-5` builds the
    /// chord. Red against the section read from above (the `1e-6` fold
    /// reads `3.2e-5` over the region and builds).
    #[test]
    fn a_planes_cut_of_a_spline_wall_is_read_over_its_faces_run_from_below() {
        let read = |fold: f64| {
            let mut solid = folded_discs(fold);
            let c0 = (1.0 - 1e-4_f64).sqrt();
            let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
            let away = Vec3::new(fold.cos(), 0.0, -fold.sin());
            let mid = Point3::new(c0, 0.0, 0.0);
            let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            let control = vec![
                mid - y * 2.0 - away * 0.5,
                mid - y * 2.0 + away * 30.0,
                mid + y * 2.0 - away * 0.5,
                mid + y * 2.0 + away * 30.0,
            ];
            let wall = Surface::Nurbs(std::sync::Arc::new(
                geom::NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap(),
            ));
            let plane = Surface::Plane {
                frame: geom::Frame::new(mid, z, y),
            };
            solid.surfaces = crate::entities::records_of([(10, plane), (11, wall)]);
            let run = crate::reach::faces_run(&solid, &[0, 1]).unwrap();
            assert!(
                run.below().length() < 4.0 && run.above().length() > 30.0,
                "the bounds stand apart: {run:?}"
            );
            choose(
                &solid,
                1,
                &solid.edges[&1],
                (0, 1),
                Tol::witness(),
                FileBand::test(1e-6),
            )
        };
        assert!(
            matches!(
                read(1e-5),
                Ok(Chosen {
                    description: Description::Intersection,
                    carrier: Some(_),
                    ..
                })
            ),
            "a fold the boundaries' run tells from a graze builds the cut"
        );
        match read(1e-6) {
            Err(StepImportError::NotYetSupported { what, .. }) => assert!(
                what.contains("the spline-wall section refused"),
                "the crossing is in the file's band over the boundaries' run: {what}"
            ),
            other => panic!(
                "a crossing in the band over the run from below builds nothing: {:?}",
                other.map(|c| c.carrier)
            ),
        }
    }

    /// A closed solid whose lid is the folded pair: two unit cylinders
    /// about `z`, their axes `2c₀` apart so the walls cross along two
    /// rulings 2 cm apart, capped below by one plane and above by two,
    /// `z = 1` over the first lobe and a plane turned `fold` about the
    /// chord over the second. Faces: the two lids (0, 1), the floor (2),
    /// the two walls (3, 4). Edge 1 is the chord, the lids' crease, and
    /// its ends are the lids' only shared vertices.
    fn folded_lid(fold: f64) -> SolidSpec {
        let (w, h) = (0.01_f64, 1.0_f64);
        let c0 = (1.0 - w * w).sqrt();
        let (x, y, z) = (
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        );
        let cusp = |side: f64, height: f64| Point3::new(c0, side * w, height);
        let vertices = BTreeMap::from([
            (1, cusp(1.0, 0.0)),
            (2, cusp(-1.0, 0.0)),
            (3, cusp(1.0, h)),
            (4, cusp(-1.0, h)),
        ]);
        let phi = w.asin();
        let pi = core::f64::consts::PI;
        let second = Point3::new(2.0 * c0, 0.0, 0.0);
        // The folded lid's plane through the chord, and the ellipse the
        // second wall cuts it in.
        let n = Vec3::new(fold.sin(), 0.0, fold.cos());
        let away = Vec3::new(fold.cos(), 0.0, -fold.sin());
        let rim = |centre: Point3<f64>| {
            Curve3::Circle(geom::Circle::new(
                geom::Frame::new(centre, z, x),
                geom_core::Size::fixture(1.0),
            ))
        };
        let lid_rim = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(second + z * (h - c0 * fold.tan()), n, away),
            geom_core::Size::fixture(1.0 / fold.cos()),
            geom_core::Size::fixture(1.0),
        ));
        let (first_span, second_span) = ((phi, 2.0 * pi - phi), (phi - pi, pi - phi));
        let edges = [
            (
                1,
                (4, 3),
                Curve3::line(cusp(-1.0, h), geom::stated_direction(y)),
                (0.0, 2.0 * w),
            ),
            (2, (3, 4), rim(Point3::new(0.0, 0.0, h)), first_span),
            (3, (4, 3), lid_rim, second_span),
            (4, (1, 2), rim(Point3::origin()), first_span),
            (5, (2, 1), rim(second), second_span),
            (
                6,
                (1, 3),
                Curve3::line(cusp(1.0, 0.0), geom::stated_direction(z)),
                (0.0, h),
            ),
            (
                7,
                (2, 4),
                Curve3::line(cusp(-1.0, 0.0), geom::stated_direction(z)),
                (0.0, h),
            ),
        ]
        .into_iter()
        .map(|(id, (start, end), carrier, (t0, t1))| {
            (
                id,
                EdgeSpec {
                    start,
                    end,
                    carrier,
                    t0,
                    t1,
                    reversed: false,
                    curve: None,
                },
            )
        })
        .collect();
        let face = |id: u64, bound: &[(u64, bool)]| FaceSpec {
            id,
            record: id,
            sense: true,
            loops: vec![crate::entities::LoopSpec {
                role: crate::entities::BoundRole::Outer,
                uses: bound
                    .iter()
                    .map(|&(edge, forward)| crate::entities::EdgeUse { edge, forward })
                    .collect(),
            }],
        };
        let plane = |origin: Point3<f64>, normal: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(origin, normal, y),
        };
        let wall = |origin: Point3<f64>| Surface::Cylinder {
            frame: geom::Frame::new(origin, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        SolidSpec {
            id: 1,
            faces: vec![
                face(10, &[(2, true), (1, true)]),
                face(11, &[(3, true), (1, false)]),
                face(12, &[(4, false), (5, false)]),
                face(13, &[(4, true), (7, true), (2, false), (6, false)]),
                face(14, &[(5, true), (6, true), (3, false), (7, false)]),
            ],
            surfaces: crate::entities::records_of([
                (10, plane(Point3::new(c0, 0.0, h), z)),
                (11, plane(Point3::new(c0, 0.0, h), n)),
                (12, plane(Point3::origin(), -z)),
                (13, wall(Point3::origin())),
                (14, wall(second)),
            ]),
            edges,
            vertices,
            // The builder states every cell.
            made: crate::origin::Made::past(u64::MAX),
        }
    }

    /// **The folded lid imports whole.** Through the build, the
    /// assembly and the at-rest gate, a solid whose two lids fold `1e-2`
    /// along a 2 cm chord finishes as five faces and seven edges, read
    /// from a file whose ε is `1e-3`. The lids stand 4 cm apart at their
    /// far side, forty times that ε; over their vertices' reach, 2 cm,
    /// the fold reads `2e-4`, a fifth of it. So the built body's own
    /// readings, which lever the crease at its own extent, accept what
    /// the import read over the lids' 4 m run. Folded `1e-4` the lids
    /// are one plane to that file, and the crease refuses. Red against
    /// the lids' vertices or the chord's own length for the import's
    /// reach (the `1e-2` fold refuses as parallel planes).
    ///
    /// The fold and the file's ε are coarse so that the row holds at
    /// every run ε: certification reads the crease's crossing over the
    /// edge's own centimetre, which a finer fold leaves in a coarse
    /// run's band, and a finer fold's crease is too ill-conditioned to
    /// certify at a fine one.
    #[test]
    fn the_folded_lid_imports_whole_where_the_file_tells_its_lids_apart() {
        let tol = Tol::witness();
        let import = |fold: f64| {
            let record = crate::entities::SolidRecord {
                id: 1,
                outer: folded_lid(fold),
                voids: Vec::new(),
            };
            let file = geom_core::FileCoincidence::new(1e-3);
            crate::assemble::build_one_solid(&record, tol, file)
                .and_then(|built| crate::gate(built.body, Some(1), tol, file))
        };
        let done = import(1e-2).unwrap_or_else(|e| panic!("a 1e-2 fold: {e}"));
        assert_eq!((done.faces().count(), done.edges().count()), (5, 7));
        assert!(
            matches!(
                import(1e-4),
                Err(StepImportError::Interpretation {
                    id: 1,
                    refusal: crate::interpret::Refusal::Touching {
                        reading: Reading::PlanesCross,
                        ..
                    },
                    ..
                })
            ),
            "one plane to the file over the lids' run"
        );
    }

    /// **A wrap edge is the surface's own generator through the printed
    /// seam**: a cylinder's ruling at the printed azimuth (not its chart's
    /// `u = 0`), a slender cone's held in the session box and not at its
    /// apex 1,000 km off. Each round surface has two through a point, both on
    /// it, on either nappe of a cone. *Breaks if* the cone's ruling is stored at the apex.
    #[test]
    fn the_generators_through_a_point_lie_on_their_surface() {
        let cylinder = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(1.0, 2.0, 3.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        };
        let p = Point3::new(1.0, 4.0, 5.0);
        // Both isos of `surface` through `p`, each on it and through `p`.
        let isos = |surface: &Surface<f64>, p: Point3<f64>, near: f64| {
            let isos = generators_through(surface, p).map(|iso| iso.expect("both isos"));
            for iso in &isos {
                let miss = distance_to(iso, p, FileBand::test(1e-12)).upper;
                assert!(miss < near, "through the point: {miss:e} {iso:?}");
                for t in [0.3, 1.9, 4.4] {
                    let r = geom_brep::implicit_residual(surface, iso.eval(t)).abs();
                    assert!(r < near, "on the surface: {r:e} {iso:?}");
                }
            }
            isos
        };
        let [ruling, parallel] = isos(&cylinder, p, 1e-12);
        assert!(matches!(ruling, Curve3::Line(_)) && matches!(parallel, Curve3::Circle(_)));
        // A cone 10 m about its axis at the point, tapering 10 µm a metre:
        // its apex 1,000 km below, its ruling held in the box.
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, -1e6),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(1e-5),
        ));
        let p = Point3::new(0.0, 10.0, 0.0);
        let [ruling, parallel] = isos(&cone, p, 1e-8);
        let Curve3::Line(ruling) = ruling else {
            panic!("a cone's column is its ruling: {ruling:?}");
        };
        assert!(
            (ruling.origin - p).norm() < 1e-3,
            "held at its point nearest the origin, not at the apex: {ruling:?}"
        );
        assert!(matches!(parallel, Curve3::Circle(_)));
        // The mirror nappe's, below its apex.
        let steep = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 2.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(core::f64::consts::FRAC_PI_4),
        ));
        isos(&steep, Point3::new(0.6, 0.8, 1.0), 1e-12);
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let v: f64 = 0.7;
        let q = Point3::new(0.0, 3.0 + v.cos(), v.sin());
        isos(&torus, q, 1e-12);
        assert!(
            generators_through(&cylinder, Point3::new(1.0, 2.0, 9.0))
                .iter()
                .all(Option::is_none),
            "a point on the axis reads no azimuth"
        );
    }

    /// **A curved column matches by its own law, whatever the printed
    /// kind.** A quarter circle's column and its printed spline with the
    /// knots doubled (the same locus and sense, other bits) match, as the
    /// same locus printed as a circle does, and so does a longer spline
    /// trimmed to it; the arc the other way round the circle, and an edge
    /// that stops short of the column's end, are withheld.
    #[test]
    fn a_curved_column_matches_its_printed_spline_by_locus_not_by_kind() {
        use geom_core::spline::KnotVector;
        let file = FileBand::test(1e-5);
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let control = vec![
            Point3::new(1.0, 0.0, 0.0),
            Point3::new(1.0, 1.0, 0.0),
            Point3::new(0.0, 1.0, 0.0),
        ];
        let net = |knots: Vec<f64>, control: Vec<Point3<f64>>| {
            geom::NurbsCurve3::new(
                KnotVector::clamped(knots, 2).unwrap(),
                control,
                vec![1.0, w, 1.0],
            )
            .unwrap()
        };
        let column = net(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], control.clone());
        let reknotted = net(vec![0.0, 0.0, 0.0, 2.0, 2.0, 2.0], control.clone());
        let ends = (column.eval(0.0), column.eval(1.0));
        let edge = |carrier: Curve3<f64>, (t0, t1): (f64, f64)| EdgeSpec {
            start: 1,
            end: 2,
            carrier,
            t0,
            t1,
            reversed: false,
            curve: None,
        };
        let spline = edge(
            Curve3::Nurbs(std::sync::Arc::new(reknotted.clone())),
            (0.0, 2.0),
        );
        let circle = edge(
            Curve3::circle(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                geom_core::Size::fixture(1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (0.0, core::f64::consts::FRAC_PI_2),
        );
        assert!(
            matches!(
                column_match(&circle, &column, ends, &mut Unread::of(1, file)),
                Some(ColumnMatch::Column(_))
            ),
            "the printed circle matches"
        );
        assert!(
            matches!(
                column_match(&spline, &column, ends, &mut Unread::of(1, file)),
                Some(ColumnMatch::Column(_))
            ),
            "the re-knotted spline of the same locus matches"
        );
        let short = edge(
            Curve3::Nurbs(std::sync::Arc::new(reknotted.clone())),
            (0.0, 1.5),
        );
        assert!(
            column_match(
                &short,
                &column,
                (ends.0, reknotted.eval(1.5)),
                &mut Unread::of(1, file)
            )
            .is_none(),
            "an edge that stops short of the column's end is withheld"
        );
        // The half circle, the edge its first quarter alone.
        let half = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 2.0], 2).unwrap(),
            vec![
                control[0],
                control[1],
                control[2],
                Point3::new(-1.0, 1.0, 0.0),
                Point3::new(-1.0, 0.0, 0.0),
            ],
            vec![1.0, w, 1.0, w, 1.0],
        )
        .unwrap();
        let first = edge(Curve3::Nurbs(std::sync::Arc::new(half)), (0.0, 1.0));
        assert!(
            matches!(
                column_match(&first, &column, ends, &mut Unread::of(1, file)),
                Some(ColumnMatch::Column(_))
            ),
            "a spline trimmed inside its domain matches the column it covers"
        );
        // The three-quarter arc the long way round between the same ends,
        // as three rational quarters.
        let long = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 2.0, 2.0, 3.0, 3.0, 3.0], 2).unwrap(),
            vec![
                Point3::new(1.0, 0.0, 0.0),
                Point3::new(1.0, -1.0, 0.0),
                Point3::new(0.0, -1.0, 0.0),
                Point3::new(-1.0, -1.0, 0.0),
                Point3::new(-1.0, 0.0, 0.0),
                Point3::new(-1.0, 1.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            vec![1.0, w, 1.0, w, 1.0, w, 1.0],
        )
        .unwrap();
        let complement = edge(Curve3::Nurbs(std::sync::Arc::new(long)), (0.0, 3.0));
        assert!(
            column_match(&complement, &column, ends, &mut Unread::of(1, file)).is_none(),
            "the arc the column does not cover is withheld"
        );
    }

    /// **A column's own bow is in the gap**: a printed line exactly on
    /// the segment between a bowed column's ends stands off the column by
    /// half its middle control's offset, and the gap holds it.
    #[test]
    fn a_line_on_a_bowed_columns_segment_reads_the_bow() {
        use geom_core::spline::KnotVector;
        let bow = 1e-3;
        let column = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(bow, 0.0, 0.3),
                Point3::new(0.0, 0.0, 1.0),
            ],
            vec![1.0; 3],
        )
        .unwrap();
        let a = Point3::new(0.0, 0.0, 0.0);
        let line = EdgeSpec {
            start: 1,
            end: 2,
            carrier: Curve3::line(a, geom_core::UnitVec3::exact_z()),
            t0: 0.0,
            t1: 1.0,
            reversed: false,
            curve: None,
        };
        let column = Curve3::Nurbs(std::sync::Arc::new(column));
        let at = |eps: f64| printed_on(&line, &column, FileBand::test(eps));
        let truth = bow / 2.0;
        let inside = at(1e-3);
        assert!(
            inside.sup >= truth && inside.sup <= truth + 1e-3 / 8.0,
            "the bow, bounded: {inside:?} for {truth:e}"
        );
        let past = at(1e-9);
        assert!(
            past.proved > 1e-9 && past.proved <= truth && past.sup >= truth,
            "the bow, proved: {past:?} for {truth:e}"
        );
    }

    /// **`rooted` levers a vertex's root on the chosen carrier, over the
    /// printed edge's span of it ([`span_on`]), not on the printed edge.**
    /// Vertex 1 at the origin ends edge 1, whose chosen carrier is a line
    /// meeting the floor `z = 0` at the sine `0.8·10⁻⁹` there, held by two
    /// planes through it; its printed curve, a quadratic spline to the
    /// line's point at 1, bulges `1.5` off the line. Read on the line over
    /// `[0, 1]`, the floor's root at the vertex reaches 1 and grazes under
    /// `(10⁻⁹, 10⁻⁸)`: the floor does not fix the vertex. Read on the
    /// printed spline, which reaches past `1.5` from the vertex, the sine
    /// reads in band and the vertex escalates. This shows the lever, not a
    /// valid file admitted: a printed edge `1.5` off the carrier its faces
    /// hold is no valid file, and a valid one's printed edge stands within
    /// tolerance of it.
    #[test]
    fn a_vertex_is_rooted_on_the_chosen_carrier_over_the_printed_edges_span() {
        let s = 0.8e-9_f64;
        let dir = Vec3::new((1.0 - s * s).sqrt(), 0.0, s);
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::along(dir),
        });
        let printed = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![Point3::origin(), Point3::new(0.5, 3.0, 0.0), line.eval(1.0)],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let plane = |axis: Vec3<f64>| Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), axis, dir),
        };
        let face = |id: u64| FaceSpec {
            id,
            record: id + 100,
            sense: true,
            loops: Vec::new(),
        };
        let stated = [
            (10, plane(Vec3::new(0.0, 1.0, 0.0))),
            (11, plane(Vec3::new(-s, 1.0, dir.x) / 2.0_f64.sqrt())),
            (12, plane(Vec3::unit_z())),
        ];
        let solid = SolidSpec {
            id: 1,
            faces: stated.iter().map(|&(id, _)| face(id)).collect(),
            edges: BTreeMap::from([(
                1,
                EdgeSpec {
                    start: 1,
                    end: 2,
                    carrier: printed,
                    t0: 0.0,
                    t1: 1.0,
                    reversed: false,
                    curve: None,
                },
            )]),
            vertices: BTreeMap::from([(1, Point3::origin()), (2, line.eval(1.0))]),
            surfaces: crate::entities::records_of(stated.into_iter().map(|(id, s)| (id + 100, s))),
            made: crate::origin::Made::default(),
        };
        let sides = BTreeMap::from([(1, (0, 1))]);
        let chosen = BTreeMap::from([(1, Chosen::built(Description::Intersection, line))]);
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let corner = Corner {
            solid: &solid,
            sides: &sides,
            chosen: &chosen,
            edges: &[1],
            faces: &[0, 1, 2],
            id: 1,
            printed: Point3::origin(),
            file: FileBand::test(1e-9),
            band,
        };
        let got = rooted(&corner);
        assert!(
            matches!(got, Ok(Rooted::Unfixed)),
            "levered on the line over [0, 1], the floor grazes and does not fix the vertex"
        );
    }

    /// **A vertex's root is levered at the reach of the carrier its sine
    /// is read on, not the printed edge's.** As the row above, at
    /// [`root_on`] with each region handed in. The chosen carrier is a line
    /// meeting `z = 0` at the sine `0.8·10⁻⁹` at its origin; the printed
    /// edge is a quadratic spline between the line's points at `±1` that
    /// bulges `1.5` off it. The edge read on the line is `[−1, 1]`
    /// ([`span_on`]), whose reach from the root is 1: the graze reads Zero
    /// under `(10⁻⁹, 10⁻⁸)` and is served. The printed spline reaches
    /// `1.5` from the root (its middle), where the same sine reads in band.
    /// Like the row above, it shows the lever, not a valid file admitted.
    #[test]
    fn a_vertex_root_is_levered_on_the_carrier_its_sine_is_read_on() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let s = 0.8e-9_f64;
        let line = Curve3::Line(geom::Line {
            origin: Point3::origin(),
            dir: geom_core::UnitVec3::along(Vec3::new((1.0 - s * s).sqrt(), 0.0, s)),
        });
        let printed = Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                vec![line.eval(-1.0), Point3::new(0.0, 3.0, 0.0), line.eval(1.0)],
                vec![1.0; 3],
            )
            .unwrap(),
        ));
        let spec = EdgeSpec {
            start: 1,
            end: 2,
            carrier: printed.clone(),
            t0: 0.0,
            t1: 1.0,
            reversed: false,
            curve: None,
        };
        let span = span_on(&line, &spec, band).unwrap().unwrap();
        assert!(
            (span.0 + 1.0).abs() < 1e-9 && (span.1 - 1.0).abs() < 1e-9,
            "the edge read on the line: {span:?}"
        );
        let floor = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let on_line = root_on(&floor, &line, Point3::origin(), (&line, span), (band, band));
        assert!(
            matches!(
                on_line,
                Ok(Err(Unrooted::Verdict(topo::CornerVerdict::Graze { .. })))
            ),
            "levered on the line, a graze: {on_line:?}"
        );
        let on_printed = root_on(
            &floor,
            &line,
            Point3::origin(),
            (&printed, (0.0, 1.0)),
            (band, band),
        );
        assert!(
            on_printed.is_err(),
            "levered on the printed spline, in band: {on_printed:?}"
        );
    }
}
