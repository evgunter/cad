# EMBEDCORNER design question: what a union owes when its finished body ties two rims that part below the band

You are one of two designers.
- Read `docs/prompts/designer.md` in full first. It is binding.
- Your deliverable is a recommendation with its argument, in the shape that file gives, including
  its `For Ev` and `For the orchestrator` sections.
- The options are yours to find.

## The problem

**The row.** `work/embedcorner/a-rim-fifteen-zeros-off-a-node-ties-two-rims-at-higher-order-and-the-union-ends-result-invalid.md`
(read it in full). The slow test
`crates/sweep/tests/bisector_nodes.rs::a_rim_near_a_node_answers_alike_in_either_operand_order`
is red on main. Its doc asks that every pose build at the closed forms or refuse with one kind of
refusal, and that none end in a kernel fault. It counts `BooleanError::ResultInvalid` as a kernel
fault.

**What happens.** Two unit rods cross at right angles, one offset `d` off the other's axis. At
`d` = 15 band-zeros ("one cap, 15.000000000000002 zeros off"), `A ∪ B` builds a body. The door's
finished-body gate then refuses it:

```
ResultInvalid { findings: NotFinished { findings: [
  TiedVertexUnread { vertex: 9v1, edges: [22v3, 17v1], cause: HigherOrder }, … ] } }
```

- Tier 3 (`crates/topo/src/tied_vertex.rs`, `settle`) finds two rim arcs leaving a vertex along
  one ray.
- Their parting reads Zero at both bounds at the tie's arm: `HigherOrder`.
- They are two circles, not one, so the one-curve overlap reading does not take them.

A review probe (PR 8189's FULL review, NOTE-2, recorded in the row) passed every curved
`HigherOrder` tie. The 15-zero pose then cleared. The row next failed at "one cap, 30000 zeros
off" with `TiedVertexUnread { InBand(tied_vertex_parting) }`, margin 1.8e-9. So there are two
refusals on this row, not one:
- a tie that parts past second order;
- a tie whose parting is in band at its arm.

**Not measured:**
- When the row went red. PR 8097, the tied vertex, is the suspect, but nothing has bisected it.
- Whether its other poses and ε rows hold.

**What needs deciding:** what the kernel should do with this input, and at which layer.

The candidates are not ours to list. These are some of the places an answer could sit:
- The boolean's construction, which certified enough to build.
- The door's finished-body gate (`docs/DESIGN.md`'s finished-body gate and `[topology.tiers]`),
  which refuses with `ResultInvalid` "never silently, with the list of what it found".
- Tier 3's reading of the tie.
- The test's own verdict, which is what calls `ResultInvalid` a kernel fault.

Ask whether `ResultInvalid` carrying `TiedVertexUnread` is in fact the typed refusal
`[failure.taxonomy]` asks for here, or a kernel fault: something certified at construction that
validation then cannot confirm. Ask also which of the two refusals (past second order, in band)
is a different question from the other.

**Context you may need:**
- **PR 8191** (open, `[ev]`) asks Ev how tier 3's tie reading should read a tie that parts on
  one side. It concerns closed and open curves through a vertex that a plane, or one face's
  carrier, parts. Read its question block and the "Designer A/B, round 4" sections, which are
  the current proposal. It may or may not bear on this row; say which.
- **Ev's ruling on PR 8208**: two edges leaving a vertex along one carrier are a coincidence,
  not a tie (`work/embedcorner/tier-3-hands-a-coincident-tie-to-the-gate.md`).
- **Siblings on the board:**
  - `a-rim-shared-along-an-arc-ties-its-ends-at-higher-order-and-the-union-refuses` (P1,
    parked);
  - `a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair` (P2);
  - `work/tang/a-seam-near-a-node-on-a-rim-refuses-by-sweep-order.md` and
    `work/tang/two-caps-one-off-the-station-desync-the-join.md`, which name this test for other
    poses.

**Where to look:**
- `crates/topo/src/tied_vertex.rs` (`settle`, the `HigherOrder` and `InBand` causes).
- The boolean's finish path and `BooleanError` in `crates/topo/src/boolean/`.
- `docs/DESIGN.md`: `[topology.tiers]`, `[failure.taxonomy]`, and the finished-body gate
  paragraph.
- ERROR-DESIGN, on what a construction certifies against what the census confirms.
- The test and its doc in `crates/sweep/tests/bisector_nodes.rs`.

**Mechanics:**
- Use your own session. You may build probes on `embedcorner/design-rim-near-a-node-<a|b>`;
  never merge that branch.
- The row is in the slow set, which the default profile runs: `cargo nextest run -p sweep -E
  'test(a_rim_near_a_node_answers_alike_in_either_operand_order)'`.
- Use a private target dir and a private scratch dir, never the session scratchpad.
- Foreground rule: never end your turn while a build or test of yours is unfinished. Run any job
  over 600 s `setsid`-detached, and poll it in the foreground.
- Commit your report as `design/rim-near-a-node.md` on your branch and push.
- Identity: commit as `git -c user.name=evgunter -c user.email=evgunter@gmail.com commit …`.
  That is the only identity that may appear in any commit, file or GitHub text.
- Do not name your model.
- When your report is pushed, end your turn. Messages to you arrive only between turns.
