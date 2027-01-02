//! **The naming differential**: per corpus document, every node's name
//! table read in BOTH directions, and ONE digest of the document's
//! persisted text — the pair a change to how names are KEYED must not
//! move.
//!
//! # What it covers that the neighbours do not
//!
//! `lib_g16_corpus_name_digests` digests the FORWARD table (name → entry)
//! of every registered document, which is the surface an emitter change
//! moves. It says nothing about the REVERSE direction (entity → name),
//! and the reverse map is what hit-testing reads, so a change that
//! re-keys the table can leave every forward row intact and still hand
//! back, for an entity, a name that does not denote it. This file reads
//! every entity of every forward row back through the reverse map and
//! asks that the name it gets denotes that entity.
//!
//! The digest is the other half of the same claim. A
//! [`editor_core::names::StableName`] is PERSISTED — declarations and the
//! appearance store carry names into the saved text, structurally — so a
//! representation change is observable on disk as well as in memory. The
//! row saves every registered document, pins the text's digest, and
//! reloads and re-saves it to assert the file round-trips to the same
//! bytes.
//!
//! ε is the ONE line excluded from the persisted digest, for the reason
//! `pncad::tests::plate_param_authors_facade_only_and_its_saved_text_is_pinned`
//! states: CI's eps rows sweep the ambient tolerance by design, so the
//! `"epsilon":` line legitimately varies per run while every other byte
//! must not.
//!
//! # What it does NOT pin
//!
//! Cost. The keying this row was written to hold still was changed so
//! that the naming table stops paying descent depth, and what is left
//! is Θ(names emitted) at roughly 0.7 µs per named entity — short of
//! the share the change was aimed at, and tracked as
//! `naming-a-boolean-chain-is-theta-names-per-step` with the three
//! leads that would close it. This file is the correctness half: it
//! says the names did not move, and says nothing about what they cost.
//!
//! # When one moves
//!
//! The text digest is a golden in the ordinary sense
//! (`docs/prompts/implementer-discipline.md` §3): the question is
//! whether the NEW text is right, never how to get the old number back.
//! A document added to or removed from the registry moves its own row
//! and no other.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::persist;
use editor_core::test_support::sans_epsilon;
use geom_core::Tol;

use crate::corpus;

/// Every node's table read both ways: each entity of each forward row,
/// handed to [`editor_core::names::NameTable::name_of`], answers a name
/// whose forward row holds that entity. Returns the rows that do not.
fn reverse_misreads(ev: &editor_core::Evaluation<f64>) -> Vec<String> {
    let mut wrong = Vec::new();
    for id in &ev.order {
        for t in crate::fixture::tables(ev, *id) {
            for (n, e) in t.iter() {
                let entities = match e {
                    editor_core::names::Entry::Unique(one) => vec![*one],
                    editor_core::names::Entry::Tied(many) => many.clone(),
                };
                for ent in entities {
                    let back = t.name_of(&ent);
                    let holds = back.and_then(|b| t.lookup(b)).is_some_and(|e| match e {
                        editor_core::names::Entry::Unique(one) => *one == ent,
                        editor_core::names::Entry::Tied(many) => many.contains(&ent),
                    });
                    if !holds {
                        wrong.push(format!("{n:?} names {ent:?}, which reads back as {back:?}"));
                    }
                }
            }
        }
    }
    wrong
}

/// `(document, persisted-text digest)`.
///
/// A row moves with its document's persisted text, and a row is added
/// with every document the registry gains. The PR that moves a row says which
/// documents moved and why.
/// [`every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`]
/// reads it.
// Main's for the nineteen documents that moved apart from `path_sweeps`,
// unjudged: `work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md`.
const PINNED: &[(&str, u64)] = &[
    ("die", 0xc6a385527909778f),
    ("corner_table", 0xa32e15b2ca0398fb),
    ("heat_sink", 0x436d01ca8da780d1),
    ("crossing_slots", 0x4290ba24c083d061),
    ("nested_islands_105", 0x9a6ed6b61b2faada),
    ("nested_islands_106_depth1", 0x809a5395177dbfd1),
    ("nested_islands_106_depth2", 0x45e3c69eb6516c04),
    ("declared_tangency", 0xc96e7ca9abf9306f),
    ("kitchen_sink", 0xb24a627a9beec589),
    ("cut_cylinder", 0xc7580252a3055005),
    ("measured_web", 0xb5f6be33b0ea456c),
    ("boss_union", 0x3712ef7611de1270),
    ("die_fillet", 0x8f3fe1f969c575dc),
    ("die_chamfer", 0x74d11f445def3cdc),
    ("die_pips", 0x1142ceaeea9bf311),
    ("heat_sink_fins", 0xef50d21c6d093c32),
    ("die_tool", 0xb390776a54530bfb),
    ("face_sketch", 0x9f022b29a8bfe9f5),
    ("part_select", 0x66efdfecb0d41ffd),
    ("symmetric_plate", 0xf4f18a9ca7dcb5d8),
    ("loft_prism", 0xac74c88aa787b7f4),
    ("die_composed", 0x18702ec46deddcf2),
    ("die_composed_tour", 0x663363fc28a55939),
    ("plate_param", 0xcd9a90a6df7e1e15),
    ("kiss_carry", 0x755cac99c6527513),
    ("tube_ring", 0x03867bbe79cf2a84),
    ("tube_arc", 0xcdfea7dc50e83443),
    ("hollow_tube_elbow", 0x786e99c0281f296b),
    ("hollow_tube_ring", 0x6a440ece2cb63056),
    ("reshaped_rod", 0x9feff6c644a233b3),
    ("pin_in_bore", 0x18e111cc320c64c9),
    ("axis_projection", 0x9596832c2ff23af0),
    ("blocks_on_one_floor", 0x8e3968ae3756945b),
    ("revolves_on_one_axis", 0x1a5c8881d37e02b7),
    ("path_sweeps", 0xb536190d2280318c),
];

#[test]
fn every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned() {
    let tol = Tol::witness();
    let got: Vec<(String, u64)> = corpus::documents()
        .iter()
        .map(|d| {
            let ev = corpus::eval::<f64>(&d.doc);
            let text =
                persist::save(&d.doc, tol).unwrap_or_else(|e| panic!("{} saves: {e:?}", d.name));
            // Save → load → save is the file's own fixed point: a
            // representation change that survives serialization but not
            // deserialization lands here rather than on a user's disk.
            let back =
                persist::load(&text, tol).unwrap_or_else(|e| panic!("{} reloads: {e:?}", d.name));
            let again =
                persist::save(&back, tol).unwrap_or_else(|e| panic!("{} re-saves: {e:?}", d.name));
            assert_eq!(
                text, again,
                "{} does not round-trip to the same bytes",
                d.name
            );
            let wrong = reverse_misreads(&ev);
            assert!(
                wrong.is_empty(),
                "{}: the reverse map hands back a name that does not denote the entity:\n{}",
                d.name,
                wrong.join("\n")
            );
            let mut h = crate::fixture::digest::Fnv::new();
            h.feed(sans_epsilon(&text).as_bytes());
            (d.name.to_owned(), h.finish())
        })
        .collect();
    let want: Vec<(String, u64)> = PINNED.iter().map(|(n, b)| ((*n).to_owned(), *b)).collect();
    let render = |v: &[(String, u64)]| {
        v.iter()
            .map(|(n, b)| format!("    (\"{n}\", 0x{b:016x}),"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert_eq!(
        got,
        want,
        "the corpus's persisted text moved. Decide whether the NEW text is \
         right; if it is, this is the fresh table:\n{}",
        render(&got)
    );
}
