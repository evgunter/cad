# A held value names the world it came from (DI1–DI5)

An id, a memo entry, an evaluation, a file and a gesture are each held
past the moment they were made. This page has one rule, applied to each:
**a held value says which world it belongs to, and its reader asks**. A
value that cannot say so misbehaves silently when it is used somewhere
else.

DESIGN states the rules themselves (`[assemblies.pins]`,
`[assemblies.pairing]`, `[assemblies.saving]`); this is how they are
kept.

## DI1 — A node id names one authored node, wherever it is minted

A `RecipeNodeId` is a digest of the document's mint chain, and an insert
digests the chain with the node as authored, its inputs' ids included.
So any document whose mint log holds an id holds the same insert after
the same minting edits, whatever branch of history, file or session it
came from. A different insert mints a different id, and repeating the
identical insert after an undo mints the same one.

**So every holder keeps the bare id and asks the document in hand.** An
id the mint log does not hold is foreign; one it holds that is not live
is deleted; a live one is the node (`Doc::has_minted`, `Doc::node`). The
position in history is no part of the question:

- undoing past the mint drops a pick, redoing restores it, and a sibling
  branch's different insert leaves it foreign, each because of what the
  document holds;
- replacing the document (`Open`, `NewDocument`) clears every holder,
  tools included, since a pick is session state about the document that
  went.

A live node whose geometry changed under a held name is another
question, which `Standing` answers.



## DI2 — The memo is a function of the document; the store is the session's

The memo's claim is "same key, same value", and an instance's key holds
its pin, which *is* the content of its part. So a reused instance is
never checked against the store: an evaluation with a prior may serve a
part whose file has since gone, and is right to, where one without a
prior refuses `NotHeld` because it lacks an input. Checking the store on
reuse would make `evaluate` depend on the file system (against DESIGN
D9).

- **Only an evaluation that crosses to the store refuses a pin the store
  does not hold** (ASSEMBLY A4).
- **The session owns the reading of the store**, and holds it as one
  value: the head of each document it references, and whether each pin
  is held. A reference's standing and the offer to accept a newer
  version are read off it. When it is read again is
  `crates/viewer/src/parts.rs`'s list, `SessionOp::Reevaluate` among it.
- **Save writes back any version the store lacks**, from the parts the
  evaluation holds (`Evaluation::held_version`).

## DI3 — An evaluation carries its document's identity

`evaluate` stamps the `DocumentId`, and every door that takes a document
and an evaluation refuses a mismatch (`crates/editor-core/ASSEMBLY.md`
A2a is the one list of them). A prior of another document is dropped
whole and recorded (`Evaluation::prior_refused`), never mined for hits
that happen to match.

The version is not stamped, because within one document the per-node
keys already decide reuse.

## DI4 — Saving at a path never forks identity

Identity is the document's, not the file's, and a directory holding one
id under two names cannot resolve either. So there are two acts:

- **Save at a path** keeps the id, and refuses where the directory
  already holds it under another name, before anything is written.
- **Save as a new document** forks: the same content under a fresh id,
  with the resolver moved to its directory. The session's history is
  re-identified in the same step, so no undo returns to the original's
  identity. References to the old id do not follow, which is what a fork
  means.

Both are `crates/pncad/src/workspace.rs`'s.

## DI5 — A free-move frame belongs to the picture it was drawn for

A **picture** is a shown space other than the world, or a **free
profile**, one drawn on no frame, which stands in no space until a
construction lifts it. Free-moving repositions one picture and changes
no geometry, and releasing it writes nothing to the document.

The frame is a held value, so it is keyed by its space or its profile
node, and dropped when that key stops naming a picture
(`DisplayState::prune`). The world does not move: the others are
measured against it. A move that would carry a picture out of the
session box is refused (Ev, PR 7793), so the run's rounding argument
holds wherever a picture stands.

- **Keeping a relation means stating it.** No edit reads a display
  frame, and no gesture writes one into the model.
- **A layout may be saved as display metadata** (Ev, PR 5312), outside
  the canonical bytes: never hashed into a pin or read by evaluation. A
  saved space frame carries a witness, because a space's id can be
  minted again for a different space after an undo. A profile's needs
  none (DI1).
