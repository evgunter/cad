//! **The PR 7774 review's witnesses** (`fixtures/wrap-tip-review/`): three
//! files the review of import's wrap tip found, each held at what it
//! should do, and pinned red at what it does today where that is short
//! of it, against the row that owns the gap.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Tol};
use step_import::{ImportOptions, StepImport, import_step};

fn fixture(name: &str) -> String {
    let p = format!(
        "{}/tests/fixtures/wrap-tip-review/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("reading {p}: {e}"))
}

/// The file imported as a solid that passes tier 3, and its volume.
fn imported(name: &str, tol: Tol) -> (topo::Body<f64>, f64) {
    let body = match import_step(fixture(name), &ImportOptions::default(), tol) {
        Ok(StepImport::Solid { body, .. }) => body.into_body(),
        Ok(other) => panic!("{name}: imported as something other than a solid: {other:?}"),
        Err(e) => panic!("{name}: {}", e.render()),
    };
    assert_eq!(
        topo::validate_geometric(&body, tol),
        Ok(()),
        "{name}: tier 3"
    );
    let volume = topo::test_support::pinned_volume(
        name,
        &topo::test_support::finished(name, body.clone(), tol),
        tol,
    )
    .volume;
    (body, volume)
}

/// **A ball cut on a tilted chart imports at its closed form.** Red if a
/// candidate carrier with a frame that is not a number reads as holding the
/// edge.
#[test]
fn a_hole_on_a_tilted_axis_sphere_imports_at_its_closed_form() {
    let (_, volume) = imported("hole_on_a_tilted_axis_sphere.step", Tol::witness());
    let want = 4.143_631_343_316_944e-6;
    assert!(
        (volume - want).abs() <= 1e-9 * want,
        "volume {volume} vs {want}"
    );
}

/// **A cone whose face walks two struts to its apex refuses typed**: one
/// wrap edge reaches a singularity, and only one (DESIGN `[topology]`),
/// so a file stating two is refused naming that, never as a broken
/// invariant. Pinned red at every ε: the build refuses it `internal:`
/// (`work/importgate/a-two-strut-cone-apex-reports-an-internal-message-a-file-reaches.md`).
#[test]
fn a_cone_with_two_struts_to_its_apex_refuses_typed() {
    let tol = Tol::witness();
    test_utils::pinned_red::row(
        tol.eps(),
        &test_utils::pinned_red::every_row(),
        "the two-strut cone",
        &["internal: a built vertex with no built fan anchor"],
        || match import_step(
            fixture("cone_with_two_struts_to_its_apex.step"),
            &ImportOptions::default(),
            tol,
        ) {
            Err(e) => {
                let text = e.render();
                assert!(!text.contains("internal:"), "a typed refusal: {text}");
            }
            Ok(_) => panic!("the two-strut cone imports"),
        },
    );
}

/// How far the hole passes from the north pole (m): the file's cap is
/// `1e-4` of angular radius short of it on a 10 mm sphere.
const GRAZE: f64 = 1e-6;

/// Whether the run's band cannot tell the graze from nothing: the wrap
/// edge to the pole is `GRAZE` long, and where that is inside the band's
/// escalation its pcurve's map residual is too.
fn graze_in_band(tol: Tol) -> bool {
    GRAZE < Band::linear(tol).unwrap().escalate()
}

/// Where [`graze_in_band`], the import refuses typed at its at-rest
/// gate: the 1 µm wrap edge's pcurve map residual escalates in the band.
fn refuses_at_the_band(tol: Tol) {
    match import_step(
        fixture("hole_grazing_the_pole.step"),
        &ImportOptions::default(),
        tol,
    ) {
        Err(e @ step_import::StepImportError::TierInvalid { .. }) => {
            let read = format!("{e:?}");
            assert!(
                read.contains("Escalated") && read.contains("MapResidual"),
                "the wrap edge's map residual escalates at ε = {:e}: {read}",
                tol.eps()
            );
        }
        Err(e) => panic!("a different refusal at ε = {:e}: {}", tol.eps(), e.render()),
        Ok(_) => panic!("imports at ε = {:e}, where the graze is in band", tol.eps()),
    }
}

/// **A sphere face whose hole passes a micrometre from its pole**: the
/// pole is reached by a 1 µm wrap edge, and the body passes tier 3 at
/// its closed form. At an ε whose band holds the graze, the import
/// refuses it typed instead ([`refuses_at_the_band`]).
#[test]
fn a_sphere_face_whose_hole_grazes_its_pole_imports_at_its_closed_form() {
    let tol = Tol::witness();
    if graze_in_band(tol) {
        refuses_at_the_band(tol);
        return;
    }
    let (_, volume) = imported("hole_grazing_the_pole.step", tol);
    let want = 4.182_624_669_233_374e-6;
    assert!(
        (volume - want).abs() <= 1e-9 * want,
        "volume {volume} vs {want}"
    );
}

/// **That body meshes**, closed and wound, on the chart lane, where it
/// imports. At an ε whose band holds the graze there is no body to mesh:
/// the import's typed refusal is the outcome ([`refuses_at_the_band`]).
#[test]
fn a_sphere_face_whose_hole_grazes_its_pole_meshes() {
    let tol = Tol::witness();
    if graze_in_band(tol) {
        refuses_at_the_band(tol);
        return;
    }
    let (body, _) = imported("hole_grazing_the_pole.step", tol);
    let mesh = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-3,
        tol,
    )
    .unwrap_or_else(|e| panic!("the pole-grazing hole meshes: {e:?}"));
    mesh::validate::check_mesh(&mesh)
        .unwrap_or_else(|e| panic!("the pole-grazing hole's mesh is closed and wound: {e:?}"));
}

/// **A face whose edges stand off its surface refuses typed**: the pole or
/// apex lies inside the face, and the meridian run from it to the bound's
/// nearest point passes that point by. The sphere, or the cone, is moved
/// sideways from under the face's one circle: a file can state that, so the
/// refusal is no broken invariant.
#[test]
fn a_cap_whose_rim_is_off_its_surface_refuses_typed() {
    let tol = Tol::witness();
    let sphere = (
        "hole_grazing_the_pole.step",
        "#101 = CARTESIAN_POINT('',(0.0,0.0,0.0));",
        "#126",
    );
    let cone = (
        "../rim-only-cap/conecap.step",
        "#25 = CARTESIAN_POINT('',(0.,0.,0.));",
        "#33",
    );
    for ((name, at, face), by) in [(sphere, "0.01"), (sphere, "3.3"), (cone, "3.3")] {
        let text = fixture(name);
        let moved = text.replace(at, &at.replacen("(0.", &format!("({by}"), 1));
        assert_ne!(moved, text, "{name}: states {at}");
        let refusal = match import_step(moved, &ImportOptions::default(), tol) {
            Err(e) => e.render(),
            Ok(_) => panic!("{name} moved by {by} imports"),
        };
        // The 0.01 mm offset is undecided at the coarse row, and refused so.
        let in_band = by == "0.01" && Band::linear(tol).unwrap().escalate() > 9e-6;
        assert!(
            refusal.contains(face)
                && (in_band || refusal.contains("does not lie on the face's surface"))
                && !refusal.contains("internal:"),
            "{name} moved by {by}: {refusal}"
        );
    }
}
