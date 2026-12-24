# Unit: tier 3's check 6 refuses a planar loop whose turn it cannot read

Row (P1): `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, "The design for the sites that stand", **unit 3, second half**. Rule: `docs/DESIGN.md` `[topology.tiers]`: "What it cannot read, it refuses as undecided" (Ev, PR 9726), and `[topology.operators]`, "Which way a loop turns", whose *Not yet* says "check 6 passes a loop whose turn is not read". Common brief: `briefs/implementer-common.md`. Branch `scalar/check-6-refuses-a-turn-it-cannot-read` from `origin/main`, once PR 10435 is on it.

**Today** the planar arm (`crates/topo/src/validate.rs`, tier 3, check 6) refuses only a turn that is read and is the wrong one. Four other answers of `Body::planar_loop_winding` pass in silence:

| answer | when |
|---|---|
| `Wound(Err(LoopTurnUnread))` | two edges near each other, no clear point found, or the loop crosses itself |
| `Unsupported(Uncertified)` | a spiric, rational or high-degree spline edge at a scalar that does not certify, or whose enclosure does not build |
| `Unsupported(Undescribed)` | a self-loop with no curve yet; tier 2 has refused the body before |
| `EnclosesNothing` | every edge is run both ways, or the loop is one point |

## Measure first, and report before you build

Put a refusal in each of the four places (scratch, or behind a counter), run the fast sets of `topo`, `sweep`, `verbs`, `editor-core`, `step-import` and `step-export`, and the slow rows that validate whole bodies as far as time allows, and list **every body that passes today and would be refused**, by name, answer and reason. Send me the list, short, with what you propose for each class (`send_message` to `@parent`). The unit turns on it: a sound body that starts to refuse is what may not happen, and a list that is empty or explained is what lets this land.

What I expect, for you to check and not to trust:

- **Unread** refuses: a new finding of tier 3, typed, carrying the reader's reason and distance and what a person can do. The search for a clear point is known to miss some (`work/scalar/the-search-for-a-loops-point-misses-pockets-and-moves-with-the-first-edge.md`). A sound face of that shape would now refuse at the gate, where today it passes. If the suites or the demos hold one, tell me, and we mend the search first.
- **A touch is not a reason to refuse**: tier 3 finds a touch and hands it to the gate. The reader refuses a whole loop, never a pair, so a loop that touches itself and is deep elsewhere reads. Show one that does.
- **Uncertified** at a dual: the turn is one bit, and a dual's value has it. See whether the reader can be asked on the value channel there (`the value view`, PRs 9957 and 10084), so that a dual answers as its `f64` does. If that is more than a small step, it is a row of its own, and until then the answer passes at a dual, with a *Not yet* where DESIGN and the arm's comment say so.
- **Encloses nothing**: an outer loop that encloses nothing leaves a face with no region, and a ring of that kind is a point or a slit. Find out which of these tier 2 and check 9 already refuse, and what legal body holds the rest.

## Then

- The finding goes wherever `LoopRoleInverted` does: the words, the recourse roster, `editor-core`'s refusal lists, Python's names, STEP import's reading of a verdict. Trace who matches on it exhaustively and who falls through.
- The arm's comment says today "degenerate pillows stay legal" and names a residue. Rewrite it for what the arm does.
- Do not touch the curved arm: its exemptions are other rows (`work/restfront/`).
- `work/hone/a-decided-zero-loop-winding-refuses-without-its-margin.md` asks the same of this arm, and PR 10435 answers its other half: close it if so. `work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md` too, if nothing is left of it.

## Done when

- No answer of the reader passes the planar arm in silence, but those that you list in its comment with the reason.
- Rows, at `f64`, `Interval` and a dual, at ε 1e-6, 1e-9 and 1e-12: a face 1.5ε wide refuses and names two edges; the same at 2.5ε passes, and turned over is `LoopRoleInverted`; a planted figure of eight refuses as crossing itself; a loop that touches itself passes to the gate. Each reddens under a mutant that you name.
- The list from the measurement, before and after, in the PR body.

Coupled lanes: the section's area (`splitting/join.rs`, `sweep`'s contact cap) and the cylinder's chart reader (`chord_join.rs`) run beside you. RESTFRONT's PR 10556 (`restfront/spline-loops`) adds a planar loop's reading against itself on spline, spiric and periodic edges, in `validate.rs`: read it, and say in your body where the two meet.

Letter M, single review, full: every finished body goes through this arm.
