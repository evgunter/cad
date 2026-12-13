# Review: gather-taker-census (PR 9192)

This is a single FULL review: claims to falsify, plus the style lane. **First read `docs/prompts/reviewer-style-lane.md` in full.**

**The unit.** It closes the cause of `work/boxfinish/a-gather-under-a-union-parts-at-a-box-on-the-census-question-the-lanes-ask.md`. Read that row, then the PR body (`gh api repos/evgunter/cad/pulls/9192 --jq .body`).
- **The defect.** At the box scalars, a `⊔` (gather) taken by a union ran its gate twice and logged the census twice: once in the census verdict read, once in the taker. The `f64` witness logs it once, so every leaf was refused `Parted`.
- **The fix.**
  - The gate's run is memoized per value in `topo::Replay` (a `OnceLock`).
  - The box scalars' `take` relogs that run's record on every take.
  - A census verdict read logs nothing (`AtRestPolicy::leaf_census`, `product::Decided::at_its_gate`).
- **The rule it states:** a `⊔`'s census is part of its gate. The gate is asked once per value, each taker gets its record whole (as `f64`'s held leaf is relogged), and a verdict read logs nothing. ERROR-DESIGN E6 is unchanged (read E6 in `docs/ERROR-DESIGN.md`).

**Head:** `c98edfc7c6` on `boxfinish/gather-taker-census`. Check it out with `git fetch origin boxfinish/gather-taker-census && git checkout c98edfc7c6`, and review it against its merge base with `origin/main`.

## Claims to falsify

1. **The lanes agree at every taker.** At `Interval` and `Sym<Interval>`, each taker of a `⊔` holds exactly the record the same taker holds at `f64`. Try shapes the rows do not:
   - one `⊔` taken by two different verbs (a union and a blend, a split, or an n-ary member);
   - one taker that takes the same `⊔` twice;
   - a `⊔` nested in a `⊔`;
   - a `⊔` whose value is moved (a moved replay gets a fresh memo: does the box lane then log what `f64` logs for a moved leaf? See `a-moved-gather-leaf-is-finished-again-at-f64-…`).
2. **The memo cannot go stale.** The `OnceLock` is keyed by the value, not by an id. Find any path where a `Replay`'s geometry, frame, session box or policy differs from when its gate ran, yet the memo is read: a clone, a mutation in place, a rebuilt value that shares the lock, a `Replay` reached under another session.
   - Say whether the gate's result depends on anything outside the value (the session box, the tolerance, the bracket), and whether that is held equal at every read.
3. **A verdict read logs nothing, and nothing is lost by that.** A census verdict read can be the first asker, and then it runs the gate unlogged. Is there a document where a gate's decisions are then on no lane's record while `f64` logs them, or the reverse? Name the reader if so.
4. **The memo runs under concurrency.** Two readers in one bracket, or on two threads (rayon, the drive's parallel leaves): one runs the gate. Say on whose record and in what order its decisions land, and whether the witness comparison can then part by order. `topo::gates_on_this_thread` is per-thread; say whether a row that reads it can miss a second run on another thread.
5. **`AtRestPolicy::leaf_census` covers the right policies.** Its default is `None`. Which policies override it? Check `f64`, `Probe`, `Interval`, `Sym<f64>`, `Sym<Interval>` and the duals, and whether any that holds a memo answers `None`, and so re-gathers.
6. **`Decided::at_its_gate` names rows as the door does.** Its `Naming` closure over the door's arrivals and table must spell each census row exactly as the `f64` door's `leaf_assembled` does. Find a fixture where the names differ.
7. **The mutants.** The three in the PR body each red all three rows: (a) the read relogs; (b) `leaf_census` → `None`; (c) `take` does not relog. Re-run at least one. Then say whether a mutant that relogs the record only at the FIRST take (and not later ones) is red.
8. **The count, and the sweep.**
   - The count: 34 partings over the drive, range and lanes modules plus the tour, none at a census `Choice` outside the row's document. Re-take a part of it.
   - The sweep table in the body: run your own, shaped differently. The author says a reader reaching a gate through a trait object or a part's resolver cannot be matched. Try that blind spot.
9. **The ground is shared.** `product.rs` is BORDERS' ground; `finish.rs` and `props.rs` are shared. Does this change alter a contract a live row on those programs relies on? `python3 scripts/work.py territory --base origin/main` on the branch names them.
10. **The hosted run on the head**, read at the step level (the jobs API's step conclusions). Run 49136040004.

## Rules

- **Verdict** on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- **Findings** are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- **Rubric:** rate 1–5, with one line each, for idiom/structure, test quality and doc/comment honesty.
- **Length:** ≤150 lines.
- **Rows:** a row worth keeping is pushed to `boxfinish/review-gather-taker-census`, with a doc line saying what it pins and which mutant reds it.
- **Working space:** a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- **Long jobs:** launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- **Reporting:** send one line with your time estimate within ten minutes, then ONE report. Both go through the `send_message` tool of the claude-code-remote MCP server, to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- **GitHub** is `gh api` REST only, for reading.
- **Commits:** no Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.
