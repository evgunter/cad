//! M4 PR 7 STEP-export acceptance: parse-back oracles (F6 decision —
//! ruststep syntactic, truck-stepio semantic, dev-dependencies only),
//! determinism, conformance pins for the preamble, and the typed
//! refusals. External FreeCAD/OCC acceptance runs over the committed
//! fixtures via `scripts/check_step.sh` (golden-file tests below keep
//! the fixtures in lockstep with the writer).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use topo::construction::Construct;

use geom_core::Tol;
use step_export::{StepExportError, StepOptions, step_string};

/// Exports with the fixed test options: product name per shape, and an
/// EXPLICIT uncertainty (the default ε) so the suite and the golden
/// fixtures are hermetic against `CAD_EPS`-style env overrides of the
/// ambient tolerance. Must match `examples/export_fixtures.rs`.
fn export(body: &topo::Body<f64>, name: &str) -> String {
    try_export(body, name).expect("the fixed test options export")
}

/// [`export`] for the rows whose subject is a REFUSAL. Same options,
/// stated once: a row that built its own would exercise the writer
/// under a different ambient-tolerance hermeticity than its
/// neighbours, for no reason it could state.
fn try_export(body: &topo::Body<f64>, name: &str) -> Result<String, StepExportError> {
    let options = StepOptions {
        product_name: name.to_owned(),
        uncertainty_m: Some(1e-9),
        ..StepOptions::default()
    };
    step_string(&common::at_rest(body), &options, Tol::witness())
}

/// Counts non-overlapping occurrences of `needle`.
fn count(haystack: &str, needle: &str) -> usize {
    haystack.matches(needle).count()
}

/// Parses with ruststep (syntactic Part 21 oracle) and returns the
/// entity-instance count of the single data section.
fn ruststep_instances(text: &str) -> usize {
    let exchange = ruststep::parser::parse(text).expect("ruststep Part 21 parse");
    assert_eq!(exchange.data.len(), 1, "one data section");
    exchange.data[0].entities.len()
}

/// Reconstructs every shell with truck-stepio (semantic oracle) and
/// returns per-shell (faces, edges, vertices), in table order.
fn truck_shells(text: &str) -> Vec<(usize, usize, usize)> {
    let table = truck_stepio::r#in::Table::from_step(text).expect("truck table parse");
    let mut ids: Vec<_> = table.shell.keys().copied().collect();
    ids.sort_unstable(); // deterministic report order for assertions
    ids.iter()
        .map(|id| {
            let shell = &table.shell[id];
            let cs = table
                .to_compressed_shell(shell)
                .expect("truck shell reconstruction");
            (cs.faces.len(), cs.edges.len(), cs.vertices.len())
        })
        .collect()
}

// ---------------------------------------------------------------- cube

#[test]
fn cube_reconstructs_6_12_8() {
    let body = common::cube();
    let text = export(&body, "cube");
    assert_eq!(common::fev_census(&body), (6, 12, 8), "kernel census");
    assert_eq!(
        truck_shells(&text),
        vec![(6, 12, 8)],
        "independent importer"
    );
}

#[test]
fn cube_vertex_coordinates_survive() {
    let text = export(&common::cube(), "cube");
    let table = truck_stepio::r#in::Table::from_step(&text).expect("truck table parse");
    let (_, shell) = table.shell.iter().next().expect("one shell");
    let cs = table.to_compressed_shell(shell).expect("reconstruction");
    let mut corners: Vec<[i64; 3]> = cs
        .vertices
        .iter()
        .map(|p| {
            // Corners are exact 0/1 floats; verify bit-exactness by
            // integer identity after an exactness check.
            assert!(p.x == 0.0 || p.x == 1.0, "x {:?}", p.x);
            assert!(p.y == 0.0 || p.y == 1.0, "y {:?}", p.y);
            assert!(p.z == 0.0 || p.z == 1.0, "z {:?}", p.z);
            [p.x as i64, p.y as i64, p.z as i64]
        })
        .collect();
    corners.sort_unstable();
    corners.dedup();
    assert_eq!(corners.len(), 8, "all eight distinct corners");
}

#[test]
fn cube_syntactic_parse_and_instance_pin() {
    let text = export(&common::cube(), "cube");
    // Entity-instance count is a determinism tripwire: the number is a
    // pure function of the walk; drift means the emission scheme
    // changed (update deliberately with the golden fixtures).
    assert_eq!(ruststep_instances(&text), 170);
}

// ------------------------------------------------- die (M3 boolean cut)

#[test]
fn die_reconstructs_matching_kernel_census() {
    let body = common::die(0.0, 0.0, 0.0);
    let text = export(&body, "die");
    let kernel = common::fev_census(&body);
    assert_eq!(kernel, (11, 24, 16), "die census (top face carries a ring)");
    assert_eq!(truck_shells(&text), vec![kernel], "independent importer");
    // The pocket mouth is the ONE interior ring in the whole body:
    // exactly one FACE_BOUND, ten FACE_OUTER_BOUNDs... (one per face).
    assert_eq!(count(&text, "= FACE_BOUND("), 1);
    assert_eq!(count(&text, "= FACE_OUTER_BOUND("), 11);
}

// ------------------------------------- kiss assembly (multi-shell body)

#[test]
fn kiss_assembly_exports_two_solids() {
    let body = common::kiss_assembly();
    let text = export(&body, "kiss_assembly");
    // Two kernel solids of one shell each → two MANIFOLD_SOLID_BREPs.
    assert_eq!(body.solids().count(), 2, "the kissing dies are two solids");
    assert_eq!(count(&text, "MANIFOLD_SOLID_BREP("), 2);
    let shells = truck_shells(&text);
    assert_eq!(shells, vec![(11, 24, 16), (11, 24, 16)], "two die shells");
    let total: (usize, usize, usize) = shells
        .iter()
        .fold((0, 0, 0), |acc, s| (acc.0 + s.0, acc.1 + s.1, acc.2 + s.2));
    assert_eq!(
        total,
        common::fev_census(&body),
        "nothing shared, nothing lost"
    );
}

// -------------------------------------------------------- determinism

#[test]
fn byte_identity_same_body_and_same_recipe() {
    let body = common::at_rest(&common::die(0.0, 0.0, 0.0));
    let options = StepOptions::default();
    let first = step_string(&body, &options, Tol::witness()).unwrap();
    let again = step_string(&body, &options, Tol::witness()).unwrap();
    assert_eq!(first, again, "same body value ⇒ byte-identical");
    let rebuilt = common::at_rest(&common::die(0.0, 0.0, 0.0));
    let from_rebuild = step_string(&rebuilt, &options, Tol::witness()).unwrap();
    assert_eq!(first, from_rebuild, "same recipe ⇒ byte-identical");
}

// ------------------------------------------------- conformance pins

#[test]
fn preamble_conformance_pins() {
    let text = export(&common::cube(), "cube");
    // FILE_SCHEMA names the AP the data section instantiates (AP214
    // ed. 2 object identifier) — the truck-stepio disqualifier class.
    assert!(text.contains("FILE_SCHEMA(('AUTOMOTIVE_DESIGN { 1 0 10303 214 1 1 1 1 }'));"));
    assert!(text.contains(
        "APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', 2000"
    ));
    // Units: unprefixed metres (kernel-internal metres, D6) — no
    // hardcoded millimetre lie.
    assert!(text.contains("SI_UNIT($, .METRE.)"));
    assert!(!text.contains(".MILLI."));
    // Uncertainty rides the LENGTH_MEASURE select, never a bare real.
    assert!(text.contains("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE("));
    // ADVANCED_FACE under ABSR (never FACE_SURFACE), one per face;
    // a cube has no rings, so no plain FACE_BOUND.
    assert!(text.contains("ADVANCED_BREP_SHAPE_REPRESENTATION("));
    assert_eq!(count(&text, "= ADVANCED_FACE("), 6);
    assert!(!text.contains("FACE_SURFACE"));
    assert_eq!(count(&text, "= FACE_BOUND("), 0);
    // Exchange-structure frame.
    assert!(text.starts_with("ISO-10303-21;\nHEADER;\n"));
    assert!(text.ends_with("ENDSEC;\nEND-ISO-10303-21;\n"));
    assert!(text.contains("FILE_DESCRIPTION((''), '2;1');"));
}

#[test]
fn uncertainty_override_and_validation() {
    let body = common::at_rest(&common::cube());
    let options = StepOptions {
        uncertainty_m: Some(2.5e-6),
        ..StepOptions::default()
    };
    let text = step_string(&body, &options, Tol::witness()).unwrap();
    assert!(text.contains("LENGTH_MEASURE(2.5E-6)"));
    for bad in [0.0, -1e-9, f64::NAN, f64::INFINITY] {
        let options = StepOptions {
            uncertainty_m: Some(bad),
            ..StepOptions::default()
        };
        match step_string(&body, &options, Tol::witness()) {
            Err(StepExportError::InvalidUncertainty { .. }) => {}
            other => panic!("expected InvalidUncertainty for {bad}, got {other:?}"),
        }
    }
}

#[test]
fn product_name_escaping() {
    let body = common::at_rest(&common::cube());
    let options = StepOptions {
        product_name: "o'brien".to_owned(),
        ..StepOptions::default()
    };
    let text = step_string(&body, &options, Tol::witness()).unwrap();
    assert!(text.contains("PRODUCT('o''brien', 'o''brien', '', ("));
}

/// The Part 21 basic alphabet the writer admits, with **both bounds
/// pinned** and the two characters just outside them.
///
/// This row owns every band refusal on the write path; the sibling
/// above owns the apostrophe doubling. Until this row landed the only
/// band case in the file was one character above the band, which
/// cannot see the band widened to DEL, nor narrowed off the space or
/// the tilde. The admissible rows also reach a file, so the two
/// halves cannot drift apart.
///
/// This band is a disclosed copy of `step_import`'s `string_body`
/// (`quoted`'s docs say why the two are stated separately); the
/// mirror row is `parser::part21_basic_alphabet_bounds_on_the_read_path`
/// in `step-import`. The identical band in `stl`'s `SolidName` is an
/// INDEPENDENT rule that must not move with these two, and its own
/// row is `crates/stl/tests/export.rs`'s
/// `the_acceptance_exports_agree_are_honest_and_are_byte_identical`.
#[test]
fn part21_basic_alphabet_bounds() {
    let body = common::cube();
    let verdict = |name: &str| -> Result<String, ()> {
        match try_export(&body, name) {
            Ok(text) => Ok(text),
            Err(StepExportError::UnrepresentableString { .. }) => Err(()),
            other => panic!("expected a written file or UnrepresentableString, got {other:?}"),
        }
    };
    for (name, admissible) in [
        // The bounds themselves: 0x20 and 0x7E.
        ("part ", true),
        ("part~", true),
        // The two characters immediately outside them.
        ("part\u{1f}", false),
        ("part\u{7f}", false),
        // The classes the band exists to keep out: the record
        // separator that would break the one-record-per-line
        // reading, and everything non-ASCII — Latin-1, a punctuation
        // character a word processor substitutes, and an astral one.
        ("part\n", false),
        ("k\u{fc}bel", false),
        ("part\u{2014}rev", false),
        ("emoji\u{1f600}", false),
    ] {
        match (verdict(name), admissible) {
            (Ok(text), true) => assert!(
                text.contains(&format!("PRODUCT('{name}', '{name}', '', (")),
                "an admissible name must reach the file verbatim: {name:?}"
            ),
            (Err(()), false) => {}
            (written, _) => panic!(
                "{name:?} must be {}, got {}",
                if admissible { "written" } else { "refused" },
                if written.is_ok() {
                    "written"
                } else {
                    "refused"
                }
            ),
        }
    }
}

// ------------------------------------------------------ typed refusals

/// The M4 refusal this row used to be — `common::ball()` refusing as
/// `UnsupportedSurface { kind: "sphere" }` — is retired: M5 PR 13
/// gives every elementary surface a printer, so the ball EXPORTS.
/// What is left of the refusal is the NURBS face, which no body at
/// rest carries; it is pinned in `m5_pr13_curved.rs` alongside the
/// arms that replaced this test.
#[test]
fn curved_bodies_export_rather_than_refuse() {
    for (name, body) in [
        ("ball", common::ball()),
        ("cone", common::cone()),
        ("donut", common::donut()),
        ("washer", common::washer()),
        ("notched", common::notched()),
        ("cut_cylinder", common::cut_cylinder()),
        ("boss_union", common::boss_union()),
    ] {
        assert!(
            step_string(
                &common::at_rest(&body),
                &StepOptions::default(),
                Tol::witness()
            )
            .is_ok(),
            "{name} must export"
        );
    }
}

/// The records of a Part 21 data section, `(id, record)` in id order,
/// each record with its terminating `;`.
fn records(text: &str) -> Vec<(u64, &str)> {
    text.lines()
        .filter_map(|line| {
            let (id, record) = line.strip_prefix('#')?.split_once(" = ")?;
            Some((id.parse().ok()?, record))
        })
        .collect()
}

/// The records of `keyword`, in id order.
fn of<'t>(records: &[(u64, &'t str)], keyword: &str) -> Vec<(u64, &'t str)> {
    let head = format!("{keyword}(");
    records
        .iter()
        .filter(|(_, record)| record.starts_with(&head))
        .copied()
        .collect()
}

/// **A voided body exports as `BREP_WITH_VOIDS`** (crate docs, "Solids,
/// shells, and voids"): the outer shell is the record's `CLOSED_SHELL`,
/// and the cavity an `ORIENTED_CLOSED_SHELL(.F.)` over the void's shell
/// written reversed — each face's `same_sense` the kernel face's
/// negated and each bound `.F.` — where the outer shell's faces are
/// written as stored.
#[test]
fn voided_body_exports_brep_with_voids() {
    let tol = Tol::witness();
    let body = common::voided();
    let at_rest = common::at_rest(&body);
    let roles = topo::classify_shells(&at_rest, tol).expect("the voided body classifies");
    let shell_of = |role| {
        let [row] = &roles.iter().filter(|r| r.role == role).collect::<Vec<_>>()[..] else {
            panic!("the voided body has one shell of role {role:?}: {roles:?}")
        };
        row.shell
    };
    let (outer, cavity) = (
        shell_of(topo::ShellRole::Outer),
        shell_of(topo::ShellRole::Void),
    );
    let text = export(&body, "voided");
    let records = records(&text);
    assert_eq!(
        of(&records, "MANIFOLD_SOLID_BREP"),
        vec![],
        "a solid with a cavity is not written voidless"
    );
    let [(outer_cs, _), (void_cs, _)] = of(&records, "CLOSED_SHELL")[..] else {
        panic!("two closed shells, the outer one first")
    };
    let [(oriented, oriented_record)] = of(&records, "ORIENTED_CLOSED_SHELL")[..] else {
        panic!("one oriented closed shell")
    };
    assert_eq!(
        oriented_record,
        format!("ORIENTED_CLOSED_SHELL('', *, #{void_cs}, .F.);"),
        "the void is its shell, reversed"
    );
    assert_eq!(
        of(&records, "BREP_WITH_VOIDS"),
        vec![(
            oriented + 1,
            &*format!("BREP_WITH_VOIDS('voided', #{outer_cs}, (#{oriented}));")
        )],
        "one solid: the outer shell and its void"
    );
    // Faces and their one bound each are emitted shell by shell, outer
    // first, each shell's in stored order.
    let mut written = Vec::new();
    for (shell, reversed) in [(outer, false), (cavity, true)] {
        for &face in &body.get_shell(shell).expect("the shell resolves").faces {
            let sense = body
                .get_face(face)
                .expect("the face resolves")
                .sense
                .same_sense();
            written.push((sense != reversed, !reversed));
        }
    }
    let flag = |record: &str| match &record[record.len() - 5..] {
        ".T.);" => true,
        ".F.);" => false,
        _ => panic!("a record ending in a logical: {record}"),
    };
    let senses = of(&records, "ADVANCED_FACE");
    let bounds = of(&records, "FACE_OUTER_BOUND");
    assert_eq!(senses.len(), 12, "twelve faces");
    assert_eq!(
        senses
            .iter()
            .zip(&bounds)
            .map(|((_, face), (_, bound))| (flag(face), flag(bound)))
            .collect::<Vec<_>>(),
        written,
        "(same_sense, bound orientation) per face: the void's reversed"
    );
    assert_eq!(
        truck_shells(&text),
        vec![(6, 12, 8), (6, 12, 8)],
        "an independent reader reconstructs both shells"
    );
    assert_eq!(ruststep_instances(&text), records.len(), "Part 21 parses");
}

/// **An inside-out body cannot reach the writer**, whatever its shell
/// count: the door takes a finished body, and the at-rest gate refuses
/// each of these naming the inverted solid. The single-shell brick and
/// the reverted voided body refuse alike; a voided solid beside a far
/// inverted brick refuses for the brick alone (exported on its own, the
/// voided solid writes its cavity, `voided_body_exports_brep_with_voids`).
#[test]
fn an_inside_out_body_refuses_at_the_gate_not_the_writer() {
    let tol = Tol::witness();
    let gate = |body: topo::Body<f64>| match topo::finish(topo::Built::of(body), tol) {
        Ok(_) => panic!("an inside-out body passed the at-rest gate"),
        Err(findings) => findings,
    };
    let inverted = |body: &topo::Body<f64>| {
        let solid = body.solids().next().expect("one solid").0;
        let reverted = body.revert().expect("the body reverts");
        (reverted, solid)
    };

    let (brick, brick_solid) = inverted(&common::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol));
    assert_eq!(brick.shells().count(), 1, "the brick is single-shell");
    assert_eq!(
        gate(brick),
        vec![topo::ValidationError::NegativeVolume { solid: brick_solid }],
        "single-shell: the gate's reason"
    );

    let (voided, voided_solid) = inverted(&common::voided());
    assert_eq!(
        gate(voided),
        vec![topo::ValidationError::NegativeVolume {
            solid: voided_solid
        }],
        "multi-shell: the gate's reason"
    );

    let mut both = common::voided();
    let (far, _) = inverted(&common::brick((10.0, 11.0), (0.0, 1.0), (0.0, 1.0), tol));
    let far_solid = topo::graft_disjoint(&mut both, &far).expect("graft");
    assert_eq!(
        gate(both),
        vec![topo::ValidationError::NegativeVolume { solid: far_solid }],
        "voided beside an inverted brick: the brick alone refuses"
    );
}

#[test]
fn empty_body_refuses_typed() {
    let body = topo::Body::<f64>::new();
    match try_export(&body, "empty") {
        Err(StepExportError::NothingToExport) => {}
        other => panic!("expected NothingToExport, got {other:?}"),
    }
}

/// mvfs's skeletal body — one face bounded by an empty loop, its
/// surface still pending — is legal only
/// mid-construction, so the at-rest gate refuses it and the writer
/// never sees it.
#[test]
fn a_mid_surgery_body_cannot_reach_the_writer() {
    let mut body = topo::Body::<f64>::new();
    body.mvfs(
        geom_core::Point3::new(0.0, 0.0, 0.0),
        geom_brep::FaceSense::ALONG,
    )
    .unwrap();
    assert!(
        topo::finish(topo::Built::of(body), Tol::witness()).is_err(),
        "a skeleton is not at rest"
    );
}

// ------------------------------------------------------ golden fixtures

/// The committed fixtures ARE the current writer output — byte-golden.
/// This is the cross-session determinism pin and what keeps
/// `scripts/check_step.sh`'s FreeCAD acceptance in lockstep with the
/// writer. Regenerate deliberately with
/// `cargo run -p step-export --example export_fixtures -- crates/step-export/tests/fixtures`.
///
/// **Two fixtures [`committed_fixtures_are_byte_golden`] reads are PINNED
/// at the writer's bytes with a move NOT judged.** `filleted_die.step`
/// carries PR 6533's move of the filleted die (its 24 edge lines'
/// origins and the spelling of 12 directions; no vertex), owed a
/// judgment on
/// `work/onecopy/the-filleted-dies-body-moved-at-6533-and-is-pinned-unjudged.md`;
/// `composed_die.step` carries that and PR 6482's, on
/// `work/onecopy/the-composed-dies-step-bytes-moved-at-6482-and-are-pinned-unjudged.md`.
///
/// **Regenerated when a sweep's cap became its station's frame**
/// (BOXFINISH's `boxfinish/sweep-frames`): 16 lines in six fixtures, every
/// one a cap's `AXIS2_PLACEMENT_3D` point or direction. The caps of
/// `boss_union`, `filleted_die`, `notched` and `swept_elbow` place their
/// origin at the station's origin (sketch `(0, 0)` carried), where it was
/// a point fitted to the cap's corners; a bottom cap's normal is spelled
/// `(-0.0, -0.0, -1.0)`, the station's normal negated; `swept_elbow`'s end
/// cap frame is its turned station's. No vertex, edge or wall moved.
///
/// **Regenerated when the station step's least turn took its W1
/// spelling** (`RigidMotion::least_turn_selected`: Rodrigues where the
/// pair's `a·b` reads non-negative, the quaternion matrix near the pole):
/// 5 lines in `swept_elbow`, the end cap's plane reference direction and
/// its four edges' directions. Each moved by 3 ulps in one component of
/// size 6.1e-17 (3.7e-32 absolute), a component zero over the reals
/// that the path's turn by `FRAC_PI_2` leaves behind. Forcing the
/// quaternion spelling on the same head writes every fixture back byte
/// for byte. Both spellings are the one turn, so this is rounding: the
/// reference stays as orthogonal to the cap's normal as it was, and no
/// point, normal or wall moved.
///
/// **Regenerated when the carriers held their frames as rigid motions**
/// (`work/onehome/carrier-frames-the-types-and-the-lift.md`): 34 lines in
/// two fixtures, every one a `DIRECTION`, and no point, vertex or edge.
/// `composed_die`'s 33 are its blend faces' frames, squared from their
/// two directions where they were stored as computed: a component a
/// rounding short of one reads `1.0` (21) and a `-0.0` reads `0.0` (12).
/// `lily_lantern`'s 1 is the axis of its angle-π meridian off the axis,
/// now its turned placement's own frame, whose axis carries the half
/// turn's `sin π` (`-1.2246467991473532E-16`) where it was the sketch
/// normal negated, paired with that placement's direction (a pair a
/// rounding off square).
///
/// **Regenerated when the writer cited one surface entity per surface
/// key** (`[import]`, "Records follow the file"): nine fixtures, each
/// face whose key an earlier face wore citing that face's entity, and the
/// ids after it shifted. Surface entities: `ball` 2 → 1, `boss_union`
/// 10 → 8, `composed_die` 89 → 68, `cone` 3 → 2, `cut_cylinder` 4 → 3,
/// `die_pips` 48 → 27, `donut` 2 → 1, `kiss_assembly` 22 → 19,
/// `lily_lantern` 6 → 4; no face, point or edge moved. `composed_die`
/// also carries a move main's writer had made and the fixture had not:
/// 12 `DIRECTION`s `(0.0, 0.0, 1.0)` written `(-0.0, 0.0, 1.0)`, the
/// last commits of the carrier-frames row (PR 7131) after its own
/// regeneration. The sign of a zero component is one real number either
/// way, and nothing reads it: the importer folds it at translation.
///
/// **Regenerated when a full revolve's curved wall became one band**
/// (LATHE, `lathe/full-revolve-one-band`): five fixtures, `ball`,
/// `cone`, `die_pips`, `composed_die` and `lily_lantern`, each curved
/// revolve wall one `ADVANCED_FACE` closing on its one seam meridian
/// where it was two half-bands meeting at a meridian and its π copy.
/// Faces `ball` 2 → 1, `cone` 3 → 2, `die_pips` 48 → 27,
/// `composed_die` 89 → 68, `lily_lantern` 6 → 4; every other fixture is
/// byte for byte what it was.
/// **Regenerated when the Rodrigues arm spelled its last term
/// `k × (k × v)/(1 + c)`** (`least_turn_rodrigues`, so that a pair one
/// direction turns by the identity through the arithmetic): the same 5
/// lines in `swept_elbow`, each a 6.1e-17 component moved by an ulp or
/// two. The arm's former spelling on the same head writes every fixture
/// back byte for byte.
/// **Regenerated when the cylinder's tilted section was held on its arc**
/// (CONIC, `a-section-conic-is-anchored-at-a-general-point-of-its-arc`):
/// `cut_cylinder`'s two `ELLIPSE`s are written major-first along the
/// stored principal direction, `(0.9553, 0, −0.2955)` with semi-axes
/// `(1.0468, 1)`, where they were `(0, ∓1, 0)` with `(1, 1.0468)`: the
/// same ellipse a quarter turn round. Their centre, derived from the
/// anchor, moves by `1.1e-16` m in `x`, one rounding. Every other fixture
/// is byte for byte what it was.
/// **Regenerated when the squaring mints read the seam as `a × (u × a)`**
/// (ONEROUND, `square_part`): the pip `CIRCLE` references
/// `(-0.0, 0.0, 1.0)`, four in `die_pips` and eight in `composed_die`,
/// are written `(0.0, 0.0, 1.0)`, the cross form's zero folded to `+0`,
/// one real number either way; `cut_cylinder`'s
/// `ELLIPSE` reference `#74` moves by one ulp in `x`. Every other fixture
/// is byte for byte what it was.
/// **Regenerated when the mint invariant was tightened** (ONEROUND, PR
/// 9031: a frame kept only within nine units of roundoff of its rotation's
/// Gram, re-squared past it, `v` normalized): `swept_elbow`'s fifteen
/// `CARTESIAN_POINT`s on its swept sections move by one or two ulps
/// (about `1e-16` m), its sections' frames squared where they were kept.
/// Every other fixture is byte for byte what it was.
#[test]
fn committed_fixtures_are_byte_golden() {
    for (name, body) in common::fixture_corpus() {
        let text = export(&body, name);
        let path = format!("{}/tests/fixtures/{name}.step", env!("CARGO_MANIFEST_DIR"));
        let committed = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("fixture {path} unreadable ({e}) — regenerate"));
        assert_eq!(
            text, committed,
            "{name}.step drifted — regenerate deliberately"
        );
    }
}

/// **The `boss_union` z-move: the cause, PROVEN, and what it turned
/// out to be** (PCURVE P-1b).
///
/// Three of this fixture's vertices moved one ULP in `z` during this
/// unit — `0.9999999999999999 → 1.0` — while twelve other points on
/// the same plane were already exactly `1.0`. Two mechanisms were
/// proposed and tested. This row carries the settled result, and the
/// fixture was never regenerated: it did not need to be, because the
/// move was a DEFECT and fixing the defect put the bytes back.
///
/// **The cause: a re-description pass that rebuilt geometry.**
/// `sweep::extrude`'s same-surface strut conversion was written as
/// `line_between(qs[j], qs[j] + w).at_rest_in_chart(k_prev, false)`,
/// which re-derives origin, direction and parameter interval from
/// `(p0 + w) − p0` — not bitwise `w`, at `p0` of magnitude ~2.5. A
/// pass whose whole contract is that only the DESCRIPTION moves was
/// silently moving the carrier, and the boolean's crossing arithmetic
/// consumed the moved carrier. It now restates the edge's own
/// certified curve.
///
/// **Proven by A/B on one head, everything else held constant.**
/// Restoring the rebuild — with every other change of this unit still
/// in place, including the distinct-key conversion — moves all three
/// corners to exactly `1.0` and `committed_fixtures_are_byte_golden`
/// fails on `boss_union.step`, in exactly those three `CARTESIAN_POINT`
/// lines with entity ids unchanged. Restating the carrier puts all
/// three back and the oracle passes. That is byte-exact evidence for
/// one mechanism and against the other: the fence's conversion is
/// present in BOTH arms, so it cannot be what moved them.
///
/// **What the 1-ULP gap was, and was not.** Until GERM U4c (the second
/// A/B below) the corner vertices sat one ULP BELOW the plane they
/// bound — what the committed fixture carried and what the pre-U2
/// kernel produced. It was a property of the boolean's crossing
/// arithmetic in 3-space, which places vertices; descriptions do not
/// place vertices. The row pins the complementary structural fact
/// below: the plate's top is a plane whose `u_ref` and `v_ref` both
/// have `z` exactly zero, so `S(u, v).z ≡ origin.z = 1.0` for every
/// parameter and no arithmetic in that evaluation can round. So an
/// edge DESCRIBED in that chart lies on the plane exactly, while the
/// VERTEX bounding it need not — and the gap between those two facts
/// was the boolean's, untouched by that unit and out of its scope.
///
/// **The second A/B: GERM U4c moved the three corners to exactly `1.0`**
/// (PR 7818, `a90a6e4d43`, the planar lane reading `cross`). Before it the
/// boolean placed a straight edge's crossing of a plane face by
/// interpolating between the edge's ends, which put the boss's three
/// corners at `z = 1.0_f64.next_down()`. Since it, the crossing is the
/// carrier's own root from `cross`, the line evaluated there, and the
/// corners read `z = 1.0`; `x` and `y` are bit-for-bit as before, and so is
/// every other line of `boss_union.step` but those three
/// `CARTESIAN_POINT`s (`#40`, `#42`, `#51`), regenerated in the same
/// change. `1.0` is exact, not a rounding the other way: each corner's
/// edge is a ruling of the boss's wall, a `LINE` along `(0, 0, 1)` exactly,
/// and the plate's top is the plane `z = 1` exactly, so their crossing has
/// `z = 1` exactly, a representable number, which is now what the vertex
/// carries. The 1-ULP gap below is gone, and the vertex lies on the plane
/// it bounds bitwise, as the row's name says.
///
/// **If this value ever moves, do NOT update the number.** Pinning
/// `1.0` means the row goes red the day the boolean's
/// crossing arithmetic changes — which is the point, not a
/// maintenance cost. A red here is a FACT TO SURFACE (the boolean now
/// places this vertex somewhere else, deliberately or not), never a
/// stale fixture to regenerate. Read the A/B above before touching it:
/// the last time this value moved, it moved because a re-description
/// pass was rebuilding geometry.
///
/// No issue is filed against the boolean for the 1-ULP gap, on a test
/// applied rather than a judgement asserted: a gap inside ε is only
/// actionable if some site assumes BITWISE membership of a vertex in a
/// surface, and a search of the kernel finds none — the bitwise
/// comparisons that exist are curve-to-curve
/// (`step_import::on_built::bitwise_twin`) and vertex-to-vertex
/// (the boolean zip's coincidence requirement). This row is the
/// record.
#[test]
fn boss_union_seam_vertices_are_exactly_on_the_plate_top() {
    let body = common::boss_union();
    // (2) first: the chart cannot express any z but the plane's own.
    let tops: Vec<_> = body
        .described_surfaces()
        .filter_map(|(k, s)| match s {
            geom::Surface::Plane { frame }
                if frame.origin().z == 1.0 && frame.axis().z.abs() == 1.0 =>
            {
                let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
                Some((k, origin, normal, u_ref))
            }
            _ => None,
        })
        .collect();
    assert!(!tops.is_empty(), "the plate's top plane is in the arena");
    for (_, origin, normal, u_ref) in &tops {
        let v_ref = normal.cross(*u_ref);
        assert_eq!(
            (u_ref.z, v_ref.z),
            (0.0, 0.0),
            "an axis-aligned plane's in-chart axes have no z, so S(u, v).z is exactly \
             origin.z for every (u, v) — the value is forced, not rounded to"
        );
        assert_eq!(origin.z, 1.0, "and that z is the plate's top");
    }
    // (1): the three boss corners, at the plate's top, exactly on it.
    let corners = [
        (2.5_f64, 2.0_f64),
        (1.75, 2.433_012_701_892_219),
        (1.749_999_999_999_999_8, 1.566_987_298_107_780_8),
    ];
    let mut found = 0;
    for (_, p) in body.points() {
        for (cx, cy) in corners {
            if p.x == cx && p.y == cy && (p.z - 1.0).abs() < 0.5 {
                assert_eq!(
                    p.z, 1.0,
                    "a boss corner vertex carries what the BOOLEAN's crossing \
                     arithmetic produced from the strut's minted carrier: since GERM \
                     U4c the vertical ruling's own root on the plate's top, exactly \
                     1.0, the value the committed fixture carries (see the doc \
                     comment's second A/B). Any other value means the boolean now \
                     places this vertex elsewhere, and \
                     `committed_fixtures_are_byte_golden` will be red beside this row"
                );
                found += 1;
            }
        }
    }
    assert_eq!(found, 3, "all three boss corners cross the plate's top");
}

/// The `ELLIPSE` entities of `text`, each with its placement resolved
/// through `AXIS2_PLACEMENT_3D` to its `CARTESIAN_POINT` and two
/// `DIRECTION`s, one line each, entity numbers dropped.
fn ellipses_resolved(text: &str) -> Vec<String> {
    let entity: std::collections::HashMap<&str, &str> = text
        .lines()
        .filter_map(|l| l.strip_prefix('#')?.split_once(" = "))
        .collect();
    let args = |body: &str| -> Vec<String> {
        let inner = &body[body.find('(').unwrap() + 1..body.rfind(')').unwrap()];
        inner.split(", ").map(str::to_owned).collect()
    };
    let at = |r: &str| entity[r.trim_start_matches('#')];
    entity
        .values()
        .filter(|b| b.starts_with("ELLIPSE("))
        .map(|b| {
            let e = args(b);
            let p = args(at(&e[1]));
            format!(
                "ELLIPSE {} {} at {} axis {} ref {}",
                e[2],
                e[3].trim_end_matches(';'),
                at(&p[1]),
                at(&p[2]),
                at(&p[3])
            )
        })
        .collect()
}

/// **An ellipse held on its arc is written about its derived centre**:
/// the corpus cone cut by a tilted plane, whose wall's section
/// `plane_cone_section` mints on its arc (its stored point an
/// [`geom::CurveDatum::Anchor`]). STEP's `ELLIPSE` is placed at a
/// centre, so the writer states it about the centre derived from that
/// anchor (crate docs, the entity table). The resolved entities are
/// pinned as written. A section held on its arc is not re-seamed
/// ([`geom::Ellipse::seamed_across`]), so the first semi-axis written is
/// along its principal direction as minted (the major here), and `ref`
/// is that direction; a section
/// half turned would write `ref` negated, the same ellipse, and one
/// seamed a quarter turn on its semi-axes in the other order.
#[test]
fn a_tilted_cut_of_the_cone_writes_its_arc_held_ellipses_about_their_derived_centres() {
    use geom_core::{Point3, Vec3};
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 0.4, 0.0),
        Vec3::new(0.3, 1.0, 0.2),
        Tol::witness(),
    );
    let cut = topo::split(&common::at_rest(&common::cone()), &plane, Tol::witness())
        .expect("the corpus cone splits on a tilted plane through its wall");
    let mut written = Vec::new();
    for (side, part) in [("above", &cut.above), ("below", &cut.below)] {
        let body = part.body().unwrap_or_else(|| panic!("{side}: material"));
        let anchored = body
            .edges()
            .filter_map(|(_, e)| body.get_curve_geom(e.curve)?.certified())
            .filter(|c| matches!(c.carrier(), geom::Curve3::Ellipse(_)))
            .filter(|c| match c.carrier().data() {
                geom::CurveData::Analytic(data) => data
                    .into_iter()
                    .any(|(d, _)| matches!(d, geom::CurveDatum::Anchor)),
                _ => false,
            })
            .count();
        assert_eq!(anchored, 1, "{side}: one section ellipse, held on its arc");
        let text = step_string(
            body,
            &StepOptions {
                product_name: side.to_owned(),
                uncertainty_m: Some(1e-9),
                ..StepOptions::default()
            },
            Tol::witness(),
        )
        .expect("the side exports");
        written.extend(ellipses_resolved(&text));
    }
    let placed = |sign: &str| {
        format!(
            "ELLIPSE 0.7331135043265272 0.6432675209026767 at CARTESIAN_POINT('', \
             (0.2068965517241378, 0.3103448275862071, 0.1379310344827585)); axis \
             DIRECTION('', ({sign}0.28221626051507914, {sign}0.9407208683835973, \
             {sign}0.18814417367671946)); ref DIRECTION('', (-0.782727075428324, \
             0.33918173268560703, -0.5218180502855494));"
        )
    };
    assert_eq!(
        written,
        [placed(""), placed("-")],
        "each side's section ellipse, about its derived centre"
    );
}
