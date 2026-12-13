## For Ev

**`Parted` (replaces the earlier paragraph).** A `Parted` refusal says where one node's two records part, and nothing it cannot be:
`Parted { node, at }`, where `at` is either **the choices parted** or **the checks parted**, each with its kind and step:
- *at a mark*: a query handed on other candidates, or a marked test answered otherwise; the query is named;
- *at another step*: two different decisions met at one place;
- *ended*: one record ends where the other goes on.

The step is counted along the walk it names: the choices' walk or the checks' walk, not the whole record. So the resolver's "parted at a query" and the drive's `Parted` give the same number for the same node.

There is no standing field and no "standings only" or "no record" arm. At every place a drive builds `Parted`, both runs built the node. Every failed or poisoned node has already sent the leaf to bisection or been named as a turn, and the witness builds every node. Leaving those arms out makes that state unrepresentable instead of a variant nothing constructs. If a leaf ever reached `Parted` with differing standings, that would be a kernel defect and should fail loudly at the construction site, not be reported. The comparison the resolver reads keeps standings, because the resolver does meet nodes that failed.

Today's `step` has three meanings; two of them (the record's length, and 0) can't be reached from the drive and go. E6's signature line `Parted { node, step }` becomes this shape. That is the one ratified line that changes, and it waits for you.

Confidence: likely. Reversible: an arm can be added if a path to differing standings is ever found.

## For the orchestrator

**I checked the fact on `4d42488e6e`'s `drive.rs`; it holds.**
- `classify_replay`'s loop over `leaf.order`:
  - Ok and Members nodes are read only for escalations.
  - Poisoned nodes are skipped.
  - A Failed node does one of three things: returns on an escalation (from the log or the error enum); is pushed as a structure flip; or passes only under `!Assertion && turn_at(...) == Turned`. Anything else is `Bisect { Unsettled::Failed }`.
- `difference` returns `FlipCrossing` whenever any turn or structure flip exists. So a leaf that reaches `Parted` has no failed node. A poisoned node implies a failed ancestor, which was settled only by a turn, and in that case the refusal is `FlipCrossing`, not `Parted`.
- The witness: `does_not_build` refuses unless every node of `order` is usable.

**Paths I looked for and did not find:**
- *An absent node* (canceled suffix): the drive refuses `Stopped`.
- *A report node*: assertions are out of `certifying_vector`, and an assertion's failure bisects (the guard excludes it).
- *A family*: `Members` counts as `Ok`, so a member refusing inside a standing family does not change the standing.

So `turn_at`'s `records == None → step 0` arm and the `records.length` fallback are unreachable from the drive.

**Recommended to the implementer:**
- `RefusalReason::Parted { node, at: PartedAt }` with `PartedAt::{Branch(Parting), Checks(Parting)}`, reusing `vdiff::Parting` (`Mark { site, step } | Step { step } | Ended { step }`), each step counted on its own walk.
- In `turn_at`, replace the two fallbacks with `unreachable!` stating the invariant, per DESIGN `[failure.taxonomy]`.
- `render_reason` becomes `parted <node> choices|checks mark:<site>|step|ended step=<k>`.
- Goldens holding `parted … step=` will move: the step numbers change because they are counted on the walk now.

**On PR 9088's framing:** its four arms came from our round-3 reports, made before this fact was known. Two of them (standings-only, no-record) should be dropped, not moved inside other arms.

**Not checked:** the 34-construction measurement (the counts are the author's), and `range.rs`'s `Ground::Floor(Parted)` sentence, which may say "decides here otherwise" in a way worth reading again once `at` names choices or checks.
