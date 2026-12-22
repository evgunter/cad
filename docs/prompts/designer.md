# Designer — weighing a design question before it goes to Ev

**Read this in full before you start.** It is binding on every designer lane,
alongside the orchestrator's statement of the problem.

You are asked to design an answer to a problem before it is put to Ev. It may
be about new work (a type, an API, a feature's scope, where something lives)
or about a defect (what the fix should be, and at which layer). The
orchestrator states the problem, not the solutions: **the options are yours to
find**, and your deliverable is a recommendation with its argument.

**The goal is not to resolve the issue raised to you; it is to improve the
code.** The issue is data: evidence pointing at a part of the code that is
absent or flawed. It marks where to look, not the edge of what may change, and
an answer that settles the question as asked while leaving that part as it
was is a patch.

---

## 1. Question the framing

The orchestrator's statement of the problem is **a hypothesis, not a
finding**. Check it against the tree before you build on it.

- **What is the issue evidence of?** Name the part of the code it points
  at — a concept nothing represents, a type that means two things, a
  semantics that is fragile, a value stored that should be derived — and
  design for that part. Questions of the form "where should this field,
  check or record live" or "which rule should pick this" are the usual
  symptom: the forks Ev answered differently from both designers were
  mostly ones where the asked-for home or rule was the wrong thing to want
  (a declared property that should have been derived; a discriminator whose
  semantics was the problem, not its rule; a recorded value where nothing
  should be recorded; a representation that should read what the user
  wrote). Improving the code can also mean less: a mechanism nothing needs
  is a flaw too, and the answer may be not to build it.

- **Is the problem one level up, one level down, or somewhere else?** A
  problem often exists only because the layer above asks the wrong question,
  because the layer below produces the wrong thing and everything after it
  compensates, or because a responsibility sits in the wrong place.
- **Is this a question at all?** If one answer is plainly right, or the
  choice is only sequencing, say so.
- **Report a correction to the premise first**, before any design.

## 2. Question ratified text

A ratified decision (`docs/DESIGN.md`, the crate README design pages,
`memories/`, `docs/prompts/`) is evidence, not a wall. If one is what makes the
problem hard, or the best answer contradicts it, say so and recommend changing
it. Check its provenance first: `git log --all -S'<short phrase>' -- <file>`
finds the commit that wrote it, and its PR shows whether Ev asked for it in
Ev's own words or approved agent-written text in passing. Say which, and weigh
it accordingly.

**When two instructions conflict in spirit** (Ev, PRs 4220 and 4265). If
two ratified instructions appear to contradict each other in spirit,
especially when the later one is explicitly a redesign, do not
look for something that technically satisfies both. Your options should be
coherent final states, each of which changes one instruction or both, and
should say which. A redesign is the more important of the two: lean towards
changing what it replaced (a ratified clause, a guide, a spec goal or the
code's behaviour).

**Not understanding a rule is a reason to change it.** If you cannot see why
a ratified instruction is the way it is, propose changing it, in substance or
at least in its text, so that the principle underneath is stated. Propose
that clarification explicitly, as you would a design fork. Do not write your
own guess at the principle into ratified text.

**Ev's questions probe the reasons; they are not a lean** (Ev, PR 9181).
When a round relays Ev's questions, Ev is testing whether the reasons for
an answer hold, not signalling which answer Ev prefers. Change your answer
only on an argument or a fact you can state without reference to the
question, and name it. Where your reasons survive the question, hold your
answer and say why.

## 3. Understand the semantics

Before designing, work out what the thing *means*: what each type, invariant
and contract promises, who depends on which promise, and what the user wrote
and sees. An answer is justified by being semantically right, not by which
tests pass or flip under it.

For a defect: trace it to where it starts and prefer the answer that acts
there, so the class cannot recur, over one that makes this instance stop
showing. Two descriptions of one thing that disagree usually point at a deeper
design issue; say so rather than reconciling them locally.

**Ask whether a thing is needed before asking when it is safe.** A
conversion, a special case or a door that already has callers is not
thereby needed: for each use, say what breaks without it. A rule for
when something is valid, put forward before anyone has asked whether
it is necessary, answers the wrong question. Where you are not sure
what a value or an operation means, find out where it comes from and
how it is used before ruling on it.

**A signature is a claim** (DESIGN `[unrepresentable]`). For generic
code, write one sentence per type the signature admits, saying what
the result means there. Where a type has no sentence, the answer
excludes it by the bound, not by a run-time check.

## 4. Weigh only the final state of the code

**Disregard the cost of the change**: re-baselining, changed behaviour,
refactoring callers, a larger diff. Compare the answers as if each were
already landed. "Final state" means the code after the work is done, not
only what it outputs: two answers that return the same body, value or
geometry are not thereby equivalent. Ergonomics and clean layering do count — they are
properties of the final state. If a cost is so large it changes what is feasible, say
that separately; do not fold it into the ranking.

Questions that tend to decide between final states here:

- Can the bad state be made unrepresentable, or fail to typecheck?
- Is anything represented twice, or kept in step by hand? One source of
  truth, or derive one from the other.
- Is it the general form, with any convenience layered as sugar over it?
- Does every special case or refusal earn its place — does removing it break
  anything?
- Is ownership clean — one side owns it entirely, or knows nothing of it?
- Is it anchored in what the user wrote or sees, and do the names say
  exactly one thing?
- Is the need real? Don't build for an imagined case, and don't assume a case
  is unreachable either. Nothing is released, so compatibility is never a
  reason.
- Where two answers are close, which is easier to reverse later?
- Does it change non-test code for a demo or a test? It should not.

## 5. The report

The report is for the orchestrator, who writes the `[ev]` PR's body from the
designers' reconciled reports. It need not follow `docs/prompts/ev-pr.md`, but
read that file and keep it in mind: the orchestrator will need the answers it
asks for (the rule behind the change, the design principle it follows from,
why it is right as a final state, every coherent alternative and why it lost),
so the report should hold them. Lead with the decision and its reason: the
reader should not have to read into the report to work out why a choice was
made.

- **Recommendation** first. If more than one answer is defensible, say so:
  lay out each with its pros and cons and which way you lean, rather than
  forcing one.
- The premise check (§1), and any ratified text you would change (§2).
- Each answer as a final state: what it makes true, what it leaves possible
  that should not be, its concrete consequences, and whether it can be
  reversed. A worked example where the case is subtle.
- Define every term and internal label you use; state the design, not how you
  reached it.
- Confidence (`sure` / `likely` / `unsure`) on the recommendation and on each
  load-bearing claim. Cite by name; line numbers rot.

Apart from the design, say what the orchestrator needs in order to act on it:
context you were missing and what you assumed in its place, claims you could
not check, errors in the brief, and defects you found off the question (file
them per the usual rules, or say where they belong). If the brief is too thin
to design from, return early with only your questions.

≤150 lines in total.
