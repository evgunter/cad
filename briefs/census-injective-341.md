# EMBEDCORNER: the endpoint census reads injective.rs at 341 against its pin of 335 (P1, main red)

**Row:** `work/embedcorner/main-red-the-endpoint-census-reads-injective-at-341-against-335-since-lens-second-order.md`.
Read its whole body.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding);
- `CLAUDE.md`;
- `work/embedcorner/program.md`;
- the row;
- the `crates/topo/src/injective.rs` row of `ROSTER` in
  `crates/geom-core/tests/certified_endpoint_census.rs` (near line 834):
  its prose names every read the census counts and the class that makes
  each one safe.

**Branch:** `embedcorner/census-injective-341`, from `origin/main`. Open
the PR against main, with a title that starts
`embedcorner/census-injective-341:`.

## The red

`geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
reads `("crates/topo/src/injective.rs", 341, 117)`, where `ROSTER` pins
`(335, 117)`.
- EMBEDSMOOTH attributed the move to PR 8188's merge (`06ad98a850`,
  `embedcorner/lens-second-order`). It is 335 at `f3b261ec85` and 341
  from `06ad98a850` on.
- 8188 added six endpoint reads to `injective.rs`. None asks
  `is_certified()`; the asking count stays 117.
- 8188's gate did not select this census: it is a slow test in a file
  that PR did not edit.

## The work

1. **Find the six reads.** Diff `injective.rs` between `f3b261ec85` and
   `06ad98a850`. Confirm the count by running the census at each.
2. **Disposition each read at its site.** Either:
   - ask `is_certified()` there, and refuse where it does not certify;
     each one moves the asking count; or
   - argue it safe by one of the roster prose's classes (behind an ask
     where the value was made, a selection, a payload, an outward step).
     A read that fits no class is not safe: ask instead.

   Lean towards asking wherever a read feeds a decision, not a
   selection. If an ask changes any verdict (a cell that was decided now
   refuses), stop and report it to the orchestrator before going on:
   that means the read was load-bearing and uncertified.
3. **Re-pin the row** at the counts you reach, and add the six reads to
   its prose in the class each falls in, as the other rows' reads are
   written.
4. **The guards.** For each ask you add, run a mutant that drops it and
   show a row red under it. A guard no row can red is a finding: report
   it, with why. Put the mutant table in the PR body.

## What must hold, and what you run

- **No verdict moves.** Run:
  - topo `injective::`, `tied_vertex` and `tier3`;
  - the lens rows 8188 added;
  - the census itself.
- **The gates:**
  - `scripts/run-gates.sh` (`GATE_BASE` = your merge base);
  - `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`;
  - `cargo fmt --check`;
  - clippy `-D warnings` on topo and geom-core;
  - `python3 scripts/work.py lint`.
- **Closing the row:** set it `closed` with a `closed:` date and a line
  saying how, in this PR.
- **The CI section** of the PR body lists what you ran, what passed, and
  each red with the main commit where it is already red.

## Operations

- **Foreground builds only:** never arm waiters or background chains
  for your own builds or tests. Launch any job that outlives a 600 s
  foreground call `setsid`-detached, then poll it in the foreground.
- **Commits:** under the session's default identity, with plain messages
  and no trailers (no `Co-Authored-By`, no session URL).
- **Report:** when the PR is up and green, send the orchestrator the PR
  number, the head SHA, the six reads with each one's disposition, and
  the mutant table.

**Review tier:** single review, STYLE plus the claim that each read's
disposition is sound. Reason: six reads, each argued at its site; a
missed uncertified read is the risk, and a reviewer can check six.
