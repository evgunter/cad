# Design question: what the embedding question certifies beside a corner that moves across a family

You are a designer. Read `docs/prompts/designer.md` IN FULL before
anything else; it binds you, and it says what your report is. This file
states the problem. The options are yours to find. Work alone: read no
other designer's branch or report, and message no session but the
orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`, with the
`send_message` tool of the `claude-code-remote` MCP server).

## Terms

- ε is the tolerance (1e-9 m at the default); *the band* is K·ε (K = 10).
- *The embedding question* (`topo::clearance::embedded`) asks whether a
  finished body's surface meets itself. It walks pairs of cells (chart
  rectangles) of pairs of faces, subdividing to a depth cap
  (`max_cell_depth`, 40) and a pair budget (65,536). It ends `Embedded`,
  or refuses typed (`Uncertified{…}` naming the faces, the shared part
  and the arm, or `Refused(Budget …)`).
- *The departure*: the arm of the question beside what two faces share
  (an edge, a vertex), where they meet and no distance can part them. It
  reads which way each face leaves what they share and signs each face
  against a separator (a plane, or the shared edge's graph) through that
  shared part. `[topology.tiers]` in `docs/DESIGN.md` states what it
  must establish; read that clause and its rulings, including PR 9619's
  two-level reading (ruled 2026-12-20).
- *A Sym value* (`geom_core::Sym<T>`) is a value carried with the
  expression that made it, read across a *family*: every member of a
  box of parameters. A body built at `Sym<Interval>` is the whole family
  at once, and a verdict on it is a verdict on every member.
- *The drive* (`editor_core::drive::bisect`) splits a document's
  parameter box into *leaves*. It halves the variable of greatest
  relative width when a node is `Indeterminate`, and asks each leaf
  whole. Its rules are ratified in `docs/ERROR-DESIGN.md` E6 and E7.
  Run `git log -S` on any sentence you lean on.

## What was measured

All of it is on the branch `embed/round-hole-notch-measure` (head
`4344589d91`). Read the row
`work/embed/a-round-hole-over-a-document-box-spends-the-pair-budget-on-the-departure-at-its-notch-corners.md`
there in full: its dated sections carry the tables, the traces with
file:line, and the ratified text quoted with its trail.

- **The document.** `editor-core`'s round-hole document: a unit square
  whose bottom side has a vertex at (0.5, h), so the bottom is a shallow
  V notch, with a round hole, extruded.
  - The caps are 1v1 and 2v1; the V's walls are 3v3 and 4v1. They meet
    at the notch corner (vertex 9v1 on top, 2v1 below).
  - The gate asks the embedding question over the family of h.
- **What refuses.** 10 of its 20 gate asks refuse `Budget{Pairs 65536}`
  at `Sym<Interval>`, 10–30 s each. All ten spend the budget at the
  departure beside the notch corner.
  - Both faces are presented there. The cap's cell holds every member's
    corner.
  - The separators through the corner (a plane, or the shared edge's
    graph) sign neither face. The corner moves with h, and the wall
    turns with it.
- **The spread is the members' own.** Member checks at 2,001 members a
  leaf find the enclosures 1.00–1.04× the members' own range. No reading
  reads the box twice. PR 9639 (which cured a sibling document whose
  refusal was such a double read) and PR 9642 (placement at the trim's
  certified error) move nothing here: the counts are bit-identical.
- **The leaves.** The drive cuts h geometrically, so each refusing leaf
  spans 4× in |h|. The corner's turn off straight runs from 0.45° to 28°
  across the refusing leaves, and varies 4× within each.
- **Narrower leaves.** Measured in a harness with the drive untouched:
  - leaves whose turn varies ≤2×, ≤1.25× or ≤1.05× certify none. They
    trade the budget stop for a typed depth-floor stop
    (`Uncertified{1v1, 4v1, Edge(14v1), Departure}`);
  - single-height leaves certify once their h spread is about the band
    or less: 1e-7 at 0.46°, 1e-9 at 13.7° and at 22.6°. Larger turns
    need narrower leaves;
  - over the document's box that is roughly 1e7–1e8 leaves.
- **Elsewhere.** A reviewer of PR 9639 found two more families refused
  the same way (`Refused(Budget Pairs 65536)`), each clear at every
  member:
  - a plate with a V notch whose tip moves ± 0.0005;
  - a plate with a square slot whose floor moves ± 0.001.

## The problem

Beside a corner whose vertex and walls move across a family by more
than the band, the embedding question cannot certify the family: not
whole, and not split into leaves of any practical width. The members
are clear, and each one alone would certify. As ratified (E6/E7), a
leaf that refuses on budget is refused mass, typed and priced.

What should the kernel's final state be for a family like this?
Questions this may involve (they are not the options, and the answer
may lie elsewhere):
- what a verdict on a family promises at a shared corner;
- what the departure reads where what two faces share is itself an
  enclosure wider than the band;
- whether the question, the drive, the representation of the family,
  or something else owns the case;
- whether refusing is the right final state.

## Deliverable

Your report, ≤150 lines, per `docs/prompts/designer.md` §5, sent to the
orchestrator with `send_message`. Never name your model in the report
or in a commit, and put no `Co-Authored-By` trailer on a commit. Push
nothing except to a branch `embed/design-moving-corner-` followed by six
random hex characters you generate now, if you need one for probes.
