# The problem: how a person says that a part should come out of its mould, and hears that it does not

Read `docs/prompts/designer.md` in full first. It binds you. Then `CLAUDE.md`,
`docs/DESIGN.md` (the clauses this touches are yours to find; begin at
`[assertions]`, `[intent.checked]`, `[intent.statements]`, `[one-way]`),
`docs/DRAFT-DESIGN.md`, `docs/SELECT-DESIGN.md`, `docs/ERROR-DESIGN.md`,
`crates/editor-core/CHECKS.md`, and what the code does today.

**The need.** A moulded or cast part has to come off its mould along one
direction, the pull. Somebody designing one wants to know that it does, and,
after an edit, to hear that it no longer does. `docs/DRAFT-DESIGN.md` DR6
promises a checker for it. The kernel half of the work is understood, and is
being built apart from this question. What is not decided is how a document,
Python and the viewer say and show it.

**What the kernel will be able to answer**, of a body, a direction and the
tolerance:

- *Release.* A two-part mould opens along the direction exactly when every line
  along it meets the material in one stretch. That is a fact of the whole body.
  A face that leans the wrong way is not in itself a fault (a mushroom pulled
  along its stem releases), and two towers with an overhang between them do not
  release though no single face shows it. Walls exactly upright release.
- *Draft.* That each wall leans at least some angle from the direction. A mould
  maker asks for one or two degrees. It is a second fact: an upright box
  releases with no draft at all, and a box with a slot in its side and every
  wall tilted has draft and does not release. What it should mean where a round
  face turns over (a ball's equator is upright) is not settled anywhere.
- Each comes back proven, refuted with a witness (a line, the faces it leaves
  and re-enters by, where, and by how much), or not decided with the reason.

**What to answer.** What does a person write, if anything; where does the
direction come from, and the angle; what do they see in Python and in the
viewer when it holds, when it fails and when it is not decided; and what
happens on a part for which nobody asked. Which of the two facts are said, and
how, and what the second means at a ball's equator.

CHECKS DS8 names this checker, and it was written before parts of the design
that it now sits beside. Check its provenance and DR6's, and weigh them as your
page says.

**How to work.** Read only: build nothing and change nothing. Your checkout is
the one that your dispatch names; stay on `origin/main` there. Do not read the
branch `newverbs/release-check`, anything under `analysis/`, or another
designer's files: other designers weigh the same question at the same time. Say
nowhere which model you are. Your last message is the report, whole, at most
150 lines.
