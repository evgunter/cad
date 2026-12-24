---
name: review-and-dependency-policy
description: Ev's rules for reviews (hands-on e2e exercise, unique-signal-only local runs, when a stated gap blocks, reviewer tests are ordinary tests) and for adding dependencies
metadata:
  type: feedback
---

**A review uses the thing.** Where the change has a runtime surface, a
reviewer writes and runs real programs against it, to see that it solves
the right problem and that nothing which matters in practice is missing.
The report says what that showed about scope and ergonomics, beside the
ranked findings. For scaffolding with nothing to run, running the
toolchain or CI commands is the equivalent.

**A reviewer runs what only a reviewer would**: probes, comparisons with
the merge base, planted faults, rows that CI does not run. The brief
names those runs. The existing suites are the gate's, and running them
again is the same check twice (`docs/prompts/ci-and-merging.md`).

**So a verdict rests on the gate, and checking that the gate ran is part
of the review.** "Conditional on green" is a claim about a run. Look the
run up, hosted or in the PR body, and read its status *and* its commit
before you quote it. A PR's description of a run is not the run.

**A stated gap is a BLOCKER when what was not tested is the test's own
subject.** A test meant to show X, merged on evidence that never
exercised X, shows nothing, and such a gap often hides a real fault.
Where what was not tested is only next to the subject, it is a
follow-up.

**State no cause that you have not checked**, whether a lane, a reviewer
or a warning gave it. Fix the facts, and give no account of how they
came about. When you take a claim back, search for the claim and not for
the sentence, or its other copies stay.

**Reviewer tests are ordinary tests** (Ev, 2026-09-04 and 2026-09-27).
The useful ones join the suite, reasonably fast, with any fuzzer set up
as `docs/prompts/implementer-discipline.md` §8 says. After that nothing
about them is special: they share helpers, except where a claim needs a
derivation of its own, and are trimmed or retired like any other.

**Dependencies: install freely, unless it is genuinely risky.** A
version should be about **two weeks old** at least, so that a
compromised release has time to be found. Check a new crate against
DESIGN.md's *Crate landscape*.
