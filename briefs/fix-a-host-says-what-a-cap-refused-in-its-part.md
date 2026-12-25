# Fix pass: PR 10972, a host says what a cap refused in its part

The review: `briefs/reports/review-pr-10972.md`, APPROVE-WITH-FIXES at `88be6e1cc8c`; its rows are on `scalar/review-part-caps`. The mechanism stands. The branch is yours again: merge the rows and main into it.

## The findings

- **1, take as text, with a note.** `OffsetFitError::IdleAtWall` answers `capped() == None`, and a larger factor can answer it, so one silence that moves with the factor is left. It is rare, and what mends it is ATREST's `a-host-says-nothing-of-what-a-part-refuses-outside-its-product.md`: a host that says a part's other refusals says this one too. So:
  - your note on that row says that some of what is left there moves with the work factor, names `IdleAtWall`, and quotes the row in `a_cap_reached` that pins it;
  - the doc of `cap_readings`, the PR body and your closed row claim what the code does: the nodes whose refusal *is* a reached cap. The sentence "a function of the document and move with no factor" goes.
- **2, take: the page says what follows, and no more.** `[failure]` gives that what a cap kept from being looked at is not known, and that the host says so. Which nodes, and under which check, is what ATREST's row has under "To decide", and for the model's refusals it stays open. Write the bullet as the principle in one sentence, and then the present means marked as such ("Today: one could-not-look finding for each node that a cap refused, `AtRestEvidence::CapReached`"). The note on ATREST's row says that this does not decide its question. The code stays as it is. So nothing here waits for Ev.
- **3, take.** The one node with no output is an assertion. Read what a host is told today of a part's assertion that refused, and give that as the reason. If the answer is "nothing", then `doc.first_output(node)?` would drop a capped one without a word: no assertion refusal is capped today, so make the arm say that out loud (an `unreachable!` with its reason, or a finding that needs no output), and never a silent `?`. The older doc on `NodeErrorKind::carried` with the same picture goes with it.
- **4, take the three rows.** They cost 197, 13 and 46 s. If two of them can read one evaluation, let them. They are for the slow list.
- **5, take if the chain is at hand.** Where the refused node is an instance, the sentence names the node whose work ran out, by `carried_chain`. If that needs more than handing over what the refusal has already, leave it, and say so in the body.
- **6, the words only.** The finding stays, also where nothing reads the node. Its headline says what happened (a node ran out of its allowed work) and not a consequence that may be false.
- **7, take.** In Python the evidence gives the `ReachedCap`, as `EvaluationError.capped` does, with a test. If it turns out to be more than a property on the class that is there, file it (P3) and stop.

Claim 6's remark goes in the body: a lost assertion makes a coincidence row loud at the host's severity, so with that check at `error` a cap can turn a pass into a refusal. It is loud, so `[failure]` allows it. That the finding does not say which overlap a cap un-quieted is left on purpose; the body says that too.

## Style

Take: the texts that `CapReached` makes false ("the census could not look", the viewer's badge, the docs of `CarriedAtRestFinding` and of `CheckEvidence::AtRest`), and only those; the stub's `census` beside its twin in `py/assembly.rs`; one door for "refused, and at a cap" in `cap_readings`; the two long doc lines.

Not taken: a type for what only an instance can hold; the row's `contains`.

## Checks

The rows of this unit, the reviewer's three with them; `editor-core` fast; the Python suite; clippy on `editor-core`, `pncad-py` and the viewer; the gates; the doc gate if a doc link moved. Do this before the rest of your queue: it closes a P1 row. I read the delta and merge.
