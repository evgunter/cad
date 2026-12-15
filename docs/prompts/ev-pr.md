# Writing an `[ev]` PR

Read this in full before you open or rewrite an `[ev]` PR. A designer
reads it too and keeps it in mind, since the orchestrator writes the PR
from the designers' reports (`designer.md`, "The report"). When to open
one is "Asking Ev" in `CLAUDE.md`; this is how it reads (Ev, PR 9304,
2026-12-14).

**The principle: Ev decides from the PR alone, so what reaches Ev is a
question of design with its reasons.** Ev knows `docs/DESIGN.md` and its
principles and reads carefully. Unless you know otherwise, assume Ev
has not seen your session, the thread before this one, the code you
have open, or the words your lanes coined this week. Everything below
is that principle applied.

## What to ask

- **Ask about the rule, not the detail.** A question about a constant,
  a guard, a field or one case, put without the rule it serves, cannot
  be answered: Ev does not know what it refers to. State the general
  rule behind the change and ask about that. The detail then follows as
  today's means of meeting it (`CLAUDE.md`, "Working style"). If you
  cannot state a rule the detail serves, the question is not ready.
- **Ask only what needs Ev.** A choice that is easy to change later and
  whose consequences are plain to see is yours: take the option you
  recommend and log it.
- **One numbered question per decision**, each answerable in a word,
  and say what you will do on each answer.

## What each decision carries

In this order. The first is what Ev reads if Ev reads nothing else, and
Ev should not have to read into the body to work out why a choice was
made: each decision's reason stands with it at the top.

1. **The proposal as one plain sentence**, in terms of what the kernel
   does or what a user sees. It is the sentence Ev would otherwise
   write back to you to check they had understood.
2. **The setting**, in two or three sentences: what the thing is, what
   happens today, and what is wrong or undecided. Where an earlier
   ruling bears on it, quote it with its PR number and say whether this
   builds on it or changes it.
3. **The design principle it follows from.** Name the clause
   (`[one-way]`, `[loud-failure]`, …) and say how the proposal follows.
   Where it seems to conflict with an existing clause, or to repeat
   one, say so and say which gives way. If no principle covers your
   reason, consider whether one is missing, and propose it as a
   decision of its own. That should be rare: more often the reason
   falls under a principle you have not connected it to, or is not a
   reason.
4. **Why it is right**, as a property of the final state: what it
   makes true, and what it makes impossible. The cost of getting there
   (churn, re-baselined goldens, a migration) argues neither way, since
   nothing here is deployed.
5. **The alternatives**: every other coherent state, including leaving
   things as they are where that is coherent, and the reason each
   lost, stated so that Ev could disagree with it. If there is none,
   say so.

## How it reads

This section holds for anything written for Ev (an ordinary PR body, a
report in chat), not only for an `[ev]` PR.

- **Define every term** where it first appears, or use the plain
  description in its place: a project word, a type or function name, a
  label coined in the session ("option B", "arm 2"), and an ordinary
  word used in a special sense ("the line", "told"). Prefer the
  language of differential geometry for geometric ideas, define
  CAD-industry terms on first use, and do not simplify the mathematics.
- **Put every step of an argument on the page.** Where a conclusion
  needs a fact from the code or from an earlier thread, state the fact.
- **A sketch where a sketch is quicker.** When you describe a geometric
  situation, or anything else a picture would explain faster than the
  words do, consider adding a quick diagram, said to be a sketch if it
  is one. Text that reads well as text stays text. Today an image
  reaches a PR as a file on a branch that never merges, embedded by its
  raw URL at that commit.
- **One worked example where the case is subtle**: a concrete input,
  what happens to it today, and what would happen under the proposal.
- **Evidence goes behind one pointer.** Measurements, corrected
  numbers, filed defects, tracker state and how you got here belong in
  the program's `log.md`, linked once. A number is in the body only
  where a decision turns on it.

Length is not the hazard. What is missing from the top is.

## The diff

The PR asks its question by editing the doc it concerns. The edited
text states the principle first and marks each detail as today's means.
It gives the criterion in place of a list of cases: if you are listing
cases, look for the rule that generates them. And it sits at its doc's
level: `docs/DESIGN.md` holds design, not one module's or one screen's
detail.

## Keeping it current

- **The body always stands on its own.** After an answer or a change
  of plan, rewrite it in place, so that someone who reads only the
  body knows what is decided, what is still asked and what changed.
  Keep the numbers of the questions Ev has answered against, and say
  in a comment what you changed: an edit to the body announces
  nothing.
- **`[ev]` is in the title exactly while an answer from Ev is
  wanted.** Take it off once the answer is in, and while the PR is
  held for something else.
- **Ev's questions probe the reasons; they are not a lean.** Answer
  with the reason, or with what the question showed to be missing.
  Change the proposal only on an argument you can state without
  reference to the question.

## Before you open it

Read the body as Ev will, with nothing else open. It should already
answer each of these:

- What does each word here mean?
- What is this about, and what happens today?
- What is the underlying rule, and does it generalise?
- Why is it necessary? What goes wrong without it?
- Why this and not the alternative?
- What exactly am I being asked?
