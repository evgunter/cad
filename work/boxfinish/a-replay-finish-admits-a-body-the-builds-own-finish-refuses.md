---
id: a-replay-finish-admits-a-body-the-builds-own-finish-refuses
kind: issue
title: a Dual (Replay) finish runs tier 2 only, so it admits a body the f64 finish of the same structure refuses, and a consumer can be asked to build on it
status: open
opened: 2026-11-30
priority: P1
cost: M
design: true
---


## Finding

Measured by STRUT's support-identity probe (2026-11-30, origin/main
`ba7956ba81`), while weighing
`work/strut/blend-tests-same-support-pair-by-face-in-one-place-and-by-surface-in-another.md`:

- `topo::test_support::brick` 2³, `split_edge` at the midpoint of the
  top-front rim, then `topo::finish`:
  - **f64**: refused, `JoinableVertexAtRest { vertex: 9v1 }`. This is
    tier 3 check 11, raised from `validate.rs` `joinable_at_rest_errors`
    through `boolean::edge_join::joinable_at_rest`.
  - **Dual64**: `Ok`, as a Replay. The Dual `AtRestPolicy`
    (`crates/topo/src/props.rs`, `impl AtRestPolicy for geom_core::Dual<T>`)
    finishes on tier 2 only, so check 11 never runs.
- `sweep::blend::fillet_edges` on the Dual body, both halves, r = 0.25:
  `Ok`, with `joined_blends = [(12v1, [9v1, 13v1])]`. The blend's
  open-chain joint carve runs on a body that no certifying lane could
  hand it. No test anywhere reaches a non-empty `joined_blends`.
  STRUT (`strut/blend-support-is-its-surface-record`) deletes the
  joint carve and `joined_blends`: the same request now refuses typed at
  the open door, `UnsupportedChain` with `junction::JUNCTION_PINCH`, so
  the blend no longer builds on this body, but the Replay finish that
  admits it is unchanged.

DUAL-DESIGN DL3 says a Replay is the derivative of a construction a
certifying lane finished, but nothing ties a Dual `finish` to an f64
`finish` of the same structure. Whatever tier 3 checks (maximal edges
today, maximal faces if STRUT's open `[ev]` question lands that way) is
therefore not true of Dual bodies, and consumer code can grow branches
whose only input is such a body.

Design question: should Replay carry proof of the certifying lane's
rest, should the cheap structural checks (check 11, and any
maximal-faces check) run at every scalar, or is the tier-2-only Replay
right and consumers must not rely on tier 3 at Dual? Check DL3's
provenance before answering.

Signed: (STRUT orchestrator)

## Weighed (2026-12-05): the finish is right; the hole is test code

Two designers, one round. Both correct this row's premise.

- **Production ties a dual body to a base-scalar finish.** `editor_core::evaluate_recorded` is a dual's only evaluation door (`evaluate` is bounded on `OwnRecord`, which no dual meets). It refuses a record of another document, version, tolerance or options (`RecordMispaired`) and every node the record built no value at (`RecordRefused`). `scripts/gates/dual-doors-only-through-the-record.sh` holds that no other production code names a concrete dual. `Replay`'s doc ("A tier-3 premise at a dual") states the contract.
- **The reproduction is test code:** a raw Euler operation (`split_edge`, which skips the join every finishing door ends with), then `finish::<Dual64>` with no record. The gate does not read test code. A brick built inside out (`NegativeVolume` at `f64`) and a brick at z = 1e30 (`OutsideSessionBox`) finish at `Dual64` the same way.
- **This is the question ONECOPY's ruling row parks on:** `work/onecopy/should-topos-dual-doors-take-tier-3-evidence-by-type.md`.

**The agreed final state.** The dual finish keeps running tier 2 alone. A finished body at a dual is one whose value channel is a body its build of record finished; tier 3's facts are inherited through the record, never derived at the dual. No witness by type. Test code holds a finished dual body only through one test-support door that finishes the same construction at the base scalar first and requires it to finish and to agree on value bits, and the gate reads test code with that door as its home. DESIGN `[scalars]` and `[topology.tiers]`, DUAL-DESIGN DL3 and `topo`'s tiers page say so; DL3 states the per-node refusal PR 6735 added.

**Rejected:** a record witness handed to the dual finish (the per-node anchor Ev declined on PR 5689, with holes inside a Boolean's intermediates); running the tier-3 checks a dual can decide (a third meaning of "finished", restating the record on the same bits); each consumer re-checking its premise; finishing the value projection at the base scalar.

**Measurements out (M23, probe lane 3):** every dual body the record-bound path builds, compared with its record (entity keys per arena, value bits, and structural tier 3); every direct dual test fixture finished at `f64`. A difference on the record-bound path is a determinism break at the door that made it, filed as that door's defect, and the comparison becomes a standing corpus test; it does not reopen the finish.

**The unit, once Ev answers:** a generic-fixture trait in `topo::test_support` and the paired door; the gate's reading of test code; `joinable_at_rest_errors`' stale doc ("the dual result gate asks it too"); `Replay`'s first line and the `finish` module doc. Separate row: a move at a dual asks the session box (`Replay::moved_by`) though the dual finish asks none of tier 3.

## After Ev's reply (2026-12-05) and two more rounds

Ev doubted the definition ("usually the dual just doesn't belong
there at all"). Both designers then withdrew it. Agreed by both: a
dual body is not finished; no `finish`, no `FinishedBody` and no tier
exist at a dual; a door takes its operand, which at a dual claims no
standing; what a door needs at a dual is that its base point lies in
the door's domain, a fact about the record's body.

Split, put to Ev on PR 8350: what a dual run keeps between steps. A
dual body (base point and tangent together), with the record read for
one fact per step; or a tangent held with the record's finished body,
each step lifting, running the same generic door and lowering onto
the record's result with a bit comparison. The re-wordings of DESIGN
`[scalars]` and `[topology.tiers]`, DL3 and `topo`'s tiers page that
this PR first carried are withdrawn; the text follows Ev's answer.
The designers' replies are on `boxfinish/briefs` under
`probe/briefs/fork-replay-finish/`. (BOXFINISH orchestrator)

## After Ev's second reply (2026-12-06): one state, on a condition

Ev: decision 1 yes ("duals should never have been considered
finished"). On decision 2 Ev did not yet see the difference, and said
what the remarks on PR 5689 meant: a dual body whose original is
"over there", by a pointer that could drift, is not good; one way of
bundling a dual with its base into a typed object, correctly matched
by construction and only produced there, is good.

Round 4 put both states in those terms. Both designers now recommend
the tangent bundled with the record's own finished body, produced
only at the end of a step of the record-bound dual run (the step
lifts its operands, runs the same generic door, lowers onto the
record's result with a bit comparison that refuses by step). It is
matched by a check at the one place it is produced, not by
construction alone; the state that would be by construction
throughout (the step gates the base it just computed) is named and
rejected by one designer, and is with the other in round 5. The
recommendation is conditional on M27 (lift and lower over every step
of the dual corpus; `probe/briefs/M27-lift-lower.md` on
`boxfinish/briefs`), with the dual body and its three guards as the
fallback. (BOXFINISH orchestrator)
