//! **A printed curve is read against the nearest stretch of its built one,
//! and the built one against the printed** (`[import]`, D7 step 2;
//! `crates/step-import/src/stand_off.rs`, `geom::NearestOn`). Prisms on a
//! spline wall (`fixtures/doubling/`, each written by the generator beside
//! it): a wall that winds beside itself, one with a bulb behind a neck
//! narrower than the file's uncertainty, and a rim that runs back along its
//! wall on its way.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use step_import::{
    AgreesAt, ImportOptions, InterpretationRefusal, NormalizationKind, Rest, StepImport,
    StepImportError, import_step,
};

fn import(name: &str) -> Result<StepImport, StepImportError> {
    import_at(name, None)
}

/// `name` imported at the ε_in given, or at its own.
fn import_at(name: &str, eps_in: Option<f64>) -> Result<StepImport, StepImportError> {
    let path = format!(
        "{}/tests/fixtures/doubling/{name}.step",
        env!("CARGO_MANIFEST_DIR")
    );
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    import_step(&text, &ImportOptions { eps_in }, Tol::witness())
}

/// The volume of `name`'s one solid (m³), and its greatest carrier move.
fn imported(name: &str) -> (f64, f64) {
    let (body, normalizations) = match import(name) {
        Ok(StepImport::Solid {
            body,
            normalizations,
            ..
        }) => (body, normalizations),
        Ok(_) => panic!("{name}: a solid was expected"),
        Err(e) => panic!("{name}: {}", e.render()),
    };
    let moved = normalizations
        .iter()
        .filter_map(|n| match n.kind {
            NormalizationKind::CarrierBuilt { moved_by } => Some(moved_by),
            _ => None,
        })
        .fold(0.0, f64::max);
    let tol = Tol::witness();
    let finished = topo::test_support::finished(name, body.into_body(), tol);
    let volume = topo::test_support::pinned_volume(name, &finished, tol).volume;
    (volume, moved)
}

/// The message `name` refuses with.
fn refused(name: &str) -> String {
    match import(name) {
        Ok(_) => panic!("{name}: imported"),
        Err(e) => e.to_string(),
    }
}

/// The miss a refusal states, and the ε_in it offers.
fn miss(refused: &StepImportError) -> (f64, AgreesAt) {
    match refused {
        StepImportError::Interpretation {
            refusal:
                InterpretationRefusal::EvidenceMiss {
                    miss, agrees_at, ..
                }
                | InterpretationRefusal::MissInBand {
                    miss, agrees_at, ..
                },
            ..
        } => (*miss, *agrees_at),
        other => panic!("a miss: {}", other.render()),
    }
}

/// **The ε_in offered reads every solid's rims, and not the first's alone**:
/// two prisms, the second's rims printed farther off their wall than the
/// first's, so that what would do for the first brings the second's miss.
#[test]
fn an_offered_uncertainty_reads_every_solid_of_the_file() {
    let refused = import("two_solids").map(|_| ()).unwrap_err();
    let (first, AgreesAt::Found { eps_in, rest }) = miss(&refused) else {
        panic!("an ε_in is known: {}", refused.render());
    };
    assert_eq!(rest, Rest::Nothing, "{}", refused.render());
    // The first solid's rims are nudged 3e-6 m along each axis at most.
    assert!(first < 4.3e-6 && eps_in > 4.3e-6, "{first:e} {eps_in:e}");
    let alone = import_at("two_solids", Some(4.3e-6))
        .map(|_| ())
        .unwrap_err();
    assert!(miss(&alone).0 > 4.3e-6, "{}", alone.render());
    assert!(import_at("two_solids", Some(eps_in)).is_ok(), "{eps_in:e}");
}

/// **A refusal says that it stands before another**: a rim shared by two
/// walls, printed 3e-5 m off them at the most, where the walls' own section
/// is not read either. At the ε_in offered the misses are gone, and that one
/// refuses.
#[test]
fn a_miss_told_before_another_refusal_says_that_there_is_one() {
    let refused = import("shared_rim").map(|_| ()).unwrap_err();
    let (_, AgreesAt::Found { eps_in, rest }) = miss(&refused) else {
        panic!("an ε_in is known: {}", refused.render());
    };
    let text = refused.render();
    assert!(
        rest == Rest::Refusal
            && text.contains("another edge of the file refuses on something else"),
        "{text}"
    );
    let next = import_at("shared_rim", Some(eps_in))
        .map(|_| ())
        .unwrap_err();
    assert!(
        matches!(next, StepImportError::NotYetSupported { .. }),
        "{}",
        next.render()
    );
}

/// **An ε_in that leaves another edge's miss says so**: one rim 3e-6 m off
/// its wall at the most along each axis, and the other a quarter of a metre
/// off at its middle, which no ε_in is offered for. At the one offered the
/// second is refused, and says why it offers none. Red if that miss is told
/// as a refusal on something else.
#[test]
fn an_offered_uncertainty_says_where_another_edge_misses_past_any() {
    let refused = import("far_rim").map(|_| ()).unwrap_err();
    let (_, AgreesAt::Found { eps_in, rest }) = miss(&refused) else {
        panic!("an ε_in is known: {}", refused.render());
    };
    let text = refused.render();
    assert!(
        rest == Rest::Miss
            && text.contains("another edge misses, and no ε_in is offered for it")
            && !text.contains("every such miss"),
        "{text}"
    );
    let next = import_at("far_rim", Some(eps_in)).map(|_| ()).unwrap_err();
    let text = next.render();
    assert!(
        matches!(miss(&next), (far, AgreesAt::AsLongAsTheEdge) if far > 0.1)
            && text.contains("would reach the edge's own length")
            && !text.contains("import with"),
        "{text}"
    );
}

/// **An edge's miss that no ε_in is offered for may be the smaller one**: a
/// two-metre prism whose rims stand 2e-4 m off, and beside it one a tenth of
/// a millimetre long in all, whose rims stand a tenth of that off, which is
/// as much as such an edge can miss by and be offered an ε_in. Red if that
/// miss is told as the greater.
#[test]
fn a_short_edges_miss_beside_a_wider_offer_is_not_told_as_the_greater() {
    let refused = import("short_edge_beside_long").map(|_| ()).unwrap_err();
    let (_, AgreesAt::Found { eps_in, rest }) = miss(&refused) else {
        panic!("an ε_in is known: {}", refused.render());
    };
    let text = refused.render();
    assert!(
        rest == Rest::Miss
            && text.contains("another edge misses, and no ε_in is offered for it")
            && !text.contains("misses by more"),
        "{text}"
    );
    // The short prism's rims, read at the file's own ε_in.
    let short = import("short_edge_alone").map(|_| ()).unwrap_err();
    let (off, agrees_at) = miss(&short);
    assert!(
        agrees_at == AgreesAt::AsLongAsTheEdge && off < eps_in / 2.0,
        "{off:e} beside {eps_in:e}"
    );
}

/// **A sound file is not told that it misses itself**: the wall's rims are
/// printed at most 1e-7 m off along each axis, inside the file's 1e-6 m. Red
/// where a foot on another stretch of the wall is taken as the nearest (the
/// rims run at another speed than the wall, so nothing pairs their controls):
/// "miss each other by 0.6959 m".
#[test]
fn a_rim_beside_another_stretch_of_its_wall_imports() {
    let (_, moved) = imported("wave");
    let band = Tol::witness().eps().max(1e-6);
    assert!(
        moved > 0.0 && moved <= 3.0_f64.sqrt() * 1e-7 + band / 8.0,
        "the rims' own nudge, bounded: {moved:e}"
    );
}

/// **A rim that cuts across a neck is no rim of the bulb behind it**, though
/// every point of it lies on the wall within the file's uncertainty. The
/// same wall with its rim printed whole imports, at its closed-form volume.
#[test]
fn a_rim_across_a_neck_refuses_and_round_the_bulb_imports() {
    let message = refused("neck_cut");
    assert!(
        message.contains("(step_import::Reading::EdgeOnDescription)"),
        "refused at the edge's description: {message}"
    );
    let offered = import("neck_cut").map(|_| ()).unwrap_err();
    assert!(
        matches!(miss(&offered), (_, AgreesAt::NotOffered))
            && !offered.render().contains("import with"),
        "the bulb's size is no want of exactness: {}",
        offered.render()
    );
    let (volume, _) = imported("neck_whole");
    assert!((volume - 3.660_081).abs() <= 1e-9, "{volume}");
}

/// **The ledger says how far the wall runs from a rim that cuts across a
/// shallow bulb**: the bulb is 0.96 mm deep, inside ten times the file's
/// 0.1 mm, so the body comes in with it, while no point of the rim stands a
/// tenth of a millimetre off the wall. Red if the move reported is the rim's
/// alone.
///
/// The neck is 2e-5 m wide (`gen_neck.py 2e-5 cut 1.0E-4 6e-4`): inside the
/// file's uncertainty, and past the escalation of the coarsest ε that the
/// suite runs at, 1e-5 m, within which the wall's rim is not told from one
/// that touches itself across its neck.
#[test]
fn a_bulb_a_rim_cuts_across_is_reported_at_its_depth() {
    let (_, moved) = imported("bulb_shallow_cut");
    assert!(moved > 7e-4 && moved < 1e-3, "{moved:e}");
}

/// **A rim that runs back along its wall and on again** covers it, and
/// imports at the wall's volume; one that runs back at its middle, where its
/// sense is read, refuses saying so.
#[test]
fn a_rim_that_doubles_back_imports_or_says_why_not() {
    let (volume, _) = imported("doubled_along");
    assert!((volume - 3.575).abs() <= 1e-9, "{volume}");
    let message = refused("doubled_back");
    assert!(
        message.contains("runs back along it at its middle"),
        "{message}"
    );
}
