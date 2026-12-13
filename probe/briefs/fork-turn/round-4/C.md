## For Ev

**`Parted` carries where two built records part, and nothing else (likely).** A leaf is refused as `Parted` only past the drive's failure arm, and by then both runs built the node (checked in the tree). So standings never differ at a `Parted` node, and "one run holds no record" never happens there. The final state is `Parted { node, at }`, where `at` is the comparison's own parting value, tagged with the sequence it parted in:
- `at` says either the choices or the checks;
- then where: at a query's mark (naming the query), at two different steps, or where one sequence ends;
- with its step counted along that sequence.

This is the same value, counted the same way, that the resolver's `Diagnosis::Parted` reads. Today one node can read step 0 in the resolver and 1711 in the drive; after this, both read one number.

No `standing` field, and no "standings alone" or "no record" arms. A field that can only ever hold (built, built) states nothing. An arm that cannot be reached is a claim the type makes falsely. If a parted node is ever found not built in both runs, that is a kernel defect and fails loudly (`unreachable!`), as E6 already says of a parting with no known cause.

E6's signature line becomes `Parted { node, at }  // two built records part with no decision turned: in the choices or the checks, at a mark, a step, or an end`. That line came in through your `[ev]` PR 7700, so it waits for you. Reversible: if a path to a failed or missing `Parted` node is ever needed, an arm is added then, with the case that needs it.

## For the orchestrator

**The fact, checked at the PR head `4d42488e6e`, `drive.rs` `classify_replay`.** It holds.
- A `Failed` leaf node in the loop does one of four things:
  - returns on its first escalation, or on an escalated error arm;
  - pushes a `StructureFlip` (a failed `ProfileLaneReplay` with `Flipped`), which is a turn, so the leaf is `FlipCrossing`;
  - passes only if `turn_at` reads a turn, which is also `FlipCrossing`;
  - otherwise returns `Bisect { Unsettled::Failed }`.
  
  An assertion's failure bisects too.
- `Poisoned` nodes are skipped, but poison needs a failed node earlier in the leaf, and that failure is already settled one of the four ways above.
- `difference` returns `FlipCrossing` whenever any turn exists anywhere in the leaf, so `Parted` needs a leaf with no failed node at all.
- The witness has no unusable node (`does_not_build` / `first_unusable`).
- "Absent" (cancelled suffix) is excluded upstream: the drive refuses a run that stopped short with `DriveRefusal::Stopped`. That is a doc claim I did not re-trace at this head.
- A family (`Members`) reads `RunStatus::Ok` on both sides, so it is still (built, built).

So I found no path the author missed.

**For the implementer.**
- `turn_at`'s `compare_at(...).records else { Parted { step: 0 } }` and the `records.length` fallback become `unreachable!` with a message naming the invariant. Then the type and the code agree.
- `range.rs` reads standings from `FlipEvidence`, not from `Parted`, so nothing loses data.
- Display (`render_reason`'s `parted … step=`) prints which sequence parted, the kind, the query for a mark, and the step.
- The resolver's `Diagnosis::Parted { node, site, step }` reads the same value, so its step and the drive's count alike.

**This supersedes my round-3 move to keeping a separate `standing` field.** That move rested on A's case, "a parting at the branch's end with built→failed". That case cannot reach `Parted`: a failed node either turned (`FlipCrossing`) or bisects.
