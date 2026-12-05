DESIGNER REPORT, round 11: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing

## For Ev

**1. Your question: yes, in the final state `Parted` is a kernel bug, `[failure.taxonomy]` row 4, `unreachable!` (likely).** Once the side reader records only its answer, a decided leaf can part from the witness with no decision turned in only three ways. Each breaks a rule the kernel states.
- (a) The two arithmetics log different work at one point. This breaks lane parity. The known cases are the f64 lane's `pose_unit_norm` renormalisation and `ssi_hull_sup`'s count of rounds.
- (b) Some other reader that tries alternatives still puts its route on the record. This breaks the answer-once rule. The candidates are the schedule rays, `bool_point_in_solid_advance` against `_denom`, and a pair walk whose box-wide query passes extra pairs on to logged decisions.
- (c) A reading taken off the log picks between builds that differ, with a definite sign. The ledger forbids that.

None of the three is geometry. The measurement agrees: with the side reader's route off the record, 0 parted leaves across the cut, the tour and the corpus.

What changes for the person driving the document:
- **Seen:** a panic naming the node and step, and saying the kernel's replay disagreed with itself there.
- **Lost:** the rest of that drive's results.
- **Gained:** no refusal class whose mass means "the kernel's fault" in four consumers, and the defect cannot be priced and ignored.

**What it costs before the panic can land:** (a) and (b) must be closed first. That means the corpus parity test passing over the lane pairs, and the readers that try alternatives swept (point 3). Until then a mate document panics when driven. The panic waits on those fixes; it should not ship ahead of them.

**2. An escalation on a built node's log means the node's answer depends on a reading that was undecided over the box.**
- The driver's per-node rule ("the first escalation is the leaf's reason") is then right as stated.
- Keeping any other escalation off the log is the job of the reader that went on to answer. `Foot::on_carrier` leaving the gap's escalation after its clearance answered `Off` is a reader defect of the same kind as the side reader's route, and the gap-after-clear unit should drop it.
- An answering attempt and an abandoned one do not differ here. An attempt that answers definitely holds no undecided reading its answer depends on. Any escalation inside it came from a sub-reading it overruled, which is itself an abandoned attempt.

**3. The unit of account is the reader, made recognisable by a type.**
- Readers that try alternatives in turn go through one `k_stats` combinator. It runs each attempt in its own frame and drops a frame wholesale when its attempt is abandoned or its route is not the answer. It records the answer once (`answered`), and leaves the escalation on the node only when no attempt answers.
- The cast ladder's `detached` run plus `answered` is most of that combinator already.
- A reviewer then checks a new reader for one thing: whether it catches an undecided outcome outside the combinator. A census can count those catches, as `flagged_census` counts flagged sites.
- Each ledger row states its kind (abandons an attempt, picks among equivalent forms, feeds a report, fails the node). That stays the second list, for unlogged readings that are not attempts.

**4. One text.** I take the third report's "a question that ends unanswered" over "the scope whose answer it could change", which does not say where a scope ends; F41's caller scope shows the cost of that. I add the assertion clause and the taxonomy clause.
> "A leaf is decided when every question its build asked was answered by a reading definite over the leaf, logged or not. A reader that can answer one question by any of several sufficient readings owns its attempts: an attempt abandoned undecided is not the leaf's, and the reader records its answer once and no step of the route that gave it. A question that ends unanswered leaves its escalation on the node's log, and only such escalations are there; the leaf bisects (E6). An assertion's undecided bound is its own report (E10). A decided leaf whose record parts from the witness's with no decision turned is a kernel defect (the two arithmetics logged different work, or a reader recorded its route) and stops the drive naming the node and step (`[failure.taxonomy]` row 4)."

**Confidence.**
- Row 4: likely. It rests on (a) to (c) being every remaining cause, and on 0 parted leaves measured.
- "The answer is one fact": likely, on 3,192 + 300 + 4,144 equal members.
- The combinator: likely as the form. Its census is not run.

## For the orchestrator

- **The test that newly fails** (`every_predicate_a_subtract_logs_has_words_or_a_reason`) counts route predicates. It changes with the unit.
- **Before the `unreachable!` lands:**
  - the corpus parity row over the lane pairs, green;
  - the sweep of readers that try alternatives, through the combinator.
- **If Ev wants the panic sooner:** ship the typed `Parted` with the unit, and convert it to `unreachable!` once both are in. That is a sequencing call, not a second design.
