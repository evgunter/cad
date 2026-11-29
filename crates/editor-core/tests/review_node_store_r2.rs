//! **Reviewer rows for the drive's node store** (PR 7850, second
//! reader): the dial differential on drives the unit's own row does not
//! cover (a family, a `⊔` door with a reader, a refusing node), at more
//! than one thread count.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{MemoDial, ProfileDoc};
use geom_core::Tol;

fn driven(doc: &ProfileDoc, config: &DriveConfig, threads: usize, tol: Tol) -> ParamBoxVerdict {
    let run = || {
        drive(
            doc,
            &analyzed_box(doc, &AnalysisPolicy::default()),
            config,
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the document drives")
    };
    if threads == 0 {
        return run();
    }
    rayon::ThreadPoolBuilder::new()
        .num_threads(threads)
        .build()
        .expect("a pool")
        .install(run)
}

fn same_at_every_dial(label: &str, doc: &ProfileDoc, max_leaves: usize, tol: Tol) {
    let config = |parallel, memo| DriveConfig {
        max_leaves,
        parallel,
        memo,
        ..DriveConfig::default()
    };
    let reference = driven(doc, &config(false, MemoDial::Off), 0, tol);
    let leaves = reference.certified().len() + reference.refused().len();
    let mut served = 0;
    for memo in [MemoDial::Off, MemoDial::Table, MemoDial::Nodes] {
        for (parallel, threads) in [(false, 0), (true, 2), (true, 3), (true, 8)] {
            let other = driven(doc, &config(parallel, memo), threads, tol);
            let what = format!("{label}: {memo:?}, parallel {parallel} on {threads}");
            assert_eq!(reference.serialize(), other.serialize(), "{what}");
            assert_eq!(reference.certified(), other.certified(), "{what}");
            assert_eq!(reference.refused(), other.refused(), "{what}");
            assert_eq!(reference.decisions(), other.decisions(), "{what}");
            assert_eq!(reference.receipt(), other.receipt(), "{what}");
            served = served.max(other.node_store().entries);
        }
    }
    eprintln!("{label}: {leaves} leaves, {served} entries");
    assert!(leaves > 1, "{label}: more than one leaf ({leaves})");
    assert!(served > 0, "{label}: the store held results");
}

/// A family: the plate with a row of three copies of its first hole.
#[test]
fn r2_a_family_drives_the_same_at_every_dial() {
    let tol = Tol::witness();
    let p = crate::m10_7_plate::plate_with_holes(5.0e-5, 1.0e-5, tol);
    let (doc, _k, _row) = crate::fixture::row(
        p.doc,
        p.holes[0],
        ("k", 3),
        editor_core::TargetAxis::Y,
        5.0e-3,
    );
    same_at_every_dial("family", &doc, 8, tol);
}

/// A refusing node: the planted notch, whose box straddles the branch
/// change.
#[test]
fn r2_a_refusing_drive_is_the_same_at_every_dial() {
    let doc = crate::m10_3_driver_interval::notch(-0.25, 0.3);
    same_at_every_dial("refusing", &doc, 16, Tol::witness());
}

/// A `⊔` door and a reader of its census, the tolerance wide enough
/// that the drive splits.
#[test]
fn r2_a_door_and_its_reader_drive_the_same_at_every_dial() {
    let tol = Tol::witness();
    let doc = door_and_reader(0.3);
    same_at_every_dial("door", &doc, 8, tol);
}

fn door_and_reader(w: f64) -> ProfileDoc {
    use editor_core::{
        Bodies, Dimension, Distribution, DocEdit, Formula, FreeVar, Node, UnitSym, VarName,
    };
    let doc = ProfileDoc::empty_derived("r2-node-store-census-reader", Tol::witness());
    let doc = crate::fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("h"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.5,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform { lo: -w, hi: w }),
            }),
        },
    )
    .0;
    let (doc, a) = crate::blocks::block(doc, (0.0, 2.0), (0.0, 2.0), 1.0);
    let (doc, b) = crate::blocks::block_on(doc, a, (0.5, 1.5), (0.5, 1.5), 1.0, 1.0);
    let (doc, door) = crate::fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![a.into(), b.into()]),
        },
    );
    let (doc, profile) = crate::fixture::insert(
        doc,
        Node::Profile(crate::fixture::desc(vec![vec![
            (0.25, 0.25),
            (0.75, 0.25),
            (0.75, 0.75),
            (0.25, 0.75),
        ]])),
    );
    let (doc, tool) = crate::fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: Formula::named(VarName::from_static("h"), Dimension::Length),
        },
    );
    let (doc, tool) = crate::fixture::slid(doc, a, tool, [0.0, 0.0, -0.25]);
    let (doc, _cut) = crate::fixture::insert(
        doc,
        Node::Subtract {
            from: door.into(),
            tool: tool.into(),
        },
    );
    doc
}

/// **A stress of the real schedule** (not a row: `#[ignore]`): the
/// two-band plate driven in parallel many times on a pool wider than
/// the frontier, to meet `Duplicate::check` on an entry published while
/// the duplicate ran, with no dial forcing it.
#[test]
#[ignore = "a reviewer's stress, run by hand"]
fn r2_stress_parallel_duplicates_on_the_two_band_plate() {
    let tol = Tol::witness();
    let band = || editor_core::Distribution::Band { lo: -0.12, hi: 0.12 };
    let (doc, _, _) = crate::m10_4_stackup_interval::plate(Some(band()), Some(band()));
    let config = DriveConfig {
        max_leaves: 16,
        parallel: true,
        memo: MemoDial::Nodes,
        ..DriveConfig::default()
    };
    let reference = driven(&doc, &config, 8, tol).serialize();
    for round in 0..150 {
        let other = driven(&doc, &config, 2 + round % 7, tol);
        assert_eq!(reference, other.serialize(), "round {round}");
    }
}

/// **What a drive's store costs in memory** (not a row: `#[ignore]`,
/// run once per dial in a process of its own): `R2_DIAL` picks the
/// dial, `R2_DOC` the document, `R2_LEAVES` the budget; prints the
/// leaves, the entries held and the process's peak resident set.
#[test]
#[ignore = "a reviewer's measurement, run by hand"]
fn r2_measure_peak_memory_of_a_drive() {
    let tol = Tol::witness();
    let memo = match std::env::var("R2_DIAL").as_deref() {
        Ok("off") => MemoDial::Off,
        Ok("table") => MemoDial::Table,
        _ => MemoDial::Nodes,
    };
    let doc = match std::env::var("R2_DOC").as_deref() {
        Ok("bracket") => crate::m10_7_r2_probes_interval::bracket(1.0e3 * tol.eps(), tol).0,
        Ok("notch") => crate::m10_3_driver_interval::notch(-0.25, 0.3),
        _ => {
            let band = || editor_core::Distribution::Band { lo: -0.12, hi: 0.12 };
            crate::m10_4_stackup_interval::plate(Some(band()), Some(band())).0
        }
    };
    let max_leaves = std::env::var("R2_LEAVES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(256);
    let config = DriveConfig {
        max_leaves,
        parallel: false,
        memo,
        ..DriveConfig::default()
    };
    let started = std::time::Instant::now();
    let v = driven(&doc, &config, 0, tol);
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak = status
        .lines()
        .find(|l| l.starts_with("VmHWM"))
        .unwrap_or("VmHWM unknown");
    eprintln!(
        "R2 {memo:?}: leaves {} entries {} refusals {} wall {:.1}s {peak}",
        v.certified().len() + v.refused().len(),
        v.node_store().entries,
        v.node_store().refusals,
        started.elapsed().as_secs_f64()
    );
}
