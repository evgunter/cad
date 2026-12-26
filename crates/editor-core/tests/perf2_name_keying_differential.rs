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
    ("die", 0x2eb60cc2906c71f9),
    ("corner_table", 0x12f0d4da911fb353),
    ("heat_sink", 0xcd2e9ce23289ed67),
    ("crossing_slots", 0x8803640e1a299bdf),
    ("nested_islands_105", 0x167c2c69aa690131),
    ("nested_islands_106_depth1", 0xc60eb02536b0a78d),
    ("nested_islands_106_depth2", 0x53d89505dcd6fed4),
    ("declared_tangency", 0xf3ffdd4b7020dcf3),
    ("kitchen_sink", 0x6cab903b7b6d0da7),
    ("cut_cylinder", 0xe1f652d45723076c),
    ("measured_web", 0x2d5cf8b92c34524c),
    ("boss_union", 0xd39646fc32f7fe08),
    ("die_fillet", 0x824430e5a8faf6e9),
    ("die_chamfer", 0x3cd61b40df553a9f),
    ("die_pips", 0x72ce637dcea7b12e),
    ("heat_sink_fins", 0x95d9436e389cb41d),
    ("die_tool", 0x2ffb7d726a482163),
    ("face_sketch", 0xb641ac541653fdb9),
    ("part_select", 0xd6bec2de01b0d21b),
    ("symmetric_plate", 0x9dffb4871cd0e2dc),
    ("loft_prism", 0x1bd5eb9c3a62910a),
    ("die_composed", 0xb4ad4612b07d3311),
    ("die_composed_tour", 0x61729c0ca4b60176),
    ("plate_param", 0xb8ce02400ae01976),
    ("kiss_carry", 0xd4d516776850a02c),
    ("tube_ring", 0x6eb48a3057405b29),
    ("tube_arc", 0xc272ec9541ba0d16),
    ("hollow_tube_elbow", 0x4e5d7a01e78df6c2),
    ("hollow_tube_ring", 0x87cbd2268ca1e98b),
    ("reshaped_rod", 0x7ccb7d72c9fa7d9e),
    ("pin_in_bore", 0x5014f2224420e954),
    ("axis_projection", 0xe8b049cebf8458bc),
    ("blocks_on_one_floor", 0x0bc84acd5a71b227),
    ("revolves_on_one_axis", 0x386b3a96bc027a95),
    ("path_sweeps", 0x31f330cb943849a9),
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
