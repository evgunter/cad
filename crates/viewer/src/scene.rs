//! What the viewport draws: an evaluated document's product,
//! tessellated at a display tolerance.
//!
//! The whole path runs through the public authoring doors, in the
//! order an outside consumer would write it — author a `Doc`, hand it
//! to `evaluate`, gather the product, tessellate — because a viewport
//! fed by a hand-built mesh would be evidence about the viewport and
//! not about the library (`memories/demo-purpose.md`).
//!
//! # δ, and only δ
//!
//! [`DisplayTolerance`] is the fidelity lever: it is `mesh`'s chordal
//! δ, a per-call display parameter saying how far triangles may sag
//! from the exact surfaces. The kernel tolerance ε — what the model
//! *is* — never appears as a knob here. Coarsening the view is a
//! change of picture, never a change of model.
//!
//! # Flat shading, and why the mesh is expanded
//!
//! Each triangle gets its own three vertices carrying the triangle's
//! own geometric normal. That is deliberate rather than lazy: a
//! smoothed normal would blur the tessellation's real chordal error
//! into something prettier than the model, and the facets are exactly
//! what a δ reading should let you see.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::AuthoredNode;
use std::collections::BTreeSet;

use bvh::Aabb;
use pncad::document::{
    CancelToken, Dimension, Doc, DocEdit, EvalOptions, Formula, Frame, HeldNodes, LoopProgram,
    Node, Operand, ProductError, ProfileProgram, RecipeNodeId, Said, Speaker, apply, evaluate,
    held_by, product,
};
use pncad::geom_core::{Affine3, Point3, Tol, Vec3};
use pncad::mesh::{Mesh, TessellateError, tessellate};
use pncad::quantity::LengthUnit;
use pncad::topo::AtRestBody;

use crate::narrowing::Narrow;

/// Millimetres per world unit: the factor of the FINEST length row of
/// the closed unit table, which is the bound [`DisplayTolerance::new`]
/// holds a δ to.
///
/// **The finest row is the one that matters.** A δ is read in the
/// working notation ([`DisplayTolerance::render_in`]), and writing a
/// canonical length in a unit divides it by that unit's factor — a
/// multiplication UP by up to three decades, and most for `mm`. A δ
/// whose millimetre value is an `f64` therefore has a value in every
/// length row of the table, so the door that checks this one product
/// makes the render total in every notation a person can pick.
/// `display_budget.rs`'s `millimetres_are_the_finest_length_row`
/// reads that claim off the table, and its
/// `the_door_refuses_a_delta_whose_millimetre_value_is_not_one`
/// measures the bound against its own literals rather than this
/// constant.
pub const MM_PER_METRE: f64 = 1.0e3;

/// The chordal display tolerance δ: how far the drawn triangles may
/// sag from the exact surfaces.
///
/// A newtype rather than a bare `f64` so a caller cannot pass a
/// kernel ε where a display δ belongs. Finite and strictly positive
/// by construction, which is also `mesh::tessellate`'s own condition.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct DisplayTolerance(f64);

impl DisplayTolerance {
    /// A display tolerance, refused unless it is a finite, strictly
    /// positive length whose millimetre value is a finite number too.
    ///
    /// **Two conditions, and they answer different questions.** The
    /// first is `mesh::tessellate`'s `InvalidChordalTolerance` —
    /// `chordal.is_finite() && chordal > 0.0` — hoisted so a caller
    /// meets it once at construction rather than at every call. The
    /// second is this crate's own: a δ whose millimetre value is not an
    /// `f64` has no reading in the finest length notation a person can
    /// pick ([`MM_PER_METRE`]), and a render in it would be `inf` — not
    /// a δ this door accepts, and infinitely far from the value. No
    /// text repairs that, because the millimetre value does not exist;
    /// the door is the only place the render's domain can be made
    /// total, and [`SceneError::DisplayToleranceOverflowsMillimetres`]
    /// is what it says instead.
    ///
    /// **The bound takes nothing a person could have typed in
    /// millimetres.** The δ field commits its number times the working
    /// unit's factor (`crate::pane::view`'s `delta_field`), so the
    /// coarsest δ it can name in `mm` is `f64::MAX * 1.0e-3` — exactly
    /// the coarsest δ whose millimetre product is finite.
    /// `the_door_refuses_a_delta_whose_millimetre_value_is_not_one`
    /// measures that the two coincide rather than restating it. A
    /// coarser notation can type a δ past it, and the door refuses
    /// that typed.
    ///
    /// **What it does NOT foreclose**, stated because the first
    /// version of this sentence implied it did: a δ that is a valid
    /// length but too fine for a *particular* body still refuses
    /// downstream, typed, as
    /// [`SceneError::NotTessellated`] — `f64::MIN_POSITIVE` is
    /// accepted here and produces `ResolutionOverflow` at
    /// tessellation. That residual is body-dependent (it is a function
    /// of δ against the body's own extent and curvature), so this
    /// door, which sees no body, cannot answer it. Answering it here
    /// would mean re-deriving the tessellator's sizing rule in a
    /// second place — a second opinion about another crate's refusal,
    /// which is worse than a narrower door with an honest doc.
    ///
    /// # Errors
    ///
    /// [`SceneError::InvalidDisplayTolerance`] for a δ that is not a
    /// finite, strictly positive length;
    /// [`SceneError::DisplayToleranceOverflowsMillimetres`] for one
    /// that is, but whose millimetre value is not.
    pub fn new(delta: f64) -> Result<Self, SceneError> {
        Self::typed(delta, pncad::quantity::M)
    }

    /// The δ a person typed: `written` in `unit`, judged at
    /// [`DisplayTolerance::new`]'s door, whose refusal then names
    /// `written` in `unit` — the number and the unit the field showed —
    /// rather than the world-unit value it converts to.
    ///
    /// # Errors
    ///
    /// As [`DisplayTolerance::new`], on `written` converted to world
    /// units.
    pub fn typed(written: f64, unit: LengthUnit) -> Result<Self, SceneError> {
        let delta = crate::props::from_written(written, unit.def());
        if !delta.is_finite() || delta <= 0.0 {
            return Err(SceneError::InvalidDisplayTolerance {
                delta: written,
                unit,
            });
        }
        if !(delta * MM_PER_METRE).is_finite() {
            return Err(SceneError::DisplayToleranceOverflowsMillimetres {
                delta: written,
                unit,
            });
        }
        Ok(Self(delta))
    }

    /// The value, in world units.
    pub fn get(self) -> f64 {
        self.0
    }

    /// This δ written in `unit`, as the number a person reads — the
    /// working notation's, so δ reads in the unit every other value
    /// nobody wrote reads in.
    ///
    /// **The δ-facing door onto [`crate::readout::computed_number`]**:
    /// δ told as a computed length in `unit`, on the grid (four
    /// figures, and a tenth of ε as a length). This type does not
    /// remember whether its δ was typed or chosen by the triangle
    /// budget, so it is told as the latter.
    ///
    /// **No δ renders as `0.000`**: the grid has no floor
    /// (`no_delta_renders_as_a_number_a_delta_cannot_be`). It is a
    /// sentence's, never the δ field's ([`Self::field_text_in`]).
    pub fn render_in(self, unit: LengthUnit) -> String {
        let unit = unit.def();
        crate::readout::computed_number(self.0, unit)
    }

    /// **This δ as the δ field shows it, and so the text its edit
    /// opens on**: its exact spelling in `unit`, positional at every
    /// magnitude (`crate::props::FieldNumber::text`), so the default
    /// δ reads `0.00005` in metres and a digit typed after it lands in
    /// the number.
    pub fn field_text_in(self, unit: LengthUnit) -> String {
        match crate::props::shown_value(Some(unit.def()), self.0) {
            Ok(number) => number.seed(),
            Err(unit) => unreachable!(
                "δ = {:e} m has no {} number, yet `DisplayTolerance::new` admits only \
                 a positive δ whose millimetres are finite, and no length unit is finer",
                self.0,
                unit.symbol()
            ),
        }
    }

    /// This tolerance scaled by `factor` — the coarsen/refine step the
    /// chrome offers.
    ///
    /// # Errors
    ///
    /// As [`DisplayTolerance::new`], on the product — including its
    /// millimetre bound, so a coarsening of a δ already within a factor
    /// of the coarsest refuses rather than producing one no reading
    /// names.
    pub fn scaled(self, factor: f64) -> Result<Self, SceneError> {
        Self::new(self.0 * factor)
    }
}

/// A refusal on the way from a document to a drawable scene (closed
/// enum, D4 ¶3).
#[derive(Debug)]
pub enum SceneError {
    /// δ was not a finite, strictly positive length.
    InvalidDisplayTolerance {
        /// The offending value, in `unit`.
        delta: f64,
        /// The unit `delta` was written in.
        unit: LengthUnit,
    },
    /// δ was a length, but so coarse that its millimetre value is not
    /// an `f64` — so nothing this crate could write would name it.
    ///
    /// Its own arm because it is a different fact from
    /// [`SceneError::InvalidDisplayTolerance`]: this δ IS finite and
    /// strictly positive, and `mesh::tessellate` would take it. What
    /// refuses it is the reading rather than the tessellation — the δ a
    /// person sees and types is in the working notation
    /// ([`DisplayTolerance::render_in`]), and past `f64::MAX` divided by
    /// [`MM_PER_METRE`] there is no value to show in its finest unit.
    DisplayToleranceOverflowsMillimetres {
        /// The offending value, in `unit`.
        delta: f64,
        /// The unit `delta` was written in.
        unit: LengthUnit,
    },
    /// The document's world placements did not gather into a product body, for
    /// any of the gather's reasons (`ProductErrorKind::means_no_body`
    /// says which of them is an absence rather than a fault), beside
    /// the nodes its sentence names as the gathered document held them
    /// ([`held_by`]). Boxed so the refusal stays a small `Err`.
    NoProduct(Box<ProductError>, HeldNodes),
    /// The document's evaluation stopped before it finished, so there is
    /// nothing to gather.
    Stopped(pncad::document::Stopped),
    /// The body did not tessellate at this δ.
    NotTessellated(TessellateError),
    /// The tessellation was empty — nothing to look at.
    EmptyMesh,
    /// A part offered its patches' ids, but not one per patch.
    ///
    /// A part either carries no ids at all (nothing in it is
    /// pickable) or one per patch. A short or long list is a caller
    /// whose id assignment and whose tessellation disagree, and
    /// drawing it would put ids on the wrong triangles — the silent
    /// wrong answer the whole id mapping exists to make impossible.
    MispairedIds {
        /// How many ids were offered.
        ids: usize,
        /// How many patches the part has.
        patches: usize,
    },
    /// A face patch named a vertex index outside the mesh's shared
    /// position table.
    ///
    /// Its own arm because it is a **broken mesh**, not a display
    /// outcome: `EmptyMesh` says "this body drew nothing", which a
    /// caller might reasonably show as an empty viewport, while this
    /// says the tessellator's two halves disagree and nothing about
    /// the scene can be trusted. One arm for both made the code's own
    /// comment ("a broken mesh, not a display choice") a correction of
    /// the arm it was returning.
    BrokenPatchIndex {
        /// The out-of-range index.
        index: u32,
        /// How many positions the table actually holds.
        positions: usize,
    },
    /// A tessellated corner does not narrow to the `f32` a GPU
    /// position buffer holds ([`crate::narrowing::Narrow`]).
    ///
    /// **Every coordinate here is an ordinary finite `f64`** — that is
    /// the whole of the arm. `f32::MAX` is about `3.40e38`, so a body
    /// a few dozen orders of magnitude out tessellates cleanly, passes
    /// every finiteness guard above, and reaches the seam as a number
    /// whose narrowing is an infinity. Refused whole for
    /// [`SceneError::BrokenPatchIndex`]'s reason: a solid drawn
    /// without one of its triangles is a lie about the solid, and the
    /// alternative is an infinity in a vertex buffer, which poisons
    /// the shading of everything the rasterizer blends it with.
    UndrawablePosition {
        /// The offending corner, in world units.
        position: [f64; 3],
    },
}

impl SceneError {
    /// The payload-carrying arms forward to their payload's own text —
    /// [`ProductError`]'s `Display` and `mesh`'s `TessellateError` read
    /// at `at` — each naming its own failure, which this layer does not
    /// restate.
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<pncad::geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::InvalidDisplayTolerance { delta, unit } => write!(
                f,
                "{delta} {} is not a finite, strictly positive display tolerance",
                unit.symbol()
            ),
            // Scientific, and not the plain `Display` the arm above
            // uses: every value that reaches this arm is within three
            // decades of `f64::MAX`, so `{delta}` is three hundred
            // digits of decimal expansion — a sentence nobody can read,
            // about a number nobody can read.
            Self::DisplayToleranceOverflowsMillimetres { delta, unit } => write!(
                f,
                "{delta:e} {} is past the coarsest display tolerance this viewer can read: \
                 its value in millimetres is not a finite number",
                unit.symbol()
            ),
            Self::NoProduct(error, held) => {
                write!(
                    f,
                    "{}",
                    crate::nodes::said(&Said(error.as_ref(), Speaker::held(held)).sentence())
                )
            }
            Self::Stopped(stopped) => write!(f, "the document did not evaluate: {stopped}"),
            Self::NotTessellated(error) => {
                write!(
                    f,
                    "the body did not tessellate at this display tolerance: {}",
                    pncad::geom_brep::recourse::read_at(error, at)
                )
            }
            Self::EmptyMesh => {
                f.write_str("the tessellation drew nothing — there is no picture to show")
            }
            Self::MispairedIds { ids, patches } => write!(
                f,
                "a part offered {ids} patch ids for {patches} patches; a part carries \
                 either no ids at all or exactly one per patch"
            ),
            Self::BrokenPatchIndex { index, positions } => write!(
                f,
                "a face patch names vertex {index}, but the mesh's shared position \
                 table holds only {positions} positions"
            ),
            // Scientific, for `DisplayToleranceOverflowsMillimetres`'s
            // reason: every coordinate that reaches this arm is large
            // enough that its plain decimal expansion is unreadable.
            Self::UndrawablePosition { position } => write!(
                f,
                "a tessellated corner is past the largest coordinate this viewer can \
                 draw: [{:e}, {:e}, {:e}] does not narrow to a finite f32",
                position[0], position[1], position[2]
            ),
        }
    }
}

pncad::geom_brep::ended_by_write!(SceneError);

impl core::error::Error for SceneError {}

/// A drawable scene: triangles with flat normals, plus what they came
/// from.
///
/// The buffers are `f32` because that is what a GPU consumes; every
/// decision above them was taken at `f64` (D2's precision boundary
/// sits at the display seam, not inside it).
///
/// **Non-indexed geometry.** Every triangle emits its own three
/// corners carrying its own face normal, so no corner is ever shared
/// and there is no permutation for a draw to go through: a pass over
/// this scene draws [`SceneMesh::positions`]`.len()` vertices in the
/// order they were emitted. A welded build — shared corners, normals
/// averaged across the triangles that meet at one — would be a
/// different walk producing different corners, and it is that walk
/// which would mint the index buffer such a scene needs.
#[derive(Clone, Debug)]
pub struct SceneMesh {
    /// One entry per triangle corner: three per triangle, never
    /// shared (see the flat-shading note in the module docs).
    positions: Vec<[f32; 3]>,
    /// The owning triangle's outward unit normal, repeated per
    /// corner.
    normals: Vec<[f32; 3]>,
    /// The id of the patch each corner belongs to, parallel to
    /// [`SceneMesh::positions`]. `IdMap::NOTHING` for a corner drawn
    /// from a part that carries no ids.
    ///
    /// It is a per-corner attribute rather than a per-draw uniform
    /// because the whole picture is one draw call and the id has to
    /// vary within it — the id-buffer pass writes this straight out,
    /// and the shaded pass compares it against the highlight.
    ids: Vec<u32>,
    /// Per-corner display flags, parallel to [`SceneMesh::positions`]:
    /// [`SceneMesh::FLAG_PROBE`] for a corner drawn from a free-moved
    /// part, [`SceneMesh::FLAG_OUTSIDE`] for one of a body outside the
    /// product, [`SceneMesh::FLAG_STAND_IN`] for one of a stand-in,
    /// [`SceneMesh::FLAG_FOCUS`] for one of a focused patch,
    /// [`SceneMesh::FLAG_SITE`] for one a failure's site names,
    /// [`SceneMesh::FLAG_FADED`] for one of a body from before.
    ///
    /// **This is the G3 visual-distinctness requirement as a value.**
    /// A probed placement must be distinguishable from a mated or
    /// authored one — an honesty rule, not a styling choice — so the
    /// distinction is carried in the scene the shader consumes, where a
    /// headless row can assert its presence, rather than decided at
    /// paint time where nothing can.
    flags: Vec<u32>,
    stats: SceneStats,
}

/// **`outer` after `inner`**, either of which may be the identity
/// (`None`): the one composition of the picture's display maps.
pub fn composed(outer: Option<Affine3<f64>>, inner: Option<Affine3<f64>>) -> Option<Affine3<f64>> {
    match (outer, inner) {
        (None, inner) => inner,
        (Some(outer), None) => Some(outer),
        (Some(outer), Some(inner)) => Some(outer * inner),
    }
}

/// One piece of the drawn picture: a tessellation, and the id its
/// patches are drawn under.
///
/// `ids` is either empty — nothing in this part is pickable, which is
/// the gathered product's case, whose patches belong to the aggregate
/// and to no node — or exactly one id per patch of `mesh`, in patch
/// order.
#[derive(Clone, Copy, Debug)]
pub struct ScenePart<'a> {
    /// The tessellation to draw.
    pub mesh: &'a Mesh,
    /// The id of each patch, or empty for an unpickable part.
    pub ids: &'a [u32],
    /// The free-move PROBE this part is drawn under, if any: a display
    /// frame composed over the tessellated placement (applied to the
    /// positions at build, in `f64`, before the `f32` cast), and — by
    /// its very presence — the G3 distinctness marker: every corner of
    /// a probed part carries [`SceneMesh::FLAG_PROBE`]. One field for
    /// both facts, so a part cannot be displaced without being marked
    /// or marked without being displaced.
    pub probe: Option<Frame>,
    /// **The body's frame in its space**, where it is not the identity:
    /// what [`pncad::document::in_space`] answers for the part's body,
    /// or for a copy the placement editor previews, where its draft
    /// stands it (`crate::display::PreviewedPlacement`); applied to the
    /// positions at build, in `f64`, beneath the probe.
    pub placed: Option<Affine3<f64>>,
    /// Whether the part is a body the product slot does not reach: its
    /// every corner carries [`SceneMesh::FLAG_OUTSIDE`].
    pub outside: bool,
    /// Whether the part is a stand-in (`crate::world::Picture::stands_in_for`):
    /// its every corner carries [`SceneMesh::FLAG_STAND_IN`], and not
    /// [`SceneMesh::FLAG_OUTSIDE`] whatever [`ScenePart::outside`] says.
    pub stand_in: bool,
    /// Whether the part is a body from before the document as it stands
    /// ([`crate::pickindex::PickIndex::held`]) and is drawn so: its every
    /// corner carries [`SceneMesh::FLAG_FADED`].
    pub faded: bool,
}

impl<'a> ScenePart<'a> {
    /// A part drawn where its tessellation puts it, unprobed.
    pub fn plain(mesh: &'a Mesh, ids: &'a [u32]) -> Self {
        Self {
            mesh,
            ids,
            probe: None,
            placed: None,
            outside: false,
            stand_in: false,
            faded: false,
        }
    }
}

/// What a scene cost, for the chrome to show.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneStats {
    /// Faces in the tessellated body.
    pub faces: usize,
    /// Triangles drawn.
    pub triangles: usize,
    /// The δ this scene was built at.
    pub display_delta: f64,
    /// How many drawn parts are free-move probes (drawn displaced and
    /// marked distinct). The scene-level summary of the per-corner
    /// [`SceneMesh::flags`].
    pub probe_parts: usize,
    /// How many drawn PATCHES carry [`SceneMesh::FLAG_FOCUS`] — the
    /// same kind of scene-level summary, for the marking the side
    /// panel's selection drives. It is the number a headless row
    /// asserts on: "selecting this feature marks these many faces" is
    /// checkable, and the colour it is drawn in is not.
    pub focus_patches: usize,
}

impl SceneMesh {
    /// The per-corner flag marking a free-move probe's corners.
    pub const FLAG_PROBE: u32 = 1;

    /// The per-corner flag marking the corners of what the side panel
    /// is currently showing (`crate::marks::focus`).
    ///
    /// A second BIT rather than a second field: the two facts are
    /// independent — a probed part can be the selected one — and the
    /// flags word already travels to the shader.
    pub const FLAG_FOCUS: u32 = 2;

    /// The per-corner flag marking a body outside the product: one the
    /// product slot does not reach (`crate::world::Picture::product`),
    /// drawn tinted so the picture tells it from the product.
    pub const FLAG_OUTSIDE: u32 = 4;

    /// The per-corner flag marking a stand-in: a body drawn because a
    /// reader with no value reads it (`crate::world::Picture::stands_in_for`),
    /// drawn tinted so a failed union drawn as its operands is told from
    /// a union that worked.
    pub const FLAG_STAND_IN: u32 = 8;

    /// The per-corner flag marking a patch a failure's site names
    /// (`crate::marks::site`): a face of a drawn body a failed node
    /// reads, where that failure stands, drawn in the site's own lane.
    pub const FLAG_SITE: u32 = 16;

    /// The per-corner flag marking a body from before the document as it
    /// stands, whose node is being worked out again
    /// ([`crate::pickindex::PickIndex::held`]): drawn faded.
    pub const FLAG_FADED: u32 = 32;

    /// **The picture with no parts in it**: what a document that
    /// denotes no geometry draws (which documents those are is
    /// `ProductErrorKind::means_no_body`'s), and what one whose every
    /// part is hidden draws. Zero triangles and no
    /// [`SceneMesh::bounds`], legally — an honest blank viewport, not
    /// an error.
    ///
    /// [`SceneError::EmptyMesh`] stays a refusal: parts that are drawn
    /// and tessellated to nothing are a fault in the tessellation,
    /// not a picture with nothing in it.
    pub fn nothing(delta: DisplayTolerance) -> Self {
        Self {
            positions: Vec::new(),
            normals: Vec::new(),
            ids: Vec::new(),
            flags: Vec::new(),
            stats: SceneStats {
                faces: 0,
                triangles: 0,
                display_delta: delta.get(),
                probe_parts: 0,
                focus_patches: 0,
            },
        }
    }

    /// Build a drawable scene from a tessellated body.
    ///
    /// Winding comes from `mesh::FacePatch`'s documented contract —
    /// counterclockwise seen from outside the material — so the
    /// triangle normal `(b − a) × (c − a)` points out of the solid
    /// and no per-consumer sense correction is applied (the contract
    /// says explicitly not to).
    ///
    /// # Errors
    ///
    /// [`SceneError::EmptyMesh`] when the tessellation carries no
    /// triangle;
    /// [`SceneError::BrokenPatchIndex`] when a patch names a vertex
    /// the shared position table does not have.
    pub fn build(mesh: &Mesh, delta: DisplayTolerance) -> Result<Self, SceneError> {
        Self::build_parts(&[ScenePart::plain(mesh, &[])], delta)
    }

    /// Build a scene from several parts, concatenated in the order
    /// given.
    ///
    /// **This is the shape the viewport draws**: one part per
    /// (node, output body), each the tessellation its pick index was
    /// built from, so the picture and the pick answer come from one
    /// tessellation rather than two that happen to agree.
    ///
    /// # Errors
    ///
    /// As [`SceneMesh::build`], plus [`SceneError::MispairedIds`] for
    /// a part whose id list is neither empty nor one per patch.
    pub fn build_parts(
        parts: &[ScenePart<'_>],
        delta: DisplayTolerance,
    ) -> Result<Self, SceneError> {
        Self::build_parts_focused(parts, delta, &BTreeSet::new())
    }

    /// [`SceneMesh::build_parts`], marking the patches whose id is in
    /// `focus` with [`SceneMesh::FLAG_FOCUS`].
    ///
    /// **Why the marking is a per-corner attribute and not a shader
    /// uniform**, which is how the selected, hovered and held patches
    /// are marked: those are a few patches of a fixed count, so their
    /// ids fit uniform slots; a focus is a SET, of no bounded size, and the only place a
    /// set of that shape can be tested per fragment without new GPU
    /// plumbing is the vertex data the picture is already carrying.
    ///
    /// The cost that buys is a scene rebuild when the selection moves.
    /// It is a real cost and it is a small one: this function walks
    /// tessellations that already exist — the pick index's, built once
    /// per evaluation — and copies vertex arrays. The free-move probe
    /// already rebuilds the scene on every frame of a drag through the
    /// same path, so a rebuild per selection CLICK is strictly cheaper
    /// than something that shipped.
    ///
    /// An id in `focus` that this scene does not draw is ignored rather
    /// than refused: a hidden instance's ids are legitimately absent,
    /// and a focus is a request to mark what is there.
    ///
    /// # Errors
    ///
    /// As [`SceneMesh::build_parts`].
    pub fn build_parts_focused(
        parts: &[ScenePart<'_>],
        delta: DisplayTolerance,
        focus: &BTreeSet<u32>,
    ) -> Result<Self, SceneError> {
        Self::build_parts_marked(parts, delta, focus, &BTreeSet::new())
    }

    /// [`SceneMesh::build_parts_focused`], marking the patches whose id
    /// is in `site` with [`SceneMesh::FLAG_SITE`] as well: a failure's
    /// site is a set of no bounded size, carried per corner for the
    /// focus's reason.
    ///
    /// # Errors
    ///
    /// As [`SceneMesh::build_parts`].
    pub fn build_parts_marked(
        parts: &[ScenePart<'_>],
        delta: DisplayTolerance,
        focus: &BTreeSet<u32>,
        site: &BTreeSet<u32>,
    ) -> Result<Self, SceneError> {
        for part in parts {
            if !part.ids.is_empty() && part.ids.len() != part.mesh.patches.len() {
                return Err(SceneError::MispairedIds {
                    ids: part.ids.len(),
                    patches: part.mesh.patches.len(),
                });
            }
        }
        let triangles: usize = parts
            .iter()
            .map(|part| pncad::mesh::validate::triangle_count(part.mesh))
            .sum();
        if triangles == 0 {
            return Err(SceneError::EmptyMesh);
        }
        let mut positions = Vec::with_capacity(triangles * 3);
        let mut normals = Vec::with_capacity(triangles * 3);
        let mut ids = Vec::with_capacity(triangles * 3);
        let mut flags = Vec::with_capacity(triangles * 3);
        let mut faces = 0usize;
        let mut probe_parts = 0usize;
        let mut focus_patches = 0usize;
        for part in parts {
            let mesh = part.mesh;
            faces += mesh.patches.len();
            // The probe's display map, applied in f64 BEFORE the f32
            // cast: the displaced picture takes the same one rounding
            // step an undisplaced one does.
            let map = composed(part.probe.map(|frame| frame.affine()), part.placed);
            let flag = if part.probe.is_some() {
                probe_parts += 1;
                Self::FLAG_PROBE
            } else {
                0
            } | if part.stand_in {
                // A stand-in is what the product would be built from, so
                // its mark is worn in place of the outside one.
                Self::FLAG_STAND_IN
            } else if part.outside {
                Self::FLAG_OUTSIDE
            } else {
                0
            } | if part.faded { Self::FLAG_FADED } else { 0 };
            for (index, patch) in mesh.patches.iter().enumerate() {
                // `IdMap::NOTHING` for a part that carries no ids —
                // the constant, not the literal it happens to be.
                let id = part
                    .ids
                    .get(index)
                    .copied()
                    .unwrap_or(crate::pickindex::IdMap::NOTHING);
                // The probe flag is the PART's; the focus flag is the
                // PATCH's, which is why it is computed here rather than
                // beside `flag` above.
                let drawn = id != crate::pickindex::IdMap::NOTHING;
                let flags_word = if drawn && focus.contains(&id) {
                    focus_patches += 1;
                    flag | Self::FLAG_FOCUS
                } else {
                    flag
                } | if drawn && site.contains(&id) {
                    Self::FLAG_SITE
                } else {
                    0
                };
                for corners in &patch.triangles {
                    let Some(mut corner_points) = fetch(&mesh.positions, corners) else {
                        // A patch index outside the shared position
                        // table is a broken mesh: refuse the whole
                        // scene, naming the index, rather than
                        // dropping a triangle.
                        return Err(SceneError::BrokenPatchIndex {
                            index: corners
                                .iter()
                                .copied()
                                .find(|i| *i as usize >= mesh.positions.len())
                                .unwrap_or_default(),
                            positions: mesh.positions.len(),
                        });
                    };
                    if let Some(map) = &map {
                        for p in &mut corner_points {
                            *p = map.transform_point(*p);
                        }
                    }
                    // Computed from the (possibly displaced) corners,
                    // so a probed part is lit by where it is drawn.
                    let normal = triangle_normal(&corner_points);
                    for p in corner_points {
                        // **The display seam, and the whole scene
                        // rides on it.** A corner the GPU cannot hold
                        // refuses here for the reason the broken index
                        // above refuses: a solid drawn without one of
                        // its triangles is a lie about the solid, and
                        // the alternative this replaces was an
                        // infinity in a vertex buffer.
                        let Some(position) = p.narrow() else {
                            return Err(SceneError::UndrawablePosition {
                                position: p.to_array(),
                            });
                        };
                        positions.push(position);
                        normals.push(normal);
                        ids.push(id);
                        flags.push(flags_word);
                    }
                }
            }
        }
        Ok(Self {
            positions,
            normals,
            ids,
            flags,
            stats: SceneStats {
                faces,
                triangles,
                display_delta: delta.get(),
                probe_parts,
                focus_patches,
            },
        })
    }

    /// Triangle-corner positions: three per triangle, in draw order.
    /// Their count is the number of vertices one pass over this scene
    /// draws.
    pub fn positions(&self) -> &[[f32; 3]] {
        &self.positions
    }

    /// Per-corner outward normals, parallel to
    /// [`SceneMesh::positions`].
    pub fn normals(&self) -> &[[f32; 3]] {
        &self.normals
    }

    /// The per-corner patch ids, parallel to
    /// [`SceneMesh::positions`].
    pub fn ids(&self) -> &[u32] {
        &self.ids
    }

    /// The per-corner display flags ([`SceneMesh::FLAG_PROBE`]),
    /// parallel to [`SceneMesh::positions`] — the distinctness value
    /// the shader paints and the headless rows assert.
    pub fn flags(&self) -> &[u32] {
        &self.flags
    }

    /// The box around the corners this scene draws
    /// ([`SceneMesh::positions`]), in world units — the scene's share
    /// of what a fit frames. `None` when nothing is drawn.
    pub fn bounds(&self) -> Option<Aabb> {
        crate::narrowing::drawn_box(&self.positions)
    }

    /// The longest side of that box ([`Self::bounds`]), where it is a
    /// positive, finite length.
    pub fn longest_side(&self) -> Option<f64> {
        let drawn = self.bounds()?;
        Some(
            (drawn.max_x - drawn.min_x)
                .max(drawn.max_y - drawn.min_y)
                .max(drawn.max_z - drawn.min_z),
        )
        .filter(|side| side.is_finite() && *side > 0.0)
    }

    /// What this scene cost.
    pub fn stats(&self) -> SceneStats {
        self.stats
    }
}

/// The spike's plate, in canonical metres: 60 × 40 × 8 mm.
///
/// **The one home for these numbers.** They are the plate's identity,
/// and a test fixture that restates them is a copy that goes on
/// testing a box the scene no longer has the day the plate changes.
/// [`plate_with_hole`] authors from these, and every consumer that
/// needs the plate's shape without evaluating it — a camera fixture,
/// an expected-bounds assertion — reads them here.
pub const PLATE_EXTENT: [f64; 3] = [0.060, 0.040, 0.008];

/// The radius of [`plate_with_hole`]'s through hole, canonical metres
/// (⌀24 mm). Same reason as [`PLATE_EXTENT`].
pub const PLATE_HOLE_RADIUS: f64 = 0.012;

/// The plate's box, without evaluating anything: the corner at the
/// origin and [`PLATE_EXTENT`] away from it.
///
/// The assembly [`PLATE_EXTENT`]'s own note asks for, given a home
/// rather than restated — "a camera fixture, an expected-bounds
/// assertion" is a six-line struct literal, and it had been hand-copied
/// into every suite that wanted a box to frame a camera on. One home
/// for the numbers and a different one for the box they make is half
/// the rule.
#[must_use]
pub fn plate_bounds() -> Aabb {
    let [width, depth, thickness] = PLATE_EXTENT;
    Aabb {
        min_x: 0.0,
        min_y: 0.0,
        min_z: 0.0,
        max_x: width,
        max_y: depth,
        max_z: thickness,
    }
}

/// The spike's document: a plate with a through hole.
///
/// Authored through the ordinary document doors — one profile node
/// carrying an outer rectangle and an inner circle, one extrude over
/// it. The hole is a profile ring rather than a boolean on purpose:
/// it puts a cylindrical face and a ring-triangulated planar face in
/// the very first frame, which is what makes a δ change visible at
/// all.
///
/// Dimensions come from [`PLATE_EXTENT`] and [`PLATE_HOLE_RADIUS`].
///
/// # A library finding, recorded at the site
///
/// Two ways to give a length live ten lines apart below:
/// `LoopProgram::polygon` takes bare `(f64, f64)` metres, while
/// `LoopProgram::Circle` takes `Formula::literal(x, Dimension::Length)`.
/// Both are canonical metres and both are correct; the asymmetry is
/// the profile-program vocabulary's, not this scene's, and a user
/// authoring their first ring meets it immediately. Recorded per
/// `memories/demo-purpose.md` (awkwardness met while authoring is a
/// library finding, never quietly worked around) — this unit does not
/// fix it, because widening `polygon` to expressions is a
/// `LoopProgram` decision with its own consumers.
///
/// # Errors
///
/// Never, as written: the expressions are literal lengths and the
/// node graph is well formed. The signature carries the `Result`
/// because every door it calls does — a scene that silently swallowed
/// an `EditError` would be a worse example than one that reports it.
pub fn plate_with_hole(tol: Tol) -> Result<(Doc<ProfileProgram>, RecipeNodeId), SceneDocError> {
    let [width, depth, thickness] = PLATE_EXTENT;
    let outline = LoopProgram::polygon([(0.0, 0.0), (width, 0.0), (width, depth), (0.0, depth)])
        .map_err(SceneDocError::Dimension)?;
    // The hole sits on the plate's centre.
    let hole = LoopProgram::Circle {
        centre: [length(width * 0.5)?, length(depth * 0.5)?],
        radius: length(PLATE_HOLE_RADIUS)?,
    };
    let doc: Doc<ProfileProgram> = Doc::empty_derived("gui-0-plate", tol);
    let profile = ProfileProgram {
        loops: vec![outline, hole],
        ids: Vec::new(),
        on: None,
    };
    let (doc, profile_node) = insert(doc, Node::Profile(profile), tol)?;
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile_node.into(),
            distance: length(thickness)?,
            slide: pncad::document::straight(),
        },
        tol,
    )?;
    // The plate placed into the world, standing where its body stands,
    // and that copy the product (A10): what the document makes.
    let (doc, placement) = insert(
        doc,
        Node::place(
            pncad::document::BodyRead::plain(Operand::from(extrude)),
            Operand::Var(pncad::document::VarId::WORLD),
            editor_core::stand().bundle(),
        ),
        tol,
    )?;
    let (doc, _) = edit(
        doc,
        DocEdit::SetProduct {
            product: Some(Operand::from(placement)),
        },
        tol,
    )?;
    Ok((doc, extrude))
}

/// A refusal while authoring the spike's document.
#[derive(Debug)]
pub enum SceneDocError {
    /// A literal was not a usable length.
    Dimension(pncad::document::DimensionError),
    /// An edit was refused, and the document it was refused against,
    /// whose nodes its sentence names.
    Edit {
        /// The refusal.
        error: Box<pncad::document::EditError>,
        /// The document the edit was applied to.
        doc: Box<Doc<ProfileProgram>>,
    },
    /// An insert did not mint a node id — an `apply` postcondition,
    /// carried as a value rather than asserted away.
    NoNodeMinted,
}

impl core::fmt::Display for SceneDocError {
    /// Each payload arm says the document layer's own sentence;
    /// only the postcondition arm is this layer's sentence.
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Dimension(error) => write!(f, "{error}"),
            // The edit's sentence as the viewer writes it, said by the
            // document it was refused against: no id (G4).
            Self::Edit { error, doc } => f.write_str(&crate::nodes::said_in(
                doc,
                &pncad::document::Said(&**error, pncad::document::Speaker::of(doc)).sentence(),
            )),
            Self::NoNodeMinted => f.write_str(
                "an insert minted no node id, so the authored node cannot be referred \
                 to",
            ),
        }
    }
}

impl core::error::Error for SceneDocError {}

/// The gather's refusal of `doc`, its nodes said as `doc` holds them.
fn no_product(error: ProductError, doc: &Doc<ProfileProgram>) -> SceneError {
    let held = held_by(&error, doc);
    SceneError::NoProduct(Box::new(error), held)
}

/// Evaluate a document and gather its product body.
///
/// # Errors
///
/// [`SceneError::NoProduct`] for every way the placements fail to gather,
/// and [`SceneError::Stopped`] where the document's families pass the
/// member budget.
pub fn product_body(doc: &Doc<ProfileProgram>, tol: Tol) -> Result<AtRestBody<f64>, SceneError> {
    let cancel = CancelToken::new();
    let evaluation = evaluate::<f64>(doc, None, &cancel, &EvalOptions::default(), tol)
        .map_err(|run| SceneError::Stopped(run.into()))?;
    // standing-read: admitted — `scene_of`'s headless path; no chrome surface draws its refusal
    let product = pncad::document::product_recorded(doc, &evaluation, tol)
        .map_err(|error| no_product(error, doc))?;
    product_in_world(product, tol).map_err(|error| no_product(error, doc))
}

/// **A gathered product as the picture draws it**: its body in the
/// world's coordinates, composed through the façade's read-out door
/// (`pncad::export::product_body_in_space`), the product's own frame
/// being the one its gather computed in. Every reader of a product's
/// body for display — the scene and the session's display fit — reads
/// it here, so none draws the computing frame.
///
/// # Errors
///
/// The door's [`ProductError::ProductInvalid`] refusal.
pub fn product_in_world(
    product: pncad::document::Product<f64>,
    tol: Tol,
) -> Result<AtRestBody<f64>, ProductError> {
    let composed = match pncad::export::product_body_in_space(&product, tol) {
        Ok(std::borrow::Cow::Owned(body)) => Some(body),
        Ok(std::borrow::Cow::Borrowed(_)) => None,
        Err(error) => return Err(error),
    };
    Ok(composed.unwrap_or(product.body))
}

/// **Gather the product of a pair the landing did not keep one for.**
///
/// The expensive door, and the only one in this module that gathers a
/// product for an evaluation someone else ran: a pair no landing kept a
/// body for ([`crate::session::DocSession::landed_body`]), so a consumer
/// that needs one there has to pay for it. Naming that door rather than
/// hiding the gather inside a getter is what keeps the cost at the
/// call site, where a reader meets it.
///
/// # Errors
///
/// [`SceneError::NoProduct`] for every way the placements fail to gather.
pub fn product_of_evaluation(
    doc: &Doc<ProfileProgram>,
    evaluation: &pncad::document::Evaluation<f64>,
    tol: Tol,
) -> Result<AtRestBody<f64>, SceneError> {
    // standing-read: admitted — runs only over a pair whose gather already succeeded, so no
    // placement refusal reaches it
    product(doc, evaluation, tol).map_err(|error| no_product(error, doc))
}

/// The scene of a product SOMEONE ELSE gathered.
///
/// **Takes the aggregate, never the pair that would produce one.** A
/// gather is the expensive step on this path, and a landing's check has
/// already paid for one ([`crate::session::DocSession::landed_body`]);
/// a door that took `(doc, evaluation)` here would gather the same
/// product a second time. Not per frame — the drawn picture is built
/// by [`crate::pickindex::PickIndex`], per placement, and never comes through
/// here — but once for every caller that asks, which is the shape that
/// one gather avoids. [`scene_of`] is this function with a gather of
/// its own, kept for callers that have no seam — the two share every
/// step after the body exists, so a document drawn from a background
/// run and one drawn inline cannot differ.
///
/// # Errors
///
/// Every arm of [`SceneError`] except the δ and gather ones.
pub fn scene_of_body(
    body: &AtRestBody<f64>,
    delta: DisplayTolerance,
    tol: Tol,
) -> Result<SceneMesh, SceneError> {
    let mesh = tessellate(body, delta.get(), tol).map_err(SceneError::NotTessellated)?;
    SceneMesh::build(&mesh, delta)
}

/// **The picture's triangle budget**: the size [`fit_delta`] aims a
/// document at when the δ asked for would draw it larger. The
/// document opens at the δ the 1/δ law prices at this many triangles,
/// and a δ typed afterwards overrides it.
///
/// # A target, not a cap
///
/// **The drawn count lands near this number, on either side of it.**
/// The fit reads `C = triangles·δ` off a rung [`PROBE_FACTOR`] coarser
/// than its answer and solves `δ = C / TRIANGLE_BUDGET`, so the drawn
/// count is off by however much `C` at the answer differs from `C` at
/// the rung. The terms, by direction:
///
/// - **Under the budget.** A planar face that has stopped subdividing
///   is priced as if it would go on.
/// - **Over it: the `sagitta_step` curvature.** `mesh::sizing`'s
///   `sagitta_step` (cylinders, cones, spheres) is `2·acos(1 − δ/ρ)`,
///   steeper than `√δ`, so across a factor of 8 its step shrinks by up
///   to √8·1.0072 per direction rather than √8. A face sized by it in
///   both directions then costs up to ~1.4% more per unit of `1/δ` at
///   the answer than at the rung. The excess vanishes as `δ/ρ → 0` and
///   reaches 1.4% only where the rung's step meets the angular cap
///   (`mesh::sizing::MAX_ANGULAR_TURNS`, which every angular count
///   applies). `curvature_step` (tori, ellipses, spirics, NURBS grids) is
///   exactly `√δ` and adds nothing.
/// - **Either way: the `ceil`.** A curved face cut `n_u × n_v` draws
///   between 0 and `2(n_u + n_v + 1)` triangles more than its ideal
///   `2·n_u·n_v`, at the rung and at the answer alike, so their
///   difference takes either sign. Its bound at the answer is how far
///   over it can go: a perimeter-over-area term, a fraction of a
///   percent on a large face, growing with the number of curved faces.
///
/// No fixed margin on the solved δ therefore makes the budget a cap.
/// The guard is `tests/display_budget.rs`, which holds the drawn count
/// to a stated band around the budget on every corpus row the budget
/// binds.
///
/// # Why there is a budget at all
///
/// δ is a chord tolerance in metres, and nothing about an absolute
/// length knows how big a model is or how curved: the same 0.1 mm the
/// application starts at is a small picture of the plate fixture and
/// a 1.6·10⁵-triangle picture of the tour's `hollowring`
/// (a torus of R = 0.30 m), and a body a few times larger or a δ a
/// decade finer asks for millions. What that costs is latency and
/// memory, not a frozen window: the tessellation and BVH build run on
/// the index worker, which takes seconds on millions of triangles
/// while the viewport goes on drawing the previous document under
/// `indexing…` and refuses picks against it; once it lands, every
/// display or selection change rebuilds the scene from that index on
/// the UI thread (`PickIndex::scene_focused`) and uploads it. A budget
/// is what stops an absolute δ from asking for a picture nobody can
/// wait for.
///
/// # Why one million
///
/// Two independent anchors, and they agree, which is the argument:
///
/// - **The screen.** A viewport pane on a 1280×800 window is about
///   0.65 Mpx, and roughly half of a closed body's triangles face
///   away. One million is therefore already about one front-facing
///   triangle per pixel for a body filling the pane: past it the
///   tessellation is finer than the display can resolve, and the
///   detail is paid for and thrown away.
/// - **The corpus, by eye.** Measured on the tour's own scenes, the
///   fillet corners of `diefillet` read clean at δ ≈ 0.2–0.4 mm — the
///   δ this budget lands a curved gallery document on when it binds —
///   and visibly band one doubling coarser, so it is also the first
///   budget that keeps the demo documents looking right when it does
///   bind. It does not bind either gallery document at the starting
///   0.1 mm (`tests/display_budget.rs` holds the ring's side of that,
///   and asks the budget's own rows at 0.01 mm, where it does).
///
/// **The consequence worth stating**: if this number ever has to be
/// RAISED to make something look right, the fault is upstream in the
/// sizing, not here — a budget cannot buy detail the tessellator is
/// spending elsewhere. The ring at 0.1 mm is ~1.6·10⁵ triangles, which
/// is `mesh::sizing::torus_grid_steps`' doubly-curved chord bound spent
/// with no slack in its constant (2.9× the per-direction sagitta, and
/// that factor is proved necessary, not chosen); what remains is
/// TESS-BUDGET's question, and this constant is a safety net under it,
/// never its answer.
pub const TRIANGLE_BUDGET: usize = 1_000_000;

/// How much coarser than the δ it prices a cost probe runs.
///
/// A factor of eight in δ, three doublings, makes a probe ~1/8 of the
/// priced δ's tessellation, which is what makes it affordable; and it is
/// close enough to the target that the 1/δ law below still holds
/// tightly (it softens at genuinely coarse δ, where planar faces have
/// stopped subdividing and only the curved ones still respond).
///
/// **What it is coarser THAN is the δ being priced, not the δ being
/// asked for.** Those are the same number only while the budget does
/// not move δ, and sizing a probe off the request is what let the
/// probe grow past the picture it sizes: a request the budget has to
/// coarsen by more than this factor is a request whose probe costs
/// more than the answer's whole picture ([`fit_delta`] says what
/// replaced that).
const PROBE_FACTOR: f64 = 8.0;

/// The cost a rung is placed at: `TRIANGLE_BUDGET / PROBE_FACTOR`
/// triangles, the predicted cost of the rung [`fit_delta`] descends
/// to.
///
/// Public because it is the *contract*, and [`PROBE_FACTOR`] is the
/// ingredient it is derived from — a row wants the bound a rung is
/// placed at, not the factor that bound is computed with, the way
/// [`crate::camera::Camera::pitch_limit`] exposes an elevation limit
/// and not the pole margin under it.
///
/// **Reading this does not make a row about placement true by
/// construction**: what a row compares against it is a rung's MEASURED
/// triangle count, tessellated from a real body, and a ladder that
/// placed its probe somewhere else would exceed this bound and say so.
/// The circular case is a row that would derive both sides of its
/// comparison from the same number.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn placed_rung_cost() -> f64 {
    TRIANGLE_BUDGET as f64 / PROBE_FACTOR
}

/// The δ the scale probe runs at: coarser than any body this viewer
/// opens, so nothing subdivides and the tessellation is the body's
/// FLOOR — the cheapest one it has at any δ, and the one whose points
/// say how big the body is.
///
/// A starting point, not a bound. A body larger than this still
/// tessellates here and the mesh is still no larger than the picture
/// (the count is non-increasing in δ); all that is lost is the
/// floor's tightness, and the ladder in [`fit_delta`] walks down from
/// wherever it starts.
///
/// Public for the same reason as [`PROBE_FACTOR`]: it is the δ a row
/// about the ladder's first rung has to run at, and a literal copy of
/// it in a suite goes stale without the build noticing.
pub const SCALE_PROBE_DELTA: f64 = 1.0e9;

/// The display tolerance a session opens on: 0.1 mm, fine enough that
/// a 24 mm hole reads as a circle and coarse enough to redraw
/// instantly.
///
/// It lives beside the δ vocabulary rather than in the application
/// that starts at it, because the application module is `cfg`-gated
/// behind the `app` feature and this number is not: what a document
/// COSTS at the opening δ is a fact about [`fit_delta`] and the
/// budget, asserted by builds that link no toolkit. A copy of it on
/// the far side of that gate would be a hand-synced constant whose
/// drift the build cannot see.
pub const INITIAL_DELTA: f64 = 1.0e-4;

/// What [`fit_delta`] decided, and why — a value, so the chrome can
/// say it and a row can assert it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FittedDelta {
    /// The δ to open at. Equal to [`FittedDelta::requested`] unless
    /// the budget moved it.
    pub delta: DisplayTolerance,
    /// The δ that was asked for.
    pub requested: DisplayTolerance,
    /// What the requested δ was predicted to cost, in triangles, when
    /// the budget moved δ; `None` when the request was affordable and
    /// nothing was changed.
    ///
    /// A float because it is the law's prediction, not a count anything
    /// tessellated: a δ typed fine enough prices a request past every
    /// integer, and past every finite `f64` (`+inf`), and a cast into a
    /// count would say the largest count there is instead.
    pub requested_cost: Option<f64>,
    /// What finding this δ COST: triangles tessellated across every
    /// rung of the ladder.
    ///
    /// A sum, so it can exceed the picture — an all-planar body pays
    /// two rungs of the same small mesh. The bound that holds per
    /// probe is [`FittedDelta::largest_probe`].
    pub probe_triangles: usize,
    /// The largest single rung, which is the number the fit's
    /// invariant is about: **never more than the picture at
    /// [`FittedDelta::delta`]**.
    pub largest_probe: usize,
    /// Which rule ended the ladder.
    pub stop: ProbeStop,
}

impl FittedDelta {
    /// The verdict for a δ the budget did not have to move — the
    /// fallback when the fit itself refuses, and the shape every
    /// document under the budget lands on.
    pub fn as_requested(requested: DisplayTolerance) -> Self {
        Self {
            delta: requested,
            requested,
            requested_cost: None,
            probe_triangles: 0,
            largest_probe: 0,
            stop: ProbeStop::Unprobed,
        }
    }

    /// The sentence the chrome shows, or `None` when the δ asked for
    /// was affordable and there is nothing to report.
    ///
    /// It ends by saying the budget is not a cap, because that is the
    /// question a reader has the moment they see a δ they did not
    /// choose, and a chosen default that read as a clamp would be
    /// worse than no default at all.
    ///
    /// **Both δ are rendered, not formatted**, in `unit` — the working
    /// notation's length unit ([`DisplayTolerance::render_in`]) — and
    /// so is the cost, as a computed scalar ([`crate::readout::bare`]). A
    /// sentence whose whole job is to name the two δ in play is the
    /// last place a number may read as one δ cannot be. What that costs
    /// is that the sentence is as wide as the δ are awkward, which is
    /// the right trade for a status line, where a long true number is
    /// readable and a short false one is not.
    pub fn wording(&self, unit: LengthUnit) -> Option<String> {
        let requested = self.requested_cost?;
        let opened = self.delta.render_in(unit);
        let asked = self.requested.render_in(unit);
        let symbol = unit.symbol();
        let cost = if requested.is_finite() {
            let told = crate::readout::bare(requested, pncad::quantity::UnitQuantity::Scalar);
            format!("about {told} triangles")
        } else {
            "more triangles than a number can say".to_owned()
        };
        Some(format!(
            "opened at δ = {opened} {symbol}: {asked} {symbol} needs {cost}, over the {TRIANGLE_BUDGET} budget. A finer δ typed in the View pane is still honoured — this is a starting point, not a cap"
        ))
    }
}

/// Why the ladder in [`fit_delta`] stopped, and so where the reading
/// it answered from came from.
///
/// A value rather than a comment because the cost argument turns on
/// it: [`ProbeStop::AtTheRequest`] is the rung a single probe would
/// have read, [`ProbeStop::Flat`] is a ladder that went straight to
/// that rung because the count stopped moving, and a row can ask
/// which one answered. Every stop is answered by the same law.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProbeStop {
    /// No ladder ran: the value was built by
    /// [`FittedDelta::as_requested`], not by a fit.
    Unprobed,
    /// The last rung was [`PROBE_FACTOR`] × the request — the finest
    /// rung there is, and the one a fit with no ladder reads.
    AtTheRequest,
    /// A finer rung would not have moved the reading enough to pay
    /// for itself.
    Converged,
    /// Two rungs in a row counted the same, the second at the
    /// request's own rung, reached straight from the first because a
    /// count that did not move gives the law no step to size.
    Flat,
    /// A rung refused to tessellate. The reading is the rung before
    /// it, or — when the refusal was the first probe — the rung that
    /// prices the request.
    Refused,
}

/// Choose the δ to OPEN a document at: the requested one, or the
/// finest coarser one predicted to fit [`TRIANGLE_BUDGET`].
///
/// **A default, not a clamp.** The caller applies this once per
/// document that arrives
/// ([`crate::app::DocumentDerived::fit_delta`]); from there δ is
/// whatever the user types in the View pane, however fine, and nothing
/// re-reads it. A budget that bound every rebuild would disable that
/// field on exactly the documents someone would want it for.
///
/// # The method: probe coarse, solve, refine
///
/// A ladder that starts at the request — try δ, halve until it fits —
/// pays for the tessellation it then throws away, and the one it
/// throws away is the expensive one. So this ladder runs the other
/// way: it starts at the body's own extent, where nothing subdivides
/// (or, when the scale probe's points span no finite box, at
/// [`SCALE_PROBE_DELTA`] itself, where its count was read), and each rung is a δ the rung above it has already PRICED at
/// `TRIANGLE_BUDGET / PROBE_FACTOR` triangles. It descends only while
/// a finer rung would buy a materially better reading of `C`, and it
/// stops at [`PROBE_FACTOR`] × the request, which is the rung that
/// prices the request itself.
///
/// The law it solves is `triangles ≈ C/δ`, which is what a chord-sized
/// grid over a fixed surface gives: each direction is cut ∝ 1/√δ, so
/// their product is ∝ 1/δ. It is not an assumption — measured on the
/// tour's `hollowring` the doubling ratios are 1.999, 1.996, 1.997,
/// 1.999 across four doublings, and on `diefillet` 1.99, 1.97, 1.98,
/// 1.94. So `C` is read off a rung and δ* = C / budget.
///
/// **A body whose count stops moving gives the law no step to size**,
/// so the ladder goes straight to the request's own rung rather than
/// crawling down in halvings ([`ProbeStop::Flat`]: two rungs in a row
/// counted the same, across whatever span separated them, which is
/// under a halving when the second is that last rung).
///
/// The law answers a Flat stop like any other, and a bound says what it
/// answers: the request. The ladder descends from a count `T` at `δ`
/// only to a `next < δ` with `next ≥ PROBE_FACTOR·T·δ / TRIANGLE_BUDGET`,
/// so every rung it leaves counts under `TRIANGLE_BUDGET / PROBE_FACTOR`,
/// and a flat pair repeats the count of the rung it left. Read at the
/// request's own rung, that prices the request under the budget.
///
/// What it does not see is the count below that rung, and the same
/// bound limits it. Across the factor of 8 down to the request a
/// per-direction step shrinks by at most √8·1.0072 (the `sagitta_step`
/// term [`TRIANGLE_BUDGET`] states; the angular cap only lessens the
/// shrink), so each count grows at most that much plus one, and
/// the count drawn at the request is at most about 8.1× the rung's
/// plus ceil terms: the budget's own band. The NURBS lane's
/// certificate refinement (`mesh::trimmed`) inserts centroids rather
/// than steps, so the argument does not reach it.
///
/// # What it costs: no PROBE is larger than the picture it sizes
///
/// **Per probe, and that is the invariant.** The tessellator's
/// triangle count is non-increasing in δ, and no rung ever runs at a δ
/// finer than the committed one, so no single rung tessellates more
/// triangles than the picture it sizes
/// ([`FittedDelta::largest_probe`] against the drawn count, on every
/// row of `tests/display_budget.rs`'s table). Each rung is also placed
/// at `PROBE_FACTOR · C / TRIANGLE_BUDGET`, whose predicted cost is
/// `TRIANGLE_BUDGET / PROBE_FACTOR` — a bound the actual count meets
/// up to the law's own error, which is two-sided and small (see
/// [`TRIANGLE_BUDGET`]).
///
/// **What the whole ladder costs is a sum, not that bound**
/// ([`FittedDelta::probe_triangles`]): rungs × what a rung costs. Two
/// rungs answer most documents and the total is 1.1–1.4 × the largest
/// of them; a body whose count does not respond to δ pays every rung
/// at the same count, which is what the flat rule above is for. The
/// largest total measured over the corpus at the application's δ and a
/// decade finer is 177 654 triangles.
///
/// **On a document the budget does not bind** the last rung is a probe
/// at [`PROBE_FACTOR`] × the request, so the δ committed and the cost
/// predicted for it are read off exactly the mesh a single probe there
/// reads them off; what the rungs above it add is 12–40% more
/// triangles on the curved gallery documents (26 058 → 29 824 on the
/// tour's die at 0.1 mm). An all-planar body pays two probes of a mesh
/// that never subdivides: `checks` and `heatsink` are 24 and 72
/// triangles at every δ.
///
/// # The count is the picture's, not an estimate of it
///
/// The probe tessellates the GATHERED product, while the picture is
/// built per placement by `crate::pickindex::PickIndex`. Those are the same
/// number: measured across four δ on both multi-body gallery
/// documents, gathered and per-placement triangle counts agree exactly
/// (0.000%), because the graft moves solids into one body without
/// re-cutting their faces.
///
/// # What it is handed
///
/// **The gathered body, not the pair it came from**, where the check of
/// the landing it prices is in and has gathered the product
/// ([`crate::session::DocSession::settle`]): a fit that gathered
/// again would pay a whole second gather on the one path a user reads
/// as "how long Open takes". Measured on a 165-body, 990-face
/// document (dev profile, this lane): 87 ms to gather, against 2.4 ms
/// to clone the body that gather produced. What that measurement
/// decides, and why it carries no guard, is stated where the decision
/// is (`session`'s `Gathered::body`).
///
/// # Errors
///
/// [`SceneError::NotTessellated`] only when BOTH the scale probe and
/// the rung that prices the request refuse — a refusal anywhere else
/// falls back to a reading already taken, because a document that
/// opens un-budgeted is the wait this exists to prevent.
/// [`SceneError::InvalidDisplayTolerance`] if the solved δ is not a
/// usable one.
pub fn fit_delta(
    body: &AtRestBody<f64>,
    requested: DisplayTolerance,
    tol: Tol,
) -> Result<FittedDelta, SceneError> {
    fit_from_probes(requested, |delta| {
        let mesh = tessellate(body, delta, tol)?;
        Ok(Probe {
            triangles: pncad::mesh::validate::triangle_count(&mesh),
            extent: extent(&mesh),
        })
    })
}

/// [`fit_delta`], of the bodies a run has got to so far, drawn together. A
/// body that does not tessellate is not drawn, and counts for nothing.
///
/// # Errors
///
/// [`SceneError::InvalidDisplayTolerance`] if the solved δ is not a usable
/// one.
pub fn fit_bodies(
    bodies: &[std::sync::Arc<AtRestBody<f64>>],
    requested: DisplayTolerance,
    tol: Tol,
) -> Result<FittedDelta, SceneError> {
    fit_from_probes(requested, |delta| {
        let mut probe = Probe {
            triangles: 0,
            extent: Some(0.0),
        };
        for mesh in bodies
            .iter()
            .filter_map(|body| tessellate(body, delta, tol).ok())
        {
            probe.triangles += pncad::mesh::validate::triangle_count(&mesh);
            probe.extent = (probe.extent.zip(extent(&mesh))).map(|(a, b)| a.max(b));
        }
        Ok(probe)
    })
}

/// What one rung of the ladder measured.
struct Probe {
    /// Its triangle count.
    triangles: usize,
    /// How far apart the mesh's points are — read only from the scale
    /// probe, where it is the body's own extent — or `None` where they
    /// span no finite box ([`extent`]).
    extent: Option<f64>,
}

/// [`fit_delta`] over a probe door, which is what the ladder's own
/// rows drive: the policy is the same whatever tessellates.
fn fit_from_probes(
    requested: DisplayTolerance,
    mut probe: impl FnMut(f64) -> Result<Probe, TessellateError>,
) -> Result<FittedDelta, SceneError> {
    #[allow(clippy::cast_precision_loss)]
    let budget = TRIANGLE_BUDGET as f64;
    // The finest δ any rung runs at: PROBE_FACTOR coarser than the
    // request, which is the rung that prices the request itself.
    // Nothing below it is ever tessellated, because nothing below it
    // is ever needed — a request already inside the budget is the
    // answer, and one the budget moves is answered from a COARSER
    // rung.
    let finest = requested.scaled(PROBE_FACTOR)?;
    // The scale probe: the body's floor mesh, and the extent its
    // points span. Nothing subdivides anywhere between that extent and
    // this δ, so this count is the count at the extent too, and the
    // ladder starts there with a rung it has already paid for.
    //
    // A refusal here is answered by the rung that prices the request —
    // where a fit with no ladder would have started and ended. Only if
    // THAT refuses too is there no answer to give.
    let (mut triangles, mut probe_delta) = match probe(SCALE_PROBE_DELTA) {
        // With no extent to start at, the ladder starts where the
        // probe's count was actually read.
        Ok(scale) => (
            scale.triangles,
            scale
                .extent
                .map_or(SCALE_PROBE_DELTA, |extent| extent.max(finest.get())),
        ),
        Err(_) => {
            let fallback = probe(finest.get()).map_err(SceneError::NotTessellated)?;
            return answer(
                requested,
                Reading {
                    triangles: fallback.triangles,
                    delta: finest.get(),
                    stop: ProbeStop::Refused,
                    largest: fallback.triangles,
                    total: fallback.triangles,
                },
            );
        }
    };
    let mut largest = triangles;
    let mut total = triangles;
    let mut flat = false;
    let stop = loop {
        // C, in triangle·metres. A body that tessellates to nothing at
        // this rung has no curvature to spend on, so it costs the same
        // at every δ and the request stands.
        #[allow(clippy::cast_precision_loss)]
        let constant = triangles as f64 * probe_delta;
        // The rung that prices the δ this one solves for — or the one
        // that prices the request, when the request is the answer and
        // there is nothing coarser to find. Its predicted cost is
        // TRIANGLE_BUDGET / PROBE_FACTOR by construction, which is
        // what makes descending to it affordable.
        //
        // A count that did not move gives the law no step to size, so
        // the ladder goes straight to the request's own rung rather
        // than crawling down in halvings.
        let next = if flat {
            finest.get()
        } else {
            (PROBE_FACTOR * constant / budget).max(finest.get())
        };
        if next >= probe_delta {
            break if probe_delta <= finest.get() {
                if flat {
                    ProbeStop::Flat
                } else {
                    ProbeStop::AtTheRequest
                }
            } else {
                ProbeStop::Converged
            };
        }
        // Descend for a rung that pays for itself — a doubling finer,
        // or the finest probe there is, where an affordable request
        // gets its cost read off the very mesh a single probe would
        // have read it off. This terminates: `next` is bounded below
        // by `finest`, and every step but one straight to `finest` at
        // least halves the δ.
        if !flat && next > probe_delta * 0.5 && next > finest.get() {
            break ProbeStop::Converged;
        }
        let Ok(rung) = probe(next) else {
            break ProbeStop::Refused;
        };
        flat = rung.triangles == triangles;
        triangles = rung.triangles;
        probe_delta = next;
        largest = largest.max(triangles);
        total += triangles;
    };
    answer(
        requested,
        Reading {
            triangles,
            delta: probe_delta,
            stop,
            largest,
            total,
        },
    )
}

/// The finest rung's measurement, and what the ladder made of it.
struct Reading {
    triangles: usize,
    delta: f64,
    stop: ProbeStop,
    largest: usize,
    total: usize,
}

/// The verdict a reading implies.
fn answer(requested: DisplayTolerance, reading: Reading) -> Result<FittedDelta, SceneError> {
    #[allow(clippy::cast_precision_loss)]
    let budget = TRIANGLE_BUDGET as f64;
    #[allow(clippy::cast_precision_loss)]
    let constant = reading.triangles as f64 * reading.delta;
    let solved = constant / budget;
    let at_request = constant / requested.get();
    if solved <= requested.get() {
        return Ok(FittedDelta {
            delta: requested,
            requested,
            requested_cost: None,
            probe_triangles: reading.total,
            largest_probe: reading.largest,
            stop: reading.stop,
        });
    }
    Ok(FittedDelta {
        delta: DisplayTolerance::new(solved)?,
        requested,
        requested_cost: Some(at_request),
        probe_triangles: reading.total,
        largest_probe: reading.largest,
        stop: reading.stop,
    })
}

/// How far apart a mesh's points are: the diagonal of their bounding
/// box, and so a δ at which the body that produced them does not
/// subdivide at all.
///
/// Zero for a mesh with no points, which spans nothing. `None` where
/// the points are not a finite box — a `NaN` position, or a diagonal
/// that overflows — because no δ is the body's extent then, and a
/// zero would tell the ladder that the scale probe's count holds all
/// the way down at the finest rung, which is a cost nobody measured.
fn extent(mesh: &Mesh) -> Option<f64> {
    let Some(box_) = Aabb::from_points(mesh.positions.iter().copied()) else {
        return Some(0.0);
    };
    let diagonal = Vec3::new(
        box_.max_x - box_.min_x,
        box_.max_y - box_.min_y,
        box_.max_z - box_.min_z,
    )
    .norm();
    diagonal.is_finite().then_some(diagonal)
}

/// The whole path: document → evaluated product → tessellation at δ →
/// drawable scene.
///
/// # Errors
///
/// Every arm of [`SceneError`].
pub fn scene_of(
    doc: &Doc<ProfileProgram>,
    delta: DisplayTolerance,
    tol: Tol,
) -> Result<SceneMesh, SceneError> {
    let body = product_body(doc, tol)?;
    scene_of_body(&body, delta, tol)
}

fn length(metres: f64) -> Result<Formula, SceneDocError> {
    Formula::literal(metres, Dimension::Length).map_err(SceneDocError::Dimension)
}

fn insert(
    doc: Doc<ProfileProgram>,
    node: AuthoredNode,
    tol: Tol,
) -> Result<(Doc<ProfileProgram>, RecipeNodeId), SceneDocError> {
    let (doc, record) = edit(
        doc,
        DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )?;
    let minted = record.minted.ok_or(SceneDocError::NoNodeMinted)?;
    Ok((doc, minted))
}

/// `edit` applied to `doc`, answering the document and the edit's
/// record.
fn edit(
    doc: Doc<ProfileProgram>,
    edit: DocEdit<ProfileProgram>,
    tol: Tol,
) -> Result<(Doc<ProfileProgram>, pncad::document::EditRecord), SceneDocError> {
    // The scene's document has no instance, and its constraints place
    // the plate against the world, which reads no part: the refusing
    // reach is never asked.
    let applied = apply(&doc, &edit, tol).map_err(|error| SceneDocError::Edit {
        error: Box::new(error),
        doc: Box::new(doc.clone()),
    })?;
    Ok((applied.doc, applied.record))
}

/// The three corner points of one triangle, or `None` when an index
/// is out of range.
fn fetch(points: &[Point3<f64>], corners: &[u32; 3]) -> Option<[Point3<f64>; 3]> {
    let a = points.get(corners[0] as usize)?;
    let b = points.get(corners[1] as usize)?;
    let c = points.get(corners[2] as usize)?;
    Some([*a, *b, *c])
}

/// The unit normal of a triangle wound counterclockwise as seen from
/// the side the normal points to.
///
/// A degenerate (zero-area) triangle has no normal; it gets `+Z`
/// ([`DEGENERATE_NORMAL`]) rather than a NaN, because a NaN in a vertex
/// buffer poisons the shading of everything the rasterizer blends it
/// with, while a wrong-facing sliver is invisible at the size a
/// degenerate triangle has. A mesh `mesh::tessellate` returns holds
/// none (`crates/mesh/README.md` `[mesh.winding]`: every triangle's
/// cross product clears the rounding of its corners); [`Mesh`]'s fields
/// are public, so one of other provenance may.
///
/// **A direction is the one thing at this seam that cannot overflow**,
/// which is why it falls back where a POSITION refuses
/// ([`SceneError::UndrawablePosition`]): `len` is at least the largest
/// `|n[i]|`, so every component of the quotient is within `±1` and the
/// narrowing is exact to `f32`'s precision. The door is still the door
/// — one test, not two — and what differs is what an answerless
/// triangle is worth, which is a shading nobody can see rather than a
/// solid nobody can trust.
fn triangle_normal(corners: &[Point3<f64>; 3]) -> [f32; 3] {
    let [a, b, c] = corners;
    let u = [b.x - a.x, b.y - a.y, b.z - a.z];
    let v = [c.x - a.x, c.y - a.y, c.z - a.z];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len > 0.0 && len.is_finite())
        .then(|| [n[0] / len, n[1] / len, n[2] / len].narrow())
        .flatten()
        .unwrap_or(DEGENERATE_NORMAL)
}

/// What a triangle with no normal is shaded by.
///
/// One constant rather than a literal at each arm, because both arms
/// of [`triangle_normal`] answer it and a second spelling of a
/// fallback is a second fallback.
const DEGENERATE_NORMAL: [f32; 3] = [0.0, 0.0, 1.0];

/// **The ladder's own policy rows**, driven over a probe door rather
/// than a body: what a rung costs is a property of the tessellator,
/// but WHICH rungs are run, which refusal is survivable and which rule
/// ends the walk are properties of [`fit_from_probes`] alone, and a
/// synthetic law makes each of them a fact rather than a corpus
/// coincidence. The rows over real bodies are
/// `tests/display_budget.rs`.
#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use super::{
        DisplayTolerance, PROBE_FACTOR, Probe, ProbeStop, SCALE_PROBE_DELTA, SceneError, SceneMesh,
        TRIANGLE_BUDGET, fit_from_probes,
    };
    use pncad::geom_core::Point3;
    use pncad::mesh::{FacePatch, Mesh, TessellateError};
    use pncad::topo::FaceKey;

    /// A body obeying the law exactly: `triangles = constant / δ`,
    /// never below a floor it reaches at coarse δ.
    fn curved(constant: f64, floor: usize) -> impl FnMut(f64) -> Result<Probe, TessellateError> {
        move |delta| {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let law = (constant / delta) as usize;
            Ok(Probe {
                triangles: law.max(floor),
                extent: Some(1.0),
            })
        }
    }

    fn delta(value: f64) -> DisplayTolerance {
        DisplayTolerance::new(value).expect("a positive δ")
    }

    /// A body whose count never moves keeps its request, answered by
    /// the law at the request's own rung — and in three probes, not the
    /// eleven a law-sized step would crawl through at this count
    /// (`8 · 62_500 / 10⁶` is a step of one halving).
    #[test]
    fn a_count_that_does_not_move_keeps_the_request() {
        let mut rungs: Vec<f64> = Vec::new();
        let flat = 62_500;
        let requested = 1.0e-4;
        let fitted = fit_from_probes(delta(requested), |d| {
            rungs.push(d);
            Ok(Probe {
                triangles: flat,
                extent: Some(1.0),
            })
        })
        .expect("a flat body fits");
        assert_eq!(fitted.stop, ProbeStop::Flat);
        assert_eq!(
            fitted.delta, fitted.requested,
            "the law, read at the request's own rung, commits the request"
        );
        assert_eq!(fitted.requested_cost, None, "with nothing to report");
        assert_eq!(
            rungs.len(),
            3,
            "the scale probe, the one step that discovers the count did not move, and the \
             request's own rung: {rungs:?}"
        );
        // Exact: the request's rung is DEFINED as this one multiply
        // (`DisplayTolerance::scaled`), and a ladder that reached it
        // some other way would be pricing a different δ.
        assert_eq!(
            rungs.last().copied(),
            Some(requested * PROBE_FACTOR),
            "the last rung prices the request: {rungs:?}"
        );
    }

    /// **A scale probe that measured no extent is still a rung.** Its
    /// count was read at [`SCALE_PROBE_DELTA`], so the ladder starts
    /// there; a body that does subdivide below it is still priced, and
    /// a request it cannot afford is still moved.
    #[test]
    fn a_scale_probe_with_no_extent_still_prices_the_request() {
        let mut law = curved(1.0e3, 10);
        let fitted = fit_from_probes(delta(1.0e-4), |d| {
            law(d).map(|probe| Probe {
                extent: None,
                ..probe
            })
        })
        .expect("the body fits");
        assert!(
            fitted.delta > fitted.requested,
            "a request costing about 1e7 triangles is moved: {fitted:?}"
        );
        assert!(
            fitted.requested_cost.is_some(),
            "and says what it would cost"
        );
    }

    /// **A cost past every integer is reported as itself**, and one
    /// past every finite `f64` is said to be, not printed as a count.
    #[test]
    fn a_requests_cost_is_not_cast_into_a_count() {
        let fine = fit_from_probes(delta(1.0e-20), curved(1.0e3, 10)).expect("the body fits");
        #[allow(clippy::cast_precision_loss)]
        let largest_count = u64::MAX as f64;
        assert!(
            fine.requested_cost.is_some_and(|cost| cost > largest_count),
            "a request at 1e-20 m costs about 1e23 triangles: {:?}",
            fine.requested_cost
        );
        let said = fine
            .wording(pncad::quantity::MM)
            .expect("the budget moved δ");
        let longest_digits = said
            .split(|c: char| !c.is_ascii_digit())
            .map(str::len)
            .max()
            .unwrap_or(0);
        assert!(
            longest_digits <= 8,
            "a cost of about 1e23 is told, not printed as its binary expansion: {said}"
        );
        let finest =
            fit_from_probes(delta(f64::MIN_POSITIVE), curved(1.0e3, 10)).expect("the body fits");
        let said = finest
            .wording(pncad::quantity::MM)
            .expect("the budget moved δ");
        assert!(
            said.contains("more triangles than a number can say"),
            "an unbounded cost is said to be one: {said}"
        );
    }

    /// A flat body small enough that the law's own step already
    /// reaches the request's rung pays two probes, not three: the step
    /// that discovers the flatness IS the step to the request.
    #[test]
    fn a_small_flat_body_pays_two_probes() {
        let mut rungs: Vec<f64> = Vec::new();
        let fitted = fit_from_probes(delta(1.0e-4), |d| {
            rungs.push(d);
            Ok(Probe {
                triangles: 348,
                extent: Some(0.05),
            })
        })
        .expect("a flat body fits");
        assert_eq!(fitted.stop, ProbeStop::Flat);
        assert_eq!(fitted.delta, fitted.requested, "the request stands");
        assert_eq!(rungs.len(), 2, "{rungs:?}");
    }

    /// **A body flat at the request's rung and growing below it keeps
    /// the request**, and its flat pair is a short step: 1e-3 → 8e-4,
    /// a factor of 1.25, because the step to the request's own rung
    /// skips the halving gate. The fake counts nine times as much below
    /// that rung, which no rung sees; `fit_delta` states the bound on
    /// what that can cost.
    #[test]
    fn a_body_flat_above_the_request_keeps_it_across_a_short_last_step() {
        let requested = 1.0e-4;
        let rung = requested * PROBE_FACTOR;
        let floor = 100_000;
        let count = move |d: f64| if d >= rung { floor } else { 9 * floor };
        let fitted = fit_from_probes(delta(requested), |d| {
            Ok(Probe {
                triangles: count(d),
                extent: Some(1.0e-3),
            })
        })
        .expect("the body fits");
        assert_eq!(fitted.stop, ProbeStop::Flat, "the ladder read it as flat");
        assert_eq!(fitted.delta, fitted.requested, "the request stands");
        assert_eq!(fitted.requested_cost, None, "and nothing reports a cost");
    }

    /// The rung that prices the request is where an affordable request
    /// is answered from — the same mesh a fit with no ladder reads.
    #[test]
    fn an_affordable_request_is_answered_at_its_own_rung() {
        let fitted =
            fit_from_probes(delta(1.0e-4), curved(16.0, 256)).expect("the request is affordable");
        assert_eq!(fitted.stop, ProbeStop::AtTheRequest);
        assert_eq!(fitted.delta, fitted.requested);
        assert_eq!(fitted.requested_cost, None);
    }

    /// A request the budget binds is answered from a rung
    /// `PROBE_FACTOR` coarser than the answer, and that rung is the
    /// largest — at most `TRIANGLE_BUDGET / PROBE_FACTOR`.
    #[test]
    fn a_bound_request_is_answered_from_a_rung_the_budget_can_afford() {
        let fitted = fit_from_probes(delta(1.0e-6), curved(16.0, 256)).expect("a fit");
        assert_eq!(fitted.stop, ProbeStop::Converged);
        assert!(
            fitted.delta.get() > fitted.requested.get(),
            "the budget moved δ"
        );
        // The per-rung bound, and the shape of its margin: a rung is
        // PLACED at `TRIANGLE_BUDGET / PROBE_FACTOR` triangles, and
        // what it actually counts meets that up to the law's error —
        // two-sided, so the margin is needed in this direction too
        // (this law is exact and still lands 8 triangles over, on
        // integer truncation alone).
        #[allow(clippy::cast_precision_loss)]
        let placed = TRIANGLE_BUDGET as f64 / PROBE_FACTOR;
        #[allow(clippy::cast_precision_loss)]
        let largest = fitted.largest_probe as f64;
        assert!(
            largest <= placed * 1.01,
            "the largest rung was {} triangles, past the {placed} it was placed at by more \
             than the law's error",
            fitted.largest_probe
        );
        assert!(
            fitted.probe_triangles >= fitted.largest_probe,
            "the total counts every rung"
        );
    }

    /// **A coarse probe that refuses never costs the document its
    /// budget.** The scale probe runs at a δ nothing else asks for, so
    /// its refusal falls back to the rung that prices the request —
    /// which is the whole fit a single-probe version would have done.
    #[test]
    fn a_refusal_at_the_scale_probe_falls_back_to_the_requests_own_rung() {
        let mut rungs: Vec<f64> = Vec::new();
        let mut law = curved(16.0, 256);
        let fitted = fit_from_probes(delta(1.0e-4), |d| {
            rungs.push(d);
            if d >= SCALE_PROBE_DELTA {
                return Err(TessellateError::InvalidChordalTolerance { value: d });
            }
            law(d)
        })
        .expect("the fit survives a coarse refusal");
        assert_eq!(fitted.stop, ProbeStop::Refused);
        assert_eq!(fitted.delta, fitted.requested);
        assert_eq!(
            fitted.largest_probe, 20_000,
            "priced off the request's rung, C / (PROBE_FACTOR · δ)"
        );
        assert_eq!(rungs.len(), 2, "the refusal and the fallback: {rungs:?}");
    }

    /// A refusal further down keeps the reading it already has, rather
    /// than dropping the budget on the floor.
    #[test]
    fn a_refusal_below_the_first_rung_keeps_the_reading_above_it() {
        let mut seen = 0_usize;
        let mut law = curved(16.0, 256);
        let fitted = fit_from_probes(delta(1.0e-6), |d| {
            seen += 1;
            if seen > 2 {
                return Err(TessellateError::InvalidChordalTolerance { value: d });
            }
            law(d)
        })
        .expect("the fit survives a refusal mid-ladder");
        assert_eq!(fitted.stop, ProbeStop::Refused);
        assert!(
            fitted.delta.get() > fitted.requested.get(),
            "still budgeted"
        );
        assert_eq!(seen, 3, "it stopped at the refusal");
    }

    /// Both doors refusing is the one case with no answer to give.
    #[test]
    fn a_body_that_refuses_everywhere_refuses_the_fit() {
        let fitted = fit_from_probes(delta(1.0e-4), |d| {
            Err(TessellateError::InvalidChordalTolerance { value: d })
        });
        assert!(fitted.is_err());
    }

    /// One triangle, whose corner is where the row wants it.
    fn one_triangle(far: f64) -> Mesh {
        Mesh {
            positions: vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(far, 0.0, 0.0),
                Point3::new(0.0, 1.0, 0.0),
            ],
            patches: vec![FacePatch {
                solid: Default::default(),
                face: FaceKey::default(),
                triangles: vec![[0, 1, 2]],
            }],
            boundaries: Vec::new(),
            chordal: 1.0,
        }
    }

    /// **A corner the display seam cannot carry refuses the scene**,
    /// through the public door and over a coordinate that is finite at
    /// every guard above it.
    ///
    /// `1e39` is past `f32::MAX` (about `3.40e38`) and nowhere near
    /// `f64`'s range, so the mesh is well formed, the patch index is in
    /// range, and the only thing wrong with it is that the narrowing
    /// [`SceneMesh::build`] performs would put an infinity in a vertex
    /// buffer. The pair below is what the refusal has to be worth: the
    /// same mesh at an ordinary coordinate builds.
    #[test]
    fn a_corner_past_the_display_seam_refuses_the_whole_scene() {
        let ordinary = SceneMesh::build(&one_triangle(1.0), delta(1.0e-3))
            .expect("an ordinary triangle is a scene");
        assert_eq!(ordinary.stats().triangles, 1);

        let far = 1.0e39_f64;
        assert!(far.is_finite(), "the witness is a number at every guard");
        let refusal = SceneMesh::build(&one_triangle(far), delta(1.0e-3)).err();
        assert!(
            matches!(
                refusal,
                Some(SceneError::UndrawablePosition { position }) if position == [far, 0.0, 0.0]
            ),
            "a corner past f32::MAX is not a scene, and the refusal names it: {refusal:?}"
        );
    }
}
