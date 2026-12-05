## For Ev

**Where both designers agree (likely):** a dual body is not finished. No `finish`, no `FinishedBody` and no tier of the gate exist at a dual. The doors take, per scalar, an "operand": a finished body where the scalar certifies, something that claims no standing at a dual. **One decision is left for you: what passes from one step to the next at a dual.** I lean toward N1 (likely); the other designer leans toward N2.

Terms:
- *Step*: one node of the evaluation graph, for example an extrude or a Boolean.
- *Record*: the `f64` evaluation of the same inputs, where the gates ran.
- *Dual body*: a body whose every number is a value with its tangent along one parameter: a tangent vector to the space of bodies, stored together with its base point.

**N1: a transported dual body (my lean).** Between steps the dual run holds a dual body, named for what it is: "the pushforward of this step's `f64` run". It is meaningful only where that run succeeded on the same values.
- *Makes true:* the record is read for one fact per step, whether it built a value there (PR 6735's rule), and nothing else. No body, value or key of the record is consulted. Drift is caught where the report reads the measured value (your 5689 ruling).
- *Leaves possible:* the base point is stored twice, once in the record and once in the dual's value channel, and the two are kept equal by determinism, not by type. That "a dual runs only where the record built" is held by the evaluator plus a CI gate, plus a test door for test code.
- *Earlier decisions:* close the witness question "no"; the test door stays; PR 6735's rule goes into DL3; "nothing pairs the two evaluations node by node" stands, except for that one fact.

**N2: a tangent held with the record's body (the other lean).** Between steps the dual run holds a tangent field plus a reference to the record's finished body for that step. Each step lifts to dual numbers, runs the same generic code, then lowers onto the record's result, comparing every value bit for bit.
- *Makes true:* a tangent to an unfinished body cannot be constructed, by type, in tests too. Values are stored once. Drift is caught at every step.
- *Leaves possible / costs in the final state:*
  - a per-step correspondence with the record: the step must be handed the record's result for the same node;
  - a full-body comparison per step per pass;
  - a dual body still exists inside each step, since a Boolean finishes intermediates the record never holds;
  - `Dual<Interval>` would need an `Interval` record.
- *Earlier decisions:* the witness question and the test door dissolve; DL3 reverses to "paired at every step".

**What you said on PR 5689, quoted, and what each remark bears on.**
- "it probably should not carry the values itself but something else you said made me not sure". This is the shape N2 revives.
- "surely if the dual value drifts it'd be a bug that we should catch rather than ignore? i am a little torn on values in the dual--they are obviously a risk for putting the dual into places it doesn't belong, like certification, but if they're needed for anything legitimate then we don't want to, like, store them paired with the base shape in a way where they could end up mis-paired". "Catch drift" bears on both states. "Mis-paired" was the designers' reason for withdrawing tangents-only storage. N2's reference to the record's body answers that worry, since a tangent tied to a specific body cannot attach to another build. The values are needed for something legitimate (every branch inside a door is decided on them), which is the case you left open there.
- "it feels like we shouldn't be reverse engineering the cache keys like that?" This bears on neither state: neither looks anything up by content key.
- "why does it still need to find its anchor / maintain a correspondence like this?" This is the per-step correspondence N2 reinstates. There it served only the report's claim, and identity of inputs served that claim alone. N2 gives it a new job, removing the stored dual body between steps.
- Then "cool!" on the answer with no anchor and no node walk, after being told "The dual keeps its values. `Dual<T>` is the pairing, and it cannot be mis-paired."
- So: you asked for drift caught, no dual in certification, and no correspondence the claim does not need. You left open whether values belong in the dual. Your last ruling took values in the dual with no correspondence, which is N1.

**Why I still lean N1 (likely).**
- N2's gain is a type-level guarantee that a dual step runs on a finished base, and values stored once. Its price is the correspondence you questioned, plus a comparison per step.
- The base-point guarantee is the one property N1 holds by evaluator and gate rather than by type.
- The drift N2 would catch per step has not been observed. The measurement already in (6,175 step comparisons of dual body against record) found 0 structural differences.
- If you weigh "by type" above "no correspondence" here, N2 is coherent and I would not argue it is wrong.

**Decisions.**
1. **No finish, no `FinishedBody`, no tier at a dual.** Yes (sure that both agree). Rejected: today's tier-2 `Replay`.
2. **Between steps: N1 (a transported dual body) or N2 (a tangent with the record's body).** I lean N1; the other designer leans N2.
3. **If N1:** close the witness question "no"; one test door for dual bodies in tests; PR 6735's rule written into DL3 as "a dual runs a step only where its record built one, and reads nothing else of the record". Rejected: a per-step witness (that is N2's correspondence without its gain).
4. **Text, either way:** DESIGN `[scalars]` and `[topology.tiers]` lose "a dual's finished body is a replay's"; DL3 says what passes between steps.

**What could move me.** A measurement could not, on final-state grounds: the other designer's lift-and-lower probe settles whether N2 can be built, not whether it is better. What would move me is non-zero structural drift found on a corpus wider than the 6,175 comparisons. That would make N2's per-step comparison catch something real, and I would move to N2.

## For the orchestrator
- What moved me: B's point that a tangent holding its base by reference answers 5689's mis-pairing worry. I concede it, and it is in the text above. What did not move me: B's "makes the dual body not exist". B concedes it exists inside each step, so N2 changes the dual body's lifetime, not its existence.
- On 5689 the orchestrator told Ev "`Dual<T>` is the pairing, and it cannot be mis-paired" before the "cool!". Ev's acceptance of values in the dual therefore came through that framing.
- Neither state needs B's probe to be specified. Run it only if Ev picks N2.
