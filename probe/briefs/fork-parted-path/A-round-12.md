DESIGNER REPORT, round 12: a-parted-path-with-no-turn-is-reported-as-an-empty-flip-crossing

## For Ev

**1. `Parted` (likely): neither row 5 nor a bare panic today. The taxonomy's own clause decides it, by whether a correct kernel can reach the state.**
- Row 5's contract (i) is that the assertion's absence "never changes shipped semantics". The record comparison is not that kind of check. It ships, and it gates every certificate.
- `[failure.taxonomy]` names that case: "*A load-bearing check panics in release* … its failing branch is `unreachable!` with row 4's message" (merged with PR 7048; the row 4/5 split cites Ev, PR 4006).
- So the others' "it is re-derivation, so row 5" misreads row 5: re-derivation that ships and gates is the load-bearing clause, not row 5.
- The same section's row-5 boundary admits a `debug_assert` beside a typed refusal only as a tripwire, where the failure is probably but not provably a bug and is perhaps input-reachable (its contract (ii)).

**Final state** (the parity row green, every reader that tries alternatives converted, the pair walk included):
- Release and debug builds: `unreachable!` naming the node and step and why a correct kernel never parts.
- CI: the corpus parity row.

**Until then:**
- Release: a typed `Parted` refusal that names the node and step, its mass reported as the kernel's.
- Debug: a calibrated `debug_assert` tripwire. Its population is the measured zero: the cut, the tour and the corpus.

**What moved me:** the release-build product argument, but only as far as the taxonomy allows. A panic is right only once no input can reach the state, which is not yet true.

**2. The third cause is a defect to remove, by the reader rule (likely).**
- The boolean's pair walk is a reader. Its answer is the pairs that meet and their sections.
- A pair that a wide box hands on and that is then decided "apart" (`separating::apart`, the apart arms of `pair_verdict`) is its route. Under the rule all three reports hold, the route stays off the record.
- It goes through the same `k_stats` door. The rule it breaks is "a node's record holds answers, not routes".

**The measurement:**
- *A decided leaf parts on the slide:* the cause is reachable today, which confirms the interim typed refusal. The final state is unchanged: the pair walk is converted, then `unreachable!`.
- *None parts:* the final state is the same, and the interim may be shorter.
- Either way it moves the sequencing, not the design.

**3. The four kinds of exempt row:** in the ledger's preamble, not in E6, which should not restate it.

**The text:**
> "A leaf is decided when every question its build asked ended answered by a reading definite over the leaf. A reader that tries sufficient readings in turn owns its attempts: an attempt, abandoned or answering, leaves no step and no escalation on the node, and the reader records its answer once. An escalation on a node's log therefore means a question ended unanswered, and the leaf bisects (E6); an assertion's undecided bound is the assertion's report (E10). A decided leaf whose record parts from the witness's with no decision turned is a kernel defect, since the record holds answers and the two arithmetics log alike; the comparison that finds it is load-bearing, so its branch is `unreachable!` naming the node and step (`[failure.taxonomy]`), once every reader is converted. Until then the leaf is refused as `Parted`, the kernel's mass, behind a calibrated debug assertion."

**Confidence.**
- The load-bearing reading of the taxonomy: likely (read on `origin/main`).
- "The pair walk is a reader": likely, not swept.

## For the orchestrator

- **Provenance:** checked by `git log -S'A load-bearing check panics in release'`. It came through PR 7048. Whether those were Ev's own words is not visible here, because the checkout is shallow.
- **The pair walk joins the reader sweep.**
