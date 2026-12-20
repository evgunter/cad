# Design fork: what the read door encloses in a gap built of absolute values, a root, a four-way max/min and a hand charge

- Row: `work/boxfinish/a-walls-aim-hangs-from-its-moving-edge-so-its-ray-reads-a-box-a-tenth-as-wide.md` (its 2026-12-20 re-take section states the question).
- Protocol: `e4f7f90fbd`.
- Drawn 2026-12-20T08:16:25Z, two `/dev/urandom` bytes: **119, 144**.
  - First byte 119 (not below 86) → two designers.
  - Second byte 144 → 144 even → Opus is **A**, Fable is **B**.
- Brief: `probe/briefs/designer-gap-a-read-encloses.md` on `boxfinish/briefs`, the same for both, the problem only.
- Brief commit: `3ba381c804`.
- Dispatched 2026-12-20T08:17:52Z, the same prompt but for the title's suffix:
  - **A**: `session_013QoYWYnrfHY637zTRJbLby`, configured `opus` (Opus 5.5), created 08:17:52Z.
  - **B**: `session_013QoYWVZGmVUJBdfrTXQE33`, configured `claude-fable-5-2`, created 08:17:54Z.

## First reports (recorded before any reconciliation)

- **B**, 2026-12-20T08:45:12Z (about 27 min after dispatch). Kept off-tree until A's is in.
  - Answer: not a fork. The door encloses every operation of the gap without loss here; the width is the step's first-order remainder (1.486 against a range of half-width 0.06), which survives the cancellation of `h`. Make the form's remainder never exceed its range's half-width plus its linear coefficients' magnitudes, at the form's one constructor.
  - One line of argument: a node carries two enclosures of one real, and only the range learns from the form; a quantity sharp for a non-first-order reason is charged its remainder at the next correlated subtraction.
  - Confidence: sure on the diagnosis, likely that it is the whole row. Rejected the framing: yes. Ratified text: none changed.
  - Measurement it took (local, unpushed): with the invariant, all six aims read at ±0.25 on the lined brick; the walls next stop at ±0.3 and ±0.45, untraced.
- **A**, 2026-12-20T09:07:16Z (about 49 min after dispatch).
  - Answer: no new mechanism and no site; the door's exact method reads the box-resolved ("early") normal form, with the decision read's depth limit (8) lifted or made a work budget. The gap then reads its constant at ±0.25, ±0.45 and ±0.6 on the extrude slab and the lined brick.
  - One line of argument: a first-order form cannot see a constant whose path is not affine; the normal form can, but the plain form keeps `select` as an atom and the decision read gives up at depth 8 where the arms nest 11–16 deep.
  - Confidence: likely. Rejected the framing: yes (the five operations are already enclosed). Ratified text: none changed.
  - Measurement it took (local, unpushed): plain form at depth 64, no change; early form at depth 8, no change; early form at depth 64, the gap is the constant. The walls still stop at ±0.1, on the top cap's turn (±0.12 wide, Invalid from ±0.15). Raised a stale-cache point on `forms_early` under `Sym::param_over`.
- Both reports, labels only (the second person re-worded as "Ev"), are in `gap-a-read-encloses/round-1/`.

## Reconciliation

- **Agreement after round 1: no.** Same premise and the same ratified-text answer; different mechanisms and different measured reach (B moves the ±0.12 turn stop, A does not).
- Round 2 dispatched 2026-12-20T09:09Z to both, brief `probe/briefs/fork-gap/round-2.md` on `boxfinish/briefs` @ `a76d72bd0f` (copied here as `round-2.md`).
- **B**, 2026-12-20T09:31:32Z. `round-2/B.md`. Unchanged. Ran both changes side by side on `lined_brick`: main, the walls read to ±0.1; A only, ±0.1 (the turn stops them at ±0.12, an `atan2` the exact method cannot enclose); B only, **±0.25** (turn at ±0.3, gap from ±0.45); both together, ±0.25 with the gap never stopping. The turn and the gap are wide for one reason, the step's remainder, which B bounds at the node where it arises. Cost on 105 side reads: main 5.52 s, B 5.58 s, A 6.99 s, both 6.45 s. A is a real, separate reach for READREACH; `forms_early` staleness is latent in the identity test today.
- **A**, 2026-12-20T09:54:10Z. `round-2/A.md`. **Changed:** B's invariant closes the row and should be taken; A withdrawn as this row's answer and kept as a candidate READREACH row. Measured independently on both fixtures (`lined_brick` and the extrude door's slab): the same table. The geom-core suite is unchanged by B (1506 of 1507 both ways; the one failure is A's scratch edits).
- **Agreement after round 2: yes.** The first-order form's remainder is bounded by its range's half-width plus `Σ|kᵢ|` at `make`, re-centring on the range's midpoint. No ratified text changes; the work is in `sym/read.rs`. A's box-resolved normal form, the `forms_early` staleness, and the turn at ±0.3 are filed separately.

## Outcome

Decided without an `[ev]` PR: both designers agree, and neither change alters ratified text (E12's door sentence names no method). Per the protocol's rule 1, this is not a row. The unit is `boxfinish/form-remainder-bound`.
