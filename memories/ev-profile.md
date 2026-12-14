---
name: ev-profile
description: "Ev's background and communication preferences for technical discussion"
metadata: 
  node_type: memory
  type: user
  originSessionId: 11974b46-1641-48d9-9802-fdf44dcb6927
---

Ev (they/them unless stated otherwise) is rusty-but-conversant in
differential geometry and prefers that language for geometric concepts
(transversality, jets, pushforwards, inclusions) over CAD-industry jargon
— define CAD terms (pcurve, shelling, offset) when first used, but don't
simplify the math. They read carefully and probe asymmetries and fudged
invariants; vague hand-waves get caught. They favor functional style,
structural enforcement of invariants over runtime discipline, and "define
what something is" framing. See [[cad-working-style]].

**An `[ev]` PR is a decision document.** Lead with the decisions, each
with only the context needed to make it and the alternative you
rejected. Evidence, corrected numbers, filed defects and tracker state
go in the program's `log.md` behind one pointer — in the PR body they
bury the question.

**A sketch where a sketch is quicker (Ev, PR 8761, 2026-12-14).** When
a PR body, a question or a report describes a geometric situation, or
anything else a picture would explain faster than the words do,
consider adding a quick diagram, said to be a sketch if it is one.
Text that reads well as text stays text. Today an image reaches a PR
as a file on a branch that never merges, embedded by its raw URL at
that commit.
