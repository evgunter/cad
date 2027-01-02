//! Sweep operations: solids from validated 2-D profiles —
//! [`fn@extrude`], [`fn@revolve`], [`loft_body`] and
//! [`loft_profiles`], [`sweep_body`] (path sweep), [`fn@skin`],
//! [`tube_along_arc`], and the blend family ([`mod@fillet`],
//! [`mod@chamfer`], [`mod@blend`]).
//!
//! This crate sits on top of the whole M2 stack: it consumes the
//! `profile` crate's [`profile::ValidatedProfile`] (the only accepted
//! input — raw profiles must pass `Profile::validate` first), drives
//! `topo`'s certified Euler operators (Mäntylä ch. 12's translational
//! sweep, re-derived under our counterclockwise convention), and
//! attaches real geometry throughout: D2 intensional edge descriptions
//! with certified carrier caches (`geom-brep`), analytic side surfaces
//! (`geom`), cap planes that are their station's frame. Every
//! topology-determining comparison goes through named trilean
//! predicates (Q1); every failure is a typed error (D4 ¶3); everything
//! is generic over [`geom_core::Real`] via the [`geom_core::Decide`]
//! door and instantiates at `f64`, `Dual<f64>`, `Interval`, and
//! `Dual<Interval>` (D8) — including inexact (non-dyadic, rotated,
//! arc-carrying) geometry at `Interval`, since geom-core's
//! tight-square `norm_squared` fix (M2 PR 3 fix pass, B1) keeps
//! straddling-zero residual enclosures decorated through `sqrt`.
//!
//! # Direction conventions (normative, stated once — owned here)
//!
//! The profile crate canonicalizes loops in **sketch coordinates**: the
//! outer loop counterclockwise, holes clockwise, viewed from the tip of
//! the sketch plane's normal `n = u × v` (the placement's third linear
//! column). The sweep owns how that winding meets 3-space:
//!
//! - **Extrusion direction.** The extrusion vector `w` must leave the
//!   sketch plane, and may lean off `n` by any amount
//!   ([`Extrusion::Vector`]). The signed
//!   normal component `w · n` classifies through the named predicate
//!   `ExtrusionRead::NormalComponent` (margin in meters — it *is* the
//!   displacement): definitely positive or negative proceeds; zero
//!   (in-plane, or a sliver-thin extrusion) is
//!   [`ExtrudeError::DegenerateExtrusion`]; in-band escalates. The
//!   `Distance` door decides its depth through the same predicate and
//!   takes the sign from its [`ExtrudeSide`] alone: a depth is a size,
//!   so a definitely negative one is
//!   [`ExtrudeError::NegativeDepth`].
//! - **Which cap carries the profile winding.** The **bottom cap lies
//!   on the sketch plane**, the top cap on the plane translated by `w`.
//!   Under the ratified interior-left rule (outer loops
//!   counterclockwise viewed from outside), the cap whose outward side
//!   is `+n` carries the canonical winding: extruding along `+n`
//!   (`w · n > 0`) puts the canonical winding on the **top** cap;
//!   extruding along `−n` puts it on the **bottom** cap. Implementation
//!   form: the swept-face loops traverse the canonical chains as-is for
//!   `w · n > 0` and **reversed** (endpoints swapped, sweeps negated,
//!   turns flipped — the profile crate's reversal involution) for
//!   `w · n < 0`; the built solid is outward-oriented in both cases.
//! - **Arc carriers: axis = turn-signed plane normal.** A profile arc
//!   segment's carrier circle (rim edges) and carrier cylinder (side
//!   faces) take `axis = +n` for a counterclockwise (positive-turn)
//!   segment and `axis = −n` for a clockwise one, so that increasing
//!   carrier parameter always runs along the segment's traversal —
//!   satisfying the ratified `he_plus` forward contract with positive
//!   parameter spans. The span is the arc's |Δθ|, spelled as the
//!   stored sweep signed by the decided turn (never endpoint `atan2`,
//!   never `abs`): that is the expression the swept span identity is
//!   registered about, and it is the very node the pushforward turns
//!   through. A carrier circle's `u_ref` points from the center at the
//!   segment's start vertex; a shared side cylinder's `u_ref` comes
//!   from the first segment of its cosurface run in sweep order (seam
//!   placement is conventional data, D2 — no `Seam` edges exist in an
//!   extrusion, and none of these choices obstructs PR 5's use of
//!   `Seam { surface }` at `u = 0`).
//!
//! # What an extrusion stores (the D2 story, applied)
//!
//! - **Side struts** — `MappedSource::ExtrudedPoint { point, place,
//!   vec }` over a whole range; **bottom rims** minted as `MappedSource::PlacedSegment` at
//!   the sketch placement; **top rims** minted as `PlacedSegment` at
//!   the placement translated by `w` (PR 3's binding handoff).
//! - **Profile-corner joins** (struts) re-describe once both side
//!   faces exist, by the strut's whole wedge: the rule is stated once,
//!   at [`mod@extrude`]'s step 4.
//! - **Cap–wall rims** re-describe by the same reading once both cap
//!   planes are set, every rim (bottom and top, outer and ring loops)
//!   as `Intersection { cap plane, side surface, witness }` on a crease
//!   (the ratified rim decision — Ev, M2-LOG 2026-07-19):
//!   [`mod@extrude`]'s step 6.
//! - **Cosurface runs**: adjacent segments on the
//!   identical-by-construction surface — collinear line segments (one
//!   plane), same-turn arcs on one carrier circle (one cylinder) — are
//!   one run, decided by the named predicates `CosurfaceRead::SidePlanes`
//!   (margin: perpendicular distance of the next chord's far endpoint
//!   from the previous carrier line) and `CosurfaceRead::SideCylinders`
//!   (margin: center distance plus radius difference, meters), and a
//!   run sweeps ONE wall (crate README, "Walls: one per run"). All of a
//!   loop's consecutive-pair decisions (including the wrap pair at the
//!   canonical start vertex) are made **before any wall is minted**, so
//!   a run that crosses the canonical start is one wall too; its
//!   surface is built from the run's first segment in sweep order, a
//!   cylinder's `u_ref` aimed at the run's leading vertex. Where arcs
//!   on one carrier keep separate walls — a circle's canonical cut, a
//!   partial revolve's arcs — the walls share the surface **key**
//!   (`FaceSurface::Shared`, stating each wall's own `sense` beside
//!   it). Smooth joins across genuinely distinct surfaces (line–arc
//!   tangency: plane–cylinder) keep distinct surfaces and a
//!   conventional join edge.
//! - **Caps** via `swept::cap_plane`: the station's frame (the sketch
//!   plane, or it carried by the sweep's rigid motion): its origin and
//!   first axis, and its normal signed by the profile's validated
//!   winding (an outer loop runs counterclockwise about the sketch
//!   normal) and the traversal. Nothing is fitted to the vertices, so a
//!   large convex arc's inscribed polygon, whose own winding it can
//!   reverse, is never read.
//!
//! # Holes
//!
//! A profile hole becomes a ring in **both** caps plus a band of wall
//! faces: the hole cycle is planted in the swept face as a ring
//! (strut `mev` + `kemr` — the §9.3 hole-planting state — then grown
//! and closed), its transient disc face is consumed by a same-shell
//! `kfmrh` that demotes the disc's loop into the bottom cap — the genus
//! supplier: an extrusion with `h` holes has genus `h` (its boundary is
//! an `h`-holed torus; the component Euler–Poincaré identity
//! `v − e + f − r = 2(1 − g)` balances with `r = 2h` rings).
//!
//! # K-telemetry
//!
//! Decisions here are name-tagged through the same local funnel shape
//! as `geom-brep`'s, which delegates to the unified recorder funnel
//! `geom_core::k_stats::decide` (M2 PR 7) — a `Probe`-lane run records
//! every decision under its predicate name.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
pub mod extrude;
pub mod loft;
pub mod path_sweep;
pub mod revolve;
pub mod screw;
pub mod skin;
pub mod strut;
// The lowering the sweep verbs share (its own docs say what is in it
// and what deliberately is not); crate-internal, so not `pub`.
mod swept;
mod wrap;
// The gate is the module's own subject — see its docs for why
// `cfg(test)` cannot serve and what each arm buys. `doc(hidden)`
// because this repo's rustdoc gate runs `--all-features`, which turns
// `test-support` ON: without it the gate would publish, as public API, a
// module whose docs say it is not one.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
pub mod test_support;

/// What every sweep refuses a profile with no loops in: the empty
/// region is a profile's document state, and sweeps nothing.
pub(crate) const EMPTY_PROFILE: &str =
    "the profile has no loops — nothing to sweep. Recourse: add a loop to the profile";

pub use extrude::{
    ExtrudeError, ExtrudeSide, Extruded, ExtrudedRegion, Extrusion, ExtrusionRead, Leaning,
    SideWall, extrude,
};
pub use loft::{
    LoftError, LoftRead, Lofted, LoopSegment, OneWall, PinnedSite, Seam, decision_words, loft_body,
    loft_profiles, sweep_body,
};
pub use path_sweep::{
    PathLeg, PathSlab, PathSweepError, PathSwept, PathSweptRegion, PathWall, path_sweep,
};
pub use revolve::tube::{
    TubeDecision, TubeError, TubeWindow, tube_along_arc, tube_along_arc_hollow,
};
pub use revolve::{
    BandWall, Cavity, CavityOrigin, ClearanceDecision, ClosingMerge, EllipseOffAxis, PathTurnRead,
    Revolution, RevolveAxis, RevolveError, RevolveRead, Revolved, RevolvedKind, RevolvedRegion,
    WedgeCaps, WedgeCapsError, WedgeFrames, revolve, revolve_admits, revolved_caps,
};
pub use screw::{
    RefusalPart, ScrewExtent, ScrewRead, ScrewSeam, ScrewSection, ScrewSweepError, ScrewSwept,
    screw_sweep,
};
// `SketchSegment` is re-exported for `segment_curve`, the retained
// 2-D-segment → 3-D-curve door (step-export builds exact arc path
// legs through it — the LIB-U4 exact-path territory): a caller must
// be able to spell its input without depending on `geom-brep`
// directly. Loft/sweep SECTIONS no longer speak it (LIB-U3): they
// are `Section`s — lists of `profile::ProfileLoop` tables or of the
// path lattice's `profile::ConstructedLoop`s, re-exported here so
// section authors need not depend on `profile` directly.
pub use geom_brep::{ChordRefusal, SketchLine, SketchSegment};
pub use profile::{ConstructedLoop, ProfileLoop};
pub use skin::{
    ArcSweepDecision, LoftGeometry, PathCarryRead, PathDecision, ProfileRefusal, Section,
    SectionLoop, SegmentError, SkinError, loft_geometry, loft_parameters, make_compatible,
    segment_curve, skin, skin_on, skin_parameters, sweep_geometry, sweep_places,
};

pub use strut::{
    LoftMatch, MatchError, MatchSite, Rim, Round, Strut, StrutEnd, StrutRead, Struts, WallsMeet,
};
pub use swept::CosurfaceRead;
pub use wrap::{Faced, FacedBy, WrapRead};

pub mod blend;
pub mod chamfer;
pub mod fillet;

// The sphere cases of `topo`'s executed-offer census, whose raises need
// this crate's balls.
#[cfg(test)]
mod offer_rows;

/// **A stored edge is restated through `topo`'s restatement door**
/// (`topo::Body::restate_stored_edge`, which certifies it as the
/// kernel's), never through `set_edge_curve`, which certifies a carrier
/// as the caller's. Each file of this crate that calls that door is
/// listed with its count, every call certifying a carrier the file
/// computes, so a new call cannot land without its author deciding
/// which it is. A re-chart (`set_face_surfaces_describing`) is not
/// counted: its listing says of each edge whether it keeps its curve,
/// and the door certifies a kept one as the kernel's.
///
/// It reads spelling over every source file, tests included, with
/// comments and literals blanked. It cannot match a door reached
/// through a macro's expansion or an alias of `Body`'s method.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod restatement_census {
    use test_utils::source::{boundary_after, boundary_before, code_only, crate_dir, rust_sources};

    /// `topo`'s re-description door that certifies a carrier as its
    /// caller's.
    const DOORS: [&str; 1] = ["set_edge_curve"];

    /// Each call of a door in [`DOORS`], by file and door: a loft strut,
    /// as the column of both walls it parts or its one wall's boundary
    /// iso (`loft.rs`), a screw's rims and struts on the rows of the walls
    /// they bound, and on a wall that is a cylinder a rim on its circle and a
    /// strut on the other wall's column (`screw.rs`), a blend's contact edge on
    /// the carrier its surgery builds (`blend/surgery.rs`), and the same edge on
    /// the same carrier in the body that its carve cut it in, where a straight
    /// stand-in is stored (`blend/cut_parts.rs`).
    const COMPUTED: [(&str, &str, usize); 4] = [
        ("blend/cut_parts.rs", "set_edge_curve", 1),
        ("blend/surgery.rs", "set_edge_curve", 1),
        ("loft.rs", "set_edge_curve", 1),
        ("screw.rs", "set_edge_curve", 4),
    ];

    #[test]
    fn callers_doors_certify_only_computed_carriers() {
        let src = crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut found: Vec<(String, &str, usize)> = Vec::new();
        for path in rust_sources(&src) {
            let code = code_only(&std::fs::read_to_string(&path).unwrap());
            let file = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            for door in DOORS {
                let calls = code
                    .match_indices(door)
                    .filter(|&(at, _)| {
                        boundary_before(&code, at) && boundary_after(&code, at + door.len())
                    })
                    .count();
                if calls > 0 {
                    found.push((file.clone(), door, calls));
                }
            }
        }
        let listed: Vec<(String, &str, usize)> = COMPUTED
            .iter()
            .map(|&(file, door, calls)| (file.to_owned(), door, calls))
            .collect();
        assert_eq!(
            found, listed,
            "a call of a caller's door changed: a stored edge restated goes through \
             `Body::restate_stored_edge`; a computed carrier is listed in `COMPUTED`"
        );
    }
}
