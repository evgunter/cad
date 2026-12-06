## For Ev

**Recommendation (likely).** Two answers, and one sentence of the approved text tightens, without changing what you approved.

1. **The lanes that lift to plain `Interval` mix two roles.** These are the volume quadrature, clearance, the surface-intersection certifier and their kin.
   - Over a chart cell (a (u, v) box on a surface), `Interval` does the job you kept it for.
   - But the geometry those cells are evaluated on (a carrier's coefficients, a radius, a frame) is lifted from the box scalar `Sym<Interval>` (an interval with its expression) to its interval alone. That is the role you retired: a value over a parameter box held as its range.
   - **The final state:** inside these lanes, the cell's coordinates become more symbols, read beside the parameters, through the same door as every other read. A chart cell is then simply a box in a few more independent variables. Interval stays the arithmetic.
   - **The text change:** DESIGN `[scalars]` (PR 7852's diff) says `Interval`'s roles include "boxes in a chart's own coordinates". It becomes "boxes in a chart's own coordinates over geometry fixed at a point of the parameters; over a parameter box a chart cell's coordinates are read beside the parameters, through the same door".
   - E1's approved wording ("a function over a box of its own coordinates") already says this exactly. Nothing you decided moves, but all three of us misread the shorter sentence, so you should see it.
2. **Bracket reads and validity checks outside the door (census rows 5 and 6) need one change, not site work.**
   - At `Sym<Interval>`, every way of looking at a value's numbers becomes the door's answer. That covers its bracket (`lo`/`hi`), its validity (`is_poison`, `is_bounded`), a lift to plain `Interval`, and the range a report prints.
   - Today these read the operation-by-operation interval verbatim. The pair then has no second, looser view of itself to misuse, and a looser read cannot be written.
   - Four things follow from the one rule:
     - the reported-range class (row 3) closes;
     - each lift above gets each datum's tightest enclosure;
     - what is left of rows 5 and 6 is decisions taken outside a named predicate. `[verdicts]` already forbids those at every scalar, box or not;
     - an arm choice (`min`/`max`/`select`) read through the door folds where its selector's expression has one sign.

**What each per-datum lift misses.** A lift that takes each datum's tightest enclosure still forgets that the data move together: a point and the carrier it lies on, or a circle's centre and its radius. Only carrying the expression into the lane (answer 1) keeps that.

**The gates (census D).** Every gate keys on how code is spelled, and none knows whether a value is over a parameter box. I think that is a flaw, and it is evidence of one thing: **plain `Interval` is one type playing two roles**. One encloses one real at a point (or a cell over fixed geometry); the other encloses a function's range over a parameter box. No gate can tell which an `Interval` is, because the type cannot.

Final state: a wide plain `Interval` over parameters cannot be built.
- The parameter-widening door (`AxisScalar::axis`) refuses a span of real width at `Interval` and at `Dual<Interval>`. That is census row 2, which needs the pair to build its own interval, since today it goes through `Interval`'s.
- The pair cannot be lifted to plain `Interval` over a box with parameters in its expression; under answer 1 nothing needs to.
- Then every plain `Interval` in the kernel is, by construction, the kept role, and no gate has to know "over a box".

The one line a gate still holds: production construction of a dual over an interval, which the clearance row already owns.

**Rejected.**
- *Leave the lanes on lifted intervals as "cost, not defect".* Loose width that shrinks with the box is cost. But these lanes certify identities (a curve on its surface, a point on its carrier), whose true value is zero, and the lift makes those O(width): the defect E12 opened on.
- *Read once at the lift as the final state.* It is sound and cheap, and it comes free with answer 2, but it keeps the missed dependence above.
- *A gate that recognizes "over a box".* It would key on spellings again; the type change makes it unnecessary.

**What the measurement (M29) changes.** It decides when, not the final state.
- **No driven leaf turns on a lift:** the lanes' unit is scheduled behind answer 2, and answer 2 lands first.
- **Leaves turn on per-datum width** (one radius, one coefficient read wide): answer 2 recovers them, and answer 1 waits.
- **Leaves turn on identities the lanes certify** (a curve's residual on its surface, a vertex on its carrier): answer 1 is P1.

Confidence: the two-roles reading of the lanes, sure (read in the census tables). Answer 2 as one state, likely. Answer 1 as the final state, likely, though its cost in the lanes' normal forms (spline carriers freeze under the term budget) is unknown; the first-order method behind the door is what makes it feasible. The flaw in D and its fix by type, likely.

## For the orchestrator

- **Premise, lane by lane.** These are mixed: the cell is the kept role, the lifted carrier the retired one.
  - L1–L5: quad lane, `loop_winding`, clearance, `injective`, `cell_region`.
  - geom-brep: `section_bounds`, `ssi::enclose`/`certify`, `carrier_net`, `spline_face`, `pcurve_cache::fitted_lane`, `geom::net`, `curves::boxes`.

  These are the retired role outright:
  - L6 (`deciding_walk` re-entering a volume as opaque);
  - L7 (mass properties: a midpoint ± a pad, re-entered through `from_computed`);
  - `eval/wire.rs:461`'s clearance bounds.

  Not box-reached: `stated_conic`, which is built only at the `f64` witness (the census's own spot-check).
- **Krawczyk / interval Newton inside `ssi::certify` over a box is E12's frontier.** Answer 1 is exactly its shape: Newton over (p, u, v) with p as extra coordinates. So answer 1 and `param-box-certification-of-implicit-quantities` should be one design, not two rows.
- **Answer 2's mechanics, unchecked.** `Sym`'s `Bounds` impl and its validity reads (`sym.rs:5640, 5723-5729, 5833-5848`) would call the door's enclosure, memoized per node per leaf. Cost per bracket read is unknown: the census counts thousands of bracket reads and ~1,060 `min`/`max`/`abs` lines. Ask M29 or a follow-up for bracket reads per leaf and the door's cost per read.
  - `told_reading` follows too, so refusal payloads print the tighter range.
  - The `stated_point` default (`None` at `Sym`) is unaffected.
- **Rows that change disposition under this:**
  - 5 and 6 collapse into answer 2 plus `[verdicts]` site work (raw decisions outside named predicates).
  - 3 collapses into answer 2.
  - 7 (a selection's hull) is answered at reads by answer 2; the value channel's hull stays as the cache.
  - 2 stands and is the type line.
  - 4 is answer 1.
- **Text.** The `[scalars]` clause on PR 7852's branch needs the amendment above. E1's branch text already says it. The census's C list (E5's worst case, DESIGN `[verdicts]` 529–538, E12's Rationale against Soundness) stands as the text row.
