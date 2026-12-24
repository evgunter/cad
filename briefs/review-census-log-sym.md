# Review: a union's counting is in every reader's symbolic record (`ux/census-log-sym`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/census-log.md` and the row `work/borders/a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first.md` whole. The PR and its head are in your prompt. It follows PR 10762, which did the same for the plain log; the report on that one is `reviews/10762.md`, if you want what was tried there.

**What it is for.** A node's result is to be kept beyond the run that made it, and handed to whoever has an equal key. That is right only if everything that is on the result, its symbolic record with it, follows from what the node reads and from nothing else: not from who asked first, the threads, or an earlier run. This PR closes the last known hole, and takes away the exclusion that a drive's store had because of it.

**Where to look.** `crates/geom-core/src/k_stats.rs` (`serve_or_derive`, `Replayable`), `sym.rs` and `sym/mint.rs` (`rest_on`, `MintScope::owed`), `crates/topo/src/finish.rs` (`Replay::gate`, `AtRestPolicy::leaf_door_closed`), `over_base.rs`, `props.rs`, and `crates/editor-core/src/product.rs` (`Census`, `KeptGather`), `eval/store.rs`, `eval/carry.rs`.

## Claims to try to break

The seven of the PR's body, and with them:

1. **On its claim 3, the wait.** A leaf can wait on a gate that another leaf is running. The lane checked by reading alone that a gate starts no parallel work. Read it yourself, down to the last callee, with the `parallel` paths and the `probe` feature in mind; then try it: a drive on a pool of two and of one, readers of one union in many leaves at once, a gate that panics while others wait, a cancel while others wait, and a worker that steals another leaf while it waits. A `OnceLock` that is initialised again from inside its own initialiser hangs or panics: can any path do that? PR 10701, which lands first, runs a node's steps on hired threads with pools of their own: say whether the argument still stands there (`ux/as-it-settles-schedule`, `eval/crew.rs`).
2. **On its claim 6, the gate counted twice.** A reader that also takes the union counts the gate's decisions twice. Say which the README and DESIGN ask for, if either does; whether anything reads those counts and would now say something else to a person or in a report; and which of the two you would have.
3. **The mint's names don't follow who asked.** Two unions in one document, one union in two documents, one in a part that two instances hold, the same content at two nodes: no two of them share a name that they should not, and no name depends on the order.
4. **What is served equals what is built, also after a refusal**, a leaf that was cut, a retry with another table, and a store of another work allowance.
5. **The time.** 10.9 s to 6.0 s on one thread for a drive that builds three results fewer: find out where that comes from, and whether the comparison is like for like.
6. **Nothing grew that is kept.** A record is now held with each counting and each gate. What does a large document hold more, and is it ever let go?

## What I would like your judgement on

- Whether `serve_or_derive` is a door that the next kept result will go through by itself, or one that somebody must know of. If the second, what would make it the first.
- Whether `with_a_piece_past_the_box`, a method made for one test, is worth having in the crate's test support.
