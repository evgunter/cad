# EMBEDCORNER: tier 3 hands a coincident tie to the at-rest gate (P1)

**Rows (read both bodies in full):**
- `work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md`, the unit. It was parked on PR 7481, which merged 2026-12-06.
- `work/embedcorner/a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses.md`, parked on the unit. Its witness is the case the unit changes (two arcs of one curve refused `HigherOrder`), so this lane carries it too.

**Read first, in full:**
- `docs/prompts/implementer-discipline.md` (binding);
- `CLAUDE.md`;
- `work/embedcorner/program.md`;
- the two rows;
- DESIGN `[topology.tiers]` item 3. This is Ev's ruling on PR 8208: two edges leaving a vertex along one carrier are a coincidence, not a tie.
- PR 8208's body, for the designers' sequence and their probe (59 topo/sweep tests reach a tied coincidence);
- `design/tied-arc-sides-tier.md` on `embedcorner/design-tied-arc-sides-tier-a` and on `-b`;
- PR 7481 (`heldrecords/split-on`), for how the split records the coincident edges it mints;
- PR 8222, for the edge–edge confirm reading sides;
- the module docs of `crates/topo/src/tied_vertex.rs`, and the gate's bar (`Bar::of_gate`, `crates/topo/src/validate.rs`).

**Branch:** `embedcorner/coincident-tie-to-gate`, from `origin/main`. Open the PR against main, with a title starting `embedcorner/coincident-tie-to-gate:`. Set the unit row `dispatched`, with `pr:` and `branch:`, in your first push.

## The work

As the ruling and the row state it:
- **Tier 3 finds a coincidence and keeps no fact of it.** `tied_vertex::settle` stops settling a one-carrier `HigherOrder` tie itself. Today two lines pass silently (`Settled::StraightPair`), and two arcs of one curve refuse `TiedVertexUnread { HigherOrder }`. Both become a coincidence handed to the at-rest gate.
- **The gate reads its two material wedges** with the census's one wedge test (`wedges_overlap_at`). It refuses one that no record backs (`UnrecordedContact { EdgeEdgeOverlap }`).
- **Lines:** shared bounds still back the pair until PR 5967's interim exemption retires, in the order 5967 set. Do not retire the exemption here.
- **The bar.** The row's 2026-12-04 section (PR 8222's review): once tier 3 hands every coincidence to the gate, `Bar::of_gate` naming `Tier3Prime` is true. Show that a wrong-side pair the exemption leaves unrecorded, beside a confirmed record, no longer finishes `Tier3Prime` unread. If it still does, say why, and file a row for it.

**Trace first.** Measure the witnesses on main before you build, and confirm each one refuses or passes where the rows say:
- the keel (`crates/sweep/tests/a_curved_keel_in_the_plane.rs`);
- the straight one-end slit (`crates/topo/tests/a_doubled_line_does_not_revert.rs`);
- the rim row's `a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent` (`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs:1482`).

Then re-run the designers' probe: list the tests that reach a tied coincidence, and give each one's verdict before and after.

**If the ruling does not fit what you find** (a coincidence the gate cannot read, a verdict that moves in a way the ruling does not predict), stop and report to the orchestrator before building around it. That is a design question, not an implementation choice.

## What must hold

- **No verdict moves that the ruling does not move.** Tabulate every verdict change, each with its reason, in the PR body.
- **The guards are pinned.** Each guard your soundness argument rests on gets a mutant that drops or weakens it, with a row red under it. Put the mutant table in the PR body; a guard no row can red is a finding.
- **Both rows close in this PR** if their witnesses read as the ruling says. Otherwise the PR says what remains.
- **Run:**
  - topo `tied_vertex`, `tier3`, `injective::` and `validate`;
  - the sweep witnesses, and every test in the probe;
  - `scripts/run-gates.sh` (`GATE_BASE` = your merge base);
  - `scripts/doc-gate.sh --workspace-pass --skip-viewer-toolkit`;
  - fmt, and clippy `-D warnings` on topo and sweep;
  - `python3 scripts/work.py lint`.

  Set `scripts/gates/lever-fixtures.counts` from the gate's reading whenever main is merged in, even when git reports no conflict. Run the closure set for your crates' dependents before you push for review.

## Operations

- **Foreground builds only:** never arm waiters or background chains for your own builds or tests. Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.
- **Commits:** under the session's default identity, with plain messages and no trailers (no `Co-Authored-By`, no session URL).
- **Report:** when the PR is up and green, send the orchestrator the PR number, the head, the verdict table, and the mutant table.

**Review tier:** dual, both reviewers on Opus (Fable is unavailable; Ev asked for dual Opus where a dual is indicated). Reason: it changes where tier 3 ends and the gate begins for every coincident pair (59 tests reach one), a broad architectural seam that would be hard to change later.
