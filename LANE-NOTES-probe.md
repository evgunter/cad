# corner-readings lane notes (scratch; round 14 start, 2026-12-19)
- Unit branch oneround/corner-readings (clean); WIP oneround/corner-readings-wip @ cbe0de43b.
- Prototype: proto-wt, base 86914329a, probe state pushed as oneround/corner-readings-probe-r14.
  Env gates: CORNER_MODE=encl SLACK2=1 CR_SEAMSTART CR_SEAM2 CR_INNER CR_NEAR; CR_LEG filters the cone test;
  CR_WALKTRACE traces walk(); CR_MUT_LUNE=<face> is the whole-turn lune mutant in sheets; CR_LUNE_PRINT makes the ball pin print-only.
- r13 findings: CR_NEAR causes the cone-top stall (an ulp strip at a line beside the window end, cut forever, runs to the budget). SEAM2 is harmless.
- Revolved-ball pin red on main (whole-turn lune windows; 2 Vacuous). Round 14: rewrite the pin (designers A/B on the fork branch).
- Probe branches to delete at the end: corner-readings-probe-*, -proto-*.
- Main repo stash@{0} = round 9 instrumentation (never commit).

## 13:35Z queue (orchestrator)
- r14 pin work DONE and reported 13:33 (probe commit 9d1d3338c). Findings: one_sphere certifies lunes at root without extents;
  mutants a/b keep verdict Holds on main and r13; r13 sheets reads own lune cell Missed (CR_INNER + encl: end enclosures [0,π]).
  Orchestrator said to skip item 5 (wedge) — already sent a guess; fine.
- NEXT, in order:
  1. Two prints (diagnostic only) on the stuck leg (CR_LEG="the 45° cone, cone ∪ box, turned about a generic axis"):
     a. r12+CR_NEAR: cone 4v5 v window end 1.57e-15: source (window_of row allowance / extent / line enclosure);
        apex line stored v enclosure; same for box 9v1/10v1 u.lo and the edge at u=-0.225.
     b. r12 without NEAR: how the cone cell with v.hi=1.57e-15 reads the apex line (on side / Local / other), and which arm certifies.
  2. r16 build: briefs/corner-r16-build.md @ ea2103dca04 (oneround/briefs). CR_WINLINE + CR_SEAM3 (replacing SEAM2), on r13 state
     (encl SLACK2 SEAMSTART INNER). Run A = +CR_NEAR, run B = without. Full leg list in the brief. No cuts.
  3. Then the r14 pin work on whichever state lands (re-run cr14_revolved_ball_rows + mutants).
- Do not change CR_NEAR. Keep CR_LEG/CR_WALKTRACE as switches.

## 13:55Z
- Prints sent. CORRECTION sent: CR_NEAR's stall cause is on_side reading lines a quarter turn OUTSIDE a cell as on-side
  (within_touch (0,∞)), at coarse cone cells; not an ulp line inside v.hi. The cone v.hi 1.57e-15 is the slant rounding; the apex is no held line.
- r16 built in proto-wt (uncommitted switches CR_WINLINE, CR_SEAM3; also CR_WINPRINT/CR_SIDEPRINT/CR_DIFFPRINT).
  WINLINE: cone 4v5 v (−1.414…983, 1.57e-15) → (−1.414213562373095, 0). Planes untouched (no lines).
  Stuck leg: run B (no NEAR) 5 s pass; run A (NEAR) still stalls >300 s.
- Full runs: p16_A.sh / p16_B.sh, filter r16.filter, logs p16_{A,B}.log, .res when done.
- After: if a run holds all → eight bodies at 4 ε, then hosted; then r14 pin re-run on that state.

## 15:06Z
- r16 runs finished & reported ~15:00 (provisional; superseded). 4 orchestrator msgs (13:35-13:48) arrived late at 15:05:
  r17-lane (sheets end-type fix + row-3 gate) and r18-build (replaces r16: sheets fix + row-3 gate; r13 gates + CR_SEAM3,
  NO WINLINE; run P no NEAR, run Q NEAR equality form: on side iff p.min(q)==0, past iff p.min(q)>=0; diff print on any stall/refusal).
- Also asked: third print — the call building lune 1v3's s=e=[0,π] under encl+SLACK2+INNER.

## 17:50Z
- r18 P/Q reported (identical verdicts; P red: vertex f64 from SEAMSTART; ball-both-poles from INNER; revolved old clause red on main).
- r19 run R = encl SLACK2 INNER SEAM3(inert w/o SEAMSTART) SHEETFIX: vertex f64 passes; cone top 4 mirrored legs refuse (Departure)
  — the INNER window (0, 6.283185307179586) vs main (−5e-324, …587) / SEAMSTART (−π, π); pencil timed out at 600 s (P 578 s).
- box corner / fat ring: not in round-9 shard-4 list (s4fail.filter) — skipped.

## Round 21 (probe r14 branch)
- N1 = CR_SEAMSTART+CR_SEAMNARROW+CR_SEAM3 with CR_INNER off globally (SEAM3's end is the inner bound of the seam's copy, so INNER applies only in a seam-started window).
- N2 = CR_SEAMSTART+CR_SEAMA, CR_INNER off.
- sheets (i) CR_SHEETI: facts None -> periodic axis Sheet::Unknown. (ii) CR_SHEETII: Boundary.posed (probe field, set by posed_boundary) -> end enclosure is at(bound). Hull-of-many ends: CR_SHEETFIX already drops singular ends, leaving the plain bound.
- CR_ROW3FACTS: row 3 probe boundary gets Facts::default() (verdict-shaped).
- CRNEARLINE print: no line at either window end but a line within 1e-9 inside.
- min_separation: Bracket::pair never calls injective; sheets is reached only via present_chart/present_chart_in/stuck_in_both on the Bound question's certify arms. Answer: no.
- R21 results: N1 every key leg + full list green (cone top 30/30, pencil 543 s, lunes hollow 450 s); revolved restated half-turn clause red (mine; red on main too), main's clause green.
  N2 identical except cone top 28/30 Refused Departure (4v5 vs 10v1, edge 7v1) = S. SEAMA never fires on the cone top: its near lines sit 1 ulp inside the outward end (6.283185307179586 vs ...587) or ~1e-16 inside the start.
