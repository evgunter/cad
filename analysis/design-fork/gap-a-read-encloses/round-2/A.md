## For Ev

**My recommendation has changed (likely):** B's invariant on the door's first-order form closes this row, and it should be taken. My earlier change (A) does not close the row and is not needed for it. A is a separate, later reach for READREACH: it reads a margin that is constant over the box as exactly that constant, at widths past ±0.45. It is not a fix here. Neither change alters ratified text.

The invariant: in a node's first-order form `c + Σkᵢεᵢ + r·δ`, the remainder `r` is never larger than the half-width of the node's range plus `Σ|kᵢ|`. When it would be larger, the form is re-centred on the range's midpoint. Here the "range" is everything the door knows encloses the node's value. The form's remainder had been free to grow far past it.

**Measured, ε 1e-9, main `69edb32daf`, both fixtures.** The fixtures are `lined_brick` and the extrude door's slab (`remeasure_door_slab_each_aim_per_face`); they agree everywhere. The table gives each wall aim's first stop.

| change | walls read to | first stop | further stops |
|---|---|---|---|
| none | ±0.1 | turn at ±0.12 | |
| A only | ±0.1 | turn at ±0.12 | |
| B only | **±0.25** | turn at ±0.3 | edge gap at ±0.45–0.6 |
| A + B | **±0.25** | turn at ±0.3 | turn at every width to ±0.6 (the gap no longer stops them) |

The caps never stop before ±0.5, so under B all six aims read at ±0.25. That is the row's closing test (sure, on both fixtures). Here, "the turn" is the top cap's turn about the crossing (`side_at_infinity_winding`), and "the edge gap" is the ray's gap from the cap's edges.

**1. Why the stop at ±0.12 goes under B and not under A (likely).** The turn's margin carries the same remainder from the aim's step as the gap does: the crossing point is built from the aim. B bounds that remainder at every node, whatever reads it. A never reached the turn: at ±0.12 the turn's value is not a certified interval, so the door skips its normal-form method (the `held &&` guard). I saw no form asked for it. So A acts only on margins whose value is certified and whose expression collapses once the box decides its branches. Over ±0.12–0.25 the gap's first-order form, once tightened by B, settles that gap without A.

**2. Needed and composing.**
- B is what this row needs.
- A is needed only past ±0.45, where the gap stops the walls again under B. That belongs to READREACH, later.
- The two compose: A + B reads the gap at every width measured. Under both, the turn is what stops the walls.
- Does B change a read today? The whole geom-core suite gives the same result with and without it: 1506 of 1507 pass, and the one failure is a census that my scratch edits trip in both runs. I did not run topo's or sweep's whole suites. B can only narrow a form. So a read can only move from undecided to decided, and any golden or census count that pins an undecided read will move; that is the unit's run to take.
- B is the door's invariant, not this row's. Any capped, clamped or rooted quantity that is later cancelled against something correlated with it is charged its remainder today.

**3. The turn's invalid value at ±0.3.** It is not this row's question. It is the existing READREACH row `an-invalid-value-the-door-reads-defined-and-straddling-is-undecided` (likely), together with the `held &&` guard, which keeps the normal-form method away from a value that is not certified. That should be traced before it is ruled on.

**4. Soundness.**
- **B's proof holds where the range `v` is the intersection of the form's range with the interval computed operation by operation (sure).** Both are enclosures of the node's real at every member, so their intersection is one too. At a member the real is then within `rad(v)` of `mid(v)`, and `Σkᵢεᵢ` is within `Σ|kᵢ|` of zero, so the real minus `Σkᵢεᵢ` is within the sum of the two. The `εᵢ` are tied to the members' parameters, not to the centre, so only `c` and `r` move. The memo is forgotten when a bracket moves, so `v` is always over the current box.
- **My concern about the early-form cache arises only under A.** Today the door reads the plain form. The cache (`forms_early`) is filled with forms resolved by reads of the box's signs, and it is kept for the leaf. A bracket moved inside one session leaves those forms stale for the identity test's early pass. Whether that ever happens outside tests I did not check. It is a condition for A, not for B.

**5. Cost.**
- **B:** one extra pass over the linear coefficients per node built, O(number of moving parameters). It runs only inside first-order walks, which run only on reads the value left unsettled; PR 7852 measured those at 1.65 % of reads. Negligible, but not timed. B should also make fewer reads fall through to the normal form.
- **A:** an early-form walk with deeper sign reads, run only where the first-order form is unsettled. The plain form was measured at 3–41 ms an ask, against 0.5 ms for the first-order read. On `lined_brick` A raised the nodes walked from 6,003 to 10,083 in one leaf. Not timed against the ≤1.1× bar. That is one more reason to leave A for later.

**6. What moved me.** B's diagnosis is sharper than mine. I found the remainder; B found why it survives: nothing makes the form learn from the range. B's fix acts at the one place every form is built, and it reaches the turn, which mine cannot. The measurement settles it. My earlier claim still stands, that only an exact symbolic reading proves a margin is the constant it is; but this row needs a sign, not that proof. I withdraw A as this row's answer and keep it as a candidate READREACH row.

## For the orchestrator
- **What I ran:**
  - Env-gated scratch changes in `/home/user/designer-scratch/wt`: `READ_TIGHT` is B's code exactly as quoted in B.md, placed in `make`; `READ_EARLY` is A, the early form plus depth 64. Nothing is pushed.
  - Rows: `designer_sweep_lined`, the remeasure halves on `lined_brick`, and sweep's `remeasure_door_slab_each_aim_per_face`.
  - Per-width outputs: `/home/user/designer-scratch/lined_{none,A,B,AB}.txt`.
- **The unit for this row is B, on READREACH's `sym/read.rs`.** Give it a row that a capped quantity under a cancelling subtraction would turn red, state the invariant in `Affine`'s doc, and run topo's and sweep's whole suites for pins that flip.
- **File A as a READREACH row:** the door's normal-form method reads the box-resolved form, with the depth limit made a work budget. Its acceptance test is the gap at ±0.45 under B. It must carry the `forms_early` move condition.
- **Still to trace:**
  - The turn at ±0.3. It reads invalid; trace the `checked` memo, as B.md item 2 says.
  - Whether `held` is false for the turn at ±0.12 because of its value's decoration. I inferred this from no form being asked; I did not print it.
- **Not checked:** the `certified_endpoint_census` failure is from my scratch edits (it fails without B as well); it is not B's.
