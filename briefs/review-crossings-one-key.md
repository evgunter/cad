# Review: PR 8734 (`heldrecords/crossings-one-key`), frozen head `7b6e0003e7`, base `main` — single FULL review

Read first:
- `CLAUDE.md`
- `docs/prompts/reviewer-style-lane.md` IN FULL
- the lane's brief, `briefs/crossings-one-key.md`, on `origin/heldrecords/briefs`
- the row it closes, `crossings-at-one-point-take-one-key-three-ways-with-no-shared-home`, plus the PR body
- `crates/topo/README.md` tier 3′: "vertices an op knows or decides to be one point share one point key"

Review `git diff origin/main...7b6e0003e7`.

**What it claims:**
- `Body::split_edge_onto(edge, t, onto: VertexKey, tol)` puts the new vertex on `onto`'s point key and mints no point. A stale `onto` refuses typed.
- `Body::split_edge_at(edge, t, at: Point3, tol)` keeps the old bits-only mint.
- Callers moved:
  - `insert_crossings` lands on the earlier crossing's vertex, with no `share_point` rebind;
  - `slit::divide` lands the edge's split on the vertex it joins;
  - `rest_on_boundary` lands on `v`;
  - `split_logged` stays a mint, because its point belongs to the other operand's arena.
- `share_point` keeps one caller, `zip::share_points`.
- Unchecked point: the slit lane's copies never stayed on two keys. They were fused later, by `kev`, and `share_points` runs before `part_riders`.
- Movers: none, apart from two seeded fuzzers.

**Claims to falsify:**
1. **Bits agree with the key.** When `split_edge_onto` lands on `onto`'s key, the edge's parameter `t` must evaluate, within tolerance, to that key's point. Both children certify against the key's bits.
   - What happens when `t` evaluates measurably away from `onto`'s bits, but within ε? Is that certification honest, or does it hide a gap the old mint would have shown?
   - Construct the worst case: a crossing computed on a curved edge, landing on a corner vertex.
2. **Every former mint-then-fuse is gone or justified.** Grep every remaining `split_edge_at` caller, including outside topo (sweep, editor-core, step-import). For each, ask whether the op already holds a vertex at that point; if it does, the caller should use `split_edge_onto`.
   - `split_logged`'s argument rests on separate arenas until the graft. Verify that, and verify that the `push_vv` record still carries the pair that `share_points` needs.
3. **The Unchecked answer.** The lane says the slit lane's copies are fused by `kev`, and an unjoined crossing refuses `Unjoined`. Is there a slit path where a crossing is neither joined nor refused: a crossing at an existing vertex, a tangent crossing, or a crossing at a loop's start vertex? Build one if you can.
4. **The `slit::divide` asymmetry.** The crossed loop edge's own split stays a mint at the computed meet point, while the slit edge lands on it. Could the crossed loop edge's split instead land on an existing vertex, for example when the crossing is at a loop-edge end within ε? If so, is that a missed one-key case, or a path that refuses?
5. **The pin.** Revert `split_edge_onto` to minting and show the pin goes red. Show that the stale-`onto` refusal is pinned too.
6. **Evidence.** The sweep 1e-12 slow set was not run. Run a targeted local subset at 1e-12, base vs head: the slit, parting, keel, pinch and split modules. Report built→refused.

Rules for your own runs:
- Use your own `CARGO_TARGET_DIR` and scratch directory, outside the checkout and outside any shared /tmp scratchpad.
- Foreground rule: never end your turn with background work running. Launch anything over 600 s `setsid`-detached.
- Probe commits go to `heldrecords/review-crossings-one-key-<6 hex>`, never to the PR branch.
- No email or personal identifier anywhere. Commit trailers are as your session's system instructions give them.

Report in at most 120 lines by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. Include:
- a verdict;
- each claim;
- findings as MAJOR/MINOR/NOTE, each DEMONSTRATED or BY-INSPECTION;
- `## Style`, sure/likely/unsure;
- the probe rows.
