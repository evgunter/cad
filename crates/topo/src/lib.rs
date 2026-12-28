//! Topology arenas, [`Body<T>`], and the structural validation harness —
//! the `topo` layer with M1's half-edge representation (D1 in
//! `docs/DESIGN.md`).
//!
//! A B-rep body is a plain value: typed generational arenas
//! (slotmap-style, D1) for the seven manifold topology kinds — solid,
//! shell, face, loop, half-edge, edge, vertex — plus geometry arenas,
//! plus a D5 provenance record per entity from birth. M1 PR 1 landed the
//! half-edge structure itself (adjacency, orientation conventions, the
//! tier-1 structural validator); PR 2 added the first Euler operators —
//! [`Body::mvfs`](crate::construction::Construct::mvfs), [`Body::mev`](crate::construction::Construct::mev), [`Body::mef`](crate::construction::Construct::mef) (see [`euler`]) — the
//! sanctioned construction path; PR 3 added the ring/genus operators —
//! [`Body::kemr`](crate::construction::Construct::kemr), [`Body::mekr`](crate::construction::Construct::mekr), [`Body::kfmrh`](crate::construction::Construct::kfmrh) — and the non-Euler
//! [`Body::ring_move`](crate::construction::Construct::ring_move) helper (see [`euler_ring`]); PR 4 completed the
//! ten-operator catalog with the kill-direction duals — [`Body::kvfs`](crate::construction::Construct::kvfs),
//! [`Body::kev`](crate::construction::Construct::kev), [`Body::kef`](crate::construction::Construct::kef), [`Body::mfkrh`](crate::construction::Construct::mfkrh) (see [`euler_kill`]) —
//! plus the make/kill roundtrip property-test machinery; PR 5 completed
//! the validator (validity tiers — [`fn@validate`] accepts every
//! Euler-reachable state, [`validate_closed`] the finished closed
//! solids) and retired the raw-insertion builder to `pub(crate)`: **the
//! Euler operators are the only public construction path** (D1).
//!
//! **M2 PR 3 — real geometry.** The M0 placeholder geometry retired:
//! the curve arena holds certified `geom_brep::EdgeCurve`s (D2
//! intensional description + carrier cache + certification record) and
//! the surface arena holds `geom::Surface`s. Edge-minting
//! operators take an uncertified `EdgeCurveSpec` and run the D4 ¶2
//! certification gate before mutating (chord-line sugar:
//! [`Body::mev_line`](crate::construction::Construct::mev_line) / [`Body::mef_chord`](crate::construction::Construct::mef_chord) / [`Body::mekr_chord`](crate::construction::Construct::mekr_chord) /
//! [`Body::mfkrh_plug`](crate::construction::Construct::mfkrh_plug)); face-minting operators take a
//! [`FaceSurface`](crate::construction::FaceSurface) spec; the two attachment setters
//! ([`Body::set_face_surface`](crate::construction::Construct::set_face_surface), [`Body::set_edge_curve`](crate::construction::Construct::set_edge_curve) — see
//! [`attach`]) cover the construction-order cases mint-time attachment
//! cannot reach. Tier 3 ([`validate_geometric`]) re-runs every
//! certification at rest and adds the dihedral classification pass.
//!
//! # Orientation conventions
//!
//! Documented **once**, in the [`entity`] module docs: the interior-left
//! rule (counterclockwise outer loops viewed from outside), antiparallel
//! half-edge pairs, derived end vertices, the vertex-orbit step, and the
//! GWB-is-mirrored transcription warning. Start there before touching
//! topology code.
//!
//! # The genericity boundary (Q1, settled by this crate's shape)
//!
//! `Body<T>` is **scalar-free topology plus geometry arenas over `T`**.
//! Topology entities contain no scalar values and no comparisons — only
//! typed keys — while the geometry arenas (points, curves, surfaces) are
//! the only `T`-carrying storage. Topology never branches on `T`: every
//! topology-determining decision was made at construction time through
//! named predicates (Q1 in `docs/DESIGN.md`), and a body is the *result*
//! of those decisions. An interval replay therefore materializes a
//! `Body<Interval>` with identical topology keys and interval-valued
//! geometry.
//!
//! # Determinism (D9)
//!
//! Arena iteration is slot-index order — deterministic given identical
//! construction history, which the pure-replay model guarantees. The
//! standing invariant (documented at [`body`]): no arena iteration may
//! feed a geometry decision unless the construction sequence is itself
//! deterministic; accordingly this crate contains no `HashMap`/`HashSet`.
//! Half-edge traversal is **bounded** — the walks cap at the arena
//! length and fail loud instead of spinning on corrupt input (the kernel
//! never hangs, D9).
//!
//! # Example
//!
//! Build the unit cube through the Euler operators — the §9.4.2-minimal
//! sequence, 1 `mvfs` + 7 `mev` + 5 `mef` — and validate it at both
//! tiers. Every intermediate state is tier-1 valid ([`fn@validate`]); the
//! finished cube is a tier-2 closed solid ([`validate_closed`]).
//!
//! ```
//! use geom_core::Point3;
//! use topo::Body;
//! use topo::construction::{Construct, MefSite, MevSite};
//! use geom_core::Tol;
//!
//! # fn run() -> Result<(), topo::EulerOpError> {
//! let tol = Tol::witness();
//! let pt = Point3::new;
//! let mut body = Body::<f64>::new();
//!
//! // The seed: solid + shell + one face holding lone vertex A.
//! let seed = body.mvfs(pt(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)?;
//! // The bottom rim A → B → C → D, grown by three mev …
//! let e_ab = body.mev_line(MevSite::Lone { r#loop: seed.r#loop }, pt(1.0, 0.0, 0.0), tol)?;
//! let strut = |he| MevSite::Fan { he1: he, he2: he };
//! let e_bc = body.mev_line(strut(e_ab.he_minus), pt(1.0, 1.0, 0.0), tol)?;
//! let e_cd = body.mev_line(strut(e_bc.he_minus), pt(0.0, 1.0, 0.0), tol)?;
//! // … and closed by a mef splitting off the bottom face.
//! let he_dc = body.find_half_edge(seed.face, e_cd.vertex, e_bc.vertex).unwrap();
//! let f_bot = body.mef_chord(MefSite::Chords { he1: he_dc, he2: e_ab.he_plus }, tol)?;
//! // Four vertical struts up from the rim …
//! let e_aa = body.mev_line(strut(e_ab.he_plus), pt(0.0, 0.0, 1.0), tol)?;
//! let e_bb = body.mev_line(strut(e_bc.he_plus), pt(1.0, 0.0, 1.0), tol)?;
//! let e_cc = body.mev_line(strut(e_cd.he_plus), pt(1.0, 1.0, 1.0), tol)?;
//! let e_dd = body.mev_line(strut(f_bot.he_plus), pt(0.0, 1.0, 1.0), tol)?;
//! // … and four mef close the side faces (the seed face becomes the top).
//! let chord = |he1, he2| MefSite::Chords { he1, he2 };
//! let f_front = body.mef_chord(chord(e_aa.he_minus, e_bb.he_minus), tol)?;
//! body.mef_chord(chord(e_bb.he_minus, e_cc.he_minus), tol)?;
//! body.mef_chord(chord(e_cc.he_minus, e_dd.he_minus), tol)?;
//! body.mef_chord(chord(e_dd.he_minus, f_front.he_plus), tol)?;
//!
//! assert_eq!(body.vertices().count(), 8);
//! assert_eq!(body.edges().count(), 12);
//! assert_eq!(body.faces().count(), 6);
//! assert_eq!(topo::validate(&body), Ok(()));        // tier 1: euler-valid
//! assert_eq!(topo::validate_closed(&body), Ok(())); // tier 2: closed solid
//!
//! // Mid-construction scaffolding is tier-1 legal but not tier-2: a
//! // strut fails `validate_closed` with a typed, entity-named error.
//! let scaffold = body.mev_line(strut(e_ab.he_plus), pt(2.0, 0.0, 0.0), tol)?;
//! assert_eq!(topo::validate(&body), Ok(()));
//! assert_eq!(
//!     topo::validate_closed(&body),
//!     Err(vec![topo::ValidationError::ScaffoldingStrutVertex {
//!         vertex: scaffold.vertex,
//!     }]),
//! );
//! # Ok(()) }
//! # run().unwrap();
//! ```

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
// A comment on a `mod` declaration below is `//`, never `///`: an outer
// doc comment merges into the module's own `//!` docs and makes rustdoc
// resolve their intra-doc links in this file's scope instead of theirs.
/// The seal of the lane traits (`QuadLaneOf`, `RegionLaneOf`,
/// `ClearanceLaneOf`, `SectionLaneOf`, `ShellDoorOf`, `DraftDoorOf`): each is
/// implemented by its lane and by [`geom_core::NoLane`], and by nothing
/// else.
mod lane_seal {
    pub trait Sealed {}

    /// The seal on [`crate::AtRestPolicy::at_base`] and
    /// [`crate::AtRestPolicy::turn_at_base`]: only this crate can name it,
    /// so only this crate's readers ask the base.
    pub struct Token(pub(crate) ());

    /// **A question [`crate::AtRestPolicy::at_base`] asks of a body copied
    /// out**: what a dual may not decide for itself, decided by its base's
    /// own code. A key the question holds names the same cell in the copy
    /// ([`crate::copy_out`], keys for keys).
    pub trait AskedAtBase<T: crate::AtRestPolicy> {
        /// The base's answer.
        type Answer;

        /// Asks `base`, the body's copy at the base scalar.
        fn ask(self, base: &crate::Body<T::Value>, tol: geom_core::Tol) -> Self::Answer
        where
            T::Value: crate::AtRestPolicy;
    }

    /// The loop [`crate::AtRestPolicy::turn_at_base`] is asked: its
    /// sides, how many edges were left out of it, and the face's normal.
    pub struct BaseLoop<'a, T: geom_core::Real>(
        pub(crate) &'a [crate::loop_winding::turn::Side<'a, T>],
        pub(crate) usize,
        pub(crate) geom_core::Vec3<T>,
    );

    /// What [`crate::AtRestPolicy::turn_at_base`] answers.
    pub struct BaseTurn(pub(crate) crate::loop_winding::LoopWinding);
    impl Sealed for geom_core::NoLane {}
    impl<T: geom_core::Certifies> Sealed for crate::QuadLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::RegionLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::ClearanceLane<T> {}
    impl<T: geom_core::Certifies> Sealed for crate::SectionLane<T> {}
    impl<T: geom_core::Certifies + crate::AtRestPolicy> Sealed for crate::ShellDoor<T> {}
    impl<T: geom_core::Certifies + crate::AtRestPolicy> Sealed for crate::DraftDoor<T> {}
}

#[cfg(test)]
mod admission_family_rows;
pub mod attach;
pub mod body;
pub mod boolean;
pub(crate) mod bound_side;
pub(crate) mod boxes;
mod carry;
pub(crate) mod carrier_pair;
pub(crate) mod carve;
mod cell;
pub mod cell_region;
pub(crate) mod census;
pub(crate) mod chain_parity;
pub mod chart;
pub(crate) mod chart_groups;
pub mod chart_iso;
pub mod chart_region;
pub(crate) mod chord_join;
mod clear_point;
pub mod clearance;
pub mod coincidence;
pub mod construction;
pub mod contact;
pub(crate) mod contact_records;
pub mod contact_verify;
mod contain;
mod contain_loop;
pub mod containment;
pub mod copy_out;
mod edge_pieces;
#[cfg(test)]
mod ladder_site_rows;
mod over_base;
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod over_base_delta_rows;
#[cfg(test)]
#[allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
mod over_base_review_rows;
pub use over_base::OverBase;
pub mod cover;
pub(crate) mod describe;
mod draft;
mod edge_in_corner;
pub(crate) mod edge_join;
pub(crate) mod edges_apart;
pub mod entity;
pub mod euler;
pub mod euler_kill;
pub mod euler_ring;
#[cfg(test)]
pub(crate) mod euler_theorem;
pub(crate) mod face_balls;
pub(crate) mod face_boundary;
pub mod face_boxes;
pub mod face_normal;
pub(crate) mod face_reach;
pub(crate) mod faces_meet;
mod finish;
#[cfg(test)]
mod fit_mutants;
#[cfg(test)]
pub(crate) mod fixtures;
pub(crate) mod fuse;
pub mod geometry;
pub(crate) mod glue;
pub(crate) mod graft;
pub(crate) mod injective;
#[cfg(test)]
mod near_run_bodies;
pub(crate) mod order_two;
#[cfg(test)]
mod polyhedron_by_euler_ops;
#[cfg(test)]
mod poses;
pub(crate) mod region;
#[cfg(test)]
mod rest_rows;
mod rim_wedge;
pub(crate) mod ruled_region;
pub mod solid_contain;
#[cfg(test)]
pub(crate) mod source_walk;
#[cfg(test)]
mod surface_stratum_rows;
pub(crate) mod tangent_line;
mod tied_vertex;
#[cfg(test)]
mod tongue_rows;
pub use edge_in_corner::AlongRefused;
pub(crate) mod touch_at_rest;
pub use loop_crossing::SelfMeetingUnread;
pub use tied_vertex::{TieGap, TieRefused};

#[cfg(any(test, feature = "test-support"))]
thread_local! {
    /// The cuts each of this thread's sphere cut-ins made, A's then B's,
    /// one entry per cut-in in call order
    /// ([`test_support::take_cut_ins`]): the witness a test reads to
    /// count the cuts, which no result holds.
    static CUT_INS: core::cell::RefCell<Vec<[usize; 2]>> = const { core::cell::RefCell::new(Vec::new()) };
}

/// Records one cut-in's cuts ([`CUT_INS`]).
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn note_cut_ins(made: [usize; 2]) {
    CUT_INS.with(|c| c.borrow_mut().push(made));
}

#[cfg(test)]
pub(crate) mod cert_m3r1_probes;
pub(crate) mod held;
pub mod instance;
#[cfg(test)]
pub(crate) mod iso;
pub mod joint;
pub(crate) mod kept_reading;
pub(crate) mod keys_back;
mod lean;
mod least_draft;
pub(crate) mod line_runs;
pub(crate) mod lineage;
pub mod link;
pub(crate) mod live;
pub(crate) mod loop_crossing;
pub mod loop_points;
pub(crate) mod loop_side;
pub(crate) mod loop_winding;
mod made;
pub(crate) mod meeting;
pub mod merge_faces;
pub mod mirror;
pub mod movefac;
#[cfg(test)]
mod n2r1_probes;
pub mod null;
pub mod offset_axial;
pub mod offset_derive;
pub mod offset_general;
pub mod offset_nappe;
pub(crate) mod offset_restate;
pub mod offset_together;
pub(crate) mod one_record;
pub use one_record::{
    ClassReading, ClassUnheld, ClassUnread, DihedralAcross, SmoothAcross, first_that_holds,
};
pub(crate) mod one_region;
pub mod pcurves;
pub(crate) mod pieced_arc;
pub mod pieces;
#[cfg(test)]
mod pieces_dual_rows;
#[cfg(test)]
mod point_key_ties;
pub(crate) mod policy_lane;
pub mod props;
pub mod provenance;
pub mod query;
pub(crate) mod ray_order;
pub(crate) mod ray_walk;
pub(crate) mod read_as;
pub mod readback;
#[cfg(test)]
mod record_ties;
mod release;
pub mod replace_face;
#[cfg(test)]
pub(crate) mod revalue_pin;
pub mod revert;
#[cfg(test)]
mod review_7474_probes;
#[cfg(test)]
mod review_d18;
#[cfg(test)]
mod review_d18_probes;
#[cfg(test)]
mod review_d21_probes;
#[cfg(test)]
mod review_m0_pr7;
#[cfg(test)]
mod review_m1_pr1;
#[cfg(test)]
mod review_m1_pr2;
#[cfg(test)]
mod review_m1_pr3;
#[cfg(test)]
mod review_m1_pr4;
#[cfg(test)]
pub(crate) mod review_m1_pr5_internal;
pub(crate) mod ring_path;
#[cfg(test)]
mod row_walk_proofs;
pub mod rows;
pub mod screw_turns;
mod seat;
pub use seat::Seat;
pub(crate) mod sector_face;
pub(crate) mod sector_shape;
#[cfg(test)]
mod segment_term_revalue_pins;
pub(crate) mod separating;
pub mod separation;
#[cfg(test)]
pub(crate) mod seqgen;
pub(crate) mod session_box;
pub mod shell;
pub(crate) mod side_reader;
pub(crate) mod sphere_region;
pub(crate) mod spheroid_region;
pub(crate) mod spiric_arc;
pub(crate) mod spiric_oval;
pub(crate) mod spline_arc;
pub(crate) mod spline_region;
mod spline_stops;
pub(crate) mod spline_trim;
pub mod split;
pub mod splitting;
pub(crate) mod stands;
pub(crate) mod star;
mod straight_edge;
pub(crate) mod strut;
pub mod surface_boundary;
mod surface_group;
pub mod surgery;
pub(crate) mod sweep_trace;
// Existence and visibility are two questions, gated separately; the
// module's own docs are the statement of both. EXISTENCE: the items
// must be compiled wherever any of their three consumers is — the
// debug postcondition, the in-crate oracles, and this crate's `tests/`
// binaries through the feature.
#[cfg(any(debug_assertions, test, feature = "test-support"))]
// `doc(hidden)` for the same reason as the door below. This module is
// the ONLY private module of the crate that a doc build renders — not
// because `--document-private-items` shows everything private, but
// because the others (`fixtures`, `seqgen`, `tier3_tests`) are
// `#[cfg(test)]` and do not exist in a doc build at all, while this one
// exists whenever `debug_assertions` does.
#[doc(hidden)]
mod test_support_impl;
// The Euler-op fixture family, a sibling of the module above rather
// than a section of it: nothing here has a non-test consumer, so it is
// gated on the test arms alone and its file-level `#![allow]` stays
// exactly as wide as the code that earns it. Its own docs state what
// separates it from `fixtures`.
#[cfg(test)]
mod lens_cut_short;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
mod lens_fixture;
#[cfg(test)]
mod node_lens;
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
mod test_support_fixtures;
// A corner stood in the band's gap of a face, shared by the split's rows
// and the Boolean's.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod gap_end_fixtures;
// The holes-meeting-at-a-vertex fixture geometry and its corner check,
// shared with editor-core's rows over the same bodies.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
mod test_support_meeting;
// The n-ary union's holdings read back for a row, and the rejoin
// oracle, shared with sweep's rows over curved members.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
mod test_support_holdings;
// The solid whose spline wall runs across its seam, shared with the
// mesher's rows over the same bodies.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(
    clippy::disallowed_methods,
    reason = "test fixtures state their frames and circles raw (clippy.toml, the frame mints)"
)]
mod test_support_closed_wall;
// The cube whose domed top is two faces of one record, shared with the
// mesher's rows over the merged body.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
mod test_support_notched_dome;
// One `ValidationError` of every arm, for the rows that render them —
// this crate's Display-coverage row and a downstream refusal-budget
// row — so it sits behind the same door, on the same gate.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
mod test_support_samples;
// The boolean's volume relations, a test oracle the suites run on their
// own results.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
mod test_support_volume;
// VISIBILITY: the only reason to export them is a test naming them from
// another crate, so the public door opens on the test arms alone —
// `topo::test_support` does not resolve in a plain build of any profile.
#[cfg(any(test, feature = "test-support"))]
// `doc(hidden)` because this repo's own rustdoc gate (scripts/doc-gate.sh)
// runs `--all-features`, which turns `test-support` ON: without this the
// gate would publish, as public API, a module whose first line says it is
// not one. Hiding it keeps the rendered docs and the door's own claim
// saying the same thing. It hides nothing from a test — `doc(hidden)` is
// a rustdoc directive, not a visibility one.
#[doc(hidden)]
pub mod test_support {
    //! The public door onto this crate's test vocabulary, open exactly
    //! when a test needs to name it from another crate. Two modules
    //! come through it: [`crate::test_support_impl`], whose docs state
    //! both gates, why they differ and which home a new item belongs
    //! in, and [`crate::test_support_fixtures`], the Euler-op fixture
    //! family, which carries this module's own gate exactly.
    use geom_core::Real;

    use crate::body::Body;

    /// **The side a face's loops encode in its chart**
    /// ([`crate::spline_trim::chart_side`], check 6's reading at a point):
    /// `Ok(sign)` where it decides a side, else why not
    /// (`ChartSideUnread`, a plane's or a torus's face among them), as text.
    #[cfg(any(test, feature = "test-support"))]
    pub fn spline_chart_side<T: geom_core::Decide>(
        body: &Body<T>,
        face: crate::FaceKey,
        tol: geom_core::Tol,
    ) -> Result<geom_core::Sign, String> {
        let band = geom_core::Band::linear(tol).map_err(|e| format!("{e:?}"))?;
        crate::spline_trim::chart_side(body, face, band).map_err(|e| format!("{e:?}"))
    }

    /// **The band the point door is handed for the centre of a cell clear
    /// of `face`'s whole trim** ([`crate::cell_region::placement_band`]),
    /// where the verdict's is `band`. `None` for a face with no surface.
    #[cfg(any(test, feature = "test-support"))]
    pub fn trim_band(
        body: &Body<f64>,
        face: crate::FaceKey,
        band: geom_core::Band,
    ) -> Option<geom_core::Band> {
        use crate::cell_region::{lift_boundary, placement_band};
        let surface = body.face(face)?.surface().ok()?;
        Some(placement_band(
            surface,
            &lift_boundary(body, face, band),
            band,
        ))
    }

    /// **Where two edges' interiors meet at one point, by the census's one
    /// reading of the pair** ([`crate::census::RecordConfirm::edges_meet`]):
    /// `None` where they meet nowhere, along a run, at more than one
    /// point, or at a point the reading does not settle is the only one.
    #[cfg(any(test, feature = "test-support"))]
    pub fn edges_meet_at_a_point(
        body: &Body<f64>,
        a: crate::EdgeKey,
        b: crate::EdgeKey,
        tol: geom_core::Tol,
    ) -> Option<geom_core::Point3<f64>> {
        use crate::props::AtRestPolicy;
        let band = geom_core::Band::linear(tol).ok()?;
        let confirm =
            crate::census::RecordConfirm::of(body, band, <f64 as AtRestPolicy>::region_lane());
        match confirm.edges_meet(a, b).ok()?.meeting {
            crate::census::EdgesMeeting::Point(met) => Some(met.point),
            crate::census::EdgesMeeting::Nowhere | crate::census::EdgesMeeting::Along { .. } => {
                None
            }
        }
    }

    /// **Whether the census confirms a record of `edge` touching `face`,
    /// asked alone** ([`crate::census::RecordConfirm::edge_face_meets`]), beside
    /// records that each pair of `faces` touches: `Ok(false)` where it
    /// reads the record stale. A row asks it where the gate would refuse
    /// on another record too.
    ///
    /// # Errors
    ///
    /// The first finding that is not staleness.
    #[cfg(any(test, feature = "test-support"))]
    #[allow(clippy::panic)]
    pub fn edge_face_record_confirms(
        body: &Body<f64>,
        (edge, face): (crate::EdgeKey, crate::FaceKey),
        faces: &[(crate::FaceKey, crate::FaceKey)],
        tol: geom_core::Tol,
    ) -> Result<bool, crate::ValidationError> {
        use crate::props::AtRestPolicy;
        let band = geom_core::Band::linear(tol).unwrap_or_else(|e| panic!("{e:?}"));
        let faces = faces.iter().flat_map(|&(a, b)| [(a, b), (b, a)]).collect();
        crate::census::RecordConfirm::of(body, band, <f64 as AtRestPolicy>::region_lane())
            .edge_face_meets((edge, face), &faces)
    }

    /// **How many approximating slots' certificates the finish read, and
    /// how many it derived, since the last call** (O5,
    /// [`crate::SurfaceSlot::offset`]); the call resets both. Counted on
    /// this thread: a row reads it about the finish it just ran.
    #[cfg(any(test, feature = "test-support"))]
    pub fn approx_reads() -> (usize, usize) {
        crate::validate::approx_read_tally::take()
    }

    /// **An approximating slot at `T` holding the `f64` fit's
    /// certificate as a stale one** ([`crate::SurfaceSlot::stale_for_tests`]):
    /// `approx`'s spec read at `T`, the certificate the `f64` fit derived
    /// held as `T` holds a record (nothing at a dual), with a support
    /// that is not the slot's surface, so a finish derives. A row's
    /// fixture for an approximating face at any scalar, a scalar that
    /// holds no fit included.
    #[cfg(any(test, feature = "test-support"))]
    #[allow(clippy::panic)]
    pub fn stale_approx_slot<T: Real>(
        approx: &geom_brep::CertifiedOffset,
        tol: geom_core::Tol,
    ) -> crate::SurfaceSlot<T> {
        struct Stamped(geom::OffsetCertificate);
        impl<T: Real> geom_core::CertifyHalf<T> for Stamped {
            type Record = geom::OffsetCertificate;
            type Finding = core::convert::Infallible;
            fn run(self) -> Result<geom::OffsetCertificate, core::convert::Infallible> {
                Ok(self.0)
            }
        }
        fn hold<T: Real>(
            stamp: geom::OffsetCertificate,
            classified: geom::OffsetClassification,
        ) -> Result<(crate::HeldOffset<T>, geom::OffsetClassification), core::convert::Infallible>
        {
            Ok((T::certified(Stamped(stamp))?, classified))
        }
        let classified = geom_brep::run_classification(tol)
            .unwrap_or_else(|e| panic!("the run's band forms: {e:?}"));
        let (held, classified) = match hold::<T>(*approx.certificate(), classified) {
            Ok(pair) => pair,
            Err(never) => match never {},
        };
        let spec = approx
            .surface()
            .fixture_at(geom_core::test_support::fixture::<T>)
            .spec();
        crate::SurfaceSlot::stale_for_tests(spec, held, classified)
    }

    /// **The class reading of two faces of two bodies**
    /// (`[topo.one-record.token]`, [`crate::one_record::mint_across`]):
    /// `candidate`'s record listed first, each face moving with its
    /// closure under same-record adjacency. `Ok` where a record holds the
    /// class; the first listed's refusal where none does. A row's window
    /// onto the reading where no operation reaches it (two tori the
    /// glue's pair reading never proposes).
    ///
    /// # Errors
    ///
    /// [`crate::ClassUnheld`] against `candidate`'s record, where no
    /// record holds.
    #[cfg(any(test, feature = "test-support"))]
    pub fn class_reading<T: geom_brep::ScalarLanes>(
        candidate: (&Body<T>, crate::FaceKey),
        moving: (&Body<T>, crate::FaceKey),
        band: geom_core::Band,
    ) -> Result<(), crate::ClassUnheld> {
        let wearer = |(body, f): (&Body<T>, crate::FaceKey)| {
            let face = body.proven_face(f).record();
            crate::one_record::Wearer {
                record: face.surface,
                face: f,
                facing: face.sense.same_sense(),
                moves: crate::one_record::moved_closure(body, &[f]),
            }
        };
        let class = [(0, wearer(candidate)), (1, wearer(moving))];
        crate::one_record::mint_across(&[candidate.0, moving.0], &class, band)
            .map(drop)
            .map_err(|unheld| unheld.refusal)
    }

    #[cfg(any(test, feature = "test-support"))]
    pub use crate::validate::unconfirmed;

    /// **Whether each pose of a sphere face holds `point` in the extent
    /// it grants**: one entry per pose about an off-axis circle of the
    /// face, `None` where that pose grants none. `None` overall where the
    /// face does not lift. The containment pins of the posed extent read
    /// it.
    #[must_use]
    pub fn posed_extents_holding(
        body: &Body<f64>,
        face: crate::FaceKey,
        point: [f64; 3],
        band: geom_core::Band,
    ) -> Option<Vec<Option<bool>>> {
        crate::clearance::posed_extents_holding(body, face, point, band)
    }

    /// **The embedding question of `faces` with one face read moved off
    /// the body** (`clearance::embedded_with_a_face_moved`): `None` where
    /// the windows do not read or `faces` does not hold it.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn embedded_with_a_face_moved(
        of: &crate::Geometric<'_, f64>,
        faces: Vec<crate::FaceKey>,
        moved: (crate::FaceKey, geom_core::RigidMotion<f64>),
        band: geom_core::Band,
        budgets: crate::clearance::Budgets,
    ) -> Option<crate::clearance::EmbeddingReport> {
        crate::clearance::embedded_with_a_face_moved(of, faces, moved, band, budgets)
    }

    /// **A face's chart extent as stored and as the embedding question
    /// reads it** at `band`, `[u, v]` each: apart where a row that ends past
    /// its neighbour's line in the loop is read up to it. `None` where the
    /// face has no extent or does not lift.
    #[must_use]
    pub fn chart_extents(
        body: &Body<f64>,
        face: crate::FaceKey,
        band: geom_core::Band,
    ) -> Option<[[(f64, f64); 2]; 2]> {
        crate::clearance::chart_extents(body, face, band)
    }

    /// **An edge's reach from below, for a test that reads the length**:
    /// [`crate::edge_wedge_reach`]'s bound from below. A production reader
    /// hands the reach to `geom_brep::decide_at_reach` or a gate instead
    /// ([`crate::wedge_reach::EdgeReach::bounds`]); the bare length leaves
    /// the crate only here, behind the test arms.
    #[must_use]
    pub fn reach_below<T: geom_core::Decide>(
        body: &Body<T>,
        edge: crate::EdgeKey,
        band: geom_core::Band,
    ) -> Option<geom_core::Lever<T>> {
        crate::edge_wedge_reach(body, edge, band).map(|reach| reach.below())
    }

    /// **Each face pair of a finished body asked alone agrees with the
    /// whole ask** (`[topology.tiers]`'s per-pair certificate): for each
    /// solid, the at-rest gate's question over all its faces, then over
    /// each pair of them (a face against itself too) alone. Every lone
    /// verdict holds where the whole holds, and the lone receipts sum to
    /// the whole's. `Ok` is how many pairs were asked.
    ///
    /// # Errors
    ///
    /// The first solid whose whole ask does not hold, a lone verdict that
    /// does not hold, or receipts that do not sum, in words.
    pub fn lone_pairs_agree(
        finished: &crate::AtRestBody<f64>,
        tol: geom_core::Tol,
    ) -> Result<usize, String> {
        use crate::clearance::{
            Asked, CellReceipt, Embedding, GATE_BUDGETS, embedded, embedded_asking,
        };
        let band = geom_core::Band::linear(tol).map_err(|e| format!("{e:?}"))?;
        let geometric = finished.geometric();
        let body: &Body<f64> = finished;
        let mut asked = 0;
        for (solid, _) in body.solids() {
            let faces = body.faces_of_solid(solid).unwrap_or_default();
            let whole = embedded(&geometric, faces.clone(), band, GATE_BUDGETS);
            if !matches!(whole.verdict, Embedding::Embedded) {
                return Err(format!(
                    "solid {solid:?} does not hold whole: {:?}",
                    whole.verdict
                ));
            }
            let mut sum = CellReceipt::default();
            for (i, &a) in faces.iter().enumerate() {
                for &b in &faces[i..] {
                    let lone = embedded_asking(
                        &geometric,
                        faces.clone(),
                        Asked::These([(a, b)].into_iter().collect()),
                        band,
                        GATE_BUDGETS,
                    );
                    if !matches!(lone.verdict, Embedding::Embedded) {
                        return Err(format!(
                            "solid {solid:?}: the pair {a:?}, {b:?} holds in the whole ask and \
                             alone reads {:?}",
                            lone.verdict
                        ));
                    }
                    sum = sum.plus(lone.receipt);
                    asked += 1;
                }
            }
            if sum != whole.receipt {
                return Err(format!(
                    "solid {solid:?}: the lone receipts sum to {sum:?}, the whole is {:?}",
                    whole.receipt
                ));
            }
        }
        Ok(asked)
    }

    /// **Every pair of line edges of `body` on one segment by structure
    /// that no pair of `recorded` names**: two distinct line edges on
    /// the same two point keys (`census::shared_segments`), against the
    /// edge–edge records a body holds (`ContactRecords::edge_edge`).
    /// Tier 3′ refuses each such pair unrecorded
    /// (`census::ee_collinear_lane`); a door that records the coincident
    /// edges it mints leaves none.
    #[must_use]
    pub fn unrecorded_shared_segments<T: Real>(
        body: &Body<T>,
        recorded: impl IntoIterator<Item = (crate::EdgeKey, crate::EdgeKey)>,
    ) -> Vec<[crate::EdgeKey; 2]> {
        let held: std::collections::BTreeSet<[crate::EdgeKey; 2]> = recorded
            .into_iter()
            .flat_map(|(a, b)| [[a, b], [b, a]])
            .collect();
        crate::census::shared_segments(body)
            .into_iter()
            .map(|pair| pair.edges)
            .filter(|edges| !held.contains(edges))
            .collect()
    }

    /// The at-rest window's reasons for an incidence refusal, one per
    /// read (`validate::incidence_reasons`): a test outside this crate
    /// reads them rather than copying their words.
    pub mod incidence_reasons {
        /// Decided off its face.
        pub const OFF: &str = crate::validate::incidence_reasons::OFF;
        /// Read within the band at a pose.
        pub const AT_POSE: &str = crate::validate::incidence_reasons::AT_POSE;
        /// The incidence reading landed in the band.
        pub const UNSHOWN: &str = crate::validate::incidence_reasons::UNSHOWN;
    }

    /// **The resolution the suites' pinned numbers are stated at**:
    /// [`crate::Settle::Resolution`] of 1024·ε of mean boundary
    /// displacement over the measured surface, asked within
    /// [`pinned_budget`]. A test that reads a volume or an area as a
    /// number, against a closed form or a pin, measures through this. A
    /// test whose assertion needs another width states that one.
    #[must_use]
    pub fn pinned_resolution<T: Real>(tol: geom_core::Tol) -> crate::Question<T> {
        resolution(pinned_len(tol))
    }

    /// [`crate::Settle::Resolution`] of `meters` within [`pinned_budget`]:
    /// the width a row states.
    #[must_use]
    pub fn resolution<T: Real>(meters: f64) -> crate::Question<T> {
        crate::Settle::Resolution(quantity::Length::from_meters(meters)).within(pinned_budget())
    }

    /// **The budget the suites' questions are asked within**: the kernel's
    /// own questions' constant (`geom_brep::props::quad::KERNEL_QUESTION_WORK`),
    /// so a suite's row spends what the validity gate may, however large
    /// its body's reading. A row whose subject is the public form, a
    /// multiple of the reading, states one ([`crate::Budget::readings`]).
    #[must_use]
    pub fn pinned_budget() -> crate::Budget {
        crate::Budget::work(geom_brep::props::quad::KERNEL_QUESTION_WORK)
    }

    /// **Whether the census shows that `wall` stands on the planar face
    /// `floor`** and touches it only where told: at `corners`, along the edges
    /// of `seats`, and at `edges`, each of `wall`'s. The two may be of two
    /// bodies. One wall against one plane, with no other finding to refuse
    /// it.
    #[must_use]
    #[allow(clippy::unwrap_used)]
    pub fn stands_as_recorded(
        wall: (&crate::Body<f64>, crate::FaceKey),
        floor: (&crate::Body<f64>, crate::FaceKey),
        (corners, seats, edges): (&[crate::VertexKey], &[crate::EdgeKey], &[crate::EdgeKey]),
        tol: geom_core::Tol,
    ) -> bool {
        let held = crate::census::stands_on::Held {
            vertices: corners.iter().copied().collect(),
            seats: seats.iter().copied().collect(),
            edges: edges.iter().copied().collect(),
        };
        let band = geom_core::Band::linear(tol).unwrap();
        crate::census::stands_on::touches_as_recorded(wall, floor, &held, band).is_ok()
    }

    /// **`body`'s volume and area as numbers met at
    /// [`pinned_resolution`]**: [`crate::mass_properties`] under it, read
    /// through [`crate::MassMeasurement::met`], so a row that compares a
    /// number with a closed form or a pin reads it only where every face
    /// met the resolution. `what` names the body in the panic.
    ///
    /// # Panics
    ///
    /// Where the door refuses, or the resolution went unmet.
    #[must_use]
    #[allow(clippy::panic)]
    pub fn pinned_volume(
        what: &str,
        body: &crate::AtRestBody<f64>,
        tol: geom_core::Tol,
    ) -> crate::MassProperties<f64> {
        volume_at(what, body, tol, pinned_len(tol))
    }

    /// **`body`'s volume and area as numbers met at `resolution`** (mean
    /// boundary displacement, m): [`pinned_volume`] at the width a row
    /// states, for a row whose band [`pinned_resolution`] does not meet.
    ///
    /// # Panics
    ///
    /// Where the door refuses, or the resolution went unmet.
    #[must_use]
    #[allow(clippy::panic)]
    pub fn volume_at(
        what: &str,
        body: &crate::AtRestBody<f64>,
        tol: geom_core::Tol,
        resolution: f64,
    ) -> crate::MassProperties<f64> {
        match crate::mass_properties(body, tol, self::resolution(resolution)) {
            Ok(measured) => match measured.met() {
                Ok(enclosure) => enclosure,
                Err(unmet) => panic!("{what}: {unmet}"),
            },
            Err(refusal) => panic!("{what}: mass properties refused: {refusal}"),
        }
    }

    /// **A certified volume `volume ± pad` holds `want` within `band`
    /// beyond its own bracket**: `|volume − want| ≤ band + pad`. The
    /// assertion is only as sharp as `pad`: a row that needs it sharp
    /// bounds the pad as well.
    ///
    /// # Panics
    ///
    /// Where it does not; `what` names the reading.
    #[allow(clippy::panic)]
    pub fn assert_volume_near(what: &str, volume: f64, pad: f64, want: f64, band: f64) {
        assert!(
            (volume - want).abs() <= band + pad,
            "{what}: V = {volume} ± {pad:e}, want {want} within {band:e}"
        );
    }

    /// [`pinned_resolution`]'s length (m), for a row that hands a face's
    /// lane the resolution itself.
    #[must_use]
    pub fn pinned_len(tol: geom_core::Tol) -> f64 {
        1024.0 * tol.eps()
    }

    /// **A body's wrap tips as each of its two readings has them**
    /// (`validate::wraps`' docs say why they stay two): every
    /// `(vertex, edge)` at which either reads a tip, with the corner
    /// reading (`validate::wrap_tip_at`, asked at each loop
    /// corner that arrives and departs by one edge, as the strut's
    /// facing asks it) and the valence one (`validate::wrap_tips`, the
    /// edge of the half-edge leaving the tip), in that order. A row reads
    /// at rest that the two agree on every entry.
    #[must_use]
    pub fn wrap_tip_readings<T: geom_core::Decide>(
        body: &Body<T>,
    ) -> Vec<(crate::VertexKey, crate::EdgeKey, bool, bool)> {
        let by_valence: Vec<_> = crate::validate::wrap_tips(body)
            .iter()
            .filter_map(|(v, &he)| Some((v, body.half_edges.get(he)?.edge)))
            .collect();
        let mut at = by_valence.clone();
        for (_, he) in body.half_edges.iter() {
            let Some(next) = body.half_edges.get(he.next) else {
                continue;
            };
            if he.edge == next.edge && !at.contains(&(next.start, he.edge)) {
                at.push((next.start, he.edge));
            }
        }
        at.into_iter()
            .map(|(v, e)| {
                let corner = crate::validate::wrap_tip_at(body, v, e);
                (v, e, corner, by_valence.contains(&(v, e)))
            })
            .filter(|&(_, _, corner, valence)| corner || valence)
            .collect()
    }

    // `UNIT_SQUARE` is deliberately NOT here: `tests/cube_doors_agree.rs`
    // is the only suite that wants the literal, and it restates it on
    // purpose — a guard that reached for the constant the builder uses
    // would be comparing that constant against itself.
    pub use crate::props::{
        ClosedFormRead, DoorOutcome, DoorRead, FaceReading, FaceTerm, closed_form_reads,
        every_door, face_reading, face_reading_structural, fold_order_bound,
        mass_properties_one_point, mass_properties_with_face_terms, measure_with_unmet_width,
        quadrature_rounds, read_points, region_carries_of, shell_references,
        volume_role_door_reading, volume_role_reading,
    };
    /// The sliver whose wall closes a lens at one vertex, posed.
    pub mod lens {
        pub use crate::lens_fixture::{Pose, Posed, every_pose, sliver};
    }
    pub use crate::star::with_ring_root;
    pub use crate::test_support_closed_wall::{
        barrel, barrel_section, barrel_solid, barrel_solid_one_face,
        barrel_solid_split_on_the_seam, barrel_solid_windowed, barrel_volume, straight_barrel,
        weighted,
    };
    #[cfg(debug_assertions)]
    pub use crate::test_support_fixtures::asking;
    #[cfg(feature = "test-support")]
    pub use crate::test_support_fixtures::restate_geometry;
    pub use crate::test_support_fixtures::seamless_cone_band_on;
    pub use crate::test_support_fixtures::{
        CubeOps, CylFrame, CylKey, FaceGeometry, HINGED_ALONG_B, NullStrutListing, Prism, PrismOps,
        RingFaceOps, ShelfSeat, StraddleSeat, arc_chain_over_the_jump,
        assert_every_chord_named_by_the_fence, brick, brick_with_fresh_keys,
        computed_edge_channels, crossed_blocks_on_one_top, cube_into, cyl_arc_at, cyl_wall_sheet,
        cyl_wall_sheet_keyed, cyl_wall_sheet_tilted, declined_cube, describe_as_intersections,
        drill_hole, every_chord_stated_as_its_pair, face_facing, flush_seat, fresh_keyed_body,
        geometric_cube, holed_block, identity_map, kill_under_a_null_strut, line, mapped_cube,
        mef_unit_circle, overhang_seat, pairs, plane, plane_every_face, plant_disc_face, plant_ring_face,
        prism, prism_ops, prism_z, set_sheet_sense, spike_overhang_seat, split_plane,
        straddle_seat, tool_on_a_block_corner, turned_brick, unit_circle_from,
        wedge_on_a_block_top,
    };
    pub use crate::test_support_fixtures::{
        Stored, base_alone_reads_a_shell, needle_width, pieces, seamless_drum,
    };
    pub use crate::test_support_impl::ArenaCounts;
    #[cfg(any(test, feature = "test-support"))]
    pub use crate::test_support_notched_dome::notched_dome;

    /// **A placement the census decided overlaps**: a finding
    /// [`crate::census_interference_solids`] reads as two solids'
    /// interference. The one home of the test that a row asserting a
    /// placement clears, or refuses undecided, reads, so a new decided
    /// verdict reaches all of them.
    #[must_use]
    pub fn is_decided_overlap<T: geom_core::Real>(
        body: &crate::Body<T>,
        e: &crate::ValidationError,
    ) -> bool {
        crate::census_interference_solids(body, e).is_some()
    }

    /// **The face a finding of tier 3's check 9 names**, `None` for a
    /// finding of any other check: the one list of check 9's words the
    /// rows that collect them filter by, so a new word reaches all of
    /// them.
    #[must_use]
    pub fn check_9_face(e: &crate::ValidationError) -> Option<crate::FaceKey> {
        use crate::ValidationError as V;
        match e {
            V::RingMeetsOuter { face, .. }
            | V::RingContactEscalated { face, .. }
            | V::RingContactUnread { face, .. }
            | V::RingOutsideOuter { face, .. }
            | V::RingNestingUndecided { face, .. }
            | V::RingMeetsRing { face, .. }
            | V::RingPairContactEscalated { face, .. }
            | V::RingPairContactUnread { face, .. }
            | V::RingInsideRing { face, .. }
            | V::RingPairNestingUndecided { face, .. }
            | V::PinchCornerCrossed { face, .. }
            | V::PinchCornerEscalated { face, .. }
            | V::LoopCrossesItself { face, .. }
            | V::LoopSelfMeetingUndecided { face, .. } => Some(*face),
            _ => None,
        }
    }

    /// **The census's verdicts on where two solids sit**: each decided
    /// overlap ([`is_decided_overlap`]) and each
    /// [`crate::ValidationError::CensusUndecidable`] naming two solids.
    #[must_use]
    pub fn placement_findings<'e, T: geom_core::Real>(
        body: &crate::Body<T>,
        errors: &'e [crate::ValidationError],
    ) -> Vec<&'e crate::ValidationError> {
        errors
            .iter()
            .filter(|e| {
                is_decided_overlap(body, e)
                    || matches!(
                        e,
                        crate::ValidationError::CensusUndecidable {
                            a: crate::EntityId::Solid(_),
                            b: crate::EntityId::Solid(_),
                            ..
                        }
                    )
            })
            .collect()
    }

    /// **The raw measurement door**: [`crate::mass_properties`]' walk over
    /// a body that has not passed tier 3. The public door takes a
    /// finished body (`&AtRestBody`, Ev's decision on PR 4822); a test
    /// whose subject is the walk on a body tier 3 refuses (a flipped
    /// seam region, a corrupt arena, a shell wound against its role)
    /// measures it here, and says so in one line at the call. No
    /// production caller has a reason to: a body it built is finished
    /// through `AtRestBody::validate`.
    ///
    /// # Errors
    ///
    /// As [`crate::mass_properties`].
    pub use crate::props::raw_door::measure_body as measure_unvalidated;

    pub use crate::props::raw_door::question_work;

    /// **The raw classification door**: [`crate::classify_shells`] over a
    /// body that has not passed tier 3, as [`measure_unvalidated`] is to
    /// the measurement.
    ///
    /// # Errors
    ///
    /// As [`crate::classify_shells`].
    pub use crate::props::raw_door::classify_body as classify_unvalidated;

    /// **The raw closed-form measurement door**:
    /// [`crate::mass_properties_structural`] over a body that has not
    /// passed tier 3, as [`measure_unvalidated`] is to
    /// [`crate::mass_properties`].
    ///
    /// # Errors
    ///
    /// As [`crate::mass_properties_structural`].
    pub use crate::props::raw_door::measure_body_structural as measure_unvalidated_structural;

    /// **The raw closed-form classification door**:
    /// [`crate::classify_shells_structural`] over a body that has not
    /// passed tier 3.
    ///
    /// # Errors
    ///
    /// As [`crate::classify_shells_structural`].
    pub use crate::props::raw_door::classify_body_structural as classify_unvalidated_structural;

    /// **The raw restricted classification door**:
    /// [`crate::classify_shells_of`] over a body that has not passed
    /// tier 3.
    ///
    /// # Errors
    ///
    /// As [`crate::classify_shells_of`].
    pub use crate::props::raw_door::classify_body_of as classify_unvalidated_of;

    /// Every shell's stored face list rotated left by `k` (modulo its
    /// length): the same solid stored in another face order, which the
    /// tiers do not read. Each shell's face count, in arena order.
    // pcurve-posture: Neither — a test-support door that rotates each shell's stored face list; no
    // face, loop or carrier moves, so every row stands as found
    // tier1: survives — a datum write that moves no cell: a test-support door that rotates each
    // shell's stored face list; tier 1 reads a shell's faces as a set with back-pointers, which a
    // rotation keeps
    pub fn rotate_shell_faces<T: Real>(body: &mut Body<T>, k: usize) -> Vec<usize> {
        body.shells
            .iter_mut()
            .map(|(_, shell)| {
                let n = shell.faces.len();
                if n > 0 {
                    shell.faces.rotate_left(k % n);
                }
                n
            })
            .collect()
    }

    /// The radius of each solid's ball about `aim` (`solid_contain`'s
    /// `selection_ball`): an aimed ray from `aim` starts a radius before
    /// the ball's near end, and the pins read the ball's scale off it.
    pub fn aim_reach(
        body: &Body<f64>,
        aim: geom_core::Point3<f64>,
        band: geom_core::Band,
    ) -> Vec<Result<f64, String>> {
        crate::side_reader::aim_ball_radii(body, aim, band)
    }

    /// What each solid's aimed rays read before the volume, as text
    /// (`side_reader`): the edge-meeting ray's probes read it.
    pub fn aimed_rays<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        band: geom_core::Band,
    ) -> Vec<String> {
        crate::side_reader::aimed_rays_report(body, band)
    }

    /// What each shell's aimed rays read before the volume, as text
    /// (`side_reader`): the trimmed-sphere aims' pin reads it.
    pub fn shell_aims(body: &Body<f64>, band: geom_core::Band) -> Vec<String> {
        crate::side_reader::shell_aims_report(body, band)
    }

    /// Each face's aimed ray's own reading, every face aimed at
    /// (`side_reader`): the curved edge-meeting ray's probes read it.
    pub fn each_aim<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        band: geom_core::Band,
    ) -> Vec<String> {
        crate::side_reader::each_aim_report(body, band)
    }

    /// One aimed ray at `aim` on `face`, at the aimed incidence to
    /// `normal` (`side_reader`): the probes aim it at and about an edge.
    pub fn ray_at<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        face: crate::FaceKey,
        aim: geom_core::Point3<T>,
        normal: geom_core::Vec3<T>,
        band: geom_core::Band,
    ) -> String {
        crate::side_reader::ray_at_report(body, face, aim, normal, band)
    }

    pub use crate::side_reader::EdgeFrame;

    /// Every crossing of `ray` with the solid holding `face`,
    /// its faces in an order turned left by `turn` and reversed where
    /// asked, as `(from, to, count, sideless)` (`side_reader`). Every place
    /// along the ray is read, where a count reads only those it reaches.
    pub fn ray_counts(
        body: &Body<f64>,
        face: crate::FaceKey,
        ray: &geom::Ray<f64>,
        band: geom_core::Band,
        order: (usize, bool),
    ) -> Result<Vec<(f64, f64, i32, bool)>, String> {
        crate::side_reader::ray_counts(body, face, ray, band, order)
    }

    /// Each edge's frames on each of its faces, at each fraction of
    /// `fractions` along it (`side_reader`): the probes aim at and about
    /// an edge from them.
    pub fn edge_frames(
        body: &Body<f64>,
        fractions: &[f64],
        band: geom_core::Band,
    ) -> Vec<EdgeFrame> {
        crate::side_reader::edge_frames(body, fractions, band)
    }

    /// Rays aimed at and beside every edge, `offsets` into each face
    /// (`side_reader`): the curved edge-meeting ray's probes read it.
    pub fn edge_rays(body: &Body<f64>, offsets: &[f64], band: geom_core::Band) -> Vec<String> {
        crate::side_reader::edge_rays_report(body, offsets, band)
    }

    /// The pad a face's reach box takes past the band, and each face's
    /// share of the census's gaps (`boxes::sweep_pad`): the
    /// spelling a test outside this crate reads it by.
    pub fn sweep_pad(band: geom_core::Band) -> f64 {
        crate::boxes::sweep_pad(band)
    }

    /// **Restates the surface at `key`** as `surface`: a row that needs
    /// a datum no construction mints (a cone's seam off square to its
    /// axis) builds the body and then restates its carrier. Returns
    /// whether `key` was live.
    #[allow(clippy::panic)]
    // pcurve-posture: Neither — a test-support door that overwrites one surface datum and leaves
    // every row as found; a row the new datum stales is the tier-3 pass's to report
    // tier1: survives — a datum write that moves no cell: a test-support door that overwrites one
    // surface datum in place; no vertex, edge, loop, face or shell is touched, so tier 1 holds as
    // it found it
    pub fn restate_surface<T: Real>(
        body: &mut Body<T>,
        key: crate::SurfaceKey,
        surface: geom::Surface<T>,
    ) -> bool {
        body.surfaces
            .get_mut(key)
            .map(|s| {
                *s = crate::SurfaceSlot::plain(surface)
                    .unwrap_or_else(|e| panic!("a test's plain surface: {e}"));
            })
            .is_some()
    }

    pub use crate::boolean::levers::{
        GraftBridge, JoinedOperands, boolean_join_refusal, boolean_segment_sites,
        boolean_through_the_join, face_describes, grafted_unrefused, maximal_faces_gate,
        no_crossings_certificates, no_crossings_section_report, no_event_section_report,
        ops_under_test, section_report, section_verdict, take_graft_bridges,
        with_vertex_pairs_reversed,
    };
    pub use crate::splitting::levers::{
        split_carrier_gate, split_reduce_unfinished, split_through_the_join,
    };

    /// A test's hand-built contact records: each pair of `body`'s cells
    /// as a record citing row 0 of the producing op's coincidences.
    ///
    /// # Panics
    ///
    /// Where a pair is not a record ([`crate::Contact::new`]).
    #[allow(clippy::panic)]
    pub fn records<T: Real>(
        body: &Body<T>,
        pairs: impl IntoIterator<Item = (crate::Cell, crate::Cell)>,
    ) -> crate::ContactRecords {
        pairs
            .into_iter()
            .map(|(x, y)| match crate::Contact::new(body, x, y) {
                Ok(c) => crate::Cited::new(c, crate::Cites::decided(0)),
                Err(e) => panic!("{x:?}, {y:?} is not a contact record: {e:?}"),
            })
            .collect()
    }
    /// The n-ary union's holdings read back for a row
    /// ([`crate::test_support_holdings`]).
    pub mod holdings {
        pub use crate::test_support_holdings::{Table, rejoin_oracle, union_in};
    }

    /// Holes meeting at one vertex of a plate's top
    /// ([`crate::test_support_meeting`]).
    pub mod meeting {
        pub use crate::test_support_meeting::{
            ESCALATING_DIPS, FIN_BOTTOM, Hole, MEET, PLATE, Point, Pose, along_lying_ray,
            apex_pyramid, apex_pyramid_kept, arch, arch_cone, at, bearing, branching_cone, comb,
            corners, corners_disjoint, crown, crown_body, cycles_of, ell, ell_and_wedges, fin,
            fin_crown_body, four_wedges, inner_rows, leaned, lying, mix, near_flat, nest,
            nest_polygon, notch, notch_rows, on_the_lying_faces, orders, posed_box, posed_boxes,
            posed_crown, posed_crown_kept, posed_fin_crown, posed_prism, posed_pyramid,
            posed_pyramid_at, poses, pyramid_volumes, shape, single_arch, sunk_on_an_edge,
            three_wedges, two_wedges, wedge, wedges_on_one_side, zigzag,
        };
    }

    /// **The merge without the join**, for a fixture that is
    /// construction state on purpose: a body whose edges carry
    /// station vertices a row exercises (a split rim, a stationed
    /// wall), which the public door's join
    /// ([`Body::merge_coplanar_faces`]) would take away.
    ///
    /// # Errors
    ///
    /// As [`Body::merge_coplanar_faces`].
    // pcurve-posture: Transfers — test support: calls `merge_coplanar_faces_unjoined`, which drops
    // the merged faces' rows, as `merge_coplanar_faces` does
    // tier1: survives — a pipeline of asserting operators: test support: calls
    // `merge_coplanar_faces_unjoined`, which runs `merge_coplanar_faces_staged` and asserts tier 1
    // through its surgery scope
    pub fn merge_unjoined<T: crate::AtRestPolicy>(
        body: &mut Body<T>,
        tol: geom_core::Tol,
    ) -> Result<crate::MergeCoplanarOutcome, crate::MergeCoplanarError> {
        body.merge_coplanar_faces_unjoined(tol)
    }

    /// **A fixture that is, or becomes, a finished body**: a door's
    /// finished result as it is, or construction state through its
    /// scalar's [`crate::AtRestPolicy::finish`].
    pub trait Finishing {
        /// The scalar whose finished body this is, or becomes.
        type Scalar: crate::AtRestPolicy;

        /// The finished body.
        ///
        /// # Panics
        ///
        /// Naming `what` and every finding, where the finish refuses.
        fn finished(
            self,
            what: &str,
            tol: geom_core::Tol,
        ) -> <Self::Scalar as crate::AtRestPolicy>::Finished;
    }

    impl<T: crate::AtRestPolicy> Finishing for Body<T> {
        type Scalar = T;

        #[allow(clippy::panic)]
        #[track_caller]
        fn finished(self, what: &str, tol: geom_core::Tol) -> T::Finished {
            match T::finish(crate::Built::of(self), tol) {
                Ok(body) => body,
                Err(e) => panic!("{what} is not a finished body: {e:?}"),
            }
        }
    }

    impl<T: crate::AtRestPolicy<Finished = Self>> Finishing for crate::AtRestBody<T> {
        type Scalar = T;

        fn finished(self, _what: &str, _tol: geom_core::Tol) -> Self {
            self
        }
    }

    /// A replay is a box scalar's leaf ([`crate::AtRestPolicy::leaf`]):
    /// taken through the one taker door ([`crate::take`]), which finishes
    /// it (a `⊔`'s gate once per value, relogged at each take).
    impl<T: crate::AtRestPolicy<Leaf = crate::Replay<T>>> Finishing for crate::Replay<T>
    where
        T::Finished: Clone,
    {
        type Scalar = T;

        #[allow(clippy::panic)]
        #[track_caller]
        fn finished(self, what: &str, tol: geom_core::Tol) -> T::Finished {
            match crate::take::<T>(&std::sync::Arc::new(self), tol) {
                Ok(body) => std::sync::Arc::unwrap_or_clone(body),
                Err(e) => panic!("{what} is not a finished body: {e:?}"),
            }
        }
    }

    /// A dual's leaf ([`crate::OverBase`]): taken through the one taker
    /// door, the base's taker on its base leaf.
    impl<S, B> Finishing for crate::OverBase<S, B>
    where
        S: crate::AtRestPolicy<Leaf = Self>,
    {
        type Scalar = S;

        #[allow(clippy::panic)]
        #[track_caller]
        fn finished(self, what: &str, tol: geom_core::Tol) -> S::Finished {
            match crate::take::<S>(&std::sync::Arc::new(self), tol) {
                Ok(body) => std::sync::Arc::unwrap_or_clone(body),
                Err(e) => panic!("{what} is not a finished body: {e:?}"),
            }
        }
    }

    /// `body` finished for a door that takes finished bodies: a door's
    /// finished result as it is, construction state through the scalar's
    /// [`crate::AtRestPolicy::finish`] ([`Finishing`]).
    ///
    /// # Panics
    ///
    /// Naming `what` and the findings, where the finish refuses — a
    /// fixture that is not a finished body.
    #[must_use]
    #[track_caller]
    pub fn finished<B: Finishing>(
        what: &str,
        body: B,
        tol: geom_core::Tol,
    ) -> <B::Scalar as crate::AtRestPolicy>::Finished {
        body.finished(what, tol)
    }

    /// **`body`'s finish, its findings as [`crate::validate_geometric`]
    /// spells them**: a construction door leaves each row current or
    /// absent, and that check, a pure one, reads an absent one as
    /// missing, where the finish ([`crate::AtRestPolicy::finish`])
    /// completes it first.
    ///
    /// # Errors
    ///
    /// The finish's findings.
    pub fn validate_completed<T: crate::AtRestPolicy>(
        body: &Body<T>,
        tol: geom_core::Tol,
    ) -> Result<(), Vec<crate::ValidationError>> {
        crate::finish(crate::Built::of(body.clone()), tol)
            .map(drop)
            .map_err(|e| e.as_slice().to_vec())
    }

    /// **Tier 3's findings but check 12's, pinned to `edges`**: the one
    /// spelling of "valid at rest but for the faces the merge would
    /// glue". `found` is asserted to refuse, its check-12 findings to be
    /// exactly one `MergeableFacesAtRest` at each of `edges` and no
    /// `MergeUndecidedAtRest`; every other finding is returned, in order.
    /// A finding at an edge `edges` does not name, or a named edge with
    /// none, fails here.
    ///
    /// # Panics
    ///
    /// As above.
    #[track_caller]
    #[allow(clippy::expect_used, clippy::panic)]
    pub fn but_mergeable_at(
        found: Result<(), Vec<crate::ValidationError>>,
        edges: &[crate::EdgeKey],
    ) -> Vec<crate::ValidationError> {
        use crate::ValidationError as E;
        let found = match found {
            Ok(()) if edges.is_empty() => return Vec::new(),
            found => found.expect_err("a body with faces the merge would glue is refused at rest"),
        };
        let mut at: Vec<crate::EdgeKey> = found
            .iter()
            .filter_map(|e| match e {
                E::MergeableFacesAtRest { edge, .. } => Some(*edge),
                _ => None,
            })
            .collect();
        let mut want = edges.to_vec();
        at.sort();
        want.sort();
        assert_eq!(
            at, want,
            "check 12 names exactly the expected edges, each once: {found:?}"
        );
        assert!(
            !found
                .iter()
                .any(|e| matches!(e, E::MergeUndecidedAtRest { .. })),
            "no pair is unread: {found:?}"
        );
        found
            .into_iter()
            .filter(|e| !matches!(e, E::MergeableFacesAtRest { .. }))
            .collect()
    }

    /// **The edges the merge kills on `body`** (a copy of it): the shared
    /// edges of every run [`crate::Body::merge_coplanar_faces`] glues, in
    /// group order. What check 12 names is defined as exactly these
    /// (Ev's PR 7891 ruling 1), so [`but_mergeable_at`] pinned to them
    /// fails on a finding the merge does not back, and on a glue check 12
    /// misses.
    ///
    /// # Panics
    ///
    /// Where the merge refuses `body`.
    #[must_use]
    #[track_caller]
    #[allow(clippy::panic)]
    pub fn glued_edges<T: crate::AtRestPolicy>(
        body: &Body<T>,
        tol: geom_core::Tol,
    ) -> Vec<crate::EdgeKey> {
        let mut merged = body.clone();
        merged
            .merge_coplanar_faces(tol)
            .unwrap_or_else(|e| panic!("the merge takes the body: {e:?}"))
            .groups
            .iter()
            .flat_map(|g| g.killed_edges.iter().copied())
            .collect()
    }

    /// **Tier 3's facts on a body the merge alone keeps from rest**
    /// ([`crate::geometric`]'s, on construction state): `body`'s battery
    /// refuses it for check 12 at exactly the edges the merge kills
    /// ([`glued_edges`]) and for nothing else, and the facts it kept are
    /// handed back ([`geometric_but`]). Check 12 runs last and reads no
    /// entity's fact, so the facts are whole. For a row that asks the
    /// embedding question of a body split by hand across one surface.
    ///
    /// # Errors
    ///
    /// The battery's findings, where any other refuses `body`.
    pub fn geometric_but_mergeable<T: crate::validate::ConstructionFacts>(
        body: &Body<T>,
        tol: geom_core::Tol,
    ) -> Result<crate::Geometric<'_, T>, Vec<crate::ValidationError>> {
        geometric_but(body, tol, |findings| {
            let mut at: Vec<crate::EdgeKey> = findings
                .iter()
                .filter_map(|e| match e {
                    crate::ValidationError::MergeableFacesAtRest { edge, .. } => Some(*edge),
                    _ => None,
                })
                .collect();
            let mut want = glued_edges(body, tol);
            at.sort();
            want.sort();
            at.len() == findings.len() && at == want
        })
    }

    /// **Whether `findings` are exactly these edges flat along a face at a
    /// vertex** ([`crate::AlongRefused::Flat`]), each by the slots of its
    /// vertex, edge and face, in any order: for a row whose body tier 3
    /// refuses for nothing else.
    #[cfg(test)]
    pub(crate) fn flat_along(findings: &[crate::ValidationError], at: &[[u64; 3]]) -> bool {
        use slotmap::Key;
        fn slot(k: impl Key) -> u64 {
            k.data().as_ffi() & u64::from(u32::MAX)
        }
        let mut found: Vec<[u64; 3]> = findings
            .iter()
            .filter_map(|e| match e {
                crate::ValidationError::EdgeAlongFaceUnread {
                    vertex,
                    edge,
                    face,
                    cause: crate::AlongRefused::Flat,
                } => Some([slot(*vertex), slot(*edge), slot(*face)]),
                _ => None,
            })
            .collect();
        let mut want = at.to_vec();
        found.sort_unstable();
        want.sort_unstable();
        found.len() == findings.len() && found == want
    }

    /// **Tier 3's facts on a body it refuses for `expected` findings**:
    /// for a row that asks the embedding question of a body tier 3 refuses
    /// at rest ([`crate::validate::ConstructionFacts`]). The facts are the
    /// battery's as it left them: a finding that stands for a fact it could
    /// not keep (a tie or an edge along a face not decided) leaves that fact
    /// out, and the question answers without it. `expected` is where the row
    /// says which findings it means, by entity and cause.
    ///
    /// # Errors
    ///
    /// The battery's findings, where they are not `expected`.
    pub fn geometric_but<T: crate::validate::ConstructionFacts>(
        body: &Body<T>,
        tol: geom_core::Tol,
        expected: impl FnOnce(&[crate::ValidationError]) -> bool,
    ) -> Result<crate::Geometric<'_, T>, Vec<crate::ValidationError>> {
        let (facts, findings) = T::geometric_and_findings(body, tol)?;
        if expected(&findings) {
            Ok(facts)
        } else {
            Err(findings)
        }
    }

    /// How `grafted_unrefused` grafts the other solid.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Grafted {
        /// As it stands.
        AsItStands,
        /// Turned inside out, as a cavity is.
        Reverted,
    }

    /// **A tied solid asked as the gate asks it, whatever tier 3 finds**:
    /// for a row about two sheets on one curve whose body no door builds.
    /// What confirming `records` and reading their sides refuses, and the
    /// embedding question's verdict over every pair of `faces`, apart, so a row
    /// can say which of the two holds it, and at which pair.
    ///
    /// The steps are the gate's, in its order: the records confirmed, the
    /// ties read and kept, the question asked as it is at rest. What the gate
    /// does that this does not:
    /// - **tier 3**, whose findings are not made, the count of outer shells
    ///   among them, and whose facts are not kept: the question reads
    ///   [`crate::Geometric::fixture`]'s, every run and no edge's class;
    /// - the coincidences tier 3 hands on, refused where no record backs
    ///   them;
    /// - stopping at what the confirmation or the sides refuse, which here
    ///   is handed back beside the verdict;
    /// - an operand's answers carried: every pair of `faces` is asked, and
    ///   no other.
    ///
    /// # Errors
    ///
    /// The records the question has no reading for.
    ///
    /// # Panics
    ///
    /// Where `tol` has no band.
    #[allow(clippy::expect_used)]
    pub fn asked_on_records(
        body: &Body<f64>,
        // engine-leaves: row work/onecopy/contact-records-are-declared-under-boolean-while-the-finished-body-at-the-root-holds-them
        records: &crate::ContactRecords,
        faces: Vec<crate::FaceKey>,
        tol: geom_core::Tol,
    ) -> Result<(Vec<crate::ValidationError>, crate::clearance::Embedding), Vec<crate::UnreadTie>>
    {
        let band = geom_core::Band::linear(tol).expect("the tolerance has a band");
        let fixture = crate::Geometric::fixture(body);
        crate::AtRestBody::<f64>::asked_on_records(body, records, fixture.facts(), faces, band)
    }

    /// **The body `op` builds, its finish not asking the embedding
    /// question** and every other check of the finish standing: for a row
    /// that asks the question itself of a body the at-rest gate refuses, so
    /// that no boolean returns it. It hands back a bare [`Body`]: nothing
    /// here is a finished body, since its embedding was not read.
    ///
    /// # Errors
    ///
    /// `op`'s own.
    pub fn built_unasked<T, E>(
        op: impl FnOnce() -> Result<crate::AtRestBody<T>, E>,
    ) -> Result<Body<T>, E>
    where
        T: crate::AtRestPolicy,
    {
        crate::validate::unasked::during(op).map(crate::AtRestBody::into_body)
    }

    /// **What `op` answers, its finishes not asking the embedding question**:
    /// [`built_unasked`] for a door whose answer holds more than the body, as
    /// an extrusion's names its caps. What it holds may be typed as finished
    /// while that one question was not asked of it, so it is for a row about
    /// something else, on a body the at-rest gate refuses.
    pub fn answered_unasked<R>(op: impl FnOnce() -> R) -> R {
        crate::validate::unasked::during(op)
    }

    /// **`body` with its rows completed**, the finish's first act
    /// ([`crate::AtRestPolicy::finish`]) without its verdict: for a row
    /// that reads the rows a construction door left for the finish on a
    /// body the verdict refuses for another reason.
    ///
    /// # Errors
    ///
    /// Tiers 1 and 2's findings, or completion's.
    pub fn completed<T: crate::AtRestPolicy>(
        mut body: Body<T>,
        tol: geom_core::Tol,
    ) -> Result<Body<T>, Vec<crate::ValidationError>> {
        let refused =
            crate::finish::complete_in_place(&mut body, tol).map_err(|e| e.as_slice().to_vec())?;
        if refused.is_empty() {
            Ok(body)
        } else {
            Err(refused)
        }
    }

    /// **What of `body` lies along a line**: the line through `origin`
    /// along the unit `dir`, and each edge both of whose ends lie on it
    /// (within 1e-9) as their parameters along it, the lesser first, and
    /// each vertex on it as its parameter, each list sorted and rounded
    /// to 1e-6. Two coincident edges read as one span twice.
    ///
    /// # Panics
    ///
    /// Where an edge's half or end, or a vertex's point, does not
    /// resolve: a torn body.
    #[must_use]
    #[allow(clippy::expect_used)]
    pub fn along_line(
        body: &Body<f64>,
        origin: geom_core::Point3<f64>,
        dir: geom_core::Vec3<f64>,
    ) -> (Vec<(f64, f64)>, Vec<f64>) {
        let line = geom::Line {
            origin,
            dir: geom::stated_direction(dir),
        };
        let at = |v: crate::entity::VertexKey| {
            let p = crate::readback::vertex_point(body, v).expect("a vertex's point");
            let off = line.distance(p);
            (off < 1e-9).then_some((line.param(p) * 1e6).round() / 1e6)
        };
        let mut spans: Vec<(f64, f64)> = body
            .edges()
            .filter_map(|(k, _)| {
                let (start, end) = crate::query::edge_ends(body, k);
                let (a, b) = (at(start)?, at(end)?);
                Some((a.min(b), a.max(b)))
            })
            .collect();
        spans.sort_by(f64_pair_order);
        let mut vertices: Vec<f64> = body.vertices().filter_map(|(v, _)| at(v)).collect();
        vertices.sort_by(f64::total_cmp);
        (spans, vertices)
    }

    /// Two pairs of floats in order, first by first.
    fn f64_pair_order(x: &(f64, f64), y: &(f64, f64)) -> core::cmp::Ordering {
        x.0.total_cmp(&y.0).then(x.1.total_cmp(&y.1))
    }

    /// The cuts every sphere cut-in this thread ran since the last call
    /// made, A's then B's, one entry per cut-in in call order, draining
    /// the record. The output stage closes every cut, so a result holds
    /// none to count.
    pub fn take_cut_ins() -> Vec<[usize; 2]> {
        crate::CUT_INS.with(|c| core::mem::take(&mut *c.borrow_mut()))
    }

    pub use crate::test_support_samples::{arc_end_clear_of_corners, validation_error_samples};

    pub use crate::props::{CellReader, CellWalk, walk_cell_faces};

    /// **The validity gate's own sign predicate** (check 7's
    /// `PLUS_V_SIGN`), for a row that asks a body's sign as a question
    /// with a budget of its own, as the gate asks it within the kernel's
    /// constant.
    #[must_use]
    pub fn gate_sign<T: Real>() -> crate::Settle<T> {
        crate::Settle::Sign {
            name: crate::validate::PLUS_V_SIGN,
        }
    }

    /// **The measurement door** ([`crate::props::measure_to`]) over every
    /// face of `body`, measured and certified through the certified lane,
    /// under `settle` within [`pinned_budget`]: why it stopped and the enclosure it reached, or the
    /// refusal's text: [`crate::mass_properties`] over a body tier 3 has
    /// not admitted, read as its stop and volume enclosure.
    ///
    /// # Errors
    ///
    /// The door's refusal, as text, or a tolerance that forms no band.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: test support that reads no
    // bracket; the bound carries the body to `props::measure_to`, which reads it
    pub fn measure_to<T: crate::AtRestPolicy + geom_core::Bounds>(
        body: &Body<T>,
        settle: crate::Settle<T>,
        tol: geom_core::Tol,
    ) -> Result<(crate::Stop, crate::VolumeEnclosure), String> {
        let band = geom_core::Band::linear(tol).map_err(|e| format!("{e:?}"))?;
        let faces = crate::query::all_faces(body);
        let question = settle.within(pinned_budget());
        crate::props::measure_to(body, &faces, band, tol, question)
            .map(|(stop, certificate)| (stop, certificate.enclosure()))
            .map_err(|refusal| format!("{refusal:?}"))
    }

    pub use crate::test_support_volume::{VolumeOracle, assert_volume_relations, volume_relations};

    /// **Which decision a Boolean refusal came from**, as the executed-
    /// offer harness keys it (`test_utils::offer`), and whether it is the
    /// kernel's own defect. Two refusals of one decision carry one key: a
    /// coincidence's key drops what its door read of the declaration, and
    /// a definite arm carries its decision's (D4 ¶1 (iv): one story).
    ///
    /// The defect flag reads the build ending's words for
    /// [`geom_core::KERNEL_DEFECT_ENDING`] or
    /// [`geom_core::KERNEL_OR_FILE_DEFECT_ENDING`] (both, as the agreement
    /// row `finish::standing_tests::a_finding_stands_as_its_ending_reads`
    /// reads them), not [`crate::BooleanError::refusal`]:
    /// [`geom_core::ladder::Aborts`] holds a definite finding with its move
    /// and a caller's invalid input beside the kernel's own defect, and the
    /// harness asks only the last. The words are no second decision: a
    /// finding's ending and its standing render one
    /// [`geom_brep::recourse::End`], whose defect arm renders those
    /// constants.
    pub fn offer_key(err: &crate::BooleanError) -> (String, bool) {
        use crate::{BooleanDecision, BooleanError, BooleanErrorKind, SphereQuestion};
        let decision = decision_key;
        let key = match err {
            BooleanError::Escalated(asked) | BooleanError::CurvedPierceEscalated { asked, .. } => {
                decision(asked.decision())
            }
            BooleanError::SpheresMeet { .. } => {
                decision(BooleanDecision::Sphere(SphereQuestion::Nested))
            }
            BooleanError::CurvedSectorSideUnsupported { .. } => {
                decision(BooleanDecision::PierceCurvature)
            }
            // A result that does not finish is keyed by its findings'
            // own variants: an in-band reading (a shell certified in
            // band) and a definite one (a negative volume) are two
            // decisions, and the editor's offers stay distinct.
            BooleanError::ResultInvalid { findings } => {
                let mut variants: Vec<String> = findings
                    .iter()
                    .map(|finding| {
                        let debug = format!("{finding:?}");
                        let end = debug.find([' ', '{', '(']).unwrap_or(debug.len());
                        debug[..end].to_owned()
                    })
                    .collect();
                variants.sort();
                variants.dedup();
                format!("ResultInvalid({})", variants.join(","))
            }
            other => format!("{:?}", other.kind()),
        };
        // reads-at: build — an offer's key is the build's refusal text
        let words = err.render(geom_brep::recourse::Reading::Build);
        let defect = words.contains(geom_core::KERNEL_DEFECT_ENDING)
            || words.contains(geom_core::KERNEL_OR_FILE_DEFECT_ENDING)
            || matches!(
                err.kind(),
                BooleanErrorKind::ClassificationInvariant | BooleanErrorKind::JoinDesync
            );
        (key, defect)
    }

    /// The key [`offer_key`] gives a decision: a coincidence's drops what
    /// its door read of the declaration, and an edge end's which end it is.
    fn decision_key(d: crate::BooleanDecision) -> String {
        match d {
            crate::BooleanDecision::Coincidence(which, _) => format!("Coincidence({which:?})"),
            crate::BooleanDecision::EdgeEnd(end) => format!("EdgeEnd({:?})", end.question()),
            other => format!("{other:?}"),
        }
    }

    /// Whether two [`offer_key`]s name one decision: equal, or a lever
    /// gate and the reading it meters (the gate passing leaves the same
    /// question to that reading), each pair derived from the map the
    /// raisers route by (`LeverArm::reading`).
    pub fn offer_same_decision(a: &str, b: &str) -> bool {
        let key = decision_key;
        a == b
            || crate::LeverArm::ALL.into_iter().any(|gate| {
                let (g, r) = (
                    key(crate::BooleanDecision::LeverArm(gate)),
                    key(gate.reading(crate::DeclarationRead::Moot)),
                );
                (a, b) == (g.as_str(), r.as_str()) || (a, b) == (r.as_str(), g.as_str())
            })
    }

    /// **The refusals an executed offer meets further along whose own
    /// story is not yet true**, each with the row that owns it: the
    /// earlier offer is true of its decision (its decision no longer
    /// refuses at 0.9 × its value), and the later refusal's story is that
    /// refusal's obligation (`test_utils::offer::judge_laters`).
    pub const LATER_STORIES_OWNED: &[(&str, &str)] = &[(
        "Containment",
        "work/inside/point-in-solid-escalation-carries-no-decision.md",
    )];

    /// The offers the executed-offer census counts as run in `sweep`,
    /// whose doors build the solids they need (a ball): each decision's
    /// key, the side of zero its margin lies on, and the child row of
    /// `sweep`'s `offer_rows` that executes it. That suite checks it runs
    /// each one.
    pub const OFFERS_EXECUTED_IN_SWEEP: &[(&str, bool, &str)] = &[
        ("Sphere(Apart)", true, "apart_in_band"),
        ("Sphere(Apart)", true, "apart_in_the_zero_band"),
        ("Sphere(Nested)", true, "nested_in_band"),
        ("Sphere(Nested)", true, "nested_in_the_zero_band"),
        ("Sphere(AgainstPlane)", false, "clear_of_a_slab_in_band"),
        ("Sphere(AgainstPlane)", true, "into_a_slab_in_band"),
        (
            "Sphere(Apart)",
            true,
            "apart_off_axis_in_the_zero_band_union",
        ),
        (
            "Sphere(Apart)",
            true,
            "apart_off_axis_in_the_zero_band_subtract",
        ),
        (
            "Sphere(Apart)",
            true,
            "apart_off_axis_in_the_zero_band_intersect",
        ),
        ("Sphere(Apart)", true, "apart_off_axis_in_band_union"),
        ("Sphere(Apart)", true, "apart_off_axis_in_band_subtract"),
        (
            "Sphere(Nested)",
            true,
            "nested_off_axis_in_the_zero_band_union",
        ),
        (
            "Sphere(Nested)",
            true,
            "nested_off_axis_in_the_zero_band_subtract",
        ),
        ("Sphere(Nested)", true, "nested_off_axis_in_band_subtract"),
        (
            "Coincidence(EdgeOnPlane)",
            false,
            "ball_under_a_slab_in_band_union",
        ),
        (
            "Coincidence(EdgeOnPlane)",
            true,
            "ball_under_a_slab_in_band_subtract",
        ),
        (
            "Coincidence(EdgeOnPlane)",
            false,
            "ball_beside_a_slab_in_band_union",
        ),
        (
            "Coincidence(EdgeOnPlane)",
            true,
            "ball_beside_a_slab_in_band_subtract",
        ),
    ];

    /// The topology-arena lengths of `body`. A free function because
    /// `Body::arena_counts` is `pub(crate)` — an inherent method's
    /// reach follows its own visibility, not its module's, so making
    /// that one `pub` would be public API on [`Body`] in every profile.
    /// This lives behind the door instead.
    pub fn arena_counts<T: Real>(body: &Body<T>) -> ArenaCounts {
        body.arena_counts()
    }

    /// **Where `face` holds `p`, as the census confirms it**: the read
    /// that places a `(vertex, face)` record at rest, and that the
    /// boolean's carry asks of a divided face's pieces
    /// ([`crate::contain::face_placement`]), which decides `p` against the
    /// face's carrier rather than holding it there. `Ok(Some(_))` placed (a
    /// point decided off a planar face's plane is `Out`), `Ok(None)` a
    /// curved trim's unread remainder, `Err` the escalations or refusal
    /// the census would push.
    ///
    /// # Errors
    ///
    /// The census's own findings for the read, as above, on the face
    /// against itself: a point is no cell.
    pub fn face_holds<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        face: crate::FaceKey,
        p: geom_core::Point3<T>,
        band: geom_core::Band,
    ) -> Result<Option<crate::FaceContainment>, Vec<crate::ValidationError>> {
        crate::census::face_holds_point(body, face, p, band)
    }

    /// [`crate::point_in_solid`] over `body` read as given, asked twice:
    /// of selections that read every face, and of ones that read what is
    /// near ([`crate::face_boxes::Indexed::material`]), in that order. The
    /// first is the second's reference.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
    // reads no bracket of its own
    #[allow(clippy::type_complexity)] // the two answers, side by side
    pub fn point_in_solid_both_ways<T>(
        body: &Body<T>,
        points: &[geom_core::Point3<T>],
        band: geom_core::Band,
        tol: geom_core::Tol,
    ) -> Vec<(
        Result<crate::SolidContainment, crate::PointInSolidError>,
        Result<crate::SolidContainment, crate::PointInSolidError>,
    )>
    where
        T: crate::props::AtRestPolicy + geom_core::Bounds,
    {
        let every = crate::BodyMaterial::as_given(body);
        let near = crate::face_boxes::Indexed::fresh(body, band);
        points
            .iter()
            .map(|&q| {
                let every = every
                    .as_ref()
                    .map_err(Clone::clone)
                    .and_then(|material| material.place(q, band, tol));
                let near = near
                    .material()
                    .and_then(|material| material.place(q, band, tol));
                (every, near)
            })
            .collect()
    }

    /// The rings of planar `face` that a near query about `p` on its plane
    /// walks ([`crate::face_boxes::Near::rings_at`]), as indices into the
    /// face's; `None` where it walks them all.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
    // reads no bracket of its own
    pub fn rings_near<T>(
        body: &Body<T>,
        face: crate::FaceKey,
        p: geom_core::Point3<T>,
        band: geom_core::Band,
    ) -> Option<Vec<usize>>
    where
        T: crate::props::AtRestPolicy + geom_core::Bounds,
    {
        crate::face_boxes::Indexed::fresh(body, band)
            .near()
            .rings_at(body, face, p)
    }

    /// The face pairs a boolean's search of `a` and `b` reads, of the kinds
    /// `keep` takes, and the operation's region ([`Searched`]), twice: off
    /// every face of each, and off the boxes an operand holds.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
    // reads no bracket of its own
    pub fn searched_both_ways<T: crate::props::AtRestPolicy + geom_core::Bounds>(
        a: &Body<T>,
        b: &Body<T>,
        keep: impl Fn(geom::SurfaceKind, geom::SurfaceKind) -> bool,
        band: geom_core::Band,
    ) -> (Searched, Searched) {
        crate::face_boxes::searched_both_ways(a, b, keep, band)
    }
    pub use crate::face_boxes::Searched;

    /// How far each solid of `body` reaches about `q`, as check 7 sizes
    /// its rays, as text and twice: off every face's cover read for it, and
    /// off the boxes a finish makes, in that order.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
    // reads no bracket of its own
    pub fn reach_both_ways<T>(
        body: &Body<T>,
        q: geom_core::Point3<T>,
        band: geom_core::Band,
    ) -> Vec<(String, String)>
    where
        T: crate::props::AtRestPolicy + geom_core::Bounds,
    {
        let held = crate::face_boxes::HeldBoxes::default();
        let finishing = crate::face_boxes::Finishing::into_held(&held);
        body.solids()
            .map(|(solid, _)| {
                let every = crate::SolidFaces::of(body, solid)
                    .unwrap_or_else(|e| unreachable!("the body's own solid: {e:?}"));
                let boxed = every.clone().finishing(&finishing);
                let ball = |sel: &crate::SolidFaces<'_, T>| {
                    let query = crate::solid_contain::QueryFaces::of(sel, band);
                    format!("{:?}", query.ball(q))
                };
                (ball(&every), ball(&boxed))
            })
            .collect()
    }

    /// How many faces' covers `work` read on this thread, apart from those
    /// a body's boxes are made of, and its value.
    pub fn face_covers_during<R>(work: impl FnOnce() -> R) -> (usize, R) {
        // cover-reader: namesake — counts the covers `work` reads, for a pin
        crate::cover::face_covers_during(work)
    }

    /// How many faces the point-in-solid queries that read what is near
    /// resolved, and loops they walked, while `work` ran on this thread
    /// ([`PointReads`]).
    pub fn point_reads_during<R>(work: impl FnOnce() -> R) -> (PointReads, R) {
        PointReads::during(work)
    }
    pub use crate::solid_contain::PointReads;

    /// How many points of a pair's section a boolean placed on the two faces
    /// to clear them, while `work` ran on this thread: a row about such a
    /// placement states with it that one was asked for.
    pub fn witnesses_placed_during<R>(work: impl FnOnce() -> R) -> (usize, R) {
        crate::contain::witnesses::during(work)
    }

    /// [`crate::point_in_solid`] over finished `body`, as a boolean asks its
    /// operand: of a selection that reads what is near.
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the box reads and
    // reads no bracket of its own
    pub fn point_in_solid_near<T>(
        body: &T::Finished,
        points: &[geom_core::Point3<T>],
        band: geom_core::Band,
        tol: geom_core::Tol,
    ) -> Vec<Result<crate::SolidContainment, crate::PointInSolidError>>
    where
        T: crate::props::AtRestPolicy + geom_core::Bounds,
    {
        let near = crate::face_boxes::Indexed::finished(body, band);
        points
            .iter()
            .map(|&q| near.material()?.place(q, band, tol))
            .collect()
    }

    /// Is `p`, on `face`'s plane, inside the face? `point_in_solid`'s
    /// planar in-face test, which the ray sweep reaches only through a
    /// hit it decides to take — named here so a row can ask it about a
    /// point directly: `Some(true)` inside, `Some(false)` outside,
    /// `None` on the boundary.
    ///
    /// # Errors
    ///
    /// The walk's own [`crate::PointInSolidError`]; a face that is not
    /// planar is `KindUnsupported`, and one with no surface yet
    /// `PendingFace`.
    pub fn point_in_face<T: geom_brep::ScalarLanes>(
        body: &Body<T>,
        face: crate::FaceKey,
        p: geom_core::Point3<T>,
        band: geom_core::Band,
    ) -> Result<Option<bool>, crate::PointInSolidError> {
        let Some(geom_brep::PlaneDesc { normal, .. }) = crate::face_normal::face_plane(body, face)
        else {
            let Ok(surface) = body.proven_face(face).surface() else {
                return Err(crate::PointInSolidError::PendingFace { face });
            };
            return Err(crate::PointInSolidError::KindUnsupported {
                face,
                kind: surface.kind(),
            });
        };
        crate::solid_contain::point_in_face(body, face, normal, p, band)
    }

    /// **The general lane's refusal of a carrier in band of its wall**,
    /// as the mint's derivation answers it: the image's door refused, and
    /// the refusal ends as the wall's incidence read, undecided in the
    /// band (never definite). A fitted image is admitted where it is
    /// derived, so a carrier the band cannot place on its wall reads this,
    /// never an image handed back unadmitted. The one home of the
    /// predicate the in-band derivation rows of `topo` and `sweep` pin.
    pub fn refused_in_band<T: Real>(
        got: &Result<geom_brep::Pcurve<T>, crate::PcurveMintError>,
    ) -> bool {
        matches!(
            got,
            Err(crate::PcurveMintError::Certify { error, .. })
                if geom_brep::IncidenceRead::of(error).is_some_and(|read| !read.is_definite())
        )
    }
}
mod edge_wedge;
#[cfg(test)]
mod r2_probes;
#[cfg(test)]
mod role_battery_tests;
#[cfg(test)]
mod tier3_tests;
pub(crate) mod torus_region;
pub(crate) mod touch_arc;
pub mod transform;
#[cfg(test)]
mod turn_rows;
pub(crate) mod unresolved;
pub mod validate;
pub use edge_wedge::{edge_wedge, edge_wedge_description, edge_wedge_walk};
mod loop_joints;
pub use loop_joints::{
    JointRead, LoopJoint, LoopJointKind, LoopJointRefusal, LoopJoints, face_loop_joints,
};
mod rest_facts;
pub use rest_facts::{
    EdgeAlongFace, EdgeClass, EdgeTurn, Geometric, HeldResidual, TiedVertex, Tier3Facts,
};
mod crease_run;
mod wedge_reach;
pub use crease_run::{EdgeRun, PartingRefusal, PartingStopped, RunTurn};
pub use wedge_reach::{WedgeReach, edge_faces, edge_wedge_reach, wedge_reach};
pub(crate) mod plane_side;
pub(crate) mod union_find;
pub(crate) mod vertex_section;
pub mod voids;

pub use body::Body;
pub use boolean::{
    AimedPair, AlongFace, Apart, AskedReading, BoolNullEdgeRecord, BooleanBody, BooleanDecision,
    BooleanError, BooleanErrorKind, BooleanJoin, BooleanMerge, BooleanNaming, BooleanOp,
    BooleanReduction, BooleanResult, BooleanResultKind, CarriedRecord, CarrierRegion, Coincide,
    CompletedPolygonPair, DeclarationRead, DiscardRow, EdgeCarrierSite, EdgeInBand, EdgeInFaceGap,
    EdgePieceClass, EeContact, EfContact, EndAtFace, FaceDescent, FaceSource, FusedTool, Fusions,
    GlueVerdict, Held, HeldPart, HeldRefusal, HeldStretch, Holdings, JoinedPieces, JudgedRow,
    JunctionEndGap, KilledSplits, LeverArm, LineUnread, LineWedgeFault, LostParts, LostRegion,
    LostRegions, LostStretch, MemberFace, NaryEnd, NaryJudgement, NaryMember, NaryOp, NaryPlaced,
    NaryPlacedRun, NaryRefusal, NaryRun, NarySide, NaryStep, NaryTaken, NodeWhy,
    NullEdgePairRecord, Operand, OperandEdge, OperandKeys, OperandRecords, OverlapRefusal,
    PairRefusalSite, PairSite, PairTaken, PairUnread, PartedRegions, PierceRingRecord, Placed,
    PlacedBooleanError, PoisonedDatum, ReductionContacts, RefusedRow, RegionCell, RegionMeeting,
    RegionMeets, RestUnread, RimChord, ScrewMeets, SectionUnbuilt, SectorRead, SectorRung,
    SelfCheck, SettleError, Settler, Settling, SharedRim, SharedStarts, ShellOpen,
    ShellOrientation, SideCode, SiteEntry, SlitFaceGap, SlitLineGap, SphereQuestion,
    SubstitutedFace, SweepStrategy, TangentFaces, ToolFuseRefusal, TrimUnread, UncutFace,
    UnreadPartner, VfContact, VvContact, WallRung, boolean_op_with, boolean_placed, boolean_reduce,
    decision_words, flush_pair_relation, intersect, nary_boolean, nary_boolean_apart, nary_placed,
    region_meeting, subtract, tangent_pair_relation, union,
};
pub use contain::{
    ArcEndGaps, ContainDecision, ContainError, FaceContainment, contfp, curved_face_containment,
};
pub use cover::{
    BoundaryUnknown, EdgeUncovered, FaceCovered, FaceUncovered, edge_cover, face_cover,
    face_cover_toward, face_nearest,
};
pub use geom_brep::rest_locus;
pub use joint::{Deck, JointElement};
pub use lineage::{
    ConeCopies, Division, EdgeCopies, EdgeSplits, FaceDivisions, Fate, Holders, Lineage,
    LineageError, LineageKey, LineageRows, Minted, RowDefect, RowRefusal, SectionChords,
    SourceGeometry, Substitutions, VertexCopies,
};
pub use side_reader::{SetAside, SetAsideWhy};
pub use solid_contain::{
    BodyMaterial, PointInSolidError, SolidContainment, SolidFaces, point_in_solid,
    point_in_solid_faces, point_in_solid_of,
};
// The contact vocabulary (C3/C4), defined once at the lowest crate
// that can hold it: upward layers RE-EXPORT these, never redefine.
#[cfg(feature = "sweep-testing")]
pub use boolean::{
    CarriedMinted, PlantedDegradation, SharedClass, StagePoints, arm_carried_minted,
    arm_output_stage_points, forget_branches, join_segments_in_order, swap_split_roles,
    sweep_records, sweep_split, sweep_traces, sweep_traces_with_pad, take_carried_minted,
    take_output_stage_points, take_shared_points,
};
// The census's idealized/realized pair (its `Candidates`): the
// vocabulary always, the door on the boolean sweep's terms.
pub use cell::{Cell, is_conventional_vertex};
pub use census::{
    CensusStrategy, CensusTrace, ContactPlace, ContactPlaces, FlushAtRest, RecordedAtRest,
    census_cell_solid, census_contact_row, census_entity_solid, census_finding_solids,
    census_interference_solids, census_rest_decision, census_uncleared_solids, faces_bounded_at,
    line_segments_fold, line_segments_meet, line_segments_overlap, record_at_rest,
    with_flush_findings,
};
#[cfg(feature = "sweep-testing")]
pub use census::{census_traces, census_traces_planted};
pub use contact::{
    CONTACT_RECOURSE, ContactFinding, ContactPair, ContactReach, ContactRefusal, ContactVerdict,
    ContactVerifyRead, ContactVerifyUnraisedRead, GlueClass, RestRow, RestRuling, RestVerdict,
    TangentInBand, TangentMargin, TangentRow, TangentRuling, TangentVerdict,
    UNREAD_CONTACT_RECOURSE, Uncertified,
};
pub use entity::{
    Edge, EdgeKey, EntityId, Face, FaceKey, GeomRef, HalfEdge, HalfEdgeKey, Loop, LoopBoundary,
    LoopKey, LoopRole, Shell, ShellKey, Solid, SolidKey, Vertex, VertexKey,
};
pub use euler::{BadArgument, EdgeSubject, EulerOpError, RechartDoor};
pub use link::{CurvedUnread, Link, LinkRefusal, Material, Round, TouchUnread};
pub use live::{
    AreaCycle, AreaLoops, CycleLoop, EdgeView, FaceView, NoCycle, NoOutline, PointRing,
};
pub use sweep_trace::SweepPairs;
// The types that appear in this crate's own operator signatures, so a
// consumer of the ops needs no direct geom-* imports for the common
// path (the full geometry vocabulary still lives in those crates).
pub use chart::{Chart, ChartKind};
pub use chart_iso::{TravKind, iso_side_starts, mid_azimuth, traversal_kind};
pub use chart_region::{
    CarrierPremise, ChartOverlap, ChartRegionError, RegionLane, RegionLaneOf, SeamChannel,
    WITNESS_CELL_CAP, WITNESS_SEGMENT_CAP, chart_region_overlap, glued_pair_overlap,
};
pub use clearance::{ClearanceLane, ClearanceLaneOf};
pub use coincidence::{
    Backing, Cited, Cites, Coincidence, DecisionSite, Discharge, OwnRow, Relation, RowCell,
};
pub use fuse::{Fused, Joint};
pub use geom::Curve3;
pub use geom::Surface;
pub use geom_brep::{
    CertifyError, ChartCurve, ChartWindow, CurveSelector, EdgeAuthority, EdgeCurve, EdgeCurveSpec,
    EdgeDescription, EdgeDescriptionSpec, Pcurve, PcurveCache, PcurveCertifyError, SharedRow,
    Structural, SurfacePair,
};
pub use geometry::{
    ApproxRead, CurveKey, HeldOffset, HeldScrew, Pending, PointKey, ScrewWallRead, SurfaceKey,
    SurfaceMiss, SurfaceSlot, UncertifiedApprox,
};
pub use instance::{
    GraftKeys, graft_disjoint, graft_disjoint_all, graft_disjoint_all_keyed, per_part_gate_owed,
};
pub use loop_winding::turn::{LoopTurnEdge, LoopTurnRead, LoopTurnUnread, LoopTurnWhy};
pub use merge_faces::{
    EdgeDescribeFailure, MergeCoplanarError, MergeCoplanarOutcome, MergeDecision, MergeKind,
    MergedGroup, OutlineVerdict, SkippedMerge,
};
pub use null::{CurveGeom, NoCarrier};
pub use offset_axial::{is_axial, offset_charts_together};
pub use offset_derive::{
    CornerVerdict, LevelRow, SectionLane, SectionLaneOf, SectionVerdict, ValueAnswer,
    plane_wall_level_row, root_along, section_near,
};
pub use offset_general::offset_surfaces_together;
pub use offset_nappe::{Nappe, face_nappe, group_nappe};
pub use offset_together::{ChartMove, offset_planes_together};
pub use pcurves::{
    ChartWinding, PcurveMintError, SiteRowRefusal, UndecidedPcurve, loop_windings, pcurve_of,
};

/// **The minting pass, for a test** (`test-support` only): every curved
/// face's rows cleared and minted again. Crate-private otherwise — no
/// production door closes with it: the finish completes a body's rows,
/// keeping every stored row, so a stale one is refused rather than
/// replaced.
///
/// # Errors
///
/// As the pass's.
#[cfg(any(test, feature = "test-support"))]
// pcurve-posture: Maintains — IS the pass: clears the map, then re-mints every row of the body it
// is given
// tier1: survives — writes fields tier 1 does not constrain: pcurve caches only; no topology
// touched
pub fn mint_pcurves<T: AtRestPolicy>(
    body: &mut Body<T>,
    tol: geom_core::Tol,
) -> Result<(), PcurveMintError> {
    pcurves::mint_pcurves(body, tol)
}

/// **The minting pass over `faces`, for a test** (`test-support` only):
/// [`mint_pcurves`] restricted to those faces.
///
/// # Errors
///
/// As the pass's.
#[cfg(any(test, feature = "test-support"))]
// pcurve-posture: Maintains — IS the pass restricted to a face subset: clears exactly those faces'
// rows, then re-mints exactly those faces. `Maintains` FOR A CALLER THAT LEAVES NO ROW OF A DEAD
// HALF-EDGE: it cannot discharge the whole-body claim by itself, and its own docs carry why
// tier1: survives — writes fields tier 1 does not constrain: pcurve caches of a face subset only;
// no topology touched
pub fn mint_pcurves_of<T: AtRestPolicy>(
    body: &mut Body<T>,
    faces: &[FaceKey],
    tol: geom_core::Tol,
) -> Result<usize, PcurveMintError> {
    pcurves::mint_pcurves_of(body, faces, tol)
}
pub use props::{
    AtRestPolicy, Budget, CertifiedPolicy, DraftDoor, DraftDoorOf, HoldsAt, Mass, MassMeasurement,
    MassProperties, MassPropsError, QuadLane, QuadLaneOf, Question, Settle, SettleVerdict,
    ShellClassification, ShellClassifyError, ShellClassifyPayload, ShellDoor, ShellDoorOf,
    ShellRole, SignCertificate, SignLimit, Stop, Unmet, VolumeEnclosure, classify_shells,
    classify_shells_of, classify_shells_structural, mass_properties, mass_properties_structural,
};
pub use provenance::{Provenance, SplitLineageCycle, split_lineage_root};
// The query VOCABULARY rides at the root like every other type;
// the query DOORS (materializers, predicates) keep their module
// identity, like `readback`'s.
pub use attach::AttachRead;
pub use boolean::BooleanSiteRead;
pub use boolean::TouchLocusRead;
pub use boolean::{
    ArcOrderRead, BooleanOpsRead, CarrierTouchRead, CarrierWitnessRead, ConeNappeRead,
    CrossingsApartRead, DeclaredSectorRead, FaceReadingRead, FactoredCrossingRead, FanNappeRead,
    FanRead, FanUnraisedRead, GermJoinRead, GermJoinUnraisedRead, InsertRead, InteriorCutRead,
    JunctionRead, NodeRead, NodeUnraisedRead, OverlapRead, PairTouchRead, ReclassifyRead,
    ReduceUnraisedRead, SectionCertRead, SectorPairRead, SectorUnaskedRead, ShellWitnessRead,
    SplineKnownRead, StretchReadingRead, TouchSheetsRead, TraceRead, VertexFaceRead,
    VertexGlueRead, VertexGlueUnraisedRead, ZipRead,
};
pub use bound_side::{BoundSideRead, BoundSideUnraisedRead};
pub use carry::FinishedOperand;
pub use carve::{CarveError, NotOneSolid};
pub use cell_region::CellRegionRead;
pub use census::{
    CensusRead, CensusSpeedRead, DepthGapRead, InPlaneRead, LineWedgeRead, OneCarrierRead,
    PointTouchRead, StandsOnRead,
};
pub use chart_region::ChartRegionRead;
pub use chord_join::ChordJoinRead;
pub use chord_join::{
    ApexSectionReading, ConicCrossingsCase, JoinError, SectionEndReading, SectionPinMiss,
};
pub use clearance::ClearanceRead;
pub use contact_records::{CarryRefusal, Contact, ContactKind, ContactPairError, ContactRecords};
pub use contain::ContainRead;
pub use containment::LoopRead;
pub use containment::{
    Escalation, LoopContainment, LoopDecision, OffPlane, OffPlaneCause, PointInLoopError,
    Uncrossable, UncrossableCarrier, point_in_loop,
};
pub use cover::CoverRead;
pub use draft::{
    CornerFault, Draft, DraftError, DraftQuestion, DraftRead, Drafted, NeutralPlane, SayCell,
    draft_faces,
};
pub use edge_in_corner::EdgeAlongFaceRead;
pub use edge_join::EdgeJoinRead;
pub use edge_join::{
    EdgeJoin, JOIN_LEVER, JOIN_SUBJECT, JoinReading, JoinRefusal, JoinUndecided, SplineFaceUnread,
    join_covers, joinable_vertices, joined_cell, joined_edge,
};
pub use euler::VertexJoinRead;
pub use face_boxes::{FaceBox, FaceBoxes};
pub use face_normal::FaceNormalRead;
pub use finish::{
    AssembleError, Assembled, Assembling, BOX_SCALAR_LEAVES_ARE_FINISHED, Built, CensusDecision,
    CensusEscalation, Censused, CensusedLeaf, Completed, CompletedAssembled, FindingFamily,
    FinishedBody, HeldKind, KeptVerdict, KernelOnly, LeafBody, LeafCensus, MoveError, NotFinished,
    Replay, finish, finish_assembled, points_in_session_box, session_box_at, take,
};
#[cfg(debug_assertions)]
pub use finish::{finishes_on_this_thread, gates_on_this_thread, pairs_asked_on_this_thread};
pub use geom_brep::curve_face::CrossWhy;
pub use geom_brep::edge_crossing::CrossingDecision;
pub use geom_core::Reflection;
pub use graft::PlacedGraftError;
pub use held::HeldRead;
pub use injective::InjectiveRead;
pub use least_draft::{
    AskedDraft, DraftUndecided, LeastDraft, LeastDraftRead, ShortFace, least_draft,
};
pub use link::LinkRead;
pub use made::{AddedMaterial, AddedPair, FinishedMade, Made, MadeRead, SolidDescent};
pub use mirror::mirror_body;
pub use offset_axial::OffsetAxialRead;
pub use offset_derive::OffsetDeriveRead;
pub use offset_nappe::OffsetNappeRead;
pub use offset_restate::OffsetRestateRead;
pub use offset_together::OffsetTogetherRead;
pub use one_record::OneRecordRead;
pub use pcurves::{PcurveJointRead, PcurveMintRead, PcurveSiteRead, RingPlaceRead};
pub use pieces::PieceSortError;
pub use plane_side::PlaneSide;
pub use query::PoseQueryRead;
pub use query::{
    CurveKind, CurveKindSet, EdgeTurnSet, Listed, RimBreak, RimError, SetOf, SurfaceKind,
    SurfaceKindSet, TurnUnread,
};
pub use readback::{
    CarrierKind, EdgeSide, EdgeSides, EulerCounts, EulerParityError, Pose, ReadbackError,
};
pub use release::{Release, ReleaseRead, Undercut, Unproven, releases_along};
pub use replace_face::ReplaceFaceRead;
pub use replace_face::{
    MovedEdgeCause, OffsetOutcome, PassCause, ReplaceFaceError, UsedUp, replace_face_offset,
    replace_faces_offset,
};
#[cfg(any(feature = "test-support", feature = "sweep-testing"))]
#[doc(hidden)]
pub use replace_face::{
    offset_charts_edge_plans_for_tests, offset_corner_arms_for_tests, offset_edge_plans_for_tests,
    offset_edge_specs_for_tests,
};
pub use revert::RevertError;
pub use rim_wedge::{RimWedgeRead, TouchExtentRead};
pub use ring_path::{RingPathRead, SplineWallPathRead};
pub use rows::{FateRead, SlitRead, SplitFinishRead, SplitRuleRead};
pub use ruled_region::RuledRegionRead;
pub use sector_shape::{ApexSectorRead, WithinSectorRead};
pub use separating::SeparatingRead;
pub use separation::{Separation, SolidOwners, SolidSeparation, SolidsMeet};
pub use session_box::{BoxAxis, BoxFinding, BoxWall, PastWall, PastWalls};
pub use shell::ShellRead;
pub use shell::{
    HoleRim, RimNaming, RimShell, ShellError, ShellNaming, ShellRetired, Shelled, ThicknessRefusal,
    ThicknessVerdict, shell, shell_open,
};
pub use side_reader::SideAtInfinityRead;
pub use solid_contain::SolidPointRead;
pub use sphere_region::SphereRegionRead;
pub use spline_region::SplineRegionRead;
pub use spline_trim::side::CurvedSideRead;
pub use spline_trim::{CurvedSideWhy, SplineTrimRead};
#[cfg(any(test, feature = "test-support"))]
pub use splitting::SplitLeverRead;
pub use splitting::{
    BoundClass, FinishDesync, HalfSpaceReading, KnifeEdge, KnifeEdgeSite, NullEdgeRecord, Section,
    SectionEdge, SectionError, SectionGermFault, SectionGermReading, SectionPolygon, SectionRegion,
    SectorReading, SplitError, SplitFinishError, SplitPart, SplitPlane, SplitReduceError,
    SplitReduction, SplitResult, TangencyReadings, classify_neighborhood, plane_section, split,
    split_reduce, vertex_sides,
};
pub use splitting::{SplitClassifyRead, SplitFaceRead, SplitJoinRead, SplitOrderRead};
pub use stands::StandsRead;
pub use star::{GermOrderRead, StarCutRead};
pub use tied_vertex::TiedVertexRead;
pub use torus_region::TorusRegionRead;
pub use touch_arc::{Facing, TouchArcRead};
pub use transform::{Isometry, TransformError, transform_rigid};
pub use unresolved::Unresolved;
pub use validate::AtRestRead;
pub use validate::geometric;
pub use validate::{
    AtRestBody, Bar, CensusContact, CensusSubject, CensusUnsupportedCause, ContactMark,
    CrossingSideVerdict, INSIDE_OUT_REFUSAL, OrientationUnread, RingContact, RingPairContact,
    SCAFFOLDING_RECOURSE, SingularityLies, StaleDeclaration, UncoveredCause, Undecidable,
    UnreadTie, ValidationError, WedgeCheck, contact_marks, contact_marks_structural, validate,
    validate_closed, validate_geometric, validate_geometric_certificate,
    validate_geometric_certificate_structural, validate_geometric_structural,
    validate_pseudomanifold, validate_pseudomanifold_certificate,
    validate_pseudomanifold_certificate_structural, validate_pseudomanifold_structural,
};
pub use vertex_section::VertexSectionRead;
pub use voids::{
    VoidContainment, VoidEvidence, VoidInsertError, VoidInserted, insert_void, insert_voids,
};
#[cfg(test)]
mod loop_crossing_rows;
#[cfg(test)]
mod narrow_faces_rows;
#[cfg(test)]
mod one_question_restricts_once_rows;
#[cfg(test)]
mod pending_face_rows;
#[cfg(test)]
mod planar_turn_rows;
#[cfg(test)]
mod revolved_notch_bodies;
#[cfg(test)]
mod share_nothing_rows;
#[cfg(test)]
mod stand_rows;
