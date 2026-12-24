---
id: a-contact-reads-mixed-by-how-its-cover-was-cut
kind: issue
title: Whether an edge's contact reads Mixed, and which two pieces are recorded, turns on how far the cover halved, so a box can say Mixed where its member crosses
status: open
opened: 2026-12-24
priority: P2
cost: M
refs: [a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps]
---

Found on the draws of PR 10533, which cures the same fault for a crossing and
leaves this one. Main reads the same classes: the PR changes no answer.

## What

`contact::decide_cover` (`crates/geom-brep/src/contact.rs`) answers `Mixed`
at the first two neighbours that disagree, and records those two. Both turn on
how the cover was cut.

- **The class.** An end piece that a member reads whole, as a crease closing
  there, a box may have to halve. The half at the end can be so short that all
  of it lies within the band. It reads a touch, and beside a crossing the edge
  is then `Mixed`. Neither run holds an escalation, and they answer two
  classes.
- **The record.** Where a box and its member both answer `Mixed`, the two
  pieces that disagree need not be the same two: an end's reading for the one
  can be a crossing for the other.

## Measured

250,000 drawn covers of one or two pieces, each read over a box and at one
member of it. The coefficients are drawn about the band's edges, so the rates
are not a body's. Pairs whose records differ with nothing left open:

| Box / member | Drawn | Differ, nothing open |
|---|---|---|
| crossing / crossing | 15,821 | 0 |
| touching / touching | 23,753 | 0 |
| a jump of sign / the same | 300 | 0 |
| mixed / mixed | 26,966 | 5,416 |
| mixed / crossing | 68 | 68 |
| mixed / a jump of sign | 277 | 194 |

One of the mixed / crossing pairs, on one piece at an arm and norms near one:
the sine's coefficients are zero twice, then about 1e-8 for three, then about
1e-9, then −0.44, then zero. The member's two ends close (`EndOrder` twice).
The box records two readings of a touch and a crossing.

## What it costs

Read from the code: `Mixed` refuses the edge, so a leaf that says so where its
witness crosses is refused, with no escalation to split on. Where both say
`Mixed` both refuse, and only the refusal's words can differ.
**No document was seen to do either.**

## Before building

EMBEDSMOOTH's
`a-closing-creases-end-read-concedes-an-in-band-stretch-longer-than-eps`
rewrites this reader's ends on a ruling of Ev's (PR 9884): a station in an
end's approach refutes nothing. That may cure the class; run the draws again
after it.
