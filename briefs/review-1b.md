# Review: a node starts once what it reads has settled (`ux/as-it-settles-schedule`)

Read `briefs/review-common.md` first, then the lane's brief `briefs/as-it-settles.md`. The PR and its head are in your prompt. It follows PR 10479, which gave a run that stopped a type of its own.

**What it is for.** In the viewer, a result that takes milliseconds waits for a slow one beside it. Here a node starts as soon as all that it reads has its result, several nodes at once, and each is handed out as it settles. The viewer does not use it yet: that is the next PR. So the question here is whether the kernel's half is right, whoever calls it.

**Where to look.** `crates/editor-core/src/eval/crew.rs` (who runs which step, on which threads), `eval/mod.rs`, `results.rs`, `underway.rs`, `parts.rs`, `crates/geom-core/src/k_stats.rs`, the section "The schedule" in `crates/editor-core/README.md`, and the tests in `a_node_starts_once_what_it_reads_has_settled.rs`.

## Claims to try to break

Beside the ones in the PR's body. Say of each: held or broken, and how you tried.

1. **What finished first shows nowhere.** The results, their bits, the names, the records, the refusals and their order, the counters, the budget's numbers (`at`, `held`), and the memo left for the next run are the same on one thread and on many, and from run to run. Look for what is written while a node runs and is read by something that isn't its reader. Compare many runs over documents that fail, that run out of budget and that hold parts, and not only over ones that build.
2. **A step runs alike on any thread.** Look for whatever a step reads from its thread: thread-locals, the pool it is in, the size of its stack. A step that runs on a caller's 8 MB stack and overflows a hired thread's is a crash that no test at one thread finds. Try the deepest document you can make on both.
3. **The threads are bounded as the README says**, also when a step evaluates a part that evaluates a part, when several callers evaluate at once, and on a machine with 2 threads and with 32. Count them; don't derive them. Say what an idle process keeps after its largest run, and whether that can grow.
4. **No run hangs**, and none leaves a thread behind: a cancel at any moment, a step that panics, two that panic, a system that starts no more threads, a caller that is itself a worker of a rayon pool, and `evaluate` called from inside a step.
5. **It costs nothing where it gains nothing.** Hundreds of cheap nodes; one long node alone; one thread. Compare with main on the same machine, and give the spread of your runs and not one number.
6. **A node that is stopped, owed, or was not asked for is refused, and each says which.** No door panics on one, and none reads one as absent or as failed.
7. **What a caller is handed as nodes settle** is each node once, never before what it reads, and never one that the finished run then says differently.

## What I would like your judgement on

- Whether the crew is the simplest thing that does this. If something in std or rayon would do most of it, say which, and what it would lose.
- Whether a person who next changes a node's evaluation can tell, from the code alone, what it must not do now that it can run beside others.

The tests that hold the schedule must not depend on a clock. If you find one that does, that is a finding.
