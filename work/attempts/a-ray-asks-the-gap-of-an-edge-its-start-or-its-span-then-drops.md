---
id: a-ray-asks-the-gap-of-an-edge-its-start-or-its-span-then-drops
kind: issue
title: a ray asks the gap of an edge that its start or its span then drops
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: E
---


## The finding

`solid_contain::edge_meets` asks each crossed line edge's gap first, and
drops the edge afterwards where the ray's start lies past it or the lines
come closest past its end. A gap that straddles K·ε is logged and then
dropped with the edge, so an answering ray keeps an escalation of a
reading that its answer never used, and the leaf bisects. Never a wrong
certificate.

## Measured (2026-12-24, the band-reading lane, PR 10504)

Escalations beside an answer of the reader door, over four of
`editor-core`'s driven documents (the pocketed cut, the tilted cut at its
narrow widths and where it reaches the subtract, and the cut whose ray
passes an edge in band), counting the attempts that answered over one:

| the order | attempts | what they held |
|---|---|---|
| the gap first (the tree) | 96 | `Edge` 102, `Advance` 24, `EdgeSpan` 12 |
| the two filters first, as they log today | 356 | `EdgeSpan` 675, `Advance` 44 |
| the two filters first, read off the record | 0 | |

The gaps are enclosures such as `[0, 0.35]`: a box's edge that the ray
passes nowhere near its span. The filters first and logged is worse than
the tree, since every crossed edge is then asked where it is passed: the
cut whose ray passes an edge in band, which certifies in one leaf, runs
out of its budget.

## The fix

`edge_meets` reads the span through `k_stats::one_sided` since PR 10499.
Read the start through it too (`edge_gap::start`, which
`curved_edges::fold` also reads), and ask the gap after both. The third
measurement dropped those readings outright, and in the last two a test
stopped at its first moved pin, so they count what ran before it: the
none is a lower bound.

Beside it, and of the same kind:
`the-reach-margin-of-a-met-edges-root-sets-a-ray-aside-where-not-shown-would-do`.

## Measured on splits

- 2026-12-24 — **measured on the point-in-solid rays: it refuses leaves of splits that answer** (BOXFINISH, `boxfinish/a-second-cuts-ties-are-ties`). Plates with star-shaped holes, 1,600 draws split over a box by the drive's rule at ε 1e-9 (4096 terms, degree 128, `SymRules::shipped`, `SymRetry::kept_atom`):
  - 44 are open at `SolidPointRead::Edge` on main at 32621a4ac and 49 on that branch, 40 of them the same. Five certify on main and are open on the branch, four the other way. The branch builds the same bodies and stores their faces in another order.
  - **Traced on one**, seed 1 index 43, open on main at 32621a4ac (not on the branch as merged, PR 10682, and not on main since): the split answers, and two gaps are on the log, each to an edge whose line the ray passes in band 0.46 and 0.69 past the edge's end. `edge_meets` logs the gap and then drops the edge by its span, as this row says.
  - **Half the box does not decide it.** That one, a corner sliding ±2e-5, is open at half the width and clean at a sixteenth.
  - **The pose** (coordinates rounded to four places from the one measured, and not measured again as rounded): a plate of thickness 1, outline (-6, -4), (6, -4), (6, 2.2026), (1.202, 2.4), (-1.631, 7), (-6, 7), with the holes
    (-3.7557, 0.5681), (-2.5137, 0.8258), (-3.6933, -0.0484), (-3.0584, -1.4162), (-4.0587, -0.6154), (-4.9473, -0.6159), (-4.3808, 0.1276), (-4.8461, 1.6016)
    and
    (-0.2291, -0.8413), (-0.4229, 0.3459), (0.1527, -0.4066), (1.13, 0.1458), (0.545, -0.8923), (1.3365, -1.3706), (0.2655, -1.3062), (0.5385, -2.8427), (-0.1699, -1.7798), (-0.9739, -2.093), (-0.5382, -1.2189), (-1.4712, -0.711);
    the corner (-0.5382, -1.2189) slides along x; cut at (-0.8984, -0.1615, 0.5) by the normal (2, 1, 0.7914).
- 2026-12-25 — **the rounded pose does not reproduce it** (PR 10504). Rebuilt at topo's door from the numbers above (`extrude`, `take`, `split`; 4096 terms, degree 128, `SymRules::shipped`, `SymRetry::kept_atom`; ε 1e-9), the split answers with no reading open at ±2e-5, ±1e-5 and ±1.25e-6, on PR 10504 (`147a43d6ad`) and on main without it (`5c53033197`) alike. So it does not say whether that PR moves any of the 44: the pose with all its places, or the draw, is needed for that. The PR leaves the gap asked before the span, so nothing in it aims at them.
- 2026-12-25 — **on main it still holds 30 draws, and nothing else holds them** (main at da1eed6f35; the generator is `probe/star-plates` on `boxfinish/probe-star-plates` at 79d33c61a1, whose README lists 53 draws open on one tree or the other):

  | tree | certify | open at `Edge` | other |
  |---|---|---|---|
  | main | 23 | 30 | 0 |
  | main, the gap asked after the start and the span | 53 | 0 | 0 |
  | PR 10525 at 294579bf0e | 42 | 0 | 8 part at `OrderU`, 3 refuse `UnpairedLooseEnds` |

  - **Every escalation on the 30 is this one**: a trace of `edge_meets` found each a gap asked of an edge that its span then drops as past its end. None was dropped behind the start, and none was of an edge that is met.
  - **PR 10525 asks the gap last**, so it holds the fix. Its 11 others are not of this kind: `OrderU` and `UnpairedLooseEnds` went from the split with PR 10682, which that head does not have. Of main's 30, 25 certify on it and 5 are among the 11.
  - Open on main: 1:82, 1:101, 1:253, 1:267, 1:308, 1:361, 1:379, 2:14, 2:160, 2:177, 2:204, 2:286, 2:291, 2:297, 2:303, 2:305, 2:340, 2:382, 3:13, 3:110, 3:133, 3:237, 3:278, 4:29, 4:108, 4:114, 4:128, 4:233, 4:299, 4:321.

Done when: the 53 draws certify on a main that holds PR 10525, and a row
of the tree goes red where the gap is asked before the span.

## Closed (2026-12-25, PR 10525)

`edge_meets` reads the ray's start and the edge's span first, both by what
they show, and asks the gap only of an edge that neither drops. An edge the
ray passes past its end is asked no gap; one passed in band of its end waits
there, and is asked its gap where the count reaches it. The row
`an_edge_passed_beyond_its_end_leaves_no_gap_undecided` (`topo`,
`solid_contain/waiting_rows.rs`) holds the first over a box. The curved-edge
lane drove 53 star-holed plates of BOXFINISH's draw, one whole box each at
ε = 1e-9: 53 of 53 certify on this PR with main merged in (a4b166084da),
the 11 others above included.
