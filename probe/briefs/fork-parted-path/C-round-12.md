DESIGNER REPORT, round 12 (label C): what `Parted` is

## For Ev

**I hold my round-11 answer (likely): a debug assertion, and in a shipped build the leaf is refused as `Parted`. Not a panic.** The agreed list is right.

**Terms.** *Parted*: a decided leaf whose record of decisions differs from the nominal run's with no decision answered the other way. *Row 4 / row 5*: DESIGN `[failure.taxonomy]`'s two rows for kernel bugs, "observable in a branch" (`unreachable!`) and "detectable only by re-derivation" (`debug_assert`). *Drive*: the tolerance study over a box of parameter values.

**1. Why row 5, and whether the case for a panic answers me.**
- *What the rows are.* Row 4 is a state a piece of code sees in its own control flow: a branch that cannot be taken. Row 5 is a state no single run can see, found only by doing the work again and comparing. A parting is the second by construction: neither the nominal run nor the leaf's replay is wrong in itself, and the fault exists only in their comparison. E12 already files a disagreement between two derivations under row 5 by name, for the same reason. (Who wrote the two rows I could not read: this checkout is shallow and `git log -S` returns only merge grafts. I rest on the rows' text.)
- *What a drive is to the person running it.* It is a report over thousands of leaves, and its contract is that every leaf lands in exactly one bucket and nothing is dropped. A panic drops everything, including the leaves that certified, because of one leaf.
- *The argument for the panic* is that a refusal class meaning "the kernel's fault" gets priced and ignored. That is true of a class nobody is made to look at. The assertion answers it where it matters: any parting on any test document fails the build, naming the node and step. And the panic's own proposer makes it wait until the first two causes are closed and ship as the typed refusal meanwhile; a final state that may not ship until the thing it guards against is gone is the assertion's job, done later and more expensively.
- *The final state.* Release: the leaf is refused `Parted`, node and step named, its share reported as not proven and as the kernel's, and the rest of the study stands. Debug: the assertion fails at the comparison. CI: tests run with assertions on, so a parting on any test document is a red row; a row that plants one on purpose pins the release behaviour.

**2. The third cause** (a box-overlap test hands on a pair that one run examines and the other prunes). In the final state it is a defect to be removed: it breaks the rule all three reports now hold, that a record holds answers and not routes, and what removes it is the same repair in another place: the decisions taken about a pair that ends "apart" are the route of a search, kept off the record, with the search's answer recorded. Until that is built it is something a correct kernel does.
- *If the measurement finds a decided leaf that parts this way:* `Parted` is reachable by a document on today's kernel. The assertion must not land before that repair, and the typed refusal is all there is until then. It also shows the count of zero was a property of the documents measured.
- *If it finds none:* nothing changes in the design; the assertion can land with the unit, and the third cause stays a row to close by reading, not a known hole.

**3. The text.** The four kinds of exempt row belong in the ledger's preamble, and E6 does not restate them: they are a rule about one door, E6 is about what a leaf claims, and the door will have fewer uses once readers go through their own. The one text:

> A leaf is decided when every question its build asked was answered by a reading definite over the leaf. A reader that may answer one question by any of several sufficient readings owns its attempts: it records its answer once, and no step or escalation of any attempt reaches the node. A question that ends unanswered leaves its escalation on the node, and the leaf bisects (E6); an assertion's undecided bound is the assertion's report (E10). A decided leaf whose record parts from the witness's with no decision turned is a defect of the kernel: it fails a debug assertion, and in a release build the leaf is refused as `Parted`, naming the node and step: not proven, the kernel's, never a flip.

**Confidence.** Row 5 over row 4: likely. The third cause is removable by the same repair: likely, unbuilt. The text: likely.

## For the orchestrator

- **Nothing moved me this round;** I read both round-11 replies and `[failure.taxonomy]` again. The provenance check the brief asks for could not be made here (shallow checkout); if it matters, run `git log -S'detectable only by re-derivation' -- docs/DESIGN.md` on a full clone and put the result in the PR body.
- **Sequencing I would hold to:** typed `Parted` and the reader door ship as one unit; the assertion lands in the same unit only if the sliding-body measurement finds no parting, and otherwise after the pair search's steps leave the record.
- **One row to add with the unit:** a test that plants a parting (two runs made to log different work at one point) and pins both halves: the assertion fires under debug, and the release path refuses that leaf alone and certifies its neighbours.
