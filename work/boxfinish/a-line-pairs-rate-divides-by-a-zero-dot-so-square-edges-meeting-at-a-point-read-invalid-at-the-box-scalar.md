---
id: a-line-pairs-rate-divides-by-a-zero-dot-so-square-edges-meeting-at-a-point-read-invalid-at-the-box-scalar
kind: issue
title: Two lines' pose rate divides by their directions' dot: where two edges meet square at a point the box scalar reads the parallel margin Invalid and leaves an escalation, and f64 decides it through an infinity
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: boxfinish/pose-rate
closed: 2026-12-06
pr: 8458
---


Found by M30 (`probe/briefs/M30-report.md` on `boxfinish/briefs`; the
lane's tree and raw lines on `boxfinish/probe-5` at `d4ea6ad47`,
`probe/m30/out/`), main `13a8c849f`, default ε. Traced at the site.

**The fact.** `curve_pair/pose.rs`'s `line_line` hands the router
(`route`) a `rate` of `s / |u1·u2|`: the most the offset moves per metre
along the first line. Where two line spans are perpendicular the dot is
exactly `[0, 0]`.

- At `Interval` and `Sym<Interval>` the rate is `1/[0, 0]`, not a
  number, so the parallel margin (`offset − rate·half`,
  `curve_pair_pose_parallel`) is `Invalid`. The tier is not asked (the
  form is a domain violation). The route falls through to the gap and
  the tilt and the node builds (124 of 126), but the parallel
  argument's escalation stays on the log.
- At `f64` the rate is `+inf`, the margin `−inf`, and the band decides
  it Negative. So `f64` is clean here by an infinity passing for a
  decided number.

**Why it matters.** It is the first escalated predicate in 126 of the
233 builds that escalate at the nominal at `Sym<Interval>`; 80 of those
are decided at `f64` with every node built, and they are ordinary
authored geometry: extruded profiles placed and unioned, intersected or
subtracted where two edges meet square at one point (37 test files,
`emit_boolean_vertex_keys`, `union_member_orders_decide_alike`,
`g_family_review_rows` among them). A document whose replay holds an
escalation at a zero-width box has no leaf that decides at any width,
so such a document cannot be driven. None of the 80 has a toleranced
parameter today, which is why no drive in CI meets it.

**What done looks like.** Two lines whose directions' dot reads zero
route with no margin that is not a number and no escalation left
behind, at every scalar; the `f64` lane does not decide through an
infinity; both lanes log the same decisions at this site. A row over
two square edges meeting at a point, at `f64` and `Sym<Interval>`, red
on main at the box scalar; M30's 80 builds re-counted.

No other row holds it: `cpair`'s
`the-pose-screens-clear-and-parallel-record-minus-k-eps…` names the
margin's k-lint form only. The file is `cpair`'s, `onecopy`'s and
`planar`'s ground; filed here because the finding is this program's
subject (the box lane at the nominal).
(BOXFINISH orchestrator)

## Closed

PR 8458 (`boxfinish/pose-rate`). The router's parallel margin is read
at the offset's own rate, `offset − rate·(L/2 + 2e)`, with `rate = s`
for two lines (the distance from a point of the first line to the
second is `s`-Lipschitz along it) and `|d̂·n̂|` for a line and a plane.
It has no quotient, so square edges read a finite margin at every
scalar: Negative, with nothing escalated. Rows:
`curve_pair::parallel_margin_rows`. The remaining parallel escalations
of the "tried in turn" shape are evidence on
`the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`.
