//! The façade's acceptance suite — ONE test binary for the whole
//! crate: on the 2-vCPU CI runner the per-binary codegen+link constant
//! dominated the build job. The figure is not restated here — the
//! LINK/DEBUGINFO note in .github/workflows/ci.yml carries it with its
//! date and provenance run.
//!
//! **No aggregation guard here, and why.** Every other crate's
//! `tests/all.rs` mounts its suites with `#[path]` and carries
//! `every_suite_file_is_aggregated`, which checks that set against the
//! directory on every run. This `tests/` directory holds ONE `.rs`
//! file — this one — so there is no set to check. What keeps that
//! sentence TRUE is not this paragraph:
//! `crates/bvh/tests/aggregator_headers.rs`'s
//! `a_non_aggregating_tests_directory_holds_one_suite_file` reds if a
//! second suite is ever dropped in beside this one, where
//! `autotests = false` would otherwise leave it uncompiled and unrun.
//!
//! What this file pins is the **closure property** (the crate docs'
//! contract clause 1): every type reachable through the public API of
//! the re-exported surface — every error-enum payload included — is
//! nameable from `pncad` without naming a second crate.
//!
//! # How the pin is enforced, precisely
//!
//! The absence of dev-dependencies does NOT make this binary
//! incapable of naming a kernel crate: adding `use topo as _;` here
//! compiles clean. Cargo passes `--extern` for a crate's ordinary
//! dependencies to its test targets as well as its dev-dependencies,
//! so every crate this one depends on is in scope here regardless of
//! what the manifest's dev-dependency section says. An empty
//! dev-dependency list is good hygiene; it is not an enforcement
//! mechanism.
//!
//! What enforces the pin instead is the guard test at the bottom of
//! this file: it reads THIS FILE'S OWN SOURCE at compile time and
//! fails if any kernel crate is named outside a `pncad::` path, or if
//! any `use` statement has a root other than the façade, the standard
//! library, or the shared source reader every guard in this file reads
//! through. That is a source-level check executed as a test, not a
//! link-level impossibility — honest about its own strength.
//!
//! The remaining tests are compile-level pins: functions that
//! destructure each cross-crate payload and hand it to a monomorphic
//! sink whose signature spells the payload's type by its façade path.
//! If a type stops being nameable that way, they stop compiling.

#![allow(clippy::panic, clippy::unwrap_used, clippy::expect_used)]

// The ONLY import roots permitted in this file: the façade, and the
// shared Rust reader the source-scanning guards below read source
// through. `test_utils` is a dev-dependency and no kernel crate — it
// carries no geometry, so naming it says nothing about what a consumer
// of this façade can reach — and the guard's own allow-list is where
// that claim is stated and enforced.
use pncad::prelude::*;
use pncad::tolerance::Tol;
use pncad::workspace::Replaces;
use test_utils::source::{ItemBody, balanced_end, code_and_literals, code_only, item_body};

/// The resolution these rows read a number at: `1024 ε`, read from its
/// one home, `topo::test_support::pinned_resolution`, through the
/// façade (this crate's self dev-dependency turns `test-support` on).
fn pinned_resolution(tol: Tol) -> pncad::topo::Question<f64> {
    pncad::topo::test_support::pinned_resolution(tol)
}

/// Consumes a value without executing anything — the sink that makes
/// each payload's type appear in a signature.
fn named<T>(_: T) {}

// ---------------------------------------------------------------
// The headline case, verbatim from the tour's manifest comment:
// "`SurfaceKind` is the payload of
//  `topo::BooleanError::CurvedBooleanUnsupported` but `topo` does not
//  re-export it, so a consumer that wants to MATCH on which surface
//  kind refused must reach for geom-brep itself."
//
// It no longer must. `SurfaceKind` is in the prelude, alongside the
// error that carries it.
// ---------------------------------------------------------------

fn boolean_refusal_surface_kind(e: &BooleanError) -> Option<&'static str> {
    match e {
        BooleanError::CurvedBooleanUnsupported {
            operand,
            face,
            kind,
        } => {
            named::<&Operand>(operand);
            named::<&FaceKey>(face);
            // The whole point: the payload is matched exhaustively,
            // by name, with no second crate in scope.
            Some(match kind {
                SurfaceKind::Plane => "plane",
                SurfaceKind::Cylinder => "cylinder",
                SurfaceKind::Sphere => "sphere",
                SurfaceKind::EllipticCylinder => "elliptic cylinder",
                SurfaceKind::Spheroid => "spheroid",
                SurfaceKind::Cone => "cone",
                SurfaceKind::Torus => "torus",
                SurfaceKind::Spindle => "spindle",
                SurfaceKind::Nurbs => "nurbs",
                SurfaceKind::Approx => "approx",
            })
        }
        _ => None,
    }
}

// The identical shape in the splitting lane — the same leak, one
// module over. `SplitReduceError` is not in the prelude (splitting is
// below the corpus-wide bar), so this one goes through the module
// re-export, which is the other half of the closure claim.
fn split_reduce_refusal_surface_kind(e: &pncad::topo::SplitReduceError) -> Option<SurfaceKind> {
    match e {
        pncad::topo::SplitReduceError::CurvedBooleanUnsupported { face, kind } => {
            named::<&FaceKey>(face);
            Some(*kind)
        }
        _ => None,
    }
}

// ---------------------------------------------------------------
// The rest of the cross-crate payloads, one match apiece.
// ---------------------------------------------------------------

// topo::MassPropsError carries geom_brep::PropsError.
fn mass_props_payload(e: &MassPropsError) {
    match e {
        MassPropsError::Band { error } => named::<&pncad::geom_core::BandError>(error),
        MassPropsError::Face { face, source } => {
            named::<&FaceKey>(face);
            named::<&pncad::geom_brep::PropsError>(source);
        }
        _ => {}
    }
}

// topo::JoinError carries geom_brep::SectionError.
fn split_join_payload(e: &pncad::topo::JoinError) {
    if let pncad::topo::JoinError::Section { source, .. } = e {
        named::<&pncad::geom_brep::SectionError>(source);
    }
}

// geom_brep::SectionError carries geom::EllipseInvalid.
fn section_payload(e: &pncad::geom_brep::SectionError) {
    if let pncad::geom_brep::SectionError::Carrier(inner) = e {
        named::<&pncad::geom::EllipseInvalid>(inner);
    }
}

// sweep::SkinError carries geom::FitError and — the first of
// the three payloads that are NOT at their owning crate's root —
// geom_core::spline::Built over geom_core::spline::KnotAlgebraError.
fn skin_payload(e: &pncad::sweep::SkinError) {
    use pncad::geom_core::spline::Built;
    match e {
        pncad::sweep::SkinError::Fit(inner) => named::<&Built<pncad::geom::FitError>>(inner),
        pncad::sweep::SkinError::KnotAlgebra(inner) => {
            named::<&Built<pncad::geom_core::spline::KnotAlgebraError>>(inner);
        }
        pncad::sweep::SkinError::Structure(inner) => {
            named::<&Built<pncad::geom_core::SplineError>>(inner);
        }
        _ => {}
    }
}

// geom::FitError carries the other buried one,
// geom_core::linalg::lsq::LsqError.
fn fit_payload(e: &pncad::geom::FitError) {
    match e {
        pncad::geom::FitError::Lsq(inner) => {
            named::<&pncad::geom_core::spline::Built<pncad::geom_core::linalg::lsq::LsqError>>(
                inner,
            );
        }
        pncad::geom::FitError::KnotAlgebra(inner) => {
            named::<&pncad::geom_core::spline::Built<pncad::geom_core::spline::KnotAlgebraError>>(
                inner,
            );
        }
        pncad::geom::FitError::Structure(inner) => {
            named::<&pncad::geom_core::SplineError>(inner);
        }
        pncad::geom::FitError::Assembly(inner) => {
            named::<&pncad::geom_core::spline::Built<pncad::geom_core::SplineError>>(inner);
        }
        _ => {}
    }
}

// editor_core::NodeErrorKind is the widest payload set in the tree:
// the document layer's node errors wrap every kernel operation's
// refusal, including the third buried type, sweep::blend::BlendError.
fn node_error_payload(e: &pncad::document::NodeErrorKind) {
    match e {
        pncad::document::NodeErrorKind::Blend { error, .. } => named::<&BlendError>(error),
        pncad::document::NodeErrorKind::Boolean { error: inner, .. } => {
            named::<&BooleanError>(inner)
        }
        pncad::document::NodeErrorKind::Transform(inner) => named::<&TransformError>(inner),
        _ => {}
    }
}

// `SeatingRefusal` — the refusal of `NameTable::insert` — is
// re-exported at `editor_core`'s root and carried beside `NameTable`
// by `pncad::select`, with both its payloads. Destructuring it by a
// `pncad::` path is what "nameable" means here; the fields' types are
// named too, so the whole payload has a writable path and not just
// the outer type.
fn seating_refusal_payload(e: &pncad::select::SeatingRefusal) {
    match e {
        pncad::select::SeatingRefusal::Duplicate(d) => {
            named::<&pncad::select::DuplicateName>(d);
            named::<&StableName>(&d.name);
        }
        pncad::select::SeatingRefusal::EntityNamed(n) => {
            named::<&pncad::select::EntityNamed>(n);
            named::<&StableName>(&n.name);
            named::<&StableName>(&n.held);
        }
        pncad::select::SeatingRefusal::KindMismatch(k) => {
            named::<&pncad::select::KindMismatch>(k);
            named::<&StableName>(&k.name);
            named::<&pncad::select::EntityKind>(&k.found);
        }
        pncad::select::SeatingRefusal::ShortTie(t) => {
            named::<&pncad::select::ShortTie>(t);
            named::<&StableName>(&t.name);
            named::<&usize>(&t.candidates);
        }
    }
}

// The display/export crates carry topo entity keys.
fn tessellate_payload(e: &TessellateError) {
    if let TessellateError::DomainUnread { face, .. } = e {
        named::<&FaceKey>(face);
    }
}

fn step_export_payload(e: &StepExportError) {
    if let StepExportError::UnsupportedSurface { face, .. } = e {
        named::<&FaceKey>(face);
    }
}

fn step_import_payload(e: &StepImportError) {
    if let StepImportError::Assembly { source, .. } = e {
        named::<&pncad::topo::EulerOpError>(source);
    }
}

// `ContainError` is the sharpest of these: it carries a
// cross-crate `Indeterminate`, and it is re-exported by its own
// crate's `boolean` module but NOT lifted to that crate's root — so
// it is reachable only by module path, exactly the shape that made
// the original leak invisible.
fn contain_payload(e: &pncad::topo::boolean::ContainError) {
    if let pncad::topo::boolean::ContainError::Escalated {
        decision,
        escalation,
        diag,
    } = e
    {
        if let Some(pncad::topo::boolean::ContainDecision::Loop(inner)) = decision {
            named::<&pncad::topo::LoopDecision>(inner);
        }
        named::<&Option<pncad::topo::boolean::ContainDecision>>(decision);
        named::<&pncad::topo::Escalation>(escalation);
        named::<&pncad::geom_core::Indeterminate>(diag);
    }
}

// Defined directly in its crate's root module with no `pub use` line,
// which is why a re-export-driven scan walked past it.
fn ellipse_payload(e: &pncad::geom::EllipseInvalid) {
    let pncad::geom::EllipseInvalid::Frame(inner) = e;
    named::<&pncad::geom_core::OrthonormalizeError>(inner);
}

// A public error-adjacent struct carrying a cross-crate refusal.
fn adoption_payload(a: &pncad::step_import::AdoptionAttempt) {
    named::<&pncad::topo::EulerOpError>(&a.refusal);
    named::<&pncad::step_import::AdoptionCandidate>(&a.candidate);
}

// The mesh validator's error lives below its crate root, and the
// surfaces crate's projection run (its stop and best iterate) is a
// payload a refusal carries.
fn mesh_validate_and_surface_projection_are_nameable() {
    named::<Option<&pncad::mesh::validate::MeshError>>(None);
    named::<Option<&pncad::geom::SurfaceProjectionRun<f64>>>(None);
}

// ---------------------------------------------------------------
// CUR4: the CURATED half of the closure property.
//
// Everything above pins that a payload is nameable from `pncad` at
// SOME path — contract clause 1, which module re-exports satisfy on
// their own. These pin the stronger thing a CURATED list owes, and
// the thing CUR3 established the rule for: a refusal the prelude
// names must be MATCHABLE THROUGH the prelude. Every type below is
// reached by a bare name out of `use pncad::prelude::*`, with no
// module path spelled anywhere in the function — so dropping one from
// the prelude stops this file compiling even though
// `pncad::sweep::blend::UnbuiltEnd` still resolves perfectly well.
// That is the failure mode a nameability pin cannot see.
//
// The matches are EXHAUSTIVE for the reason CUR3's tag map is: an arm
// added kernel-side has to break this build rather than quietly
// becoming unmatchable at the curated surface.
// ---------------------------------------------------------------

/// `BlendError::UnbuiltEnd`'s payload — why a band's end is not built,
/// each tag with its own site — and the run-out's odd edge.
fn unbuilt_end_is_matchable(end: UnbuiltEnd) -> &'static str {
    match end {
        UnbuiltEnd::Valence { vertex, valence } => {
            named::<VertexKey>(vertex);
            named::<usize>(valence);
            "valence"
        }
        UnbuiltEnd::DependentNormals { vertex, margin } => {
            named::<VertexKey>(vertex);
            named::<Option<ClassifiedMargin>>(margin);
            "dependent_normals"
        }
        // Not a corner at all, and the one tag whose recourse names a
        // door that EXISTS — the distinction a caller who could not
        // name this type had to read out of the prose.
        UnbuiltEnd::Seam { vertex } => {
            named::<VertexKey>(vertex);
            "seam"
        }
        UnbuiltEnd::Indeterminate { vertex } => {
            named::<VertexKey>(vertex);
            "indeterminate"
        }
        UnbuiltEnd::CurvedEndFace { vertex } => {
            named::<VertexKey>(vertex);
            "curved_end_face"
        }
        UnbuiltEnd::ObliqueEndFace { vertex, margin } => {
            named::<VertexKey>(vertex);
            named::<ClassifiedMargin>(margin);
            "oblique_end_face"
        }
        UnbuiltEnd::FootInsideAFace { vertex } => {
            named::<VertexKey>(vertex);
            "foot_inside_a_face"
        }
        UnbuiltEnd::BandsApart {
            vertex,
            below,
            margin,
        } => {
            named::<VertexKey>(vertex);
            named::<f64>(below);
            named::<ClassifiedMargin>(margin);
            "bands_apart"
        }
        UnbuiltEnd::NearlyTangent { vertex } => {
            named::<VertexKey>(vertex);
            "nearly_tangent"
        }
        UnbuiltEnd::SeamUnread { vertex, kind } => {
            named::<VertexKey>(vertex);
            named::<BlendKind>(kind);
            "seam_unread"
        }
        UnbuiltEnd::WallsLeanApart { vertex, margin } => {
            named::<VertexKey>(vertex);
            named::<ClassifiedMargin>(margin);
            "walls_lean_apart"
        }
        UnbuiltEnd::FaceCloses {
            edge,
            below,
            margin,
        } => {
            named::<EdgeKey>(edge);
            named::<f64>(below);
            named::<ClassifiedMargin>(margin);
            "face_closes"
        }
        UnbuiltEnd::RoundMixedCorner {
            vertex,
            odd: OddEdge { edge, convexity },
        } => {
            named::<VertexKey>(vertex);
            named::<EdgeKey>(edge);
            named::<Convexity>(convexity);
            "round_mixed_corner"
        }
        UnbuiltEnd::FeetCross { edge, margin } => {
            named::<EdgeKey>(edge);
            named::<ClassifiedMargin>(margin);
            "feet_cross"
        }
        UnbuiltEnd::RunOut {
            vertex,
            unrequested,
            odd,
        } => {
            named::<VertexKey>(vertex);
            named::<EdgeKey>(unrequested);
            if let Some(OddEdge { edge, convexity }) = odd {
                named::<EdgeKey>(edge);
                named::<Convexity>(convexity);
            }
            "run_out"
        }
    }
}

/// `BlendError::Escalated`'s site and `ConvexitySignFlip`'s chain
/// convexity — the other two blend payloads, matched by bare name.
fn blend_site_and_convexity_are_matchable(
    site: BlendSite,
    chain: Convexity,
) -> (&'static str, bool) {
    let where_it_broke = match site {
        BlendSite::Link {
            meet: Meet::Edge(edge),
            ..
        } => {
            named::<EdgeKey>(edge);
            "link"
        }
        BlendSite::Link {
            meet: Meet::Contact(contact),
            ..
        } => {
            named::<pncad::topo::Contact>(contact);
            "contact"
        }
        BlendSite::Joint { vertex } => {
            named::<VertexKey>(vertex);
            "joint"
        }
        BlendSite::Chain => "chain",
    };
    let removes_material = match chain {
        Convexity::Convex => true,
        Convexity::Concave => false,
    };
    (where_it_broke, removes_material)
}

/// A definite blend refusal's margin, read whole: the `Sign` it decided
/// is the branch a caller takes (a decided Zero is one a tighter
/// tolerance passes).
fn classified_margin_is_matchable(margin: ClassifiedMargin) -> &'static str {
    let ClassifiedMargin {
        predicate,
        reading,
        band,
        sign,
    } = margin;
    named::<pncad::geom_core::Predicate>(predicate);
    named::<MarginDiag>(reading);
    named::<Band>(band);
    match sign {
        Sign::Negative => "negative",
        Sign::Zero => "zero",
        Sign::Positive => "positive",
    }
}

/// `SpineUnsupported`'s and `ChamferArmUnsupported`'s reason, and
/// `KnifeEdge`'s.
fn pair_miss_and_knife_refusal_are_matchable(
    miss: PairMiss,
    knife: KnifeRefusal,
) -> (&'static str, f64) {
    let why = match miss {
        PairMiss::Kinds => "kinds",
        PairMiss::NotCoaxial(margin) => classified_margin_is_matchable(margin),
    };
    let KnifeRefusal::NoRoom { radius } = knife;
    (why, radius)
}

/// `Ungrown`'s reason: a blend that does not exist, or one the kernel's
/// reading did not settle.
fn ungrown_why_is_matchable(why: &UngrownWhy) -> &'static str {
    match why {
        UngrownWhy::Stops { stop, .. } => match stop {
            GrowthEnd::BallDoesNotFit => "ball_does_not_fit",
            GrowthEnd::ContactsMeet => "contacts_meet",
            GrowthEnd::Headroom { .. } => "headroom",
            GrowthEnd::FootRunsOut { .. } => "foot_runs_out",
        },
        UngrownWhy::ContactsMeet { .. } => "contacts_meet",
        UngrownWhy::Folds { .. } => "folds",
        UngrownWhy::Undecided { .. } => "undecided",
    }
}

/// `BlendError::Escalated`'s decision: which question could not be
/// taken, and so which lever the refusal hands its reader.
fn blend_decision_is_matchable(decision: BlendDecision) -> &'static str {
    match decision {
        BlendDecision::Size => "size",
        BlendDecision::RadiusHeadroom => "radius_headroom",
        BlendDecision::FaceClearance => "face_clearance",
        BlendDecision::SpineRegularity => "spine_regularity",
        BlendDecision::ChainG1 => "chain_g1",
        BlendDecision::ChainArm => "chain_arm",
        BlendDecision::ConvexitySign => "convexity_sign",
        BlendDecision::MaterialSide => "material_side",
        BlendDecision::LinkBend => "link_bend",
        BlendDecision::KnifeEnd => "knife_end",
        BlendDecision::KnifeRoom => "knife_room",
        BlendDecision::BallRoom => "ball_room",
        BlendDecision::ChamferRoom => "chamfer_room",
        BlendDecision::ChamferForm => "chamfer_form",
        BlendDecision::ContactsApart => "contacts_apart",
        BlendDecision::SetbackRoom => "setback_room",
        BlendDecision::SetbackFold => "setback_fold",
        BlendDecision::RingClearance => "ring_clearance",
        BlendDecision::ContactCapsOnePlane => "contact_caps_one_plane",
        BlendDecision::SupportCoaxiality => "support_coaxiality",
        BlendDecision::ContactArm => "contact_arm",
        BlendDecision::ContactWedge => "contact_wedge",
        BlendDecision::ContactSpan => "contact_span",
        BlendDecision::ContactSecondOrder => "contact_second_order",
        BlendDecision::CornerIndependence => "corner_independence",
        BlendDecision::CapTransverse => "cap_transverse",
        BlendDecision::CutOffFeet => "cut_off_feet",
        BlendDecision::TurnFeetGap => "turn_feet_gap",
        BlendDecision::TurnOverrunChord => "turn_overrun_chord",
        BlendDecision::TurnFeet => "turn_feet",
        BlendDecision::TurnTrims => "turn_trims",
        BlendDecision::TurnWallsLean => "turn_walls_lean",
        BlendDecision::FaceTrims => "face_trims",
        BlendDecision::MitreSection => "mitre_section",
        BlendDecision::CarrierFrame => "carrier_frame",
        BlendDecision::EdgeRun => "edge_run",
    }
}

/// `BlendError::Size`'s refusal: a number that is no size asks for a
/// positive or finite one, a size the band decides zero for a larger one.
fn blend_size_refusal_is_matchable(refusal: &BlendSizeRefusal) -> &'static str {
    match refusal {
        BlendSizeRefusal::Size(_) => "no_size",
        BlendSizeRefusal::Band(_) => "under_the_band",
    }
}

/// `BlendError::BodyNotIntact`'s breach: which way the body failed to
/// hold together where the blend read it.
fn breach_is_matchable(breach: Breach) -> &'static str {
    match breach {
        Breach::Unresolved => "unresolved",
        Breach::Unwalked => "unwalked",
        Breach::Disagrees => "disagrees",
        Breach::Scaffolding => "scaffolding",
    }
}

/// `ValidationError::UnrecordedContact`'s payload. The branch that
/// matters is not "a census contact happened" but WHICH: an
/// `EdgeFacePierce` is interpenetration and undeclarable, while an
/// `EdgeEdgeOverlap` is certifiable through the D3 reconstruction. Same refusal, opposite advice.
fn census_contact_is_matchable(contact: CensusContact) -> bool {
    match contact {
        CensusContact::VertexVertex { a, b } => {
            named::<VertexKey>(a);
            named::<VertexKey>(b);
            true
        }
        CensusContact::VertexOnFace { vertex, face } => {
            named::<VertexKey>(vertex);
            named::<FaceKey>(face);
            true
        }
        CensusContact::VertexOnEdge { vertex, edge } => {
            named::<VertexKey>(vertex);
            named::<EdgeKey>(edge);
            true
        }
        CensusContact::EdgeFacePierce { .. } => false,
        CensusContact::EdgeEdgeCross { .. } => true,
        CensusContact::EdgeEdgeOverlap { .. } => true,
        CensusContact::EdgeFaceOverlap { .. } => true,
        // A face–face record of class `Tangent` backs it.
        CensusContact::FaceFaceTangent { finding } => {
            named::<ContactFinding>(finding);
            true
        }
        // The arm the stop was named at, and its payload has a name
        // now: a caller that reaches a conformal patch asks what the
        // finding CLAIMS and what verdict decided it, instead of
        // binding a value it cannot spell. Still undeclarable — the
        // arm reports a coincidence the census found, and this
        // function answers whether a declaration would certify it —
        // and the difference is that the answer is now readable.
        CensusContact::ConformalPatch { finding } => {
            named::<ContactFinding>(finding);
            named::<ContactPair>(finding.pair);
            false
        }
    }
}

/// `ValidationError::CensusUnsupported`'s and
/// `CensusLaneUnsupported`'s payload — what the refusing arm was
/// examining, and therefore whose recourse applies.
///
/// The two arms are two different repairs, which is the CUR3 test.
/// An `Entity` subject is one carrier outside the certifiable
/// inventory: simplify that carrier, or certify it through a supported
/// lane. A `FacePair` is a candidate CONTACT, so the recourse concerns
/// the pair: separate the two faces. A `CellOfPair` is one carrier
/// again, with the pair it was read for. Both payload types are on the
/// prelude, so the answer is read out whole rather than bound and
/// re-rendered.
///
/// The pair is UNORDERED as a subject, which a caller resolving a
/// refusal against its own records depends on. That half is NOT
/// pinned here and the reason is the same stop every key row on this
/// list hits: distinguishing `(a, b)` from `(b, a)` needs two
/// distinct `FaceKey`s, and nothing on the curated lists mints one —
/// `topo`'s own suites own that pin. What this signature pins is the
/// discriminant, which is what a curated list owes.
fn census_subject_is_matchable(subject: CensusSubject) -> (&'static str, Option<EntityId>) {
    match subject {
        CensusSubject::Entity(what) => {
            named::<EntityId>(what);
            ("entity", Some(what))
        }
        CensusSubject::CellOfPair { cell, a, b } => {
            named::<EntityId>(a);
            named::<EntityId>(b);
            ("cell_of_pair", Some(cell))
        }
        CensusSubject::FacePair(a, b) => {
            named::<FaceKey>(a);
            named::<FaceKey>(b);
            ("face_pair", None)
        }
    }
}

/// `ValidationError::StaleContactDeclaration`'s and `RingMeetsOuter`'s
/// payloads — which record to withdraw, and how the ring meets the
/// loop it should not be touching.
///
/// The `ring` argument is the third key type `RingMeetsOuter` names,
/// beside the `FaceKey` and the `RingContact`: a caller matching that
/// arm binds all three, and this signature is the pin that all three
/// are spellable from the prelude in one import.
fn stale_declaration_and_ring_contact_are_matchable(
    declaration: StaleDeclaration,
    ring: LoopKey,
    contact: RingContact,
) -> (&'static str, &'static str) {
    named::<LoopKey>(ring);
    let stale = match declaration {
        StaleDeclaration::VertexVertex { a, b } => {
            named::<VertexKey>(a);
            named::<VertexKey>(b);
            "vertex_vertex"
        }
        StaleDeclaration::VertexOnFace { .. } => "vertex_on_face",
        StaleDeclaration::VertexOnEdge { vertex, edge } => {
            named::<VertexKey>(vertex);
            named::<EdgeKey>(edge);
            "vertex_on_edge"
        }
        StaleDeclaration::EdgeEdge { a, b } => {
            named::<EdgeKey>(a);
            named::<EdgeKey>(b);
            "edge_edge"
        }
        StaleDeclaration::EdgeFace { edge, face } => {
            named::<EdgeKey>(edge);
            named::<FaceKey>(face);
            "edge_face"
        }
        StaleDeclaration::Patch { .. } => "patch",
    };
    let ring = match contact {
        RingContact::Vertex { .. } => "vertex",
        RingContact::VertexOnEdge { .. } => "vertex_on_edge",
        RingContact::Edge { .. } => "edge",
        RingContact::OuterVertexOnEdge { .. } => "outer_vertex_on_edge",
        RingContact::EdgesMeet { .. } => "edges_meet",
    };
    (stale, ring)
}

/// The profile refusals' payloads — what `ProfileError`,
/// `CornerReason` and `PathError` say beyond their arm names.
///
/// `EscalationSite` is where the rung under it shows: two of its three
/// arms hand back a `SegmentRef`, and reading the site's loop and
/// segment indices is the whole point of binding one.
fn profile_payloads_are_matchable(
    contact: ContactKind,
    site: EscalationSite,
    leg: FilletLeg,
    carrier: FilletLegCarrier,
    reason: NoCornerReason,
) -> (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
) {
    let contact = match contact {
        ContactKind::Crossing => "crossing",
        ContactKind::Touch => "touch",
        ContactKind::Overlap => "overlap",
    };
    let site = match site {
        EscalationSite::Segment(at) => {
            named::<usize>(at.loop_index);
            named::<usize>(at.segment_index);
            "segment"
        }
        EscalationSite::SegmentPair(first, second) => {
            named::<SegmentRef>(first);
            named::<SegmentRef>(second);
            "segment_pair"
        }
        EscalationSite::Loop { loop_index } => {
            named::<usize>(loop_index);
            "loop"
        }
    };
    let leg = match leg {
        FilletLeg::Incoming => "incoming",
        FilletLeg::Outgoing => "outgoing",
    };
    // The arc arm carries the two numbers that decide how the setback
    // beside it is read; the line arm carries none.
    let carrier = match carrier {
        FilletLegCarrier::Line => "line",
        FilletLegCarrier::Arc {
            radius,
            angular_margin,
        } => {
            named::<pncad::geom_core::Told>(radius);
            named::<pncad::geom_core::Told>(angular_margin);
            "arc"
        }
    };
    let reason = match reason {
        NoCornerReason::OffsetCarriersDisjoint => "offset_carriers_disjoint",
        NoCornerReason::NoCornerSideCandidate => "no_corner_side_candidate",
    };
    (contact, site, leg, carrier, reason)
}

/// The carried payload vocabularies, matched through the prelude
/// alone.
///
/// WHAT THIS DOES NOT PIN, stated rather than implied: none of these
/// refusals is CONSTRUCTED from a façade door here. Reaching a real
/// `UnbuiltEnd` needs a body with an out-of-scope trihedron,
/// and reaching a real `UnrecordedContact` needs a census finding;
/// both belong to the kernel suites that already own them. What is
/// pinned is the CURATION property and only that — the values are
/// built by hand, and every one of them is built with a bare prelude
/// name, which is the whole claim.
#[test]
fn carried_refusal_payloads_are_matchable_through_the_prelude() {
    assert_eq!(
        unbuilt_end_is_matchable(UnbuiltEnd::Seam {
            vertex: VertexKey::default()
        }),
        "seam"
    );
    assert_eq!(
        unbuilt_end_is_matchable(UnbuiltEnd::RunOut {
            vertex: VertexKey::default(),
            unrequested: EdgeKey::default(),
            odd: Some(OddEdge {
                edge: EdgeKey::default(),
                convexity: Convexity::Concave,
            }),
        }),
        "run_out"
    );

    assert_eq!(
        blend_site_and_convexity_are_matchable(BlendSite::Chain, Convexity::Convex),
        ("chain", true)
    );
    assert_eq!(
        blend_site_and_convexity_are_matchable(
            BlendSite::Joint {
                vertex: VertexKey::default()
            },
            Convexity::Concave
        ),
        ("joint", false)
    );
    assert_eq!(
        blend_decision_is_matchable(BlendDecision::CornerIndependence),
        "corner_independence"
    );
    assert_eq!(breach_is_matchable(Breach::Unwalked), "unwalked");
    let band = Band::new(1e-9, 1e-6).expect("a band");
    assert_eq!(
        blend_size_refusal_is_matchable(&BlendSizeRefusal::Size(
            pncad::geom_core::Size::given(0.0).expect_err("zero is no size")
        )),
        "no_size"
    );
    assert_eq!(
        blend_size_refusal_is_matchable(&BlendSizeRefusal::Band(ClassifiedMargin {
            predicate: BlendDecision::Size.erased(),
            reading: MarginDiag::value(1e-12),
            band,
            sign: Sign::Zero,
        })),
        "under_the_band"
    );
    assert_eq!(
        pair_miss_and_knife_refusal_are_matchable(
            PairMiss::NotCoaxial(ClassifiedMargin {
                predicate: BlendDecision::SupportCoaxiality.erased(),
                reading: MarginDiag::value(1e-3),
                band,
                sign: Sign::Positive,
            }),
            KnifeRefusal::NoRoom { radius: 0.5 },
        ),
        ("positive", 0.5)
    );
    assert_eq!(
        pair_miss_and_knife_refusal_are_matchable(
            PairMiss::Kinds,
            KnifeRefusal::NoRoom { radius: 0.5 }
        )
        .0,
        "kinds"
    );

    assert_eq!(
        ungrown_why_is_matchable(&UngrownWhy::Folds {
            margin: ClassifiedMargin {
                predicate: BlendDecision::SpineRegularity.erased(),
                reading: MarginDiag::value(-1e-3),
                band,
                sign: Sign::Negative,
            },
        }),
        "folds"
    );

    // Declarable vs categorically undeclarable, off the same refusal.
    assert!(census_contact_is_matchable(
        CensusContact::EdgeEdgeOverlap {
            a: EdgeKey::default(),
            b: EdgeKey::default(),
        }
    ));
    assert!(!census_contact_is_matchable(
        CensusContact::EdgeFacePierce {
            edge: EdgeKey::default(),
            face: FaceKey::default(),
        }
    ));

    // The two entity sums, matched by bare prelude name — the rung
    // `ReadbackError::Dangling` and three `BlendError` arms sit on.
    assert_eq!(
        entity_and_geometry_sites_are_matchable(
            EntityId::Loop(LoopKey::default()),
            GeomRef::Surface(Default::default()),
        ),
        ("loop", "surface")
    );

    // The escalation payload is reached by bare prelude name, and by
    // VALUE now that the rung below it is carried: the struct is
    // built from prelude names alone and every field is read back,
    // the margin's own arm included.
    let band = Band::linear(Tol::witness()).expect("the witness tolerance forms a band");
    assert_eq!(
        escalation_is_readable(&Indeterminate {
            margin: MarginDiag::enclosure(-1e-9, 1e-9),
            band,
            predicate: pncad::geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        }),
        (
            band,
            pncad::geom_core::test_support::StandIn::Reading.erased(),
            "enclosure"
        )
    );
    assert_eq!(
        escalation_is_readable(&Indeterminate {
            margin: MarginDiag::enclosure(2e-9, 5e-9),
            band,
            predicate: pncad::geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: true,
        })
        .2,
        "sliver"
    );
    assert_eq!(
        escalation_is_readable(&Indeterminate {
            margin: MarginDiag::value(1e-12),
            band,
            predicate: pncad::geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        })
        .2,
        "value"
    );
    assert_eq!(
        escalation_is_readable(&Indeterminate {
            margin: MarginDiag::INVALID,
            band,
            predicate: pncad::geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        })
        .2,
        "invalid"
    );

    // What a census refusal is ABOUT, and the two recourses it
    // separates. Both payload types are prelude names, so the entity
    // arm's subject comes back whole rather than as a rendered
    // string.
    assert_eq!(
        census_subject_is_matchable(CensusSubject::Entity(EntityId::Face(FaceKey::default()))),
        ("entity", Some(EntityId::Face(FaceKey::default())))
    );
    let (face, edge) = (
        EntityId::Face(FaceKey::default()),
        EntityId::Edge(EdgeKey::default()),
    );
    assert_eq!(
        census_subject_is_matchable(CensusSubject::CellOfPair {
            cell: face,
            a: edge,
            b: face,
        }),
        ("cell_of_pair", Some(face))
    );
    assert_eq!(
        census_subject_is_matchable(CensusSubject::FacePair(
            FaceKey::default(),
            FaceKey::default()
        )),
        ("face_pair", None)
    );

    // The profile rung, by bare prelude name — and the pair this
    // closes: the fillet constructor's no-corner reason beside the
    // lattice door's, which was curated on its own.
    assert_eq!(
        profile_payloads_are_matchable(
            ContactKind::Overlap,
            EscalationSite::SegmentPair(
                SegmentRef {
                    loop_index: 0,
                    segment_index: 1,
                },
                SegmentRef {
                    loop_index: 0,
                    segment_index: 3,
                },
            ),
            FilletLeg::Outgoing,
            FilletLegCarrier::Arc {
                radius: pncad::geom_core::Told::computed(&2.0, pncad::geom_core::Dimension::Length),
                angular_margin: pncad::geom_core::Told::computed(
                    &-0.5,
                    pncad::geom_core::Dimension::Angle,
                ),
            },
            NoCornerReason::OffsetCarriersDisjoint,
        ),
        (
            "overlap",
            "segment_pair",
            "outgoing",
            "arc",
            "offset_carriers_disjoint"
        )
    );
    match PathNoCornerReason::<f64>::CarriersTangent {
        PathNoCornerReason::CarriersTangent | PathNoCornerReason::CarriersDoNotMeet => {}
        PathNoCornerReason::TurnWithinTolerance {
            turn:
                LeveredTurn {
                    lever_of: TurnLever::ShorterLeg | TurnLever::AnchorSeparation,
                    ..
                },
            ..
        } => {}
    }

    assert_eq!(
        stale_declaration_and_ring_contact_are_matchable(
            StaleDeclaration::Patch {
                face_a: FaceKey::default(),
                face_b: FaceKey::default(),
            },
            LoopKey::default(),
            RingContact::Edge {
                ring_edge: EdgeKey::default(),
                outer_edge: EdgeKey::default(),
            },
        ),
        ("patch", "edge")
    );
}

/// **A tube is minted AND built from prelude names alone.** The frame
/// witness made the tube doors take a type instead of three vectors,
/// and the facade's claim is that this costs a modeller no module hop:
/// `RigidMotion::from_axis_and_reference` takes the two RAW directions
/// a program actually holds - there is no `UnitVec3` step to import -
/// and `Band`, `Tol`, `Point3`, `Vec3`, `RigidMotion`, `TubeWindow` and
/// `tube_along_arc` are all bare prelude names. Nothing below reaches
/// through a module path, and adding one is the regression this row
/// catches.
#[test]
fn a_tube_is_minted_and_built_from_prelude_names_alone() {
    decisions! {
        /// What this program decides itself.
        enum TubeAsked {
            TubeAxis,
        }
    }
    let tol = Tol::witness();
    let frame = RigidMotion::from_axis_and_reference(
        p3::<f64>(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 3.0),
        Vec3::new(2.0, 0.0, 1.0),
        TubeAsked::TubeAxis,
        Band::linear(tol).expect("the witness tolerance forms a band"),
    )
    .expect("the spine axis has a direction and the reference radial is off it");
    // The axis is kept as the frame's `w` and the reference yields to
    // it: the raw `(0, 0, 3)` comes back as exactly the unit z axis,
    // and the raw reference's on-axis component is gone.
    let xyz = |v: Vec3<f64>| v.to_array();
    assert_eq!(xyz(frame.linear().c2), [0.0, 0.0, 1.0]);
    assert_eq!(xyz(frame.linear().c0), [1.0, 0.0, 0.0]);
    let major = 1.0;
    let minor = 0.25;
    let built =
        tube_along_arc(frame, major, TubeWindow::Full, minor, tol).expect("the tube builds");
    let props = mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(&built.body)),
            tol,
        )
        .expect("the measured body passes tier 3"),
        tol,
        pinned_resolution(tol),
    )
    .expect("mass properties");
    // Pappus: V = 2 pi^2 R r^2.
    let want = 2.0 * core::f64::consts::PI * core::f64::consts::PI * major * minor * minor;
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-6 * want,
        "the prelude-built torus has the closed-form volume: {} vs {want}",
        props.enclosure.volume
    );
}

/// The two type-erased entity sums, matched through the prelude —
/// what a dangling read-back reports its site as, and what three
/// `BlendError` arms name directly.
///
/// Both are matched EXHAUSTIVELY, which is what a curated list owes
/// about them: seven entity kinds and three geometry kinds, and a
/// caller branches on which. Four of the seven keys and all three
/// geometry keys are BOUND and never named here — they are the rung
/// this list stops at, one module hop away at `pncad::topo::…`, and
/// binding them without naming them is exactly what a consumer does.
fn entity_and_geometry_sites_are_matchable(
    site: EntityId,
    geometry: GeomRef,
) -> (&'static str, &'static str) {
    let what = match site {
        EntityId::Solid(_) => "solid",
        EntityId::Shell(_) => "shell",
        EntityId::Face(key) => {
            named::<FaceKey>(key);
            "face"
        }
        EntityId::Loop(key) => {
            named::<LoopKey>(key);
            "loop"
        }
        EntityId::HalfEdge(_) => "half_edge",
        EntityId::Edge(key) => {
            named::<EdgeKey>(key);
            "edge"
        }
        EntityId::Vertex(key) => {
            named::<VertexKey>(key);
            "vertex"
        }
    };
    let carrier = match geometry {
        GeomRef::Point(_) => "point",
        GeomRef::Curve(_) => "curve",
        GeomRef::Surface(_) => "surface",
    };
    (what, carrier)
}

/// The escalation payload, read through the prelude alone.
///
/// `Indeterminate` is a STRUCT, so what a curated list owes about it
/// is field access rather than a match: a caller holding an
/// `Escalated` arm out of any of the thirteen refusals that carry one
/// asks which band the margin was classified against, which predicate
/// could not decide, and what the classifier saw. `Band` and
/// `MarginDiag` are on the same list, which is what makes the whole
/// struct readable in one import.
///
/// The margin's kind is matched EXHAUSTIVELY, and the three words are
/// different next moves: a value landed in the band (tighten ε), an
/// enclosure straddles (subdivide) unless the classifier found it a
/// terminal sliver (subdividing cannot help), a poisoned margin was never a
/// validly posed question (neither helps). Reading which one it is is
/// not recovering the sign the classifier refused.
fn escalation_is_readable(
    escalation: &Indeterminate,
) -> (Band, pncad::geom_core::Predicate, &'static str) {
    let Indeterminate {
        margin,
        band,
        predicate,
        terminal_sliver,
    } = escalation;
    let seen = match margin.kind() {
        MarginKind::Value => "value",
        MarginKind::Enclosure if *terminal_sliver => "sliver",
        MarginKind::Enclosure => "enclosure",
        MarginKind::Invalid => "invalid",
    };
    (*band, *predicate, seen)
}

/// The picking refusal's own payload, matched through `crate::select`
/// — the list that carries it.
///
/// The import is the pin: `MeshPickError` is a `crate::select` name
/// and not a prelude one, so the claim is that the SELECT list carries
/// it, and dropping it from that list stops this file compiling even
/// though `pncad::editor_core` does not exist to reach it another way.
///
/// The match is exhaustive for the reason every tag map in this tree
/// is: an indexing invariant added kernel-side has to break a build
/// rather than quietly join the one already here under a single word.
#[test]
fn the_pick_index_refusal_is_matchable_through_the_select_list() {
    use pncad::select::MeshPickError;

    let site = |e: MeshPickError| match e {
        // The one arm, and its three numbers are the whole of what a
        // report about a corrupt mesh can act on: no arena key, by the
        // type's own contract.
        MeshPickError::PositionOutOfRange {
            patch,
            triangle,
            index,
        } => {
            named::<usize>(patch);
            named::<usize>(triangle);
            named::<u32>(index);
            (patch, triangle, index)
        }
    };
    assert_eq!(
        site(MeshPickError::PositionOutOfRange {
            patch: 2,
            triangle: 7,
            index: 41,
        }),
        (2, 7, 41)
    );
}

/// The resolution verdict's three payloads, matched through
/// `crate::select` — the list that carries them.
///
/// The two enums are matched arm by arm and exhaustively, which is
/// the whole claim: a consumer branches on WHICH failure it got, and
/// the seven words below are seven different repairs. `ResolutionFailure`
/// is the struct that pairs one of them with the offers, and it is
/// read by field for the same reason.
///
/// **What is bound and not named is the point of the stop.** The
/// diagnosis, the tombstone, the tie witness and the recipe-edit
/// reference are all reached here as `_` — a caller holds them and
/// cannot spell them, which is exactly what the curated list decided.
#[test]
fn the_resolution_payloads_are_matchable_through_the_select_list() {
    use pncad::document::NodeStanding;
    use pncad::select::{ResolutionFailure, ResolveError, ResolveIndeterminate};

    // The repair each failure asks for, which is why the four stay
    // four: rebind, refine among the candidates, re-site the reference
    // in a live read, or rebind onto a node that still exists.
    fn repair(failure: &ResolutionFailure) -> (&'static str, usize) {
        let word = match &failure.error {
            ResolveError::Vanished { name, .. } => {
                named::<&StableName>(name);
                "vanished"
            }
            ResolveError::Ambiguous { candidates, .. } => {
                named::<&Vec<StableName>>(candidates);
                "ambiguous"
            }
            ResolveError::ReadGone { .. } => "read_gone",
            ResolveError::NodeGone { .. } => "node_gone",
        };
        (word, failure.offers.len())
    }
    named::<fn(&ResolutionFailure) -> (&'static str, usize)>(repair);

    // ...and which node to look at, on the state where the NAME is
    // fine and the run is not.
    fn upstream(cause: ResolveIndeterminate) -> (&'static str, RecipeNodeId) {
        match cause.standing {
            NodeStanding::Failed { node } => ("target_failed", node),
            NodeStanding::Poisoned { through, .. } => ("target_poisoned", through),
            NodeStanding::Members { node } => ("target_members", node),
            NodeStanding::NotInDocument { node } | NodeStanding::NotAsked { node } => {
                ("target_not_evaluated", node)
            }
        }
    }
    assert_eq!(
        upstream(ResolveIndeterminate {
            standing: NodeStanding::Poisoned {
                node: RecipeNodeId::new(0, 7),
                through: RecipeNodeId::new(0, 4)
            }
        }),
        ("target_poisoned", RecipeNodeId::new(0, 4))
    );
}

// ---------------------------------------------------------------
// Runtime rows. The compile-level pins above are the real content;
// these keep the functions live (an unused private fn is a warning,
// and CI runs with `-D warnings`) and give the suite a green row.
// ---------------------------------------------------------------

#[test]
fn cross_crate_error_payloads_are_nameable_through_the_facade() {
    // The headline: a curved-Boolean refusal, constructed and matched
    // entirely through `pncad`.
    let refusal = BooleanError::CurvedBooleanUnsupported {
        operand: Operand::A,
        face: FaceKey::default(),
        kind: SurfaceKind::Torus,
    };
    assert_eq!(boolean_refusal_surface_kind(&refusal), Some("torus"));

    let split = pncad::topo::SplitReduceError::CurvedBooleanUnsupported {
        face: FaceKey::default(),
        kind: SurfaceKind::Cone,
    };
    assert_eq!(
        split_reduce_refusal_surface_kind(&split),
        Some(SurfaceKind::Cone)
    );

    // Keep the remaining pins referenced.
    named(mass_props_payload as fn(&MassPropsError));
    named(split_join_payload as fn(&pncad::topo::JoinError));
    named(section_payload as fn(&pncad::geom_brep::SectionError));
    named(skin_payload as fn(&pncad::sweep::SkinError));
    named(fit_payload as fn(&pncad::geom::FitError));
    named(node_error_payload as fn(&pncad::document::NodeErrorKind));
    named(seating_refusal_payload as fn(&pncad::select::SeatingRefusal));
    named(tessellate_payload as fn(&TessellateError));
    named(step_export_payload as fn(&StepExportError));
    named(step_import_payload as fn(&StepImportError));
    named(contain_payload as fn(&pncad::topo::boolean::ContainError));
    named(ellipse_payload as fn(&pncad::geom::EllipseInvalid));
    named(adoption_payload as fn(&pncad::step_import::AdoptionAttempt));
    mesh_validate_and_surface_projection_are_nameable();
}

/// The f64-first seam is exact: `from_f64` embeds without rounding,
/// so the façade constructors are pure renaming. A behavior change
/// here would be a defect, not a convenience.
#[test]
fn the_f64_seam_is_exact() {
    let p = p3::<f64>(0.1, -2.5, 1e-17);
    assert_eq!((p.x, p.y, p.z), (0.1, -2.5, 1e-17));
    let v = v3::<f64>(1.0 / 3.0, 0.0, f64::MIN_POSITIVE);
    assert_eq!((v.x, v.y, v.z), (1.0 / 3.0, 0.0, f64::MIN_POSITIVE));
    assert_eq!(real::<f64>(0.1), 0.1);
    let q = p2::<f64>(7.25, -0.0);
    assert_eq!((q.x, q.y), (7.25, -0.0));
}

/// The lattice-backed polygon door: what it accepts, what it refuses,
/// and that what it emits is the raw vertex table.
///
/// The refusals are the point of the door. A coordinate table minted
/// straight into a loop carries no junction, so a corner that is
/// tangent (or cusped) within the band is discovered a tier later, at
/// `validate`. Here it is discovered at the corner.
#[test]
fn the_polygon_door_authors_through_the_lattice() {
    let tol = Tol::witness();

    let square: ConstructedLoop<f64> =
        polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)], tol).expect("a square authors");
    assert_eq!(square.vertices().len(), 4);

    let triangle: ConstructedLoop<f64> =
        polygon(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)], tol).expect("a triangle authors");
    assert_eq!(triangle.vertices().len(), 3);

    // Three corners is the floor, and the arm says which count it
    // refused — every sub-three table takes the same door.
    for table in [&[(0.0, 0.0), (1.0, 0.0)][..], &[(0.0, 0.0)][..], &[][..]] {
        let given = table.len();
        match polygon::<f64>(table, tol) {
            Err(PathError::PolygonTooFewVertices { given: n }) => assert_eq!(n, given),
            other => panic!("{given} vertices must refuse as PolygonTooFewVertices: {other:?}"),
        }
    }

    // Three collinear points: the corner at (1, 0) departs along its
    // own incoming tangent, which the lattice classifies AT THE
    // CORNER. A raw vertex table would have accepted this and left it
    // for validate.
    match polygon::<f64>(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)], tol) {
        Err(PathError::JunctionTurnWithinTolerance { .. }) => {}
        other => panic!("a collinear corner must refuse as JunctionTurnWithinTolerance: {other:?}"),
    }
}

/// **The identity claim**: the door changes how a polygon is SAID, not
/// what it is. The emitted loop is the raw vertex table — every
/// authored point in order, every bulge zero, no constructed joints.
///
/// The claim is pinned against the table rather than against a call to
/// the raw minting door, because that door is unreachable from here by
/// construction: `RawLoop` is off the façade's presented surface
/// (`no_raw_loop_minting_door_is_nameable_through_the_facade`) and this
/// file may name no crate but `pncad` (the guard at the bottom). What
/// is asserted is what `RawLoop::polygon` mints for the same points —
/// its whole contract — read back through the façade's own readers.
#[test]
fn the_polygon_door_emits_the_raw_vertex_table() {
    let tol = Tol::witness();
    let table = [(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.5, 4.0), (0.0, 3.0)];
    let loop_: ConstructedLoop<f64> = polygon(&table, tol).expect("the outline authors");

    let want: Vec<Point2<f64>> = table.iter().map(|&(x, y)| p2(x, y)).collect();
    let got = loop_.vertices();
    assert_eq!(got.len(), want.len(), "one vertex per authored point");
    for (i, (g, pos)) in got.iter().zip(&want).enumerate() {
        assert_eq!((g.x, g.y), (pos.x, pos.y), "vertex {i}");
        assert_eq!(
            format!("{:?}", loop_.segments()[i].segment()),
            "Line",
            "segment {i}"
        );
    }
    assert!(
        loop_.constructed_joints().is_empty(),
        "a polygon constructs no tangent joint"
    );

    // And the same loop the hand-spelled chain emits: the door IS that
    // chain, not a second lowering of the same table.
    let chain: ConstructedLoop<f64> = start(p2(0.0, 0.0))
        .line_to(p2(2.0, 0.0), tol)
        .and_then(|t| t.line_to(p2(2.0, 3.0), tol))
        .and_then(|t| t.line_to(p2(0.5, 4.0), tol))
        .and_then(|t| t.line_to(p2(0.0, 3.0), tol))
        .and_then(|t| t.line_to(Start, tol))
        .expect("the hand-spelled chain authors")
        .loop_;
    let hand = chain.vertices();
    assert_eq!(hand.len(), got.len());
    for (i, (g, h)) in got.iter().zip(hand).enumerate() {
        assert_eq!((g.x, g.y), (h.x, h.y), "vertex {i}");
        assert_eq!(
            format!("{:?}", loop_.segments()[i]),
            format!("{:?}", chain.segments()[i]),
            "segment {i}"
        );
    }
    assert_eq!(chain.constructed_joints(), loop_.constructed_joints());
}

/// The validation ladder as the corpus actually walks it.
///
/// Tiers 1 and 2 run on every body. Tier 3 and tier 3′ are
/// **alternatives, not both**: a Boolean result validates as it is,
/// with the operation's own declared contacts (3′); everything else
/// goes through the plain geometric gate (3). An earlier version of
/// this test ran both unconditionally against empty `ContactRecords`,
/// which happens to pass on an all-planar box and misleads anyone who
/// copies it — on a curved body the census gate refuses with
/// `CensusUnsupported`. This mirrors the corpus's real conditional
/// instead.
fn ladder(body: &pncad::topo::Body<f64>, contacts: Option<&ContactRecords>) {
    validate(body).expect("tier 1: structural");
    validate_closed(body).expect("tier 2: closed solid");
    match contacts {
        // 3′ — the Boolean-result path, with the op's declarations.
        Some(declared) => {
            validate_pseudomanifold(body, declared, Tol::witness())
                .expect("tier 3': declared-contact");
        }
        // 3 — everything else.
        None => validate_geometric(body, Tol::witness()).expect("tier 3: geometric"),
    }
}

/// The whole authoring ladder through the prelude alone: author,
/// build, validate, measure, tessellate, export. If any rung needed a
/// second crate, this would not compile.
#[test]
fn the_authoring_ladder_runs_on_one_dependency() {
    let square: ClosedLoop<f64> = start(p2(0.0, 0.0))
        .line_to(p2(2.0, 0.0), Tol::witness())
        .and_then(|t| t.line_to(p2(2.0, 3.0), Tol::witness()))
        .and_then(|t| t.line_to(p2(0.0, 3.0), Tol::witness()))
        .and_then(|t| t.line_to(Start, Tol::witness()))
        .expect("the rectangle authors");
    let profile = validated(
        SketchPlane::<f64>::xy(),
        vec![square.into()],
        Tol::witness(),
    )
    .expect("profile validates");
    let built = extrude(
        &profile,
        Extrusion::straight(real(0.5), ExtrudeSide::Along),
        Tol::witness(),
    )
    .expect("extrude");

    // A primitive body: no declared contacts, so the tier-3 arm.
    ladder(&built.body, None);

    let finished = pncad::topo::finish(
        pncad::topo::Built::of(pncad::topo::Body::clone(&built.body)),
        Tol::witness(),
    )
    .expect("the measured body passes tier 3");
    let props = mass_properties(&finished, Tol::witness(), pinned_resolution(Tol::witness()))
        .expect("mass properties");
    assert!(
        (props.enclosure.volume - 3.0).abs() < 1e-12,
        "volume {}",
        props.enclosure.volume
    );

    let mesh = tessellate(&built.body, 0.05, Tol::witness()).expect("tessellate");
    assert!(!mesh.positions.is_empty());

    let mut stl_out: Vec<u8> = Vec::new();
    let bounds = read_bounds(&mesh).expect("each solid's mesh bounds a region");
    write_binary(&bounds, &BinaryOptions::default(), &mut stl_out).expect("stl");
    assert!(!stl_out.is_empty());

    let step = step_string(&finished, &StepOptions::default(), Tol::witness()).expect("step");
    assert!(step.starts_with("ISO-10303-21;"));
}

/// **A carried RESULT's discriminant, matched through the prelude —
/// and CONSTRUCTED here rather than fabricated.**
///
/// `revolve` is a prelude door and its answer is a `Revolved`, whose
/// `kind` is the ratified case split. The two arms are two disjoint
/// sets of handles rather than one shape with a label: a partial
/// revolution has wedge CAPS and both meridian chains, a full one has
/// no caps, one seam chain of wrap edges, and the wire flag. So
/// "which faces did my revolve make" is answered by this branch and
/// by no other, and every key type the arms carry is on the same
/// list.
///
/// Both arms are reached by calling the door, which makes this a
/// construction pin and not only a naming one.
#[test]
fn a_revolve_result_is_matchable_through_the_prelude() {
    // An off-axis rectangle, revolved about the sketch y axis: x is
    // the radius, so the profile never touches the axis and the full
    // case is the lamina one.
    let rect: ClosedLoop<f64> = start(p2(1.0, 0.0))
        .line_to(p2(2.0, 0.0), Tol::witness())
        .and_then(|t| t.line_to(p2(2.0, 1.0), Tol::witness()))
        .and_then(|t| t.line_to(p2(1.0, 1.0), Tol::witness()))
        .and_then(|t| t.line_to(Start, Tol::witness()))
        .expect("the rectangle authors");
    let profile = validated(SketchPlane::<f64>::xy(), vec![rect.into()], Tol::witness())
        .expect("profile validates");
    let axis = RevolveAxis {
        origin: p2(0.0, 0.0),
        dir: v2(0.0, 1.0),
    };

    let quarter = revolve(
        &profile,
        axis,
        Revolution::Partial(std::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .expect("a quarter revolution builds");
    assert_eq!(revolved_kind_is_matchable(&quarter.kind), "partial");

    let whole = revolve(&profile, axis, Revolution::Full, Tol::witness())
        .expect("a full revolution builds");
    assert_eq!(revolved_kind_is_matchable(&whole.kind), "full");
}

/// The case split, matched exhaustively with every field's type
/// spelled from the prelude — the pin that a caller can read the
/// handles out and not merely see which arm it got.
fn revolved_kind_is_matchable(kind: &RevolvedKind<f64>) -> &'static str {
    match kind {
        RevolvedKind::Partial {
            caps,
            start_meridians,
            end_meridians,
            ..
        } => {
            for cap in caps {
                named::<FaceKey>(cap.start);
                named::<FaceKey>(cap.end);
            }
            named::<&Vec<Vec<Option<EdgeKey>>>>(start_meridians);
            named::<&Vec<Vec<Option<EdgeKey>>>>(end_meridians);
            "partial"
        }
        RevolvedKind::Full { wire, meridians } => {
            named::<&Vec<bool>>(wire);
            named::<&Vec<Vec<Option<EdgeKey>>>>(meridians);
            "full"
        }
    }
}

/// **The import surface, on both sides of the call** — the refusal a
/// caller matches, and the options a caller fills.
///
/// `PromotedKind` is `RecognitionAmbiguous`'s discriminant: the arm
/// was matchable and the kind whose estimator declined was readable
/// only out of the message prose. What the `import_step` call pins is
/// that the door accepts options a prelude caller filled; the text is
/// not a STEP file and the refusal is the parser's.
#[test]
fn the_import_surface_is_matchable_and_fillable_through_the_prelude() {
    assert_eq!(
        recognition_ambiguity_is_matchable(&StepImportError::RecognitionAmbiguous {
            id: 104,
            surface: 105,
            kind: PromotedKind::Plane,
            margin: 1e-9,
        }),
        Some("plane")
    );
    assert_eq!(
        recognition_ambiguity_is_matchable(&StepImportError::RecognitionAmbiguous {
            id: 142,
            surface: 143,
            kind: PromotedKind::Cylinder,
            margin: 1e-9,
        }),
        Some("cylinder")
    );
    assert_eq!(
        recognition_ambiguity_is_matchable(&StepImportError::NothingToImport),
        None
    );

    let options = ImportOptions { eps_in: Some(1e-7) };
    assert!(matches!(
        import_step("not a step file", &options, Tol::witness()),
        Err(StepImportError::Syntax { .. })
    ));
}

/// Which analytic kind's estimator declined, read off the arm that
/// reports it — `None` on every other refusal.
///
/// The kinds are matched EXHAUSTIVELY, so a new one recognised
/// kernel-side stops this compiling rather than arriving under an
/// existing word. Their recourses differ, which is why the
/// discriminant is worth a curated name: a plane that will not
/// certify is a flatness question at ε_in, a cylinder that will not
/// is an ill-conditioned axis and wants more of the patch.
fn recognition_ambiguity_is_matchable(err: &StepImportError) -> Option<&'static str> {
    match err {
        StepImportError::RecognitionAmbiguous { kind, .. } => Some(match kind {
            PromotedKind::Plane => "plane",
            PromotedKind::Cylinder => "cylinder",
            PromotedKind::Cone => "cone",
            PromotedKind::Sphere => "sphere",
            PromotedKind::Torus => "torus",
        }),
        _ => None,
    }
}

/// **The import surface's SUCCESS half** — the answer a caller holds,
/// and the record it reads out of it.
///
/// The sibling above pins the two sides of the CALL. This pins the
/// return: `StepImport` and every type its `Solid` arm names are
/// spelled here from the prelude alone, so an answer a caller cannot
/// store in a field or return from a function fails to compile rather
/// than being noticed by a reader.
///
/// The body is a real import — the round-trip oracle's own text — so
/// `enclosure` is the gate's, not a fixture's, and the equality below
/// is the field's documented promise measured rather than repeated:
/// it is the SAME object the gate decided the +V invariant on, so a
/// reader that takes it instead of re-measuring gets the same four
/// fields bit for bit.
#[test]
fn the_import_answer_and_its_record_are_spellable_through_the_prelude() {
    let (doc, _, body_node) = box_doc("all");
    let ev = doors_evaluate(&doc);
    let text =
        pncad::export::step_for_node(&ev, body_node, &StepOptions::default(), Tol::witness())
            .expect("a body value exports");
    let imported: StepImport = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect("the export re-imports");

    let curve_promotions = imported.curve_promotions();
    // Every field of the arm, bound by name and typed from this list.
    let StepImport::Solid {
        body,
        eps_in,
        normalizations,
        instances,
        origins,
        coincidences,
        passed_over,
        findings,
    } = imported
    else {
        panic!("the box re-imports as a solid, not a wireframe");
    };
    named::<AtRestBody<f64>>(body.clone());
    named::<&Body<f64>>(&*body);
    let measured: pncad::topo::MassMeasurement<f64> = body
        .measure(pinned_resolution(Tol::witness()))
        .expect("a box measures through its certificate");
    named::<Stop>(measured.stop);
    let enclosure: MassProperties<f64> = measured.enclosure;
    named::<f64>(eps_in);
    named::<Vec<StructureNormalization>>(normalizations.clone());
    named::<Vec<CurvePromotion>>(curve_promotions.clone());
    named::<Vec<PlacedInstance>>(instances.clone());
    // What the file states and was not read: nothing, of the kernel's own
    // export.
    named::<Vec<PassedOver>>(passed_over.clone());
    let whys: Vec<PassedOverWhy> = passed_over.iter().map(|p| p.why).collect();
    assert_eq!(whys, []);
    named::<Vec<HeldBy>>(instances[0].within.clone());
    named::<pncad::step_import::CellOrigins>(origins.clone());
    // The touches between instances the gate recorded, and the rows
    // they cite: none, since one box touches nothing.
    let contacts = body.records();
    named::<ContactRecords>(contacts.clone());
    named::<Vec<pncad::document::coincidence::OwnRow>>(coincidences.clone());
    assert!(
        contacts.is_empty() && coincidences.is_empty(),
        "one box records no contact"
    );
    assert!(findings.is_empty(), "one box has no two solids");

    // "Not a second computation", as an equality rather than a claim.
    let again = mass_properties(&body, Tol::witness(), pinned_resolution(Tol::witness()))
        .expect("imported mass properties");
    assert_eq!(enclosure.volume.to_bits(), again.enclosure.volume.to_bits());
    assert_eq!(
        enclosure.surface_area.to_bits(),
        again.enclosure.surface_area.to_bits()
    );
    assert_eq!(
        enclosure.volume_pad.to_bits(),
        again.enclosure.volume_pad.to_bits()
    );
    assert_eq!(
        enclosure.area_pad.to_bits(),
        again.enclosure.area_pad.to_bits()
    );

    // The assembly record is kept whether or not the file states an
    // assembly, so a one-solid box still carries one.
    assert_eq!(instances.len(), 1, "one record per solid");
    for instance in &instances {
        named::<&usize>(&instance.index);
        named::<&u64>(&instance.solid);
        named::<&u64>(&instance.component);
        named::<&Option<u64>>(&instance.occurrence);
        named::<&Option<u64>>(&instance.relationship);
        named::<&Option<u64>>(&instance.transform);
        named::<&Option<pncad::geom_core::RigidMotion<f64>>>(&instance.placement);
    }
    for record in &normalizations {
        named::<&u64>(&record.face);
        named::<&str>(normalization_kind_is_readable(&record.kind));
        for census in [&record.file_census, &record.kernel_census] {
            named::<&FaceCensus>(census);
            named::<&usize>(&census.faces);
            named::<&usize>(&census.edges);
            named::<&usize>(&census.vertices);
        }
    }
    for promotion in &curve_promotions {
        named::<&u64>(&promotion.curve);
        named::<&f64>(&promotion.residual);
        named::<&str>(match promotion.kind {
            PromotedCurveKind::Circle => "circle",
            PromotedCurveKind::Line => "line",
        });
    }
}

/// Which normalization a record reports, matched EXHAUSTIVELY: a new
/// kind minted kernel-side stops this compiling rather than arriving
/// under one of these words.
///
/// `SurfacePromotion` carries the discriminant the refusal side
/// carries too, and it is read here through the same `PromotedKind`
/// — one type, two carriers, one vocabulary for the caller.
fn normalization_kind_is_readable(kind: &NormalizationKind) -> &'static str {
    match kind {
        NormalizationKind::EdgeFreeSphere => "edge_free_sphere",
        NormalizationKind::ChartSingularityVertex { found } => match found {
            SingularityFound::Interior => "chart_singularity_vertex_interior",
            SingularityFound::InsideEdge => "chart_singularity_vertex_inside_edge",
        },
        NormalizationKind::SeamlessPeriodicBand => "seamless_periodic_band",
        NormalizationKind::CollapsedSideMadeOne { moved_by } => {
            named::<&f64>(moved_by);
            "collapsed_side_made_one"
        }
        NormalizationKind::JoinedEdges => "joined_edges",
        NormalizationKind::MergedFaces => "merged_faces",
        NormalizationKind::EdgeSplitAtC0Knot => "edge_split_at_c0_knot",
        NormalizationKind::FaceSplitAtC0Knot => "face_split_at_c0_knot",
        NormalizationKind::PlacementSnappedToIdentity {
            transform,
            moved_by,
        } => {
            named::<&u64>(transform);
            named::<&f64>(moved_by);
            "placement_snapped_to_identity"
        }
        NormalizationKind::PlacementReadAsStated {
            transform,
            moved_by,
        } => {
            named::<&u64>(transform);
            named::<&f64>(moved_by);
            "placement_read_as_stated"
        }
        NormalizationKind::SurfacePromotion { to, residual } => {
            named::<&f64>(residual);
            match to {
                PromotedKind::Plane => "surface_promotion_plane",
                PromotedKind::Cylinder => "surface_promotion_cylinder",
                PromotedKind::Cone => "surface_promotion_cone",
                PromotedKind::Sphere => "surface_promotion_sphere",
                PromotedKind::Torus => "surface_promotion_torus",
            }
        }
        NormalizationKind::OneRecord {
            kept,
            joined,
            moved_by,
        } => {
            named::<&u64>(kept);
            named::<&u64>(joined);
            named::<&f64>(moved_by);
            "one_record"
        }
        NormalizationKind::Snapped {
            surface,
            relation,
            moved_by,
        } => {
            named::<&u64>(surface);
            named::<&f64>(moved_by);
            match relation {
                SnapRelation::Coaxial => "snapped_coaxial",
                SnapRelation::Tangent => "snapped_tangent",
                SnapRelation::AxisNormal => "snapped_axis_normal",
            }
        }
        NormalizationKind::VertexBuilt { moved_by } => {
            named::<&f64>(moved_by);
            "vertex_built"
        }
        NormalizationKind::CarrierBuilt { moved_by } => {
            named::<&f64>(moved_by);
            "carrier_built"
        }
        NormalizationKind::CurvePromoted { kind, residual } => {
            named::<&f64>(residual);
            match kind {
                PromotedCurveKind::Circle => "curve_promoted_circle",
                PromotedCurveKind::Line => "curve_promoted_line",
            }
        }
    }
}

/// The other arm of the ladder: a Boolean result carries its own
/// declared contacts and validates at tier 3′ with them. Also the
/// end-to-end proof that the Boolean vocabulary is prelude-complete.
#[test]
fn a_boolean_result_validates_at_tier_3_prime() {
    // An axis-aligned box [x0,x1]x[y0,y1]x[z0,z1].
    let slab = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
        let rect: ClosedLoop<f64> = start(p2(x.0, y.0))
            .line_to(p2(x.1, y.0), Tol::witness())
            .and_then(|t| t.line_to(p2(x.1, y.1), Tol::witness()))
            .and_then(|t| t.line_to(p2(x.0, y.1), Tol::witness()))
            .and_then(|t| t.line_to(Start, Tol::witness()))
            .expect("the slab rectangle authors");
        let plane = SketchPlane::from_frame(RigidMotion::axes_xy(p3::<f64>(0.0, 0.0, z.0)));
        let profile = validated(plane, vec![rect.into()], Tol::witness()).expect("slab profile");
        let body = extrude(
            &profile,
            Extrusion::straight(real(z.1 - z.0), ExtrudeSide::Along),
            Tol::witness(),
        )
        .expect("slab extrude");
        body.body
    };

    // The post is strictly interior in x and y and pokes out of the
    // base's top, so the two bodies genuinely interpenetrate and NO
    // pair of faces is coincident: this test wants the plain seamed
    // path, not a glued contact.
    let base = slab((0.0, 3.0), (0.0, 2.0), (0.0, 1.0)); // 6.0
    let post = slab((0.5, 1.5), (0.5, 1.5), (0.5, 2.0)); // 1.5, of which 0.5 is inside

    let BooleanResult::Body(result) = union(&base, &post, Tol::witness()).expect("union") else {
        panic!("the two bodies interpenetrate — the union is a real body");
    };

    // The tier-3′ arm, with the operation's OWN contacts — not an
    // empty set. This is what makes 3′ meaningful.
    ladder(&result.body, Some(result.contacts()));

    let props = mass_properties(
        &result.body,
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties");
    assert!(
        (props.enclosure.volume - 7.0).abs() < 1e-12,
        "6.0 + 1.5 - 0.5 overlap = 7.0, got {}",
        props.enclosure.volume
    );
}

// ---------------------------------------------------------------
// The mechanical pin for the closure property (see the module docs
// for why the manifest is NOT the mechanism).
// ---------------------------------------------------------------

/// Reads this file's own source and fails if it reaches a kernel
/// crate by any route other than a `pncad::` path.
///
/// Two checks, because there are two ways to name a crate: a `use`
/// statement (`use topo as _;` — the exact form that falsified the
/// previous claim, and which has no path separator for a path scan to
/// catch), and an inline qualified path (a bare kernel crate name
/// followed by a path separator). The guard is a plain
/// text scan, deliberately: a parser would be more precise and far
/// more machinery than a one-file invariant deserves, and a text scan
/// errs toward false ALARM rather than false confidence — the safe
/// direction for a guard whose whole job is to not overpromise.
/// Comments are blanked so the guard judges CODE, not prose — the docs
/// above quote the original leak by its real name on purpose, and
/// documentation naming a thing is not code reaching for it.
///
/// **Two views, and the difference decides two different questions.**
/// [`code_and_literals`] keeps string literals, which is what the
/// kernel-path scan wants: a needle spelled contiguously in a literal
/// here is indistinguishable from one spelled in code, and reading it
/// as a violation errs toward false ALARM — the safe direction for a
/// guard, and the reason the selftests below assemble their kernel
/// names at runtime. [`code_only`] blanks literals too, which is what
/// the `use`-root scan wants: a `use` inside a literal is a snippet a
/// selftest built, not an import this file makes, and reading it as
/// one errs toward false CONFIDENCE about a root the file never
/// names.
#[test]
fn this_file_reaches_the_kernel_only_through_pncad() {
    const FACADE: &str = "pncad";
    let text = include_str!("all.rs");
    let code = code_only(text);
    let src = code_and_literals(text);
    let src: &str = &src;
    // The re-exported crates, plus the one deliberately left interior.
    const KERNEL: [&str; 12] = [
        "bvh",
        "editor_core",
        "geom",
        "geom_brep",
        "geom_core",
        "mesh",
        "profile",
        "step_export",
        "step_import",
        "stl",
        "sweep",
        "topo",
    ];

    let mut violations: Vec<String> = Vec::new();

    // Check 1: every `use` STATEMENT's root is the façade, the
    // standard library, or the shared source reader — the one
    // non-façade root this file names, and no kernel crate. Read as
    // statements over the literal-blanked view: see
    // [`use_statement_roots`] for both halves of why.
    for (n, root) in use_statement_roots(&code) {
        if !matches!(
            root.as_str(),
            "pncad" | "std" | "core" | "alloc" | "test_utils"
        ) {
            violations.push(format!("line {n}: `use {root}` — not the façade"));
        }
    }

    // Check 2: no kernel crate name appears as a path root except
    // immediately behind the façade's own prefix.
    let facade_prefix = format!("{FACADE}::");
    for name in KERNEL {
        let needle = format!("{name}::");
        let mut from = 0usize;
        while let Some(off) = src[from..].find(&needle) {
            let at = from + off;
            from = at + needle.len();
            let before = &src[..at];
            // Not a path root if it is the tail of a longer identifier
            // (e.g. `..._mesh::`), and fine if the façade introduces it.
            let is_root = !before
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || c == '_');
            if is_root && !before.ends_with(&facade_prefix) {
                let line = before.matches('\n').count() + 1;
                violations.push(format!("line {line}: `{name}` named outside the façade"));
            }
        }
    }

    // The third route. The needle is assembled at runtime rather than
    // written as one literal, because this file scans ITSELF: a
    // contiguous literal would be its own first match. (The guard
    // caught exactly that on its first run — a fair sign it works.)
    let extern_decl = ["extern", "crate"].join(" ");
    assert!(
        !src.contains(&extern_decl),
        "an `extern` declaration bypasses both checks above"
    );

    assert!(
        violations.is_empty(),
        "this file must reach the kernel only through `{FACADE}::` — found {} violation(s):\n  {}",
        violations.len(),
        violations.join("\n  ")
    );
}

/// The 1-based line the byte offset `at` falls on in `code`.
fn line_of(code: &str, at: usize) -> usize {
    code[..at].matches('\n').count() + 1
}

/// Every `use` STATEMENT in a blanked view: the line it opens on, and
/// the crate root it names.
///
/// **Statements, not lines**, for [`pub_use_statements`]'s reason one
/// keyword over: a `use` whose root sits on a continuation line is not
/// a `use` a line-local reader sees at all, and the root is the whole
/// subject of the check that reads this.
///
/// **The view must be [`code_only`]**, and that is the second half.
/// The needle is `use `, which this file spells inside string literals
/// — the reader selftests build synthetic import snippets — so a
/// literal-keeping view reads a snippet's root as this file's own and
/// reports a violation the file never committed. Blanking literals is
/// what makes the reader's own fixtures invisible to it.
///
/// A `use` is a statement opener only where nothing but whitespace,
/// the end of the previous statement, a block boundary or a visibility
/// stands before it — so `pub use` is one and a `use` inside a path is
/// not.
fn use_statement_roots(code: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(off) = code[from..].find("use") {
        let at = from + off;
        from = at + "use".len();
        // A whole word, not the tail of `reuse` and not the head of
        // `used`.
        let word = code[..at]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'))
            && code[from..]
                .chars()
                .next()
                .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let opener = {
            let before = code[..at].trim_end();
            before.is_empty()
                || before.ends_with(';')
                || before.ends_with('{')
                || before.ends_with('}')
                || before.ends_with("pub")
                || before.ends_with(')')
        };
        if !(word && opener) {
            continue;
        }
        let root: String = code[from..]
            .trim_start()
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        out.push((line_of(code, at), root));
    }
    out
}

/// Every `pub use` STATEMENT in already-comment-stripped `code`: the
/// line the statement opens on, and its text from `pub use` through
/// its terminating `;` with every run of whitespace collapsed to one
/// space.
///
/// **Statements, not lines, is the whole point.** The façade's
/// dominant idiom is the multi-line brace list — `pub use
/// editor_core::{` on one line and the names on the next — so a name
/// matched against a LINE is invisible whenever it is added inside an
/// existing list, which is the cheapest spelling of the regressions
/// the guards below forbid. The accumulation is [`module_pub_use_names`]'s,
/// which has always read statements.
///
/// A `pub use` whose `;` never arrives is dropped rather than guessed
/// at, and a `pub use` inside a string literal is read as one: this
/// errs toward false ALARM, the safe direction for a guard.
fn pub_use_statements(code: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(off) = code[from..].find("pub use") {
        let at = from + off;
        let Some(end) = code[at..].find(';') else {
            break;
        };
        let text = code[at..=at + end]
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        out.push((line_of(code, at), text));
        from = at + end + 1;
    }
    out
}

/// `code` with every whitespace character removed, and the byte offset
/// in `code` each surviving byte came from — so a match in the
/// squashed view is still reportable at the line it starts on.
///
/// A pattern matched here is whitespace-insensitive across LINE BREAKS
/// as well as spaces, which is what makes `ProfileLoop::new(`,
/// `ProfileLoop :: new (` and a call whose `::new(` wrapped to the
/// next line one pattern.
fn squashed_with_offsets(code: &str) -> (String, Vec<usize>) {
    let mut text = String::with_capacity(code.len());
    let mut offsets = Vec::with_capacity(code.len());
    for (at, c) in code.char_indices() {
        if c.is_whitespace() {
            continue;
        }
        text.push(c);
        for _ in 0..c.len_utf8() {
            offsets.push(at);
        }
    }
    (text, offsets)
}

// ---------------------------------------------------------------
// LB13: the document layer's boundary, guarded.
// ---------------------------------------------------------------

/// Every file of the façade's own source, name and text. The
/// source-scanning guards below all read this one list;
/// `the_boundary_guard_scans_every_facade_source_file` pins it
/// against the directory, so a new module cannot arrive unguarded.
const FACADE_SOURCES: [(&str, &str); 15] = [
    ("lib.rs", include_str!("../src/lib.rs")),
    ("analysis.rs", include_str!("../src/analysis.rs")),
    ("prelude.rs", include_str!("../src/prelude.rs")),
    ("profile.rs", include_str!("../src/profile.rs")),
    ("select.rs", include_str!("../src/select.rs")),
    ("thread.rs", include_str!("../src/thread.rs")),
    ("document.rs", include_str!("../src/document.rs")),
    ("authoring.rs", include_str!("../src/authoring.rs")),
    ("export.rs", include_str!("../src/export.rs")),
    ("guide.rs", include_str!("../src/guide.rs")),
    ("pattern.rs", include_str!("../src/pattern.rs")),
    ("tolerance.rs", include_str!("../src/tolerance.rs")),
    ("topo.rs", include_str!("../src/topo.rs")),
    ("trace.rs", include_str!("../src/trace.rs")),
    ("workspace.rs", include_str!("../src/workspace.rs")),
];

/// **No arena key is nameable through the façade's document-layer
/// surface** — the LB13 boundary, enforced rather than asserted in a
/// report.
///
/// This source-text scan IS the enforcement, and is the permanent
/// mechanism rather than a stand-in for one. It is built on the U1
/// self-scanning pattern one file wider, and it is aimed at the exact
/// regression LB13 forbids, not at a vague resemblance to it:
///
/// 1. `pub use editor_core;` — the whole-crate re-export whose removal
///    IS LB13(a). Re-adding it makes `pncad::editor_core::EntityRef`
///    nameable again, and nothing else in the tree would notice.
/// 2. Any `pub use` in `pncad`'s own source that names `EntityRef`,
///    `EntityKey`, or `Entry` — the LIB-U5 seal, kept sealed.
///
/// **It reads `pub use` STATEMENTS, not lines** — the accumulation is
/// [`pub_use_statements`]. The façade's dominant idiom is the
/// multi-line brace list, so the cheapest spelling of regression 2 is
/// a key added inside an existing list, where the name lands on a
/// continuation line and never shares a line with the `pub use`. That
/// name is inside the statement this guard matches; the line it
/// reports is the one the statement opens on.
///
/// **The two limits, and why they are acceptable** — stated so the
/// next reader neither over-trusts this scan nor re-derives the
/// argument for replacing it. A key type re-exported under an `as`
/// alias, and a key reachable as a public field, associated type or
/// return type of a type this list does allow, are both invisible to
/// a scan of `pub use` text. Reading the compiler's own view of the
/// API — a rustdoc-JSON pass — is what reaches them, and it is not
/// worth its price: a second, date-pinned nightly toolchain in a
/// repository whose determinism argument opens with a pinned
/// compiler, and an explicitly unstable schema carrying claims that
/// are NEGATIVE — no key is nameable — where a format that moved
/// reads green rather than red.
///
/// The deciding argument is reachability by an ordinary edit, not the
/// absence of instances; a guard that never fires is a guard working.
/// Each regression above is one line someone could plausibly write.
/// Exposing a key through an alias or a public field takes a
/// coordinated edit in two crates, and its second half already reds
/// `scripts/gates/facade-carries-every-root-export.sh`: an aliased
/// root export is a name that gate finds uncarried, and every
/// `editor-core` type that names a key in a public signature is
/// interior, off `editor-core`'s root. Neither class has a live
/// instance — the façade's sources and `editor-core`'s root contain
/// no `as`-aliased `pub use` at all — and that is the weaker half of
/// the reason, not the whole of it.
#[test]
fn no_arena_key_is_nameable_through_the_facade_document_surface() {
    // Every file of the façade's own source. A new module added here
    // without being listed is caught by the companion test below.
    // Assembled at runtime: this file is itself scanned by the U1
    // guard, and a contiguous literal would be its own first match.
    let module_reexport = ["pub use editor", "core;"].join("_");
    let keys = ["EntityRef", "EntityKey", "Entry"];

    let mut violations: Vec<String> = Vec::new();
    for (name, src) in FACADE_SOURCES {
        let code = code_and_literals(src);
        for (n, stmt) in pub_use_statements(&code) {
            if stmt.contains(&module_reexport) {
                violations.push(format!(
                    "{name}:{n}: the whole-crate `editor_core` re-export is back — \
                     it makes arena keys nameable again (LB13)"
                ));
            }
            for k in keys {
                // Word-boundary check: `EntityKind` must not trip on
                // the `EntityKey` needle.
                let mut from = 0usize;
                while let Some(off) = stmt[from..].find(k) {
                    let at = from + off;
                    from = at + k.len();
                    let after_ok = !stmt[from..]
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_');
                    let before_ok = !stmt[..at]
                        .chars()
                        .next_back()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_');
                    if before_ok && after_ok {
                        violations.push(format!(
                            "{name}:{n}: `pub use` names the arena key `{k}` (LIB-U5 seal)"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "the document layer must expose only its curated surface — found {} violation(s):\n  {}",
        violations.len(),
        violations.join("\n  ")
    );
}

/// **No raw loop-minting door is nameable through the façade** — Ev's
/// ruling on #413 (LIB-RETTAIL), enforced rather than asserted in a
/// report.
///
/// Same statement-based mechanism as the LB13 guard above — and
/// statement-based for the same reason, a multi-line brace list being
/// where a name is cheapest to add — permanent for the same reasons
/// and carrying the same two limits: an `as`-aliased
/// re-export, and a name reachable as a public field, associated type
/// or return type of an allowed type. Neither has a live instance,
/// and neither is reachable by an ordinary edit the way the
/// regressions below are — the full argument is on the LB13 guard and
/// is not repeated here. Aimed, likewise, at the exact regression the
/// ruling forbids:
///
/// 1. `pub use profile;` — the whole-crate re-export whose removal IS
///    the demotion. Re-adding it makes `pncad::profile::RawLoop`
///    importable, and with it `ProfileLoop::polygon`, one hop from the
///    prelude.
/// 2. Any `pub use` in `pncad`'s own source that names `RawLoop`.
/// 3. Any construction call — `ProfileLoop::new` / `ProfileLoop::polygon`
///    / `bulge_loop` — written in façade source (comments excluded), which would mean
///    the façade itself still authors through the retired tier. This
///    one is matched on the source with ALL whitespace removed, so a
///    call broken across lines is the same pattern as a call written
///    on one.
/// 4. Any `ProfileLoop` STRUCT LITERAL in façade
///    source. This row's declared blind spot until the seal landed:
///    the fields were public, so a literal type-checked wherever the
///    type was nameable, and the type must stay nameable. The fields
///    are private now and the compiler refuses a literal out of crate
///    (E0451, pinned by a `compile_fail` doctest on `ProfileLoop`), so
///    this pattern is belt-and-braces — a façade module that ever
///    reached for one would be reaching for a construction route that
///    is no longer supposed to exist at all.
///
/// The guard is about the AUTHORING TIER — the named, documented,
/// prelude-carried way to mint a loop from a coordinate table. The seal
/// is what makes that tier the only one; the two are complementary, and
/// neither alone is the claim.
#[test]
fn no_raw_loop_minting_door_is_nameable_through_the_facade() {
    // Assembled at runtime for the same reason as the LB13 guard's: this
    // file is scanned by the U1 guard, and a contiguous literal would be
    // its own first match.
    let module_reexport = ["pub use ", "profile;"].concat();
    let minting = [
        ["ProfileLoop::", "new("].concat(),
        ["ProfileLoop::", "polygon("].concat(),
        ["ProfileLoop", "{"].concat(),
        ["bulge_", "loop("].concat(),
    ];

    let mut violations: Vec<String> = Vec::new();
    for (name, src) in FACADE_SOURCES {
        let code = code_and_literals(src);
        for (n, stmt) in pub_use_statements(&code) {
            if stmt.contains(&module_reexport) {
                violations.push(format!(
                    "{name}:{n}: the whole-crate `profile` re-export is back — it makes \
                     the RawLoop minting doors nameable again (#413)"
                ));
            }
            if stmt.contains("RawLoop") {
                violations.push(format!(
                    "{name}:{n}: `pub use` names the raw minting trait `RawLoop` (#413)"
                ));
            }
        }
        // Matched against the source with ALL whitespace removed, so
        // `ProfileLoop{`, `ProfileLoop  {`, `ProfileLoop::new (` and a
        // call whose `::new(` wrapped to the next line are one pattern
        // to this guard.
        let (squashed, offsets) = squashed_with_offsets(&code);
        for m in &minting {
            let mut from = 0usize;
            while let Some(off) = squashed[from..].find(m.as_str()) {
                let at = from + off;
                from = at + m.len();
                violations.push(format!(
                    "{name}:{}: the façade authors through `{m}` — the retired raw tier",
                    line_of(&code, offsets[at])
                ));
            }
        }
    }
    assert!(
        violations.is_empty(),
        "raw loop construction must not be presented surface — found {} violation(s):\n  {}",
        violations.len(),
        violations.join("\n  ")
    );
}

/// **The two readers the guards above are built on, on the shape they
/// exist for**: a `pub use` whose names are on continuation lines, and
/// a construction call broken across them. Both are matched here, and
/// both report the line their statement OPENS on.
#[test]
fn the_boundary_readers_read_across_line_breaks() {
    // Assembled at runtime for the same reason the guards' needles
    // are: this file is scanned by the U1 guard, and a contiguous
    // kernel path here would be its own first match.
    let layer = ["editor", "core"].join("_");
    let list = format!("// prose about it\npub use {layer}::{{\n    Doc,\n    EntityRef,\n}};\n");
    let code = code_and_literals(&list);
    let stmts = pub_use_statements(&code);
    assert_eq!(
        stmts.len(),
        1,
        "one statement, whatever its line count: {stmts:?}"
    );
    assert_eq!(stmts[0].0, 2, "reported at the line the statement opens on");
    assert!(
        stmts[0].1.contains("EntityRef"),
        "a name on a continuation line is inside the statement: {}",
        stmts[0].1
    );

    let wrapped = "fn f() {\n    let _ = ProfileLoop\n        ::polygon(v);\n}\n";
    let (squashed, offsets) = squashed_with_offsets(wrapped);
    let needle = ["ProfileLoop::", "polygon("].concat();
    let at = squashed
        .find(&needle)
        .expect("a call broken across lines is one pattern in the squashed view");
    assert_eq!(
        line_of(wrapped, offsets[at]),
        2,
        "reported at the line the call opens on"
    );
}

/// The guard above scans a FIXED file list; a new façade module that
/// is not listed would be unguarded. This pins the list against the
/// directory.
#[test]
fn the_boundary_guard_scans_every_facade_source_file() {
    let mut on_disk: Vec<String> = std::fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src"))
        .expect("the facade's src directory")
        .map(|e| {
            e.expect("a dir entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|n| n.ends_with(".rs"))
        .collect();
    on_disk.sort();
    let mut listed: Vec<String> = FACADE_SOURCES
        .iter()
        .map(|(name, _)| (*name).to_string())
        .collect();
    listed.sort();
    assert_eq!(
        on_disk, listed,
        "a facade source file is missing from the LB13 boundary guard's scan list"
    );
}

// ---------------------------------------------------------------
// LIB-DOORS: the curated persist doors (F1), the export door (F2),
// the result vocabulary (F3/F4), and Expr's own refusal type (F5).
// ---------------------------------------------------------------

/// The F4 set is nameable through the façade (compile-level pins,
/// same style as the payload pins above).
fn lib_doors_vocabulary_is_nameable() {
    named::<Option<pncad::document::Applied<pncad::document::ProfileProgram>>>(None);
    named::<Option<pncad::document::EditRecord>>(None);
    named::<Option<pncad::document::NodeValue<f64>>>(None);
    named::<Option<pncad::document::Stand<'static, f64>>>(None);
    named::<Option<pncad::document::Halted>>(None);
    named::<Option<pncad::document::Owed>>(None);
    named::<Option<pncad::document::NotStanding>>(None);
    named::<Option<pncad::document::Underway<f64>>>(None);
    named::<Option<pncad::document::PersistError>>(None);
    named::<Option<pncad::document::NonFiniteSite>>(None);
    named::<Option<pncad::document::SnapshotError>>(None);
    named::<Option<pncad::document::DimensionError>>(None);
    named::<Option<pncad::export::ExportError>>(None);
}

// The box-document fixture and the literal pair under it. The text
// between the two markers is spelled identically in
// `crates/pncad-py/src/tests.rs`, whose tests cannot reach this
// file's and vice versa; `box_document_fixture_twins_agree` in
// `crates/pncad/tests/all.rs` fails on any drift, so edit both copies together.
// BEGIN box-document fixture twin
/// A length literal, in canonical metres, through the façade.
fn len(metres: f64) -> pncad::document::Formula {
    use pncad::document::{Dimension, Formula};
    Formula::literal(metres, Dimension::Length).expect("a finite length")
}

/// A square profile-program node, `[0,s]²` on its own plane.
fn square(s: f64) -> pncad::document::AuthoredNode {
    use pncad::document::{LoopProgram, Node, ProfileProgram, ProgramStep, ProgramTarget};
    Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start([len(0.0), len(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([len(s), len(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(s), len(s)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(s)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// Apply an edit the doors admit.
fn applied(
    doc: &pncad::document::ProfileDoc,
    edit: pncad::document::DocEdit<pncad::document::ProfileProgram>,
) -> pncad::document::Applied<pncad::document::ProfileProgram> {
    pncad::document::apply(doc, &edit, pncad::tolerance::Tol::witness())
        .unwrap_or_else(|e| panic!("the edit is accepted: {e}"))
}

/// Insert a node, returning the (document, minted id) pair.
fn insert(
    doc: pncad::document::ProfileDoc,
    node: pncad::document::AuthoredNode,
) -> (pncad::document::ProfileDoc, pncad::document::RecipeNodeId) {
    let applied = applied(
        &doc,
        pncad::document::DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
    );
    let minted = applied.record.minted.expect("an insert mints an id");
    (applied.doc, minted)
}

/// **One copy of `body` standing in the world where it stands**: a
/// placement into the world holding the identity bundle
/// ([`pncad::document::stand`]), written whole.
fn stood(
    body: impl Into<pncad::document::BodyRead<pncad::document::Formula>>,
) -> pncad::document::AuthoredNode {
    use pncad::document::{Node, Operand, VarId};
    Node::place(
        body.into(),
        Operand::Var(VarId::WORLD),
        pncad::document::stand().bundle(),
    )
}

/// A one-box document under the id `label` derives: square(2)
/// extruded 1.5, volume exactly 6.0, the box placed once in the world
/// standing where it stands, and that copy the product. Returns (doc, profile id, body id) — the
/// MINTED ids, so no caller couples to mint order.
fn box_doc(
    label: &str,
) -> (
    pncad::document::ProfileDoc,
    pncad::document::RecipeNodeId,
    pncad::document::RecipeNodeId,
) {
    use pncad::document::{Node, ProfileDoc};
    let doc = ProfileDoc::empty_derived(label, pncad::tolerance::Tol::witness());
    let (doc, profile) = insert(doc, square(2.0));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.5),
            slide: pncad::document::straight(),
        },
    );
    let (doc, placement) = insert(doc, stood(body));
    // The copy is what the document makes.
    let doc = applied(
        &doc,
        pncad::document::DocEdit::SetProduct {
            product: Some(pncad::document::Operand::Node(placement)),
        },
    )
    .doc;
    (doc, profile, body)
}
// END box-document fixture twin

/// Place one copy of `body` in the world where it stands ([`stood`]),
/// returning the placement's id.
fn place(
    doc: pncad::document::ProfileDoc,
    body: impl Into<pncad::document::BodyRead<pncad::document::Formula>>,
) -> (pncad::document::ProfileDoc, pncad::document::RecipeNodeId) {
    insert(doc, stood(body))
}

/// **`doc` with its product said as `copies`**: the one copy, or a `⊔`
/// of them in the order given, replacing a `⊔` the slot read before.
fn product_is(
    doc: pncad::document::ProfileDoc,
    copies: &[pncad::document::RecipeNodeId],
) -> pncad::document::ProfileDoc {
    use pncad::document::{Bodies, BodyRead, DocEdit, Node, Operand};
    let held = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .filter(|&at| matches!(doc.node(at), Some(Node::Assemble { .. })));
    let mut doc = applied(&doc, DocEdit::SetProduct { product: None }).doc;
    if let Some(at) = held {
        doc = applied(&doc, DocEdit::DeleteNode { id: at }).doc;
    }
    let product = match copies {
        [] => return doc,
        [one] => Operand::Node(*one),
        several => {
            let (next, at) = insert(
                doc,
                Node::Assemble {
                    members: Bodies::spelled(
                        several
                            .iter()
                            .map(|&copy| BodyRead::plain(Operand::Node(copy)))
                            .collect(),
                    ),
                },
            );
            doc = next;
            Operand::Node(at)
        }
    };
    applied(
        &doc,
        DocEdit::SetProduct {
            product: Some(product),
        },
    )
    .doc
}

/// **A copy of `body` placed into `target`'s space, slid by `by`**
/// (on the space's axes, [`pncad::document::Placed::unmated`]): how a
/// construction combined with another joins its space. Returns the
/// placement, whose output is the copy.
fn placed_against(
    doc: pncad::document::ProfileDoc,
    target: pncad::document::RecipeNodeId,
    body: pncad::document::RecipeNodeId,
    by: [f64; 3],
) -> (pncad::document::ProfileDoc, pncad::document::RecipeNodeId) {
    use pncad::document::{Coord, Node, Operand, Placed, TargetAxis};
    let placed = Placed::unmated(
        TargetAxis::ALL
            .into_iter()
            .zip(by)
            .map(|(axis, by)| (Coord::slide(axis), len(by)))
            .collect(),
    );
    let space = doc
        .operand_space(&Operand::from(target))
        .expect("the target is a body in a space");
    insert(
        doc,
        Node::place(
            pncad::document::BodyRead::plain(body),
            Operand::Var(space),
            placed.bundle(),
        ),
    )
}

/// The marker words the box-document twins sit between, less their
/// `BEGIN`/`END` heads.
const TWIN: &str = "box-document fixture twin";

/// **The box-document fixture above and its copy in `pncad-py` are
/// one text.** Neither crate's tests can reach the other's, so each
/// keeps a copy; this reads both files and fails on any difference
/// between the two marked blocks.
///
/// Nothing is normalised. Both blocks sit at file level and spell
/// every path from `pncad::` with no import from their file, so no
/// byte of one has to differ from the other, and a comparison that
/// forgave indentation or a module prefix would forgive a drift that
/// happened to take that shape.
#[test]
fn box_document_fixture_twins_agree() {
    use test_utils::source::{crate_dir, sentinel_region};
    const HERE: &str = "crates/pncad/tests/all.rs";
    const THERE: &str = "crates/pncad-py/src/tests.rs";
    // Assembled at runtime: this file is one of the two it reads, and
    // a contiguous literal here would be its own sentinel's match.
    let begin = ["// BEGIN", TWIN].join(" ");
    let end = ["// END", TWIN].join(" ");
    let ours = include_str!("all.rs");
    let path = crate_dir(env!("CARGO_MANIFEST_DIR")).join("../pncad-py/src/tests.rs");
    let theirs = std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{THERE} must be readable beside this crate: {e}"));
    let a = sentinel_region(ours, HERE, &begin, &end);
    let b = sentinel_region(&theirs, THERE, &begin, &end);
    let (block_a, block_b) = (&ours[a.clone()], &theirs[b.clone()]);
    if block_a == block_b {
        return;
    }
    let (first_a, first_b) = (
        ours[..a.start].lines().count(),
        theirs[..b.start].lines().count(),
    );
    let mut la = block_a.lines();
    let mut lb = block_b.lines();
    let mut n = 0;
    let (da, db) = loop {
        match (la.next(), lb.next()) {
            (Some(x), Some(y)) if x == y => n += 1,
            (x, y) => break (x.unwrap_or("<end of block>"), y.unwrap_or("<end of block>")),
        }
    };
    panic!(
        "the box-document fixture is spelled in two files that must stay identical between \
         their `{TWIN}` markers, and they differ:\n  {HERE}:{la_n}: {da}\n  {THERE}:{lb_n}: \
         {db}\nedit both copies together.",
        la_n = first_a + n,
        lb_n = first_b + n,
    );
}

fn doors_evaluate(doc: &pncad::document::ProfileDoc) -> pncad::document::Evaluation<f64> {
    pncad::document::evaluate::<f64>(
        doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run")
}

/// The seam between the two authoring surfaces (LIB-PYG1 finding 1,
/// adopted): a chain written in the PATHS algebra becomes a
/// `ProfileProgram` node, in Rust, through one door.
///
/// Before `LoopProgram::from_recorded` existed, a Rust author holding
/// a `ClosedLoop` had no way to make a document node out of it — the
/// literal helpers take raw numbers, not a recorded program — so this
/// contract had no test because it had no door.
#[test]
fn a_recorded_paths_chain_becomes_a_profile_program_node() {
    use pncad::document::{LoopProgram, Node, ProfileProgram};

    // The guide's rounded outline: a 40 x 30 rectangle with one r = 6
    // corner filleted away. `toward` binds the rays exactly.
    let authored: ClosedLoop<f64> = start(p2(0.0, 0.0))
        .line_to(p2(40.0, 0.0), Tol::witness())
        .expect("a leg east")
        .toward(0.0, 1.0, Tol::witness())
        .expect("north, exactly")
        .fillet(6.0, Tol::witness())
        .expect("the corner rounds")
        .toward(-1.0, 0.0, Tol::witness())
        .expect("west, exactly")
        .to(p2(0.0, 30.0), Tol::witness())
        .expect("the arrival side ends at its far vertex")
        .line_to(Start, Tol::witness())
        .expect("the seam closes");

    let lifted = LoopProgram::from_recorded(&authored.program).expect("the recorded program lifts");

    // Replaying the LIFTED program reproduces the AUTHORED loop bit
    // for bit — the lift re-spells the verbs, it does not re-lower.
    let steps = pncad::document::resolve_written_loops(&[lifted.clone().into()], Tol::witness())
        .expect("literal arguments resolve")
        .remove(0);
    let replayed =
        pncad::profile::replay(&steps, Tol::witness()).expect("the lifted program replays");
    assert_eq!(replayed.vertices().len(), authored.loop_.vertices().len());
    for (got, want) in replayed.vertices().iter().zip(authored.loop_.vertices()) {
        assert_eq!(got.x.to_bits(), want.x.to_bits());
        assert_eq!(got.y.to_bits(), want.y.to_bits());
    }
    for (got, want) in replayed.segments().iter().zip(authored.loop_.segments()) {
        assert_eq!(format!("{got:?}"), format!("{want:?}"));
    }

    // And it evaluates as a document node.
    let doc = pncad::document::ProfileDoc::empty_derived("all", Tol::witness());
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![lifted.into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(8.0),
            slide: pncad::document::straight(),
        },
    );
    let evaluated = doors_evaluate(&doc);
    let volume = mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(
                match &evaluated.value(body).expect("the plate evaluated").payload {
                    ValuePayload::Body(b) => b.body(),
                    other => panic!("expected a body, got {other:?}"),
                },
            )),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    // 40 x 30, less what the r = 6 round takes off, times 8 thick.
    let area = 40.0 * 30.0 - (36.0 - core::f64::consts::PI * 36.0 / 4.0);
    assert!((volume - area * 8.0).abs() < 1e-9, "volume {volume}");

    // The one-step complete-loop forms land in their own arms, never
    // as a chain.
    let disc = circle(p2(0.0, 0.0), 5.0, Tol::witness()).expect("a positive radius");
    assert!(matches!(
        LoopProgram::from_recorded(&disc.program).expect("the circle lifts"),
        LoopProgram::Circle { .. }
    ));
    let boss = circle_split(p2(2.0, 2.0), 0.5, 3, 0.0, Tol::witness()).expect("three arcs");
    assert!(matches!(
        LoopProgram::from_recorded(&boss.program).expect("the split circle lifts"),
        LoopProgram::CircleSplit { n: 3, .. }
    ));
}

#[test]
fn the_persist_doors_round_trip_through_the_facade() {
    lib_doors_vocabulary_is_nameable();
    let (doc, _, body_node) = box_doc("all");
    let before = doors_evaluate(&doc);
    let volume = mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(
                match &before.value(body_node).expect("the box evaluated").payload {
                    pncad::document::ValuePayload::Body(b) => b.body(),
                    other => panic!("expected a body, got {}", other.kind_name()),
                },
            )),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    // Exact on purpose: every coordinate is dyadic and small, so each closed-form term and
    // their sum are exact in f64 (a zero pad states no rounding; here there is none).
    assert_eq!(volume, 6.0);

    let text = pncad::document::save(&doc, Tol::witness()).expect("the document saves");
    assert!(
        text.starts_with(&format!("id: {}\n", doc.id())),
        "the file's header names the document"
    );

    let loaded = pncad::document::load(&text, Tol::witness()).expect("the file loads");
    assert!(loaded.bit_eq(&doc), "load answers the SAME document (D9)");

    let after = doors_evaluate(&loaded);
    let replayed = mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(
                match &after
                    .value(body_node)
                    .expect("the box re-evaluated")
                    .payload
                {
                    pncad::document::ValuePayload::Body(b) => b.body(),
                    other => panic!("expected a body, got {}", other.kind_name()),
                },
            )),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    assert_eq!(
        volume.to_bits(),
        replayed.to_bits(),
        "bit-exact replay (D9)"
    );
}

#[test]
fn the_export_door_serves_the_one_shot_journey() {
    let (doc, _, body_node) = box_doc("all");
    let ev = doors_evaluate(&doc);
    let step =
        pncad::export::step_for_node(&ev, body_node, &StepOptions::default(), Tol::witness())
            .expect("a body value exports");
    // The oracle is the kernel's own STEP importer: the exported text
    // parses and adopts as a first-class solid whose volume agrees.
    let imported = import_step(&step, &ImportOptions::default(), Tol::witness())
        .expect("the export re-imports");
    match imported {
        pncad::step_import::StepImport::Solid { body, .. } => {
            let v = mass_properties(&body, Tol::witness(), pinned_resolution(Tol::witness()))
                .expect("imported mass properties")
                .enclosure
                .volume;
            assert!((v - 6.0).abs() < 1e-9, "imported volume {v} differs");
        }
        other => panic!("expected a solid import, got {other:?}"),
    }
}

/// A square of side `s` on `plane`, lower-left corner at `x`.
fn square_at(s: f64, x: f64) -> pncad::document::AuthoredNode {
    use pncad::document::{LoopProgram, Node, ProfileProgram, ProgramStep, ProgramTarget};
    Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start([len(x), len(0.0)]),
                ProgramStep::LineTo(ProgramTarget::Point([len(x + s), len(0.0)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(x + s), len(s)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(x), len(s)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// ASM-ROOTS row 3/D-4 at the façade: the WHOLE-DOCUMENT export door
/// ships what the per-node door refuses. Two disjoint tips gather into
/// a 2-solid product, and the kernel's own STEP importer is the oracle
/// — the text re-imports as two solids whose volumes are additive.
#[test]
fn the_document_export_door_ships_the_multi_solid_product() {
    use pncad::document::Node;
    let doc = pncad::document::ProfileDoc::empty_derived("world-doc-export", Tol::witness());
    let (doc, p0) = insert(doc, square_at(2.0, 0.0));
    let (doc, b0) = insert(
        doc,
        Node::Extrude {
            profile: p0.into(),
            distance: len(1.5),
            slide: pncad::document::straight(),
        },
    );
    let (doc, p1) = insert(doc, square_at(1.0, 10.0));
    let (doc, b1) = insert(
        doc,
        Node::Extrude {
            profile: p1.into(),
            distance: len(1.0),
            slide: pncad::document::straight(),
        },
    );
    let (doc, c0) = place(doc, b0);
    let (doc, c1) = place(doc, b1);
    let doc = product_is(doc, &[c0, c1]);
    let ev = doors_evaluate(&doc);

    // The per-node door speaks for ONE node, so no node in this
    // document denotes its product; the whole-document door does.
    let text =
        pncad::export::export_document_step(&ev, &doc, &StepOptions::default(), Tol::witness())
            .expect("the product exports");
    let imported = import_step(&text, &ImportOptions::default(), Tol::witness())
        .expect("the export re-imports");
    match imported {
        pncad::step_import::StepImport::Solid { body, .. } => {
            assert_eq!(body.solids().count(), 2, "two disjoint solids ship");
            let v = mass_properties(&body, Tol::witness(), pinned_resolution(Tol::witness()))
                .expect("imported mass properties")
                .enclosure
                .volume;
            assert!(
                (v - (2.0 * 2.0 * 1.5 + 1.0)).abs() < 1e-9,
                "imported volume {v} is not the parts' sum"
            );
        }
        other => panic!("expected a solid import, got {other:?}"),
    }
}

/// The same door's typed refusal of a document with NO PRODUCT (A11
/// (2)): a document whose product slot reads nothing has no product,
/// whatever bodies it holds — a profile, and then two extrudes nothing
/// says the document makes — and the refusal says so rather than
/// guessing one.
#[test]
fn the_document_export_door_refuses_an_empty_product() {
    use pncad::document::{Node, ProductError};
    use pncad::export::ExportError;
    let doc = pncad::document::ProfileDoc::empty_derived("world-doc-export-empty", Tol::witness());
    let (doc, p0) = insert(doc, square_at(2.0, 0.0));
    let refuses = |doc: &pncad::document::ProfileDoc| {
        let ev = doors_evaluate(doc);
        match pncad::export::export_document_step(&ev, doc, &StepOptions::default(), Tol::witness())
        {
            Err(ExportError::Product(ProductError::EmptyProduct)) => {}
            other => panic!("a document with no product must refuse EmptyProduct, got {other:?}"),
        }
    };
    refuses(&doc);
    let extrude = |profile: pncad::document::RecipeNodeId| Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: pncad::document::straight(),
    };
    let (doc, _) = insert(doc, extrude(p0));
    let (doc, p1) = insert(doc, square_at(1.0, 10.0));
    let (doc, _) = insert(doc, extrude(p1));
    refuses(&doc);
}

/// The same door's refusal of a STRANDED product (A11 (2)): deleting
/// the placement the product reads is accepted, and the slot left
/// reading a body that is gone refuses the gather by its read rather
/// than gathering nothing.
#[test]
fn the_document_export_door_refuses_a_stranded_product() {
    use pncad::document::{DocEdit, ProductError};
    use pncad::export::ExportError;
    let (doc, _, _) = box_doc("world-doc-export-stranded");
    let placement = doc.placements()[0];
    let copy = doc.output(placement, 0).expect("the placement's copy");
    let doc = pncad::document::apply(&doc, &DocEdit::DeleteNode { id: placement }, Tol::witness())
        .expect("deleting the product's placement is accepted")
        .doc;
    let ev = doors_evaluate(&doc);
    match pncad::export::export_document_step(&ev, &doc, &StepOptions::default(), Tol::witness()) {
        Err(ExportError::Product(ProductError::StrandedProduct { read })) => {
            assert_eq!(read, copy, "the refusal names the read left stranded");
        }
        other => panic!("a stranded product must refuse StrandedProduct, got {other:?}"),
    }
}

#[test]
fn the_export_door_refuses_typed_not_vaguely() {
    use pncad::document::{Node, NodeStanding, RecipeNodeId};
    use pncad::export::ExportError;
    let (doc, profile_node, first_box) = box_doc("all");
    // A failing Boolean and its downstream: the second box's floor
    // stands 2ε off the first's, inside the ambiguity band at every ε.
    let sliver = 2.0 * pncad::geom_core::Tol::witness().eps();
    let (doc, second_profile) = insert(doc, square(1.0));
    let (doc, second_box) = insert(
        doc,
        Node::Extrude {
            profile: second_profile.into(),
            distance: len(1.0),
            slide: pncad::document::straight(),
        },
    );
    let (doc, second_box) = placed_against(doc, first_box, second_box, [0.0, 0.0, sliver]);
    let (doc, cut) = insert(
        doc,
        Node::Subtract {
            from: first_box.into(),
            tool: second_box.into(),
        },
    );
    let (doc, downstream) = insert(
        doc,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![cut.into(), first_box.into()]),
        },
    );
    let ev = doors_evaluate(&doc);
    let opts = StepOptions::default();
    let door = |node| pncad::export::step_for_node(&ev, node, &opts, Tol::witness());
    assert!(matches!(
        door(profile_node),
        Err(ExportError::NotABody {
            kind: "profile",
            ..
        })
    ));
    assert!(matches!(
        door(RecipeNodeId::new(0, u64::MAX)),
        Err(ExportError::Standing(NodeStanding::NotInDocument { .. }))
    ));
    assert!(matches!(
        door(cut),
        Err(ExportError::Standing(NodeStanding::Failed { node })) if node == cut
    ));
    assert!(matches!(
        door(downstream),
        Err(ExportError::Standing(NodeStanding::Poisoned { node, through }))
            if node == downstream && through == cut
    ));
    // The typed root cause is one door away, F3's promise.
    assert!(ev.node_error(downstream).is_some());

    // Each standing renders one way: the door's subject, then the
    // standing's own sentence (`editor-core`'s `node_standing` rows
    // hold the other doors to the same shape).
    for node in [RecipeNodeId::new(0, u64::MAX), cut, downstream] {
        let standing = ev.usable(node).expect_err("no value");
        let refusal = door(node).expect_err("refuses");
        assert_eq!(
            refusal.to_string(),
            format!("export: {standing}"),
            "{standing:?}"
        );
    }
}

#[test]
fn expr_literal_refusals_are_matchable_through_the_facade() {
    use pncad::document::{Dimension, DimensionError, Formula};
    assert!(matches!(
        Formula::literal(f64::NAN, Dimension::Length),
        Err(DimensionError::NonFiniteLiteral)
    ));
    assert!(matches!(
        Formula::literal(2.0, Dimension::Count),
        Err(DimensionError::LiteralCountIsInteger)
    ));
}

// ---------------------------------------------------------------
// R1-PARAMS: named document parameters cross the curated surface.
// ---------------------------------------------------------------

/// Author `plate_param` — the corpus' parametric acceptance scene,
/// mirrored constant for constant from
/// `crates/editor-core/tests/corpus/plate_param.rs` — through
/// `pncad::document` alone. Before R1-PARAMS this function could not
/// compile: `VarName` and `FreeVar` were not curated, which guide
/// §3.2 pinned with a `compile_fail` doctest (now flipped to the same
/// authoring as a passing one).
fn plate_param_facade_only() -> (pncad::document::ProfileDoc, pncad::document::RecipeNodeId) {
    use pncad::document::{FreeVar, VarName};
    let hole = |cx: f64, cy: f64| LoopProgram::Circle {
        centre: [len(cx), len(cy)],
        radius: Formula::named(VarName::from_static("hole_r"), Dimension::Length),
    };

    let doc = pncad::document::ProfileDoc::empty_derived("all", Tol::witness());
    let doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("hole_r"),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.25)),
        },
        Tol::witness(),
    )
    .expect("the parameter edit applies")
    .doc;

    let outline = LoopProgram::Chain(vec![
        ProgramStep::Start([len(0.0), len(0.0)]),
        ProgramStep::LineTo(ProgramTarget::Point([len(4.0), len(0.0)])),
        ProgramStep::LineTo(ProgramTarget::Point([len(4.0), len(2.0)])),
        ProgramStep::LineTo(ProgramTarget::Point([len(0.0), len(2.0)])),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![outline.into(), hole(1.0, 1.0).into(), hole(2.2, 1.0).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, plate) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(0.5),
            slide: pncad::document::straight(),
        },
    );
    let (doc, tab_p) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::polygon([(3.5, 1.75), (4.5, 1.75), (4.5, 2.5), (3.5, 2.5)])
                    .expect("finite tab corners")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, tab) = insert(
        doc,
        Node::Extrude {
            profile: tab_p.into(),
            distance: len(0.25),
            slide: pncad::document::straight(),
        },
    );
    // The tab is placed against the plate, inside its slab.
    let (doc, tab) = placed_against(doc, plate, tab, [0.0, 0.0, 0.125]);
    let (doc, solid) = insert(
        doc,
        Node::Union {
            members: pncad::document::Bodies::spelled(vec![plate.into(), tab.into()]),
        },
    );
    let (doc, copy) = place(doc, solid);
    let doc = product_is(doc, &[copy]);
    // A MEASURE and its ASSERTION (ERROR-DESIGN E3/E10), so the
    // fixture the Python audit loads carries the two node kinds whose
    // READING door Python ships (`Value.measure`, `Value.assertion`).
    // Python cannot author one — that is B-MEASURES in the binding
    // census — so, exactly as with this profile's circles, the
    // document crosses through the persistence door and this pin keeps
    // the crossing honest.
    //
    // The references are the plate's own cylindrical walls, selected
    // through the public door rather than hand-written as role paths.
    // Which two of the four the canonical order yields is not asserted
    // here: the geometric oracles for the closed forms live in
    // `editor-core`'s `m10_2_measure.rs`, and what this fixture owes
    // is a document a Python caller can READ a measure and a verdict
    // out of.
    let walls = {
        let ev = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
        .expect("nothing stops the run");
        let mut found = pncad::select::select_where(
            &ev,
            plate,
            &pncad::select::Selector::of(pncad::select::NamePat::of_kind(
                pncad::select::EntityKind::Face,
            )),
            &[pncad::select::GeomPred::SurfaceKind(
                pncad::select::SurfaceKindSet::just(pncad::prelude::SurfaceKind::Cylinder),
            )],
            &doc.var_env::<f64>(),
            Tol::witness(),
        )
        .expect("the surface-kind atom is exact");
        found.sort();
        // Each hole's wall is TWO faces sharing one cylinder carrier, so
        // the first two in canonical order are one hole's halves and
        // measure zero apart. Take the first and the LAST, which are
        // different holes, so the measure is the holes' axis separation
        // and the Python row that reads it has a real number to pin.
        assert_eq!(found.len(), 4, "two holes, two wall faces each");
        let last = found.pop().expect("four walls");
        let first = found.remove(0);
        vec![first, last]
    };
    // Read AT the plate extrude the walls were selected from —
    // nothing places this geometry, so the reading site is that node,
    // spelled explicitly rather than assumed.
    let [a, b]: [pncad::document::SitedRef; 2] = walls
        .into_iter()
        .map(|name| pncad::document::SitedRef::new(plate, name))
        .collect::<Vec<_>>()
        .try_into()
        .expect("two walls");
    let (doc, measure) = insert(
        doc,
        Node::measure(&pncad::document::MeasurePrimitive::Distance { a, b }),
    );
    let value = doc.output(measure, 0).expect("a measure defines its value");
    // A distance is a magnitude, so `>= 0` holds for any selection —
    // the verdict is about the READ door, not about the geometry.
    let (doc, _) = insert(
        doc,
        Node::Assertion(pncad::document::Claim::Value {
            value: pncad::document::Formula::var(value, pncad::document::Dimension::Length),
            bound: len(0.0),
            relation: pncad::document::AssertionRelation::AtLeast,
        }),
    );
    (doc, solid)
}

/// R1-PARAMS: `plate_param` authors façade-only, evaluates to the
/// corpus scene's analytic oracle, and its saved text is pinned as
/// `tests/plate_param.pncad` — the fixture the Python audit loads
/// (`crates/pncad-py/tests/test_north_star.py`) to author the
/// `define_var` edit from Python. Python cannot yet author this
/// profile from scratch (audit gaps G1/G9: circles, multi-loop), so
/// the document crosses to Python through the persistence door, and
/// THIS pin keeps that crossing honest: if the scene's constants or
/// the persist schema move, the fixture cannot silently rot.
///
/// The pin is exact except the snapshot's ONE `"epsilon"` line:
/// `empty()` inherits the ambient ε (`CAD_TOLERANCE_EPS`), CI's eps
/// rows sweep it BY DESIGN, and a document authored with an explicit
/// non-ambient ε refuses evaluation (`ToleranceConflict`) under a
/// sweep — so ε is the one line that legitimately varies per run and
/// is excluded from the comparison. The checked-in fixture carries
/// the default ε (regenerate under a default environment).
///
/// Re-blessed for the identity bundle (FORK-REST): the plate's
/// placement stands where its body stands by `stand`, which now writes
/// no mate and the constant `0` on the three slides and three spins as
/// one bundle, where it wrote a plane mate on the plate's start
/// cap to the world's xy and three values naming it. The bundle and the
/// ids minted from it on moved; the profile, the operations and the
/// evaluated volume did not.
///
/// Re-blessed for D′2 (a mate reads only geometry, the helpers retired
/// into one constructor): the tab joins the plate's space by its three
/// slides on that space's axes, no mate, where the retired place-against helper wrote a
/// plane mate on the two start caps and three values naming it; a value
/// names no mate and a spin names its axis (`"spin": "z"`) on the wire.
/// The tab stands where it stood — `(0, 0, 0.125)` up the plate, no
/// turn — so the evaluated volume did not move.
///
/// Re-blessed for D′3 (a placement copies one source): the placement's
/// `shapes` list is its one `source` on the wire, and the ids minted
/// after it moved; the profile, the operations and the evaluated
/// volume did not.
#[test]
fn plate_param_authors_facade_only_and_its_saved_text_is_pinned() {
    use pncad::document::BooleanValue;
    let (doc, solid) = plate_param_facade_only();

    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run");
    let value = ev.usable(solid).expect("plate_param evaluated");
    let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
        panic!("a union yields a body");
    };
    let volume = mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(body.body())),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    // Plate + tab − their overlap − two cylinders of radius 0.25: the
    // same closed form `switch_plate_param.rs` asserts, tab included.
    let oracle = 4.0 * 2.0 * 0.5 + 1.0 * 0.75 * 0.25
        - 0.5 * 0.25 * 0.25
        - 2.0 * core::f64::consts::PI * 0.25 * 0.25 * 0.5;
    assert!(
        (volume - oracle).abs() < 1e-6,
        "volume {volume} vs the plate_param oracle {oracle}"
    );

    let text = pncad::document::save(&doc, Tol::witness()).expect("the document saves");
    if std::env::var_os("PNCAD_BLESS").is_some() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/plate_param.pncad");
        std::fs::write(path, &text).expect("the fixture writes");
        return; // freshly written; the next compile pins it
    }
    // Everything but the swept ε line must match bit-for-bit (see the
    // doc comment above for why ε is excluded). Each side must carry
    // EXACTLY one ε line: a duplicated or missing ε line is fixture
    // damage, not sweep variance, and must fail the pin here rather
    // than rely on a downstream load refusal.
    let sans_epsilon = |t: &str| -> String {
        let (kept, excluded): (Vec<&str>, Vec<&str>) = t
            .lines()
            .partition(|l| !l.trim_start().starts_with("\"epsilon\":"));
        assert_eq!(
            excluded.len(),
            1,
            "expected exactly one \"epsilon\" line, found {}",
            excluded.len()
        );
        kept.join("\n")
    };
    assert_eq!(
        sans_epsilon(&text),
        sans_epsilon(include_str!("plate_param.pncad")),
        "the saved plate_param text moved — regenerate the fixture with \
         `PNCAD_BLESS=1 cargo test -p pncad plate_param` (default env) and re-run"
    );
}

// ---- ASM-1: the workspace store (spec D-5; acceptance rows 6, 7) ----

/// A fresh scratch directory for one workspace test, cleaned up on
/// drop (best-effort — a leftover scratch dir must never fail a
/// LATER run, so each name is process-unique).
struct WsDir(std::path::PathBuf);

impl WsDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("pncad-ws-{tag}-{}", std::process::id()));
        // A stale same-name dir (crashed prior run of THIS pid-slot)
        // would poison the scan; remove then create.
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir creates");
        Self(dir)
    }
    fn write(&self, name: &str, text: &str) -> std::path::PathBuf {
        let path = self.0.join(name);
        std::fs::write(&path, text).expect("fixture writes");
        path
    }
}

impl Drop for WsDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A one-block document under the given derived-id label, saved.
fn ws_doc(label: &str) -> (pncad::document::ProfileDoc, String) {
    let (doc, text, _) = ws_doc_and_body(label);
    (doc, text)
}

/// [`ws_doc`], and its body: the extrude, placed once in the world.
fn ws_doc_and_body(label: &str) -> (pncad::document::ProfileDoc, String, PartBody) {
    use pncad::document::Node;
    let doc = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive(label),
        Tol::witness(),
    );
    let (doc, profile) = insert(doc, square(2.0));
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.5),
            slide: pncad::document::straight(),
        },
    );
    let (doc, copy) = place(doc, body);
    let doc = product_is(doc, &[copy]);
    let text = pncad::document::save(&doc, Tol::witness()).expect("the document saves");
    let region = pncad::select::swept_region(
        &doc,
        body,
        pncad::select::CapEnd::End,
        pncad::tolerance::witness(),
    );
    (doc, text, PartBody { body, region })
}

/// `name`, a part's, as `instance`'s copy names it: under its mark.
fn marked(
    instance: pncad::document::RecipeNodeId,
    name: pncad::prelude::StableName,
) -> pncad::prelude::StableName {
    pncad::select::PlacedPart { instance }.marked(name)
}

/// A part's one body, whose one world copy is its product.
#[derive(Clone)]
struct PartBody {
    /// The extrude that is the body — the node a part-local name of
    /// its faces is minted by.
    body: pncad::document::RecipeNodeId,
    /// The one region it extrudes, which its caps are named over.
    region: pncad::select::RegionRef,
}

impl PartBody {
    /// The body's `cap` face, part-local — and the part's product's
    /// too: a copy carries its source's names as they are.
    fn cap(&self, cap: pncad::select::CapEnd) -> pncad::prelude::StableName {
        pncad::prelude::StableName {
            kind: pncad::select::EntityKind::Face,
            node: self.body,
            path: vec![pncad::select::RoleSeg::Cap(cap, self.region.clone())],
        }
    }
}

/// Open + resolve happy path: the scan maps ids to paths from the
/// header line alone, and a true (id, pin) reference resolves to the
/// replayed document.
#[test]
fn workspace_open_scans_headers_and_resolves_a_pinned_reference() {
    let dir = WsDir::new("ok");
    let (doc_a, text_a) = ws_doc("ws-part-a");
    let (_doc_b, text_b) = ws_doc("ws-part-b");
    dir.write("a.pncad", &text_a);
    dir.write("b.pncad", &text_b);
    // Non-documents are ignored by the scan.
    dir.write("notes.txt", "not a document");

    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    assert_eq!(ws.documents().len(), 2);
    assert!(ws.documents().contains_key(&doc_a.id()));

    let wanted = pncad::document::content_pin(&doc_a, Tol::witness()).expect("the pin computes");
    let resolved = ws
        .resolve(
            &pncad::document::DocRef {
                id: doc_a.id(),
                pin: wanted,
            },
            Tol::witness(),
        )
        .expect("a true reference resolves");
    assert!(
        resolved.bit_eq(&doc_a),
        "resolve hands back the replayed document"
    );
    // The id is data on the resolved value too.
    assert_eq!(resolved.id(), doc_a.id());
}

/// Row 6 — duplicate id: two files claiming one id refuse the OPEN,
/// typed, naming both paths.
#[test]
fn workspace_duplicate_id_refuses_naming_both_paths() {
    let dir = WsDir::new("dup");
    let (_, text) = ws_doc("ws-dup");
    let p1 = dir.write("first.pncad", &text);
    let p2 = dir.write("second.pncad", &text);

    match pncad::workspace::Workspace::open(&dir.0) {
        Err(pncad::workspace::WorkspaceError::DuplicateId { id, first, second }) => {
            assert_eq!(id, pncad::document::DocumentId::derive("ws-dup"));
            // The scan is path-sorted, so first/second are stable.
            assert_eq!((first, second), (p1, p2));
        }
        other => panic!("duplicate ids must refuse DuplicateId, got {other:?}"),
    }
}

/// **A reader's scan sets aside a head whose header does not read**
/// (`Workspace::open_reporting`): the strict scan refuses the folder for
/// an empty `.pncad` and a non-document one, the reporting scan answers
/// each beside a store holding the readable document, and two files of
/// one id still refuse it whole.
#[test]
fn workspace_open_reporting_sets_aside_unreadable_heads_and_refuses_a_duplicate() {
    let dir = WsDir::new("reporting");
    let (doc, text) = ws_doc("ws-reporting");
    dir.write("good.pncad", &text);
    let empty = dir.write("empty.pncad", "");
    let junk = dir.write("junk.pncad", "this is not a document\n");
    assert!(
        matches!(
            pncad::workspace::Workspace::open(&dir.0),
            Err(pncad::workspace::WorkspaceError::Header { .. })
        ),
        "the strict scan refuses the folder"
    );
    let (ws, set_aside) =
        pncad::workspace::Workspace::open_reporting(&dir.0).expect("the reporting scan reads");
    assert_eq!(
        ws.documents().keys().copied().collect::<Vec<_>>(),
        [doc.id()]
    );
    assert!(
        set_aside.iter().all(|unread| matches!(
            unread.error,
            pncad::workspace::WorkspaceError::Header { .. }
        )),
        "each is its header's refusal: {set_aside:?}"
    );
    let paths: Vec<_> = set_aside.iter().map(|unread| unread.path.clone()).collect();
    assert_eq!(paths, [empty, junk], "each unreadable head, in scan order");

    dir.write("copy.pncad", &text);
    assert!(
        matches!(
            pncad::workspace::Workspace::open_reporting(&dir.0),
            Err(pncad::workspace::WorkspaceError::DuplicateId { .. })
        ),
        "two heads of one id still refuse the folder"
    );
}

/// Row 7 — a version not held at resolve: the document's file was
/// rewritten by hand since the reference was pinned, so no store door
/// kept the pinned version; typed refusal carrying the pin, the head,
/// and the recourse.
#[test]
fn workspace_not_held_refuses_with_the_pin_the_head_and_recourse() {
    use pncad::document::{Dimension, DocEdit, FreeVar, VarName};
    let dir = WsDir::new("pin");
    let (doc, text) = ws_doc("ws-pin");
    let stale_pin = pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes");

    // The referenced document moves on: a recorded semantic edit.
    let edited = pncad::document::apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("depth"),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.75)),
        },
        Tol::witness(),
    )
    .expect("the edit applies")
    .doc;
    let new_text =
        pncad::document::save(&edited, Tol::witness()).expect("the edited document saves");
    dir.write("part.pncad", &new_text);
    drop(text);

    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let found_pin =
        pncad::document::content_pin(&edited, Tol::witness()).expect("the pin computes");
    match ws.resolve(
        &pncad::document::DocRef {
            id: doc.id(),
            pin: stale_pin,
        },
        Tol::witness(),
    ) {
        Err(
            ref refused @ pncad::workspace::WorkspaceError::NotHeld {
                id,
                wanted,
                ref head,
            },
        ) => {
            assert_eq!(id, doc.id());
            assert_eq!(wanted, stale_pin);
            assert_eq!(
                head,
                &Some(pncad::workspace::HeadAt {
                    path: dir.0.join("part.pncad"),
                    pin: found_pin
                })
            );
            let shown = refused.to_string();
            assert!(
                shown.contains(pncad::workspace::NOT_HELD_RECOURSE),
                "{shown}"
            );
        }
        other => panic!("a version not held must refuse NotHeld, got {other:?}"),
    }

    // An id the workspace has never seen refuses typed too.
    match ws.resolve(
        &pncad::document::DocRef {
            id: pncad::document::DocumentId::derive("ws-absent"),
            pin: stale_pin,
        },
        Tol::witness(),
    ) {
        Err(pncad::workspace::WorkspaceError::UnknownId { id }) => {
            assert_eq!(id, pncad::document::DocumentId::derive("ws-absent"));
        }
        other => panic!("an unknown id must refuse UnknownId, got {other:?}"),
    }
}

/// **The `Workspace` door's resolution refusals, as the part's failure
/// draws them**, each held to the refusal standard, and each recourse
/// a store can be seen to honour followed word for word through the
/// same door. The door holds the scan it was opened with, so a part
/// put back after it needs the store opened again; a file removed after
/// the scan is looked for at the scan's path, so putting it back there
/// is enough. `Pin` fails only on a serializer defect, which no
/// document reaches, so its row renders the door's refusal directly.
#[test]
fn workspace_resolve_door_refusals_meet_the_standard_and_their_recourses_get_through() {
    use pncad::document::{PartFault, PersistError, Recourse};
    use pncad::workspace::{Scan, Workspace, WorkspaceError};
    use test_utils::refusal::{Admission, problems_admitting};
    const HEX: &str = "work/doctail/part-refusals-name-documents-by-hex-id.md";
    let dir = WsDir::new("resolve-door");
    let doc_ref = asm2a_part(&dir, "part.pncad", "ws-resolve-door-part");
    let (asm, ids) = asm2a_assembly("ws-resolve-door-asm", doc_ref, 1);
    let file = dir.0.join("part.pncad");
    let kept = std::fs::read_to_string(&file).expect("the part reads");
    let failure = |ws: &Workspace| {
        asm2a_eval(&asm, ws)
            .node_error(ids[0])
            .map(ToString::to_string)
    };
    let states = |text: &str, action: &str| {
        assert!(
            text.contains(&Recourse(action).to_string()),
            "the recourse followed below: {text}"
        );
    };
    let mut rows: Vec<(&str, String)> = Vec::new();

    // Removed after the scan, and put back at the scan's path.
    let ws = Workspace::open(&dir.0).expect("the store scans");
    std::fs::remove_file(&file).expect("the part is removed");
    let gone = failure(&ws).expect("a part file removed after the scan refuses");
    states(&gone, "put the part's file back at that path");
    rows.push(("Resolve/Io(NotFound)", gone));
    std::fs::write(&file, &kept).expect("the part is put back");
    assert_eq!(
        failure(&ws),
        None,
        "put back at that path, the same store resolves"
    );

    // Replaced by what cannot be read as a file.
    std::fs::remove_file(&file).expect("the part is removed");
    std::fs::create_dir(&file).expect("a directory takes its path");
    let unreadable = failure(&ws).expect("an unreadable part file refuses");
    states(&unreadable, "make the part's file readable by this process");
    rows.push(("Resolve/Io(unreadable)", unreadable));
    std::fs::remove_dir(&file).expect("the directory is removed");
    std::fs::write(&file, &kept).expect("the part is put back, readable");
    assert_eq!(failure(&ws), None, "made readable, the same store resolves");

    // Not in the store when it was opened: put in its directory, then
    // the store opened again.
    std::fs::remove_file(&file).expect("the part is removed");
    let ws = Workspace::open(&dir.0).expect("the store scans");
    let unknown = failure(&ws).expect("a part the scan did not see refuses");
    states(
        &unknown,
        "put the part's file in this store's directory, then open the store again",
    );
    rows.push(("Resolve/UnknownId", unknown));
    std::fs::write(&file, &kept).expect("the part is put in the directory");
    assert!(
        failure(&ws).is_some(),
        "the store holds the scan it was opened with, so the file alone is not enough"
    );
    let reopened = Workspace::open(&dir.0).expect("the store scans again");
    assert_eq!(failure(&reopened), None, "opened again, the store resolves");

    let pin = WorkspaceError::Pin {
        path: file.clone(),
        error: Box::new(PersistError::Serialize {
            message: "the canonical form would not serialize".to_owned(),
        }),
    }
    .resolve_failure(Scan::AtOpen, doc_ref.id);
    rows.push((
        "Resolve/Pin",
        PartFault::Unresolved {
            fault: pin.fault,
            message: pin.message,
        }
        .to_string(),
    ));

    let id = doc_ref.id.to_string();
    let admissions = [Admission {
        row: "Resolve/UnknownId",
        span: &id,
        filed: HEX,
    }];
    let mut problems = Vec::new();
    for (name, text) in &rows {
        eprintln!("MEASURE {} {name}: {text}", text.split_whitespace().count());
        problems.extend(problems_admitting(name, text, &[], false, &admissions));
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// The interactive-authoring id constructor mints DISTINCT ids from
/// OS randomness (document layer only — the kernel has no ambient
/// randomness door).
#[test]
fn random_document_ids_are_distinct() {
    let a = pncad::workspace::random_document_id().expect("OS randomness");
    let b = pncad::workspace::random_document_id().expect("OS randomness");
    assert_ne!(a, b, "128 random bits collide never in practice");
}

// ---- A4: a save is two acts (the save door and the fork) ----

/// The store's heads, the `*.pncad` file names, sorted — what a
/// refusal must leave untouched.
fn ws_listing(dir: &WsDir) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(&dir.0)
        .expect("the scratch dir reads")
        .map(|entry| {
            entry
                .expect("the entry reads")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .filter(|name| name.ends_with(".pncad"))
        .collect();
    names.sort();
    names
}

/// A4's FIRST act: saving a document at a path keeps its identity, so
/// "save a copy beside the original" refuses typed at the save door.
/// Nothing is written — and the store still opens, which is the whole
/// point: a second file claiming the id would make every later scan
/// refuse for every document in the directory.
#[test]
fn workspace_save_at_refuses_a_second_file_for_one_identity() {
    let dir = WsDir::new("save-dup");
    let (doc, text) = ws_doc("ws-save-dup");
    let original = dir.write("a.pncad", &text);
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    match ws.save_at(
        &doc,
        "b.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    ) {
        Err(pncad::workspace::WorkspaceError::SaveWouldDuplicateId {
            id,
            existing,
            requested,
        }) => {
            assert_eq!(id, doc.id());
            assert_eq!(existing, original);
            assert_eq!(requested, dir.0.join("b.pncad"));
        }
        other => {
            panic!("a save beside the original must refuse SaveWouldDuplicateId, got {other:?}")
        }
    }

    // BEFORE the file exists: the directory is what it was.
    assert_eq!(ws_listing(&dir), vec!["a.pncad".to_string()]);
    assert_eq!(ws.documents().len(), 1);
    // And a later open still scans clean — the store is not bricked.
    let reopened = pncad::workspace::Workspace::open(&dir.0).expect("the store still opens");
    assert_eq!(reopened.documents().get(&doc.id()), Some(&original));
}

/// A save at a file that holds ANOTHER document refuses typed, before
/// any write: the write would delete that part from the store. The
/// store's map and the directory are as they were, and a fork aimed
/// at the original's own file refuses the same way.
#[test]
fn workspace_save_at_refuses_to_replace_another_document() {
    let dir = WsDir::new("save-replace");
    let (held, text) = ws_doc("ws-save-replace-held");
    let held_path = dir.write("held.pncad", &text);
    let (doc, _) = ws_doc("ws-save-replace-incoming");
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    let refused = ws.save_at(
        &doc,
        "held.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    );
    match &refused {
        Err(pncad::workspace::WorkspaceError::SaveWouldReplaceDocument { id, path }) => {
            assert_eq!(
                *id,
                held.id(),
                "the refusal names the document the file holds"
            );
            assert_eq!(path, &held_path);
        }
        other => panic!("expected SaveWouldReplaceDocument, got {other:?}"),
    }
    let said = refused.expect_err("refused").to_string();
    assert!(
        said.contains(pncad::workspace::SAVE_WOULD_REPLACE_RECOURSE),
        "the sentence ends on its recourse: {said}"
    );
    assert_eq!(
        std::fs::read_to_string(&held_path).expect("the held file reads"),
        text,
        "nothing was written"
    );
    assert_eq!(ws.documents().len(), 1);
    assert!(ws.documents().get(&doc.id()).is_none());

    // The fork goes through the same door, so it cannot replace the
    // file it forks from either.
    assert!(matches!(
        ws.save_as_new_document(
            &held,
            "held.pncad",
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness()
        ),
        Err(pncad::workspace::WorkspaceError::SaveWouldReplaceDocument { .. })
    ));
    assert_eq!(ws_listing(&dir), vec!["held.pncad".to_string()]);
    let scanned = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    assert_eq!(scanned.documents().get(&held.id()), Some(&held_path));
}

/// A save at the id's OWN scanned path is a resave: the file keeps its
/// name, the identity does not move and the content does.
#[test]
fn workspace_save_at_the_scanned_path_is_a_resave() {
    use pncad::document::{Dimension, DocEdit, FreeVar, VarName};
    let dir = WsDir::new("save-resave");
    let (doc, text) = ws_doc("ws-save-resave");
    let original = dir.write("part.pncad", &text);
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let before = pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes");

    let edited = pncad::document::apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("depth"),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.9)),
        },
        Tol::witness(),
    )
    .expect("the edit applies")
    .doc;
    assert_eq!(edited.id(), doc.id(), "an edit never moves the identity");

    let written = ws
        .save_at(
            &edited,
            "part.pncad",
            Replaces::Head(before),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("a save at the scanned path is a resave");
    assert_eq!(written, original);
    assert_eq!(ws_listing(&dir), vec!["part.pncad".to_string()]);
    assert_eq!(ws.documents().len(), 1);

    let (_, after) = ws
        .head(doc.id(), Tol::witness())
        .expect("the store pins its head");
    assert_ne!(after, before, "the content moved, so the pin did");
    assert_eq!(
        after,
        pncad::document::content_pin(&edited, Tol::witness()).expect("the pin computes")
    );
}

/// An UNCLAIMED id saved at a chosen file name is a create at that
/// name — the door the refactorings' `create` cannot spell, since it
/// forces `{id}.pncad`. A target that is not a save file of THIS store
/// refuses instead, before anything is written.
#[test]
fn workspace_save_at_creates_an_unclaimed_id_under_the_chosen_name() {
    let dir = WsDir::new("save-create");
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("an empty store scans clean");
    let (doc, _) = ws_doc("ws-save-create");

    let path = ws
        .save_at(
            &doc,
            "chosen-name.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("an unclaimed id creates at the caller's name");
    assert_eq!(path, dir.0.join("chosen-name.pncad"));
    assert_eq!(ws.documents().get(&doc.id()), Some(&path));
    // A fresh scan agrees, at the caller's name and not `{id}.pncad`.
    let scanned = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    assert_eq!(scanned.documents(), ws.documents());

    // The root written out is the same target as the bare name.
    assert_eq!(
        ws.save_at(
            &doc,
            dir.0.join("chosen-name.pncad"),
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness()
        )
        .expect("the same file, spelled with its directory"),
        path
    );

    // A target that is not a `*.pncad` file directly in this root is
    // refused: a different root is a different store.
    for target in [
        std::path::PathBuf::from("notes.txt"),
        std::path::PathBuf::from("sub/chosen-name.pncad"),
        dir.0.join("sub").join("chosen-name.pncad"),
    ] {
        match ws.save_at(
            &doc,
            &target,
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        ) {
            Err(pncad::workspace::WorkspaceError::SaveTargetNotInStore { path }) => {
                assert_eq!(path, target);
            }
            other => panic!(
                "`{}` is not a store save target, got {other:?}",
                target.display()
            ),
        }
    }
    assert_eq!(ws_listing(&dir), vec!["chosen-name.pncad".to_string()]);
}

/// A4's SECOND act: saving AS A NEW DOCUMENT mints a fresh id — an
/// explicit fork. The original is untouched and every inbound `DocRef`
/// pinning the old id still resolves to it; the new id resolves to the
/// fork; both files coexist in one scan. The fork's CONTENT PIN equals
/// the original's, because the pin's preimage excludes the id.
#[test]
fn workspace_save_as_new_document_mints_a_fresh_identity() {
    let dir = WsDir::new("fork");
    let (doc, text) = ws_doc("ws-fork");
    let original = dir.write("original.pncad", &text);
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let pin = pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes");
    let inbound = pncad::document::DocRef { id: doc.id(), pin };

    let (new_id, new_path) = ws
        .save_as_new_document(
            &doc,
            "copy.pncad",
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the fork writes");
    assert_ne!(new_id, doc.id(), "a fork is a new part");
    assert_eq!(new_path, dir.0.join("copy.pncad"), "at the caller's name");

    // The original is untouched, so the inbound reference still names
    // it — which is what a fork MEANS.
    assert_eq!(ws.documents().get(&doc.id()), Some(&original));
    assert!(
        ws.resolve(&inbound, Tol::witness())
            .expect("the old reference still resolves")
            .bit_eq(&doc)
    );

    // The new id resolves to the fork, under the SAME pin: identity is
    // not content (the canonical bytes are the serde form with `id`
    // removed), so the fork is detectably the same version.
    assert_eq!(
        ws.head(new_id, Tol::witness()).expect("the fork pins").1,
        pin,
        "the fork's content pin is the original's"
    );
    let forked = ws
        .resolve(&pncad::document::DocRef { id: new_id, pin }, Tol::witness())
        .expect("the new id resolves to the fork");
    assert_eq!(forked.id(), new_id);
    assert!(
        !forked.bit_eq(&doc) && forked.under_identity(doc.id()).bit_eq(&doc),
        "the fork differs from the original in its identity and nothing else"
    );
    // The two save FILES differ, in the `id:` header and the
    // snapshot's own id.
    assert_ne!(
        std::fs::read_to_string(&original).expect("the original reads"),
        std::fs::read_to_string(&new_path).expect("the fork reads")
    );

    // Both files coexist in one scan, and the store grew by one.
    assert_eq!(ws.documents().len(), 2);
    let scanned = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    assert_eq!(scanned.documents(), ws.documents());
    assert_eq!(ws_listing(&dir).len(), 2);
}

// ---- AQ1: the store keeps every version it is given ----

/// The two backends a store test runs on: a directory (kept alive by
/// the `WsDir` beside it) and memory.
fn ws_backends(tag: &str) -> Vec<(Option<WsDir>, pncad::workspace::Workspace)> {
    let dir = WsDir::new(tag);
    let on_disk = pncad::workspace::Workspace::open(&dir.0).expect("an empty folder scans clean");
    vec![
        (Some(dir), on_disk),
        (None, pncad::workspace::Workspace::in_memory()),
    ]
}

/// The part `label` with its extrude `height` tall: an edit of
/// [`ws_doc_and_body`]'s document, so every node keeps its id.
fn ws_part_at(label: &str, height: f64) -> pncad::document::ProfileDoc {
    use pncad::document::{DocEdit, SlotId, SlotValue};
    let (doc, _, part) = ws_doc_and_body(label);
    pncad::document::apply(
        &doc,
        &DocEdit::SetParam {
            node: part.body,
            slot: SlotId::Distance,
            value: SlotValue::Formula(len(height)),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the height edit is admitted")
    .doc
}

/// `doc`'s reference: its id and pin.
fn ws_ref(doc: &pncad::document::ProfileDoc) -> pncad::document::DocRef {
    pncad::document::DocRef {
        id: doc.id(),
        pin: pncad::document::content_pin(doc, Tol::witness()).expect("the pin computes"),
    }
}

/// A re-saved part leaves every older pin resolving, to the version it
/// pins, and an assembly holding two pins of one id evaluates both; a
/// pin no door ever wrote refuses `NotHeld`, naming the head. On both
/// backends.
#[test]
fn the_store_keeps_every_head_it_replaced_and_serves_mixed_pins() {
    use pncad::workspace::{Area, HeadAt, WorkspaceError};
    for (dir, mut ws) in ws_backends("keeps") {
        let backend = if dir.is_some() { "directory" } else { "memory" };
        let one = ws_part_at("ws-keeps-part", 1.5);
        let two = ws_part_at("ws-keeps-part", 4.0);
        let (r1, r2) = (ws_ref(&one), ws_ref(&two));
        let path = ws
            .save_at(
                &one,
                "part.pncad",
                Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("the part saves");
        ws.resave(
            &two,
            Replaces::Head(r1.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the part re-saves over the head it read");
        for (r, doc) in [(r1, &one), (r2, &two)] {
            assert!(
                ws.store()
                    .version(Area::Versions, r.pin)
                    .expect("the area reads")
                    .is_some(),
                "{backend}: the versions area holds {}",
                r.pin
            );
            assert!(
                ws.resolve(&r, Tol::witness())
                    .expect("every version the head was resolves")
                    .bit_eq(doc),
                "{backend}: {} resolves to itself",
                r.pin
            );
        }
        assert_eq!(
            ws.head(r1.id, Tol::witness()).expect("the head reads").1,
            r2.pin
        );

        // Mixed pins of one id: one instance at each version.
        let (asm, a) = asm2a_instance_at(
            pncad::document::ProfileDoc::empty(
                pncad::document::DocumentId::derive("ws-keeps-asm"),
                Tol::witness(),
            ),
            r1,
            0.0,
        );
        let (asm, b) = asm2a_instance_at(asm, r2, 10.0);
        let asm = product_is(asm, &[a, b]);
        let ev = asm2a_eval(&asm, &ws);
        assert_eq!(
            (
                ev.node_error(a).map(ToString::to_string),
                ev.node_error(b).map(ToString::to_string)
            ),
            (None, None),
            "{backend}: both versions of one part are served"
        );
        assert_eq!(ev.part_evaluations, 2, "{backend}: two versions, two parts");

        let never = ws_ref(&ws_part_at("ws-keeps-part", 9.0));
        match ws.resolve(&never, Tol::witness()) {
            Err(WorkspaceError::NotHeld { id, wanted, head }) => {
                assert_eq!((id, wanted), (never.id, never.pin), "{backend}");
                assert_eq!(
                    head,
                    Some(HeadAt {
                        path: path.clone(),
                        pin: r2.pin
                    }),
                    "{backend}: the head is named"
                );
            }
            other => panic!("{backend}: a version never written is not held, got {other:?}"),
        }
    }
}

/// Saving an assembly into a folder that holds none of its parts
/// carries its closure, transitively, from the store it came from:
/// refused `NotHeld` with nothing written when no source is named, and
/// with the source named every pinned version lands in the versions
/// area, with no head for any part. Across both backends, both ways.
#[test]
fn a_save_into_an_empty_folder_carries_the_closure() {
    use pncad::workspace::{Area, WorkspaceError};
    let part = ws_part_at("ws-closure-part", 1.5);
    let p = ws_ref(&part);
    let (sub, _) = asm2a_assembly("ws-closure-sub", p, 1);
    let s = ws_ref(&sub);
    let (top, _) = asm2a_assembly("ws-closure-top", s, 1);
    let t = ws_ref(&top);
    let pairs = [("directory", "memory"), ("memory", "directory")];
    for (from_backend, to_backend) in pairs {
        let mut backends = ws_backends("closure");
        let (_, mem) = backends.pop().expect("memory");
        let (_dir, disk) = backends.pop().expect("directory");
        let (mut src, mut dst) = if from_backend == "directory" {
            (disk, mem)
        } else {
            (mem, disk)
        };
        src.save_at(
            &part,
            "part.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the part saves");
        src.save_at(
            &sub,
            "sub.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the sub-assembly saves");
        let label = format!("{from_backend} to {to_backend}");

        match dst.save_at(
            &top,
            "top.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        ) {
            Err(WorkspaceError::NotHeld { id, wanted, head }) => {
                assert_eq!((id, wanted, head), (s.id, s.pin, None), "{label}");
            }
            other => panic!("{label}: no source holds the closure, got {other:?}"),
        }
        assert!(dst.documents().is_empty(), "{label}: nothing was written");
        assert!(
            dst.store()
                .version(Area::Versions, t.pin)
                .expect("reads")
                .is_none(),
            "{label}: not even the version itself"
        );

        dst.save_at(
            &top,
            "top.pncad",
            Replaces::Overwrite,
            &[&src],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the closure comes from the source");
        assert_eq!(
            dst.documents().len(),
            1,
            "{label}: one head, the assembly's"
        );
        for r in [t, s, p] {
            assert!(
                dst.store()
                    .version(Area::Versions, r.pin)
                    .expect("reads")
                    .is_some(),
                "{label}: {} is carried",
                r.pin
            );
            assert!(
                dst.store().marked(r.id, r.pin).expect("reads"),
                "{label}: {} is marked as its document's",
                r.pin
            );
            dst.resolve(&r, Tol::witness())
                .unwrap_or_else(|e| panic!("{label}: {} resolves: {e}", r.pin));
        }
    }
}

/// A save names the head it replaces: a second handle on the same
/// store saving first makes the first handle's save refuse
/// `HeadMoved`, naming both heads and the three ways on, with nothing
/// written; `Overwrite` goes through, and every head stays held. A save
/// naming a head where there is none refuses too. On both backends.
#[test]
fn a_save_refuses_when_another_handle_moved_the_head() {
    use pncad::workspace::{HEAD_MOVED_RECOURSE, Workspace, WorkspaceError};
    for (dir, mut first) in ws_backends("moved") {
        let backend = if dir.is_some() { "directory" } else { "memory" };
        let base = ws_part_at("ws-moved-part", 1.5);
        let r0 = ws_ref(&base);
        first
            .save_at(
                &base,
                "part.pncad",
                Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("the part saves");
        // A second handle: another open of the folder, or a clone of
        // the in-memory store, which shares it.
        let mut second = match &dir {
            Some(dir) => Workspace::open(&dir.0).expect("the folder scans"),
            None => first.clone(),
        };
        let theirs = ws_part_at("ws-moved-part", 2.0);
        second
            .resave(
                &theirs,
                Replaces::Head(r0.pin),
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("the second handle saves over the head it read");

        let ours = ws_part_at("ws-moved-part", 3.0);
        let refused = first.resave(
            &ours,
            Replaces::Head(r0.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        );
        match &refused {
            Err(WorkspaceError::HeadMoved {
                id,
                expected,
                found,
                ..
            }) => {
                assert_eq!(*id, r0.id, "{backend}");
                assert_eq!(*expected, r0.pin, "{backend}: the head this save read");
                assert_eq!(
                    *found,
                    Some(ws_ref(&theirs).pin),
                    "{backend}: the head there now"
                );
            }
            other => panic!("{backend}: a moved head refuses HeadMoved, got {other:?}"),
        }
        let said = refused.expect_err("refused").to_string();
        assert!(said.contains(HEAD_MOVED_RECOURSE), "{backend}: {said}");
        assert_eq!(
            first.head(r0.id, Tol::witness()).expect("reads").1,
            ws_ref(&theirs).pin,
            "{backend}: nothing was written"
        );

        first
            .resave(
                &ours,
                Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("an overwrite replaces whatever head is there");
        for doc in [&base, &theirs, &ours] {
            first
                .resolve(&ws_ref(doc), Tol::witness())
                .unwrap_or_else(|e| panic!("{backend}: every head stays held: {e}"));
        }

        let fresh = ws_doc("ws-moved-fresh").0;
        match first.save_at(
            &fresh,
            "fresh.pncad",
            Replaces::Head(r0.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        ) {
            Err(WorkspaceError::HeadMoved { found: None, .. }) => {}
            other => panic!("{backend}: no head is not the head named, got {other:?}"),
        }
    }
}

/// On disk: a folder of heads with no store resolves its heads and
/// gains a store at its first write, which keeps the head it replaces;
/// a version file holds exactly the version's canonical bytes, under
/// its pin, and a file whose bytes are not that version refuses
/// `VersionHash` when read.
#[test]
fn a_plain_folder_is_adopted_and_a_version_file_is_checked_on_read() {
    use pncad::workspace::{Area, STORE_DIR, Workspace, WorkspaceError};
    let dir = WsDir::new("adopt");
    let base = ws_part_at("ws-adopt-part", 1.5);
    let r0 = ws_ref(&base);
    dir.write(
        "part.pncad",
        &pncad::document::save(&base, Tol::witness()).expect("saves"),
    );
    let mut ws = Workspace::open(&dir.0).expect("the folder scans");
    ws.resolve(&r0, Tol::witness()).expect("a head is held");
    assert!(!dir.0.join(STORE_DIR).exists(), "reading writes no store");

    let next = ws_part_at("ws-adopt-part", 2.5);
    ws.resave(
        &next,
        Replaces::Head(r0.pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the first write");
    let file = Area::Versions.path(&dir.0, r0.pin);
    assert_eq!(
        std::fs::read(&file).expect("the replaced head is kept"),
        pncad::document::canonical_bytes(&base, Tol::witness()).expect("canonical"),
        "a version file is the version's canonical bytes"
    );
    let reopened = Workspace::open(&dir.0).expect("the folder scans");
    assert!(
        reopened
            .resolve(&r0, Tol::witness())
            .expect("the replaced head resolves")
            .bit_eq(&base)
    );

    std::fs::write(&file, b"{}").expect("the file is tampered with");
    match reopened.resolve(&r0, Tol::witness()) {
        Err(WorkspaceError::VersionHash { path, found }) => {
            assert_eq!(path, file);
            assert_eq!(found, pncad::document::ContentPin::of_bytes(b"{}"));
        }
        other => panic!("a tampered version refuses VersionHash, got {other:?}"),
    }
}

/// **A pin is held for a document, not for any document**: the store
/// keeps each version once, by pin, and serves it only under an id
/// marked as holding it or whose head it is. A part's version asked
/// for under another part's id refuses `NotHeld`, naming that part's
/// head; a fork is marked over the versions it shares, so its id
/// serves them. On both backends.
#[test]
fn a_version_is_served_only_under_a_document_that_holds_it() {
    use pncad::workspace::{HeadAt, WorkspaceError};
    for (dir, mut ws) in ws_backends("per-id") {
        let backend = if dir.is_some() { "directory" } else { "memory" };
        let post = ws_part_at("ws-per-id-post", 1.5);
        let shelf = ws_part_at("ws-per-id-shelf", 4.0);
        let (p, s) = (ws_ref(&post), ws_ref(&shelf));
        let post_path = ws
            .save_at(
                &post,
                "post.pncad",
                Replaces::Overwrite,
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("the post saves");
        ws.save_at(
            &shelf,
            "shelf.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the shelf saves");
        let crossed = pncad::document::DocRef {
            id: p.id,
            pin: s.pin,
        };
        match ws.resolve(&crossed, Tol::witness()) {
            Err(WorkspaceError::NotHeld { id, wanted, head }) => {
                assert_eq!((id, wanted), (p.id, s.pin), "{backend}");
                assert_eq!(
                    head,
                    Some(HeadAt {
                        path: post_path.clone(),
                        pin: p.pin
                    }),
                    "{backend}: the post's head is named"
                );
            }
            other => panic!("{backend}: the shelf's version is not the post's, got {other:?}"),
        }
        let unminted = pncad::document::DocRef {
            id: pncad::document::DocumentId::derive("ws-per-id-never"),
            pin: s.pin,
        };
        assert!(
            matches!(
                ws.resolve(&unminted, Tol::witness()),
                Err(WorkspaceError::UnknownId { .. })
            ),
            "{backend}: an id no document has is no document"
        );

        let (fork, _) = ws
            .save_as_new_document(
                &post,
                "fork.pncad",
                &[],
                pncad::workspace::Missing::Refuse,
                Tol::witness(),
            )
            .expect("the fork saves");
        assert!(
            ws.store().marked(fork, p.pin).expect("reads"),
            "{backend}: the fork is marked over the version it shares"
        );
        ws.resave(
            &ws_part_at("ws-per-id-post", 2.5).under_identity(fork),
            Replaces::Head(p.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the fork moves on");
        assert!(
            ws.resolve(
                &pncad::document::DocRef {
                    id: fork,
                    pin: p.pin
                },
                Tol::witness()
            )
            .expect("the fork's first version resolves from the versions area")
            .bit_eq(&post.clone().under_identity(fork)),
            "{backend}"
        );
    }
}

/// **Saving anyway is an act the caller names**: a document pinning a
/// version nothing holds refuses `NotHeld` at every write door under
/// `Missing::Refuse`, with nothing written; under `Missing::Keep` it
/// lands, every pin something holds is carried and resolves, here and
/// in a second store it is saved into, and the pin nothing held still
/// refuses. On both backends.
#[test]
fn a_save_that_keeps_missing_pins_carries_every_held_one() {
    use pncad::workspace::{Missing, Workspace, WorkspaceError};
    for (dir, mut ws) in ws_backends("keep-missing") {
        let backend = if dir.is_some() { "directory" } else { "memory" };
        let part = ws_part_at("ws-keep-part", 1.5);
        let held = ws_ref(&part);
        ws.save_at(
            &part,
            "part.pncad",
            Replaces::Overwrite,
            &[],
            Missing::Refuse,
            Tol::witness(),
        )
        .expect("the part saves");
        let never = ws_ref(&ws_part_at("ws-keep-part", 9.0));
        let (asm, a) = asm2a_instance_at(
            pncad::document::ProfileDoc::empty(
                pncad::document::DocumentId::derive("ws-keep-asm"),
                Tol::witness(),
            ),
            held,
            0.0,
        );
        let (asm, b) = asm2a_instance_at(asm, never, 10.0);
        let asm = product_is(asm, &[a, b]);
        let refused = |r: Result<_, WorkspaceError>, door: &str| match r {
            Err(WorkspaceError::NotHeld { id, wanted, .. }) => {
                assert_eq!((id, wanted), (never.id, never.pin), "{backend}: {door}");
            }
            other => panic!("{backend}: {door} refuses NotHeld, got {other:?}"),
        };
        refused(
            ws.create(&asm, &[], Missing::Refuse, Tol::witness())
                .map(|_| ()),
            "create",
        );
        refused(
            ws.save_at(
                &asm,
                "asm.pncad",
                Replaces::Overwrite,
                &[],
                Missing::Refuse,
                Tol::witness(),
            )
            .map(|_| ()),
            "save_at",
        );
        refused(
            ws.save_as_new_document(&asm, "fork.pncad", &[], Missing::Refuse, Tol::witness())
                .map(|_| ()),
            "save_as_new_document",
        );
        assert_eq!(ws.documents().len(), 1, "{backend}: nothing was written");

        ws.save_at(
            &asm,
            "asm.pncad",
            Replaces::Overwrite,
            &[],
            Missing::Keep,
            Tol::witness(),
        )
        .expect("saved anyway");
        let ev = asm2a_eval(&asm, &ws);
        assert!(
            ev.node_error(a).is_none(),
            "{backend}: the held pin resolves"
        );
        assert!(
            matches!(
                ws.resolve(&never, Tol::witness()),
                Err(WorkspaceError::NotHeld { .. })
            ),
            "{backend}: the pin nothing held is still not held"
        );
        ws.resave(
            &asm,
            Replaces::Head(ws_ref(&asm).pin),
            &[],
            Missing::Keep,
            Tol::witness(),
        )
        .expect("a resave anyway");

        let mut other = Workspace::in_memory();
        other
            .save_at(
                &asm,
                "asm.pncad",
                Replaces::Overwrite,
                &[&ws],
                Missing::Keep,
                Tol::witness(),
            )
            .expect("saved anyway into another store");
        other
            .resolve(&held, Tol::witness())
            .unwrap_or_else(|e| panic!("{backend}: the held pin is carried: {e}"));
        assert!(
            other.resolve(&never, Tol::witness()).is_err(),
            "{backend}: and the one nothing held is not"
        );
    }
}

/// **The store's format file**: written at the first write, naming the
/// layout and the hash; a store whose file names another refuses to
/// open, as does a store holding versions with no format file, and a
/// store directory holding only its lock and temporaries opens.
#[test]
fn a_store_of_another_format_refuses_to_open() {
    use pncad::workspace::{STORE_DIR, STORE_FORMAT, Workspace, WorkspaceError};
    let dir = WsDir::new("format");
    let mut ws = Workspace::open(&dir.0).expect("an empty folder opens");
    ws.save_at(
        &ws_part_at("ws-format-part", 1.5),
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the part saves");
    let format = dir.0.join(STORE_DIR).join("format");
    assert_eq!(
        std::fs::read_to_string(&format).expect("the first write wrote it"),
        STORE_FORMAT
    );

    std::fs::write(&format, "pncad-store 2 blake3\n").expect("writes");
    match Workspace::open(&dir.0) {
        Err(WorkspaceError::StoreFormat { path, found }) => {
            assert_eq!(path, format);
            assert_eq!(found.as_deref(), Some("pncad-store 2 blake3"));
        }
        other => panic!("another format refuses, got {other:?}"),
    }
    std::fs::remove_file(&format).expect("removes");
    match Workspace::open(&dir.0) {
        Err(WorkspaceError::StoreFormat { found: None, .. }) => {}
        other => panic!("versions with no format file refuse, got {other:?}"),
    }

    let bare = WsDir::new("format-bare");
    std::fs::create_dir_all(bare.0.join(STORE_DIR).join("tmp")).expect("creates");
    std::fs::write(bare.0.join(STORE_DIR).join("lock"), "").expect("writes");
    Workspace::open(&bare.0).expect("a store holding nothing opens");
}

/// **A bad file under a version's name is no version, and a write
/// heals it**: a file holding ANOTHER valid version's bytes refuses
/// `VersionHash` when nothing else holds the version it is named for;
/// an empty file under the head's own version is passed over for the
/// head; and a write door that has the true bytes writes them over
/// both, through the temporary, which it leaves nowhere.
#[test]
fn a_bad_version_file_is_refused_served_around_and_repaired() {
    use pncad::workspace::{Area, STORE_DIR, Workspace, WorkspaceError};
    let dir = WsDir::new("heal");
    let mut ws = Workspace::open(&dir.0).expect("opens");
    let one = ws_part_at("ws-heal-part", 1.5);
    let two = ws_part_at("ws-heal-part", 2.5);
    let (r1, r2) = (ws_ref(&one), ws_ref(&two));
    ws.save_at(
        &one,
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("saves");
    ws.resave(
        &two,
        Replaces::Head(r1.pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("resaves");
    let (f1, f2) = (
        Area::Versions.path(&dir.0, r1.pin),
        Area::Versions.path(&dir.0, r2.pin),
    );
    let true1 = std::fs::read(&f1).expect("reads");

    // A valid version under the wrong name: the case the hash is for.
    std::fs::copy(&f2, &f1).expect("tampers");
    match ws.resolve(&r1, Tol::witness()) {
        Err(WorkspaceError::VersionHash { path, found }) => {
            assert_eq!((path, found), (f1.clone(), r2.pin));
        }
        other => panic!("another version under this name refuses, got {other:?}"),
    }
    // An empty file under the head's version: the head serves it.
    std::fs::write(&f2, b"").expect("tampers");
    assert!(
        ws.resolve(&r2, Tol::witness())
            .expect("the head is that version")
            .bit_eq(&two)
    );

    // Saving the first version again writes its true bytes over the bad
    // file, and keeps the replaced head's true bytes over the empty one.
    ws.resave(
        &one,
        Replaces::Head(r2.pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the write door repairs");
    assert_eq!(std::fs::read(&f1).expect("reads"), true1);
    assert_eq!(
        pncad::document::ContentPin::of_bytes(&std::fs::read(&f2).expect("reads")),
        r2.pin
    );
    let reopened = Workspace::open(&dir.0).expect("opens");
    for (r, doc) in [(r1, &one), (r2, &two)] {
        assert!(
            reopened
                .resolve(&r, Tol::witness())
                .expect("resolves")
                .bit_eq(doc)
        );
    }
    let tmp = dir.0.join(STORE_DIR).join("tmp");
    assert_eq!(
        std::fs::read_dir(&tmp)
            .expect("the store made its temporaries' folder")
            .count(),
        0,
        "no temporary is left"
    );
}

/// **A write door reads the folder, not the handle's scan**: a handle
/// opened before another wrote a document re-saves it by the head it
/// names, and an overwrite of a head put in the folder by hand keeps
/// that head. A head that does not read as a version is not replaced.
#[test]
fn a_long_lived_handle_writes_over_the_folder_as_it_stands() {
    use pncad::workspace::{Workspace, WorkspaceError};
    let dir = WsDir::new("long-lived");
    let mut early = Workspace::open(&dir.0).expect("opens");
    let mut late = Workspace::open(&dir.0).expect("opens");
    let one = ws_part_at("ws-long-part", 1.5);
    let r1 = ws_ref(&one);
    late.save_at(
        &one,
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("saves");
    let two = ws_part_at("ws-long-part", 2.5);
    early
        .resave(
            &two,
            Replaces::Head(r1.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the early handle finds the head the late one wrote");

    let hand = ws_part_at("ws-long-hand", 1.5);
    dir.write(
        "hand.pncad",
        &pncad::document::save(&hand, Tol::witness()).expect("saves"),
    );
    early
        .save_at(
            &ws_part_at("ws-long-hand", 3.0),
            "hand.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("an overwrite of a head put there by hand");
    assert!(
        early
            .resolve(&ws_ref(&hand), Tol::witness())
            .expect("the hand-placed head is kept")
            .bit_eq(&hand)
    );

    let broken = format!(
        "{}\nnot a document\n",
        pncad::document::save(&one, Tol::witness())
            .expect("saves")
            .lines()
            .next()
            .expect("the id line")
    );
    let file = dir.write("part.pncad", &broken);
    match early.resave(
        &one,
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    ) {
        Err(WorkspaceError::WouldDropHead { path, .. }) => assert_eq!(path, file),
        other => panic!("a head that does not read is not replaced, got {other:?}"),
    }
    assert_eq!(std::fs::read_to_string(&file).expect("reads"), broken);
}

/// **A store's writes, recorded**, over memory: each version, mark,
/// format and head write in order, and version writes refused while a
/// row asks.
#[derive(Debug)]
struct Recording {
    inner: pncad::workspace::MemoryBackend,
    log: std::sync::Mutex<Vec<String>>,
    refuse_versions: std::sync::atomic::AtomicBool,
}

impl Recording {
    fn new() -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            inner: pncad::workspace::MemoryBackend::unrooted(),
            log: std::sync::Mutex::new(Vec::new()),
            refuse_versions: std::sync::atomic::AtomicBool::new(false),
        })
    }

    /// The writes since the last call.
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut *self.log.lock().expect("the log"))
    }

    fn record(&self, event: String) {
        self.log.lock().expect("the log").push(event);
    }
}

impl pncad::workspace::Backend for Recording {
    fn root(&self) -> &std::path::Path {
        self.inner.root()
    }
    fn dir(&self) -> Option<&std::path::Path> {
        self.inner.dir()
    }
    fn heads(&self) -> Result<Vec<std::path::PathBuf>, pncad::workspace::WorkspaceError> {
        self.inner.heads()
    }
    fn read_head(
        &self,
        path: &std::path::Path,
    ) -> Result<String, pncad::workspace::WorkspaceError> {
        self.inner.read_head(path)
    }
    fn write_head(
        &self,
        path: &std::path::Path,
        text: &str,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record(format!("head {}", path.display()));
        self.inner.write_head(path, text)
    }
    fn version(
        &self,
        area: pncad::workspace::Area,
        pin: pncad::document::ContentPin,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.inner.version(area, pin)
    }
    fn write_version(
        &self,
        area: pncad::workspace::Area,
        pin: pncad::document::ContentPin,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        if self
            .refuse_versions
            .load(std::sync::atomic::Ordering::SeqCst)
        {
            return Err(pncad::workspace::WorkspaceError::Io {
                path: area.path(self.root(), pin),
                kind: std::io::ErrorKind::StorageFull,
                message: "refused by the row".to_owned(),
            });
        }
        self.record(format!("version {pin}"));
        self.inner.write_version(area, pin, bytes)
    }
    fn file(
        &self,
        name: pncad::document::FileHash,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.inner.file(name)
    }
    fn write_file(
        &self,
        name: pncad::document::FileHash,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record(format!("file {name}"));
        self.inner.write_file(name, bytes)
    }
    fn marked(
        &self,
        id: pncad::document::DocumentId,
        pin: pncad::document::ContentPin,
    ) -> Result<bool, pncad::workspace::WorkspaceError> {
        self.inner.marked(id, pin)
    }
    fn mark(
        &self,
        id: pncad::document::DocumentId,
        pin: pncad::document::ContentPin,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record(format!("mark {id} {pin}"));
        self.inner.mark(id, pin)
    }
    fn format(&self) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.inner.format()
    }
    fn write_format(&self, bytes: &[u8]) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record("format".to_owned());
        self.inner.write_format(bytes)
    }
    fn node(
        &self,
        id: pncad::document::DocumentId,
        node: pncad::workspace::NodeId,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.inner.node(id, node)
    }
    fn write_node(
        &self,
        id: pncad::document::DocumentId,
        node: pncad::workspace::NodeId,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record(format!("node {node}"));
        self.inner.write_node(id, node, bytes)
    }
    fn nodes(
        &self,
        id: pncad::document::DocumentId,
    ) -> Result<Vec<pncad::workspace::NodeId>, pncad::workspace::WorkspaceError> {
        self.inner.nodes(id)
    }
    fn cursor(
        &self,
        id: pncad::document::DocumentId,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.inner.cursor(id)
    }
    fn write_cursor(
        &self,
        id: pncad::document::DocumentId,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.record(format!("cursor {id}"));
        self.inner.write_cursor(id, bytes)
    }
    fn forget_state(
        &self,
        pin: pncad::document::ContentPin,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.inner.forget_state(pin)
    }
    fn holds_any(&self) -> Result<bool, pncad::workspace::WorkspaceError> {
        self.inner.holds_any()
    }
    fn lock(&self) -> Result<pncad::workspace::StoreLock<'_>, pncad::workspace::WorkspaceError> {
        self.inner.lock()
    }
}

/// **The order and the count of a store's writes**: every save writes
/// its head last and once, after every version and mark it owes; a
/// version file, once held, is never written again, by a resave of the
/// same content, an assembly pinning it or a fork sharing it, which
/// only marks it.
#[test]
fn a_version_is_written_once_and_every_head_after_its_versions() {
    let rec = Recording::new();
    let mut ws = pncad::workspace::Workspace::over(rec.clone()).expect("an empty store");
    let part = ws_part_at("ws-rec-part", 1.5);
    let p = ws_ref(&part);
    let (asm, _) = asm2a_assembly("ws-rec-asm", p, 2);
    let ends_on_its_head = |log: &[String], what: &str| {
        let heads: Vec<usize> = (0..log.len())
            .filter(|&i| log[i].starts_with("head "))
            .collect();
        assert_eq!(
            heads,
            vec![log.len() - 1],
            "{what}: one head write, last: {log:?}"
        );
    };

    ws.save_at(
        &part,
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("saves");
    let log = rec.take();
    ends_on_its_head(&log, "the first save");
    assert_eq!(log.first().map(String::as_str), Some("format"), "{log:?}");
    assert!(log.contains(&format!("version {}", p.pin)), "{log:?}");

    ws.resave(
        &part,
        Replaces::Head(p.pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("resaves");
    let log = rec.take();
    ends_on_its_head(&log, "a resave of the same content");
    assert_eq!(log.len(), 1, "nothing but the head: {log:?}");

    ws.save_at(
        &asm,
        "asm.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the assembly saves");
    let log = rec.take();
    ends_on_its_head(&log, "the assembly");
    assert!(
        !log.contains(&format!("version {}", p.pin)),
        "the part's version is held: {log:?}"
    );

    let (fork, _) = ws
        .save_as_new_document(
            &part,
            "fork.pncad",
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("forks");
    let log = rec.take();
    ends_on_its_head(&log, "the fork");
    assert_eq!(
        log[..log.len() - 1],
        [format!("mark {fork} {}", p.pin)],
        "the fork marks the shared version and writes no version"
    );
}

/// **A refused version write leaves the head as it was**: the head is
/// written only after every version, so a store that refuses a version
/// write refuses the save with the folder's head untouched.
#[test]
fn a_refused_version_write_leaves_the_head_as_it_was() {
    use pncad::workspace::WorkspaceError;
    let rec = Recording::new();
    let mut ws = pncad::workspace::Workspace::over(rec.clone()).expect("an empty store");
    let one = ws_part_at("ws-refuse-part", 1.5);
    let r1 = ws_ref(&one);
    let path = ws
        .save_at(
            &one,
            "part.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("saves");
    let text = rec.read_head_text(&path);
    rec.refuse_versions
        .store(true, std::sync::atomic::Ordering::SeqCst);
    match ws.resave(
        &ws_part_at("ws-refuse-part", 2.5),
        Replaces::Head(r1.pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    ) {
        Err(WorkspaceError::Io { .. }) => {}
        other => panic!("the refused write refuses the save, got {other:?}"),
    }
    assert_eq!(rec.read_head_text(&path), text, "the head is as it was");
}

impl Recording {
    fn read_head_text(&self, path: &std::path::Path) -> String {
        pncad::workspace::Backend::read_head(&self.inner, path).expect("the head reads")
    }
}

/// **A replaced head keeps what it pins**: an assembly put in the folder
/// by hand, pinning a part put there by hand, is replaced by a save;
/// the store keeps the assembly's old version and, from the part's
/// head, the part's version it pins, marked as the part's.
#[test]
fn a_replaced_head_keeps_its_closure() {
    let rec = Recording::new();
    let part = ws_part_at("ws-adopt-closure-part", 1.5);
    let p = ws_ref(&part);
    let (asm, _) = asm2a_assembly("ws-adopt-closure-asm", p, 1);
    for (name, doc) in [("part.pncad", &part), ("asm.pncad", &asm)] {
        pncad::workspace::Backend::write_head(
            &rec.inner,
            std::path::Path::new(name),
            &pncad::document::save(doc, Tol::witness()).expect("saves"),
        )
        .expect("put there by hand");
    }
    let mut ws = pncad::workspace::Workspace::over(rec.clone()).expect("scans");
    let empty = pncad::document::ProfileDoc::empty(asm.id(), Tol::witness());
    ws.resave(
        &empty,
        Replaces::Head(ws_ref(&asm).pin),
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the assembly is replaced");
    let store = ws.store();
    for r in [p, ws_ref(&asm)] {
        assert!(
            store.marked(r.id, r.pin).expect("reads"),
            "{} is marked",
            r.pin
        );
        assert!(
            store
                .version(pncad::workspace::Area::Versions, r.pin)
                .expect("reads")
                .is_some(),
            "{} is kept",
            r.pin
        );
    }
}

/// **A store on disk that is slow to read a head**, so two writers
/// racing on one head both read it before either writes, unless the
/// store's lock keeps them apart.
#[derive(Debug)]
struct Slow(pncad::workspace::DirBackend);

impl pncad::workspace::Backend for Slow {
    fn root(&self) -> &std::path::Path {
        self.0.root()
    }
    fn dir(&self) -> Option<&std::path::Path> {
        self.0.dir()
    }
    fn heads(&self) -> Result<Vec<std::path::PathBuf>, pncad::workspace::WorkspaceError> {
        self.0.heads()
    }
    fn read_head(
        &self,
        path: &std::path::Path,
    ) -> Result<String, pncad::workspace::WorkspaceError> {
        let text = self.0.read_head(path);
        std::thread::sleep(std::time::Duration::from_millis(25));
        text
    }
    fn write_head(
        &self,
        path: &std::path::Path,
        text: &str,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_head(path, text)
    }
    fn version(
        &self,
        area: pncad::workspace::Area,
        pin: pncad::document::ContentPin,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.0.version(area, pin)
    }
    fn write_version(
        &self,
        area: pncad::workspace::Area,
        pin: pncad::document::ContentPin,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_version(area, pin, bytes)
    }
    fn file(
        &self,
        name: pncad::document::FileHash,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.0.file(name)
    }
    fn write_file(
        &self,
        name: pncad::document::FileHash,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_file(name, bytes)
    }
    fn marked(
        &self,
        id: pncad::document::DocumentId,
        pin: pncad::document::ContentPin,
    ) -> Result<bool, pncad::workspace::WorkspaceError> {
        self.0.marked(id, pin)
    }
    fn mark(
        &self,
        id: pncad::document::DocumentId,
        pin: pncad::document::ContentPin,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.mark(id, pin)
    }
    fn format(&self) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.0.format()
    }
    fn write_format(&self, bytes: &[u8]) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_format(bytes)
    }
    fn node(
        &self,
        id: pncad::document::DocumentId,
        node: pncad::workspace::NodeId,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.0.node(id, node)
    }
    fn write_node(
        &self,
        id: pncad::document::DocumentId,
        node: pncad::workspace::NodeId,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_node(id, node, bytes)
    }
    fn nodes(
        &self,
        id: pncad::document::DocumentId,
    ) -> Result<Vec<pncad::workspace::NodeId>, pncad::workspace::WorkspaceError> {
        self.0.nodes(id)
    }
    fn cursor(
        &self,
        id: pncad::document::DocumentId,
    ) -> Result<Option<Vec<u8>>, pncad::workspace::WorkspaceError> {
        self.0.cursor(id)
    }
    fn write_cursor(
        &self,
        id: pncad::document::DocumentId,
        bytes: &[u8],
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.write_cursor(id, bytes)
    }
    fn forget_state(
        &self,
        pin: pncad::document::ContentPin,
    ) -> Result<(), pncad::workspace::WorkspaceError> {
        self.0.forget_state(pin)
    }
    fn holds_any(&self) -> Result<bool, pncad::workspace::WorkspaceError> {
        self.0.holds_any()
    }
    fn lock(&self) -> Result<pncad::workspace::StoreLock<'_>, pncad::workspace::WorkspaceError> {
        self.0.lock()
    }
}

/// **Two writers naming one head land one**: two handles on one folder,
/// each in its own thread over its own open of the store, both save
/// over the head they read. The store's lock holds the head check and
/// the head write together, so exactly one lands and the other refuses
/// `HeadMoved`. Without the lock both read the head before either
/// writes, and both land.
#[test]
fn two_writers_naming_one_head_land_one() {
    use pncad::workspace::{DirBackend, Workspace, WorkspaceError};
    let dir = WsDir::new("race");
    let base = ws_part_at("ws-race-part", 1.5);
    let r0 = ws_ref(&base);
    Workspace::open(&dir.0)
        .expect("opens")
        .save_at(
            &base,
            "part.pncad",
            Replaces::Overwrite,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("saves");
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let writers: Vec<_> = [2.0, 3.0]
        .into_iter()
        .map(|height| {
            let root = dir.0.clone();
            let barrier = std::sync::Arc::clone(&barrier);
            std::thread::spawn(move || {
                let mut ws = Workspace::over(std::sync::Arc::new(Slow(DirBackend::new(root))))
                    .expect("scans");
                let doc = ws_part_at("ws-race-part", height);
                barrier.wait();
                ws.resave(
                    &doc,
                    Replaces::Head(r0.pin),
                    &[],
                    pncad::workspace::Missing::Refuse,
                    Tol::witness(),
                )
            })
        })
        .collect();
    let results: Vec<_> = writers
        .into_iter()
        .map(|w| w.join().expect("the writer runs"))
        .collect();
    let landed = results.iter().filter(|r| r.is_ok()).count();
    let moved = results
        .iter()
        .filter(|r| matches!(r, Err(WorkspaceError::HeadMoved { .. })))
        .count();
    assert_eq!((landed, moved), (1, 1), "{results:?}");
}

/// **The two backends keep one contract**, run against each: a head is
/// a `*.pncad` file directly in the root; a file that is not there reads
/// as `None` (a head as `NotFound`); writes read back; a store holds
/// something once a version is written; and the lock is taken again
/// once released.
#[test]
fn the_two_backends_keep_one_contract() {
    use pncad::workspace::{Area, Backend, DirBackend, MemoryBackend, WorkspaceError};
    let dir = WsDir::new("contract");
    let backends: Vec<Box<dyn Backend>> = vec![
        Box::new(DirBackend::new(dir.0.clone())),
        Box::new(MemoryBackend::new(std::path::PathBuf::from("mem"))),
    ];
    let bytes = b"a version".to_vec();
    let pin = pncad::document::ContentPin::of_bytes(&bytes);
    let id = pncad::document::DocumentId::derive("ws-contract");
    for store in backends {
        let root = store.root().to_path_buf();
        let label = format!("{store:?}");
        assert_eq!(
            store.heads().expect("lists"),
            Vec::<std::path::PathBuf>::new(),
            "{label}"
        );
        let head = root.join("a.pncad");
        store.write_head(&head, "text").expect("writes");
        store
            .write_head(&root.join("notes.txt"), "not a head")
            .expect("writes");
        if root.is_dir() {
            std::fs::create_dir_all(root.join("sub")).expect("creates");
            std::fs::create_dir_all(root.join("folder.pncad")).expect("creates");
        }
        store
            .write_head(&root.join("sub").join("b.pncad"), "not a head")
            .expect("writes");
        assert_eq!(store.heads().expect("lists"), vec![head.clone()], "{label}");
        assert_eq!(store.read_head(&head).expect("reads"), "text", "{label}");
        match store.read_head(&root.join("absent.pncad")) {
            Err(WorkspaceError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            }) => {}
            other => panic!("{label}: an absent head is NotFound, got {other:?}"),
        }

        assert_eq!(
            store.version(Area::Versions, pin).expect("reads"),
            None,
            "{label}"
        );
        assert!(!store.holds_any().expect("reads"), "{label}");
        store
            .write_version(Area::Versions, pin, &bytes)
            .expect("writes");
        assert_eq!(
            store.version(Area::Versions, pin).expect("reads"),
            Some(bytes.clone()),
            "{label}"
        );
        assert_eq!(
            store.version(Area::History, pin).expect("reads"),
            None,
            "{label}"
        );
        assert!(store.holds_any().expect("reads"), "{label}");

        let file = pncad::document::FileHash::of_bytes(b"a font");
        assert_eq!(store.file(file).expect("reads"), None, "{label}");
        store.write_file(file, b"a font").expect("writes");
        assert_eq!(
            store.file(file).expect("reads"),
            Some(b"a font".to_vec()),
            "{label}"
        );

        assert!(!store.marked(id, pin).expect("reads"), "{label}");
        store.mark(id, pin).expect("marks");
        assert!(store.marked(id, pin).expect("reads"), "{label}");

        assert_eq!(store.format().expect("reads"), None, "{label}");
        store.write_format(b"f").expect("writes");
        assert_eq!(
            store.format().expect("reads"),
            Some(b"f".to_vec()),
            "{label}"
        );

        let node = pncad::workspace::NodeId::of_bytes(b"a node");
        assert_eq!(store.nodes(id).expect("lists"), vec![], "{label}");
        assert_eq!(store.node(id, node).expect("reads"), None, "{label}");
        store.write_node(id, node, b"a node").expect("writes");
        let elsewhere = pncad::document::DocumentId::derive("ws-contract-other");
        store
            .write_node(elsewhere, node, b"a node")
            .expect("writes");
        assert_eq!(store.nodes(id).expect("lists"), vec![node], "{label}");
        assert_eq!(
            store.node(id, node).expect("reads"),
            Some(b"a node".to_vec()),
            "{label}"
        );
        assert_eq!(store.cursor(id).expect("reads"), None, "{label}");
        store.write_cursor(id, b"one").expect("writes");
        store.write_cursor(id, b"two").expect("writes over");
        assert_eq!(
            store.cursor(id).expect("reads"),
            Some(b"two".to_vec()),
            "{label}: a cursor is the one file written over"
        );

        drop(store.lock().expect("locks"));
        drop(store.lock().expect("locks again"));
    }
    // On disk, a file in a nodes directory not named as a node is no
    // node, and the cursors are ignored by the one entry the store
    // writes.
    let nodes = pncad::workspace::store::node_path(
        &dir.0,
        id,
        pncad::workspace::NodeId::of_bytes(b"a node"),
    );
    std::fs::write(nodes.with_file_name(".DS_Store"), b"x").expect("writes");
    assert_eq!(
        DirBackend::new(dir.0.clone())
            .nodes(id)
            .expect("lists")
            .len(),
        1,
        "a stray file is not a node"
    );
    let ignore = dir.0.join(pncad::workspace::STORE_DIR).join(".gitignore");
    assert_eq!(
        std::fs::read_to_string(&ignore).expect("the ignore file is written with the first cursor"),
        pncad::workspace::STORE_IGNORE
    );
    // The user's lines stay; the cursors' line is added where it lacks.
    std::fs::write(&ignore, "/history/\n/cursors/\n").expect("writes");
    DirBackend::new(dir.0.clone())
        .write_cursor(id, b"three")
        .expect("writes");
    assert_eq!(
        std::fs::read_to_string(&ignore).expect("reads"),
        "/history/\n/cursors/\n",
        "an ignore file with the cursors' line is not written over"
    );
    std::fs::write(&ignore, "/history/").expect("writes");
    DirBackend::new(dir.0.clone())
        .write_cursor(id, b"four")
        .expect("writes");
    assert_eq!(
        std::fs::read_to_string(&ignore).expect("reads"),
        "/history/\n/cursors/\n",
        "the cursors' line is added, the user's kept"
    );
    // On disk, a directory under a version's name is not a version.
    let other = pncad::document::ContentPin::of_bytes(b"other");
    std::fs::create_dir_all(Area::Versions.path(&dir.0, other)).expect("creates");
    assert!(
        DirBackend::new(dir.0.clone())
            .version(Area::Versions, other)
            .is_err(),
        "a directory refuses to read as a version"
    );
}

// ---- The files that a version names ----

/// `doc` with the font of `bytes`, which no reader reads, as the variable
/// `face`.
fn ws_with_font(doc: &pncad::document::ProfileDoc, bytes: &[u8]) -> pncad::document::ProfileDoc {
    use pncad::document::{DocEdit, File, Font, ReaderId, VarDecl, VarName, apply};
    let edit = DocEdit::DeclareVar {
        name: VarName::from_static("face"),
        def: VarDecl::Font(Font {
            reader: ReaderId([7; 32]),
            file: File::new(bytes),
        }),
    };
    apply(doc, &edit, Tol::witness()).expect("applies").doc
}

/// **A version is held with its files**: they are written before it, once
/// for all the versions that name one, and it resolves whole after its
/// head has moved on, from the folder and from another that took it.
#[test]
fn a_stored_version_keeps_the_font_that_it_names() {
    use pncad::document::{DocRef, FileHash, content_pin};
    use pncad::workspace::{
        Area, Backend, Missing, Replaces, Workspace, WorkspaceError, version_of,
    };
    let tol = Tol::witness();
    let rec = Recording::new();
    let mut ws = Workspace::over(rec.clone()).expect("the store reads");
    let old = ws_with_font(&ws_part_at("ws-font", 1.0), b"one font");
    let new = ws_with_font(&ws_part_at("ws-font", 2.0), b"one font");
    let name = FileHash::of_bytes(b"one font");
    let pin = content_pin(&old, tol).expect("pins");

    ws.create(&old, &[], Missing::Refuse, tol).expect("creates");
    let wrote = rec.take();
    let at = |event: &str| wrote.iter().position(|wrote| wrote == event);
    let file = at(&format!("file {name}")).expect("the file is written");
    assert!(file < at(&format!("version {pin}")).expect("the version is written"));
    ws.resave(&new, Replaces::Overwrite, &[], Missing::Refuse, tol)
        .expect("saves");
    let wrote = rec.take();
    assert!(
        wrote.iter().all(|event| !event.starts_with("file ")),
        "a file that the store holds is not written again: {wrote:?}"
    );

    let doc_ref = DocRef { id: old.id(), pin };
    assert_eq!(ws.resolve(&doc_ref, tol).expect("resolves"), old);
    let bytes = |doc| {
        let version = version_of(doc, tol).expect("pins");
        version.files()[&name].bytes().to_vec()
    };
    assert_eq!(
        bytes(&ws.resolve(&doc_ref, tol).expect("resolves")),
        b"one font"
    );

    // The file gone bad: the version refuses and names it, and a save of
    // that version writes the file again.
    rec.write_file(name, b"other bytes").expect("writes");
    match ws.resolve(&doc_ref, tol) {
        Err(WorkspaceError::Load { path, error }) => {
            assert_eq!(path, Area::Versions.path(rec.root(), pin));
            assert_eq!(
                *error,
                pncad::document::PersistError::FileMissing { file: name }
            );
        }
        other => panic!("not refused: {other:?}"),
    }
    ws.resave(&old, Replaces::Overwrite, &[], Missing::Refuse, tol)
        .expect("saves");
    assert_eq!(rec.file(name).expect("reads"), Some(b"one font".to_vec()));
    assert_eq!(ws.resolve(&doc_ref, tol).expect("resolves"), old);
}

/// **A part put in its assembly's place keeps its words and its font**,
/// the font byte for byte.
#[test]
fn an_inlined_part_keeps_its_text_and_its_font() {
    use pncad::document::{DocEdit, FileHash, VarDecl, VarName, apply, inline};
    use pncad::workspace::{Missing, Workspace};
    let tol = Tol::witness();
    let part = ws_with_font(&ws_part_at("ws-lettered", 1.0), b"one font");
    let edit = DocEdit::DeclareVar {
        name: VarName::from_static("word"),
        def: VarDecl::text("R2"),
    };
    let part = apply(&part, &edit, tol).expect("applies").doc;
    let mut ws = Workspace::in_memory();
    ws.create(&part, &[], Missing::Refuse, tol)
        .expect("creates");
    let (assembly, ids) = asm2a_assembly("ws-lettered-in", ws_ref(&part), 1);
    let parts: std::sync::Arc<dyn pncad::document::PartResolver> = std::sync::Arc::new(ws);
    let inlined = inline(&assembly, ids[0], &parts, tol).expect("inlines").doc;
    let words: Vec<_> = (inlined.vars().values())
        .filter_map(|var| var.def().text())
        .map(pncad::document::Text::as_str)
        .collect();
    assert_eq!(words, ["R2"]);
    let files = inlined.files();
    let held: Vec<_> = files
        .iter()
        .map(|(name, file)| (*name, &**file.bytes()))
        .collect();
    assert_eq!(held, [(FileHash::of_bytes(b"one font"), &b"one font"[..])]);
}

/// **An undo state is held with its files too**, though no saved head has
/// named them.
#[test]
fn a_history_state_keeps_the_font_that_it_names() {
    use pncad::workspace::{HistoryArea, HistoryNode, version_of};
    let tol = Tol::witness();
    let area = HistoryArea::in_memory();
    let doc = ws_with_font(&ws_part_at("hist-font", 1.0), b"one font");
    let version = version_of(&doc, tol).expect("pins");
    let node = HistoryNode {
        id: doc.id(),
        parent: None,
        pin: version.pin(),
    };
    area.write(&node, &version).expect("writes");
    assert_eq!(
        area.state(doc.id(), version.pin(), tol).expect("reads"),
        doc
    );
    assert_eq!(
        area.state_bytes(doc.id(), version.pin()).expect("reads"),
        version
    );
}

/// An undo state whose font has gone bad refuses by the file's name, and not
/// as a state that is nowhere.
#[test]
fn a_history_state_whose_font_went_bad_names_it() {
    use pncad::document::{FileHash, PersistError};
    use pncad::workspace::{HistoryArea, HistoryNode, WorkspaceError, store, version_of};
    let tol = Tol::witness();
    let dir = WsDir::new("hist-bad-font");
    let area = HistoryArea::open(&dir.0).expect("opens");
    let doc = ws_with_font(&ws_part_at("hist-bad-font", 1.0), b"one font");
    let version = version_of(&doc, tol).expect("pins");
    let node = HistoryNode {
        id: doc.id(),
        parent: None,
        pin: version.pin(),
    };
    area.write(&node, &version).expect("writes");
    let file = FileHash::of_bytes(b"one font");
    std::fs::write(store::file_path(&dir.0, file), b"other bytes").expect("writes");
    match area.state(doc.id(), version.pin(), tol) {
        Err(WorkspaceError::Load { error, .. }) => {
            assert_eq!(*error, PersistError::FileMissing { file });
        }
        other => panic!("not refused: {other:?}"),
    }
}

// ---- The history area: nodes, states and the cursor ----

/// **A node is named by its bytes, and spelled one way**: its bytes
/// parse back to it, any other spelling of it is no node, and a document
/// that returns to a version from another parent makes another node.
#[test]
fn a_history_node_is_named_by_its_bytes_and_spelled_one_way() {
    use pncad::workspace::{HistoryNode, NodeId};
    let id = pncad::document::DocumentId::derive("hist-node");
    let a = pncad::document::ContentPin::of_bytes(b"a");
    let b = pncad::document::ContentPin::of_bytes(b"b");
    let root = HistoryNode {
        id,
        parent: None,
        pin: a,
    };
    let child = HistoryNode {
        id,
        parent: Some(root.name()),
        pin: b,
    };
    let back = HistoryNode {
        id,
        parent: Some(child.name()),
        pin: a,
    };
    for node in [root, child, back] {
        assert_eq!(
            HistoryNode::parse(&node.bytes()),
            Some(node),
            "{node:?} reads back"
        );
        assert_eq!(
            node.name(),
            NodeId::of_bytes(&node.bytes()),
            "named by its bytes"
        );
    }
    assert_ne!(
        root.name(),
        back.name(),
        "a return to a version is a new node"
    );
    let text = String::from_utf8(child.bytes()).expect("text");
    for other in [
        text.trim_end().to_owned(),
        format!("{text}\n"),
        text.to_uppercase(),
        text.replace("parent ", "parent  "),
    ] {
        assert_eq!(
            HistoryNode::parse(other.as_bytes()),
            None,
            "{other:?} is no node"
        );
    }
}

/// **Where a reopen attaches**, over a store holding a root at version
/// A, its child at B, and a return to A under that child: the cursor's
/// node where it pins the head; else the one node pinning the head;
/// else the smallest name of those that do; and none for a version no
/// node pins.
#[test]
fn a_history_attaches_at_the_cursor_then_the_one_node_then_the_smallest() {
    use pncad::workspace::{HistoryArea, HistoryNode, Version};
    let area = HistoryArea::in_memory();
    let tol = Tol::witness();
    let state = |h| Version::of(&ws_part_at("hist-attach", h), tol).expect("pins");
    let (a, b, c) = (state(1.0), state(2.0), state(3.0));
    let id = ws_part_at("hist-attach", 1.0).id();
    let write = |parent, version: &Version| {
        let node = HistoryNode {
            id,
            parent,
            pin: version.pin(),
        };
        area.write(&node, version).expect("writes")
    };
    let root = write(None, &a);
    let child = write(Some(root), &b);
    let back = write(Some(child), &a);
    let attach = |pin| area.attach(id, pin).expect("reads");

    assert_eq!(attach(b.pin()).nodes.len(), 3, "every node of the document");
    assert_eq!(
        attach(b.pin()).at,
        Some(child),
        "the one node pinning the head"
    );
    assert_eq!(
        attach(a.pin()).at,
        Some(root.min(back)),
        "the smallest of two"
    );
    area.set_cursor(id, root.max(back)).expect("sets");
    assert_eq!(
        attach(a.pin()).at,
        Some(root.max(back)),
        "the cursor's node"
    );
    area.set_cursor(id, child).expect("sets");
    assert_eq!(
        attach(a.pin()).at,
        Some(root.min(back)),
        "a cursor on a node that is not the head's is passed over"
    );
    assert_eq!(attach(c.pin()).at, None, "a head the store has never seen");
    let other = pncad::document::DocumentId::derive("hist-attach-other");
    assert!(
        area.nodes(other).expect("reads").held.is_empty(),
        "nodes are per document"
    );
}

/// **A state is written where neither area holds it, and a node once**:
/// a node whose state a saved head already put in the versions area
/// writes only the node, a new state goes to the history area, and a
/// node written again writes nothing. Either area serves a state.
#[test]
fn a_history_state_is_written_where_neither_area_holds_it() {
    use pncad::workspace::{Area, Backend, HistoryArea, HistoryNode, Version, WorkspaceError};
    let rec = Recording::new();
    let tol = Tol::witness();
    let saved = ws_part_at("hist-state", 1.0);
    let edited = ws_part_at("hist-state", 2.0);
    let mut ws = pncad::workspace::Workspace::over(rec.clone()).expect("an empty store");
    ws.save_at(
        &saved,
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("saves");
    rec.take();
    let area = HistoryArea::over(rec.clone()).expect("the store reads");
    let head = Version::of(&saved, tol).expect("pins");
    let next = Version::of(&edited, tol).expect("pins");
    let root = HistoryNode {
        id: saved.id(),
        parent: None,
        pin: head.pin(),
    };
    let name = area.write(&root, &head).expect("writes");
    assert_eq!(rec.take(), vec![format!("node {name}")], "only the node");
    let child = HistoryNode {
        id: saved.id(),
        parent: Some(name),
        pin: next.pin(),
    };
    let child_name = area.write(&child, &next).expect("writes");
    assert_eq!(
        rec.take(),
        vec![
            format!("version {}", next.pin()),
            format!("node {child_name}")
        ],
        "a new state, then its node"
    );
    area.write(&child, &next).expect("writes again");
    assert_eq!(rec.take(), Vec::<String>::new(), "a node is written once");
    // A save that puts a state into the versions area takes it out of
    // the history area: it is held once, and still served.
    let mut ws = pncad::workspace::Workspace::over(rec.clone()).expect("the store reads");
    ws.save_at(
        &edited,
        "part.pncad",
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        tol,
    )
    .expect("saves");
    assert_eq!(
        rec.version(Area::History, next.pin()).expect("reads"),
        None,
        "the saved state left the history area"
    );
    assert!(
        rec.version(Area::Versions, next.pin())
            .expect("reads")
            .is_some(),
        "and is a version"
    );
    for (pin, doc) in [(head.pin(), &saved), (next.pin(), &edited)] {
        assert!(
            area.state(saved.id(), pin, tol)
                .expect("served")
                .bit_eq(doc),
            "either area serves its state"
        );
    }
    let unseen = Version::of(&ws_part_at("hist-state", 3.0), tol).expect("pins");
    assert!(
        matches!(
            area.state(saved.id(), unseen.pin(), tol),
            Err(WorkspaceError::Io {
                kind: std::io::ErrorKind::NotFound,
                ..
            })
        ),
        "a state neither area holds is not found"
    );
}

/// **A store's history files on disk**: the first write of an empty
/// folder writes the format file; a node file whose bytes are not its
/// name is passed over, refusal kept, as is one that spells no node of
/// its document; and a state file that is not its version refuses when
/// nothing else holds it.
#[test]
fn a_history_file_that_is_not_its_name_is_passed_over() {
    use pncad::workspace::{Area, HistoryArea, HistoryNode, Version, WorkspaceError, store};
    let dir = WsDir::new("hist-disk");
    let tol = Tol::witness();
    let area = HistoryArea::open(dir.0.clone()).expect("an empty folder");
    let doc = ws_part_at("hist-disk", 1.0);
    let version = Version::of(&doc, tol).expect("pins");
    let node = HistoryNode {
        id: doc.id(),
        parent: None,
        pin: version.pin(),
    };
    let name = area.write(&node, &version).expect("writes");
    assert_eq!(
        std::fs::read_to_string(store::format_path(&dir.0)).expect("the format file"),
        pncad::workspace::STORE_FORMAT
    );
    let state = Area::History.path(&dir.0, version.pin());
    assert!(state.is_file(), "the state is in the history area");

    let file = store::node_path(&dir.0, doc.id(), name);
    std::fs::write(&file, b"changed").expect("writes");
    let read = area.nodes(doc.id()).expect("lists");
    assert!(read.held.is_empty(), "the bad node is not read");
    assert!(
        matches!(&read.skipped[..], [WorkspaceError::VersionHash { path, .. }] if *path == file),
        "a node file that is not its name is passed over: {:?}",
        read.skipped
    );
    let foreign = HistoryNode {
        id: pncad::document::DocumentId::derive("hist-disk-foreign"),
        ..node
    };
    std::fs::remove_file(&file).expect("removes");
    let misfiled = store::node_path(&dir.0, doc.id(), foreign.name());
    std::fs::write(&misfiled, foreign.bytes()).expect("writes");
    let read = area.nodes(doc.id()).expect("lists");
    assert!(read.held.is_empty(), "the foreign node is not read");
    assert!(
        matches!(
            &read.skipped[..],
            [WorkspaceError::Io { kind: std::io::ErrorKind::InvalidData, path, .. }] if *path == misfiled
        ),
        "a node of another document under this one's is passed over: {:?}",
        read.skipped
    );

    std::fs::write(&state, b"changed").expect("writes");
    assert!(
        matches!(
            area.state(doc.id(), version.pin(), tol),
            Err(WorkspaceError::VersionHash { path, .. }) if path == state
        ),
        "a state file that is not its version refuses"
    );
}

// ---- ASM-2A: instantiate-part, end to end through a real workspace ----

/// A part document on disk, plus the true reference to it.
fn asm2a_part(dir: &WsDir, file: &str, label: &str) -> pncad::document::DocRef {
    asm2a_part_and_body(dir, file, label).0
}

/// [`asm2a_part`], and the part's body.
fn asm2a_part_and_body(
    dir: &WsDir,
    file: &str,
    label: &str,
) -> (pncad::document::DocRef, PartBody) {
    let (doc, text, body) = ws_doc_and_body(label);
    dir.write(file, &text);
    (
        pncad::document::DocRef {
            id: doc.id(),
            pin: pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes"),
        },
        body,
    )
}

/// `mate` and the `values` naming it written as `placement`'s whole
/// bundle, and the mate's address.
fn asm2a_constrain(
    doc: pncad::document::ProfileDoc,
    placement: pncad::document::RecipeNodeId,
    mate: pncad::document::Mate<pncad::document::Formula>,
    values: Vec<(
        pncad::document::Coord<pncad::document::Operand>,
        pncad::document::Formula,
    )>,
) -> (pncad::document::ProfileDoc, pncad::document::MateRef) {
    let placed = pncad::document::Placed {
        mates: vec![mate],
        values,
    };
    let applied = pncad::document::apply(&doc, &placed.write(placement), Tol::witness())
        .unwrap_or_else(|e| panic!("the bundle is admitted: {e}"));
    let id = applied.record.minted_constraints[0];
    (applied.doc, pncad::document::MateRef::new(placement, id))
}

/// An instance of `doc_ref` standing in the world where its part's
/// world stands: the identity bundle, which a pin then writes over.
fn asm2a_instance(
    doc_ref: pncad::document::DocRef,
    interface: pncad::document::InterfaceRecord,
) -> pncad::document::AuthoredNode {
    pncad::document::Node::instantiate_part_with(
        doc_ref,
        interface,
        pncad::document::Operand::Var(pncad::document::VarId::WORLD),
        pncad::document::stand().bundle(),
    )
}

/// `doc` with one more instance of `doc_ref`, pinned to the world `dx`
/// along +x over its own geometry, its part read through the
/// workspace in `dir`.
fn asm2a_instance_at(
    doc: pncad::document::ProfileDoc,
    doc_ref: pncad::document::DocRef,
    dx: f64,
) -> (pncad::document::ProfileDoc, pncad::document::RecipeNodeId) {
    let (doc, id) = insert(
        doc,
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let at = pncad::geom_core::RigidMotion::translation(pncad::geom_core::Vec3::new(dx, 0.0, 0.0))
        .expect("a finite slide");
    (asm2a_pin(doc, id, &at), id)
}

/// `instance` pinned to the world slid by `at`'s translation on the
/// world's axes, its own coordinates the world's.
fn asm2a_pin(
    doc: pncad::document::ProfileDoc,
    instance: pncad::document::RecipeNodeId,
    at: &pncad::geom_core::RigidMotion<f64>,
) -> pncad::document::ProfileDoc {
    use pncad::document::{Coord, Placed, TargetAxis};
    let by = at.to_affine().translation;
    let slide = pncad::geom_core::RigidMotion::translation(by).expect("a finite slide");
    assert!(at.bit_eq(&slide), "a pin slides only: {at:?}");
    let placed = Placed::unmated(
        TargetAxis::ALL
            .into_iter()
            .zip(by.to_array())
            .map(|(axis, by)| (Coord::slide(axis), len(by)))
            .collect(),
    );
    applied(&doc, placed.write(instance)).doc
}

/// `doc` with `placement`'s copy moved into a space of its own: a
/// `new_space()`, the copy standing there at the identity.
fn asm2a_set_aside(
    doc: pncad::document::ProfileDoc,
    placement: pncad::document::RecipeNodeId,
) -> pncad::document::ProfileDoc {
    use pncad::document::{DocEdit, Node, Operand, OperandSlot, SlotId, SlotValue};
    let (doc, space) = insert(doc, Node::Space);
    let doc = applied(&doc, pncad::document::stand().write(placement)).doc;
    applied(
        &doc,
        DocEdit::SetParam {
            node: placement,
            slot: SlotId::Operand(OperandSlot::Space),
            value: SlotValue::from(Operand::Node(space)),
            fresh: Vec::new(),
        },
    )
    .doc
}

/// An assembly document holding `n` instances of one reference, each
/// pinned to the world, the second onward displaced along +x so the
/// solids stay disjoint.
fn asm2a_assembly(
    label: &str,
    doc_ref: pncad::document::DocRef,
    n: usize,
) -> (
    pncad::document::ProfileDoc,
    Vec<pncad::document::RecipeNodeId>,
) {
    let mut doc = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive(label),
        Tol::witness(),
    );
    let mut ids = Vec::new();
    for i in 0..n {
        #[allow(clippy::cast_precision_loss)]
        let dx = 10.0 * i as f64;
        let (next, id) = asm2a_instance_at(doc, doc_ref, dx);
        doc = next;
        ids.push(id);
    }
    let doc = product_is(doc, &ids);
    (doc, ids)
}

fn asm2a_eval(
    doc: &pncad::document::ProfileDoc,
    ws: &pncad::workspace::Workspace,
) -> pncad::document::Evaluation<f64> {
    let opts = pncad::document::EvalOptions {
        resolver: Some(std::sync::Arc::new(ws.clone())),
        ..pncad::document::EvalOptions::default()
    };
    pncad::document::evaluate::<f64>(
        doc,
        None,
        &pncad::document::CancelToken::new(),
        &opts,
        Tol::witness(),
    )
    .expect("nothing stops the run")
}

/// Row 1 (E2E) — author a part, save it into a workspace, and let an
/// assembly of TWO instances at different frames evaluate through the
/// real store: a 2-solid product, volume bit-exactly 2× the part's,
/// solid order = placement order.
#[test]
fn asm2a_row1_two_instances_through_a_real_workspace() {
    let dir = WsDir::new("asm2a-e2e");
    let doc_ref = asm2a_part(&dir, "bracket.pncad", "asm2a-e2e-bracket");
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    let (doc, ids) = asm2a_assembly("asm2a-e2e-asm", doc_ref, 2);
    let ev = asm2a_eval(&doc, &ws);
    let body = pncad::document::product(&doc, &ev, Tol::witness()).expect("the product gathers");
    assert_eq!(body.solids().count(), 2);
    assert_eq!(ev.part_evaluations, 1, "one part, one evaluation");

    // The part's own product, through the same doors.
    let part_doc = ws.resolve(&doc_ref, Tol::witness()).expect("resolves");
    let part_ev = asm2a_eval(&part_doc, &ws);
    let part_body =
        pncad::document::product(&part_doc, &part_ev, Tol::witness()).expect("the part's product");
    let vol = |b: &pncad::topo::Body<f64>| {
        pncad::topo::mass_properties(
            &pncad::topo::finish(
                pncad::topo::Built::of(pncad::topo::Body::clone(b)),
                Tol::witness(),
            )
            .expect("the measured body passes tier 3"),
            Tol::witness(),
            pinned_resolution(Tol::witness()),
        )
        .expect("mass properties")
        .enclosure
        .volume
    };
    assert_eq!(
        vol(&body).to_bits(),
        (2.0 * vol(&part_body)).to_bits(),
        "the assembly's volume is bit-exactly twice the part's"
    );

    // Solid order = placement order: instance 0 is at the origin, instance 1
    // ten units along +x.
    let x_of = |node| match ev.value(node).map(|v| &v.payload) {
        Some(pncad::document::ValuePayload::Body(b)) => standing(b)
            .vertex_points()
            .map(|(_, p)| p.x)
            .fold(f64::INFINITY, f64::min),
        other => panic!("an instance's value is its copy, got {other:?}"),
    };
    assert!((x_of(ids[0]) - 0.0).abs() < 1e-12);
    assert!((x_of(ids[1]) - 10.0).abs() < 1e-12);
    assert_eq!(
        doc.placements(),
        ids,
        "both instances are the placements, in order"
    );

    // The whole-document export door consumes the assembly with no new
    // arms — A2's uniformity, executed.
    let step =
        pncad::export::export_document_step(&ev, &doc, &StepOptions::default(), Tol::witness())
            .expect("the assembly exports");
    assert!(step.contains("MANIFOLD_SOLID_BREP"));
}

/// **STEP writes the world** (D10 `[placement.spaces]`): an instance
/// moved into a space of its own is no part of the world, so the
/// whole-document door writes the pinned instance alone; the per-node
/// door writes the other in its own space's coordinates.
#[test]
fn step_export_writes_the_world_alone() {
    let dir = WsDir::new("p2-step-unplaced");
    let (doc_ref, _) = asm2a_part_and_body(&dir, "part.pncad", "p2-step-unplaced-part");
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let (doc, ids) = asm2a_assembly("p2-step-unplaced", doc_ref, 2);
    // The product is the world's copy: the instance set aside is not
    // in it.
    let doc = product_is(asm2a_set_aside(doc, ids[1]), &[ids[0]]);
    let ev = asm2a_eval(&doc, &ws);
    let opts = StepOptions::default();
    let world = pncad::export::export_document_step(&ev, &doc, &opts, Tol::witness())
        .expect("the world exports");
    let alone = pncad::export::step_for_node(&ev, ids[0], &opts, Tol::witness())
        .expect("the placed instance exports");
    assert_eq!(
        world.matches("MANIFOLD_SOLID_BREP").count(),
        alone.matches("MANIFOLD_SOLID_BREP").count(),
        "the world holds the pinned instance alone"
    );
    pncad::export::step_for_node(&ev, ids[1], &opts, Tol::witness())
        .expect("the instance in its own space exports in that space");
}

/// Row 5b (E2E) — A4's pin gate observed end to end: the part's file
/// is rewritten by hand after the reference was pinned, past every
/// store door, so the pinned version is not held and evaluation
/// refuses, naming the pin.
#[test]
fn asm2a_row5b_stale_pin_refuses_through_the_real_store() {
    let dir = WsDir::new("asm2a-pin");
    let doc_ref = asm2a_part(&dir, "part.pncad", "asm2a-pin-part");
    // Re-author the SAME id with different content — the "part edited
    // after the assembly pinned it" state.
    let edited = {
        let doc = pncad::document::ProfileDoc::empty(doc_ref.id, Tol::witness());
        let (doc, profile) = insert(doc, square(3.0));
        let (doc, _) = insert(
            doc,
            pncad::document::Node::Extrude {
                profile: profile.into(),
                distance: len(1.5),
                slide: pncad::document::straight(),
            },
        );
        pncad::document::save(&doc, Tol::witness()).expect("saves")
    };
    dir.write("part.pncad", &edited);

    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    // The instance stands at the identity: its own evaluation is what
    // refuses, before anything could read its geometry to pin it.
    let (doc, instance) = insert(
        pncad::document::ProfileDoc::empty(
            pncad::document::DocumentId::derive("asm2a-pin-asm"),
            Tol::witness(),
        ),
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let ev = asm2a_eval(&doc, &ws);
    match ev
        .usable(instance)
        .err()
        .filter(|s| matches!(s, pncad::document::NodeStanding::Failed { .. }))
        .and_then(|_| ev.node_error(instance))
    {
        Some(e) => match &e.kind {
            pncad::document::NodeErrorKind::Part { doc_ref: r, fault } => {
                assert_eq!(*r, doc_ref, "the refusal names WHICH reference");
                assert!(
                    matches!(
                        fault,
                        pncad::document::PartFault::Unresolved {
                            fault: pncad::document::ResolveFault::NotHeld,
                            ..
                        }
                    ),
                    "the version not held is its own classified fault: {fault}"
                );
                let rendered = fault.to_string();
                assert!(
                    rendered.contains(&doc_ref.pin.to_string()),
                    "the message names the pin: {rendered}"
                );
                assert_eq!(
                    rendered
                        .matches(pncad::workspace::NOT_HELD_RECOURSE)
                        .count(),
                    1,
                    "the recourse is said once: {rendered}"
                );
            }
            other => panic!("expected a Part refusal, got {other:?}"),
        },
        other => panic!("a stale pin must refuse at evaluation, got {other:?}"),
    }
}

/// **A part recorded at another ε refuses at the seam before any radius
/// is minted** (DESIGN `[sizes]`): a radius witness's band is the
/// process's, the only band there is, so a document recorded at another
/// ε is never built here. The part is a disc's extrusion, whose wall is
/// a cylinder: at the process's ε its evaluation mints the wall's
/// radius (the control, read from the extrude's own decision log), and
/// recorded at another every door refuses before the extrude runs: the
/// evaluator fails the node `ToleranceConflict`, the load door returns
/// no document, and the instance is `EpsilonSeam`. A failed node holds
/// no value and so no log; the refusals are the evidence that nothing
/// was built.
#[test]
fn a_part_recorded_at_another_epsilon_refuses_at_the_seam_before_any_radius_is_minted() {
    use pncad::document::{
        DocEdit, Evaluation, LoopProgram, Node, NodeErrorKind, NodeStanding, PartFault,
        ProfileProgram, ResolveFault,
    };
    // The radius mints a node's own decision log holds.
    let mints = |ev: &Evaluation<f64>, node| match ev.usable(node) {
        Ok(value) => value
            .verdicts
            .iter()
            .filter(|v| {
                pncad::geom::RadiusMint::ALL
                    .iter()
                    .any(|m| m.erased() == v.predicate)
            })
            .count(),
        Err(_) => 0,
    };
    // The error `node` itself failed with, where its standing is a failure.
    let own_failure = |ev: &Evaluation<f64>, node| match ev.usable(node) {
        Err(NodeStanding::Failed { .. }) => ev.node_error(node).cloned(),
        _ => None,
    };
    let evaluate = |doc: &pncad::document::ProfileDoc| {
        pncad::document::evaluate::<f64>(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            Tol::witness(),
        )
        .expect("nothing stops the run")
    };
    let dir = WsDir::new("eps-seam-witness");
    let disc = Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [len(0.0), len(0.0)],
                radius: len(0.5),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let part = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive("eps-seam-witness-part"),
        Tol::witness(),
    );
    let (part, profile) = insert(part, disc);
    let (part, body) = insert(
        part,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.5),
            slide: pncad::document::straight(),
        },
    );
    let (part, copy) = place(part, body);
    let part = product_is(part, &[copy]);

    // The control: at the process's ε the wall's radius is minted.
    let built = evaluate(&part);
    assert!(
        built.usable(body).is_ok(),
        "the control: the disc extrudes at the process's ε"
    );
    assert!(
        mints(&built, body) > 0,
        "the control: the wall's radius is minted in the extrude's log"
    );

    // Recorded at another ε, the evaluator refuses every node of it, so
    // the extrude decides nothing.
    let elsewhere = applied(
        &part,
        DocEdit::SetTolerance {
            eps: 16.0 * Tol::witness().eps(),
        },
    )
    .doc;
    let refused = evaluate(&elsewhere);
    assert!(
        matches!(
            own_failure(&refused, body),
            Some(e)
                if matches!(e.kind, NodeErrorKind::ToleranceConflict { .. })
        ),
        "the evaluator refuses a document recorded at another ε"
    );

    // Through the store the load refuses first: no document, so nothing
    // of the part is evaluated, and the instance is the ε seam.
    let text = pncad::document::save(&elsewhere, Tol::witness()).expect("the document saves");
    assert!(
        matches!(
            pncad::document::load(&text, Tol::witness()),
            Err(pncad::document::PersistError::ToleranceConflict { .. })
        ),
        "the load door refuses a document recorded at another ε"
    );
    dir.write("part.pncad", &text);
    let doc_ref = pncad::document::DocRef {
        id: elsewhere.id(),
        pin: pncad::document::content_pin(&elsewhere, Tol::witness()).expect("the pin computes"),
    };
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let (doc, instance) = insert(
        pncad::document::ProfileDoc::empty(
            pncad::document::DocumentId::derive("eps-seam-witness-asm"),
            Tol::witness(),
        ),
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let ev = asm2a_eval(&doc, &ws);
    match own_failure(&ev, instance) {
        Some(e) => assert!(
            matches!(
                &e.kind,
                NodeErrorKind::Part {
                    fault: PartFault::Unresolved {
                        fault: ResolveFault::EpsilonSeam,
                        ..
                    },
                    ..
                }
            ),
            "a part recorded at another ε is the ε seam: {:?}",
            e.kind
        ),
        other => panic!("a part recorded at another ε refuses, got {other:?}"),
    }
}

/// **A part whose file refuses to load names the part's nodes in the
/// part's document**: the store's refusal is a sentence, and the
/// extrude it names is a mention stamped with the part's id, both in the
/// seam's refusal and in the instance's failure that carries it, never
/// with the assembly's.
#[test]
fn a_parts_load_refusal_mentions_the_parts_nodes_in_the_parts_document() {
    use pncad::document::{Node, NodeErrorKind, NodeStanding, PartFault, PartResolver};
    let dir = WsDir::new("load-refusal-mentions");
    let part = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive("load-refusal-part"),
        Tol::witness(),
    );
    let (part, profile) = insert(part, square(2.0));
    let extrude = |profile: pncad::document::RecipeNodeId| Node::Extrude {
        profile: profile.into(),
        distance: len(1.5),
        slide: pncad::document::straight(),
    };
    let (part, body) = insert(part, extrude(profile));
    let (part, other) = insert(part, extrude(profile));
    let (part, copy) = place(part, body);
    let part = product_is(part, &[copy]);
    let text = pncad::document::save(&part, Tol::witness()).expect("the part saves");
    // The body's extrude reads the other extrude's body as its profile.
    let read = |var: pncad::document::VarId| format!("\"profile\": \"{}\"", var.0);
    let at = text
        .find(&format!("\"{}\": {{", body.0))
        .expect("the file holds the body's node");
    let from = read(part.output(profile, 0).expect("the profile's output"));
    let slot = at
        + text[at..]
            .find(&from)
            .expect("the extrude reads its profile");
    let broken = format!(
        "{}{}{}",
        &text[..slot],
        read(part.output(other, 0).expect("the other extrude's body")),
        &text[slot + from.len()..]
    );
    dir.write("part.pncad", &broken);
    let doc_ref = pncad::document::DocRef {
        id: part.id(),
        pin: pncad::document::content_pin(&part, Tol::witness()).expect("the pin computes"),
    };
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan reads the header");
    let mentions_the_body = |said: &pncad::document::Sentence| {
        said.mentions()
            .any(|m| m.node().map(|n| n.id()) == Some(body) && m.document() == Some(part.id()))
    };

    let failure = PartResolver::resolve(&ws, &doc_ref, Tol::witness())
        .expect_err("the part's file does not load");
    assert!(
        mentions_the_body(&failure.message),
        "the store names the extrude in the part: {:?}",
        failure.message
    );

    let (asm, instance) = insert(
        pncad::document::ProfileDoc::empty(
            pncad::document::DocumentId::derive("load-refusal-asm"),
            Tol::witness(),
        ),
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let ev = asm2a_eval(&asm, &ws);
    let (Err(NodeStanding::Failed { .. }), Some(e)) =
        (ev.usable(instance), ev.node_error(instance))
    else {
        panic!("the instance refuses: {:?}", ev.stand(instance));
    };
    let NodeErrorKind::Part {
        fault: fault @ PartFault::Unresolved { message, .. },
        ..
    } = &e.kind
    else {
        panic!("the part did not resolve: {:?}", e.kind);
    };
    assert_eq!(
        *message, failure.message,
        "the fault carries the store's sentence"
    );
    let said = e.kind_spoken(&asm, &ev);
    assert!(
        mentions_the_body(&said),
        "the instance's failure keeps the part's extrude as a mention: {said:?}"
    );
    assert!(
        said.mentions()
            .all(|m| m.document() != Some(asm.id()) || m.node().map(|n| n.id()) == Some(instance)),
        "no node of the part is stamped with the assembly's id: {said:?}"
    );
    assert!(
        said.to_string().contains(&failure.message.to_string()),
        "and reads as the store's words: {fault}"
    );
}

/// Row 1 (D9 across two fresh processes) — the assembly's product
/// volume bits are a function of the recipe alone, not of the process.
#[test]
fn asm2a_row1_product_bits_agree_across_two_fresh_processes() {
    let a = asm2a_spawn_probe("a");
    let b = asm2a_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes agree bit for bit (D9)");
}

const ASM2A_PROBE_OUT: &str = "ASM2A_PROBE_OUT";

/// The child half of the two-process row: build the same assembly and
/// write its product's volume bits.
#[test]
fn asm2a_child_product_probe() {
    let Ok(out) = std::env::var(ASM2A_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm2a-probe");
    let doc_ref = asm2a_part(&dir, "part.pncad", "asm2a-probe-part");
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let (doc, _) = asm2a_assembly("asm2a-probe-asm", doc_ref, 2);
    let ev = asm2a_eval(&doc, &ws);
    let body = pncad::document::product(&doc, &ev, Tol::witness()).expect("gathers");
    let v = pncad::topo::mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(&body)),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    std::fs::write(&out, format!("{}", v.to_bits())).expect("probe output writable");
}

fn asm2a_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm2a-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm2a_child_product_probe"),
        None => "asm2a_child_product_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM2A_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bits = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bits
}

// ---- ASM-R2a: mates, end to end and across two processes ----

/// A MATED assembly: two instances of one part, the first pinned to
/// the world, the second placed on it by a plane mate — its start cap's
/// plane equated with the first's — and three values sliding it 30
/// along the chart's x (the part spans 2, so the pair stays disjoint
/// and the product is a clean two-solid gather).
///
/// An instance names the face by the part's own name under its mark;
/// `body` is the part's body. The second's bundle is the mate and its
/// values: its pose is solved from the first's, not stored.
fn asm_r2a_mated_assembly(
    label: &str,
    doc_ref: pncad::document::DocRef,
    body: PartBody,
) -> (
    pncad::document::ProfileDoc,
    Vec<pncad::document::RecipeNodeId>,
) {
    use pncad::document::{Coord, Formula, Mate, Operand, TargetAxis, pose::PoseDef};
    use pncad::select::CapEnd;
    let doc = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive(label),
        Tol::witness(),
    );
    let (doc, first) = insert(
        doc,
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let doc = asm2a_pin(doc, first, &pncad::geom_core::RigidMotion::identity());
    let (doc, second) = insert(
        doc,
        asm2a_instance(doc_ref, pncad::document::InterfaceRecord::default()),
    );
    let ids = vec![first, second];
    // The part's face, read at the instance that marks it. The
    // fixture's claim that the name it just built is a face is made
    // where the name is built.
    let plane = |at: pncad::document::RecipeNodeId| {
        let face = pncad::document::SitedFace::new(
            at,
            pncad::document::FaceName::new(marked(at, body.cap(CapEnd::Start)))
                .expect("the fixture names a face"),
        );
        Operand::Pose(Box::new(PoseDef::Plane { face: face.into() }))
    };
    let length = |m: f64| Formula::literal(m, pncad::document::Dimension::Length).expect("finite");
    let values = vec![
        (Coord::slide(TargetAxis::X), length(30.0)),
        (Coord::slide(TargetAxis::Y), length(0.0)),
        (
            Coord::SPIN,
            Formula::zero(pncad::document::Dimension::Angle),
        ),
    ];
    let (doc, _) = asm2a_constrain(
        doc,
        ids[1],
        Mate {
            on: plane(ids[1]).into(),
            to: plane(ids[0]).into(),
            sensed: Some(pncad::document::Sensed::new(
                pncad::document::MateSense::Same,
            )),
        },
        values,
    );
    let doc = product_is(doc, &ids);
    (doc, ids)
}

/// ASM-R2a row 1, the DOCUMENT-layer half (review MINOR-2): a
/// MATE-BEARING assembly's product bits are a function of the recipe
/// alone, across two fresh processes. The editor-core suite pins two
/// evaluations within one process; a process hosts one ε, so this is
/// where the cross-process claim can actually be made.
#[test]
fn asm_r2a_mated_product_bits_agree_across_two_fresh_processes() {
    let a = asm_r2a_spawn_probe("a");
    let b = asm_r2a_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes agree bit for bit (D9)");
}

const ASM_R2A_PROBE_OUT: &str = "ASM_R2A_PROBE_OUT";

/// The child half: build the same MATED assembly, solve it, and write
/// the product's volume bits beside the saved document's own bytes —
/// so the row covers evaluation AND save bytes, as D-5 asks.
#[test]
fn asm_r2a_child_mated_probe() {
    let Ok(out) = std::env::var(ASM_R2A_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm-r2a-probe");
    let (doc_ref, body) = asm2a_part_and_body(&dir, "part.pncad", "asm-r2a-probe-part");
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let (doc, ids) = asm_r2a_mated_assembly("asm-r2a-probe-asm", doc_ref, body);
    // The mate SOLVES the second instance's pose: its bundle's one mate
    // reads the first instance, so the pose is recipe data, not a
    // stored frame.
    assert!(
        matches!(
            doc.node(ids[1]),
            Some(pncad::document::Node::InstantiatePart { constraints, .. })
                if constraints.iter().filter(|c| c.mate().is_some()).count() == 1
        ),
        "the pose is solved, not stored"
    );
    let opts = pncad::document::EvalOptions {
        resolver: Some(std::sync::Arc::new(ws.clone())),
        ..pncad::document::EvalOptions::default()
    };
    let poses = pncad::document::solve_document(
        &doc,
        &opts,
        &pncad::document::CancelToken::new(),
        Tol::witness(),
    );
    let placed = poses.placement(&doc, ids[1]).expect("the pair determines");
    let ev = asm2a_eval(&doc, &ws);
    let body = pncad::document::product(&doc, &ev, Tol::witness()).expect("gathers");
    let v = pncad::topo::mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(&body)),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    let text = pncad::document::save(&doc, Tol::witness()).expect("the document saves");
    std::fs::write(
        &out,
        format!(
            "{}\n{:?}\n{}",
            v.to_bits(),
            placed.to_affine().translation.to_array(),
            pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes")
        ),
    )
    .expect("probe output writable");
    let _ = text;
}

fn asm_r2a_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm-r2a-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm_r2a_child_mated_probe"),
        None => "asm_r2a_child_mated_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM_R2A_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bits = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bits
}

// ---- ASM-R2b: the crossing-bearing document, across two processes ----

const ASM_R2B_PROBE_OUT: &str = "ASM_R2B_PROBE_OUT";

/// The child half of ASM-R2b's D9 row (spec row 7; review NOTE-2): a
/// document that is MATED, MINTED, SPLIT, and CROSSING-BEARING, built
/// and evaluated and saved in a fresh process.
///
/// The crossing record is authored through `Node::instantiate_part_with`
/// rather than harvested from the split, and deliberately so: for a
/// PROPER mate edge no accepted cut can produce a crossing (see
/// editor-core's `row5_a`), and the
/// one shape that does mint one today has semantics pending Ev's
/// AQ8 ruling. Authoring the record keeps this row about D9 — the
/// same bits from the same recipe — rather than about a semantics
/// question that may move.
#[test]
fn asm_r2b_child_crossing_probe() {
    use pncad::prelude::FaceName;
    use pncad::select::CapEnd;
    let Ok(out) = std::env::var(ASM_R2B_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm-r2b-probe");
    let (doc_ref, body) = asm2a_part_and_body(&dir, "part.pncad", "asm-r2b-probe-part");
    // The part's product carries its faces' own names.
    let face = |cap| FaceName::new(body.cap(cap)).expect("a crossing's references are face names");
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    // A mated pair (the minting subject), then a THIRD instance
    // carrying an authored crossing record (the wire subject).
    let (doc, ids) = asm_r2a_mated_assembly("asm-r2b-probe-asm", doc_ref, body.clone());
    // The `outer` is this document's name for a face: the first
    // instance's end cap, the part's own name under that instance's mark.
    let outer = FaceName::new(marked(ids[0], body.cap(CapEnd::End)))
        .expect("a crossing's references are face names");
    let record = pncad::document::InterfaceRecord {
        crossings: vec![pncad::document::InterfaceCrossing::Mate {
            outer,
            inner: face(CapEnd::Start),
        }],
    };
    let (doc, crossing) = insert(doc, asm2a_instance(doc_ref, record));
    let doc = asm2a_pin(doc, crossing, &pncad::geom_core::RigidMotion::identity());

    // The mated pair split out, the mate riding in the second's bundle
    // — accepted, and the remainder is itself a crossing-bearing
    // document.
    let store: std::sync::Arc<dyn pncad::document::PartResolver> = std::sync::Arc::new(ws.clone());
    let group_and_mate = ids.iter().copied().collect();
    let split = pncad::document::split(
        &doc,
        &group_and_mate,
        pncad::document::DocumentId::derive("asm-r2b-probe-split"),
        Tol::witness(),
        Some(&store),
        &pncad::document::Stop::default(),
    )
    .expect("a whole-group cut splits");
    let text =
        pncad::document::save(&split.remainder, Tol::witness()).expect("the remainder saves");
    dir.write(
        "split.pncad",
        &pncad::document::save(&split.part, Tol::witness()).expect("the part saves"),
    );

    let ev = asm2a_eval(&doc, &ws);
    let assembled = pncad::document::product(&doc, &ev, Tol::witness()).expect("gathers");
    let v = pncad::topo::mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(&assembled)),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    std::fs::write(
        &out,
        format!(
            "{}\n{}\n{}\n{}",
            v.to_bits(),
            pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes"),
            pncad::document::content_pin(&split.remainder, Tol::witness())
                .expect("the pin computes"),
            text.len()
        ),
    )
    .expect("probe output writable");
}

fn asm_r2b_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm-r2b-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm_r2b_child_crossing_probe"),
        None => "asm_r2b_child_crossing_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM_R2B_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bits = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bits
}

/// ASM-R2b acceptance row 7, the DOCUMENT-layer half (review NOTE-2):
/// evaluation bits AND save bytes for a mated, minted,
/// split-and-crossing-bearing document are a function of the recipe
/// alone, across two FRESH PROCESSES. editor-core's `row7` pins two
/// evaluations inside one process; a process hosts one ε, so this is
/// where the cross-process claim can actually be made.
#[test]
fn asm_r2b_crossing_bearing_bits_agree_across_two_fresh_processes() {
    let a = asm_r2b_spawn_probe("a");
    let b = asm_r2b_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes agree bit for bit (D9)");
}

// ---- ASM-2B: multi-solid referenced products, end to end ----

/// The 2B workspace: part P (one solid) on disk, sub-assembly B (two
/// instances of P, the second displaced) saved BESIDE it, and the
/// reference to B an outer assembly can pin. B is a document like any
/// other — that it holds instantiate nodes is not a kind of file.
fn asm2b_workspace(dir: &WsDir) -> (pncad::document::DocRef, pncad::document::DocRef) {
    let p = asm2a_part(dir, "part.pncad", "asm2b-part");
    let (b_doc, _) = asm2a_assembly("asm2b-sub", p, 2);
    let text = pncad::document::save(&b_doc, Tol::witness()).expect("the sub-assembly saves");
    dir.write("sub.pncad", &text);
    let b = pncad::document::DocRef {
        id: b_doc.id(),
        pin: pncad::document::content_pin(&b_doc, Tol::witness()).expect("the pin computes"),
    };
    (p, b)
}

/// Two instances of the sub-assembly, the second displaced 100 along
/// +x. Its own spacing, not 2A's: B already spans x in [0, 12], so the
/// spacing is what keeps the copies clear of each other — an
/// overlapping product is a false body the at-rest gate would NOT
/// refuse (inter-solid overlap is outside tier 3's local checks; issue
/// #382), so the fixture must not lean on the gate for it.
fn asm2b_outer(
    label: &str,
    doc_ref: pncad::document::DocRef,
) -> (
    pncad::document::ProfileDoc,
    Vec<pncad::document::RecipeNodeId>,
) {
    let mut doc = pncad::document::ProfileDoc::empty(
        pncad::document::DocumentId::derive(label),
        Tol::witness(),
    );
    let mut ids = Vec::new();
    for i in 0..2 {
        let dx = if i == 0 { 0.0 } else { 100.0 };
        let (next, id) = asm2a_instance_at(doc, doc_ref, dx);
        doc = next;
        ids.push(id);
    }
    let doc = product_is(doc, &ids);
    (doc, ids)
}

/// The product's vertex x's in ARENA order — the graft's own order, so
/// this pins WHICH SOLID CAME FIRST, not merely the aggregate volume.
fn asm2b_signature(body: &pncad::topo::Body<f64>) -> String {
    let mut s = String::new();
    for (_, p) in body.vertex_points() {
        s.push_str(&format!("{};", p.x.to_bits()));
    }
    s
}

/// Row 2 (E2E) — an assembly of two instances of a two-solid
/// SUB-ASSEMBLY evaluates through the real store: four solids, volume
/// bit-exactly 4× the part's, solid order = placement order, and the
/// whole-document export door takes it with no new arms.
#[test]
fn asm2b_row2_sub_assembly_through_a_real_workspace() {
    let dir = WsDir::new("asm2b-e2e");
    let (p, b) = asm2b_workspace(&dir);
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    let (doc, ids) = asm2b_outer("asm2b-e2e-asm", b);
    let ev = asm2a_eval(&doc, &ws);
    let body = pncad::document::product(&doc, &ev, Tol::witness()).expect("the product gathers");
    assert_eq!(body.solids().count(), 4, "two sub-assemblies of two parts");
    // Two seams crossed, each once: B for both instances, P inside B.
    assert_eq!(ev.part_evaluations, 2);

    let vol = |b: &pncad::topo::Body<f64>| {
        pncad::topo::mass_properties(
            &pncad::topo::finish(
                pncad::topo::Built::of(pncad::topo::Body::clone(b)),
                Tol::witness(),
            )
            .expect("the measured body passes tier 3"),
            Tol::witness(),
            pinned_resolution(Tol::witness()),
        )
        .expect("mass properties")
        .enclosure
        .volume
    };
    let part_doc = ws.resolve(&p, Tol::witness()).expect("resolves");
    let part_ev = asm2a_eval(&part_doc, &ws);
    let part_body =
        pncad::document::product(&part_doc, &part_ev, Tol::witness()).expect("the part's product");
    // Each copy stands where its pin puts it to the rounding of the
    // pin's re-composition — a frame read off the copy, moved by
    // computed turns and slides — so the four agree with the part to
    // that rounding, not to the bit.
    let four = 4.0 * vol(&part_body);
    assert!(
        (vol(&body) - four).abs() <= four * 1e-12,
        "four copies of the part: {} vs {four}",
        vol(&body)
    );

    // Solid order = placement order: instance 0's two solids sit at x = 0
    // and x = 10 (B's own spacing), instance 1's ten further along.
    let xs = |node| match ev.value(node).map(|v| &v.payload) {
        Some(pncad::document::ValuePayload::Body(b)) => {
            let b = standing(b);
            assert_eq!(b.solids().count(), 2, "an instance carries both solids");
            let mut v: Vec<f64> = b.vertex_points().map(|(_, p)| p).map(|p| p.x).collect();
            v.sort_by(f64::total_cmp);
            (v[0], v[v.len() - 1])
        }
        other => panic!("an instance's value is its copy, got {other:?}"),
    };
    let (lo0, hi0) = xs(ids[0]);
    let (lo1, hi1) = xs(ids[1]);
    assert!((lo0 - 0.0).abs() < 1e-12 && (hi0 - 12.0).abs() < 1e-12);
    assert!((lo1 - 100.0).abs() < 1e-12 && (hi1 - 112.0).abs() < 1e-12);

    let step =
        pncad::export::export_document_step(&ev, &doc, &StepOptions::default(), Tol::witness())
            .expect("the assembly exports");
    assert!(step.contains("MANIFOLD_SOLID_BREP"));
}

/// Row 2 (D9 across two fresh processes) — the nested assembly's
/// product bits AND its solid order are a function of the recipe
/// alone, not of the process.
#[test]
fn asm2b_row2_nested_product_bits_and_order_agree_across_two_processes() {
    let a = asm2b_spawn_probe("a");
    let b = asm2b_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes agree bit for bit (D9)");
    assert!(a.contains(';'), "the probe really wrote a signature");
}

const ASM2B_PROBE_OUT: &str = "ASM2B_PROBE_OUT";

/// The child half of the two-process row: build the same nested
/// assembly and write its product's volume bits and solid signature.
#[test]
fn asm2b_child_product_probe() {
    let Ok(out) = std::env::var(ASM2B_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm2b-probe");
    let (_, b) = asm2b_workspace(&dir);
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    let (doc, _) = asm2b_outer("asm2b-probe-asm", b);
    let ev = asm2a_eval(&doc, &ws);
    let body = pncad::document::product(&doc, &ev, Tol::witness()).expect("gathers");
    let v = pncad::topo::mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(&body)),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    let text = format!("{}|{}", v.to_bits(), asm2b_signature(&body));
    std::fs::write(&out, text).expect("probe output writable");
}

fn asm2b_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm2b-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm2b_child_product_probe"),
        None => "asm2b_child_product_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM2B_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bits = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bits
}

// ---- ASM-4: split and inline through the real store ----

/// D-1 — the workspace write side: `create` mints `{id}.pncad` and the
/// scan sees it; `resave` rewrites in place (the pin moves, and a
/// stale reference refuses typed); the misuse doors refuse typed —
/// duplicate id at create (acceptance row 3), unknown id at resave.
#[test]
fn asm4_workspace_create_and_resave() {
    use pncad::document as d;
    let dir = WsDir::new("asm4-ws");
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("empty scan");

    let (doc, _) = ws_doc("asm4-ws-part");
    let path = ws
        .create(&doc, &[], pncad::workspace::Missing::Refuse, Tol::witness())
        .expect("the create writes");
    assert_eq!(
        path.file_name().and_then(|n| n.to_str()),
        Some(format!("{}.pncad", doc.id()).as_str()),
        "the file name is a pure function of the identity (D9)"
    );
    let doc_ref = d::DocRef {
        id: doc.id(),
        pin: d::content_pin(&doc, Tol::witness()).expect("pins"),
    };
    // A fresh scan agrees with the incremental map, and resolves.
    let reopened = pncad::workspace::Workspace::open(&dir.0).expect("rescan");
    assert!(
        reopened
            .resolve(&doc_ref, Tol::witness())
            .expect("resolves")
            .bit_eq(&doc)
    );

    // Duplicate id at create: refused naming both paths, nothing
    // written.
    let (dup, _) = ws_doc("asm4-ws-part");
    match ws.create(&dup, &[], pncad::workspace::Missing::Refuse, Tol::witness()) {
        Err(pncad::workspace::WorkspaceError::DuplicateId { id, first, second }) => {
            assert_eq!(id, doc.id());
            assert_eq!(first, path);
            assert_eq!(second, path, "the same id names the same file");
        }
        other => panic!("expected DuplicateId, got {other:?}"),
    }

    // Resave rewrites the head in place, and the version it replaced
    // stays held: the reference to it still resolves, to it.
    let (moved, _) = insert(doc.clone(), square(3.0));
    let resaved = ws
        .resave(
            &moved,
            Replaces::Head(doc_ref.pin),
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the resave writes");
    assert_eq!(resaved, path, "the file keeps its path");
    let reopened = pncad::workspace::Workspace::open(&dir.0).expect("rescan");
    assert!(
        reopened
            .resolve(&doc_ref, Tol::witness())
            .expect("the replaced head stays held")
            .bit_eq(&doc)
    );

    // Resave of an id the store never scanned refuses typed.
    let (foreign, _) = ws_doc("asm4-ws-foreign");
    match ws.resave(
        &foreign,
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    ) {
        Err(pncad::workspace::WorkspaceError::UnknownId { id }) => {
            assert_eq!(id, foreign.id());
        }
        other => panic!("expected UnknownId, got {other:?}"),
    }
}

/// The document-layer end-to-end: split through the real store —
/// create the part, resave the remainder, reopen, and the A4 identity
/// holds; inline back through the workspace resolver and it holds
/// against the original.
#[test]
fn asm4_split_and_inline_through_the_real_store() {
    use pncad::document as d;
    let dir = WsDir::new("asm4-e2e");
    let part_ref = asm2a_part(&dir, "part.pncad", "asm4-e2e-part");
    let (doc, ids) = asm2a_assembly("asm4-e2e-asm", part_ref, 2);
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("scan");
    let mut ws_mut = ws.clone();
    let ev1 = asm2a_eval(&doc, &ws);
    let body1 = d::product(&doc, &ev1, Tol::witness()).expect("gathers");
    let vol = |b: &pncad::topo::Body<f64>| {
        pncad::topo::mass_properties(
            &pncad::topo::finish(
                pncad::topo::Built::of(pncad::topo::Body::clone(b)),
                Tol::witness(),
            )
            .expect("the measured body passes tier 3"),
            Tol::witness(),
            pinned_resolution(Tol::witness()),
        )
        .expect("mass properties")
        .enclosure
        .volume
        .to_bits()
    };

    let cut = std::collections::BTreeSet::from([ids[1]]);
    // The split reads the cut's copies through the store: it pins the
    // instance it leaves behind over their geometry.
    let store: std::sync::Arc<dyn d::PartResolver> = std::sync::Arc::new(ws.clone());
    let out = d::split(
        &doc,
        &cut,
        d::DocumentId::derive("asm4-e2e-new"),
        Tol::witness(),
        Some(&store),
        &pncad::document::Stop::default(),
    )
    .expect("legal");
    ws_mut
        .create(
            &out.part,
            &[],
            pncad::workspace::Missing::Refuse,
            Tol::witness(),
        )
        .expect("the part lands in the store");
    // The assembly itself is not in this store (it was never saved);
    // saving the remainder under its id is the caller's create-or-
    // resave choice — here the assembly starts on disk too.
    let ws2 = pncad::workspace::Workspace::open(&dir.0).expect("rescan");
    let ev2 = asm2a_eval(&out.remainder, &ws2);
    let body2 = d::product(&out.remainder, &ev2, Tol::witness()).expect("gathers");
    assert_eq!(body1.solids().count(), body2.solids().count());
    assert_eq!(body1.faces().count(), body2.faces().count());
    assert_eq!(
        vol(&body1),
        vol(&body2),
        "volumes bit-equal through the store"
    );

    let inlined = d::inline(
        &out.remainder,
        out.instance,
        &(std::sync::Arc::new(ws2.clone()) as std::sync::Arc<dyn pncad::document::PartResolver>),
        Tol::witness(),
    )
    .expect("inlines back");
    let ev3 = asm2a_eval(&inlined.doc, &ws2);
    let body3 = d::product(&inlined.doc, &ev3, Tol::witness()).expect("gathers");
    assert_eq!(
        vol(&body1),
        vol(&body3),
        "the round trip's volume is bit-equal"
    );
    assert_eq!(body1.solids().count(), body3.solids().count());
}

/// Row 6 (D9) — split twice in FRESH processes produces byte-identical
/// documents (both sides; the minted id is caller-supplied and
/// derived, so the whole pair is a pure function of the recipe).
#[test]
fn asm4_row6_split_bytes_agree_across_two_fresh_processes() {
    let a = asm4_spawn_probe("a");
    let b = asm4_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes split to identical bytes (D9)");
    assert!(
        a.contains("\u{1e}"),
        "the probe really wrote both documents"
    );
}

const ASM4_PROBE_OUT: &str = "ASM4_PROBE_OUT";

/// The child half of row 6: build the deterministic two-instance
/// assembly, split its second instance out, and write both documents'
/// save bytes.
#[test]
fn asm4_child_split_probe() {
    use pncad::document as d;
    let Ok(out) = std::env::var(ASM4_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm4-probe");
    let part_ref = asm2a_part(&dir, "part.pncad", "asm4-probe-part");
    let (doc, ids) = asm2a_assembly("asm4-probe-asm", part_ref, 2);
    let cut = std::collections::BTreeSet::from([ids[1]]);
    let store: std::sync::Arc<dyn d::PartResolver> =
        std::sync::Arc::new(pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean"));
    let split_out = d::split(
        &doc,
        &cut,
        d::DocumentId::derive("asm4-probe-new"),
        Tol::witness(),
        Some(&store),
        &pncad::document::Stop::default(),
    )
    .expect("legal");
    let text = format!(
        "{}\u{1e}{}",
        d::save(&split_out.part, Tol::witness()).expect("part saves"),
        d::save(&split_out.remainder, Tol::witness()).expect("remainder saves"),
    );
    std::fs::write(&out, text).expect("probe output writable");
}

fn asm4_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm4-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm4_child_split_probe"),
        None => "asm4_child_split_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM4_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bytes = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bytes
}

// ---- ASM-UPD: the pin-update door through the real store ----

/// The part `label` derives, edited in place to stand `height` tall —
/// the "the part changed on disk" move — resaved, and the store's new
/// current pin for it. An edit, not a re-authoring: every node keeps
/// its id, so every name an instance's pin reads stays the part's own.
fn asm_upd_resave_part(
    ws: &mut pncad::workspace::Workspace,
    label: &str,
    height: f64,
) -> pncad::document::ContentPin {
    use pncad::document::{DocEdit, SlotId, SlotValue};
    let (doc, _, part) = ws_doc_and_body(label);
    let doc = pncad::document::apply(
        &doc,
        &DocEdit::SetParam {
            node: part.body,
            slot: SlotId::Distance,
            value: SlotValue::Formula(len(height)),
            fresh: Vec::new(),
        },
        Tol::witness(),
    )
    .expect("the height edit is admitted")
    .doc;
    ws.resave(
        &doc,
        Replaces::Overwrite,
        &[],
        pncad::workspace::Missing::Refuse,
        Tol::witness(),
    )
    .expect("the part rewrites");
    pncad::document::content_pin(&doc, Tol::witness()).expect("the pin computes")
}

/// Row 3 — the store convenience, end to end: an assembly pinned to a
/// part, the part resaved on disk, `update_to_store` computing the new
/// pin from the store, and the applied result EVALUATING to the new
/// geometry through the real workspace.
#[test]
fn asm_upd_row3_update_to_store_picks_up_the_resaved_part() {
    use pncad::document as d;
    let dir = WsDir::new("asm-upd-e2e");
    let part_ref = asm2a_part(&dir, "part.pncad", "asm-upd-e2e-part");
    let (doc, ids) = asm2a_assembly("asm-upd-e2e-asm", part_ref, 2);
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    let vol = |b: &pncad::topo::Body<f64>| {
        pncad::topo::mass_properties(
            &pncad::topo::finish(
                pncad::topo::Built::of(pncad::topo::Body::clone(b)),
                Tol::witness(),
            )
            .expect("the measured body passes tier 3"),
            Tol::witness(),
            pinned_resolution(Tol::witness()),
        )
        .expect("mass properties")
        .enclosure
        .volume
    };
    let ev = asm2a_eval(&doc, &ws);
    let before = vol(&d::product(&doc, &ev, Tol::witness()).expect("gathers"));

    // The part changes on disk. The assembly is a self-contained
    // reproducible value, so nothing about it moves yet — that is A4,
    // and it is what makes an update an EDIT. The store kept the
    // version it pins, so it still draws that version.
    let new_pin = asm_upd_resave_part(&mut ws, "asm-upd-e2e-part", 6.0);
    assert_ne!(new_pin, part_ref.pin, "the part's content really moved");
    let behind = asm2a_eval(&doc, &ws);
    assert!(
        ids.iter().all(|&id| behind.node_error(id).is_none()),
        "the un-updated assembly resolves the version it pins"
    );
    assert_eq!(
        vol(&d::product(&doc, &behind, Tol::witness()).expect("gathers")),
        before,
        "and draws it as it was"
    );

    // The convenience reads the pin off the store; the caller applies.
    let edits = pncad::workspace::update_to_store(&doc, part_ref.id, &ws, Tol::witness())
        .expect("both sites elaborate against the store");
    assert_eq!(edits.len(), 2, "one edit per site, computed not supplied");
    let mut updated = doc.clone();
    for e in &edits {
        updated = d::apply(&updated, e, Tol::witness())
            .expect("the group applies")
            .doc;
    }

    let after_ev = asm2a_eval(&updated, &ws);
    let after = vol(&d::product(&updated, &after_ev, Tol::witness()).expect("gathers"));
    assert_eq!(
        after_ev.part_evaluations, 1,
        "both sites name one version again"
    );
    // The same 2.0 square at 1.5 → 6.0 height is exactly four times the
    // material, per instance.
    assert!(
        (after - 4.0 * before).abs() < 1e-9,
        "the new geometry is served: {before} → {after}"
    );
    assert!(
        d::mixed_pins(&updated).is_empty(),
        "a completed update leaves no multiplicity to report"
    );
}

/// Row 3b — the store's own refusals reach the convenience unchanged:
/// an id the store never scanned refuses `UnknownId` (a store miss,
/// through the existing vocabulary), and an id the store HAS but the
/// document never references refuses `Update` (an assembly question,
/// under its own arm).
#[test]
fn asm_upd_row3b_store_miss_and_unreferenced_id_refuse_apart() {
    let dir = WsDir::new("asm-upd-refuse");
    let part_ref = asm2a_part(&dir, "part.pncad", "asm-upd-refuse-part");
    let other_ref = asm2a_part(&dir, "other.pncad", "asm-upd-refuse-other");
    let (doc, _) = asm2a_assembly("asm-upd-refuse-asm", part_ref, 1);
    let ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");

    let ghost = pncad::document::DocumentId::derive("asm-upd-refuse-ghost");
    match pncad::workspace::update_to_store(&doc, ghost, &ws, Tol::witness()) {
        Err(pncad::workspace::WorkspaceError::UnknownId { id }) => assert_eq!(id, ghost),
        other => panic!("a store miss must refuse UnknownId, got {other:?}"),
    }
    match pncad::workspace::update_to_store(&doc, other_ref.id, &ws, Tol::witness()) {
        Err(pncad::workspace::WorkspaceError::Update {
            error: pncad::document::UpdateError::NoSuchReference { id },
        }) => assert_eq!(id, other_ref.id),
        other => panic!("an unreferenced id must refuse Update, got {other:?}"),
    }
    // The current pin equals the reference's, so an update-all is a
    // whole-document no-op and refuses rather than reporting success.
    match pncad::workspace::update_to_store(&doc, part_ref.id, &ws, Tol::witness()) {
        Err(pncad::workspace::WorkspaceError::Update {
            error: pncad::document::UpdateError::AlreadyPinned { id, pin },
        }) => {
            assert_eq!(id, part_ref.id);
            assert_eq!(pin, part_ref.pin);
        }
        other => panic!("an already-current id must refuse AlreadyPinned, got {other:?}"),
    }
}

/// Row 6 (D9) — the UPDATED assembly's save bytes and its evaluated
/// product agree across two fresh processes: a document reached by a
/// recorded pin move is as reproducible as one authored at the new pin
/// directly.
#[test]
fn asm_upd_row6_updated_bytes_and_product_agree_across_two_fresh_processes() {
    let a = asm_upd_spawn_probe("a");
    let b = asm_upd_spawn_probe("b");
    assert_eq!(a, b, "two fresh processes agree bit for bit (D9)");
    assert!(a.contains('\u{1e}'), "the probe really wrote both halves");
}

const ASM_UPD_PROBE_OUT: &str = "ASM_UPD_PROBE_OUT";

/// The child half of row 6: build the assembly, resave the part,
/// update to the store, and write the updated document's save bytes
/// alongside its product volume bits.
#[test]
fn asm_upd_child_update_probe() {
    use pncad::document as d;
    let Ok(out) = std::env::var(ASM_UPD_PROBE_OUT) else {
        return; // not the child — nothing to do
    };
    let dir = WsDir::new("asm-upd-probe");
    let part_ref = asm2a_part(&dir, "part.pncad", "asm-upd-probe-part");
    let (doc, _) = asm2a_assembly("asm-upd-probe-asm", part_ref, 2);
    let mut ws = pncad::workspace::Workspace::open(&dir.0).expect("the scan is clean");
    asm_upd_resave_part(&mut ws, "asm-upd-probe-part", 6.0);
    let edits = pncad::workspace::update_to_store(&doc, part_ref.id, &ws, Tol::witness())
        .expect("the elaboration holds");
    let mut updated = doc;
    for e in &edits {
        updated = d::apply(&updated, e, Tol::witness()).expect("applies").doc;
    }
    let ev = asm2a_eval(&updated, &ws);
    let volume = pncad::topo::mass_properties(
        &pncad::topo::finish(
            pncad::topo::Built::of(pncad::topo::Body::clone(
                &d::product(&updated, &ev, Tol::witness()).expect("gathers"),
            )),
            Tol::witness(),
        )
        .expect("the measured body passes tier 3"),
        Tol::witness(),
        pinned_resolution(Tol::witness()),
    )
    .expect("mass properties")
    .enclosure
    .volume;
    let text = format!(
        "{}\u{1e}{}",
        d::save(&updated, Tol::witness()).expect("the updated document saves"),
        volume.to_bits(),
    );
    std::fs::write(&out, text).expect("probe output writable");
}

fn asm_upd_spawn_probe(tag: &str) -> String {
    let exe = std::env::current_exe().expect("test exe path");
    let out = std::env::temp_dir().join(format!("asm-upd-probe-{tag}-{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::asm_upd_child_update_probe"),
        None => "asm_upd_child_update_probe".to_string(),
    };
    let status = std::process::Command::new(exe)
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env(ASM_UPD_PROBE_OUT, &out)
        .status()
        .expect("probe spawns");
    assert!(status.success(), "probe {tag} failed");
    let bytes = std::fs::read_to_string(&out).expect("probe wrote");
    let _ = std::fs::remove_file(&out);
    bytes
}

// ---------------------------------------------------------------
// The `pub use` reader the topology layer's guard uses. That every
// root export of editor-core and profile is carried is
// `scripts/gates/facade-carries-every-root-export.sh`'s.
// ---------------------------------------------------------------

/// Every name a `pub use` statement introduces — the form for reading a crate's OWN `lib.rs`, where
/// each statement's root is one of that crate's modules.
///
/// It takes a BLANKED view, never raw source: comments and literals
/// are erased by the caller, so prose naming a type is not read as an
/// export.
fn module_pub_use_names(code: &str) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut rest: &str = code;
    while let Some(at) = rest.find("pub use ") {
        rest = &rest[at + "pub use ".len()..];
        let Some(end) = rest.find(';') else { break };
        let stmt = &rest[..end];
        rest = &rest[end + 1..];
        let items = match (stmt.find('{'), stmt.rfind('}')) {
            (Some(open), Some(close)) if open < close => stmt[open + 1..close].to_string(),
            _ => stmt.rsplit("::").next().unwrap_or(stmt).to_string(),
        };
        for item in items.split(',') {
            let item = item.trim();
            if !item.is_empty() {
                names.insert(item.rsplit("::").next().unwrap_or(item).to_string());
            }
        }
    }
    names
}

// ---------------------------------------------------------------
// A layer's root as a consumer sees it, and the topology layer's
// guard.
// ---------------------------------------------------------------

/// The source with every `#[cfg(…)]`-gated item removed, attribute and
/// all.
///
/// A guard reading a layer's source for the names it exports means the
/// surface a CONSUMER can name. An item behind a `#[cfg]` is not that
/// surface: no consumer's build graph turns the feature on, so the
/// name does not exist one hop past the façade.
///
/// Takes a BLANKED view and answers one with the gated spans blanked
/// too: the attribute from its `#`, through its own bracket list
/// however that wraps, and on through the item it gates to that item's
/// terminator. Blanked rather than deleted, so every line and column
/// in the answer is still the line and column of the original.
///
/// The attribute's extent is [`balanced_end`] over its `[`, and the
/// item's is [`item_body`], so neither a wrapped `#[cfg(…)]` list nor
/// a wrapped item head can hide a gate — the shape a line test cannot
/// see, and the reason a gated item used to survive into the view
/// whole.
fn code_without_cfg_gated(code: &str) -> String {
    let mut gated: Vec<std::ops::Range<usize>> = Vec::new();
    let mut from = 0usize;
    while let Some(off) = code[from..].find("#[cfg(") {
        let at = from + off;
        // The `[`, one byte past the `#`.
        let Some(close) = balanced_end(code, at + 1) else {
            break;
        };
        let end = match item_body(code, close + 1) {
            ItemBody::Body(body) => body.end,
            ItemBody::Declaration(semi) => semi + 1,
            // A head with no terminator is broken text, not an item;
            // stop rather than blank to end of file.
            ItemBody::Unterminated => break,
        };
        gated.push(at..end);
        from = end;
    }
    // Byte for byte, so a multi-byte character inside a gated item is
    // never half-erased, and newline for newline, so the answer's line
    // structure is the original's.
    let blanked: Vec<u8> = code
        .bytes()
        .enumerate()
        .map(|(at, b)| {
            if b != b'\n' && gated.iter().any(|g| g.contains(&at)) {
                b' '
            } else {
                b
            }
        })
        .collect();
    String::from_utf8(blanked).expect("blanking never splits a character")
}

/// **The two readers that used to read a statement through a LINE,
/// each on the shape it used to miss.**
///
/// Every one of them is a NEGATIVE-claim reader — it answers "no
/// violation", "no such export", "nothing gated here" — so a shape it
/// cannot see is a false GREEN and not a false alarm. That is why each
/// row below builds the wrapped spelling rather than trusting that
/// rustfmt will never write one.
#[test]
fn the_root_readers_read_statements_not_lines() {
    // (1) The U1 guard's `use` scan, on a root that wrapped to the
    // next line. Assembled at runtime for the reason every needle in
    // this file is.
    let wrapped_use = format!("use\n    {}::Deserialize;\n", "serde");
    assert_eq!(
        use_statement_roots(&code_only(&wrapped_use)),
        vec![(1, "serde".to_string())],
        "a `use` whose root is on a continuation line is one statement, \
         reported at the line it opens on"
    );
    // The other half of that conversion: the literal-blanked view is
    // what keeps this file's own fixtures out of the guard's answer.
    let quoted = format!("let snippet = \"use {}::Deserialize;\";\n", "serde");
    assert!(
        use_statement_roots(&code_only(&quoted)).is_empty(),
        "a `use` inside a string literal is a fixture, not an import"
    );

    // (2) `code_without_cfg_gated`. The LINE was this reader's unit,
    // so an attribute sharing its line with the item it gates took
    // the item AFTER it as well — a root export silently absent from
    // the view a completeness guard then passes over.
    let inline_gate = "#[cfg(feature = \"x\")] pub struct Gated;\npub struct Kept;\n";
    let view = code_without_cfg_gated(&code_and_literals(inline_gate));
    assert!(
        !view.contains("Gated") && view.contains("Kept"),
        "the gate ends where its ITEM ends, not where its line does: {view:?}"
    );
    // And the shape whose list wrapped, which the attribute's own
    // brackets now decide rather than a line test.
    let wrapped_gate = "#[cfg(\n    feature = \"x\"\n)]\npub struct Gated;\npub struct Kept;\n";
    let view = code_without_cfg_gated(&code_and_literals(wrapped_gate));
    assert!(
        !view.contains("Gated") && view.contains("Kept"),
        "a wrapped `#[cfg(…)]` gates exactly the item under it: {view:?}"
    );
    assert_eq!(
        view.lines().count(),
        wrapped_gate.lines().count(),
        "blanked rather than deleted, so every line is where it was"
    );
}

/// **The topology layer's guard: whole but for its construction tier.**
///
/// `crate::topo` is a glob of the topo crate with the construction
/// tier's modules shadowed by private empty ones (`src/topo.rs`), so the
/// layer cannot drift except through the shadows. This pins what the
/// curation rests on:
///
/// - the glob is there;
/// - the shadows are derived, not listed: `construction`, `movefac`
///   (which holds tier doors and nothing public) and every module
///   `construction` re-exports the tier's vocabulary from, but for one
///   that is private to topo, each still a public module of topo (a
///   shadow over a module topo no longer has is stale);
/// - no `pub use` in topo's root or in any public module left
///   unshadowed names a tier name (the trait `Construct` or its
///   vocabulary) or globs through a shadowed module, either of which
///   would carry the tier past the shadows.
///
/// The doors themselves are methods: that none is public on `Body` is
/// topo's own pin (`source_walk::every_construction_door_is_a_crate_private_body_method`).
#[test]
fn the_topo_layer_is_whole_but_for_its_construction_tier() {
    let (_, facade) = FACADE_SOURCES
        .iter()
        .find(|(name, _)| *name == "topo.rs")
        .unwrap_or_else(|| panic!("FACADE_SOURCES no longer lists src/topo.rs"));
    let facade = code_and_literals(facade);
    // Spelled in pieces: this file names the kernel only through the
    // façade (`this_file_reaches_the_kernel_only_through_pncad`).
    let glob = ["pub use ::", "topo", "::*;"].concat();
    assert!(
        facade.contains(&glob),
        "src/topo.rs no longer re-exports the topo layer by glob"
    );
    let shadows: std::collections::BTreeSet<String> = facade
        .lines()
        .filter_map(|line| line.trim().strip_prefix("mod ")?.strip_suffix(" {}"))
        .map(str::to_owned)
        .collect();

    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../topo/src");
    let read = |path: &std::path::Path| {
        let text = std::fs::read_to_string(path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        code_without_cfg_gated(&code_and_literals(&text))
    };
    let root = read(&src.join("lib.rs"));
    let construction = read(&src.join("construction.rs"));
    let mut tier = module_pub_use_names(&construction);
    assert!(
        tier.len() > 10,
        "the scanner read only {} tier names",
        tier.len()
    );
    tier.insert("Construct".to_owned());
    let mut derived: std::collections::BTreeSet<String> =
        ["construction", "movefac"].map(str::to_owned).into();
    for stmt in construction.split("pub use crate::").skip(1) {
        let module = stmt.split("::").next().unwrap_or_default().trim();
        // A module private to topo is not in its glob.
        if !root.contains(&format!("pub(crate) mod {module};")) {
            derived.insert(module.to_owned());
        }
    }
    assert_eq!(
        shadows, derived,
        "the façade's shadows are the construction tier's public modules"
    );

    for module in &shadows {
        assert!(
            root.contains(&format!("pub mod {module};")),
            "the shadow `{module}` names no public module of topo: drop it"
        );
    }
    // The root, and every file of every public module left unshadowed.
    let mut files = vec![src.join("lib.rs")];
    let public: Vec<&str> = root
        .lines()
        .filter_map(|l| l.trim().strip_prefix("pub mod ")?.strip_suffix(';'))
        .collect();
    assert!(
        public.len() > 20,
        "read only {} public modules",
        public.len()
    );
    for module in public.iter().filter(|m| !shadows.contains(**m)) {
        let file = src.join(format!("{module}.rs"));
        if file.exists() {
            files.push(file);
        }
        let mut dirs = vec![src.join(module)];
        while let Some(dir) = dirs.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
    }
    let ident = |c: char| c.is_alphanumeric() || c == '_';
    let mut carried = Vec::new();
    for file in &files {
        let code = read(file);
        let mut rest = code.as_str();
        while let Some(at) = rest.find("pub use ") {
            rest = &rest[at + "pub use ".len()..];
            let Some(end) = rest.find(';') else { break };
            let stmt = &rest[..end];
            rest = &rest[end + 1..];
            let names: Vec<&str> = stmt
                .split(|c| !ident(c))
                .filter(|w| !w.is_empty())
                .collect();
            let named = names.iter().any(|n| tier.contains(*n));
            let globbed = stmt.contains('*') && names.iter().any(|n| shadows.contains(*n));
            if named || globbed {
                carried.push(format!("{}: pub use {}", file.display(), stmt.trim()));
            }
        }
    }
    assert!(
        carried.is_empty(),
        "a `pub use` carries the construction tier past the façade's shadows: {carried:#?}"
    );
}

/// The layers whose surfaces the façade curates name by name, and
/// which therefore have a completeness guard above. Anything not here
/// must be re-exported whole; the test below is what makes that an
/// enforced dichotomy rather than a description.
const PER_NAME_GUARDED: [&str; 3] = ["editor_core", "profile", "topo"];

/// Every crate the façade re-exports WHOLE at its root — `pub use
/// foo;`, no path and no brace list — so every name that crate's root
/// exports is nameable one hop past the façade by construction.
fn whole_crate_re_exports(code: &str) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut rest: &str = code;
    while let Some(at) = rest.find("pub use ") {
        rest = &rest[at + "pub use ".len()..];
        let Some(end) = rest.find(';') else { break };
        let stmt = rest[..end].trim();
        rest = &rest[end + 1..];
        if !stmt.is_empty() && stmt.chars().all(|c| c.is_alphanumeric() || c == '_') {
            names.insert(stmt.to_string());
        }
    }
    names
}

/// Every path dependency of the façade's manifest, as a crate
/// identifier. A path dependency is a workspace layer; a registry or
/// workspace-inherited one (the OS entropy crate) is not a surface
/// this crate presents, and the `path` key is what tells them apart.
fn facade_layer_dependencies(manifest: &str) -> std::collections::BTreeSet<String> {
    let mut names = std::collections::BTreeSet::new();
    let mut in_dependencies = false;
    for line in manifest.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_dependencies = line == "[dependencies]";
            continue;
        }
        if !in_dependencies || line.starts_with('#') {
            continue;
        }
        let Some((name, value)) = line.split_once('=') else {
            continue;
        };
        if !value.contains("path = \"../") {
            continue;
        }
        names.insert(name.trim().replace('-', "_"));
    }
    names
}

/// **The scope of the guards above is measured, not asserted.**
///
/// Each completeness guard covers one layer, and the reason the
/// others need none is that they are re-exported whole. That reason
/// was a sentence in a doc comment: nothing checked that the whole
/// re-export was still there, and nothing noticed that a second layer
/// had already left the whole-re-export set and gained no guard.
///
/// So this reads the manifest for the layers the façade depends on and
/// puts each in exactly one of two buckets — whole-re-exported at the
/// façade root, or per-name guarded here. A layer in neither is the
/// unwatched case, and a layer in both is a guard maintained over a
/// surface that cannot drift. Adding a dependency, or narrowing a
/// whole re-export into a curated module the way the profile layer's
/// was narrowed, lands in this test on the same commit.
///
/// It does NOT claim the curated lists are the right ones — that is
/// the guards' job for two layers and nobody's for the other ten,
/// which is exactly right: for those ten there is no list to be wrong.
#[test]
fn every_facade_layer_is_whole_re_exported_or_per_name_guarded() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let manifest_path = manifest_dir.join("Cargo.toml");
    let manifest = std::fs::read_to_string(&manifest_path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", manifest_path.display()));
    let layers = facade_layer_dependencies(&manifest);
    assert!(
        layers.len() > 8,
        "the manifest scanner found only {} path dependencies — the \
         manifest's shape changed and this guard was about to pass \
         vacuously",
        layers.len()
    );

    let (_, root_src) = FACADE_SOURCES
        .iter()
        .find(|(name, _)| *name == "lib.rs")
        .unwrap_or_else(|| panic!("FACADE_SOURCES no longer lists the façade root"));
    let whole = whole_crate_re_exports(&code_and_literals(root_src));

    let unclassified: Vec<&str> = layers
        .iter()
        .map(String::as_str)
        .filter(|layer| whole.contains(*layer) == PER_NAME_GUARDED.contains(layer))
        .collect();
    assert!(
        unclassified.is_empty(),
        "{} façade layer(s) are not in exactly one of the two buckets:\n  {}\n\
         A layer is either re-exported whole at the façade root — in which \
         case its surface cannot drift from the façade's — or curated name \
         by name, in which case it needs a completeness guard in this file \
         and an entry in PER_NAME_GUARDED.",
        unclassified.len(),
        unclassified.join("\n  ")
    );

    // The buckets are about THIS crate's layers, so neither may name
    // something the manifest does not.
    let unknown: Vec<&str> = whole
        .iter()
        .map(String::as_str)
        .chain(PER_NAME_GUARDED)
        .filter(|name| !layers.contains(*name))
        .collect();
    assert!(
        unknown.is_empty(),
        "{} name(s) are bucketed as façade layers but are not path \
         dependencies of this crate:\n  {}",
        unknown.len(),
        unknown.join("\n  ")
    );
}

/// **The crate doc's claim about the authoring seams, guarded.**
///
/// The claim is that every [`pncad::authoring`] seam is a single
/// kernel constructor call except two — `validated`, the
/// `Profile::new` + `Profile::validate` pair, and `polygon`, the
/// PATHS-lattice chain a coordinate table lowers to.
///
/// The failure mode this watches is the roster moving under a
/// sentence about it: a prose COUNT is checked only when someone
/// happens to look, so the roster is asserted by name here instead.
/// Adding or removing a seam fails here, and so does a second seam
/// chaining a `Profile::validate` onto its constructor. That chain is
/// matched as `.validate(` and not as `).validate(`, because the
/// receiver and the call it chains onto need not share a line: a
/// chain rustfmt wrapped is the same hit.
///
/// **Not guarded, stated:** "a single kernel constructor call" is
/// about a body's SHAPE, and counting calls in source text is the
/// kind of scan that reports its own parser rather than the code. The
/// chain check reads ONE shape, `validated`'s; `polygon`'s multi-call
/// shape is a lattice chain this scan does not look for, and what
/// holds it to its documented behaviour is its own doctest and the
/// door tests above. The roster plus the chain check is what a text
/// scan can honestly assert; the rest is the per-function rustdoc.
#[test]
fn the_authoring_seam_roster_is_what_the_crate_doc_claims() {
    let code = code_and_literals(include_str!("../src/authoring.rs"));
    let mut seams: Vec<&str> = Vec::new();
    let mut chaining: Vec<&str> = Vec::new();
    let mut current: Option<&str> = None;
    for line in code.lines() {
        if let Some(rest) = line.strip_prefix("pub fn ") {
            let name = rest
                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .next()
                .unwrap_or("");
            seams.push(name);
            current = Some(name);
            continue;
        }
        // A body line: column 0 `}` closes the function.
        if line.starts_with('}') {
            current = None;
        } else if let Some(name) = current
            && line.contains(".validate(")
        {
            chaining.push(name);
        }
    }
    seams.sort_unstable();
    assert_eq!(
        seams,
        ["p2", "p3", "polygon", "real", "v2", "v3", "validated"],
        "the authoring seam roster moved — re-read the crate doc's \
         sentence about it before changing this list"
    );
    assert_eq!(
        chaining,
        ["validated"],
        "`validated` is documented as the seam that chains \
         `Profile::validate` onto its constructor; another seam now \
         does too, so the crate doc's claim needs re-wording"
    );
}

// ---------------------------------------------------------------
// The north-star audit's roster, guarded.
// ---------------------------------------------------------------

/// Every `demos/tour/src/*.rs` file, by file name and comment-stripped
/// text, read from disk rather than `include_str!`-ed one by one.
///
/// Read from disk ON PURPOSE: `demos/tour` is a workspace-EXCLUDED
/// root, so this crate cannot depend on it and cannot see its types —
/// the tour's roster is only ever available here as source TEXT. A
/// fixed list of `include_str!`s would also be a second hand-kept
/// roster, which is exactly the drift the guard below exists to
/// catch: a new scene module has to be picked up by the scan itself,
/// with no edit here.
///
/// `lib.rs` is excluded: it DEFINES `struct TourStop` and builds none.
/// Files behind a cargo feature (`probe`, `tessbudget`) are read like
/// any other — a text scan cannot see `cfg`, and reading them is the
/// safe direction, since a stop the tour builds only sometimes is
/// still a stop the audit owes a row.
fn tour_sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../demos/tour/src");
    let entries =
        std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("reading {}: {e}", dir.display()));
    let mut out: Vec<(String, String)> = Vec::new();
    for entry in entries {
        let path = entry.expect("a readable directory entry").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a UTF-8 file name")
            .to_string();
        if name == "lib.rs" {
            continue;
        }
        let text = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        out.push((name, code_and_literals(&text)));
    }
    out.sort();
    assert!(
        !out.is_empty(),
        "no tour scene sources at {}",
        dir.display()
    );
    out
}

/// The text of a struct literal's FIRST field: everything from `from`
/// (the index just past the literal's opening brace) to the first
/// comma at nesting depth zero, with runs of whitespace collapsed.
///
/// Depth tracking is what lets a `match` arm list or a nested call sit
/// inside the field without ending it, and string tracking is what
/// keeps a comma inside a caption from ending it.
fn first_struct_field(code: &str, from: usize) -> String {
    let b = code.as_bytes();
    let (mut i, mut depth, mut in_str) = (from, 0usize, false);
    let mut out = String::new();
    while i < b.len() {
        let c = b[i] as char;
        if in_str {
            if c == '\\' {
                out.push(c);
                i += 1;
                if i < b.len() {
                    out.push(b[i] as char);
                    i += 1;
                }
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            out.push(c);
            i += 1;
            continue;
        }
        match c {
            '"' => in_str = true,
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            }
            ',' if depth == 0 => break,
            _ => {}
        }
        out.push(c);
        i += 1;
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every string literal in `s`, in order.
fn string_literals(s: &str) -> Vec<String> {
    let b = s.as_bytes();
    let (mut i, mut out) = (0usize, Vec::new());
    while i < b.len() {
        if b[i] == b'"' {
            let mut lit = String::new();
            i += 1;
            while i < b.len() && b[i] != b'"' {
                if b[i] == b'\\' {
                    i += 1;
                }
                if i < b.len() {
                    lit.push(b[i] as char);
                    i += 1;
                }
            }
            i += 1;
            out.push(lit);
        } else {
            i += 1;
        }
    }
    out
}

/// True when the byte at `at` starts a whole identifier token (the
/// character before it cannot continue an identifier).
fn token_starts_at(code: &str, at: usize) -> bool {
    !code[..at]
        .chars()
        .next_back()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

/// Every first-position string-literal argument of a call to `ident`
/// in `code` — the resolver for a stop name that arrives as a
/// `&'static str` PARAMETER rather than as a literal at the struct.
/// Definitions (`fn ident(`) are skipped; only calls are read.
fn first_arg_literals(code: &str, ident: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut from = 0usize;
    while let Some(off) = code[from..].find(ident) {
        let at = from + off;
        from = at + ident.len();
        if !token_starts_at(code, at) {
            continue;
        }
        let rest = &code[at + ident.len()..];
        let paren = rest.len() - rest.trim_start().len();
        if rest.as_bytes().get(paren) != Some(&b'(') {
            continue;
        }
        let before = code[..at].trim_end();
        if before.ends_with("fn") || before.ends_with("let") {
            continue;
        }
        let arg = first_struct_field(code, at + ident.len() + paren + 1);
        let lits = string_literals(&arg);
        if lits.len() == 1 && arg == format!("\"{}\"", lits[0]) {
            out.push(lits.into_iter().next().expect("one literal"));
        }
    }
    out
}

/// **The tour's stop roster, read out of its own source text.**
///
/// Returns the names, the number of `Stop { … }` literal sites the
/// scan found, and one complaint per site it could not resolve. A
/// complaint is a FAILURE, never a silent omission: the whole point
/// is that the guard below cannot under-report the roster.
///
/// The scan walks every `Stop {` struct literal (a `-> Stop {`
/// function signature is not one) and reads its FIRST field, which is
/// `name` in every case because that is the field's position in
/// `lib.rs`'s definition. Three forms are understood:
///
/// 1. `name: "literal"` — the common case;
/// 2. `name: match … { … "a", … "b" }` — every literal in the arms
///    (no stop writes this form today);
/// 3. `name,` — the field-init shorthand, where the name is either a
///    `let name: &'static str = match …` a few lines up (`heatsink`)
///    or a `&'static str` PARAMETER of the enclosing `fn` or closure,
///    in which case the names are the first-position literals at that
///    helper's call sites (`bodies`' `stop`, `skinned`'s and
///    `letterforms`' `shadow`).
///
/// **What this scan can and cannot see, stated rather than assumed.**
/// It can see any stop whose name reaches `Stop.name` as a literal by
/// one of those three routes, which is every stop the tour has. It
/// CANNOT see a name computed at run time (a `format!`, a name read
/// from a file, a literal reached through a second helper hop) — and
/// it does not pretend to: such a site produces a complaint naming
/// the file and the field text, so the failure mode is a red build
/// asking for the scan to be taught, never a quietly short roster.
/// It also cannot see `cfg`, so it reads feature-gated modules too
/// (the safe direction — see [`tour_sources`]).
fn tour_stop_roster() -> (std::collections::BTreeSet<String>, usize, Vec<String>) {
    const DECL: &str = "name: &'static str";
    // The tour's scene struct (`TourStop`, so it is never read as the
    // measurement's `topo::Stop`).
    const STRUCT: &str = "TourStop";
    let mut names = std::collections::BTreeSet::new();
    let mut sites = 0usize;
    let mut complaints: Vec<String> = Vec::new();

    for (file, code) in tour_sources() {
        let mut from = 0usize;
        while let Some(off) = code[from..].find(STRUCT) {
            let at = from + off;
            from = at + STRUCT.len();
            if !token_starts_at(&code, at) {
                continue;
            }
            let rest = &code[at + STRUCT.len()..];
            let gap = rest.len() - rest.trim_start().len();
            if rest.as_bytes().get(gap) != Some(&b'{') {
                continue;
            }
            // `-> TourStop {` opens a function body, not a literal.
            if code[..at].trim_end().ends_with("->") {
                continue;
            }
            sites += 1;
            let field = first_struct_field(&code, at + STRUCT.len() + gap + 1);
            let found: Vec<String> = if field == "name" {
                // The shorthand: resolve the binding that dominates.
                let Some(decl) = code[..at].rfind(DECL) else {
                    complaints.push(format!(
                        "{file}: a `name,` shorthand with no `{DECL}` before it"
                    ));
                    continue;
                };
                let after = code[decl + DECL.len()..].trim_start();
                if let Some(init) = after.strip_prefix('=') {
                    let end = init.find(';').unwrap_or(init.len());
                    string_literals(&init[..end])
                } else {
                    // A parameter: find the `(` or `|` that opens the
                    // list, then the `fn`/`let` name in front of it.
                    let head = &code[..decl];
                    let Some(open) = head.rfind(['(', '|']) else {
                        complaints.push(format!(
                            "{file}: `{DECL}` with no parameter-list opener before it"
                        ));
                        continue;
                    };
                    let owner: String = head[..open]
                        .trim_end()
                        .trim_end_matches('=')
                        .trim_end()
                        .chars()
                        .rev()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect();
                    if owner.is_empty() {
                        complaints.push(format!(
                            "{file}: `{DECL}` in a parameter list with no named owner"
                        ));
                        continue;
                    }
                    first_arg_literals(&code, &owner)
                }
            } else if let Some(expr) = field.strip_prefix("name:") {
                let expr = expr.trim();
                let lits = string_literals(expr);
                // Form 1 (one literal, and the expression IS that
                // literal) or form 2 (a `match` whose arms are
                // literals) — the same answer either way, the two
                // shapes kept apart so a third form falls through.
                let one_literal = lits.len() == 1 && expr == format!("\"{}\"", lits[0]);
                if one_literal || (expr.starts_with("match") && !lits.is_empty()) {
                    lits
                } else {
                    complaints.push(format!(
                        "{file}: a `Stop` whose name is neither a literal nor a \
                         match over literals: `{expr}`"
                    ));
                    continue;
                }
            } else {
                complaints.push(format!(
                    "{file}: a `Stop` literal whose FIRST field is not `name`: `{field}`"
                ));
                continue;
            };
            if found.is_empty() {
                complaints.push(format!("{file}: a `Stop` site resolved to no name at all"));
            }
            names.extend(found);
        }
    }
    (names, sites, complaints)
}

/// The page's own text, so the guards below read exactly what
/// `guide::north_star_audit` renders.
const AUDIT_PAGE: &str = include_str!("../../../docs/guide/north-star-audit.md");

/// The body of one `## `-level section of a Markdown page: everything
/// after the heading line, up to the next `## ` heading or the end.
///
/// Scoping every table read to its own section is what keeps a row of
/// one table from being read as a row of another — the audit's row
/// numbers and the gap list's ids live in different sections and are
/// parsed by different rules.
fn markdown_section<'a>(page: &'a str, heading: &str) -> &'a str {
    let at = page
        .find(heading)
        .unwrap_or_else(|| panic!("the audit page has no `{heading}` heading"));
    let rest = &page[at + heading.len()..];
    match rest.find("\n## ") {
        Some(end) => &rest[..end],
        None => rest,
    }
}

/// One Markdown table row's cells, or `None` for a line that is not a
/// row (or is the `|---|` separator).
fn table_cells(line: &str) -> Option<Vec<&str>> {
    let t = line.trim();
    if !t.starts_with('|') {
        return None;
    }
    let cells: Vec<&str> = t.trim_matches('|').split('|').map(str::trim).collect();
    if cells
        .iter()
        .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':'))
    {
        return None;
    }
    Some(cells)
}

/// The first backtick-quoted run in a cell — a row's scene name, kept
/// apart from the annotations the cell also carries (`(glued)`,
/// `(13 bodies)`).
fn first_backticked(cell: &str) -> Option<&str> {
    let start = cell.find('`')? + 1;
    let len = cell[start..].find('`')?;
    Some(&cell[start..start + len])
}

/// One audit row: its number, its scene, its verdict text and its gap
/// cell.
struct AuditRow {
    number: usize,
    scene: String,
    verdict: String,
    gap: String,
}

/// Every row of the audit table — the rows of the `## The audit`
/// section whose first cell is a number, which is what tells a scene
/// row apart from that section's prose and its header.
fn audit_rows() -> Vec<AuditRow> {
    let mut out = Vec::new();
    for line in markdown_section(AUDIT_PAGE, "\n## The audit\n").lines() {
        let Some(cells) = table_cells(line) else {
            continue;
        };
        let Ok(number) = cells[0].parse::<usize>() else {
            continue;
        };
        assert!(
            cells.len() >= 4,
            "audit row {number} has {} cells, not the table's five",
            cells.len()
        );
        let scene = first_backticked(cells[1])
            .unwrap_or_else(|| panic!("audit row {number} names no scene in backticks"));
        out.push(AuditRow {
            number,
            scene: scene.to_string(),
            verdict: cells[2].to_string(),
            gap: cells[3].to_string(),
        });
    }
    out
}

/// **The audit page has a row for every tour stop, and every row is a
/// tour stop.**
///
/// `docs/guide/north-star-audit.md` measures the tour against the
/// ratified goal — every demo authorable through the Python bindings
/// — scene by scene. Its test (`crates/pncad-py/tests/test_north_star.py`)
/// checks that its YES rows still build and that its NO rows' gaps
/// are still absent, so a door LANDING fails loudly. Nothing checked
/// the other axis: a tour stop ARRIVING was a silent non-row, and the
/// page sat at 34 rows against a tour of 47 until this guard was
/// written.
///
/// So this is that axis, in both directions:
///
/// - **growth** — a stop with no row fails here, naming itself;
/// - **decay** — a row naming a scene the tour no longer builds fails
///   too, because a stale row is a measurement of nothing.
///
/// The roster comes from the tour's own source text
/// ([`tour_stop_roster`], whose docs state exactly what that scan can
/// and cannot see), because `demos/tour` is a workspace-excluded root
/// this crate cannot depend on. The scan REFUSES rather than
/// under-reports: a `Stop` whose name it cannot resolve is a
/// complaint here, not a missing row.
///
/// **Not guarded, stated:** that each row's verdict is CORRECT. That
/// is what the Python suite executes for the YES rows and pins as
/// absences for the NO rows; a text scan can only insist that every
/// scene is graded.
#[test]
fn the_north_star_audit_has_a_row_for_every_tour_stop() {
    let (roster, sites, complaints) = tour_stop_roster();
    assert!(
        complaints.is_empty(),
        "the tour builds {} `Stop` value(s) this scan cannot resolve to a name — \
         teach it the new form rather than letting the roster run short:\n  {}",
        complaints.len(),
        complaints.join("\n  ")
    );
    // Vacuity floors: a scan that found almost nothing would pass
    // every set comparison below while measuring nothing at all.
    assert!(
        sites >= 30,
        "the scan found only {sites} `Stop` literal site(s) in the tour — its \
         source shape changed and this guard was about to pass vacuously"
    );
    assert!(
        roster.len() >= 40,
        "the scan resolved only {} stop name(s) — same alarm",
        roster.len()
    );

    let rows = audit_rows();
    assert!(
        rows.len() >= 40,
        "the audit table parsed to only {} row(s) — its shape changed and this \
         guard was about to pass vacuously",
        rows.len()
    );
    let numbering: Vec<usize> = rows.iter().map(|r| r.number).collect();
    assert_eq!(
        numbering,
        (1..=rows.len()).collect::<Vec<_>>(),
        "the audit table's row numbers are not 1..{} in order — the count in \
         the page's headline is read off them",
        rows.len()
    );

    let listed: std::collections::BTreeSet<String> = rows.iter().map(|r| r.scene.clone()).collect();
    assert_eq!(
        listed.len(),
        rows.len(),
        "the audit table names a scene twice"
    );

    let unrowed: Vec<&String> = roster.difference(&listed).collect();
    assert!(
        unrowed.is_empty(),
        "the tour builds {} stop(s) the north-star audit has no row for:\n  {}\n\
         Grade each against the bound surface and add its row (and re-derive \
         every count on the page off the table you end up with).",
        unrowed.len(),
        unrowed
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );
    let retired: Vec<&String> = listed.difference(&roster).collect();
    assert!(
        retired.is_empty(),
        "the north-star audit has {} row(s) for scene(s) the tour no longer \
         builds:\n  {}\n\
         Remove each and re-derive the counts.",
        retired.len(),
        retired
            .iter()
            .map(|s| s.as_str())
            .collect::<Vec<_>>()
            .join("\n  ")
    );
}

/// **The audit page's tallies are counted off its own rows.**
///
/// The page says so in terms — *"the rows are the record and the
/// tallies are derived — every number above is counted off the table
/// just now, never carried forward"* — and it says so because the
/// discipline has failed twice in its history (a headline that read
/// 26 = 23 + 3 against a table saying 25 + 3; two gap counts off by
/// one). Prose cannot hold a promise like that; this does.
///
/// Two tallies are checked, both purely mechanical:
///
/// 1. the **headline paragraph** — every number it writes, in order:
///    authorable of total, then the outright/degraded split, then the
///    blocked count — against the rows' own YES/YES\*/NO verdicts.
///    The whole paragraph rather than its first clause, because the
///    drift that happened was BETWEEN the headline's total and its
///    own split;
/// 2. each gap's **stops** column against the number of rows naming
///    that gap as their primary blocker.
///
/// **Not guarded, stated:** the prose arithmetic sentence under the
/// gap list, which re-says the partition row by row, and the per-row
/// narrative in the last column. Those are re-derived by hand at each
/// revision; what this guard buys is that the numbers they are
/// derived FROM cannot drift unnoticed.
#[test]
fn the_north_star_audits_tallies_are_derived_from_its_rows() {
    let rows = audit_rows();
    let (mut yes, mut yes_star, mut no) = (0usize, 0usize, 0usize);
    for row in &rows {
        if row.verdict.contains("NO") {
            no += 1;
        } else if row.verdict.contains("YES") {
            // The page writes an outright YES in bold (`**YES**`) and
            // the degraded mark as `YES` plus an ESCAPED asterisk, so
            // the backslash is what tells them apart — the bold
            // markers are asterisks too.
            if row.verdict.contains('\\') {
                yes_star += 1;
            } else {
                yes += 1;
            }
        } else {
            panic!(
                "audit row {} has an unreadable verdict: `{}`",
                row.number, row.verdict
            );
        }
    }
    assert_eq!(
        yes + yes_star + no,
        rows.len(),
        "every row is YES, YES* or NO"
    );

    // The headline PARAGRAPH — every number in it, in the order it
    // writes them: authorable of total, then the outright/degraded
    // split, then the blocked count. Reading the whole paragraph
    // rather than one clause is deliberate: the drift that happened
    // was between the headline's total and its own split, which a
    // guard reading only the first clause would have missed.
    let head = "**Result: ";
    let at = AUDIT_PAGE
        .find(head)
        .expect("the audit page opens with its Result headline");
    let tail = &AUDIT_PAGE[at + head.len()..];
    let end = tail.find("\n\n").expect("the headline is a paragraph");
    let sentence: String = tail[..end].split_whitespace().collect::<Vec<_>>().join(" ");
    let numbers: Vec<usize> = sentence
        .split(|c: char| !c.is_ascii_digit())
        .filter(|w| !w.is_empty())
        .map(|w| w.parse::<usize>().expect("a decimal count"))
        .collect();
    assert_eq!(
        numbers,
        vec![yes + yes_star, rows.len(), yes, yes_star, no],
        "the headline reads `{sentence}`, but the table says {} of {} \
         (YES {yes} + YES* {yes_star}, NO {no})",
        yes + yes_star,
        rows.len()
    );

    // The gap list's `stops` column, per gap id.
    let mut blocked: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
    for row in &rows {
        if let Some(id) = row.gap.strip_prefix('G')
            && id.chars().all(|c| c.is_ascii_digit())
        {
            *blocked.entry(row.gap.clone()).or_default() += 1;
        }
    }

    let section = markdown_section(AUDIT_PAGE, "\n## The gap list\n");
    let mut stops_col: Option<usize> = None;
    let mut checked: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for line in section.lines() {
        let Some(cells) = table_cells(line) else {
            // A blank line or prose ends the table that was in flight.
            if !line.trim().starts_with('|') {
                stops_col = None;
            }
            continue;
        };
        if let Some(col) = cells.iter().position(|c| *c == "stops") {
            stops_col = Some(col);
            continue;
        }
        let Some(col) = stops_col else { continue };
        let id = cells[0];
        if !(id.starts_with('G') && id[1..].chars().all(|c| c.is_ascii_digit())) {
            continue;
        }
        let claimed: usize = cells[col]
            .split(|c: char| !c.is_ascii_digit())
            .find(|w| !w.is_empty())
            .unwrap_or_else(|| panic!("gap {id}'s `stops` cell states no number"))
            .parse()
            .expect("a decimal count");
        let actual = blocked.get(id).copied().unwrap_or(0);
        assert_eq!(
            claimed, actual,
            "gap {id} claims it blocks {claimed} stop(s); {actual} row(s) name \
             it as their primary blocker"
        );
        checked.insert(id);
    }
    // Every gap that a row names had its count read above, so a list that
    // no longer parses fails here too.
    let unread: Vec<&String> = blocked
        .keys()
        .filter(|id| !checked.contains(id.as_str()))
        .collect();
    assert!(
        unread.is_empty(),
        "rows name gap id(s) with no `stops` count read from the gap list: {unread:?}"
    );
}

// ---- M10-1: distributions authored, saved, reloaded, and read ----

/// **A first-time user's whole loop, façade-only** (ERROR-DESIGN
/// E1/E2): declare two parameters — one with a normal, one with a
/// worst-case band — save the document, load it back, then read the
/// analyzed box and the mass columns.
///
/// The two halves the row exists to pin: the annotation survives the
/// round trip bit for bit, and the band REFUSES to be priced while the
/// normal answers, so the difference between "I know the spread" and
/// "I know only the limits" is visible from outside the crate.
#[test]
fn distributions_author_save_reload_and_analyze_through_the_facade() {
    use pncad::analysis::{AnalysisPolicy, MeasureUnavailable, analyzed_box, box_mass, tail_mass};
    use pncad::document::{
        Dimension, Distribution, DocEdit, FreeVar, ProfileDoc, VarName, apply, load, save,
    };

    let declare = |doc: &ProfileDoc, name: &'static str, value: FreeVar| {
        apply(
            doc,
            &DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: pncad::document::VarDecl::Free(value),
            },
            Tol::witness(),
        )
        .expect("the parameter declaration applies")
        .doc
    };
    let doc = ProfileDoc::empty_derived("m10-1-e2e", Tol::witness());
    let doc = declare(
        &doc,
        "bore_r",
        FreeVar::continuous_with(
            Dimension::Length,
            0.004,
            Distribution::Normal { sigma: 5e-6 },
        ),
    );
    let doc = declare(
        &doc,
        "plate_t",
        FreeVar::continuous_with(
            Dimension::Length,
            0.012,
            Distribution::Band {
                lo: -2e-4,
                hi: 2e-4,
            },
        ),
    );

    let text = save(&doc, Tol::witness()).expect("the annotated document saves");
    let back = load(&text, Tol::witness()).expect("and loads");
    assert!(back.bit_eq(&doc), "the annotation round-trips bit for bit");

    let policy = AnalysisPolicy::default();
    let boxed = analyzed_box(&back, &policy);
    let bore = boxed
        .get(back.var_named("bore_r").expect("declared"))
        .expect("the annotated parameter is an axis");
    let plate = boxed
        .get(back.var_named("plate_t").expect("declared"))
        .expect("so is the banded one");

    // The normal's box is the ±3σ quantile box; the band's IS its
    // support.
    assert!(
        (bore.offsets.hi - 15e-6).abs() < 1e-8,
        "±3σ of 5 µm, got {}",
        bore.offsets.hi
    );
    assert_eq!(plate.offsets.lo, -2e-4);
    assert_eq!(plate.offsets.hi, 2e-4);
    assert_eq!(
        plate.absolute(),
        (0.012 - 2e-4, 0.012 + 2e-4),
        "absolute limits read off the nominal"
    );

    // The tail column: the normal leaves a little outside its box, the
    // band leaves nothing outside its own support.
    let bore_tail = tail_mass(
        &boxed.spoken(back.var_named("bore_r").expect("declared")),
        &bore.distribution.expect("annotated"),
        &bore.offsets,
    )
    .expect("a normal is priceable");
    assert!(
        bore_tail > 0.0 && bore_tail < 1e-2,
        "the ±3σ box leaves ~0.27% outside, got {bore_tail}"
    );
    assert_eq!(
        tail_mass(
            &boxed.spoken(back.var_named("plate_t").expect("declared")),
            &plate.distribution.expect("annotated"),
            &plate.offsets
        ),
        Ok(0.0)
    );

    // Pricing a sub-box: the normal answers, the band refuses BY NAME.
    let half = box_mass(
        &boxed.spoken(back.var_named("bore_r").expect("declared")),
        &bore.distribution.expect("annotated"),
        (0.0, bore.offsets.hi),
    )
    .expect("a normal prices a leaf");
    assert!((half - 0.5 * (1.0 - bore_tail)).abs() < 1e-9, "{half}");
    match box_mass(
        &boxed.spoken(back.var_named("plate_t").expect("declared")),
        &plate.distribution.expect("annotated"),
        (0.0, 1e-4),
    ) {
        Err(MeasureUnavailable::BandHasNoMeasure { param }) => {
            assert_eq!(param.name(), Some(&VarName::from_static("plate_t")));
        }
        other => panic!("a band must refuse to price a leaf, got {other:?}"),
    }
}

/// A user's program through the façade, holding the unit-vector
/// witness: a `PoseValue`'s fields ARE witnesses, and the doors that
/// take or mint the type are reached without naming a second crate.
mod unit_vector_witness_through_the_facade {
    use pncad::document::PoseValue;
    use pncad::geom_core::{Band, Point3, Tol, UnitVec3, UnitVec3Error, Vec3};

    pncad::geom_core::decisions! {
        /// Decisions a program of its own declares.
        enum Asked {
            Turned,
            AnyName,
        }
    }

    fn bits(v: Vec3<f64>) -> [u64; 3] {
        [v.x.to_bits(), v.y.to_bits(), v.z.to_bits()]
    }

    /// Witnesses minted from UNNORMALIZED vectors, as a user types
    /// them, are the normalized values; they reach the witness doors as
    /// the type, and the frame doors that still take a bare vector
    /// decide the same direction a second time to the same bits.
    #[test]
    fn a_users_witnesses_reach_the_doors() {
        use pncad::geom_core::linalg::frame::{mirror_across_plane, point_at};
        let band = Band::linear(Tol::witness()).unwrap();
        let origin = Point3::new(1.0, 2.0, 3.0);
        let normal = UnitVec3::new(
            Vec3::new(0.0, 0.0, 2.5),
            pncad::topo::PoseQueryRead::UnitNorm,
            band,
        )
        .unwrap();
        let ao = Point3::origin();
        let dir = UnitVec3::new(
            Vec3::new(3.0, 4.0, 0.0),
            pncad::topo::PoseQueryRead::UnitNorm,
            band,
        )
        .unwrap();
        assert_eq!(bits(normal.get()), bits(Vec3::new(0.0, 0.0, 1.0)));
        assert_eq!(bits(dir.get()), bits(Vec3::new(0.6, 0.8, 0.0)));

        // The witness door to the basis: no `.get()`, no precondition
        // prose; negation stays a witness.
        let (b1, b2) = normal.orthonormal_basis();
        assert!((b1.dot(b2)).abs() < 1e-15 && (b1.dot(normal.get())).abs() < 1e-15);
        let down = -normal;
        let (d1, _) = down.orthonormal_basis();
        assert!((d1.dot(down.get())).abs() < 1e-15);
        // The frame doors take a bare `Vec3` and decide again: a caller
        // holding a witness pays a second decision and a `.get()`, and
        // the second decision lands on the same bits.
        let frame = point_at(
            origin,
            origin + normal.get(),
            Vec3::unit_x(),
            Tol::witness(),
        )
        .unwrap();
        assert_eq!(bits(frame.linear() * Vec3::unit_z()), bits(normal.get()));
        // The least turn takes the witness itself, with no second
        // decision of the direction.
        let start = pncad::geom_core::RigidMotion::axes_xy(ao)
            .turned_onto(
                dir,
                pncad::geom_core::Lever::session_box(),
                Asked::Turned,
                band,
                Tol::witness(),
            )
            .unwrap();
        assert!((start.linear().c2 - dir.get()).norm() < 1e-15);
        let mirror = mirror_across_plane(origin, normal.get(), Tol::witness()).unwrap();
        let p = mirror.transform_point(Point3::new(1.0, 2.0, 4.0));
        assert!((p.z - 2.0).abs() < 1e-12, "{p:?}");
    }

    /// The funnel-site name is the caller's: a direction minted under
    /// ANY name builds a `PoseValue`, so "a pose's direction is
    /// decided under `topo::PoseQueryRead::UnitNorm`" is `editor-core`'s convention
    /// at its `pose_unit` door, not a property of the type. The
    /// refusals under that name are the constructor's typed ones.
    #[test]
    fn any_site_name_mints_a_pose_direction() {
        let band = Band::linear(Tol::witness()).unwrap();
        let n = UnitVec3::new(Vec3::new(0.0, 0.0, 2.0), Asked::AnyName, band).unwrap();
        let d = PoseValue::<f64>::Plane {
            normal: n,
            offset: 0.0,
        };
        let PoseValue::Plane { normal, .. } = d else {
            panic!("a plane pose");
        };
        assert_eq!(bits(normal.get()), bits(Vec3::new(0.0, 0.0, 1.0)));
        assert_eq!(
            UnitVec3::new(
                Vec3::new(0.0, 0.0, 0.0),
                pncad::topo::PoseQueryRead::UnitNorm,
                band
            )
            .err(),
            Some(UnitVec3Error::Degenerate)
        );
    }
}

/// **A hollowed box, authored and evaluated the way a user would**,
/// entirely through the façade: plane → square profile → extrude →
/// [`Node::shell`] with the top cap designated open. The shell door
/// is a value the at-rest policy answers, so the same program runs
/// at a certifying scalar and refuses TYPED at a dual — at the shell
/// node alone, with every other node green.
mod the_hollowed_box_through_the_facade {
    use pncad::document::{
        CancelToken, EvalOptions, Evaluation, LoopProgram, Node, NodeErrorKind, NodeStanding,
        ProfileDoc, ProfileProgram, RecipeNodeId, evaluate,
    };
    use pncad::geom_core::Tol;
    use pncad::prelude::StableName;
    use pncad::select::{CapEnd, EntityKind};

    /// The unit box with its top cap designated: the blank and the
    /// hollowed node, in one document.
    fn open_box() -> (ProfileDoc, RecipeNodeId) {
        let doc = ProfileDoc::empty_derived("shell-e2e", Tol::witness());
        let square =
            LoopProgram::polygon([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]).unwrap();
        let (doc, profile) = super::insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![square.into()],
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, blank) = super::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: super::len(1.0),
                slide: pncad::document::straight(),
            },
        );
        let top = StableName {
            kind: EntityKind::Face,
            node: blank,
            path: vec![pncad::select::cap_role(
                &doc,
                blank,
                CapEnd::End,
                pncad::tolerance::witness(),
            )],
        };
        let (doc, cup) = super::insert(
            doc,
            Node::shell(
                blank,
                super::len(0.125),
                Some(pncad::topo::Opening::of(
                    [top],
                    pncad::topo::OpeningMode::Flat,
                )),
            ),
        );
        (doc, cup)
    }

    // `EvalScalar` is not on the façade (it is interior to
    // `editor_core::eval`), so a façade consumer cannot write this
    // helper generically at all — each scalar gets its own call, and
    // a macro is what spares the repetition.
    macro_rules! run {
        ($t:ty, $doc:expr) => {
            evaluate::<$t>(
                $doc,
                None,
                &CancelToken::new(),
                &EvalOptions::default(),
                Tol::witness(),
            )
            .expect("nothing stops the run")
        };
    }

    /// At `f64` the whole program evaluates and the hollow measures
    /// its closed form, `l·l·h − (l−2t)²·(h−t)`.
    #[test]
    fn the_box_hollows_at_f64() {
        let (doc, cup) = open_box();
        let ev: Evaluation<f64> = run!(f64, &doc);
        for (id, r) in ev.stands() {
            assert!(
                matches!(r, Ok(pncad::document::Stand::Value(_))),
                "node {id:?} did not evaluate: {r:?}"
            );
        }
        let pncad::document::ValuePayload::Body(body) =
            &ev.value(cup).expect("the shell has a value").payload
        else {
            panic!("the shell's payload is not a body");
        };
        let props = pncad::topo::mass_properties(
            &pncad::topo::finish(
                pncad::topo::Built::of(pncad::topo::Body::clone(body.body())),
                Tol::witness(),
            )
            .expect("the measured body passes tier 3"),
            Tol::witness(),
            crate::pinned_resolution(Tol::witness()),
        )
        .expect("the cup measures");
        let inner: f64 = 1.0 - 0.25;
        let want = 1.0 - inner * inner * (1.0 - 0.125);
        // Exact on purpose: every coordinate is dyadic and small, so each closed-form term and
        // their sum are exact in f64 (a zero pad states no rounding; here there is none).
        assert_eq!(
            props.enclosure.volume, want,
            "the cup's volume is its closed form"
        );
    }

    /// At a dual the same document refuses at the shell node and
    /// nowhere else: the policy seam answers `None`, so the door is
    /// never formed and the refusal is typed.
    #[test]
    fn the_box_refuses_typed_at_a_dual_and_there_alone() {
        let (doc, cup) = open_box();
        // A dual evaluates bound to the build of record (DUAL-DESIGN DL3).
        let record: Evaluation<f64> = evaluate::<f64>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default().of_record(),
            Tol::witness(),
        )
        .expect("nothing stops the run");
        let ev: Evaluation<pncad::geom_core::Dual64> = pncad::document::evaluate_recorded(
            &doc,
            None,
            &record,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        )
        .expect("nothing stops the run");
        let head = ev.stand(cup);
        let (Err(NodeStanding::Failed { .. }), Some(e)) = (head, ev.node_error(cup)) else {
            panic!("the shell did not refuse at a dual: {head:?}");
        };
        assert!(
            matches!(
                e.kind,
                NodeErrorKind::ShellLaneUnsupported { scalar: "dual" }
            ),
            "the refusal is not the typed shell-door absence: {:?}",
            e.kind
        );
        for (id, r) in ev.stands() {
            if id == cup {
                continue;
            }
            assert!(
                matches!(r, Ok(pncad::document::Stand::Value(_))),
                "the refusal is not the shell's alone: {id:?} -> {r:?}"
            );
        }
    }

    /// The bracketing scalar certifies too, so the same program
    /// hollows there.
    #[test]
    fn the_box_hollows_at_interval() {
        use pncad::geom_core::interval::Interval;
        let (doc, cup) = open_box();
        let ev: Evaluation<Interval> = run!(Interval, &doc);
        for (id, r) in ev.stands() {
            assert!(
                matches!(r, Ok(pncad::document::Stand::Value(_))),
                "node {id:?} did not evaluate at Interval: {r:?}"
            );
        }
        assert!(
            matches!(
                &ev.value(cup).expect("the shell has a value").payload,
                pncad::document::ValuePayload::Body(_)
            ),
            "the interval hollow is a body"
        );
    }
}

/// The three consistency checks D1 puts on a stored arc.
const CONSISTENCY: [pncad::geom_core::Predicate; 4] = [
    Gate::ArcRadius.erased(),
    Gate::ArcStartOnCarrier.erased(),
    Gate::ArcLanding.erased(),
    Gate::ArcSweepRange.erased(),
];

/// Which of [`CONSISTENCY`] `run` asked, decided or escalated.
fn consistency_asked(run: impl FnOnce()) -> Vec<pncad::geom_core::Predicate> {
    let bracket = pncad::geom_core::k_stats::Bracket::open();
    run();
    let recorded = bracket.finish();
    recorded
        .verdicts
        .iter()
        .map(|v| v.predicate)
        .chain(recorded.escalations.iter().map(|e| e.predicate()))
        .filter(|n| CONSISTENCY.contains(n))
        .collect()
}

/// A lattice-authored D-shape, scaled by `s` about the origin; at `s = 1`
/// it stands 40 km out, the arc whose landing the public door once read
/// as a definite inconsistency at ε 1e-12. The bulge is a ratio, so the
/// scaled shape is the same D.
fn d_shape(s: f64, tol: Tol) -> Result<ClosedLoop<f64>, PathError<f64>> {
    start(p2(40_699.090_051_304_694 * s, -8_736.154_085_499_025 * s))
        .arc_to(
            Bulge {
                p: p2(36_968.901_970_701_314 * s, -16_772.046_835_665_85 * s),
                b: -1.308_736_876_905_907_8,
            },
            tol,
        )
        .and_then(|c| c.line_to(Start, tol))
}

/// How far out the path door's arc read-back calls a landing miss its own
/// defect: the run's rounding reach. Past it, an f64 landing need not be
/// read within the band's zero (at 40 km one coordinate ulp is already
/// `7.3·10⁻¹²`), and a definite miss is refused
/// `ArcMissBelowSceneResolution`.
fn landing_reach(tol: Tol) -> f64 {
    tol.rounding_reach().get()
}

/// How far the unscaled [`d_shape`]'s start stands from the origin.
fn d_shape_reach() -> f64 {
    40_699.090_051_304_694_f64.hypot(8_736.154_085_499_025)
}

/// The D-shape the row reads: the 40 km one wherever the run's ε reads
/// it (the default ε and 1e-6), and otherwise the same D scaled to a
/// quarter of [`landing_reach`] from the origin, so the builder can
/// author its arc at every ε.
fn far_d_shape(tol: Tol) -> ClosedLoop<f64> {
    let s = (0.25 * landing_reach(tol) / d_shape_reach()).min(1.0);
    d_shape(s, tol).expect("the builder authors the arc within its reach")
}

/// **The public door validates a lattice-built loop by its provenance.**
/// `validated` takes the loops the lattice constructed, whose arcs were
/// verified at their construction (D1), and decides none of their
/// consistency checks; the same loop given up to a table and validated
/// as one decides them. The loop is [`far_d_shape`]: 40 km out wherever
/// the run's ε can read it there. Where it cannot (ε 1e-12), the 40 km
/// D's arc is refused at the builder, below the scene's resolution, as
/// the arc-landing tripwire says it must be, and the row reads the same
/// D scaled within reach.
#[test]
fn validated_decides_no_consistency_check_on_a_lattice_built_loop() {
    let tol = Tol::witness();
    if 0.25 * landing_reach(tol) < d_shape_reach() {
        match d_shape(1.0, tol).map_err(|e| e.refusal().clone()) {
            Err(PathError::ArcMissBelowSceneResolution { read, .. }) => {
                assert_eq!(read.gate(), Gate::PathArcLanding);
            }
            other => panic!("the 40 km D past the scene's resolution: {other:?}"),
        }
    }
    let mut door = None;
    let asked = consistency_asked(|| {
        door = Some(validated(
            SketchPlane::xy(),
            vec![far_d_shape(tol).into()],
            tol,
        ));
    });
    assert!(
        asked.is_empty(),
        "the door re-decided a constructed arc: {asked:?}"
    );
    assert!(
        !matches!(
            door,
            Some(Err(
                ProfileError::InconsistentArc { .. } | ProfileError::ArcBelowSceneResolution { .. }
            ))
        ),
        "a constructed arc refused on its consistency: {door:?}"
    );
    let asked = consistency_asked(|| {
        let _ = Profile::new(SketchPlane::xy(), vec![far_d_shape(tol).into()]).validate(tol);
    });
    assert!(
        asked.contains(&Gate::ArcStartOnCarrier.erased()),
        "the table decides the checks: {asked:?}"
    );
}

/// **A loft section built by the lattice is validated by its
/// provenance.** The same two sections (a D-shape, then the same shape
/// raised), as constructed loops and as tables: the skin's door decides
/// no consistency check on the first and decides them on the second.
#[test]
fn a_lattice_built_loft_section_decides_no_consistency_check() {
    let tol = Tol::witness();
    let d_shape = || -> ClosedLoop<f64> {
        start(p2(0.0, 0.0))
            .arc_to(
                Bulge {
                    p: p2(1.0, 0.0),
                    b: -0.5,
                },
                tol,
            )
            .and_then(|c| c.line_to(Start, tol))
            .expect("the section authors")
    };
    let places = [
        pncad::profile::SketchPlane::xy(),
        pncad::profile::SketchPlane::xy_at(pncad::geom_core::Point3::new(0.0, 0.0, 1.0)),
    ];
    let constructed: Vec<Vec<ConstructedLoop<f64>>> = vec![vec![d_shape().into()]; 2];
    let asked = consistency_asked(|| {
        pncad::sweep::loft_parameters(
            &constructed,
            &places,
            &pncad::sweep::LoftMatch::InOrder,
            1,
            tol,
        )
        .expect("the constructed sections skin");
    });
    assert!(
        asked.is_empty(),
        "the skin re-decided a constructed arc: {asked:?}"
    );
    let tables: Vec<Vec<ProfileLoop<f64>>> = vec![vec![d_shape().into()]; 2];
    let asked = consistency_asked(|| {
        pncad::sweep::loft_parameters(&tables, &places, &pncad::sweep::LoftMatch::InOrder, 1, tol)
            .expect("the tables skin");
    });
    assert!(
        asked.contains(&Gate::ArcStartOnCarrier.erased()),
        "the tables decide the checks: {asked:?}"
    );
}

/// **The façade's slot arguments share a variable by its name** (VR2,
/// VR9): passing a slot's unnamed variable to a second slot refuses
/// `SharedVarNeedsName`, naming it; once it is named, the same insert
/// shares it.
#[test]
fn a_facade_slot_shares_an_unnamed_variable_only_once_it_is_named() {
    use pncad::document::{
        Dimension, DocEdit, EditError, Formula, Node, ProfileDoc, RecipeNodeId, SlotId, VarName,
    };
    let apply =
        |doc: &ProfileDoc, edit: &DocEdit<_>| pncad::document::apply(doc, edit, Tol::witness());
    let doc = ProfileDoc::empty_derived("facade-fork7", Tol::witness());
    let (doc, profile) = insert(doc, square(1.0));
    let extrude = |profile: RecipeNodeId, distance: Formula| DocEdit::InsertNode {
        node: Box::new(Node::Extrude {
            profile: profile.into(),
            distance,
            slide: pncad::document::straight(),
        }),
        fresh: Vec::new(),
    };
    let first = apply(
        &doc,
        &extrude(profile, Formula::literal(0.5, Dimension::Length).unwrap()),
    )
    .expect("a typed distance");
    let a = first.record.minted.expect("minted");
    let x = first
        .doc
        .slot(a, SlotId::Distance)
        .expect("a reads its distance");
    let second = extrude(profile, Formula::var(x, Dimension::Length));
    match apply(&first.doc, &second) {
        Err(EditError::SharedVarNeedsName { var }) => assert_eq!(var.id(), x),
        other => panic!("an unnamed variable's second reader refuses, got {other:?}"),
    }
    let named = apply(
        &first.doc,
        &DocEdit::RenameVar {
            var: x.into(),
            name: Some(VarName::from_static("x")),
        },
    )
    .expect("the name lands")
    .doc;
    let shared = apply(&named, &second).expect("a named variable is shared");
    let b = shared.record.minted.expect("minted");
    assert_eq!(shared.doc.slot(b, SlotId::Distance), Some(x));
}

/// **Moving a document's only world placement moves no body bit and no
/// measured bit, and moves the STEP bytes** (INTENT stage 3 E, D10
/// `[placement.frame]` and `[placement.world]`, test 13). The box's copy
/// is the box's own body under its frame, so moving it moves the frame
/// and nothing computed in it: every node's body, the product's and a
/// distance measured between the copy's two caps keep their bits. Export
/// alone composes the frame into the world (`in_space`), so the STEP
/// bytes are where the move shows.
///
/// *Breaks if* a placement maps its source's body (every bit of the copy
/// and of the product moves), or export writes a body in its own frame
/// (the STEP bytes stay put).
#[test]
fn moving_the_only_world_placement_moves_no_body_bit_and_moves_the_step_bytes() {
    use pncad::document::{
        Coord, Dimension, Formula, MeasurePrimitive, Node, SitedRef, TargetAxis, ValuePayload,
    };
    let (doc, _, body) = box_doc("e-world-move");
    let placement = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the copy is the product");
    let drawn = doc.clone();
    let cap = |end| pncad::prelude::StableName {
        kind: pncad::select::EntityKind::Face,
        node: body,
        path: vec![pncad::select::cap_role(
            &drawn,
            body,
            end,
            pncad::tolerance::witness(),
        )],
    };
    let (doc, measure) = insert(
        doc,
        Node::measure(&MeasurePrimitive::Distance {
            a: SitedRef::new(placement, cap(pncad::select::CapEnd::Start)),
            b: SitedRef::new(placement, cap(pncad::select::CapEnd::End)),
        }),
    );
    let mut moved = pncad::document::stand();
    moved.values = vec![
        (Coord::slide(TargetAxis::X), len(3.25)),
        (Coord::slide(TargetAxis::Y), len(-1.5)),
        (Coord::slide(TargetAxis::Z), len(0.75)),
        (
            Coord::Spin(Some(TargetAxis::X)),
            Formula::literal(0.0, Dimension::Angle).unwrap(),
        ),
        (
            Coord::Spin(Some(TargetAxis::Y)),
            Formula::literal(0.0, Dimension::Angle).unwrap(),
        ),
        (
            Coord::Spin(Some(TargetAxis::Z)),
            Formula::literal(std::f64::consts::FRAC_1_SQRT_2, Dimension::Angle).unwrap(),
        ),
    ];
    let elsewhere = applied(&doc, moved.write(placement)).doc;
    // Every node's body bits, the product's and the measure's.
    let bits = |doc: &pncad::document::ProfileDoc| {
        let ev = pncad::document::evaluate::<f64>(
            doc,
            None,
            &pncad::document::CancelToken::new(),
            &pncad::document::EvalOptions::default(),
            Tol::witness(),
        )
        .expect("nothing stops the run");
        let mut out: Vec<u64> = Vec::new();
        for id in doc.ids() {
            match ev.value(id).map(|v| &v.payload) {
                Some(ValuePayload::Body(b)) => out.extend(
                    b.body()
                        .points()
                        .flat_map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]),
                ),
                Some(ValuePayload::Measure { value, .. }) => out.push(value.to_bits()),
                _ => {}
            }
        }
        let product =
            pncad::document::product_recorded(doc, &ev, Tol::witness()).expect("the box gathers");
        out.extend(
            product
                .body
                .points()
                .flat_map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]),
        );
        let step =
            pncad::export::export_document_step(&ev, doc, &StepOptions::default(), Tol::witness())
                .expect("the box exports");
        let measured = match ev.value(measure).map(|v| &v.payload) {
            Some(ValuePayload::Measure { value, .. }) => *value,
            other => panic!("the measure has a value: {other:?}"),
        };
        (out, step, measured)
    };
    let (here, here_step, here_measured) = bits(&doc);
    let (there, there_step, there_measured) = bits(&elsewhere);
    assert_eq!(here_measured, 1.5, "the caps stand the box's height apart");
    assert_eq!(
        here, there,
        "moving the only world placement moves no body bit and no measured bit"
    );
    assert_ne!(here_step, there_step, "and it moves the STEP bytes");
    assert_eq!(
        here_measured.to_bits(),
        there_measured.to_bits(),
        "the distance between the copy's caps is the same bits"
    );
}

/// **A copy where it stands in its space**: its body composed through
/// the façade's read-out door ([`pncad::export::body_in_space`]), for a
/// row that reads positions.
fn standing(value: &pncad::document::Framed<f64>) -> pncad::topo::Body<f64> {
    pncad::topo::Body::clone(
        &pncad::export::body_in_space(value, Tol::witness())
            .expect("a copy composes into its space"),
    )
}

/// **A copy stood far out refuses at its placement, and exports
/// nothing** (INTENT stage 3 E, R2's far-from-origin note;
/// `[placement.frame]`, the door that places a copy asks where it
/// stands). A block's copy turned and stood `1e17 ε` out (at least 1e7)
/// is past the 1 km session box, so its placement refuses with the box's
/// finding alone, and the node's STEP export refuses on the node's
/// standing. No copy that builds stands where composing it into the
/// world would round past ε, so the read-out never meets one it cannot
/// compose (`work/vgeom/a-far-body-the-read-out-refuses-the-picture-draws.md`).
#[test]
fn a_far_turned_copy_refuses_at_its_placement_and_exports_nothing() {
    use pncad::document::{Coord, Dimension, Formula, TargetAxis};
    let (doc, _, _) = box_doc("e-far-read-out");
    let placement = doc
        .product()
        .and_then(|var| doc.operation_of(var))
        .expect("the copy is the product");
    let mut far = pncad::document::stand();
    let turn = |r: f64| Formula::literal(r, Dimension::Angle).unwrap();
    // Far past the session box, as far as the composition's rounding
    // would outgrow the run's ε.
    let d = (1.0e17 * Tol::witness().eps()).max(1.0e7);
    far.values = vec![
        (Coord::slide(TargetAxis::X), len(d + 0.3)),
        (Coord::slide(TargetAxis::Y), len(-0.3 * d - 0.7)),
        (Coord::slide(TargetAxis::Z), len(0.2 * d + 0.1)),
        (Coord::Spin(Some(TargetAxis::X)), turn(0.3)),
        (
            Coord::Spin(Some(TargetAxis::Y)),
            turn(std::f64::consts::FRAC_1_SQRT_2),
        ),
        (Coord::Spin(Some(TargetAxis::Z)), turn(1.1)),
    ];
    let doc = applied(&doc, far.write(placement)).doc;
    let ev = pncad::document::evaluate::<f64>(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        Tol::witness(),
    )
    .expect("nothing stops the run");
    let refused = ev.node_error(placement).expect("the far copy refuses");
    assert!(
        matches!(
            &refused.kind,
            pncad::document::NodeErrorKind::PastSessionBox {
                stood: pncad::document::StoodBy::Placement { placement: at },
                found: pncad::topo::BoxFinding::Outside(_),
            } if *at == placement
        ),
        "at its placement, with the session box's finding alone: {:?}",
        refused.kind
    );
    let step = pncad::export::step_for_node(
        &ev,
        placement,
        &pncad::step_export::StepOptions::default(),
        Tol::witness(),
    );
    assert!(
        matches!(step, Err(pncad::export::ExportError::Standing(_))),
        "and the node's STEP export refuses on its standing: {:?}",
        step.as_ref().map(|_| ())
    );
}

/// **Each pattern preset is recognised as itself** (`pncad::pattern`):
/// a row, a grid, a ring and a bolt circle, each written by its writer
/// and read back by `recognise` as the pattern it is, with its index
/// and its step. `recognise` reads the recipe as written, so the ring's
/// axis is any axis read the door admits: the box's end cap's.
mod pattern_presets_are_recognised_as_themselves {
    use pncad::document::{
        BodyRead, Formula, Operand, ProfileDoc, RecipeNodeId, TargetAxis, VarName,
    };
    use pncad::pattern::{Recognised, RingAxis, RingStep, RowDirection};

    /// The box, an index `k = index(4)` beside it, and the box's space.
    fn with_index(name: &'static str) -> (ProfileDoc, RecipeNodeId, Operand) {
        let (doc, _, body) = super::box_doc("pattern-presets");
        let doc = super::applied(
            &doc,
            pncad::pattern::index_decl(VarName::from_static(name), Formula::count(4), None),
        )
        .doc;
        let space = doc.node_space(body).expect("the box stands in a space");
        (doc, body, Operand::Var(space))
    }

    fn index_of(doc: &ProfileDoc, name: &'static str) -> pncad::document::VarId {
        doc.var_named(name).expect("the index is declared")
    }

    /// An axis read off the box's end cap.
    fn cap_axis(doc: &pncad::document::ProfileDoc, body: RecipeNodeId) -> Operand {
        Operand::Pose(Box::new(pncad::document::pose::PoseDef::Axis {
            of: Operand::Select {
                body: Box::new(Operand::Node(body).into()),
                names: vec![pncad::prelude::StableName {
                    kind: pncad::select::EntityKind::Face,
                    node: body,
                    path: vec![pncad::select::cap_role(
                        doc,
                        body,
                        pncad::select::CapEnd::End,
                        pncad::tolerance::witness(),
                    )],
                }],
            },
        }))
    }

    #[test]
    fn a_row_is_recognised_as_a_row() {
        let (doc, body, space) = with_index("k");
        let k = VarName::from_static("k");
        let row = pncad::pattern::linear_pattern(
            &k,
            BodyRead::plain(Operand::Node(body)),
            space,
            &[(RowDirection::Axis(TargetAxis::X), super::len(3.0))],
            None,
        )
        .expect("a length pitch");
        let (doc, row) = super::insert(doc, row);
        let want = Recognised::Linear {
            index: index_of(&doc, "k"),
            steps: vec![(RowDirection::Axis(TargetAxis::X), super::len(3.0))],
        };
        assert_eq!(pncad::pattern::recognise(&doc, row), Some(want));
        assert_eq!(pncad::pattern::recognise(&doc, body), None);
    }

    /// A slide written `pitch·index` is the row that one written
    /// `index·pitch` is: `recognise` reads the product in either order.
    #[test]
    fn a_row_whose_step_is_written_before_its_index_is_recognised_as_a_row() {
        use pncad::document::{AuthoredNode, Coord, Node, Placed};
        let (doc, body, space) = with_index("k");
        let k = pncad::pattern::scalar_of(&VarName::from_static("k"));
        let slid = Formula::mul(super::len(3.0), k).expect("a length times a scalar");
        let row: AuthoredNode = Node::place(
            BodyRead::plain(Operand::Node(body)),
            space,
            Placed::unmated(vec![(Coord::slide(TargetAxis::X), slid)]).bundle(),
        );
        let (doc, row) = super::insert(doc, row);
        let want = Recognised::Linear {
            index: index_of(&doc, "k"),
            steps: vec![(RowDirection::Axis(TargetAxis::X), super::len(3.0))],
        };
        assert_eq!(pncad::pattern::recognise(&doc, row), Some(want));
    }

    /// A row along the cap's axis, read off the box: one slide along the
    /// read direction, the other two the constant `0` along the target
    /// axes `across` names, read back as the row along that read.
    #[test]
    fn a_row_along_a_read_direction_is_recognised_as_a_row() {
        let (doc, body, space) = with_index("k");
        let k = VarName::from_static("k");
        let read = pncad::document::pose::RoleRead::plain(cap_axis(&doc, body));
        let row = pncad::pattern::linear_pattern(
            &k,
            BodyRead::plain(Operand::Node(body)),
            space,
            &[(RowDirection::Read(read), super::len(3.0))],
            Some(pncad::document::SlideAxes::of([
                TargetAxis::X,
                TargetAxis::Y,
            ])),
        )
        .expect("a length pitch");
        let (doc, row) = super::insert(doc, row);
        let k = index_of(&doc, "k");
        match pncad::pattern::recognise(&doc, row) {
            Some(Recognised::Linear { index, steps }) => {
                assert_eq!(index, k, "the row's index");
                match steps.as_slice() {
                    [(RowDirection::Read(read), pitch)] => {
                        assert!(
                            matches!(read.read, Operand::Var(_)) && read.role.is_none(),
                            "the row's direction is the read it was written with: {read:?}"
                        );
                        assert_eq!(*pitch, super::len(3.0), "the row's pitch");
                    }
                    other => panic!("one step along the read direction, not {other:?}"),
                }
            }
            other => panic!("a row, not {other:?}"),
        }
    }

    #[test]
    fn a_grid_is_recognised_as_a_grid() {
        let (doc, body, space) = with_index("i");
        let (i, j) = (VarName::from_static("i"), VarName::from_static("j"));
        let doc = super::applied(
            &doc,
            pncad::pattern::index_decl(j.clone(), Formula::count(3), Some(&i)),
        )
        .doc;
        let x = RowDirection::Axis(TargetAxis::X);
        let y = RowDirection::Axis(TargetAxis::Y);
        let grid = pncad::pattern::grid(
            (&i, (x.clone(), super::len(3.0))),
            (&j, (y.clone(), super::len(2.5))),
            BodyRead::plain(Operand::Node(body)),
            space,
            None,
        )
        .expect("length pitches");
        let (doc, grid) = super::insert(doc, grid);
        let want = Recognised::Grid {
            outer: (index_of(&doc, "i"), vec![(x, super::len(3.0))]),
            inner: (index_of(&doc, "j"), vec![(y, super::len(2.5))]),
        };
        assert_eq!(pncad::pattern::recognise(&doc, grid), Some(want));
    }

    #[test]
    fn a_ring_and_a_bolt_circle_are_recognised_as_rings() {
        let (doc, body, space) = with_index("k");
        let k = VarName::from_static("k");
        let step = Formula::div(
            Formula::turn(),
            Formula::count_to_scalar(Formula::count(5)).expect("a count converts"),
        )
        .expect("an angle");
        // Stood up the axis, as a raised ring is: the slide is a
        // constant, and the ring reads back as one.
        let axis = RingAxis::Mated {
            on: cap_axis(&doc, body),
            to: cap_axis(&doc, body),
            slide: super::len(0.5),
        };
        let ring = pncad::pattern::circular_pattern(
            &doc,
            &k,
            BodyRead::plain(Operand::Node(body)),
            space.clone(),
            axis.clone(),
            RingStep::By(step.clone()),
        )
        .expect("an angle step");
        let (doc, ring) = super::insert(doc, ring);
        assert_eq!(
            pncad::pattern::recognise(&doc, ring),
            Some(Recognised::Circular {
                index: index_of(&doc, "k"),
                step,
            })
        );
        let bolts = pncad::pattern::bolt_circle(
            &doc,
            &k,
            Formula::count(4),
            BodyRead::plain(Operand::Node(body)),
            space,
            axis,
        )
        .expect("a count");
        let (doc, bolts) = super::insert(doc, bolts);
        let quarter = Formula::div(
            Formula::turn(),
            Formula::count_to_scalar(Formula::count(4)).expect("a count converts"),
        )
        .expect("an angle");
        assert_eq!(
            pncad::pattern::recognise(&doc, bolts),
            Some(Recognised::Circular {
                index: index_of(&doc, "k"),
                step: quarter.clone(),
            })
        );
        // About an axis read in the target, with no mate.
        let about = pncad::pattern::bolt_circle(
            &doc,
            &k,
            Formula::count(4),
            BodyRead::plain(Operand::Node(body)),
            Operand::Var(doc.node_space(body).expect("the box stands in a space")),
            RingAxis::About(pncad::document::pose::RoleRead::plain(cap_axis(&doc, body))),
        )
        .expect("a count");
        let (doc, about) = super::insert(doc, about);
        assert_eq!(
            pncad::pattern::recognise(&doc, about),
            Some(Recognised::Circular {
                index: index_of(&doc, "k"),
                step: quarter,
            })
        );
    }
}

/// **A clearance report's payloads are nameable from the façade** (the
/// closure property): each refusal a [`pncad::analysis::ClearanceReport`]
/// can carry is matched, and what each arm holds is handed to a sink
/// whose signature spells its type by its `pncad::analysis` path — the
/// engine's refusal and its budget, floor, shared cell, certificate arm
/// and side, a sliver's near part and its stranger, and the tangent reading
/// that failed; the selection's refusal; the receipt and the widths. If one
/// stops being nameable that way, this stops compiling.
#[test]
fn a_clearance_reports_payloads_are_nameable_from_the_facade() {
    use pncad::analysis::{
        BracketBudget, CellBudget, CellFloor, CellReceipt, CertificateArm, ClearanceRefusal,
        DischargeWidths, EngineRefusal, NearPart, SelectionRefusal, SharedCell, StrangerPart,
        TangentReading, Which,
    };
    fn budget(b: &CellBudget) -> String {
        format!("{b:?}")
    }
    fn bracket(b: &BracketBudget) -> String {
        format!("{b:?}")
    }
    fn floor(f: &CellFloor) -> String {
        format!("{f:?}")
    }
    fn shared(c: &SharedCell) -> String {
        c.payload()
    }
    fn arm(a: &CertificateArm) -> &'static str {
        a.name()
    }
    fn side(w: &Which) -> &'static str {
        w.name()
    }
    fn reading(r: &TangentReading) -> &'static str {
        r.name()
    }
    fn stranger(s: &StrangerPart) -> &'static str {
        match s {
            StrangerPart::Edge(_) => "edge",
            StrangerPart::Vertex(_) => "vertex",
            StrangerPart::Rest(_) => "rest",
            StrangerPart::WholeEdge(_) => "whole edge",
            StrangerPart::Face(_) => "face",
        }
    }
    fn near(p: &NearPart) -> String {
        format!(
            "{} {} {}",
            shared(&p.shared),
            side(&p.of),
            stranger(&p.stranger)
        )
    }
    fn selection(r: &SelectionRefusal) -> String {
        r.payload()
    }
    fn receipt(r: CellReceipt) -> bool {
        r.holds()
    }
    fn widths(w: DischargeWidths) -> u32 {
        w.deepest
    }
    fn caught(r: &ClearanceRefusal) -> String {
        match r {
            ClearanceRefusal::Engine { refusal, .. } => match refusal {
                EngineRefusal::Budget { stop: b, .. } => budget(b),
                EngineRefusal::Floor { at, .. } => floor(at),
                EngineRefusal::Uncertified {
                    shared: c,
                    arm: a,
                    spent,
                    ..
                } => {
                    format!("{} {} {spent:?}", shared(c), arm(a))
                }
                EngineRefusal::BracketBudget { stop, .. } => bracket(stop),
                EngineRefusal::EmptyScope { side: w } => side(w).to_owned(),
                EngineRefusal::TangentContact {
                    shared: c,
                    failed: r,
                    ..
                } => format!("{} {}", shared(c), reading(r)),
                EngineRefusal::Sliver { near: Some(p), .. } => near(p),
                other => other.name().to_owned(),
            },
            ClearanceRefusal::Selection(s) => selection(s),
            other => other.name().to_owned(),
        }
    }
    let empty = ClearanceRefusal::Engine {
        refusal: EngineRefusal::EmptyScope { side: Which::First },
        sides: [(pncad::document::RecipeNodeId::new(0, 1), 0); 2],
    };
    assert_eq!(caught(&empty), "first");
    assert!(receipt(CellReceipt::default()));
    assert_eq!(widths(DischargeWidths::empty()), 0);
}

/// **A refusal is said in the document's own words**: an engine refusal
/// names each side by the body it is of, and a body the document labels
/// is said by its label — never by the bare tag the document-free
/// rendering falls back to.
///
/// Red if `ClearanceOutcome::of` renders a refusal without the
/// document's speaker.
#[test]
fn a_clearance_refusal_names_each_side_as_the_document_says_it() {
    use pncad::analysis::{
        ClearanceOutcome, ClearanceRefusal, ClearanceVerdict, EngineRefusal, Which,
    };
    use pncad::document::{DocEdit, Label, Speaker, apply};
    let (doc, solid) = plate_param_facade_only();
    let doc = apply(
        &doc,
        &DocEdit::SetLabel {
            node: solid,
            label: Some(Label::new("plate").expect("a label")),
        },
        Tol::witness(),
    )
    .expect("the label lands")
    .doc;
    let refused = ClearanceVerdict::Refused(ClearanceRefusal::Engine {
        refusal: EngineRefusal::EmptyScope { side: Which::First },
        sides: [(solid, 0), (solid, 0)],
    });
    let ClearanceOutcome::Refused { sentence, .. } =
        ClearanceOutcome::of(&refused, Speaker::of(&doc))
    else {
        panic!("a refused verdict reads as refused");
    };
    assert!(
        sentence
            .mentions()
            .any(|mention| mention.node().map(|n| n.id()) == Some(solid)
                && mention.document() == Some(doc.id())),
        "the side is a mention in the document: {sentence:?}"
    );
    let sentence = sentence.to_string();
    assert!(
        sentence.contains("\"plate\""),
        "the side is said by its label: {sentence}"
    );
    assert!(
        !sentence.contains(&format!("node {solid}")),
        "no side is said by a bare tag: {sentence}"
    );
}

/// A rectangle profile, `[x0, x1] × [y0, y1]` on its own plane.
fn rectangle((x0, y0): (f64, f64), (x1, y1): (f64, f64)) -> pncad::document::AuthoredNode {
    use pncad::document::{LoopProgram, Node, ProfileProgram, ProgramStep, ProgramTarget};
    Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start([len(x0), len(y0)]),
                ProgramStep::LineTo(ProgramTarget::Point([len(x1), len(y0)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(x1), len(y1)])),
                ProgramStep::LineTo(ProgramTarget::Point([len(x0), len(y1)])),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    })
}

/// **A block buried in a body's material answers its clearances with
/// the point it shares** (ERROR-DESIGN E3): a 0.4 m block inside a
/// washer's ring, every face of it at least 0.25 m from the washer's,
/// violates `clearance ≥ 1 mm` and proves `clearance ≤ 1 mm`, each by
/// [`ClearanceEvidence::Buried`](pncad::analysis::ClearanceEvidence)
/// with a point of the block, the first seat. Red if the door's
/// evidence drops the buried point for a pair, or the clearance reads
/// the faces alone (which hold and exceed).
#[test]
fn the_nominal_clearance_door_answers_a_buried_block_with_its_point() {
    use pncad::analysis::{
        ClearanceEvidence, ClearanceMemo, ClearanceOutcome, Which, clearances_at_nominal,
    };
    use pncad::document::{ClearanceBounds, Node, Operand};
    let doc = pncad::document::ProfileDoc::empty_derived("buried-block", Tol::witness());
    let (doc, ring) = insert(doc, rectangle((1.0, 0.0), (2.0, 3.0)));
    let (doc, washer) = insert(
        doc,
        Node::Revolve {
            profile: ring.into(),
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [len(0.0), len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            )
            .into(),
            angle: Formula::literal(std::f64::consts::TAU, Dimension::Angle).expect("a turn"),
        },
    );
    let (doc, square) = insert(doc, rectangle((1.3, 1.0), (1.7, 2.0)));
    let (doc, block) = insert(
        doc,
        Node::Extrude {
            profile: square.into(),
            distance: len(0.4),
            slide: pncad::document::straight(),
        },
    );
    let body = doc.output(washer, 0).expect("the revolve's body");
    let (doc, washer) = place(doc, Operand::Var(body));
    let (doc, block) = place(doc, block);
    let mut doc = doc;
    for bounds in [
        ClearanceBounds::AtLeast(len(0.001)),
        ClearanceBounds::AtMost(len(0.001)),
    ] {
        doc = insert(
            doc,
            Node::clearance(Operand::Node(block), Operand::Node(washer), bounds),
        )
        .0;
    }
    let answers = clearances_at_nominal(
        &doc,
        &mut ClearanceMemo::new(),
        None,
        &pncad::document::Stop::default(),
        Tol::witness(),
    )
    .expect("an uncanceled run answers");
    let [below, above] = &answers[..] else {
        panic!("one answer per clearance: {answers:?}");
    };
    let ClearanceOutcome::Violated(ClearanceEvidence::Buried(point)) = &below.answer else {
        panic!(
            "a buried block violates ≥ 1 mm by its point: {:?}",
            below.answer
        );
    };
    assert_eq!(
        point.seat,
        Which::First,
        "the point is the block's: {point:?}"
    );
    let [x, y, z] = point.at;
    assert!(
        (1.3..=1.7).contains(&x) && (1.0..=2.0).contains(&y) && (0.0..=0.4).contains(&z),
        "a vertex of the block: {point:?}"
    );
    assert!(
        matches!(
            above.answer,
            ClearanceOutcome::Within(ClearanceEvidence::Buried(p)) if p.seat == Which::First
        ),
        "the shared point proves ≤ 1 mm: {:?}",
        above.answer
    );
}

/// **The nominal clearance door answers each clearance assertion in
/// plain numbers, and stops on its cancel token.** The plate against
/// itself meets itself, so `clearance ≥ 1 mm` is violated by a pair 0
/// apart, two points that are one; `clearance ≤ 1 mm` is proved by the
/// same meeting. A token set before the run answers `Canceled`.
///
/// Red if the door reads another scalar's verdict (at `f64` both read
/// the third state), drops an assertion, or ignores the token.
#[test]
fn the_nominal_clearance_door_answers_each_assertion_and_stops_on_cancel() {
    use pncad::analysis::{
        ClearanceEvidence, ClearanceMemo, ClearanceOutcome, clearances_at_nominal,
    };
    use pncad::document::{ClearanceBounds, Node, Operand, Stop, Stopped};
    let (doc, solid) = plate_param_facade_only();
    let (doc, below) = insert(
        doc,
        Node::clearance(
            Operand::Node(solid),
            Operand::Node(solid),
            ClearanceBounds::AtLeast(len(0.001)),
        ),
    );
    let (doc, above) = insert(
        doc,
        Node::clearance(
            Operand::Node(solid),
            Operand::Node(solid),
            ClearanceBounds::AtMost(len(0.001)),
        ),
    );
    let answered = |doc: &pncad::document::ProfileDoc, stop: &Stop| {
        clearances_at_nominal(doc, &mut ClearanceMemo::new(), None, stop, Tol::witness())
    };
    let answers = answered(&doc, &Stop::default()).expect("an uncanceled run answers");
    let ids: Vec<_> = answers.iter().map(|a| a.assertion).collect();
    assert_eq!(
        ids,
        vec![below, above],
        "one answer per clearance, in order"
    );
    let ClearanceOutcome::Violated(ClearanceEvidence::Pair(pair)) = &answers[0].answer else {
        panic!("a body meets itself: {:?}", answers[0].answer);
    };
    assert_eq!((pair.distance, pair.a), (0.0, pair.b), "{pair:?}");
    assert!(
        matches!(
            answers[1].answer,
            ClearanceOutcome::Within(ClearanceEvidence::Pair(p)) if p.distance == 0.0
        ),
        "the meeting proves the upper bound: {:?}",
        answers[1].answer
    );
    let cancel = CancelToken::new();
    cancel.cancel();
    assert_eq!(
        answered(&doc, &Stop::canceled_by(&cancel)),
        Err(Stopped::Canceled)
    );
    // A four-member row under a budget of 2. Beside the clearances it
    // costs them nothing: no assertion reads it. Read by one, the door
    // refuses as out of the caller's budget, not with answers read off a
    // prefix.
    let doc = applied(
        &doc,
        pncad::pattern::index_decl(
            pncad::document::VarName::from_static("k"),
            Formula::count(4),
            None,
        ),
    )
    .doc;
    let space = Operand::Var(doc.node_space(solid).expect("the plate stands in a space"));
    let row = pncad::pattern::linear_pattern(
        &pncad::document::VarName::from_static("k"),
        pncad::document::BodyRead::plain(Operand::Node(solid)),
        space,
        &[(
            pncad::pattern::RowDirection::Axis(pncad::document::TargetAxis::X),
            len(3.0),
        )],
        None,
    )
    .expect("a length pitch");
    let (doc, row) = insert(doc, row);
    let binder = doc.var_named("k").expect("the row's index");
    let doc = applied(&doc, pncad::pattern::yields_edit(binder, &doc.outputs(row))).doc;
    let lowered = Stop {
        member_budget: 2,
        ..Stop::default()
    };
    assert_eq!(
        answered(&doc, &lowered).as_ref(),
        Ok(&answers),
        "a row no clearance reads is not charged"
    );
    let (doc, fused) = insert(
        doc,
        Node::Union {
            members: pncad::document::Bodies::Family(Operand::Node(row).into()),
        },
    );
    let (doc, _) = insert(
        doc,
        Node::clearance(
            Operand::Node(fused),
            Operand::Node(solid),
            ClearanceBounds::AtLeast(len(0.001)),
        ),
    );
    assert_eq!(
        answered(&doc, &lowered),
        Err(Stopped::Exhausted { budget: 2 }),
        "a run out of the caller's budget answers no clearance"
    );
}

/// **`pncad::thread` cuts a thread from a size in one call**, in a shank
/// or in a hole, and an edit of the size cuts it again.
mod a_thread_is_cut_from_its_size {
    use std::f64::consts::PI;

    use pncad::document::{
        AssertionVerdict, BooleanValue, CancelToken, Dimension, DocEdit, EvalOptions, Evaluation,
        Formula, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, ThreadName,
        ThreadSize, ThreadTable, ValuePayload, VarDecl, VarName, evaluate, parse_formula,
    };
    use pncad::prelude::StableName;
    use pncad::select::{CapEnd, EntityKind, PieceRole, ProfileEdgeRef, RegionRef, RoleSeg};
    use pncad::thread::{DEPTH, Thread, Threaded, Threading, thread};
    use pncad::tolerance::Tol;

    /// Whether the run's tolerance is too coarse for the cut of a tapped
    /// hole (`work/newverbs/a-tapped-hole-refuses-at-a-tolerance-coarser-than-1e-8.md`).
    fn coarse() -> bool {
        Tol::witness().eps() > 1.0e-8
    }

    /// The clearance and the length of every thread here, in millimetres.
    const FIT: f64 = 0.05;
    const LENGTH: f64 = 3.0;

    fn f(text: &str) -> Formula {
        parse_formula(text, &std::collections::BTreeMap::new()).expect("a formula")
    }

    fn size(name: &str) -> VarDecl {
        let name = ThreadName::new(name).expect("a name");
        VarDecl::size(VarName::from_static("threads"), ThreadSize::Row(name))
    }

    /// A document whose `screw` is an M6, with a bar `across` wide and two
    /// threads long or a square plate with a hole `across` wide, and the
    /// thread to cut in it from `cap`.
    fn blank(of: Threading, across: &str, cap: CapEnd) -> (ProfileDoc, Thread) {
        let tol = Tol::witness();
        let mut doc = ProfileDoc::empty_derived("a thread", tol);
        let table = VarDecl::Threads(ThreadTable::iso_metric_coarse());
        for (name, def) in [("threads", table), ("screw", size("M6"))] {
            let name = VarName::from_static(name);
            doc = super::applied(&doc, DocEdit::DeclareVar { name, def }).doc;
        }
        let zero = || Formula::zero(Dimension::Length);
        let round = LoopProgram::Circle {
            centre: [zero(), zero()],
            radius: f(&format!("({across}) / 2")),
        };
        // The hole goes through, so its thread is written past it.
        let (loops, tall, long) = match of {
            Threading::Shank => (vec![round], 2.0 * LENGTH, LENGTH),
            Threading::Hole => {
                use pncad::document::{ProgramStep as S, ProgramTarget as T};
                let (a, b) = ("-screw.diameter", "screw.diameter");
                let at = |x: &str, y: &str| [f(x), f(y)];
                let square = vec![
                    S::Start(at(a, a)),
                    S::LineTo(T::Point(at(b, a))),
                    S::LineTo(T::Point(at(b, b))),
                    S::LineTo(T::Point(at(a, b))),
                    S::LineTo(T::Start),
                ];
                let loops = vec![LoopProgram::Chain(square), round];
                (loops, LENGTH, LENGTH + 1.0)
            }
        };
        let last = loops.len() - 1;
        let (doc, drawn) = super::insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: loops.into_iter().map(Into::into).collect(),
                ids: Vec::new(),
                on: None,
            }),
        );
        let (doc, solid) = super::insert(
            doc,
            Node::Extrude {
                profile: drawn.into(),
                distance: f(&format!("{tall} mm")),
                slide: pncad::document::straight(),
            },
        );
        let Some(Node::Profile(program)) = doc.node(drawn) else {
            panic!("a profile")
        };
        let rim = ProfileEdgeRef::Piece {
            step: program.ids[last][0],
            role: PieceRole::Piece(0),
            member: Vec::new(),
        };
        let region = RegionRef::Drawn {
            step: program.ids[0][0],
            member: Vec::new(),
        };
        let name = |kind, seg| StableName {
            kind,
            node: solid,
            path: vec![seg],
        };
        let cut = Thread {
            body: Operand::from(solid),
            of,
            end: name(EntityKind::Face, RoleSeg::Cap(cap, region)),
            rim: name(EntityKind::Edge, RoleSeg::RimEdge(cap, rim.into())),
            size: VarName::from_static("screw").into(),
            length: f(&format!("{long} mm")),
            fit: f(&format!("{FIT} mm")),
        };
        (doc, cut)
    }

    /// `doc` with its `screw` made `name`.
    fn resized(doc: &ProfileDoc, name: &str) -> ProfileDoc {
        let var = doc.var_named("screw").expect("the size").into();
        let (def, fresh) = (size(name), Vec::new());
        super::applied(doc, DocEdit::DefineVar { var, def, fresh }).doc
    }

    fn built(doc: &ProfileDoc) -> Evaluation<f64> {
        let (cancel, options) = (CancelToken::new(), EvalOptions::default());
        evaluate(doc, None, &cancel, &options, Tol::witness())
            .unwrap_or_else(|_| panic!("nothing stops it"))
    }

    /// The area of a thread cut square to its axis, `crest` its outer radius,
    /// together with a bar of radius `core` about the same axis: `core` stands
    /// in for whatever of the thread is nearer the axis.
    fn area(crest: f64, pitch: f64, core: f64) -> f64 {
        let root = crest - DEPTH * pitch;
        let least = root.max(core);
        let flank = 0.625 * (crest - least) / (crest - root);
        let mean = (crest * crest + crest * least + least * least) / 3.0;
        PI * (crest * crest / 8.0 + mean * flank + least * least * (0.875 - flank))
    }

    /// The volume of the threaded body, in cubic millimetres.
    fn volume(ev: &Evaluation<f64>, cut: &Threaded) -> f64 {
        let tol = Tol::witness();
        let value = ev
            .value(cut.body)
            .unwrap_or_else(|| panic!("not built: {:?}", ev.node_error(cut.body)));
        let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &value.payload else {
            panic!("a cut body")
        };
        let body = body.holding().finished(tol).expect("finished");
        let read = pncad::topo::Settle::Resolution(pncad::quantity::Length::from_meters(1.0e-6))
            .within(pncad::topo::Budget::readings(65_536.0));
        let props = pncad::topo::mass_properties(&*body, tol, read).expect("its volume");
        props.met().expect("met").volume * 1.0e9
    }

    /// What of the body `node` stands at a height and turned so far: sixteen
    /// points on a circle half a thread's depth from its crest, each
    /// solid or not. Lengths are in millimetres and `turned` in turns.
    fn around(
        ev: &Evaluation<f64>,
        node: RecipeNodeId,
        radius: f64,
    ) -> impl Fn(f64, f64) -> Vec<bool> {
        use pncad::geom_core::{Band, Point3};
        use pncad::topo::{SolidContainment as S, point_in_solid};
        let tol = Tol::witness();
        let Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) =
            ev.value(node).map(|value| &value.payload)
        else {
            panic!("not built: {:?}", ev.node_error(node))
        };
        let body = body.holding().finished(tol).expect("finished");
        move |turned, z| {
            let solid = |k: u32| {
                let (sin, cos) = (2.0 * PI * ((f64::from(k) + 0.3) / 16.0 + turned)).sin_cos();
                let at = [radius * cos, radius * sin, z].map(|x| x * 1.0e-3);
                let at = Point3::new(at[0], at[1], at[2]);
                match point_in_solid(&*body, at, Band::linear(tol).expect("a band"), tol) {
                    Ok(S::In) => true,
                    Ok(S::Out) => false,
                    other => panic!("{other:?} at {at:?}"),
                }
            };
            (0..16).map(solid).collect()
        }
    }

    /// Holds the M6 thread in `node` to stand from the height `low` to
    /// `high` and no further, and to climb to the right: a quarter of a
    /// pitch up it is a quarter of a turn on, and is not one back.
    fn winds(ev: &Evaluation<f64>, node: RecipeNodeId, of: Threading, [low, high]: [f64; 2]) {
        // A sixteenth of the pitch, as the points stand a sixteenth of a turn
        // apart: so at every height they pass the flanks equally far off.
        const STEP: f64 = 1.0 / 16.0;
        let radius = match of {
            Threading::Shank => (6.0 - FIT - DEPTH) / 2.0,
            Threading::Hole => (6.0 + FIT - DEPTH) / 2.0,
        };
        let at = around(ev, node, radius);
        let cut = |z: f64| at(0.0, z).iter().any(|&solid| !solid);
        for (z, want) in [
            (low + STEP, true),
            ((low + high) / 2.0, true),
            (high - STEP, true),
            (low - STEP, false),
            (high + STEP, false),
        ] {
            // Past the face that the thread starts at there is no body.
            if at(0.0, z).iter().any(|&solid| solid) {
                assert_eq!(cut(z), want, "a thread at {z}, of {low} to {high}");
            }
        }
        for z in [low + STEP, high - 5.0 * STEP] {
            let here = at(0.0, z);
            assert_eq!(at(0.25, z + 0.25), here, "right-handed from {z}");
            assert_ne!(at(-0.25, z + 0.25), here, "left-handed from {z}");
        }
    }

    /// The name that `name` of the output of `read` has in the body `node`
    /// that was cut from it.
    fn kept(
        doc: &ProfileDoc,
        node: RecipeNodeId,
        read: RecipeNodeId,
        name: StableName,
    ) -> StableName {
        StableName {
            kind: name.kind,
            node,
            path: vec![RoleSeg::From {
                read: doc.outputs(read)[0],
                of: name.into(),
            }],
        }
    }

    /// A thread from either end is right-handed, and runs from the face that
    /// it starts at for its length.
    #[test]
    fn a_shanks_thread_climbs_to_the_right_from_either_end() {
        for (cap, runs) in [(CapEnd::End, [3.0, 6.0]), (CapEnd::Start, [0.0, 3.0])] {
            let (doc, cut) = blank(Threading::Shank, "screw.diameter", cap);
            let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
            winds(&built(&cut.recorded.doc), cut.body, Threading::Shank, runs);
        }
    }

    /// The same in a hole right through a plate.
    #[test]
    fn a_holes_thread_climbs_to_the_right_from_either_face() {
        if coarse() {
            test_utils::vacuity::stood_down(
                "a tapped hole",
                "which way a hole's thread climbs, or where it runs: its cut is refused at this tolerance",
            );
            return;
        }
        for cap in [CapEnd::End, CapEnd::Start] {
            let (doc, cut) = blank(Threading::Hole, DRILLED, cap);
            let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
            let ev = built(&cut.recorded.doc);
            assert_eq!(said(&ev, &cut), vec![Said::Holds; cut.checks.len()]);
            winds(&ev, cut.body, Threading::Hole, [0.0, LENGTH]);
        }
    }

    /// A stud: one bar with a thread at each end.
    #[test]
    fn a_bar_is_threaded_at_both_ends() {
        let (doc, far) = blank(Threading::Shank, "screw.diameter", CapEnd::End);
        let (_, near) = blank(Threading::Shank, "screw.diameter", CapEnd::Start);
        let length = || f("2 mm");
        let far = Thread {
            length: length(),
            ..far
        };
        let first = thread(&doc, &far, Tol::witness()).expect("a thread");
        let doc = first.recorded.doc.clone();
        let near = Thread {
            body: first.body.into(),
            length: length(),
            ..near
        };
        let second = thread(&doc, &near, Tol::witness()).expect("a second thread");
        let ev = built(&second.recorded.doc);
        for cut in [&first, &second] {
            assert!(
                ev.node_error(cut.body).is_none(),
                "{:?}",
                ev.node_error(cut.body)
            );
            assert_eq!(said(&ev, cut), [Said::Holds; 5]);
        }
        winds(&ev, second.body, Threading::Shank, [4.0, 6.0]);
        winds(&ev, second.body, Threading::Shank, [0.0, 2.0]);
    }

    /// In a hole with a floor the tap stops where it is asked to.
    #[test]
    fn a_blind_holes_thread_stops_at_its_length() {
        if coarse() {
            test_utils::vacuity::stood_down(
                "a tapped hole",
                "where the thread of a blind hole stops: its cut is refused at this tolerance",
            );
            return;
        }
        let (doc, cut) = blind();
        let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
        let ev = built(&cut.recorded.doc);
        assert!(
            ev.node_error(cut.body).is_none(),
            "{:?}",
            ev.node_error(cut.body)
        );
        assert_eq!(said(&ev, &cut), vec![Said::Holds; cut.checks.len()]);
        winds(&ev, cut.body, Threading::Hole, [0.0, 2.0]);
    }

    /// The hole that suits every size of the table.
    const DRILLED: &str = "screw.diameter - screw.pitch + 0.05 mm";

    /// A block with a hole 4.5 mm deep in its lower face, and a thread 2 mm
    /// long to cut in it.
    fn blind() -> (ProfileDoc, Thread) {
        use pncad::document::{BodyRead, Coord, Placed, TargetAxis as A};
        let (doc, cut) = blank(Threading::Shank, "3 * screw.diameter", CapEnd::Start);
        let block = cut.end.node;
        let zero = || Formula::zero(Dimension::Length);
        let round = LoopProgram::Circle {
            centre: [zero(), zero()],
            radius: f(&format!("({DRILLED}) / 2")),
        };
        let program = ProfileProgram {
            loops: vec![round.into()],
            ids: Vec::new(),
            on: None,
        };
        let (doc, drawn) = super::insert(doc, Node::Profile(program));
        let Some(Node::Profile(program)) = doc.node(drawn) else {
            panic!("a profile")
        };
        let rim = ProfileEdgeRef::Piece {
            step: program.ids[0][0],
            role: PieceRole::Piece(0),
            member: Vec::new(),
        };
        let (doc, drill) = super::insert(
            doc,
            Node::Extrude {
                profile: drawn.into(),
                distance: f("4.5 mm"),
                slide: pncad::document::straight(),
            },
        );
        let still = || Formula::zero(Dimension::Angle);
        let onto = Placed {
            mates: Vec::new(),
            values: vec![
                (Coord::slide(A::X), zero()),
                (Coord::slide(A::Y), zero()),
                (Coord::slide(A::Z), zero()),
                (Coord::spin(A::X), still()),
                (Coord::spin(A::Y), still()),
                (Coord::spin(A::Z), still()),
            ],
        };
        let space = Operand::Var(doc.operand_space(&Operand::from(block)).expect("a space"));
        let drilling = Node::place(BodyRead::plain(Operand::from(drill)), space, onto.bundle());
        let (doc, tool) = super::insert(doc, drilling);
        let (from, placed) = (Operand::from(block).into(), tool);
        let tool = tool.into();
        let (doc, holed) = super::insert(doc, Node::Subtract { from, tool });
        let wall = StableName {
            kind: EntityKind::Face,
            node: drill,
            path: vec![RoleSeg::Lateral(rim.into())],
        };
        // The mouth is where the block's face meets the drill's wall.
        let rim = StableName {
            kind: EntityKind::Edge,
            node: holed,
            path: vec![RoleSeg::Seam {
                a: cut.end.clone().into(),
                b: kept(&doc, holed, placed, wall).into(),
            }],
        };
        let cut = Thread {
            body: holed.into(),
            of: Threading::Hole,
            rim,
            length: f("2 mm"),
            ..cut
        };
        (doc, cut)
    }

    /// How each assertion of the thread comes out.
    #[derive(Debug, Clone, Copy, PartialEq)]
    enum Said {
        Holds,
        /// Both numbers are read, and differ.
        Differs,
        /// What it reads is not on the body.
        Gone,
        Undecided,
        /// The cut is not built.
        NoBody,
    }

    fn said(ev: &Evaluation<f64>, cut: &Threaded) -> Vec<Said> {
        use pncad::document::NodeErrorKind;
        let read = |&check: &_| match ev.value(check).map(|value| &value.payload) {
            Some(ValuePayload::Assertion(AssertionVerdict::Holds { .. })) => Said::Holds,
            Some(ValuePayload::Assertion(AssertionVerdict::Violated { .. })) => Said::Differs,
            Some(_) => Said::Undecided,
            None if ev.value(cut.body).is_none() => Said::NoBody,
            None => match ev.node_error(check).map(|error| &error.kind) {
                Some(NodeErrorKind::SelectResolve { .. }) => Said::Gone,
                other => panic!("not read: {other:?}"),
            },
        };
        cut.checks.iter().map(read).collect()
    }

    /// `doc` with the tool of `cut` put by numbers and not by its mate:
    /// turned upright, off the axis by `x` and `y`, and `z` above the plane
    /// of the sketch.
    fn moved(doc: &ProfileDoc, cut: &Threaded, [x, y, z]: [&str; 3]) -> ProfileDoc {
        use pncad::document::{Coord, Placed, TargetAxis as A};
        let still = || Formula::zero(Dimension::Angle);
        let onto = Placed {
            mates: Vec::new(),
            values: vec![
                (Coord::slide(A::X), f(x)),
                (Coord::slide(A::Y), f(y)),
                (Coord::slide(A::Z), f(z)),
                (Coord::spin(A::X), f("turn / 4")),
                (Coord::spin(A::Y), still()),
                (Coord::spin(A::Z), still()),
            ],
        };
        let edit = DocEdit::SetConstraints {
            placement: cut.placed,
            constraints: onto.bundle(),
            fresh: Vec::new(),
        };
        super::applied(doc, edit).doc
    }

    /// Cuts a thread in `of` from `cap` and holds the body to `want` of the
    /// diameter and the pitch, as an M6 and then as the M8 that one edit
    /// makes it. A thread has one area at every height, so its volume is
    /// exact.
    fn cut_at_two_sizes(of: Threading, across: &str, cap: CapEnd, want: impl Fn(f64, f64) -> f64) {
        let (doc, cut) = blank(of, across, cap);
        let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
        let small = cut.recorded.doc.clone();
        let large = resized(&small, "M8");
        for (doc, want) in [(small, want(6.0, 1.0)), (large, want(8.0, 1.25))] {
            let ev = built(&doc);
            let got = volume(&ev, &cut);
            assert!((got - want).abs() < 1.0e-4, "{got} mm3 for {want}");
            assert!(said(&ev, &cut).into_iter().all(|said| said == Said::Holds));
        }
    }

    #[test]
    fn a_shank_is_threaded_from_its_end_at_two_sizes() {
        let want = |d: f64, p: f64| (PI * d * d / 4.0 + area((d - FIT) / 2.0, p, 0.0)) * LENGTH;
        cut_at_two_sizes(Threading::Shank, "screw.diameter", CapEnd::End, want);
    }

    /// At a [`coarse`] tolerance the cut of a hole is refused, and is never a
    /// wrong body.
    #[test]
    fn a_hole_is_threaded_from_its_far_face_at_two_sizes() {
        let want =
            |d: f64, p: f64| (4.0 * d * d - area((d + FIT) / 2.0, p, (d - p) / 2.0)) * LENGTH;
        let drilled = "screw.diameter - screw.pitch";
        if coarse() {
            let (doc, cut) = blank(Threading::Hole, drilled, CapEnd::Start);
            let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
            for size in ["M6", "M8"] {
                let ev = built(&resized(&cut.recorded.doc, size));
                assert!(ev.node_error(cut.body).is_some());
                assert_eq!(said(&ev, &cut)[2..4], [Said::NoBody; 2]);
            }
            return;
        }
        cut_at_two_sizes(Threading::Hole, drilled, CapEnd::Start, want);
    }

    /// **A hole drilled a diameter less a pitch wide is too narrow for the
    /// clearance of a small thread**, and is told so. One drilled wider by
    /// the clearance suits every size of the table.
    #[test]
    fn a_small_threads_hole_is_drilled_wider_by_the_clearance() {
        let wide = if coarse() { Said::NoBody } else { Said::Holds };
        for (across, first, corner) in [
            ("screw.diameter - screw.pitch", Said::Differs, Said::Holds),
            ("screw.diameter - screw.pitch + 0.05 mm", Said::Holds, wide),
        ] {
            let (doc, cut) = blank(Threading::Hole, across, CapEnd::Start);
            let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
            let got = said(&built(&resized(&cut.recorded.doc, "M1.6")), &cut);
            let want = [first, Said::Holds, corner, corner, Said::Holds];
            assert_eq!(got, want, "{across}");
        }
    }

    /// **A die that does not cut the thread asked for is told.** What it
    /// leaves is read off the cut body: the two corners of the thread's root
    /// in the bar's end, each as far from the bar's axis as the root is, and
    /// the face that the die leaves, as far from the end as the thread is
    /// long.
    #[test]
    fn a_die_off_its_place_fails_by_what_it_does_not_leave() {
        let (doc, cut) = blank(Threading::Shank, "screw.diameter", CapEnd::End);
        let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
        // Five micrometres are inside the band at a tolerance of one.
        let off = if coarse() {
            Said::Undecided
        } else {
            Said::Differs
        };
        for (what, at, want) in [
            ("past the end", ["0 mm", "0 mm", "11 mm"], [Said::Gone; 3]),
            (
                "inside the bar",
                ["0 mm", "0 mm", "4.5 mm"],
                [Said::Gone, Said::Gone, Said::Differs],
            ),
            (
                "a little deep",
                ["0 mm", "0 mm", "5.9 mm"],
                [Said::Holds, Said::Holds, Said::Differs],
            ),
            (
                "off its axis one way",
                ["0.005 mm", "0 mm", "6 mm"],
                [off, off, Said::Holds],
            ),
            (
                "off its axis the other way",
                ["0 mm", "0.005 mm", "6 mm"],
                [off, off, Said::Holds],
            ),
            (
                "off its axis by half a depth",
                ["0.27 mm", "0 mm", "6 mm"],
                [Said::NoBody; 3],
            ),
        ] {
            let got = said(&built(&moved(&cut.recorded.doc, &cut, at)), &cut);
            assert_eq!(got[..2], [Said::Holds; 2], "{what}: the bar is right");
            assert_eq!(got[2..], want, "{what}");
        }
    }

    /// **A tap that misses the hole's mouth is told**, by the corners of its
    /// crest in the face that the hole opens in. One that goes too deep or not
    /// deep enough is told by its far end.
    #[test]
    fn a_tap_off_its_place_fails_by_its_corners_or_its_far_end() {
        let (doc, cut) = blank(
            Threading::Hole,
            "screw.diameter - screw.pitch",
            CapEnd::Start,
        );
        let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
        let right = if coarse() { Said::NoBody } else { Said::Holds };
        for (what, at, want, depth) in [
            (
                "past the plate",
                ["0 mm", "0 mm", "4 mm"],
                Said::Gone,
                Said::Differs,
            ),
            (
                "a little deep",
                ["0 mm", "0 mm", "-0.5 mm"],
                right,
                Said::Differs,
            ),
            (
                "a little shallow",
                ["0 mm", "0 mm", "-0.7 mm"],
                right,
                Said::Differs,
            ),
            (
                "off its axis by half a depth",
                ["0.27 mm", "0 mm", "-0.6 mm"],
                Said::NoBody,
                Said::Holds,
            ),
        ] {
            let got = said(&built(&moved(&cut.recorded.doc, &cut, at)), &cut);
            let want = [Said::Holds, Said::Holds, want, want, depth];
            assert_eq!(got, want, "{what}");
        }
    }

    /// A bar that stays 6 mm wide is too slim once its thread is an M8, and
    /// the assertion on the least diameter says so. The die passes outside it
    /// and leaves nothing for the others to read.
    #[test]
    fn a_bar_too_slim_for_its_new_size_fails_the_least_diameter() {
        let (doc, cut) = blank(Threading::Shank, "6 mm", CapEnd::End);
        let cut = thread(&doc, &cut, Tol::witness()).expect("a thread");
        assert_eq!(said(&built(&cut.recorded.doc), &cut), [Said::Holds; 5]);
        let doc = resized(&cut.recorded.doc, "M8");
        let want = [
            Said::Differs,
            Said::Holds,
            Said::Gone,
            Said::Gone,
            Said::Gone,
        ];
        assert_eq!(said(&built(&doc), &cut), want);
    }

    /// The length and the fit are each written once, under the size's name,
    /// and one that is a variable already is read as it is.
    #[test]
    fn the_length_and_the_fit_are_variables() {
        let (doc, cut) = blank(Threading::Shank, "screw.diameter", CapEnd::End);
        let first = thread(&doc, &cut, Tol::witness()).expect("a thread");
        let doc = first.recorded.doc;
        let read = |name: &'static str| {
            let id = doc.var_named(name).expect("a variable by that name");
            Formula::var(id, Dimension::Length)
        };
        let again = Thread {
            body: first.body.into(),
            length: read("screw_length"),
            fit: read("screw_fit"),
            ..cut
        };
        let second = thread(&doc, &again, Tol::witness()).expect("a thread");
        let doc = second.recorded.doc;
        assert!(doc.var_named("screw_length_2").is_none());
        assert!(doc.var_named("screw_fit_2").is_none());
    }

    /// A size that is no thread's size refuses the whole call.
    #[test]
    fn a_table_is_no_size() {
        let (doc, cut) = blank(Threading::Shank, "screw.diameter", CapEnd::End);
        let cut = Thread {
            size: VarName::from_static("threads").into(),
            ..cut
        };
        assert!(thread(&doc, &cut, Tol::witness()).is_err());
    }
}
