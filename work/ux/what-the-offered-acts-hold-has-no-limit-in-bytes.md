---
id: what-the-offered-acts-hold-has-no-limit-in-bytes
kind: issue
title: What the offered acts hold has no limit in bytes
status: open
opened: 2026-12-25
priority: P3
---


Found while building PR 11044 (2026-12-25), on its head 8bdb46c8b9, and read off
the code: no window was measured short of memory.

The session holds on to what the trials of the offered acts used, all of it,
until another state lands (`DocSession::trying`,
`crates/viewer/src/session.rs:648`; `KeptResults::trying`,
`crates/editor-core/src/eval/resident.rs`). So any act that a window offers is
pressed for nothing, however many stand. The number of versions held is then the
number of offers that work out a node anew, and nothing weighs them. One more
version of a slow cut weighed up to 96 MB when PR 10917 measured it, so ten
offers that each move what such a cut reads would hold about 1 GB between two
landings.

The document's own runs are bounded by a number (three states, and one version
more of each node), and a placement draft holds only its own until the next is
judged. The offers are the one part that grows with the document's findings.

**What would raise it**: a document where the window tries many acts over a node
of that weight. Bodies that nothing uses are not such a case: each adds itself
to the product, and the app's row with eight of them works out a few light nodes
each.

**What a repair has to keep**: the act that is pressed is served from its trial.
A limit that lets go of some offers' results makes those presses work them out
again, which is what they did before PR 11044, and must take nothing from a
state of the document or from a draft.

## Read 2026-12-26 (nothing run)

Still so, and stated as the store's contract: the module doc of
`crates/editor-core/src/eval/kept.rs` says "Whoever runs trials bounds them:
this store does not". A `Stay` holds a set of what its trials used (`tried`),
and goes as a whole. `DocSession` keeps one such handle for all offers
(`trying`), replaced in `let_go_of_trials` when another document's run first
lands. So letting go of one offer's results, and not of all, needs a handle
(`KeptResults::trying`) for each offer: the store already takes many.
