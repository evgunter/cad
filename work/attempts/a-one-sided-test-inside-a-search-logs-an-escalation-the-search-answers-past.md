---
id: a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past
kind: issue
title: a one-sided test inside a search logs an escalation the search answers past
status: closed
opened: 2026-12-13
closed: 2026-12-24
pr: 10499
priority: P1
cost: H
branch: attempts/one-sided
pr: 10499
---


## The finding

Inside a ray's walk several searches ask "is this piece proved
clear?". Proved prunes the piece; anything else halves it or takes the
general reading, which holds whichever way the test would have gone.
Asked through the classifier, "not proved" is logged as an escalation
the search then answers past, and the test's verdicts put the search's
route on the record (a box halves a piece the nominal value proves
clear whole, so the two records differ in length with no decision
turned). Weighed on PR 9097: this is DESIGN `[verdicts.consumers]`'
lane choice, "A lane choice records nothing".

## The unit (second of four; needs no ruling; waits on the reader door, PR 8457)

- A door in `geom_core::k_stats` that answers proved / not proved and
  records nothing.
- Through it: `on_carrier::walk_kept`; `curved_edges::passes`;
  `line_patch::within` and `row_parity`; `spline_face::isolate`;
  `first_count_as`'s `before` (a catch inside attempts that the
  census's `nested` pins do not list today; list it or close it
  first); `edge_meets`' span reading where its far bound overtakes the
  near one.
- The same searches serve Booleans and sections outside the reader
  door, so their routes leave those records too: say in the PR which
  pins moved and why.
- What stays possible and should be said at the door: a site that
  reads "not proved" as "false" is silent, as a lane choice is today.
- Acceptance: every `nested` line but `vertex`, `edge_meets` (gap) and
  `fold` is gone from `scripts/gates/reader-door-catches.counts`.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).

## What rests on `walk_kept` (2026-12-23)

`geom`'s restart (`Curve3::restart`, `on_carrier.rs`) rests on two things
about that walk, whatever door its test goes through:

- **It stops at the first piece, in parameter order, that it does not
  clear, and every piece before it is cleared past the band's
  escalation.** So two lanes' restarts, held from their kept pieces'
  starts, stand on one stretch and answer at one place. A walk that
  skips a piece, or clears one on less than that, ends the argument.
- **An undecided piece it stops at is an escalation still.** `Span`'s far
  foot and the on-carrier refusal both read "kept, undecided" as no
  answer; a test that answers only proved or not proved has to keep the
  escalation of the piece the walk stops at.

(BOXFINISH foot-reading lane)

- 2026-12-24 — **Dispatched (ATTEMPTS), letter H, single and full.**
  `k_stats::proved` and `step` landed since this was written (PR of
  2026-12-23) and may be the door asked for here. They drop the escalation
  and keep the verdicts, where this row wants nothing recorded: settle
  which is right outside the reader door before adding another. The counts
  file is gone (the gate now compares with its base), so the acceptance
  reads: no `// reader_door:` marker is left at the listed sites. Single,
  because the door exists or nearly does and each site is one search.

## Closed (2026-12-24, PR 10499)

A one-sided test records nothing (`k_stats::one_sided`,
`prove_one_sided`), inside the reader door and outside it. `proved` is
kept for a question asked one way and then the other, whose shown sign is
its answer (a touch's parting, on main since). A settled `step` drops its
verdicts with its escalations. Every listed site goes through these doors, and no `// reader_door:` marker is left at one.

What the row did not foresee: "not shown" often ends in a refusal, and a
refusal that leaves nothing claims to hold at every member of the box. So a
refusal leaves what the search went without (`k_stats::Wanting`), and the
bisection walk does it itself where its budget runs out.

**Left, each with its row:**

- the vertex reading and `edge_meets`' marks that the count never reaches:
  `a-ray-reads-vertices-and-edge-ends-its-count-never-reaches`;
- the edge's gap and `curved_edges::fold`:
  `a-ray-within-the-band-of-an-edge-logs-an-escalation-where-it-has-read-the-edge`;
- the sibling walks that still log theirs (`carrier_touch`, `pieced_arc`,
  the composite walk, `edge_gap::start`):
  `a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered`;
- the doors that hold a reading off the record, and their unread `why`:
  `six-doors-hold-a-reading-off-the-record-and-each-why-is-read-by-nothing`.

A spline chart's weights not shown positive over a box still end a ray as a
graze, though a narrower box may show them: that test leaves no reading, and
the doc of `solid_contain::spline_crossings` says so.
