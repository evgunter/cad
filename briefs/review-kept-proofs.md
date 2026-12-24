# Review: a coincidence is proved once (`ux/kept-proofs`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/kept-proofs.md`. The PR and its head are in your prompt.

**What it is for.** After any edit the viewer's coincidence door proved every row again, so the checks badge went back to pending for as long as all of the proofs take. Here each answer is kept with all that it was read off, and is given again only where every bit of that is equal now.

**A wrong reuse is a false verdict that nobody sees.** So is a cut that leaves out something a proof needs: it answers wrongly *the same way every time*, so a test that compares the kept answer with a fresh one on the same cut cannot find it. Spend most of your time on these two.

**Where to look.** `crates/editor-core/src/coincide/`: `cut.rs` (the document that a proof is handed), `kept.rs` (what is kept, compared and dropped), `ask.rs` (each row's questions), `whole.rs` (what is asked of the whole document), `replay.rs`, `edit.rs`. Then `crates/viewer/src/evalseam.rs` and `session.rs`, the section "A coincidence is proved once" in `crates/viewer/README.md`, and `crates/editor-core/tests/kept_proofs.rs`.

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **A proof on the cut says what a proof on the whole document says.** Compare with main's door, which has no cut, over the corpus and over documents of your own: patterns with a yield left out of the cut, spaces and placements, measures and driven values, parts, witnesses, a coincidence between copies of one body, a profile's pieces. What is left out of a cut (names, labels, metadata, appearance, the product, the mint's history) must reach no answer. An edit that a proof tries is applied *to the cut*, whose mint is empty: can what it mints meet an id that is there?
2. **An answer is given again only where a fresh door would give the same.** Look for what reaches a verdict and is in none of the cut, `Inputs` and `Ask`: a thread-local, a process-wide setting, the order that rows are asked in, what an earlier question left in the session that this one shares, the state of the resolver. A row answered first, last, alone, or beside a row that failed must be answered alike.
3. **Everything compared is compared whole.** `Doc::bit_eq`, and each hand-written `PartialEq`. Add a field to what they compare, or change one it holds: does something fail to compile or go red?
4. **What a finding *says* is said from the document of now**: names, labels, sizes, what the suggested edit is called, after a rename, a relabel, a deleted variable, an undo.
5. **The badge.** An edit that no coincidence reads never makes it say pending and never drops or adds a finding; one that a row reads settles that row again and leaves the others standing. Nothing from an older document is shown as this one's. Try edits made faster than the worker, an undo while it runs, and opening another document.
6. **What it costs.** The first proof against main's; an edit beside the rows; one that a row reads; and a landing with *nothing* to prove on a large document, which now makes cuts, resolves parts and compares. Hundreds of rows that share one large cone, too. Several runs each, with their spread.
7. **What is kept is bounded** as the README says, in memory and not only in nodes: how much do 100,000 of them hold for the largest document you can make? It must also let go when a document is closed.

## What I would like your judgement on

- Whether a person who next changes a proof can make it read something unrecorded without the compiler or a test stopping them. Try to be that person.
- Whether the three questions a row is asked, each with its own cut, are worth their code against one question on the larger cut.
