//! The custom wgpu viewport: the shaded pass, the id pass, and one
//! paint callback.
//!
//! This module is the only place in the crate that knows what a GPU
//! is, and it is deliberately thin — the "rerun shape" GQ6-RESURVEY §2
//! recommends: egui owns the surface, the swapchain and the render
//! pass; we contribute a pipeline and a draw call inside the pane's
//! viewport rectangle through `egui_wgpu`'s paint callbacks.
//!
//! # The id pass, and what it is for
//!
//! GQ6-RESURVEY §3's picking strategy is a GPU id buffer for
//! hover/click exactness beside a CPU ray cast. Both are here: the ray
//! cast is `crate::pickindex`, entirely headless and entirely tested, and
//! the id pass is [`ViewportRenderer::read_id_at`] below.
//!
//! **The id pass renders into a 1×1 target, not into a pane-sized
//! one.** The cursor names one pixel and one pixel is what a pick
//! reads back, so the pass pre-multiplies the view-projection by the
//! transform that maps that pixel's clip square onto the whole target
//! ([`cursor_projection`]). What that buys: no offscreen texture to
//! resize as the pane changes, no full-pane rasterization for one
//! sample, and a readback of exactly four bytes. What it costs: the
//! vertex stage still runs over the whole scene, because a pick has to
//! consider every triangle that could be under the cursor.
//!
//! Ids are the values `crate::pickindex::IdMap` assigns, and the target is
//! CLEARED to `IdMap::NOTHING` — so "the cursor is over nothing" is a
//! value the pass produces rather than a case the reader infers.
//!
//! # What runs on a real device
//!
//! Under `--features app` two rows open the app's own device on the
//! software adapter CI installs. One builds every pipeline
//! [`ViewportRenderer::new`] builds, so a pipeline this module cannot
//! build is a red row. The other renders one frame of a cube through
//! [`ViewportCallback`]'s `prepare` and `paint`. At the projected
//! centre of every face that faces the eye it asserts the id pass
//! answers that face's id, and the shaded pass's depth at that pixel
//! is the depth of that face's own plane there. So a pass that culls
//! a face it should draw is a red row.
//! Nothing compares colours: which pixels are which shade is not
//! asserted anywhere.
//!
//! # Depth
//!
//! egui's own pass carries the depth attachment. `eframe`'s
//! `NativeOptions::depth_buffer` reaches `egui_wgpu::RendererOptions`
//! as a `depth_stencil_format`, the winit painter then allocates the
//! texture and clears it to 1.0 at the start of the pass, and egui's
//! own pipeline is `depth_compare: Always, depth_write: false` — so UI
//! still paints over everything while a callback that declares the
//! same format gets real depth testing. Requesting the depth buffer at
//! startup is therefore load-bearing, not a preference; [`DEPTH_BITS`]
//! is the one place it is spelled.
//!
//! **Depth is reversed** (`Camera::projection_matrix`): 1 is the near
//! plane, 0 is infinitely far, and every pipeline here compares
//! `Greater` (`GreaterEqual` for the marks). The painter's clear value
//! is not configurable and 1.0 is the wrong one for that, so the
//! callback's first draw is a viewport-covering triangle that writes 0
//! with `Always` and no colour (`ViewportRenderer::depth_reset`). It is
//! bounded by the pane's viewport and scissor like every other draw in
//! the callback, so it resets this pane's depth and nothing else. The
//! id pass owns its own depth texture and clears it to 0 directly.
//!
//! # Culling
//!
//! The triangles are outward-wound (`mesh::FacePatch`'s contract) and
//! the shading uses that winding: the normal comes from the triangle's
//! own vertex order. Back-face *culling* was a second question — which
//! screen-space winding wgpu calls "front" — and it is **settled: `Ccw`**.
//! An outward-wound triangle presents counter-clockwise on screen, so
//! `front_face: FrontFace::Ccw` with `cull_mode: Some(Face::Back)` keeps a
//! closed solid whole. Read on hardware for issue #1097, on a D3D12 device
//! (Intel Iris Plus): the plate stayed complete through a full orbit, bore
//! included, with neither the total vanish that `Cw` would have produced
//! nor any partial loss of patches. The answer is backend-independent —
//! wgpu normalizes `FrontFace` — so it is stated here as a fact and not as
//! one driver's opinion.
//!
//! **The edge pass keeps `cull_mode: None`, deliberately.** An edge mark is
//! a camera-facing quad, not part of a closed solid, so back-face culling
//! is a question about billboards rather than about winding, and the
//! reading above does not answer it. It stays open on its own terms.
//!
//! Module kind: **driver** (`crates/viewer/README.md`, The drivers).

use std::sync::Arc;

use eframe::wgpu;

use crate::camera::cursor_projection;
use crate::idpass::{IdChannel, IdReply, ReadbackFault};
use crate::marks::{EdgeLane, EdgeOverlay, PairRole};
use crate::pane::viewport::Composed;
use crate::pickindex::IdMap;
use crate::scene::SceneMesh;
use crate::theme::{Mark, Theme};

/// Bits of depth requested at startup. 32 maps to
/// `TextureFormat::Depth32Float` (`egui_wgpu::depth_format_from_bits`),
/// which needs no stencil aspect and is supported everywhere wgpu is.
pub(crate) const DEPTH_BITS: u8 = 32;

/// **Whether this build asks the id pass anything**: the blocking
/// readback [`ViewportRenderer`]'s `read_id_at` is built on answers in
/// the frame that asks it only where the device can be waited on.
///
/// **Not on the browser build.** wgpu's WebGPU backend polls the device
/// itself, and its `Device::poll` returns at once whatever it is asked
/// to wait for, so the map callback has not run when the wait returns
/// and every query answered [`ReadbackFault::Map`] ("the mapping had
/// not completed when the wait returned"). That fault is cursor news,
/// so each pointer move over the viewport put it on the toolbar's
/// status line and the next move retired it: the toolbar gained and
/// lost a row as the pointer moved, and the page under it jumped. With
/// the pointer just below the toolbar the two fed each other — the
/// grown toolbar covers the pointer, which retires the line, which
/// shrinks the toolbar back under the pointer — and the page flickered
/// for as long as the pointer stayed there.
///
/// The id pass is the cross-check on the ray path, never the pick
/// (`idpass::compare`), so a build that asks it nothing picks exactly
/// as one that does and loses only the cross-check. What would bring
/// it to the browser is a readback that spans frames, which
/// `read_id_at` says is not the shape this pass takes.
pub(crate) const ID_PASS_ASKED: bool = cfg!(not(target_family = "wasm"));

/// The depth format that pairs with [`DEPTH_BITS`]. Stated here so
/// the pipeline and the startup request cannot drift apart.
pub(crate) const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;

/// The id buffer's texel format: one unsigned 32-bit id per pixel,
/// which is what `crate::pickindex::IdMap` assigns. Not a colour format —
/// nothing blends, filters or gamma-corrects an identity.
const ID_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R32Uint;

/// `copy_texture_to_buffer`'s row alignment. One `u32` is read back,
/// but the copy still pads its single row to this.
pub(crate) const COPY_ROW_ALIGNMENT: u64 = 256;

/// The uniform block both pipelines read.
///
/// `repr(C)` and a `Pod` derive rather than a hand-packed array: the
/// WGSL side declares the same fields in the same order, and a struct
/// that mirrors it field for field cannot lose a lane the way indexed writes into a
/// flat block could.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    /// `projection · view`, column-major.
    view_projection: [[f32; 4]; 4],
    /// Unit vector the light travels along; the fourth lane is padding.
    light_direction: [f32; 4],
    /// Base colour in `xyz`, the ambient term in `w`.
    base_color: [f32; 4],
    /// `[selected id, hovered id, second selected id, second hovered
    /// id]` — `IdMap::NOTHING` for "nothing is marked", so the shader
    /// needs no absence case. The second ids are a clearance row's
    /// other witness face ([`crate::marks::witness`]).
    ///
    /// A lane here and one in [`Uniforms::held_ids`] may hold the SAME
    /// id ([`crate::marks::Highlight`]); `fs_main` below rules between
    /// them.
    highlight: [u32; 4],
    /// The held faces' ids ([`crate::marks::Highlight::held`]), one
    /// lane per slot and `IdMap::NOTHING` in every lane past them.
    held_ids: [u32; 4],
    /// The faces each pair role lights ([`crate::marks::Highlight::pairs`]),
    /// a lane per role, `IdMap::NOTHING` past the ones lit.
    pair_ids: [[u32; crate::marks::PAIR_FACES]; PairRole::ALL.len()],
    /// The highlight marks: tint in `xyz`, mix strength in `w`.
    ///
    /// **Uniform lanes, not WGSL `const`s, and that is the whole
    /// reason this block grew.** A theme is a value the user picks at
    /// runtime (`crate::theme`), and a colour baked into the shader
    /// source could only be changed by rebuilding the pipeline —
    /// which is to say by dropping and recreating every GPU resource
    /// behind the viewport to repaint the same triangles a different
    /// colour. A `vec4` per mark costs 16 bytes once and makes a
    /// theme switch a buffer write.
    ///
    /// The strength rides in `w` rather than in a block of its own
    /// because a tint and its strength are one decision — see
    /// [`Mark`] — and packing them together also leaves the block
    /// with no padding to state.
    selected: [f32; 4],
    /// The hovered patch's mark; see [`Uniforms::selected`].
    hovered: [f32; 4],
    /// The free-move probe's mark; see [`Uniforms::selected`].
    probe: [f32; 4],
    /// The focused feature's mark; see [`Uniforms::selected`].
    focus: [f32; 4],
    /// The mark of a body outside the product; see
    /// [`Uniforms::selected`].
    outside: [f32; 4],
    /// The mark of a stand-in; see [`Uniforms::selected`].
    stand_in: [f32; 4],
    /// What a body from before the document as it stands is mixed into,
    /// and how far (`Theme::faded`); see [`Uniforms::selected`].
    faded: [f32; 4],
    /// The mark of a failure's site; see [`Uniforms::selected`].
    site: [f32; 4],
    /// The held mark (`Theme::held`); see [`Uniforms::selected`]. Read
    /// by the shaded pass's held stripes and the edge pass's held
    /// lane, so the two cannot come out different colours.
    held: [f32; 4],
    /// Each pair role's mark (`Theme::pair`), read by the shaded pass and
    /// the edge pass both; see [`Uniforms::selected`].
    pair: [[f32; 4]; PairRole::ALL.len()],
    /// **A committed profile's colour**, linear in `xyz`; `w` is
    /// padding and the shader does not read it.
    ///
    /// A whole lane for three numbers, and the padding is the honest
    /// cost of the block staying a struct whose fields the shader
    /// mirrors one for one. `Theme::profile` is a line colour and not a
    /// [`Mark`], so there is no strength to put in `w`: a profile is
    /// drawn in this colour, not tinted toward it.
    profile: [f32; 4],
    /// **The construction colour** (`Theme::construction`), linear in
    /// `xyz`; `w` is padding, for [`Uniforms::profile`]'s reason.
    construction: [f32; 4],
    /// **What the passes need to measure the screen**: the viewport's
    /// size in physical pixels (`xy`), which the edge pass reads, and
    /// the width of one of a held face's stripes in physical pixels
    /// (`z`, [`HELD_STRIPE_POINTS`]), which the shaded pass reads; the
    /// size of a point in physical pixels (`w`), which a pair's stripes
    /// and dots are laid out in.
    ///
    /// A uniform lane rather than a shader constant for the reason
    /// the marks are lanes: the pane is resized by dragging a
    /// divider, and a pipeline rebuilt to repaint the same triangles
    /// at a different window size would be an odd way to spend a
    /// frame. The id pass reads none of it.
    screen: [f32; 4],
    /// **Each edge lane's style**, indexed by the lane's code
    /// ([`lane_code`]): half the line's width in physical pixels in
    /// `x`, its opacity in `y`, how it is cut in `z`
    /// ([`Cut::lane`]), and in `w` half its dot's side
    /// where it shows through the solid, else zero
    /// ([`LaneStyle::through`]).
    ///
    /// Per lane because the lanes are not equally loud on purpose
    /// ([`lane_style`]), and in physical pixels because the width is
    /// stated in points and the device pixel ratio is a per-frame
    /// fact, exactly as the viewport size is.
    edge_lanes: [[f32; 4]; EdgeLane::DRAW_ORDER.len()],
}

/// One [`Mark`] as the uniform lane the shader reads: linear tint in
/// `xyz`, strength in `w`.
///
/// **Neither half needs a door here, and they are total for
/// different reasons.** `theme::linear` is total over `u8` and
/// finite for every byte; the strength is a
/// [`crate::theme::MixFraction`], so `[0, 1]` is a property of the
/// value rather than something this function could check and the
/// shader could not. That matters because the shader cannot refuse:
/// `mix(base, mark.xyz, mark.w)` spreads a weight that is not a
/// number over the whole colour, and nothing downstream takes it
/// back. On a gamma-space surface `to_display`'s `clamp` does not —
/// WGSL specifies `clamp` as `min(max(e1, e2), e3)`, which makes no
/// promise about an unordered operand — and on an `*Srgb` one the
/// `ENCODE_SRGB` early return sits ABOVE that line, so the pass runs
/// no clamp at all. A guard added in the WGSL would also be a second
/// spelling of a rule the palette already states, held together by
/// nothing.
fn mark_lane(mark: Mark) -> [f32; 4] {
    let [r, g, b] = crate::theme::linear(mark.tint);
    [r, g, b, mark.strength.get()]
}

/// Uniform block size in bytes.
const UNIFORM_BYTES: u64 = core::mem::size_of::<Uniforms>() as u64;

/// The GPU-side state, held in `egui_wgpu`'s `callback_resources` for
/// the life of the render state.
pub(crate) struct ViewportRenderer {
    pipeline: wgpu::RenderPipeline,
    /// Writes depth 0 over the pane before anything is drawn: see the
    /// module docs' Depth section for why the pass's own clear is not
    /// the one this renderer needs.
    depth_reset: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    geometry: Option<Geometry>,
    /// The id pass and everything only it needs.
    id: IdPass,
    /// The edge-mark pass and everything only it needs.
    edges: EdgePass,
}

/// The id-buffer pass: a second pipeline over the same geometry, a
/// 1×1 target, and the four bytes read back from it.
struct IdPass {
    pipeline: wgpu::RenderPipeline,
    uniforms: wgpu::Buffer,
    bind_group: wgpu::BindGroup,
    /// The 1×1 id target and its depth companion. Allocated once —
    /// they never resize, which is the point of rendering one pixel.
    target: wgpu::Texture,
    depth: wgpu::Texture,
    /// The staging buffer the id is copied into.
    readback: wgpu::Buffer,
}

/// The edge-mark pass: the same uniforms and the same camera, drawing
/// every lane of an [`EdgeOverlay`] as lines over the solid.
///
/// **Marks that cannot be a tint.** A face mark is a patch the shaded
/// pass recognises by id; an edge has no patch, so its mark is
/// geometry — the drawn polyline, handed over as a line list in an
/// [`EdgeOverlay`] lane. The colour is not a new palette entry:
/// it is the theme's OWN mark for that lane composited over the
/// same base the shaded pass composites over (`Mark::over`'s mix, run
/// on the same probe/focus-tinted body), drawn UNSHADED. The line is
/// therefore that composited colour at full strength where the surface
/// is the same colour times its shading term, and the palette's
/// colourblind claim keeps covering exactly the colours it already
/// covers.
///
/// **Where that separation vanishes**, stated because an earlier form
/// of this note claimed it never did: the shading term is
/// `ambient + (1 − ambient) · lambert`, which reaches exactly 1 on a
/// facet facing the light head-on. A mark drawn over such a facet is
/// the same pixel value as the facet's own mark, and there the line is
/// legible by its position and its neighbours' shading rather than by
/// its own value. Every other orientation separates them, and the
/// primary distinction was always form — a one-pixel line over a
/// filled patch — rather than value.
///
/// **The marks are QUADS, not lines.** wgpu's core specification has
/// no line width, so a `LineList` mark is one physical pixel wide —
/// which on a hidpi screen is half a point, and which lands on a
/// marked edge only where the rasterizer's diamond-exit rule says it
/// does. The result reads as a dotted mark rather than a thin one:
/// segments a few pixels long, seen nearly end-on, drop most of their
/// pixels. So each segment is expanded into a screen-space quad here
/// — the CPU emits six vertices carrying BOTH endpoints, and
/// `vs_edge` offsets each corner along the segment's screen normal by
/// its lane's half width ([`lane_style`]). The width is in POINTS, so
/// a mark is the same thickness to the eye at any device pixel ratio.
///
/// The expansion is per segment and deliberately does not join them:
/// a polyline's corners are left as two overlapping quads rather than
/// mitred. On an opaque lane the overlap is invisible, and a mitre
/// needs the neighbouring segment's direction — which is a different
/// vertex format and a real amount of arithmetic for a join nobody
/// can see, and every lane is opaque.
///
/// **Lanes are drawn in [`EdgeLane::DRAW_ORDER`]**, one buffer in that
/// order ([`edge_vertices`]), and the pass writes no depth, so where
/// two lanes cover a pixel the later lane is on top. Within one draw
/// the output is merged in primitive order, which is what makes buffer
/// order a draw order at all.
struct EdgePass {
    pipeline: wgpu::RenderPipeline,
    /// The uploaded overlay, and the value it was built from — the
    /// upload trigger, compared rather than versioned because the
    /// overlay is small and is rebuilt (identically) every frame.
    uploaded: Option<EdgeGeometry>,
}

/// The buffers one [`EdgeOverlay`] became.
struct EdgeGeometry {
    positions: wgpu::Buffer,
    marks: wgpu::Buffer,
    vertices: u32,
    overlay: EdgeOverlay,
}

/// **An edge vertex's lane, as the code the shader reads**: the lane's
/// discriminant, which is its position in [`EdgeLane::DRAW_ORDER`]
/// because `vocabulary!` projects that list from the declaration in
/// declaration order (`every_lane_code_is_its_draw_position` holds it).
///
/// One numbering, so the code a vertex carries, the row of
/// [`Uniforms::edge_lanes`] it reads its style from, the arm of the
/// shader's colour switch it takes ([`lane_colour_switch`]) and the
/// order the lanes are drawn in are one list.
fn lane_code(lane: EdgeLane) -> u32 {
    lane as u32
}

/// The mask over an edge vertex's word that holds its [`lane_code`]:
/// the smallest all-ones mask every lane's code fits, so a lane added
/// to `EdgeLane` widens it rather than overflowing into the flag above.
const EDGE_LANE_MASK: u32 = (EdgeLane::DRAW_ORDER.len() as u32).next_power_of_two() - 1;
/// Set when this vertex's edge belongs to a free-moved instance, so
/// its mark composites over the probe-tinted body exactly as the
/// shaded pass's marks do (`EdgePass`'s note on the shared base).
/// The first bit above [`EDGE_LANE_MASK`], because it says something
/// orthogonal to which lane the vertex is in.
const EDGE_FLAG_PROBE: u32 = EDGE_LANE_MASK + 1;
/// Set by `vs_edge` on a segment drawn as a dot, for `fs_edge`: no
/// uploaded vertex carries it.
const EDGE_FLAG_DOT: u32 = EDGE_FLAG_PROBE << 1;

/// **The WGSL expression one lane's colour is**, over `base` — the body
/// colour, probe-tinted where the instance is free-moved.
///
/// [`lane_colour_switch`] writes one arm per lane from this.
fn lane_colour_wgsl(lane: EdgeLane) -> &'static str {
    match lane {
        // The picked marks: the theme's own mark, composited over the
        // base — `tint`, the same mix the shaded pass runs.
        EdgeLane::Selected | EdgeLane::SelectedOutline => "tint(base, uniforms.selected)",
        EdgeLane::Hovered | EdgeLane::HoveredOutline => "tint(base, uniforms.hovered)",
        EdgeLane::Held => "tint(base, uniforms.held)",
        EdgeLane::PairFirst | EdgeLane::GivenFirst | EdgeLane::OfferedFirst => {
            "tint(base, uniforms.pair[0])"
        }
        // A candidate is what the point seat may take, in its mark.
        EdgeLane::PairSecond
        | EdgeLane::GivenSecond
        | EdgeLane::OfferedSecond
        | EdgeLane::Candidate => "tint(base, uniforms.pair[1])",
        EdgeLane::Site => "tint(base, uniforms.site)",
        // A failed profile's loops stand in for what it did not make,
        // in the mark a stand-in body wears, over the same base.
        EdgeLane::StandIn => "tint(base, uniforms.stand_in)",
        // A preview is not in the document, and says so in the probe
        // mark — G3's "not committed" — over the same base.
        EdgeLane::Preview => "tint(base, uniforms.probe)",
        // NOT a tint: a profile is not material, so there is no body
        // colour for it to be a state of. It is drawn in the theme's
        // own colour for it, as stated.
        EdgeLane::Profile => "uniforms.profile.xyz",
        // Not a tint either, for the profile's reason.
        EdgeLane::Construction => "uniforms.construction.xyz",
    }
}

/// **`fs_edge`'s lane → colour switch, generated from the lanes**: one
/// `case` per lane in [`EdgeLane::DRAW_ORDER`], its code the lane's
/// [`lane_code`], its colour [`lane_colour_wgsl`].
///
/// WGSL requires a `default`, and no code reaches it — every code is
/// written by [`edge_vertices`] from a lane. It is drawn in
/// [`UNHANDLED_LANE_WGSL`], pure magenta, so a word that did reach it
/// would be the loudest thing on screen rather than a line quietly
/// wearing some other lane's colour.
fn lane_colour_switch() -> String {
    let mut out = String::from("switch lane {\n");
    for lane in EdgeLane::DRAW_ORDER {
        out.push_str(&format!(
            "        case {}u: {{ color = {}; }}\n",
            lane_code(lane),
            lane_colour_wgsl(lane)
        ));
    }
    out.push_str(&format!(
        "        default: {{ color = {UNHANDLED_LANE_WGSL}; }}\n    }}"
    ));
    out
}

/// The colour a lane code with no lane is drawn in; see
/// [`lane_colour_switch`].
const UNHANDLED_LANE_WGSL: &str = "vec3<f32>(1.0, 0.0, 1.0)";

/// **How loud one edge lane is drawn**: its width and its opacity.
#[derive(Clone, Copy, Debug, PartialEq)]
struct LaneStyle {
    /// Half the line's width, in POINTS — so a line is the same
    /// thickness to the eye on a hidpi screen as on a 1× one
    /// (`vs_edge` is handed the physical half-width, scaled by the
    /// frame's device pixel ratio).
    half_width_points: f32,
    /// How much of the line's colour covers what is under it, in
    /// `(0, 1]`: the pass blends `color · opacity + under · (1 −
    /// opacity)`.
    opacity: f32,
    /// Which of the line is not in its colour.
    cut: Cut,
    /// For a lane that shows through the solid, as an axis inside its
    /// part must, half the side of the dot a segment of no length is, in
    /// POINTS: such a lane's line is too thin for a dot of its own width
    /// to be seen. `None` for a lane the solid hides.
    ///
    /// Such a lane is edged on both sides in the body's own colour,
    /// [`GIVEN_CASING_POINTS`] wide, outside the widths stated here: it
    /// crosses faces marked in its own colour, and the edging is what it
    /// is seen against there.
    through: Option<f32>,
}

/// **Which of a line is not in its lane's colour**, its shape's half of
/// telling one lane from another.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    /// None of it.
    Solid,
    /// Its middle, this share of its width from the centre line out, in
    /// `(0, 1)`: two rails with a gap between them. The gap is drawn, in
    /// the body's colour in full shade, as dark as a face of it gets, so
    /// that the rails stand out and what lies along the line does not
    /// show between them.
    Hollow(f32),
    /// Every [`DASH_DRAWN`]-to-one part along it, a dash and its gap
    /// being this many POINTS long, to within a factor of √2 either way:
    /// the length is a power of two times the model's unit, so a dash
    /// keeps its place on the edge as the camera moves.
    ///
    /// Dashes are read along a line, so they are read as well where the
    /// body hides one side of it, as on a silhouette; rails there are one
    /// thin line.
    Dashed(f32),
}

impl Cut {
    /// The word [`Uniforms::edge_lanes`] carries: `0` for a solid line,
    /// the share left open for a hollow one, and less than zero, a dash
    /// and its gap in physical pixels, for a dashed one.
    fn lane(self, pixels_per_point: f32) -> f32 {
        match self {
            Self::Solid => 0.0,
            Self::Hollow(share) => share,
            Self::Dashed(points) => -points * pixels_per_point,
        }
    }
}

/// **Half the width of a mark, a profile or a preview, in POINTS** —
/// three points thick wherever it is drawn.
///
/// A judgement, and the range it sits in is narrow at both ends: much
/// above four points a mark's own width hides the short edges it is
/// marking, and below one point a line drops pixels along a shallow
/// slope. Three points is also roughly the weight of the chrome's own text,
/// which is what makes a mark findable at a glance without becoming the
/// loudest thing in the picture.
///
/// **One lane is past that bound on purpose: a failure's site**, six
/// points ([`SITE_EDGE_HALF_WIDTH_POINTS`]). It is not a mark of an edge
/// but a band around one, drawn under the marks so a picked site edge
/// shows its pick down the middle; what it covers is the site's own
/// legs, and of a short edge beside them at most the band's overhang.
/// A failed profile's lit point is a cross in that lane, its arms
/// [`TIP_MARK_PX`](crate::sketch::TIP_MARK_PX)·√2 long — about 28 points
/// against the band's 6, so it reads as a cross at any device scale.
const EDGE_MARK_HALF_WIDTH_POINTS: f32 = 1.5;

/// **Half the width of a held edge, in POINTS** — the edge half of the
/// held mark's shape (`crate::marks::Held`): a hollow line, two rails
/// with [`HELD_EDGE_HOLLOW`] of the width open between them.
///
/// Wider than a mark so that each rail keeps at least half a point: a
/// rail thinner than that drops pixels along a shallow line. The
/// selected mark, drawn over it where an
/// edge is both, then leaves a sliver of each rail showing beside it.
const HELD_EDGE_HALF_WIDTH_POINTS: f32 = 2.0;

/// **Half a failure site's width, in points**: wider than a pick's mark
/// ([`EDGE_MARK_HALF_WIDTH_POINTS`]), which is drawn over it, so a
/// picked site edge shows the pick down its middle and the site either
/// side (`crate::marks::EdgeLane`).
const SITE_EDGE_HALF_WIDTH_POINTS: f32 = 3.0;

/// **Half the width of a pair's line, in points**: wider than a pick's
/// mark, which is drawn over it, so a hovered edge that is already a
/// seat still shows its role either side.
const PAIR_EDGE_HALF_WIDTH_POINTS: f32 = 2.5;

/// **Half the side of the dot a candidate vertex is, in points**
/// ([`crate::marks::Held::candidates`]): big enough to aim at, and small
/// enough that the corners of a small part stay apart.
const CANDIDATE_HALF_WIDTH_POINTS: f32 = 3.0;

/// **Half the width of what a seat takes of an entity, in points**
/// ([`crate::marks::given`]): thinner than any mark, since it is no part
/// of the body.
const GIVEN_HALF_WIDTH_POINTS: f32 = 0.75;

/// How wide the edging either side of what a seat takes is, in points
/// ([`LaneStyle::through`]).
const GIVEN_CASING_POINTS: f32 = 1.0;

/// **A dash and gap of what a click would give, in points**, where what a
/// seat holds is solid ([`crate::marks::EdgeOverlay::offered`]).
const OFFERED_DASH_POINTS: f32 = 9.0;

/// How much of the side of a dashed lane's dot is left open: a ring,
/// where a solid lane's dot is filled.
const DOT_HOLLOW: f32 = 0.5;

/// **Half the side of the dot a given point is, in points**, and of the
/// ones at a given axis's ends ([`LaneStyle::through`]).
const GIVEN_POINT_HALF_WIDTH_POINTS: f32 = 3.0;

/// **A dash of a pair's first role and the gap after it, in points**:
/// long enough that a dash reads as one beside a line five points wide,
/// and short enough that an edge of a small part shows two.
const PAIR_DASH_POINTS: f32 = 11.0;

/// How much of a dash and its gap is the dash.
const DASH_DRAWN: f32 = 0.62;

/// How much of a held edge's width is the gap between its rails.
const HELD_EDGE_HOLLOW: f32 = 0.5;

/// **One stripe of a held face, in POINTS**, measured along a row of
/// pixels — the face half of the held mark's shape
/// (`crate::marks::Held`): diagonal stripes of the held mark
/// alternating with the face's own colour.
///
/// Wide enough to read as stripes rather than as a flat half-strength
/// tint at a normal viewing distance, and narrow enough that a small
/// face still shows two of them.
const HELD_STRIPE_POINTS: f32 = 4.0;

// The shaded pass carries one uniform lane per held face, four to a
// `vec4<u32>`; a fifth held face is refused here rather than dropped.
const _: () = assert!(
    crate::marks::HELD_FACES <= 4,
    "Uniforms::held_ids has four lanes, and a held face past them would draw nothing"
);

// A pair role's faces are one `vec4<u32>` of the uniforms' WGSL mirror.
const _: () = assert!(
    crate::marks::PAIR_FACES == 4,
    "Uniforms::pair_ids has four lanes a role in the shader"
);

/// **Each lane's style.** One match, so a lane cannot be added
/// without being given one.
///
/// Profiles, previews and marks are drawn at a mark's width and fully
/// opaque: a translucent profile would take on the colour of whatever
/// it crossed, and a profile's colour is what says which lane it is in.
/// The held mark is wider and hollow (`crate::marks::Held`); a
/// failure's site is wider still, a solid band the picks are drawn
/// inside ([`SITE_EDGE_HALF_WIDTH_POINTS`]). A pair's first role is
/// dashed and its second solid, so the two are told apart without their
/// colours (`crate::marks::PairRole`). What a seat takes of an entity is
/// a thin line shown through the solid ([`GIVEN_HALF_WIDTH_POINTS`]),
/// solid once a seat holds it and dashed while a click would give it.
fn lane_style(lane: EdgeLane) -> LaneStyle {
    match lane {
        EdgeLane::Held => LaneStyle {
            half_width_points: HELD_EDGE_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Hollow(HELD_EDGE_HOLLOW),
            through: None,
        },
        EdgeLane::PairFirst => LaneStyle {
            half_width_points: PAIR_EDGE_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Dashed(PAIR_DASH_POINTS),
            through: None,
        },
        EdgeLane::PairSecond => LaneStyle {
            half_width_points: PAIR_EDGE_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Solid,
            through: None,
        },
        EdgeLane::Candidate => LaneStyle {
            half_width_points: CANDIDATE_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Solid,
            through: None,
        },
        EdgeLane::GivenFirst | EdgeLane::GivenSecond => LaneStyle {
            half_width_points: GIVEN_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Solid,
            through: Some(GIVEN_POINT_HALF_WIDTH_POINTS),
        },
        EdgeLane::OfferedFirst | EdgeLane::OfferedSecond => LaneStyle {
            half_width_points: GIVEN_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Dashed(OFFERED_DASH_POINTS),
            through: Some(GIVEN_POINT_HALF_WIDTH_POINTS),
        },
        EdgeLane::Site => LaneStyle {
            half_width_points: SITE_EDGE_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Solid,
            through: None,
        },
        EdgeLane::Profile
        | EdgeLane::StandIn
        | EdgeLane::Construction
        | EdgeLane::Preview
        | EdgeLane::HoveredOutline
        | EdgeLane::SelectedOutline
        | EdgeLane::Hovered
        | EdgeLane::Selected => LaneStyle {
            half_width_points: EDGE_MARK_HALF_WIDTH_POINTS,
            opacity: 1.0,
            cut: Cut::Solid,
            through: None,
        },
    }
}

/// One vertex of an expanded edge mark: the segment it belongs to,
/// twice over, plus which corner of the quad this is.
///
/// **Both endpoints on every vertex** — the shader needs the
/// segment's screen DIRECTION to know which way to offset, and a
/// vertex that carried only its own position could not compute one.
/// The cost is the duplication (two endpoints per vertex instead of
/// one, six vertices per segment instead of two); the marks are a
/// handful of edges, so it buys correctness for nothing that matters.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct SegmentVertex {
    /// The segment's first endpoint, world space.
    a: [f32; 3],
    /// Its second endpoint, world space.
    b: [f32; 3],
    /// How far along its line each endpoint is, in world units: a line
    /// is the run of segments each starting where the last ended.
    along: [f32; 2],
    /// The corner code: bit 0 picks the endpoint (`b` when set), bit
    /// 1 picks the side of the segment (the negative normal when
    /// set). Decoded in `vs_edge`, which is why the two bits are
    /// documented here and not spelled twice.
    corner: u32,
}

/// The corner codes of one quad, as two triangles.
///
/// Order is `(a+, a−, b+)` then `(b+, a−, b−)` — consistent winding
/// is not load-bearing (the pipeline culls nothing, because a mark
/// seen from behind is still a mark) but a coherent order is what
/// makes the two triangles a quad rather than a bow tie.
const QUAD_CORNERS: [u32; 6] = [0, 2, 1, 1, 2, 3];

/// The edge pass's depth nudge: a dimensionless multiplicative lift
/// applied to clip-space z in `vs_edge`, before the perspective
/// divide. Depth is reversed (`Camera::projection_matrix`), so a
/// LARGER z is nearer the eye.
///
/// Applied in the vertex shader, not as pipeline `DepthBiasState`:
/// WebGPU validation forbids a depth bias on non-triangle topology,
/// so a line pipeline that asks for one refuses to build at all. On a
/// float depth buffer the lift is worth a handful of quanta at
/// every depth — an f32's ulp steps per binade, so `z * k * 2^-23`
/// lands between k/2 and k quanta depending on where `z` sits within
/// its binade — never exactly "k quanta", but enough either way to
/// clear the shared-position z-fight.
///
/// **Eyeballed, and there is no measurement behind it**: the lines lie
/// exactly on the surface (they share its positions), so a nudge
/// toward the eye large enough to clear a few depth quanta is enough,
/// and one large enough to lift a mark off a NEIGHBOURING surface
/// would be a bug. A handful of quanta rather than the fixed-function
/// era's two, because a vertex-shader nudge has no slope-scaled half —
/// the extra quanta stand in for what `slope_scale` gave a line lying
/// on a steeply-angled facet. The pass writes no depth, so an
/// over-large lift could only make a mark show through geometry it
/// should not — which is the reason to keep it minimal rather than to
/// tune it.
///
/// The CPU pick lane answers the same coincident-edge-over-its-own-face
/// question with no margin of its own: its occlusion probe
/// (`crate::pickindex::PickIndex::edge_at_for`) offers the chord point
/// to the kernel's band order beside the faces, and the point lies on
/// its own faces' triangles, so they never hide it. A depth buffer
/// holds no band to order by, which is why this lane needs a lift and
/// that one does not.
///
/// **A quad, unlike a line, reaches ONTO the facets its edge
/// divides** — which is what sets the magnitude. On a concave edge
/// the neighbouring facet is nearer the eye than the shared chord, so
/// without enough nudge the outer half of a mark fails the depth test
/// and the mark thins on exactly the edges width was buying. The
/// nudge is still small enough that a mark cannot climb over
/// unrelated geometry: the pass writes no depth, so the worst an
/// over-large lift could do is show a mark through a surface in
/// front of it, and at 1e-5 relative that surface would have to be
/// within a thousandth of a percent of the edge's own depth.
const EDGE_CLIP_Z_LIFT: f32 = 1.0e-5;

struct Geometry {
    positions: wgpu::Buffer,
    normals: wgpu::Buffer,
    ids: wgpu::Buffer,
    /// Per-corner display flags (`SceneMesh::FLAG_PROBE`): the G3
    /// distinctness value, painted as the probe tint below.
    flags: wgpu::Buffer,
    /// How many vertices one pass over these buffers draws — the
    /// scene's corner count, which is [`corner_count`]'s answer for
    /// the [`SceneMesh`] they were built from.
    corners: u32,
    /// Which scene these buffers hold. The app bumps it whenever it
    /// rebuilds the mesh; a mismatch here is the upload trigger.
    revision: u64,
}

/// **A vertex table's length as a draw range, or `None` when it is
/// not one.**
///
/// `wgpu` counts vertices in `u32` and a Rust table counts them in
/// `usize`, so the cast can fail — and its failure arm has to be a
/// refusal rather than a number. `u32::MAX` is a corner count no
/// caller here computed, in the field that carries the one they did:
/// a draw over it reads a range the buffers do not hold, which is the
/// one answer a length is asked for in order to avoid.
///
/// **Not reachable on a machine this runs on, and the bound is
/// memory rather than code.** `u32::MAX + 1` corners is `2^32`
/// positions at three `f32` each — 51.5 GB before normals, ids or
/// flags — and `scene::TRIANGLE_BUDGET` is a starting point rather
/// than a cap, so nothing in the crate bounds the count; the
/// allocation does. This is the door stating what it can answer, not
/// a repair of a live defect.
fn draw_range(len: usize) -> Option<u32> {
    u32::try_from(len).ok()
}

/// How many vertices one pass over `scene` draws, or `None` when the
/// scene's corner table is longer than a draw range
/// ([`draw_range`]).
///
/// **The scene is non-indexed geometry** — [`SceneMesh`]'s own
/// contract: every triangle emits its own three corners, so nothing
/// is shared and the draw range is the corner table's own length.
/// This is the only place that number is derived, so the two passes
/// over one scene cannot draw different ranges of it.
fn corner_count(scene: &SceneMesh) -> Option<u32> {
    draw_range(scene.positions().len())
}

impl ViewportRenderer {
    /// Build the pipeline. Called once, at application start, with the
    /// render state `eframe` hands the app.
    pub(crate) fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("viewer_scene_shader"),
            source: wgpu::ShaderSource::Wgsl(shader_source(target_format).into()),
        });
        let bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("viewer_scene_uniforms_layout"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: wgpu::BufferSize::new(UNIFORM_BYTES),
                },
                count: None,
            }],
        });
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("viewer_scene_uniforms"),
            size: UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("viewer_scene_uniforms_bind_group"),
            layout: &bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("viewer_scene_pipeline_layout"),
            bind_group_layouts: &[Some(&bind_group_layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("viewer_scene_pipeline"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![1 => Float32x3],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![2 => Uint32],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![3 => Uint32],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // See the module docs: back faces are culled.
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let depth_reset = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("viewer_depth_reset_pipeline"),
            // Derived from the entry points, which bind nothing.
            layout: None,
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("vs_depth_reset"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Always),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("fs_depth_reset"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                // The pass's colour target, written by nobody: this
                // draw is for the depth it leaves behind.
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: None,
                    write_mask: wgpu::ColorWrites::empty(),
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let id = IdPass::new(device, &module, &bind_group_layout, &layout);
        let edges = EdgePass::new(device, &module, &layout, target_format);
        Self {
            pipeline,
            depth_reset,
            uniforms,
            bind_group,
            geometry: None,
            id,
            edges,
        }
    }

    /// Upload `scene` if the buffers do not already hold `revision`.
    ///
    /// **A scene with no draw range is not uploaded**: the uploaded
    /// buffers are dropped and nothing is drawn, which is the answer
    /// the passes already have for a scene that is not there
    /// ([`corner_count`]). Uploading it and drawing `u32::MAX`
    /// vertices out of a shorter buffer is the alternative, and that
    /// is a range no caller computed.
    fn ensure_geometry(&mut self, device: &wgpu::Device, scene: &SceneMesh, revision: u64) {
        if self
            .geometry
            .as_ref()
            .is_some_and(|uploaded| uploaded.revision == revision)
        {
            return;
        }
        let Some(corners) = corner_count(scene) else {
            self.geometry = None;
            return;
        };
        let positions = create_init_buffer(
            device,
            "viewer_scene_positions",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(scene.positions()),
        );
        let normals = create_init_buffer(
            device,
            "viewer_scene_normals",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(scene.normals()),
        );
        let ids = create_init_buffer(
            device,
            "viewer_scene_ids",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(scene.ids()),
        );
        let flags = create_init_buffer(
            device,
            "viewer_scene_flags",
            wgpu::BufferUsages::VERTEX,
            bytemuck::cast_slice(scene.flags()),
        );
        self.geometry = Some(Geometry {
            positions,
            normals,
            ids,
            flags,
            corners,
            revision,
        });
    }

    /// Render the id pass for one cursor and read the id back.
    ///
    /// `cursor_ndc` is the cursor's position in normalized device
    /// coordinates within the viewport pane, and `viewport_px` its
    /// size in physical pixels — together they say which source pixel
    /// [`cursor_projection`] blows up to fill the 1×1 target.
    ///
    /// **A blocking readback, deliberately.** A pick is a question the
    /// user just asked and the answer is four bytes; an asynchronous
    /// path would buy a frame of latency back at the cost of a second
    /// state machine spanning frames, for a query that only runs when
    /// the cursor moves inside the viewport. A device that cannot be
    /// waited on is asked nothing ([`ID_PASS_ASKED`]).
    ///
    /// **Nothing to draw is an answer**: [`IdMap::NOTHING`], the word
    /// the pass would have read over an empty picture, so the reader
    /// is told the cursor is over no geometry, which is true of the
    /// picture on screen. A device that refuses the wait or a mapping
    /// that fails is NO answer, and is the [`ReadbackFault`] it is.
    ///
    /// **Every exit leaves the readback buffer clean**
    /// ([`release_after`]): unmapped after a read, rebuilt after a
    /// fault. So a fault is this query's outcome only, and the next
    /// query's copy does not meet a buffer still mapped.
    fn read_id_at(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        cursor_ndc: [f32; 2],
        viewport_px: [f32; 2],
        view_projection: &[[f32; 4]; 4],
    ) -> Result<u32, ReadbackFault> {
        let Some(geometry) = self
            .geometry
            .as_ref()
            .filter(|geometry| geometry.corners > 0)
        else {
            return Ok(IdMap::NOTHING);
        };
        queue.write_buffer(
            &self.id.uniforms,
            0,
            bytemuck::bytes_of(&Uniforms {
                view_projection: cursor_projection(view_projection, cursor_ndc, viewport_px),
                // Every shading lane zeroed: `fs_id` returns an
                // identity and reads none of them.
                light_direction: [0.0; 4],
                base_color: [0.0; 4],
                highlight: [0; 4],
                held_ids: [0; 4],
                pair_ids: Default::default(),
                selected: [0.0; 4],
                hovered: [0.0; 4],
                probe: [0.0; 4],
                focus: [0.0; 4],
                outside: [0.0; 4],
                stand_in: [0.0; 4],
                faded: [0.0; 4],
                site: [0.0; 4],
                held: [0.0; 4],
                pair: Default::default(),
                profile: [0.0; 4],
                construction: [0.0; 4],
                screen: [0.0; 4],
                edge_lanes: [[0.0; 4]; EdgeLane::DRAW_ORDER.len()],
            }),
        );
        let color_view = self
            .id
            .target
            .create_view(&wgpu::TextureViewDescriptor::default());
        let depth_view = self
            .id
            .depth
            .create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("viewer_id_pass"),
        });
        {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("viewer_id_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &color_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        // Cleared to `IdMap::NOTHING`: a miss is a
                        // value the pass writes, not an inference.
                        load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        // Reversed depth: 0 is infinitely far.
                        load: wgpu::LoadOp::Clear(0.0),
                        store: wgpu::StoreOp::Discard,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            pass.set_pipeline(&self.id.pipeline);
            pass.set_bind_group(0, &self.id.bind_group, &[]);
            pass.set_vertex_buffer(0, geometry.positions.slice(..));
            pass.set_vertex_buffer(1, geometry.ids.slice(..));
            pass.draw(0..geometry.corners, 0..1);
        }
        encoder.copy_texture_to_buffer(
            wgpu::TexelCopyTextureInfo {
                texture: &self.id.target,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            wgpu::TexelCopyBufferInfo {
                buffer: &self.id.readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(COPY_ROW_ALIGNMENT as u32),
                    rows_per_image: Some(1),
                },
            },
            wgpu::Extent3d {
                width: 1,
                height: 1,
                depth_or_array_layers: 1,
            },
        );
        queue.submit(std::iter::once(encoder.finish()));
        let read = self.map_and_read(device);
        // Every exit leaves the readback Idle, or the next query's copy
        // into it fails `queue.submit` (`BufferStillMapped`), which with
        // no uncaptured-error handler installed panics the UI thread.
        match release_after(&read) {
            Release::Unmap => self.id.readback.unmap(),
            Release::Rebuild => self.id.readback = IdPass::readback(device),
        }
        read
    }

    /// Map the id readback after the pass's copy and read its id,
    /// leaving the buffer as the outcome left it: mapped on `Ok`, in
    /// whatever state the device left it on a fault ([`release_after`]
    /// says what is done with it).
    fn map_and_read(&self, device: &wgpu::Device) -> Result<u32, ReadbackFault> {
        let (sent, mapped) = std::sync::mpsc::channel();
        self.id
            .readback
            .slice(..)
            .map_async(wgpu::MapMode::Read, move |outcome| {
                // The receiver outlives the wait below, so a send can
                // only fail once nobody is left to read the outcome.
                let _ = sent.send(outcome);
            });
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|error| ReadbackFault::Wait(error.to_string()))?;
        map_outcome(mapped.try_recv())?;
        let view = self
            .id
            .readback
            .slice(..)
            .get_mapped_range()
            .map_err(|error| ReadbackFault::Map(error.to_string()))?;
        id_in(&view)
    }
}

/// **What the map callback said**, as the readback's fault when it
/// said anything but success. The callback's own error is the device's
/// word for a mapping it refused, so it is carried, not discarded: a
/// later `get_mapped_range` refusal would only say the buffer is not
/// mapped, which is the consequence and not the reason.
fn map_outcome(
    outcome: Result<Result<(), wgpu::BufferAsyncError>, std::sync::mpsc::TryRecvError>,
) -> Result<(), ReadbackFault> {
    match outcome {
        Ok(Ok(())) => Ok(()),
        Ok(Err(error)) => Err(ReadbackFault::Map(error.to_string())),
        Err(std::sync::mpsc::TryRecvError::Empty) => Err(ReadbackFault::Map(
            "the mapping had not completed when the wait returned".to_owned(),
        )),
        Err(std::sync::mpsc::TryRecvError::Disconnected) => Err(ReadbackFault::Map(
            "the mapping was dropped without an outcome".to_owned(),
        )),
    }
}

/// **What a readback leaves to be done with its buffer.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Release {
    /// The buffer mapped and was read: unmap it.
    Unmap,
    /// The readback failed somewhere between the wait and the read,
    /// so the buffer's state is the device's: still pending a map (a
    /// refused wait), mapped (a short mapping), or idle (a refused
    /// mapping). Unmapping is wrong for an idle buffer (its unmap is
    /// itself a validation error, which panics as the copy would), so
    /// the buffer is replaced instead; dropping a buffer is allowed in
    /// any state.
    Rebuild,
}

/// The [`Release`] a readback's outcome calls for: a fault never
/// leaves the buffer to the next query.
fn release_after(read: &Result<u32, ReadbackFault>) -> Release {
    match read {
        Ok(_) => Release::Unmap,
        Err(_) => Release::Rebuild,
    }
}

/// **The id a mapped readback holds**: its first four bytes, little
/// endian, which is where the copy put the target's one texel. A
/// mapping shorter than that holds no id and is a [`ReadbackFault`],
/// never the clear value.
fn id_in(mapped: &[u8]) -> Result<u32, ReadbackFault> {
    mapped
        .first_chunk::<4>()
        .map(|bytes| u32::from_le_bytes(*bytes))
        .ok_or(ReadbackFault::Short { len: mapped.len() })
}

impl IdPass {
    /// Build the id pipeline and its 1×1 targets.
    ///
    /// Shares the shaded pass's shader module, bind-group layout and
    /// pipeline layout: the two passes read the same uniform block and
    /// differ only in their entry points and their attachments.
    fn new(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        bind_group_layout: &wgpu::BindGroupLayout,
        layout: &wgpu::PipelineLayout,
    ) -> Self {
        let uniforms = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("viewer_id_uniforms"),
            size: UNIFORM_BYTES,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("viewer_id_uniforms_bind_group"),
            layout: bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniforms.as_entire_binding(),
            }],
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("viewer_id_pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_id"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 12,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![0 => Float32x3],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![2 => Uint32],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                // The shaded pass's cull, so a face that is drawn is a
                // face that can be picked and one that is not cannot.
                cull_mode: Some(wgpu::Face::Back),
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: Some(true),
                depth_compare: Some(wgpu::CompareFunction::Greater),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_id"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: ID_FORMAT,
                    blend: None,
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let extent = wgpu::Extent3d {
            width: 1,
            height: 1,
            depth_or_array_layers: 1,
        };
        let target = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("viewer_id_target"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: ID_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let depth = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("viewer_id_depth"),
            size: extent,
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: DEPTH_FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        });
        Self {
            pipeline,
            uniforms,
            bind_group,
            target,
            depth,
            readback: Self::readback(device),
        }
    }

    /// The staging buffer the id is copied into: one copy row, read
    /// back by the host. Built again whenever a readback fails
    /// ([`Release::Rebuild`]).
    fn readback(device: &wgpu::Device) -> wgpu::Buffer {
        device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("viewer_id_readback"),
            size: COPY_ROW_ALIGNMENT,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        })
    }
}

impl EdgePass {
    /// Build the line pipeline. Shares the shaded pass's shader module
    /// and pipeline layout — same uniforms, same camera, different
    /// topology and entry points.
    fn new(
        device: &wgpu::Device,
        module: &wgpu::ShaderModule,
        layout: &wgpu::PipelineLayout,
        target_format: wgpu::TextureFormat,
    ) -> Self {
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("viewer_edge_pipeline"),
            layout: Some(layout),
            vertex: wgpu::VertexState {
                module,
                entry_point: Some("vs_edge"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: core::mem::size_of::<SegmentVertex>() as u64,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![
                            0 => Float32x3, 1 => Float32x3, 4 => Float32x2, 2 => Uint32,
                        ],
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: 4,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &wgpu::vertex_attr_array![3 => Uint32],
                    }),
                ],
            },
            primitive: wgpu::PrimitiveState {
                // Triangles, because a mark is a quad now: see
                // `EdgePass`'s note on why a line cannot be widened.
                topology: wgpu::PrimitiveTopology::TriangleList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                unclipped_depth: false,
                polygon_mode: wgpu::PolygonMode::Fill,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                // Tested against the solid so a mark on the far side
                // of a body stays hidden, but never written: a mark is
                // not geometry, and a line that occluded the surface
                // it lies on would change what the picture says is
                // there.
                depth_write_enabled: Some(false),
                // The polyline's chord points ARE mesh positions the
                // triangles share, so a mark lands exactly on the
                // surface's own depth: `GreaterEqual` plus the vertex
                // shader's `EDGE_CLIP_Z_LIFT` nudge is what keeps it
                // from z-fighting with the facet it borders. The
                // nudge stays in the shader rather than moving to
                // `DepthBiasState` now that the topology would admit
                // one: the widened quad needs the SAME depth its
                // endpoints have (see `EDGE_CLIP_Z_LIFT`), and a
                // slope-scaled bias over a quad that is flat in
                // screen space is not that.
                depth_compare: Some(wgpu::CompareFunction::GreaterEqual),
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module,
                entry_point: Some("fs_edge"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                // Blended, for the lanes that are drawn translucent
                // (`lane_style`): straight alpha, the fragment's alpha
                // being its lane's opacity. An opaque lane writes
                // alpha 1 and so replaces what is under it exactly as
                // an unblended pass would.
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::COLOR,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        Self {
            pipeline,
            uploaded: None,
        }
    }

    /// Upload `overlay` if the uploaded buffers do not already hold it.
    ///
    /// Compared rather than versioned: the overlay is a handful of
    /// segments, recomputed identically every frame from state that
    /// lives in one place, and a revision counter beside it would be a
    /// second thing to keep true.
    fn ensure_geometry(&mut self, device: &wgpu::Device, overlay: &EdgeOverlay) {
        if self
            .uploaded
            .as_ref()
            .is_some_and(|uploaded| uploaded.overlay == *overlay)
        {
            return;
        }
        if overlay.is_empty() {
            self.uploaded = None;
            return;
        }
        let (positions, marks) = edge_vertices(overlay);
        // The same refusal as the scene's, for the same reason: a
        // vertex table longer than a draw range has no draw, and
        // `u32::MAX` would be a count this function did not compute.
        let Some(vertices) = draw_range(positions.len()) else {
            self.uploaded = None;
            return;
        };
        self.uploaded = Some(EdgeGeometry {
            positions: create_init_buffer(
                device,
                "viewer_edge_positions",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&positions),
            ),
            marks: create_init_buffer(
                device,
                "viewer_edge_marks",
                wgpu::BufferUsages::VERTEX,
                bytemuck::cast_slice(&marks),
            ),
            vertices,
            overlay: overlay.clone(),
        });
    }
}

/// **One overlay as the edge pass's vertices**: the quads' corners, and
/// each corner's word (its [`lane_code`] and probe flag), lane by lane
/// in [`EdgeLane::DRAW_ORDER`] — so the buffer order IS the draw order,
/// and the lane drawn last is the one on top.
///
/// Six vertices per SEGMENT, not one per endpoint: the quad is
/// `QUAD_CORNERS` — two triangles over the four corners the shader
/// derives from the segment's own screen direction.
fn edge_vertices(overlay: &EdgeOverlay) -> (Vec<SegmentVertex>, Vec<u32>) {
    let segments = overlay.segments();
    let mut positions: Vec<SegmentVertex> = Vec::with_capacity(segments * QUAD_CORNERS.len());
    let mut marks: Vec<u32> = Vec::with_capacity(positions.capacity());
    for lane in EdgeLane::DRAW_ORDER {
        // Only the mark lanes can belong to a free-moved instance
        // ([`EdgeOverlay::probed`]): a preview and a profile are placed
        // by nothing, so the flag stays clear and the lane
        // supplies its colour outright.
        let word = if overlay.probed(lane) {
            lane_code(lane) | EDGE_FLAG_PROBE
        } else {
            lane_code(lane)
        };
        // `chunks_exact(2)`: the overlay is a LINE LIST, so a trailing
        // odd position is not half a segment to draw — it is a
        // producer bug, and drawing nothing for it is the quiet half
        // of failing loud at the producer.
        let mut line: Option<([f32; 3], f32)> = None;
        for pair in overlay.lane(lane).chunks_exact(2) {
            let [a, b] = [pair[0], pair[1]];
            let from = line.filter(|(end, _)| *end == a).map_or(0.0, |(_, at)| at);
            let to = from
                + (0..3)
                    .map(|axis| (b[axis] - a[axis]) * (b[axis] - a[axis]))
                    .sum::<f32>()
                    .sqrt();
            line = Some((b, to));
            for corner in QUAD_CORNERS {
                positions.push(SegmentVertex {
                    a,
                    b,
                    along: [from, to],
                    corner,
                });
                marks.push(word);
            }
        }
    }
    (positions, marks)
}

/// Create a buffer and fill it, without `wgpu::util` (which would be
/// a second crate for one function).
fn create_init_buffer(
    device: &wgpu::Device,
    label: &str,
    usage: wgpu::BufferUsages,
    contents: &[u8],
) -> wgpu::Buffer {
    // `mapped_at_creation` requires a non-zero size that is a
    // multiple of wgpu's 4-byte copy alignment; an empty scene gets a
    // pad buffer and a zero-length draw rather than a device error.
    let size = ((contents.len() as u64).div_ceil(4) * 4).max(4);
    let buffer = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some(label),
        size,
        usage,
        mapped_at_creation: true,
    });
    // A mapping failure on a buffer created `mapped_at_creation` is a
    // wgpu-side bug rather than an input-reachable state; the zeroed
    // buffer that results draws nothing, never garbage.
    if !contents.is_empty()
        && let Ok(mut mapped) = buffer.slice(..).get_mapped_range_mut()
    {
        mapped.slice(..contents.len()).copy_from_slice(contents);
    }
    buffer.unmap();
    buffer
}

/// One frame's worth of what the viewport needs: which scene, where
/// the camera is, what is marked, and — when the frame asks one — the
/// id query.
pub(crate) struct ViewportCallback {
    /// The scene to draw. `Arc` because the callback outlives the
    /// `update` call that built it.
    pub(crate) scene: Arc<SceneMesh>,
    /// Which scene this is; the upload trigger.
    pub(crate) revision: u64,
    /// `projection · view`, column-major, already `f32`.
    pub(crate) view_projection: [[f32; 4]; 4],
    /// Unit vector the light travels along, world space.
    pub(crate) light_direction: [f32; 3],
    /// The palette this frame draws with. The whole value, because
    /// the body colour, the ambient term and the marks are one
    /// decision and a pass that took them separately could be handed
    /// halves of two different themes.
    pub(crate) theme: Theme,
    /// The pane's size in physical pixels, and how many of those go
    /// to a point — what the edge pass measures its lines' widths
    /// against ([`lane_style`]).
    pub(crate) viewport_px: [f32; 2],
    /// The frame's device pixel ratio; see
    /// [`ViewportCallback::viewport_px`].
    pub(crate) pixels_per_point: f32,
    /// What to mark — patch ids and edge lanes — as the viewport's one
    /// door made it (`crate::pane::viewport::frame_marks`), handed
    /// straight through: **no marking decision is taken here**.
    pub(crate) marks: Composed,
    /// The cursor to run the id pass at, in normalized device
    /// coordinates within the pane, with the pane's size in physical
    /// pixels. `None` on a frame that asks no id question, which is
    /// most of them.
    pub(crate) id_query: Option<IdQuery>,
}

/// One id-buffer question, and where its answer goes.
///
/// The answer travels back through an [`IdChannel`] rather than through
/// `egui_wgpu`'s resources, which says why.
///
/// `serial` is echoed into the [`IdReply`] so the application can tell
/// this frame's answer from the previous one's — an id of `NOTHING` is
/// a real answer, so "unchanged" cannot stand in for "not yet run".
pub(crate) struct IdQuery {
    /// The cursor in normalized device coordinates within the pane.
    pub(crate) cursor_ndc: [f32; 2],
    /// The pane's size in physical pixels.
    pub(crate) viewport_px: [f32; 2],
    /// This query's serial.
    pub(crate) serial: u32,
    /// Where the reply goes once the pass has run.
    pub(crate) answer: IdChannel,
}

impl IdQuery {
    /// Post `read` as this query's reply, as it is: an id, or the
    /// readback's fault. This is the one place the pass's outcome
    /// meets the channel, so no fault is folded into an id on the way.
    fn reply(&self, read: Result<u32, ReadbackFault>) {
        self.answer.post(IdReply {
            serial: self.serial,
            read,
        });
    }
}

impl ViewportCallback {
    /// The uniform block: the matrix, the light direction, the base
    /// colour with the ambient term in its fourth lane, the highlight
    /// and held ids, and the theme's marks.
    ///
    /// **A struct that mirrors the WGSL declaration, not a flat block
    /// written by index.** The earlier shape wrote each scalar through
    /// `block.get_mut(i)` at indices that are statically in range — so
    /// an index error would have silently left a *zeroed* lane, and a
    /// zeroed matrix row or colour is an unlit or invisible viewport
    /// with no error anywhere. Named fields cannot miss a lane.
    fn block(&self) -> Uniforms {
        let [lx, ly, lz] = self.light_direction;
        let [r, g, b] = crate::theme::linear(self.theme.body);
        let highlight = self.marks.highlight();
        Uniforms {
            view_projection: self.view_projection,
            light_direction: [lx, ly, lz, 0.0],
            base_color: [r, g, b, self.theme.ambient.get()],
            highlight: [
                highlight.selected,
                highlight.hovered,
                highlight.selected_second,
                highlight.hovered_second,
            ],
            held_ids: {
                let mut lanes = [IdMap::NOTHING; 4];
                for (lane, id) in lanes.iter_mut().zip(highlight.held) {
                    *lane = id;
                }
                lanes
            },
            pair_ids: highlight.pairs,
            selected: mark_lane(self.theme.selected),
            hovered: mark_lane(self.theme.hovered),
            probe: mark_lane(self.theme.probe),
            focus: mark_lane(self.theme.focus),
            outside: mark_lane(self.theme.outside),
            stand_in: mark_lane(self.theme.stand_in),
            faded: mark_lane(self.theme.faded()),
            site: mark_lane(self.theme.site),
            held: mark_lane(self.theme.held()),
            pair: self.theme.pair.map(mark_lane),
            profile: {
                let [r, g, b] = crate::theme::linear(self.theme.profile);
                [r, g, b, 0.0]
            },
            construction: {
                let [r, g, b] = crate::theme::linear(self.theme.construction);
                [r, g, b, 0.0]
            },
            screen: [
                self.viewport_px[0],
                self.viewport_px[1],
                HELD_STRIPE_POINTS * self.pixels_per_point,
                self.pixels_per_point,
            ],
            edge_lanes: EdgeLane::DRAW_ORDER.map(|lane| {
                let style = lane_style(lane);
                [
                    style.half_width_points * self.pixels_per_point,
                    style.opacity,
                    style.cut.lane(self.pixels_per_point),
                    style.through.unwrap_or(0.0) * self.pixels_per_point,
                ]
            }),
        }
    }
}

impl egui_wgpu::CallbackTrait for ViewportCallback {
    fn prepare(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        _screen_descriptor: &egui_wgpu::ScreenDescriptor,
        _encoder: &mut wgpu::CommandEncoder,
        resources: &mut egui_wgpu::CallbackResources,
    ) -> Vec<wgpu::CommandBuffer> {
        if let Some(renderer) = resources.get_mut::<ViewportRenderer>() {
            renderer.ensure_geometry(device, &self.scene, self.revision);
            renderer.edges.ensure_geometry(device, self.marks.edges());
            queue.write_buffer(&renderer.uniforms, 0, bytemuck::bytes_of(&self.block()));
            // The id pass runs BEFORE the shaded pass and outside
            // egui's own encoder: it submits, waits and reads back, so
            // it cannot ride in the command buffer egui submits after
            // this call returns.
            if let Some(query) = &self.id_query {
                query.reply(renderer.read_id_at(
                    device,
                    queue,
                    query.cursor_ndc,
                    query.viewport_px,
                    &self.view_projection,
                ));
            }
        }
        Vec::new()
    }

    fn paint(
        &self,
        _info: egui::PaintCallbackInfo,
        render_pass: &mut wgpu::RenderPass<'static>,
        resources: &egui_wgpu::CallbackResources,
    ) {
        let Some(renderer) = resources.get::<ViewportRenderer>() else {
            return;
        };
        let Some(geometry) = renderer.geometry.as_ref() else {
            return;
        };
        // The pane's viewport rectangle is already set by egui's own
        // renderer before a callback is invoked, so the clip-space
        // mapping here is the pane's, not the window's.
        //
        // Depth first: the pass arrived cleared to 1.0, which under
        // reversed depth is the NEAREST value, so it is reset to 0
        // (infinitely far) over the pane before anything tests
        // against it.
        render_pass.set_pipeline(&renderer.depth_reset);
        render_pass.draw(0..3, 0..1);
        render_pass.set_pipeline(&renderer.pipeline);
        render_pass.set_bind_group(0, &renderer.bind_group, &[]);
        render_pass.set_vertex_buffer(0, geometry.positions.slice(..));
        render_pass.set_vertex_buffer(1, geometry.normals.slice(..));
        render_pass.set_vertex_buffer(2, geometry.ids.slice(..));
        render_pass.set_vertex_buffer(3, geometry.flags.slice(..));
        render_pass.draw(0..geometry.corners, 0..1);
        // The marks last, over the solid they lie on: depth-tested
        // against it, biased toward the eye, writing no depth.
        if let Some(edges) = renderer.edges.uploaded.as_ref() {
            render_pass.set_pipeline(&renderer.edges.pipeline);
            render_pass.set_bind_group(0, &renderer.bind_group, &[]);
            render_pass.set_vertex_buffer(0, edges.positions.slice(..));
            render_pass.set_vertex_buffer(1, edges.marks.slice(..));
            render_pass.draw(0..edges.vertices, 0..1);
        }
    }
}

/// Flat-shaded Lambert with an ambient floor. The normal arrives per
/// vertex and is constant across a triangle (see `scene`'s
/// flat-shading note), so no interpolation smooths the facets away.
/// The WGSL, with the Rust-side constants substituted in — the flag
/// value crosses the string boundary exactly once, here, so the
/// shader cannot hold a second spelling of `SceneMesh::FLAG_PROBE`
/// that drifts from the one the scene writes into the vertex buffer.
/// (`IdMap::NOTHING` is still mirrored as `0u`/`!= 0u` in the source
/// below — pre-existing, and pinned by the fact that the clear value
/// is hardcoded 0 on both sides.)
fn shader_source(target_format: wgpu::TextureFormat) -> String {
    SHADER
        .replace(
            "{{ENCODE_SRGB}}",
            // **The one place the pipeline's output boundary is
            // decided.** `egui-wgpu` asks the surface for a NON-sRGB
            // framebuffer on purpose (`preferred_framebuffer_format`
            // takes `Rgba8Unorm`/`Bgra8Unorm` before anything else,
            // because egui blends in gamma space), so what this pass
            // writes is displayed as an sRGB code with no encode
            // applied. It shades in LINEAR — `theme::linear` is what
            // feeds the uniforms — so every colour reached the screen
            // one gamma step too dark: measured on the light neutral
            // palette, a fully lit face came out at sRGB 142 where the
            // palette says 197, and an unlit one landed exactly at the
            // raw ambient fraction.
            //
            // The encode therefore happens HERE, at the boundary, and
            // is skipped where the surface would do it — the fallback
            // arm of that same egui function can hand back an `*Srgb`
            // format when no gamma-space one is offered, and encoding
            // into that would be the same error in the other
            // direction.
            if target_format.is_srgb() {
                "false"
            } else {
                "true"
            },
        )
        .replace(
            "{{FLAG_PROBE}}",
            &crate::scene::SceneMesh::FLAG_PROBE.to_string(),
        )
        .replace(
            "{{FLAG_FOCUS}}",
            &crate::scene::SceneMesh::FLAG_FOCUS.to_string(),
        )
        .replace(
            "{{FLAG_OUTSIDE}}",
            &crate::scene::SceneMesh::FLAG_OUTSIDE.to_string(),
        )
        .replace(
            "{{FLAG_STAND_IN}}",
            &crate::scene::SceneMesh::FLAG_STAND_IN.to_string(),
        )
        .replace(
            "{{FLAG_FADED}}",
            &crate::scene::SceneMesh::FLAG_FADED.to_string(),
        )
        .replace(
            "{{FLAG_SITE}}",
            &crate::scene::SceneMesh::FLAG_SITE.to_string(),
        )
        .replace("{{EDGE_LANE_MASK}}", &EDGE_LANE_MASK.to_string())
        .replace("{{EDGE_FLAG_PROBE}}", &EDGE_FLAG_PROBE.to_string())
        .replace("{{EDGE_FLAG_DOT}}", &EDGE_FLAG_DOT.to_string())
        .replace("{{DOT_HOLLOW}}", &format!("{DOT_HOLLOW}"))
        .replace(
            "{{GIVEN_CASING_POINTS}}",
            &format!("{GIVEN_CASING_POINTS:?}"),
        )
        .replace("{{EDGE_LANES}}", &EdgeLane::DRAW_ORDER.len().to_string())
        .replace("{{EDGE_LANE_COLOURS}}", &lane_colour_switch())
        .replace("{{EDGE_CLIP_Z_LIFT}}", &format!("{EDGE_CLIP_Z_LIFT:e}"))
        .replace("{{DASH_DRAWN}}", &format!("{DASH_DRAWN}"))
}

const SHADER: &str = r#"
struct Uniforms {
    view_projection: mat4x4<f32>,
    light_direction: vec4<f32>,
    base_color: vec4<f32>,
    highlight: vec4<u32>,
    // The held faces' ids, NOTHING in an unused lane.
    held_ids: vec4<u32>,
    // The faces a pair's two roles light, NOTHING past them.
    pair_ids: array<vec4<u32>, 2>,
    // Each mark: tint in xyz, mix strength in w. See the Rust
    // `Uniforms` for why these are lanes rather than consts.
    selected: vec4<f32>,
    hovered: vec4<f32>,
    probe: vec4<f32>,
    focus: vec4<f32>,
    outside: vec4<f32>,
    stand_in: vec4<f32>,
    // The viewport's ground, and how far a faded body is mixed into it.
    faded: vec4<f32>,
    site: vec4<f32>,
    held: vec4<f32>,
    pair: array<vec4<f32>, 2>,
    // A committed profile's colour, in xyz; w is padding.
    profile: vec4<f32>,
    // The construction colour, in xyz; w is padding.
    construction: vec4<f32>,
    // Viewport size in physical pixels (xy), a held face's stripe
    // width in physical pixels (z), a point's size in them (w). See the
    // Rust `Uniforms`.
    screen: vec4<f32>,
    // Per edge lane, by lane code: half width in physical pixels (x),
    // opacity (y), cut (z, `Cut::lane`) and, for a lane shown through the
    // solid, half its dot's side in physical pixels (w; else 0).
    edge_lanes: array<vec4<f32>, {{EDGE_LANES}}>,
};

@group(0) @binding(0) var<uniform> uniforms: Uniforms;

struct VertexOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) normal: vec3<f32>,
    // Flat: every corner of a triangle carries its patch's id, so
    // interpolating one would only introduce a way for them to differ.
    @location(1) @interpolate(flat) id: u32,
    @location(2) @interpolate(flat) flag: u32,
};

@vertex
fn vs_main(
    @location(0) position: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) id: u32,
    @location(3) flag: u32,
) -> VertexOut {
    var out: VertexOut;
    out.clip_position = uniforms.view_projection * vec4<f32>(position, 1.0);
    out.normal = normal;
    out.id = id;
    out.flag = flag;
    return out;
}

// Every mark mixes rather than replaces: a highlight that discarded
// the shading would flatten the facets a display-delta reading is
// there to show. WHAT each mark looks like is the theme's answer
// (`crate::theme`), delivered in the uniform lanes above; WHICH mark
// applies is this shader's, and the order below is that ruling.
//
// Selection wins over hover on the same patch, and a held face is
// marked only where neither is (`marks::Held`). The probe's flag
// (`SceneMesh::FLAG_PROBE`) is asserted headlessly and G3 requires
// only that a probed placement be distinguishable from a mated one —
// the strength that makes it so lives with the colour, in the theme.
fn tint(base: vec3<f32>, mark: vec4<f32>) -> vec3<f32> {
    return mix(base, mark.xyz, mark.w);
}

// Whether a held face's pixel is in one of its marked stripes: every
// other diagonal band, each `screen.z` physical pixels wide, anchored
// to the screen.
fn held_stripe(pixel: vec2<f32>) -> bool {
    let width = max(uniforms.screen.z, 1.0);
    return fract((pixel.x + pixel.y) / (2.0 * width)) < 0.5;
}

// Whether a pixel is in the pattern of a pair's first role: a band the
// other way from a held face's, twice as wide as the gap beside it.
fn pair_stripe(pixel: vec2<f32>) -> bool {
    let period = max(9.0 * uniforms.screen.w, 3.0);
    return fract((pixel.x - pixel.y) / period) < 0.667;
}

// Whether a pixel is in the pattern of a pair's second role: round dots
// on a square grid.
fn pair_dot(pixel: vec2<f32>) -> bool {
    let period = max(9.0 * uniforms.screen.w, 3.0);
    return length(fract(pixel / period) - vec2<f32>(0.5)) < 0.36;
}

// Whether this pass owes the sRGB encode — see `shader_source`, which
// substitutes it from the surface format eframe chose.
const ENCODE_SRGB: bool = {{ENCODE_SRGB}};

// **Linear light out to the display's own space.** The IEC 61966-2-1
// curve, the same one `theme::channel_to_srgb8` states on the Rust
// side and for the same reason: the toe below 0.0031308 is linear, and
// rounding it into the exponent is the difference that shows in
// near-black — which on a palette with a near-black probe mark is the
// half that has to be right.
//
// Two spellings of one curve is a thing to know about: this is a
// shader and that is a `u8` encoder, and neither can call the other.
// `every_shader_token_is_substituted`'s sibling row pins the
// constants against the Rust ones so a change to either is a failure
// rather than a divergence.
fn to_display(linear: vec3<f32>) -> vec3<f32> {
    if (!ENCODE_SRGB) {
        return linear;
    }
    let c = clamp(linear, vec3<f32>(0.0), vec3<f32>(1.0));
    let toe = c * 12.92;
    let curve = 1.055 * pow(c, vec3<f32>(1.0 / 2.4)) - 0.055;
    return select(curve, toe, c <= vec3<f32>(0.0031308));
}

@fragment
fn fs_main(in: VertexOut) -> @location(0) vec4<f32> {
    let n = normalize(in.normal);
    let to_light = -uniforms.light_direction.xyz;
    let lambert = max(dot(n, to_light), 0.0);
    let ambient = uniforms.base_color.w;
    var base = uniforms.base_color.xyz;
    // A stand-in or a body outside the product is tinted first: every
    // other mark is a state of material, drawn over what the material
    // is. The scene sets at most one of the two (`SceneMesh::build_parts`).
    if ((in.flag & {{FLAG_STAND_IN}}u) != 0u) {
        base = tint(base, uniforms.stand_in);
    }
    if ((in.flag & {{FLAG_OUTSIDE}}u) != 0u) {
        base = tint(base, uniforms.outside);
    }
    if ((in.flag & {{FLAG_PROBE}}u) != 0u) {
        base = tint(base, uniforms.probe);
    }
    // A failure's site, over the stand-in it is lit on and under the
    // marks of a pick, so a picked site patch still reads as picked.
    if ((in.flag & {{FLAG_SITE}}u) != 0u) {
        base = tint(base, uniforms.site);
    }
    // Applied BEFORE the selection and hover tints so that the picked
    // patch of a focused feature still reads as the picked one: the
    // stronger mark lands on top of the weaker.
    if ((in.flag & {{FLAG_FOCUS}}u) != 0u) {
        base = tint(base, uniforms.focus);
    }
    if (in.id != 0u && (in.id == uniforms.highlight.x || in.id == uniforms.highlight.z)) {
        base = tint(base, uniforms.selected);
    } else if (in.id != 0u && (in.id == uniforms.highlight.y || in.id == uniforms.highlight.w)) {
        base = tint(base, uniforms.hovered);
    } else if (in.id != 0u && any(uniforms.pair_ids[0] == vec4<u32>(in.id))) {
        if (pair_stripe(in.clip_position.xy)) {
            base = tint(base, uniforms.pair[0]);
        }
    } else if (in.id != 0u && any(uniforms.pair_ids[1] == vec4<u32>(in.id))) {
        if (pair_dot(in.clip_position.xy)) {
            base = tint(base, uniforms.pair[1]);
        }
    } else if (in.id != 0u && any(uniforms.held_ids == vec4<u32>(in.id))
        && held_stripe(in.clip_position.xy)) {
        base = tint(base, uniforms.held);
    }
    var shade = base * (ambient + (1.0 - ambient) * lambert);
    // Faded after it is lit, so that all of it recedes into the ground,
    // its shape still to be seen.
    if ((in.flag & {{FLAG_FADED}}u) != 0u) {
        shade = tint(shade, uniforms.faded);
    }
    return vec4<f32>(to_display(shade), 1.0);
}

// An edge mark: the theme's own mark for its lane composited over
// the body colour — `tint`, the same mix the shaded pass runs — and
// drawn UNSHADED, which is what keeps a marked edge distinguishable
// from the marked face it borders without a second palette entry.
struct EdgeOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) mark: u32,
    // Which side of the segment's centre line a fragment is, and how
    // far, as a fraction of the half width: `x / y` is -1 on one long
    // side of the quad and +1 on the other. Carried pre-multiplied by
    // the vertex's clip w, so the rasteriser's perspective-correct
    // interpolation divides the w back out and the ratio interpolates
    // linearly in SCREEN space — which is where the quad's width is
    // laid out. A bare -1/+1 would be interpolated in clip space and
    // drift off centre along a receding segment, whose two ends have
    // different w. (`noperspective` would say this directly, and GLSL
    // ES has no such qualifier.)
    @location(1) across: vec2<f32>,
    // How many dashes along its line a fragment is, on a dashed lane:
    // linear in the world, so the perspective-correct interpolation is
    // the right one as it stands. Of a dot, which has no length to dash,
    // how far a fragment is from its middle the way `across` is not.
    @location(2) dashes: f32,
};

// The screen-space expansion: both of the segment's endpoints arrive
// on every vertex, and `corner` says which one this vertex sits at
// and which side of the segment it is offset to. See `SegmentVertex`
// for the bit layout and `EdgePass` for why a mark is a quad.
//
// `room` is how far a clip-space point is inside one of the five bounds a
// segment is cut to, twice the pane's four sides and the near plane: less
// than zero outside, and linear along a segment.
fn room(at: vec4<f32>, bound: i32) -> f32 {
    let wide = 2.0 * at.w;
    switch bound {
        case 0: { return wide - at.x; }
        case 1: { return wide + at.x; }
        case 2: { return wide - at.y; }
        case 3: { return wide + at.y; }
        // Reversed depth: the near plane is z = w.
        default: { return at.w - at.z; }
    }
}

@vertex
fn vs_edge(
    @location(0) a: vec3<f32>,
    @location(1) b: vec3<f32>,
    @location(2) corner: u32,
    @location(3) mark: u32,
    @location(4) run: vec2<f32>,
) -> EdgeOut {
    var clip_a = uniforms.view_projection * vec4<f32>(a, 1.0);
    var clip_b = uniforms.view_projection * vec4<f32>(b, 1.0);
    let half_viewport = max(uniforms.screen.xy, vec2<f32>(1.0, 1.0)) * 0.5;
    // The part of the segment in front of the near plane and within twice
    // the pane: the direction and the length on screen are read off its
    // two ends, and an end behind the eye projects to nowhere on the
    // line. Twice the pane, so that what is cut is out of sight with its
    // width.
    var start = 0.0;
    var stop = 1.0;
    for (var i = 0; i < 5; i++) {
        let near = room(clip_a, i);
        let far = room(clip_b, i);
        if (near < 0.0 && far < 0.0) {
            stop = -1.0;
        } else if (near < 0.0) {
            start = max(start, near / (near - far));
        } else if (far < 0.0) {
            stop = min(stop, near / (near - far));
        }
    }
    if (start > stop) {
        // None of it: a corner past the far side of the pane, clipped.
        var none: EdgeOut;
        none.clip_position = vec4<f32>(2.0, 2.0, 2.0, 1.0);
        return none;
    }
    let whole = clip_b - clip_a;
    clip_b = clip_a + whole * stop;
    clip_a = clip_a + whole * start;
    let shown = run.x + (run.y - run.x) * vec2<f32>(start, stop);
    // The mark pass's depth nudge, in the shader rather than as a
    // pipeline bias: a relative lift of clip z (toward the eye, depth
    // being reversed), worth a few float-depth quanta at any depth;
    // see EDGE_CLIP_Z_LIFT.
    clip_a.z *= 1.0 + {{EDGE_CLIP_Z_LIFT}};
    clip_b.z *= 1.0 + {{EDGE_CLIP_Z_LIFT}};
    let screen_a = clip_a.xy / clip_a.w * half_viewport;
    let screen_b = clip_b.xy / clip_b.w * half_viewport;
    let along = screen_b - screen_a;
    let span = length(along);
    // A segment with no screen extent (seen exactly end-on, or a
    // degenerate chord) has no direction to take a normal from. It is
    // widened both ways, which draws a square dot at the point the
    // segment collapsed to — the honest picture of a mark with no
    // length, and never a NaN. A vertex's mark is one on purpose.
    let end = (corner & 1u) != 0u;
    var direction = vec2<f32>(1.0, 0.0);
    var outward = 0.0;
    if (span > 1.0e-6) {
        direction = along / span;
    } else {
        outward = select(-1.0, 1.0, end);
    }
    let normal = vec2<f32>(-direction.y, direction.x);
    let side = select(1.0, -1.0, (corner & 2u) != 0u);
    let clip = select(clip_a, clip_b, end);
    // Pixels back to clip space: an NDC offset is a pixel offset over
    // the half viewport, and multiplying by w undoes the perspective
    // divide the rasterizer is about to apply — which is what makes
    // the width constant on screen rather than in world units.
    let lane = mark & {{EDGE_LANE_MASK}}u;
    let through = uniforms.edge_lanes[lane].w;
    let casing = select(0.0, {{GIVEN_CASING_POINTS}} * uniforms.screen.w, through > 0.0);
    let half_width = casing
        + select(uniforms.edge_lanes[lane].x, through, outward != 0.0 && through > 0.0);
    let offset = (normal * side + direction * outward) * half_width / half_viewport;
    var out: EdgeOut;
    // A lane shown through the solid lies on the near plane, which in
    // reversed depth is z = w.
    let depth = select(clip.z, clip.w, through > 0.0);
    out.clip_position = vec4<f32>(clip.xy + offset * clip.w, depth, clip.w);
    out.mark = mark | select(0u, {{EDGE_FLAG_DOT}}u, outward != 0.0);
    out.across = vec2<f32>(side * clip.w, clip.w);
    // A dash's length in the world is the power of two nearest the one
    // that draws it at its length in points here: one length over a
    // stretch of a line, so neighbouring segments agree where a dash
    // starts. A segment with no extent is all dash.
    let dash = -uniforms.edge_lanes[lane].z;
    let reach = shown.y - shown.x;
    out.dashes = outward;
    if (dash > 0.0 && span > 1.0e-6 && reach > 0.0) {
        out.dashes = select(shown.x, shown.y, end) * exp2(-round(log2(dash * reach / span)));
    }
    return out;
}

// Half the side of the dot of a lane shown through the solid, else 0.
fn dot_half(lane: u32) -> f32 {
    return uniforms.edge_lanes[lane].w;
}

@fragment
fn fs_edge(in: EdgeOut) -> @location(0) vec4<f32> {
    // The SAME base the shaded pass composites its marks over: the
    // body colour, probe-tinted where the instance is free-moved.
    // Focus is not applied here and cannot be — it is a per-PATCH
    // marking with no edge equivalent — which costs the mark on an
    // edge of a focused feature the focus tint under it; that edge is
    // marked by the selection above it in every case where the two
    // would coincide.
    var base = uniforms.base_color.xyz;
    if ((in.mark & {{EDGE_FLAG_PROBE}}u) != 0u) {
        base = tint(base, uniforms.probe);
    }
    let lane = in.mark & {{EDGE_LANE_MASK}}u;
    // A hollow lane's middle is the body's colour in full shade, over
    // whatever lies under it, and a dashed one leaves the gap after each
    // dash undrawn.
    let cut = uniforms.edge_lanes[lane].z;
    let dot = (in.mark & {{EDGE_FLAG_DOT}}u) != 0u;
    // How far from the middle, as a share of the half width.
    let off = max(abs(in.across.x / in.across.y), select(0.0, abs(in.dashes), dot));
    if (dot && cut < 0.0 && dot_half(lane) > 0.0 && off < {{DOT_HOLLOW}}) {
        discard;
    }
    if (cut < 0.0 && !dot && fract(in.dashes) > {{DASH_DRAWN}}) {
        discard;
    }
    // One arm per lane, generated from `EdgeLane` (the Rust
    // `lane_colour_switch`).
    var color: vec3<f32>;
    {{EDGE_LANE_COLOURS}}
    if (off < cut) {
        color = base * uniforms.base_color.w;
    }
    // The edging of a lane shown through the solid, in the body's colour.
    if (dot_half(lane) > 0.0) {
        let core = select(uniforms.edge_lanes[lane].x, dot_half(lane), dot);
        let casing = {{GIVEN_CASING_POINTS}} * uniforms.screen.w;
        if (off * (core + casing) > core) {
            color = uniforms.base_color.xyz;
        }
    }
    return vec4<f32>(to_display(color), uniforms.edge_lanes[lane].y);
}

struct IdOut {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) @interpolate(flat) id: u32,
};

@vertex
fn vs_id(
    @location(0) position: vec3<f32>,
    @location(2) id: u32,
) -> IdOut {
    var out: IdOut;
    out.clip_position = uniforms.view_projection * vec4<f32>(position, 1.0);
    out.id = id;
    return out;
}

// One triangle covering the whole viewport at depth 0 — the reversed
// depth's "infinitely far" — for `ViewportRenderer::depth_reset`.
@vertex
fn vs_depth_reset(@builtin(vertex_index) index: u32) -> @builtin(position) vec4<f32> {
    let x = f32((index << 1u) & 2u) * 2.0 - 1.0;
    let y = f32(index & 2u) * 2.0 - 1.0;
    return vec4<f32>(x, y, 0.0, 1.0);
}

@fragment
fn fs_depth_reset() -> @location(0) vec4<f32> {
    return vec4<f32>(0.0, 0.0, 0.0, 0.0);
}

@fragment
fn fs_id(in: IdOut) -> @location(0) u32 {
    return in.id;
}
"#;

#[cfg(test)]
// Panicking is a test's failure mechanism (workspace lint note).
#[allow(clippy::expect_used, clippy::panic)]
mod tests {
    use eframe::egui_wgpu;
    use pncad::geom_core::Tol;

    use super::*;
    use crate::scene::{self, DisplayTolerance};

    /// **Every entry point of the viewer's shader translates to GLSL ES
    /// 3.00**, the language wgpu's GL backend hands a WebGL2 context and
    /// a native GLES driver — through the same naga writer that backend
    /// runs, reached through wgpu's own re-export.
    ///
    /// The real-device row builds the pipelines on whatever adapter the
    /// machine has, which in CI is Vulkan, and Vulkan takes SPIR-V: a
    /// construct GLSL ES cannot say (an interpolation qualifier desktop
    /// GL has and ES does not, say) builds there and panics at startup
    /// on the phone path. This row is where that class goes red without
    /// a GPU. Both surface kinds, because the source differs by one
    /// `const` between them ([`shader_source`]).
    #[test]
    fn every_entry_point_translates_to_glsl_es_300() {
        use wgpu::naga;
        for format in [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Bgra8UnormSrgb,
        ] {
            let source = shader_source(format);
            let module = naga::front::wgsl::parse_str(&source)
                .unwrap_or_else(|error| panic!("{}", error.emit_to_string(&source)));
            let info = naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::default(),
            )
            .validate(&module)
            .unwrap_or_else(|error| panic!("{format:?}: the shader does not validate: {error:?}"));
            let options = naga::back::glsl::Options {
                version: naga::back::glsl::Version::Embedded {
                    version: 300,
                    is_webgl: true,
                },
                ..naga::back::glsl::Options::default()
            };
            assert!(
                !module.entry_points.is_empty(),
                "the shader has entry points"
            );
            for entry in &module.entry_points {
                let pipeline = naga::back::glsl::PipelineOptions {
                    shader_stage: entry.stage,
                    entry_point: entry.name.clone(),
                    multiview: None,
                };
                let mut glsl = String::new();
                naga::back::glsl::Writer::new(
                    &mut glsl,
                    &module,
                    &info,
                    &options,
                    &pipeline,
                    naga::proc::BoundsCheckPolicies::default(),
                )
                .and_then(|mut writer| writer.write())
                .unwrap_or_else(|error| {
                    panic!(
                        "{format:?}: `{}` does not translate to GLSL ES 3.00: {error:?}",
                        entry.name
                    )
                });
            }
        }
    }

    /// Every `{{TOKEN}}` in [`SHADER`] must be substituted by
    /// [`shader_source`]: an unreplaced token would reach the WGSL
    /// compiler as a parse error at pipeline build — i.e. at app
    /// startup, not at test time. Both directions are pinned: the
    /// substituted source carries no `{{`, and the template still
    /// spells every token `shader_source` replaces (a token renamed on
    /// one side only would otherwise pass silently).
    ///
    /// Runs only under `--features app`, this module's own gate, so
    /// its seat is the hosted row `cargo nextest run -p viewer
    /// --features app` (`.github/workflows/ci.yml`) rather than the
    /// workspace archive — see `lib.rs`'s loud-skip marker for what a
    /// build without the feature is not checking.
    #[test]
    fn every_shader_token_is_substituted() {
        let source = shader_source(wgpu::TextureFormat::Bgra8Unorm);
        assert!(
            !source.contains("{{"),
            "an unreplaced template token survives in the shader source"
        );
        for token in [
            "{{FLAG_PROBE}}",
            "{{FLAG_FOCUS}}",
            "{{FLAG_OUTSIDE}}",
            "{{FLAG_STAND_IN}}",
            "{{FLAG_SITE}}",
            "{{FLAG_FADED}}",
            "{{EDGE_LANE_MASK}}",
            "{{EDGE_FLAG_PROBE}}",
            "{{EDGE_FLAG_DOT}}",
            "{{DOT_HOLLOW}}",
            "{{GIVEN_CASING_POINTS}}",
            "{{EDGE_LANES}}",
            "{{EDGE_LANE_COLOURS}}",
            "{{EDGE_CLIP_Z_LIFT}}",
            "{{ENCODE_SRGB}}",
        ] {
            assert!(
                SHADER.contains(token),
                "the template no longer spells {token}; keep this list \
                 and shader_source's replacements in step"
            );
        }
    }

    /// **Every lane's code is its draw position, fits the lane mask, and
    /// is not the probe flag.** The code is the discriminant; the style
    /// rows are indexed by draw position, so the two have to be one
    /// number — which holds only while the enum is declared in draw
    /// order, and this row is what says so if it stops.
    #[test]
    fn every_lane_code_is_its_draw_position() {
        for (position, lane) in EdgeLane::DRAW_ORDER.into_iter().enumerate() {
            let code = lane_code(lane);
            assert_eq!(
                code as usize, position,
                "{lane:?}'s code is not its position"
            );
            assert_eq!(
                code & EDGE_LANE_MASK,
                code,
                "{lane:?}'s code overflows its bits"
            );
            assert_eq!(
                code & EDGE_FLAG_PROBE,
                0,
                "{lane:?}'s code reads as the probe flag"
            );
        }
    }

    /// **The shader's colour switch has exactly one arm per lane**, at
    /// that lane's code — so no lane falls through to the unhandled
    /// colour, and the substituted shader carries the switch.
    #[test]
    fn the_colour_switch_has_one_arm_per_lane() {
        let switch = lane_colour_switch();
        for lane in EdgeLane::DRAW_ORDER {
            let arm = format!(
                "case {}u: {{ color = {}; }}",
                lane_code(lane),
                lane_colour_wgsl(lane)
            );
            assert_eq!(switch.matches(&arm).count(), 1, "{lane:?}: {switch}");
        }
        assert_eq!(
            switch.matches("case ").count(),
            EdgeLane::DRAW_ORDER.len(),
            "{switch}"
        );
        assert!(
            shader_source(wgpu::TextureFormat::Bgra8Unorm).contains(&switch),
            "the switch is not what the shader draws with"
        );
    }

    /// **What a seat takes of an entity shows through the solid, and
    /// nothing else does**: an axis stands inside the part it is the axis
    /// of.
    ///
    /// *Red if* a given lane is hidden by its own body, or a mark on a
    /// body is drawn through it.
    #[test]
    fn what_a_seat_takes_alone_shows_through_the_solid() {
        for lane in EdgeLane::DRAW_ORDER {
            let given = matches!(
                lane,
                EdgeLane::GivenFirst
                    | EdgeLane::GivenSecond
                    | EdgeLane::OfferedFirst
                    | EdgeLane::OfferedSecond
            );
            assert_eq!(lane_style(lane).through.is_some(), given, "{lane:?}");
        }
    }

    /// **A failure's site is a band a pick shows inside**: wider than
    /// the hovered and selected marks drawn over it, so a picked site
    /// edge reads as picked down its middle and the site shows either
    /// side of it. Red if the site is drawn as narrow as a pick (it is
    /// then covered whole by a selected or hovered site edge), or over
    /// the picks (a picked site edge then reads as the site alone).
    #[test]
    fn a_failures_site_is_a_band_wider_than_the_picks_drawn_over_it() {
        let site = lane_style(EdgeLane::Site);
        for pick in [EdgeLane::Hovered, EdgeLane::Selected] {
            let mark = lane_style(pick);
            assert!(
                site.half_width_points > mark.half_width_points && site.opacity == 1.0,
                "the site band shows either side of a {pick:?} mark"
            );
        }
    }

    /// **A pair's two roles are told apart by shape on every kind of
    /// entity**, so a reader who cannot tell the two colours can still
    /// tell the roles: an edge is dashes or a solid line, a face stripes
    /// or dots. Red if both are drawn as one shape in two colours. And a
    /// mark over either shows its role beside it: red if a pair's line is
    /// as narrow as a pick's.
    #[test]
    fn a_pairs_roles_differ_by_shape_and_show_beside_a_pick() {
        let [first, second] = [EdgeLane::PairFirst, EdgeLane::PairSecond].map(lane_style);
        assert!(matches!(first.cut, Cut::Dashed(_)) && second.cut == Cut::Solid);
        let shader = shader_source(wgpu::TextureFormat::Bgra8Unorm);
        for (role, pattern) in [(0, "pair_stripe("), (1, "pair_dot(")] {
            let arm = shader
                .split_once(&format!("any(uniforms.pair_ids[{role}] =="))
                .map_or("", |(_, rest)| rest.split("} else").next().unwrap_or(""));
            assert!(
                arm.contains(pattern) && arm.contains(&format!("uniforms.pair[{role}]")),
                "role {role}'s faces are drawn with {pattern}) in its own colour: {arm}"
            );
        }
        let pick = lane_style(EdgeLane::Hovered).half_width_points;
        assert!(first.half_width_points > pick && second.half_width_points > pick);
    }

    /// **The buffer order is the draw order**, and so the priority:
    /// the pass writes no depth, so the lane whose vertices come later
    /// is the one on top where two cover a pixel.
    ///
    /// One segment per lane, each at its own x so a vertex says which
    /// lane's segment it carries; the lanes are FILLED in an order
    /// that is not the draw order, so a builder that walked the fields
    /// rather than `DRAW_ORDER` reds this. The selected mark is on a
    /// free-moved instance, and only its vertices may carry the probe
    /// flag.
    #[test]
    fn the_lanes_are_emitted_in_draw_order_with_the_selection_last() {
        let segment = |x: f32| vec![[x, 0.0, 0.0], [x, 1.0, 0.0]];
        let overlay = EdgeOverlay {
            selected: segment(5.0),
            hovered: segment(4.0),
            hovered_outline: segment(2.6),
            selected_outline: segment(2.7),
            selected_probed: true,
            hovered_probed: false,
            held: segment(3.0),
            candidates: segment(3.25),
            given: [segment(3.1), segment(3.2)],
            offered: [segment(3.21), segment(3.22)],
            pairs: [segment(3.5), segment(3.75)],
            held_refused: None,
            held_probed: false,
            site: segment(2.5),
            preview: segment(2.0),
            construction: segment(1.5),
            profiles: segment(1.0),
            stand_ins: segment(1.25),
        };
        let (positions, marks) = edge_vertices(&overlay);
        assert_eq!(
            positions.len(),
            EdgeLane::DRAW_ORDER.len() * QUAD_CORNERS.len()
        );
        assert_eq!(marks.len(), positions.len());
        let codes: Vec<u32> = marks.iter().map(|word| word & EDGE_LANE_MASK).collect();
        assert!(
            codes.windows(2).all(|pair| pair[0] <= pair[1]),
            "lanes interleave or run backwards: {codes:?}",
        );
        for (vertex, (word, code)) in positions.iter().zip(marks.iter().zip(&codes)) {
            let lane = EdgeLane::DRAW_ORDER[*code as usize];
            assert_eq!(
                overlay.lane(lane)[0][0],
                vertex.a[0],
                "a {lane:?} vertex carries another lane's segment",
            );
            assert_eq!(
                word & EDGE_FLAG_PROBE != 0,
                lane == EdgeLane::Selected,
                "the probe flag on a {lane:?} vertex",
            );
        }
        assert_eq!(codes.first(), Some(&lane_code(EdgeLane::Profile)));
        assert_eq!(codes.last(), Some(&lane_code(EdgeLane::Selected)));
        let position = |lane| EdgeLane::DRAW_ORDER.iter().position(|&l| l == lane);
        assert!(
            [EdgeLane::Held, EdgeLane::Hovered, EdgeLane::Selected]
                .iter()
                .all(|&pick| position(EdgeLane::Site) < position(pick)),
            "a failure's site is under every mark of a pick"
        );
    }

    /// **The output encode follows the surface, both ways.**
    ///
    /// A gamma-space framebuffer — which is what `egui-wgpu` asks the
    /// surface for — needs this pass to encode, because it shades in
    /// linear. An `*Srgb` one does the encode itself and must not get
    /// a second. The bug this pins was the first case going
    /// unhandled: the whole viewport drew one gamma step dark under
    /// every palette.
    #[test]
    fn the_srgb_encode_is_on_exactly_when_the_surface_does_not_do_it() {
        for format in [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Rgba8Unorm,
        ] {
            assert!(
                shader_source(format).contains("const ENCODE_SRGB: bool = true;"),
                "{format:?} is a gamma-space surface, so this pass owes the encode",
            );
        }
        for format in [
            wgpu::TextureFormat::Bgra8UnormSrgb,
            wgpu::TextureFormat::Rgba8UnormSrgb,
        ] {
            assert!(
                shader_source(format).contains("const ENCODE_SRGB: bool = false;"),
                "{format:?} encodes on write; a second encode here would wash it out",
            );
        }
    }

    /// **The shader's transfer curve is the palette's transfer
    /// curve.** They are two spellings — WGSL and Rust — of IEC
    /// 61966-2-1, and nothing but this row stops one from being edited
    /// without the other.
    ///
    /// **It compares the CONSTANTS, on both sides, and that is all it
    /// compares.** The sentence here used to add *"because they are
    /// what a divergence would be made of"*, and the tree contradicts
    /// it: `theme::channel_to_srgb8` refuses a channel that is not a
    /// number and `to_display` has no counterpart, so one divergence
    /// between the two spellings is made of a **guard** — which this
    /// row cannot see and is not widened to see, because a guard in
    /// WGSL would be a second statement of a rule with nothing
    /// holding the two together.
    ///
    /// What makes that divergence harmless is stated where it is
    /// enforced rather than here: every number `to_display` receives
    /// is one. The tints reach it through `theme::linear`, total over
    /// `u8`; both weights are [`crate::theme::MixFraction`]s, bounded
    /// by their type at [`mark_lane`] and at
    /// [`ViewportCallback::block`]; and `fs_main`'s shading term takes
    /// its normal from a vertex attribute `scene::triangle_normal`
    /// writes, which is a unit vector or `[0, 0, 1]` and never a zero.
    ///
    /// **That last leg argues about the WRITER, not about what the
    /// fragment stage receives.** `VertexOut::normal` carries no
    /// `@interpolate(flat)`, unlike `id` and `flag`, so `normalize`
    /// reads an INTERPOLATED value. It is non-zero today only because
    /// `scene`'s build loop pushes one face normal at all three
    /// corners, which makes the interpolation an identity; a
    /// per-vertex normal would end that without touching this row or
    /// any other. Stated here because it is the one leg of the
    /// argument above that rests on a caller rather than on a type.
    #[test]
    fn the_shaders_srgb_curve_states_the_same_constants_the_palette_does() {
        // **The Rust half read as the ENCODER'S BODY, not as the
        // file.** Two narrowings, and the second is the one a
        // file-scoped read gets wrong. `code_only` drops the prose,
        // where all five numbers are discussed; `item_body` drops
        // `channel_to_linear`, the DECODER twenty lines above, which
        // spells `12.92`, `1.055` and `0.055` for the inverse curve.
        // Three of these five are not unique to the function this row
        // is about, so a read over the file is answered by the wrong
        // half of the palette and reports it under the encoder's name.
        let palette = test_utils::source::code_only(include_str!("theme.rs"));
        let head = palette
            .find("fn channel_to_srgb8")
            .expect("theme.rs still defines `channel_to_srgb8`");
        let test_utils::source::ItemBody::Body(body) =
            test_utils::source::item_body(&palette, head)
        else {
            panic!("`channel_to_srgb8` is a definition with a body");
        };
        let encoder = &palette[body];
        for (shader, rust) in [
            ("12.92", "12.92"),
            ("1.055", "1.055"),
            ("0.055", "0.055"),
            ("1.0 / 2.4", "1.0 / 2.4"),
            ("0.0031308", "0.003_130_8"),
        ] {
            assert!(
                SHADER.contains(shader),
                "the shader's sRGB encode no longer spells {shader}; \
                 `theme::channel_to_srgb8` is the other half of this curve",
            );
            assert!(
                encoder.contains(rust),
                "`theme::channel_to_srgb8` no longer spells {rust}; \
                 the shader's `to_display` is the other half of this curve",
            );
        }
    }

    /// **Every weight the block carries is one the shader can mix
    /// with, and it is the palette's own number.**
    ///
    /// The two lanes a WGSL weight rides in — each mark's `w` and
    /// `base_color`'s — are where a value a theme states last passes
    /// through Rust. The shader forms `mix(base, tint, w)` and
    /// `ambient + (1 - ambient) * lambert` out of them and can refuse
    /// neither, so what stands between a weight and a poisoned pixel
    /// is [`crate::theme::MixFraction`]'s bound and nothing after it.
    ///
    /// **Two halves, and neither says anything alone.** That the
    /// lanes are *in range* would be satisfied by a block that wrote
    /// `0.0` everywhere; that they are *the theme's numbers* would be
    /// satisfied by a block that copied a `NaN` faithfully. Together
    /// they say the block hands the shader what the palette states
    /// and nothing it cannot use. The bound itself is asserted at the
    /// door, over inputs no theme in the registry has —
    /// `tests/theme.rs`.
    #[test]
    fn every_weight_the_uniform_block_carries_is_a_weight_the_palette_states() {
        let delta = DisplayTolerance::new(1.0e-4).expect("a positive display tolerance");
        for theme in crate::theme::Theme::ALL {
            let block = ViewportCallback {
                scene: Arc::new(SceneMesh::nothing(delta)),
                revision: 0,
                view_projection: [[0.0; 4]; 4],
                // Nothing here lights anything: the row reads the
                // weight lanes, and every other lane is furniture.
                light_direction: [0.0, 0.0, -1.0],
                theme: *theme,
                viewport_px: [1.0, 1.0],
                pixels_per_point: 1.0,
                marks: Composed::nothing(),
                id_query: None,
            }
            .block();
            let weights = [
                ("ambient", block.base_color[3], theme.ambient.get()),
                ("selected", block.selected[3], theme.selected.strength.get()),
                ("hovered", block.hovered[3], theme.hovered.strength.get()),
                ("probe", block.probe[3], theme.probe.strength.get()),
                ("focus", block.focus[3], theme.focus.strength.get()),
                ("outside", block.outside[3], theme.outside.strength.get()),
                ("stand-in", block.stand_in[3], theme.stand_in.strength.get()),
                ("site", block.site[3], theme.site.strength.get()),
                ("held", block.held[3], theme.held().strength.get()),
                (
                    "pair's first",
                    block.pair[0][3],
                    theme.pair[0].strength.get(),
                ),
                (
                    "pair's second",
                    block.pair[1][3],
                    theme.pair[1].strength.get(),
                ),
            ];
            for (which, lane, stated) in weights {
                assert!(
                    (0.0..=1.0).contains(&lane),
                    "{}: the {which} lane carries {lane}, which is not a weight",
                    theme.name,
                );
                assert_eq!(
                    lane, stated,
                    "{}: the {which} lane is not the weight the palette states",
                    theme.name,
                );
            }
        }
    }

    /// **The draw range is every corner, and every buffer the passes
    /// bind is that long.**
    ///
    /// The scene is non-indexed, so [`corner_count`] is the whole
    /// contract between the buffers and the draw: the shaded pass
    /// binds positions, normals, ids and flags, the id pass binds
    /// positions and ids, and both draw `0..corners`. A table shorter
    /// than that range is a read past the end of a vertex buffer —
    /// wgpu validation on a device, and nothing at all here — and a
    /// table longer than it is geometry silently not drawn. `flags` is
    /// the one this pins that nothing else does: a walk arm that
    /// pushed a corner without its display word would draw the whole
    /// picture and mis-tint part of it.
    #[test]
    fn the_draw_range_is_the_length_of_every_buffer_the_passes_bind() {
        let tol = Tol::witness();
        let (doc, _root) = scene::plate_with_hole(tol).expect("the plate authors");
        let delta = DisplayTolerance::new(1.0e-4).expect("a positive display tolerance");
        let mesh = scene::scene_of(&doc, delta, tol).expect("the plate tessellates");

        let corners = corner_count(&mesh).expect("the plate's corners are a draw range");
        assert_eq!(
            usize::try_from(corners).expect("the corner count fits a usize"),
            mesh.stats().triangles * 3,
            "the draw range is not every triangle's three corners"
        );
        for (what, held) in [
            ("positions", mesh.positions().len()),
            ("normals", mesh.normals().len()),
            ("ids", mesh.ids().len()),
            ("flags", mesh.flags().len()),
        ] {
            assert_eq!(
                held,
                usize::try_from(corners).expect("the corner count fits a usize"),
                "the passes draw {corners} vertices and bind {held} of {what}"
            );
        }

        // The empty picture draws nothing: `read_id_at` answers it
        // `Ok(IdMap::NOTHING)` without submitting an empty pass.
        assert_eq!(corner_count(&SceneMesh::nothing(delta)), Some(0));
    }

    /// **A vertex table too long to be a draw range is refused, not
    /// substituted.**
    ///
    /// The pair, because neither half says anything alone: the
    /// refusal has to be the ONLY thing refused, or a door that
    /// answers `None` for everything passes the first assertion. The
    /// legitimate half runs over the lengths the two call sites
    /// actually produce — a scene's corner table and an overlay's
    /// six-per-segment quad corners — and asks that each comes back
    /// as itself rather than merely as some number.
    ///
    /// **`u32::MAX` is the value this row exists to exclude**, so it
    /// is named: the unfixed door answers `Some(u32::MAX)` here, which
    /// is a `Some` like any other and which an `is_some()` assertion
    /// would have passed.
    #[test]
    fn a_vertex_table_longer_than_a_draw_range_has_no_draw_range() {
        for len in [0_usize, 1, 6, 3 * 40_000, u32::MAX as usize] {
            assert_eq!(
                draw_range(len),
                Some(u32::try_from(len).expect("the case fits by construction")),
                "a table of {len} vertices is a draw range and `draw_range` did not answer it"
            );
        }
        let Ok(too_many) = usize::try_from(u64::from(u32::MAX) + 1) else {
            // A 32-bit target cannot express a length that does not
            // fit a `u32`, so there is nothing to refuse there.
            return;
        };
        assert_eq!(
            draw_range(too_many),
            None,
            "`draw_range` answered a draw range for {too_many} vertices, which it cannot count; the substituted answer is {:?}",
            u32::try_from(too_many).unwrap_or(u32::MAX),
        );
    }

    /// **A mapping too short to hold an id is a fault, not the clear
    /// value**, and a mapping that holds one is read little endian from
    /// its first four bytes whatever follows. Folded to an `Option` and
    /// then to [`IdMap::NOTHING`], the short row would read as *nothing
    /// under the cursor*.
    #[test]
    fn a_readback_is_its_first_four_bytes_and_a_short_one_is_a_fault() {
        let mut row = [0xAB_u8; COPY_ROW_ALIGNMENT as usize];
        row[..4].copy_from_slice(&[1, 2, 3, 4]);
        assert_eq!(id_in(&row), Ok(0x0403_0201), "the texel, little endian");
        assert_eq!(
            id_in(&[0; 4]),
            Ok(IdMap::NOTHING),
            "a cleared texel is the pass's answer over empty space"
        );
        for short in [&[][..], &[9, 9, 9][..]] {
            assert_eq!(
                id_in(short),
                Err(ReadbackFault::Short { len: short.len() }),
                "{} mapped bytes hold no id, and the fault says how many",
                short.len()
            );
        }
    }

    /// **A mapping the device refused is a fault in its words**, and
    /// one it never finished is a fault too: only the callback's
    /// success lets the read go on.
    #[test]
    fn a_map_callback_that_did_not_succeed_is_the_readbacks_fault() {
        use std::sync::mpsc::TryRecvError;
        assert_eq!(map_outcome(Ok(Ok(()))), Ok(()));
        assert_eq!(
            map_outcome(Ok(Err(wgpu::BufferAsyncError))),
            Err(ReadbackFault::Map(wgpu::BufferAsyncError.to_string())),
            "the callback's error is carried, not discarded"
        );
        for pending in [TryRecvError::Empty, TryRecvError::Disconnected] {
            assert!(
                matches!(map_outcome(Err(pending)), Err(ReadbackFault::Map(_))),
                "a mapping with no outcome after the wait is no answer: {pending:?}"
            );
        }
    }

    /// **A fault never leaves the readback to the next query.** A
    /// buffer left pending a map, or mapped, fails the next query's
    /// `queue.submit` (`BufferStillMapped`), and with no
    /// uncaptured-error handler that is a panic; so every fault
    /// rebuilds the buffer, and only a read that succeeded unmaps it.
    /// Which faults a device produces cannot be driven without one.
    #[test]
    fn every_readback_fault_rebuilds_the_buffer_and_only_a_read_unmaps_it() {
        assert_eq!(release_after(&Ok(IdMap::NOTHING)), Release::Unmap);
        assert_eq!(release_after(&Ok(7)), Release::Unmap);
        for fault in [
            ReadbackFault::Wait("lost".to_owned()),
            ReadbackFault::Map("refused".to_owned()),
            ReadbackFault::Short { len: 3 },
        ] {
            assert_eq!(
                release_after(&Err(fault.clone())),
                Release::Rebuild,
                "{fault}"
            );
        }
    }

    /// **A query's reply is the pass's outcome as it is**: its serial,
    /// and a fault posted as the fault. A `prepare` that folded the
    /// fault into [`IdMap::NOTHING`] would post `Ok(0)` here.
    #[test]
    fn a_query_posts_its_fault_as_the_fault_under_its_serial() {
        let answer = IdChannel::new();
        let query = IdQuery {
            cursor_ndc: [0.0; 2],
            viewport_px: [1.0; 2],
            serial: 7,
            answer: answer.clone(),
        };
        let fault = ReadbackFault::Wait("the device was lost".to_owned());
        query.reply(Err(fault.clone()));
        assert_eq!(
            answer.latest(),
            Some(IdReply {
                serial: 7,
                read: Err(fault)
            })
        );
        query.reply(Ok(IdMap::NOTHING));
        assert_eq!(
            answer.latest(),
            Some(IdReply {
                serial: 7,
                read: Ok(IdMap::NOTHING)
            }),
            "an empty picture is an answer, posted as one"
        );
    }

    /// **Both scene passes hand [`corner_count`]'s answer to `draw`,
    /// and neither reaches an index buffer.**
    ///
    /// The row above pins the VALUE; nothing headless can pin the
    /// call, because a draw needs a device and no adapter here has
    /// one. What is left is the text of the two call sites, read
    /// through the shared lexer so comments and literals — this row's
    /// own needles included — are not counted.
    ///
    /// It asserts that the two passes are spelled this way, not that
    /// the GPU executes them: the hosted viewer-render rows are what
    /// judge the picture.
    #[test]
    fn both_scene_passes_draw_the_corner_count_with_no_index_buffer() {
        let code = test_utils::source::code_only(include_str!("gpu.rs"));
        assert_eq!(
            code.matches(".draw(0..geometry.corners, 0..1)").count(),
            2,
            "the shaded pass and the id pass are the two draws over the scene's \
             buffers; a third, or one spelled differently, is outside what this \
             row and `corner_count` together cover"
        );
        for absent in [".draw_indexed(", ".set_index_buffer("] {
            assert_eq!(
                code.matches(absent).count(),
                0,
                "`{absent}` is back: the scene is non-indexed geometry, so an index \
                 buffer here is a permutation nothing produces"
            );
        }
    }

    /// **The device the running app gets, on whatever adapter this
    /// machine has** — the one door both real-device rows open theirs
    /// through.
    ///
    /// No adapter is a FAILURE, never a skip: see
    /// [`every_pass_builds_on_a_real_device`].
    fn app_device() -> (wgpu::Device, wgpu::Queue) {
        // `_from_env` so `WGPU_BACKEND` can steer these rows at an
        // operator's hand; with the variable unset it is every
        // backend the build has. No display handle: neither row opens
        // a surface, so there is no window to hand one from.
        let instance =
            wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
        let adapter =
            pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
                .expect(
                    "NO WGPU ADAPTER. The rows that open this device build and draw this \
                     module's passes on a real device and can report nothing without one, so \
                     they fail rather than passing emptily. Install a software ICD: `mesa-vulkan-drivers` supplies lavapipe, \
                     which needs no display (crates/viewer/README.md, headless).",
                );
        let info = adapter.get_info();
        println!(
            "viewer::gpu real device: adapter {:?} / {} ({:?}, driver {:?})",
            info.backend, info.name, info.device_type, info.driver
        );

        // THE APP'S DEVICE, NOT A PERMISSIVE ONE. This crate never
        // builds a `DeviceDescriptor`: `NativeOptions`' default
        // `wgpu_options` carries `egui_wgpu`'s own closure, and that
        // is what the running app requests. So this door ASKS THAT
        // CLOSURE rather than restating its limits or handing itself
        // `adapter.limits()` — at the adapter's limits a pipeline that
        // fits the hardware and exceeds what egui asks for builds
        // green here and panics at startup, which is the failure the
        // smoke row exists to close.
        let egui_wgpu::WgpuSetup::CreateNew(setup) =
            egui_wgpu::WgpuConfiguration::default().wgpu_setup
        else {
            panic!(
                "egui_wgpu's default setup is no longer `CreateNew`, so this row can no longer \
                 ask it for the device descriptor the app requests"
            );
        };
        let (device, queue) =
            pollster::block_on(adapter.request_device(&(setup.device_descriptor)(&adapter)))
                .expect("the adapter above must yield a device at the limits egui_wgpu asks for");
        (device, queue)
    }

    /// **Every pipeline in this module, built on a real device.**
    ///
    /// Device acquisition, shader-module compilation and each
    /// `create_render_pipeline` call are pure construction under
    /// wgpu's typed validation, and that validation refuses
    /// combinations the Rust types admit: a depth bias on a
    /// non-triangle topology, a vertex layout the WGSL does not
    /// declare, an attachment format the pipeline's blend state
    /// cannot take. Every one of those is raised when the
    /// application starts, on every adapter and every backend, and
    /// nothing above this seam can see them — G1 excuses pixel
    /// painting from a headless row, and pipeline construction is
    /// not pixel painting. This row is where the whole family gates.
    ///
    /// **Construction only.** No surface, no swapchain, no frame, no
    /// readback, and nothing is asserted about a pixel. What is
    /// asserted is that the device raised no validation error while
    /// [`ViewportRenderer::new`] built the shaded pipeline, the id
    /// pipeline and their 1x1 targets, and the edge pipeline.
    ///
    /// **Two formats, one axis.** [`shader_source`] branches on
    /// `is_srgb()`, not on the format, so `Bgra8Unorm` and
    /// `Bgra8UnormSrgb` sample both sides of the only branch it has —
    /// two shader modules and two sets of pipelines. The channel order
    /// is NOT sampled: `Rgba8Unorm`/`Rgba8UnormSrgb`, which a surface
    /// may well prefer, build no pipeline here.
    ///
    /// **No adapter is a FAILURE here, never a skip.** A row that
    /// goes green where no GPU exists reports the same thing whether
    /// the pipelines built or the driver was absent, and a reader
    /// cannot tell those apart — which is the exact defect this row
    /// exists to close. The environment owes this row an adapter:
    /// `mesa-vulkan-drivers` supplies lavapipe, it needs no display
    /// and no X server (crates/viewer/README.md, headless), and the
    /// panic in [`app_device`] names it when it is missing.
    #[test]
    fn every_pass_builds_on_a_real_device() {
        let (device, _queue) = app_device();

        // THE CENSUS, BOUND TO THE SOURCE. "Every pipeline" is a claim
        // only if something notices a new one: all four of this
        // file's `create_render_pipeline` calls are reached from
        // `ViewportRenderer::new`, and a fifth built lazily in a
        // frame path this row never enters would leave the row green
        // and its name unchanged.
        //
        // Read through the SHARED lexer, which is what
        // `crates/test-utils/tests/reader_census.rs` exists to make
        // the only way: a raw `matches` over the text counts the
        // needle in comments and in this row's own literals too, so it
        // would answer about prose rather than about calls. The code
        // view strips both, which is also why the needle needs no
        // splitting trick to avoid counting itself.
        assert_eq!(
            test_utils::source::code_only(include_str!("gpu.rs"))
                .matches(".create_render_pipeline(")
                .count(),
            4,
            "this module no longer builds exactly the four pipelines `ViewportRenderer::new` \
             builds. Route the new one through `new` so this row covers it, or narrow this \
             row's claim and its count together."
        );

        for target_format in [
            wgpu::TextureFormat::Bgra8Unorm,
            wgpu::TextureFormat::Bgra8UnormSrgb,
        ] {
            let scope = device.push_error_scope(wgpu::ErrorFilter::Validation);
            // Held until the scope is popped: the error is raised by
            // the calls inside `new`, and dropping the pipelines first
            // would not unsay it, but keeping the value is what makes
            // the construction the scope's subject rather than a
            // temporary's lifetime.
            let renderer = ViewportRenderer::new(&device, target_format);
            let error = pollster::block_on(scope.pop());
            assert!(
                error.is_none(),
                "{target_format:?}: {}",
                error.map_or_else(String::new, |e| e.to_string()),
            );
            drop(renderer);
            println!("  {target_format:?}: shaded, depth-reset, id and edge pipelines built");
        }
    }

    /// The index of a cube `side` metres a side, its corner at the origin.
    fn cube(side: f64) -> crate::pickindex::PickIndex {
        use editor_core::test_support::evaluate;
        use pncad::document::{CancelToken, Doc, EvalOptions, Node, ProfileProgram};

        use crate::generation::Generation;
        use crate::pickindex::{PickIndex, PictureKey};
        use crate::test_support::{inserted, len, placed, plate_delta, square_profile};

        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("pixel-cube", tol);
        let (doc, profile) = square_profile(&doc, side, tol);
        let (doc, cube) = inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(side),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let (doc, _) = placed(&doc, cube, tol);
        let eval = evaluate(
            &doc,
            None,
            &CancelToken::default(),
            &EvalOptions::default(),
            tol,
        );
        PickIndex::build(
            &doc,
            &eval,
            PictureKey::of(
                Generation::FIRST,
                plate_delta(),
                crate::world::Shown::none(),
            ),
            tol,
        )
        .expect("the cube indexes")
    }

    /// One painted frame, row by row from the top left.
    struct Painted {
        colour: Vec<[u8; 4]>,
        depth: Vec<f32>,
    }

    /// **`callback` painted into a target `side` pixels square**, through its
    /// own `prepare` and `paint`, over black.
    fn painted(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        resources: &mut egui_wgpu::CallbackResources,
        callback: &ViewportCallback,
        side: u32,
    ) -> Painted {
        use egui_wgpu::CallbackTrait as _;
        let screen = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [side; 2],
            pixels_per_point: callback.pixels_per_point,
        };
        let mut encoder = device.create_command_encoder(&Default::default());
        let _ = callback.prepare(device, queue, &screen, &mut encoder, resources);
        let extent = wgpu::Extent3d {
            width: side,
            height: side,
            depth_or_array_layers: 1,
        };
        let texture = |format| {
            device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: extent,
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        };
        let colour = texture(wgpu::TextureFormat::Bgra8Unorm);
        let depth = texture(DEPTH_FORMAT);
        let colour_view = colour.create_view(&Default::default());
        let depth_view = depth.create_view(&Default::default());
        {
            // Depth cleared to 1.0, as egui's painter clears it.
            let pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &colour_view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations::default(),
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
            let rect = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::Vec2::splat(side as f32));
            callback.paint(
                egui::PaintCallbackInfo {
                    viewport: rect,
                    clip_rect: rect,
                    pixels_per_point: callback.pixels_per_point,
                    screen_size_px: [side; 2],
                },
                &mut pass.forget_lifetime(),
                resources,
            );
        }
        let row = u64::from(side) * 4;
        assert_eq!(row % COPY_ROW_ALIGNMENT, 0, "one row is a whole copy row");
        let buffers = [
            (&colour, wgpu::TextureAspect::All),
            (&depth, wgpu::TextureAspect::DepthOnly),
        ]
        .map(|(texture, aspect)| {
            let readback = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: row * u64::from(side),
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            encoder.copy_texture_to_buffer(
                wgpu::TexelCopyTextureInfo {
                    texture,
                    mip_level: 0,
                    origin: wgpu::Origin3d::ZERO,
                    aspect,
                },
                wgpu::TexelCopyBufferInfo {
                    buffer: &readback,
                    layout: wgpu::TexelCopyBufferLayout {
                        offset: 0,
                        bytes_per_row: Some(row as u32),
                        rows_per_image: Some(side),
                    },
                },
                extent,
            );
            readback
        });
        queue.submit(std::iter::once(encoder.finish()));
        for buffer in &buffers {
            buffer.slice(..).map_async(wgpu::MapMode::Read, |_| {});
        }
        device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("the readback completes");
        let [colour, depth] = buffers.each_ref().map(|buffer| -> Vec<[u8; 4]> {
            buffer
                .slice(..)
                .get_mapped_range()
                .expect("the readback maps")
                .chunks_exact(4)
                .map(|b| [b[0], b[1], b[2], b[3]])
                .collect()
        });
        Painted {
            colour,
            depth: depth.into_iter().map(f32::from_le_bytes).collect(),
        }
    }

    /// **A pair's roles are told apart on a silhouette edge**, where the
    /// body hides one side of the line: the first is broken along it and
    /// the second is not.
    ///
    /// *Red if* the first role's shape is across the line alone, as two
    /// rails are: the body then leaves one unbroken line of either role.
    #[test]
    fn a_pairs_roles_are_told_apart_on_a_silhouette_edge() {
        const SIDE_PX: u32 = 256;
        const SIDE: f64 = 0.04;
        let (device, queue) = app_device();
        let index = cube(SIDE);
        let scene = Arc::new(index.scene().expect("the cube draws"));
        let camera = crate::camera::Camera::framing(scene.bounds(), 1.0).expect("the cube frames");
        let eye = camera.eye().to_array();
        // The cube's edges with one face toward the eye and one away: the
        // two faces at an edge along `axis` face along the other two axes.
        let faces_eye = |axis: usize, high: bool| {
            if high {
                eye[axis] > SIDE
            } else {
                eye[axis] < 0.0
            }
        };
        let mut silhouette = Vec::new();
        for axis in 0..3 {
            let [u, v] = [(axis + 1) % 3, (axis + 2) % 3];
            for (at_u, at_v) in [(false, false), (false, true), (true, false), (true, true)] {
                if faces_eye(u, at_u) != faces_eye(v, at_v) {
                    let end = |along: f64| {
                        let mut p = [0.0; 3];
                        p[axis] = along;
                        p[u] = if at_u { SIDE } else { 0.0 };
                        p[v] = if at_v { SIDE } else { 0.0 };
                        p
                    };
                    silhouette.push([end(0.0), end(SIDE)]);
                }
            }
        }
        assert_eq!(silhouette.len(), 6, "a cube's outline is six edges");
        let pixel = |p: [f64; 3]| {
            let [x, y, _] = camera
                .project(pncad::geom_core::Point3::from_array(p), 1.0)
                .expect("the camera projects")
                .expect("the cube is in front of the eye");
            let side = f64::from(SIDE_PX);
            [(x + 1.0) * 0.5 * side, (1.0 - y) * 0.5 * side]
        };
        let mut resources = egui_wgpu::CallbackResources::default();
        resources.insert(ViewportRenderer::new(
            &device,
            wgpu::TextureFormat::Bgra8Unorm,
        ));
        let mut frame = |marks: Composed| {
            let callback = ViewportCallback {
                scene: Arc::clone(&scene),
                revision: 1,
                view_projection: camera
                    .view_projection_f32(1.0)
                    .expect("the camera projects"),
                light_direction: [0.0, 0.0, -1.0],
                theme: Theme::DEFAULT,
                viewport_px: [SIDE_PX as f32; 2],
                pixels_per_point: 1.0,
                marks,
                id_query: None,
            };
            painted(&device, &queue, &mut resources, &callback, SIDE_PX).colour
        };
        let bare = frame(Composed::nothing());
        let mut narrowest = f64::INFINITY;
        for [a, b] in silhouette {
            // Of the places along the edge, those with a marked pixel
            // across it, and the pixels a place marks on average.
            let mut along = |role: usize| -> (Vec<bool>, f64) {
                let mut edges = EdgeOverlay::default();
                edges.pairs[role] = vec![a, b]
                    .into_iter()
                    .map(|p| p.map(|x| x as f32))
                    .collect();
                let drawn = frame(Composed::of_edges(edges));
                let [from, to] = [pixel(a), pixel(b)];
                let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
                let span = libm::hypot(dx, dy);
                let mut total = 0;
                let places: Vec<bool> = (4..span as usize - 4)
                    .map(|k| {
                        let share = k as f64 / span;
                        let marked = (-4..=4)
                            .filter(|&off| {
                                let off = f64::from(off) / span;
                                let x = from[0] + dx * share - dy * off;
                                let y = from[1] + dy * share + dx * off;
                                let at = y as usize * SIDE_PX as usize + x as usize;
                                drawn[at] != bare[at]
                            })
                            .count();
                        total += marked;
                        marked > 0
                    })
                    .collect();
                let wide = total as f64 / places.len() as f64;
                (places, wide)
            };
            let (dashed, _) = along(0);
            let (solid, wide) = along(1);
            println!("{a:?}..{b:?}: {wide:.2} px wide");
            narrowest = narrowest.min(wide);
            assert!(solid.iter().all(|&on| on), "the second role is unbroken");
            let gaps = dashed.windows(2).filter(|w| w[0] && !w[1]).count();
            assert!(
                gaps >= 2,
                "the first role is broken along {a:?}..{b:?}: {dashed:?}"
            );
        }
        assert!(
            narrowest < 3.5,
            "the premise: the body hides part of a line five pixels wide on one of the edges, \
             not {narrowest}"
        );
    }

    /// **What a seat takes is drawn as the line it is**, on the pixels, on a
    /// cube filling most of a pane 256 px square: through the solid, edged in
    /// the body's colour, and no wider where the line runs on behind the eye,
    /// as the axis of a bore looked down does. A mark on the body in the same
    /// place is hidden by it.
    ///
    /// *Red if* the lane is hidden with the rest, or the line's direction on
    /// screen is read off an end behind the eye.
    #[test]
    fn what_a_seat_takes_is_a_line_through_the_solid_and_past_the_eye() {
        use pncad::geom_core::Point3;

        const SIDE_PX: u32 = 256;
        const SIDE: f64 = 0.04;
        let (device, queue) = app_device();
        let index = cube(SIDE);
        let scene = Arc::new(index.scene().expect("the cube draws"));
        let camera = crate::camera::Camera::framing(scene.bounds(), 1.0).expect("the cube frames");
        let mut resources = egui_wgpu::CallbackResources::default();
        resources.insert(ViewportRenderer::new(
            &device,
            wgpu::TextureFormat::Bgra8Unorm,
        ));
        let mut frame = |edges: EdgeOverlay| {
            let callback = ViewportCallback {
                scene: Arc::clone(&scene),
                revision: 1,
                view_projection: camera
                    .view_projection_f32(1.0)
                    .expect("the camera projects"),
                light_direction: [0.0, 0.0, -1.0],
                theme: Theme::DEFAULT,
                viewport_px: [SIDE_PX as f32; 2],
                pixels_per_point: 1.0,
                marks: Composed::of_edges(edges),
                id_query: None,
            };
            painted(&device, &queue, &mut resources, &callback, SIDE_PX).colour
        };
        let bare = frame(EdgeOverlay::default());
        let given = |line: [Point3<f64>; 2]| EdgeOverlay {
            given: [
                line.map(|p| p.to_array().map(|x| x as f32)).to_vec(),
                Vec::new(),
            ],
            ..EdgeOverlay::default()
        };
        let middle = Point3::new(SIDE / 2.0, SIDE / 2.0, SIDE / 2.0);
        // Wholly inside the cube.
        let inside = [
            Point3::new(SIDE / 2.0, SIDE / 2.0, SIDE * 0.2),
            Point3::new(SIDE / 2.0, SIDE / 2.0, SIDE * 0.8),
        ];
        let hidden = frame(EdgeOverlay {
            selected: given(inside).given[0].clone(),
            ..EdgeOverlay::default()
        });
        assert!(hidden == bare, "a mark on the body is hidden by it");
        // Runs from inside the cube to behind the eye, off to its side.
        let eye = camera.eye();
        let past = [
            middle,
            eye + (eye - middle) * 0.5 + pncad::geom_core::Vec3::new(0.0, 0.0, SIDE),
        ];
        let half = GIVEN_HALF_WIDTH_POINTS + GIVEN_CASING_POINTS;
        let widest = 2.0 * f64::from(half) + 1.0;
        for (said, line) in [("inside", inside), ("past the eye", past)] {
            let drawn = frame(given(line));
            let changed: Vec<usize> = (0..bare.len())
                .filter(|&at| drawn[at] != bare[at])
                .collect();
            assert!(changed.len() > 40, "{said}: {} px drawn", changed.len());
            // The line's two ends on screen, off two points in front.
            let on_screen = |share: f64| {
                let [x, y, _] = camera
                    .project(line[0] + (line[1] - line[0]) * share, 1.0)
                    .expect("the camera projects")
                    .expect("in front of the eye");
                let side = f64::from(SIDE_PX);
                [(x + 1.0) * 0.5 * side, (1.0 - y) * 0.5 * side]
            };
            let [from, to] = [on_screen(0.0), on_screen(0.3)];
            let [dx, dy] = [to[0] - from[0], to[1] - from[1]];
            let span = libm::hypot(dx, dy);
            let off = |at: usize| {
                let x = (at % SIDE_PX as usize) as f64 + 0.5 - from[0];
                let y = (at / SIDE_PX as usize) as f64 + 0.5 - from[1];
                ((x * dy - y * dx) / span).abs()
            };
            let worst = changed.iter().map(|&at| off(at)).fold(0.0, f64::max);
            assert!(worst <= widest / 2.0, "{said}: {worst} px off its line");
            // The line down the middle in one colour, its edging in another.
            let colours = |within: core::ops::Range<f64>| {
                let mut of: Vec<[u8; 4]> = changed
                    .iter()
                    .filter(|&&at| within.contains(&off(at)))
                    .map(|&at| drawn[at])
                    .collect();
                of.sort_unstable();
                of.dedup();
                of
            };
            let core = f64::from(GIVEN_HALF_WIDTH_POINTS);
            let line = colours(0.0..core - 0.05);
            let edging = colours(core + 0.05..widest);
            assert_eq!((line.len(), edging.len()), (1, 1), "{said}");
            assert_ne!(line, edging, "{said}: edged in the body's colour");
        }
    }

    /// **Which faces of a solid the culled passes draw, read off a
    /// rendered frame.**
    ///
    /// Both solid passes cull back faces, so a face whose winding or
    /// whose `FrontFace` is wrong is ABSENT — not shaded oddly — and
    /// absent geometry reads as a modelling error. This row renders a
    /// cube the kernel built, through [`ViewportCallback`]'s own
    /// `prepare` (the id pass, at the app's 1x1 target) and `paint`
    /// (the shaded pass, into an offscreen target), from two opposite
    /// eyes, and asks at the centre of every face that faces the eye:
    ///
    /// - the id pass answers THAT face's id. A face the pass dropped
    ///   answers the one behind it, and a pass that culled nothing
    ///   would still answer correctly, so this reads the cull's
    ///   direction and not its presence;
    /// - the shaded pass left, at that pixel, the depth of that face's
    ///   own plane under the pixel's centre. The far face behind it,
    ///   a neighbouring face, or no face leaves a different one.
    ///
    /// **Which faces face the eye is decided without the winding**: a
    /// face's outward direction is its centre minus the cube's, which
    /// holds for any convex solid and asks nothing of the triangles
    /// the passes are testing.
    #[test]
    fn the_culled_passes_draw_every_face_that_faces_the_eye() {
        use egui_wgpu::CallbackTrait as _;

        use crate::camera::Camera;

        const SIDE_PX: u32 = 64;
        const SIDE: f64 = 0.04;
        let format = wgpu::TextureFormat::Bgra8Unorm;
        let (device, queue) = app_device();

        let index = cube(SIDE);
        let scene = Arc::new(index.scene().expect("the cube draws"));

        // Each face's centre: the middle of its corners' box, which on
        // a planar axis-aligned square is the square's own centre.
        let mut boxes: std::collections::BTreeMap<u32, ([f64; 3], [f64; 3])> =
            std::collections::BTreeMap::new();
        for (corner, &id) in scene.positions().iter().zip(scene.ids()) {
            let (lo, hi) = boxes.entry(id).or_insert(([f64::MAX; 3], [f64::MIN; 3]));
            for ((lo, hi), &x) in lo.iter_mut().zip(hi.iter_mut()).zip(corner) {
                *lo = lo.min(f64::from(x));
                *hi = hi.max(f64::from(x));
            }
        }
        let faces: Vec<(u32, [f64; 3])> = boxes
            .iter()
            .map(|(&id, (lo, hi))| (id, std::array::from_fn(|a| 0.5 * (lo[a] + hi[a]))))
            .collect();
        assert_eq!(
            faces.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            index.ids().ids().collect::<Vec<_>>(),
            "the scene draws exactly the cube's six ids, none of them NOTHING"
        );
        assert_eq!(faces.len(), 6, "a cube has six faces");

        let aspect = 1.0;
        let framed = Camera::framing(scene.bounds(), aspect).expect("the cube frames");
        let behind = Camera::new(
            framed.target(),
            framed.distance(),
            framed.yaw() + std::f64::consts::PI,
            -framed.pitch(),
            framed.fov_y(),
            framed.scene_radius(),
        )
        .expect("the opposite eye is a camera");
        let centre = framed.target();
        let centre = centre.to_array();

        let mut resources = egui_wgpu::CallbackResources::default();
        resources.insert(ViewportRenderer::new(&device, format));
        let mut seen = std::collections::BTreeSet::new();
        for (view, camera) in [("framed", &framed), ("behind", &behind)] {
            let eye = camera.eye();
            let eye = eye.to_array();
            let facing: Vec<(u32, [f64; 3])> = faces
                .iter()
                .copied()
                .filter(|(_, c)| {
                    (0..3)
                        .map(|a| (c[a] - centre[a]) * (eye[a] - c[a]))
                        .sum::<f64>()
                        > 0.0
                })
                .collect();
            assert_eq!(
                facing.len(),
                3,
                "{view}: an eye off every axis sees three faces of a cube"
            );
            let view_projection = camera
                .view_projection_f32(aspect)
                .expect("the camera projects");
            let ndc = |p: [f64; 3]| {
                camera
                    .project(pncad::geom_core::Point3::from_array(p), aspect)
                    .expect("the camera projects")
                    .expect("the cube is in front of the eye")
            };
            let callback = |id_query: Option<IdQuery>| ViewportCallback {
                scene: Arc::clone(&scene),
                // One scene for both eyes, so one revision: the second
                // eye draws the buffers the first uploaded.
                revision: 1,
                view_projection,
                light_direction: [0.0, 0.0, -1.0],
                theme: Theme::DEFAULT,
                viewport_px: [SIDE_PX as f32; 2],
                pixels_per_point: 1.0,
                marks: Composed::nothing(),
                id_query,
            };
            let screen = egui_wgpu::ScreenDescriptor {
                size_in_pixels: [SIDE_PX; 2],
                pixels_per_point: 1.0,
            };

            // The id pass, one query per facing face, as the app asks it.
            for (serial, &(id, face)) in (1..).zip(&facing) {
                let [x, y, _] = ndc(face);
                let answer = IdChannel::new();
                let mut encoder = device.create_command_encoder(&Default::default());
                let _ = callback(Some(IdQuery {
                    cursor_ndc: [x as f32, y as f32],
                    viewport_px: [SIDE_PX as f32; 2],
                    serial,
                    answer: answer.clone(),
                }))
                .prepare(&device, &queue, &screen, &mut encoder, &mut resources);
                let answer = answer
                    .latest()
                    .unwrap_or_else(|| panic!("{view}: the id pass ran"));
                assert_eq!(
                    answer.serial, serial,
                    "{view}: the id pass answered this query"
                );
                assert_eq!(
                    answer.read,
                    Ok(id),
                    "{view}: the id pass at the centre of face {id} answers another id — the \
                     face that faces the eye was culled and the one behind it answered"
                );
                seen.insert(id);
            }

            // The shaded pass, into a pane-sized target, depth kept.
            let texels = painted(&device, &queue, &mut resources, &callback(None), SIDE_PX).depth;
            for &(id, face) in &facing {
                let [x, y, _] = ndc(face);
                let px = ((x + 1.0) * 0.5 * f64::from(SIDE_PX)) as usize;
                let py = ((1.0 - y) * 0.5 * f64::from(SIDE_PX)) as usize;
                let drawn = f64::from(texels[py * SIDE_PX as usize + px]);
                // The depth THIS face has at the sampled pixel: the ray
                // through the pixel's centre, met with the face's plane
                // (the axis its box is flat on) and projected.
                let (lo, hi) = boxes[&id];
                let flat = (0..3)
                    .min_by(|&a, &b| (hi[a] - lo[a]).total_cmp(&(hi[b] - lo[b])))
                    .expect("three axes");
                let ray = camera
                    .ray_through(
                        [px as f64 + 0.5, py as f64 + 0.5],
                        crate::input::ViewportSize {
                            width_px: f64::from(SIDE_PX),
                            height_px: f64::from(SIDE_PX),
                        },
                    )
                    .expect("a pixel of the target names a ray");
                let origin = ray.origin.to_array();
                let dir = ray.dir.to_array();
                let t = (face[flat] - origin[flat]) / dir[flat];
                let hit: [f64; 3] = std::array::from_fn(|a| origin[a] + t * dir[a]);
                assert!(
                    (0..3).all(|a| a == flat || (lo[a] < hit[a] && hit[a] < hi[a])),
                    "{view}: pixel {px},{py} is not inside face {id} ({hit:?}), so its depth \
                     says nothing about that face"
                );
                let expected = ndc(hit)[2];
                // Measured on llvmpipe, the drawn depth agrees with this
                // to at most 3.1e-7 relative (f32 vertices and depth
                // against an f64 ray). Another face's plane at the same
                // pixel lies percent away, so 1e-4 leaves the raster
                // ~300x room and still names which face was drawn.
                assert!(
                    (drawn - expected).abs() <= 1e-4 * expected,
                    "{view}: the shaded pass at pixel {px},{py}, inside face {id}, left depth \
                     {drawn} where that face lies at {expected} — the face that faces the eye \
                     was not drawn there"
                );
            }
        }
        assert_eq!(
            seen.len(),
            6,
            "the two eyes between them see every face: {seen:?}"
        );
    }
}
