# Land PR 7974 (stuck-typing, carrying PR 7666 verdict-read) — merge lane brief

EMBEDCORNER's orchestrator has taken PR 7974 over from EMBED, at Ev's
word (2026-12-02). You are its merge lane. Your job is to bring it onto
current main green, so the orchestrator can merge it; you change no
behaviour.

Read first: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `memories/agent-lane-operations.md` (merging: conflicts,
the both-sides-deleted rule, the whole-tree marker grep), the PR bodies
of 7974 and 7666, and the two unit rows on their branches
(`work/embed/an-unread-corner-is-typed-structural-in-a-cell-that-a-split-would-decide.md`
on `embed/stuck-typing`;
`work/embed/the-embedding-question-reads-tier-3s-class-and-the-pairs-extent-from-the-verdict.md`
on `embed/verdict-read`, its "cost pass" section above all).

## State

- `embed/stuck-typing` head `e8d3e2cd5f`: approved after its fix pass;
  it carries verdict-read only up to `a60dc87b17`.
- `embed/verdict-read` head `730f40b396`: three commits past that —
  `5d96b9538e` re-spells the bit-for-bit rows so
  `scripts/gates/bit-identity-consumer.sh` passes (it is red on
  `e8d3e2cd5f` over `repr_bits` in `crates/geom-brep/src/extent.rs` and
  `crates/geom/src/cover/tests.rs`), and two tracker commits.
- Both are based on EMBED's landing branch `66370b338c`; main has moved
  far past it (the third landing PR 7983 and everything since), and the
  merge conflicts in at least `.config/nextest.toml`,
  `crates/geom-brep/src/lib.rs`,
  `crates/geom-core/tests/certified_endpoint_census.rs`.

## Do

1. Clone or worktree `embed/stuck-typing`. Merge `origin/embed/verdict-read`
   (`730f40b396`), then `origin/main`. Merge only; never rebase or
   force. Resolve every conflict on the semantics of both sides; where
   main retired or renamed something a side uses, follow main. Grep the
   whole tree for conflict markers after each merge. `work/` files:
   main's tracker layout wins (programs cut since, rows moved); the two
   units' rows keep their content, at main's paths.
2. Verify on the merged head, in this order, and stop to fix (as a
   merge resolution, never a behaviour change) at the first red:
   build; `cargo fmt --check`; the gate's clippy (as `ci.yml` runs it);
   `scripts/run-gates.sh`; the conic-centre census
   (`scripts/conic_centre_census.py --check`, fed the gate's clippy JSON
   as `ci.yml` does — run-gates does not run it); `topo` and `sweep`
   fast sets with `--profile ci`; `injective`'s rows and the embedding
   suite (`crates/sweep/tests/self_intersection_proves_injectivity.rs`)
   at both scalars; the tour's tests; the tour walk (`demos/tour`,
   `cargo run --release --example embed_walk`) against bare main's,
   verdicts and receipts.
3. **The 1 s bar.** Verdict-read was held out of the last landing
   because 32 fast-set rows crossed the gate's 1 s bar with it in. Time
   alone, in the gate's profile, every fast-set row in `topo` and
   `sweep` that is over 0.25 s on either tree (bare main or the merged
   head) — fastest of three, interleaved — and report the table. Any
   row at or over 1 s on the head that is under it on main stops the
   landing: report it, do not fix it.
4. A red you find that is also red on bare main (reproduce it there) is
   inherited: report it with the main commit, do not fix it.
5. Push the merged head to `embed/stuck-typing` (you have explicit
   permission to push there and only there), mark nothing, and poll
   the PR's hosted CI run in the foreground until every job but the
   mesh-budget meter concludes (that job does not finish on any branch
   today: GREEN's `main-red-the-mesh-budget-job-runs-six-hours`; do not
   wait on it). Confirm the run's head sha is yours and its jobs ran at
   the step level.

## Mechanics

You run alone in a cloud session. Release builds of `sweep`'s and
`editor-core`'s `all` test crates have been OOM-killed in such a
container even at `-j1`: use the dev profile for the fast sets (as the
gate's `ci` profile does), release only for the tour walk. Foreground
rule, both halves: never end your turn while a build, test or CI wait of
yours is unfinished; a job over 600 s goes `setsid`-detached with its
PID recorded and is polled in the foreground. Do not merge the PR, and
do not comment on it.

## Report

≤150 lines: the merged head sha; each conflict and how it was resolved
(one line each); every verification step with its result and counts;
the timing table; inherited reds with their main reproduction; CI run
id and per-job conclusions on the pushed head; anything that should
stop the landing.
