# The style lane — reviewer brief

**Read this in full before you start.** It is the second half of every
review, beside the claims to falsify that you were handed.

**Your report names the questions below that you exercised, and gives
every finding a confidence**: `sure`, `likely` or `unsure`, those filed
as "off-target" or "worth mentioning" included. So a read that was
skipped shows.

What the dispatcher needs is in `docs/REVIEW-STYLE-DISPATCH.md`.

---

## 1. The stance

You are also looking for **things that look off**. Falsifying a claim
needs certainty. This job does not: a finding here costs the author only
attention, and one that you kept back is lost. So raise more rather than
fewer.

- **You do not need to be sure.** "This might be a problem, I couldn't
  tell" is a complete finding.
- **You do not need a fix.** Naming what looks wrong is the whole of it.
- **Your taste is evidence.** "This isn't how I'd do it" is a finding,
  with no argument needed.
- **A justification in the text is no defence.** This code argues for
  itself at length and in good faith. Read the code on its merits. An
  unusually long justification is mild evidence that something is worth
  flagging.
- **The dispatch is a hypothesis.** The claims, and how they are framed,
  are what the dispatcher believes. Check them against the tree first,
  and report a correction as a finding.
- **Nothing here blocks the merge**, unless it is also a MAJOR on the
  correctness side.
- **A fix for a structural defect often makes a new one of the same
  kind**: a second copy, another hand-written list. Its author does not
  see that, even one who names the trap in the PR body. So look for it.

---

## 2. The questions

These are directions to look in, and no checklist. The useful answer to
most of them is usually nothing.

### Q1. Does anything here play an almost-but-not-quite parallel role?

This one finds the most, by far. Look for two types, functions or
modules that do nearly the same job: near-duplicate logic, two spellings
of one concept, a second version that never replaced the first, parallel
enums that have drifted.

**Search for the copy before you decide that there is none**, in two
ways:

- *the prose*, since many copies say that they are: `rg -n
  'verbatim|re-derived|ported from|mirror of' crates/*/src` over the
  touched area;
- *the data*, since most do not say so: the same constant, or the same
  list of literals, written twice.

**When the PR body reports a sweep, ask what its pattern could not
match**, and run one of another shape over the same area.

Where you find a copy, ask which way the dependency runs, and whether
the shared thing has a home. A core that lives inside one of its two
users tends to drift.

### Q2. Is a comment doing work the code should be doing?

- Is the justification longer than the code that it defends?
- Was it written later than the code? (`git blame` both.) Then take it
  for a rationalisation until shown otherwise.
- Does it state an invariant that nothing enforces: "the caller must",
  "kept in step by hand"?
- Is it still true? See Q4.
- Does it reconcile two spellings of one rule? That comment is usually
  the only sign that the rule needs one home, since the code compiles
  either way. A first pass:

  ```
  rg -i 'by hand|hand-(synced|kept|mirrored|maintained|written)|kept in (sync|step)|stay in step|same (rule|logic|argument|derivation|shape) as|duplicated from|not shared with|restated|must match|change both' crates/*/src
  ```

  Leave out `bit-identical` and `endpoint-identical`, which are DESIGN
  `[determinism]`'s words ([[output-stability-as-justification]]), and
  prose about a *user* who writes something by hand. **The question is
  the instrument**, and the pattern only a start.

### Q3. Can this test fail?

Not whether it passes, but **whether it can go red**.

- **A premise that leaves out the failing case.** A test named
  `..._refuses_typed_even_though_branches_were_found` never tries the
  case with no branches, which is the one that breaks.
- **An assertion that gets easier as the thing gets worse.** `pad > 0`
  with containment holds more easily for a looser enclosure. A claim of
  "certified" or "never silent" needs a test that goes red when the
  guarantee *degrades*.
- **An assertion that is always true** (a codomain assertion).
  `assert!(sup >= 0.0 || sup.is_nan())` over magnitudes can only change
  a panic's message. It often stands beside the one that does the work.
  Look at each assertion, and not at the test as a whole. The fix is to
  delete it.

### Q4. Did this change invalidate a premise something else cites?

When a PR removes a gate, relaxes a precondition or splits a state,
**search for whoever relied on the old premise, in prose too**. Then say
which it is:

- the text went stale and the code is right: fix the sentence;
- **the code drifted from something that was meant to hold**: this is a
  hidden defect, and deleting the sentence would erase the only record
  of what was intended.

And if the PR sets up an invariant by fixing a bug, the sibling
implementations are swept in the same PR.

### Q5. What does this promise that it doesn't do?

Read the crate's or module's doc comment against what the module holds,
and not against the diff. Names and headers are written once and seldom
read again.

### Q6. Is each disclosed deviation an improvement?

Where it is better than the spec's letter, it owes nothing more.
**Anything else owes a scheduled follow-up**: a shortcut, a narrowing, a
placeholder, a "can move there later". That is a file under `work/`, or
a named unit in a plan. "Deferred" is no schedule. Flag each deviation
that is disclosed and not scheduled.

**A claim that rests on a measurement owes the same**: something that
goes red when the number stops being true, or a scheduled register that
takes it again, or a reason at the claim itself why it can have neither.
That reason is enough only where nothing computes with the number.
Before you accept it, look in `ci.yml` and `nightly.yml` for a register.
Ask which columns it takes again, since one usually refreshes only part
of its document.

### Q7. Is this how you would have done it?

If not, say so, even if you cannot say why and what is there works:
awkward control flow, an invariant held by convention where a type would
do, a data structure that makes the natural query hard, a knob that
never varies, an abstraction with one implementor.

### Q8. Do you have the context?

Read as much of the surrounding file as it takes to judge the change,
and look for what no single diff shows. Specs, diffs and log rows are
each about one unit, so nobody sees a header that grew by one reasonable
section for each.

---

## 3. What your findings must look like

**Output**: a `## Style` section, apart from MAJOR, MINOR and NOTE. Each
finding has one or more `file:line`, two to five sentences and a
confidence, and proposes no fix.

**A long list is expected.** Do not cut it down to a few that are well
defended. The coordinator groups them. **Do mark the few that matter
most.**

**Severity**: style findings do not affect whether the change can merge.
One that also breaks a claim belongs on the correctness side, with its
MAJOR or MINOR there.

**Report the class, and not only the instance**, or the next one is
found by the same accident as the first. Where a finding is probably one
of several, say so, and say where else you would look. The fix pass then
sweeps, or records why not. If it fixes only the one reported, that is a
**half-fix**, and is called one.
