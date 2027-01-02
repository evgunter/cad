//! M4 PR 4 spec D7: the golden-digest family gains RESOLUTION — same
//! recipe + same verdicts ⇒ byte-identical `ResolveError`/`Diagnosis`
//! output over the diagnosis corpus (deliberately-broken documents).
//! The pinned digest must hold at every CI ε row (the corpus is
//! margin-fat by construction; nothing in it is band-edge at 1e-6 …
//! 1e-12), and the corpus derives every probe from evaluation output
//! and ambient `Tol::witness().get()` only — no hard-coded ε anywhere.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use fixture::pr4::diagnosis_corpus;

/// FNV-1a 64 over the labeled Debug encodings (the same digest idiom
/// as the PR 3 name-table golden — arena keys inside tombstones are
/// included DELIBERATELY: same recipe + verdicts ⇒ same kill history
/// ⇒ same keys; a drift here is a replay-identity break).
fn digest(rows: &[(&'static str, editor_core::Resolution)]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |s: &str| {
        for b in s.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x1000_0000_01b3);
        }
    };
    for (label, res) in rows {
        feed(label);
        feed(&format!("={res:?};"));
    }
    h
}

/// The pinned diagnosis-corpus digest (update ONLY on a ratified
/// resolution-semantics change — this is the replay-identity family's
/// resolution member).
///
/// What the pin holds: flip-vanish → PredicateFlip on the cutting
/// slab's wall, which slid from inside `a` to outside; cascade → Cascade;
/// structural-param → IndexCount (the row's index's count shrinks);
/// node-gone; ambiguous. It moves
/// with every spelling the diagnosed names carry (node and profile step
/// ids, `Borders` on the ambiguous row's piece, `Ends` on the probed rim
/// pieces) as well as with a row's diagnosis; a move that keeps every
/// row's shape is a spelling change.
///
/// **Re-pinned for INTENT-LITERALS PR C** (a slot holds a variable):
/// every node is minted from slots that hold variable ids, a typed
/// value's variable drawn from what it holds, so every node id moved
/// and with it every row this hashes. No outcome or point moved:
/// `m10_p_fence::the_corpus_geometry_is_bit_identical_with_ids_masked`
/// held untouched across the change.
///
/// **Re-pinned for FORK-DM4**: the fixtures' pair booleans are unions and
/// subtracts, whose names carry the read an entity came in through and
/// whose ids re-minted. Every row keeps its shape (`PredicateFlip`,
/// `Cascade`, `StructuralParam`, `NodeGone`, `Ambiguous`): a spelling
/// change.
///
/// **Re-pinned for INTENT stage 3 D** (Transform retires into a
/// placement): the fixtures' profiles read no frame node and their
/// extrudes carry no side, and the cutting slab that was a `Transform`
/// of its block is that block placed against `a` by a slid `Place`
/// (its probe edits the placement's Slide X value where it edited the
/// transform's translation), so every node id moved and every diagnosed
/// name's spelling with it. Every row keeps its shape (`PredicateFlip`,
/// `Cascade`, `StructuralParam`, `NodeGone`, `Ambiguous`): a spelling
/// change.
///
/// **Re-pinned for D′1** (a placement names its target space): each
/// construction defines its space beside its body, so every id drawn
/// after one, and every diagnosed name's spelling, moved. Every row
/// keeps its shape: a spelling change.
///
/// **Re-pinned for D′2** (a value names no mate, a mate reads only
/// geometry): the slab's bundle is spelled in the new vocabulary and
/// the content key's `VERSION` moved, so every mint id's digest moved
/// with it. Every row's Debug spelling, ordinals included, is main's
/// with the mint digests masked: a spelling change.
///
/// **Re-pinned for D′3** (a copy carries its source's names): the
/// slab's copy names its faces as its block does, with no `Placed`
/// qualifier, so the names the cut diagnoses are spelled anew. Every
/// row keeps its shape (`PredicateFlip`, `Cascade`, `StructuralParam`,
/// `NodeGone`, `Ambiguous`): a spelling change.
///
/// **Re-pinned for the merge over ATREST stage 4 I** (PR 5637): the
/// slab's mate writes no class and the content key's `VERSION` moved
/// to 21, so every mint id's digest moved with it: a spelling change.
///
/// **Re-pinned for a pair boolean's walls** (a `Borders` wall cites its
/// parent as the boolean's own table names it, the `From` it came in
/// through): the ambiguous row's piece's wall moved from the tool's bare
/// face name to that `From`. Every row keeps its shape: a spelling
/// change. Re-measured with both merged.
///
/// **Re-pinned for sources** (VARIABLES VR4): a placement mints the
/// source it reads its body through, one more variable per placement,
/// so every mint id after it moved: a spelling change.
///
/// **Re-pinned for the first turn** (N5: a flip is the first choice two
/// runs take differently along one recorded path): the flip-vanish row's
/// union parts where its box queries hand on other candidates, before
/// any choice turns, so it records no flip and answers by its group
/// size, `PredicateFlip` → `GroupResized`: a change of diagnosis. Every
/// other row keeps its shape.
///
/// **Re-pinned for the parting rung** (N5: a node whose runs part
/// because a query handed on different candidates names where): the
/// flip-vanish row now names the union's glue-pair query
/// (`bool_glue_pairs`) at step 0,
/// `GroupResized` → `Parted`: a change of diagnosis. Every other row
/// keeps its shape.
///
/// **Re-pinned for a subtract's tool list** (DM4: the tool is a
/// `Bodies`): a subtract's mint preimage spells its tool as a list, so
/// every id minted at or after a subtract moved. Every row keeps its
/// shape: a spelling change.
///
/// **Re-pinned for a mate's sense** (a plane, axis or direction mate
/// holds its `sensed`): the slid slab's placement spells its rest as an
/// opposed plane mate, so the placement's mint preimage moved and every
/// id minted at or after it. Every row keeps its shape: a spelling
/// change.
///
/// **Re-pinned for a cut that passes on its body's names** (N1): the
/// ambiguous row's fragment borders a wall of the plate, which the cut
/// spelled `From { read, of }` and now spells as the plate does. No other
/// row holds a name of a cut, and every row keeps its shape: a spelling
/// change.
///
/// **Re-pinned for a Boolean's searches naming what stands** (a pair read
/// clear leaves nothing on a node's record): the flip-vanish row's union
/// parts at the edge that meets a face in one run alone
/// (`bool_reduce_edge_faces`), and no longer at the first box query that
/// handed on another candidate. Every row keeps its shape.
///
/// **Re-pinned for a search of two trees** (a Boolean's search for face
/// pairs asks both operands' trees at once, and marks that it ran once;
/// it marked once for each face of the first operand that it admits): the
/// flip-vanish row's union parts at the same candidate of the same query,
/// edge 8 against face 3, standing in the old run and clear in the new,
/// and `step`, which counts the choices and their marks before it, is 12
/// and was 21: the glue door's and the point touches' six marks each are
/// one each, and the section door's search, which no face entered, marks
/// that it ran. The entries about the parting are the same in both runs.
/// Nothing else in a row moved: with `step` put back the digest is the
/// one before.
///
/// **Re-pinned for `start` and for the entries of a profile's list**
/// (`LoopEntry`): a chain's first step is stored under a name of its own,
/// and a loop as drawn. Both are in the preimage a profile's ids are
/// minted from, so every id minted after it moved: a spelling change.
///
/// **Re-pinned for an offer that is read through later operations**
/// (`names::shared_lines::rows_sharing`): the cascade row's refusal offered
/// nothing, since the pattern after the cut wraps the edge's name, and now
/// offers the edge that is there. Nothing else in a row moved: with that one
/// offer taken out the digest is the one before.
///
/// RE-PINNED when a cap's name came to say its region (`Cap(end,
/// region)`): with the region left out of the names and of the mint's
/// preimage, this gives the value it held before, at every ε row, so
/// nothing else moved.
const DIAGNOSIS_DIGEST: u64 = 0xa0dd_7976_cf5c_bdc7;

#[test]
fn diagnosis_corpus_is_golden() {
    let rows = diagnosis_corpus::<f64>();
    // Each row's shape, so a drift says whether a row changed its
    // diagnosis or only its spelling.
    for ((label, res), shape) in rows.iter().zip([
        "diagnosis: Parted",
        "diagnosis: Cascade",
        "diagnosis: IndexCount",
        "error: NodeGone",
        "error: Ambiguous",
    ]) {
        assert!(
            format!("{res:?}").contains(shape),
            "{label}: not {shape}: {res:?}"
        );
    }
    assert_eq!(
        digest(&rows),
        DIAGNOSIS_DIGEST,
        "diagnosis digest drifted: got {:#018x}\nrows: {rows:#?}",
        digest(&rows)
    );
}

#[test]
fn diagnosis_output_is_deterministic_across_runs() {
    // Byte-identical Debug output, run to run, in one process (the
    // cross-process pin is the golden above; the cross-ε pin is the
    // CI matrix running this whole file at every row).
    let a = format!("{:?}", diagnosis_corpus::<f64>());
    let b = format!("{:?}", diagnosis_corpus::<f64>());
    assert_eq!(a, b);
}
