# Designer C: a spline wall cut in two

## Recommendation (likely)

**Two faces are on one spline surface when a margined reading of the two surfaces says so, at the same face-pair door that reads planes and cylinders. Every later stage then uses that verdict, as it already does for analytic faces.** No spline exception, and no key, lineage or bit-equality rule.

Two parts:

1. **The carrier ladder gets a spline rung.** It has three answers:
   - **One.** The two nets are on one basis: equal knots and weights, up to reversing `u` or `v` or swapping them. The largest distance between paired control points, over those whose basis functions reach the faces read, decides Zero. The rational basis is non-negative and sums to one, so this distance bounds the gap between the surfaces at every point. Orientation comes from the senses and the reversal.
   - **Two.** Each face has a point certified farther than K·ε from the other's *whole patch*. A spline surface ends at its rectangle, so then neither record can hold both faces. That is `[coincidence.door]`'s own test for one record, and it settles ordinary neighbouring walls.
   - **Undecided.** Anything else, such as one surface on two unrelated nets. The merge and tier 3 refuse, typed. The boolean's glue leaves the pair to the stage that meets it, as it does now. A net gap past ε is never read as "two", because one surface has many nets.
2. **A loft stores a wall as its own kind when it has one.** A flat wall is a `Plane`, not a flat spline. This is what fixes the coplanar slabs. The spline rung cannot: each slab's net ends at its slab, so no record worn holds both, and `[coincidence.door]` forbids fitting a new one. With planes, the existing ladder and merge do it.

## The framing

I accept the question for halves and for lofts built apart. I reject it for the slabs: they are not a spline coincidence but planes stored as the wrong kind.

Corrections to the brief:
- **`topo::splitting::split` refuses a loft outright.** All six poses I tried gave `CurvedBooleanUnsupported { kind: Nurbs }`. The halves come only from a boolean with a box. So "cut a loft with a plane" is itself unbuilt, and the P0 as a user meets it needs that too. I did not find a row for it, but searched only briefly.
- **Stop 4 is not a separate problem.** `vtxfac.rs` lumps the sector on `glued_use`, and reaches `unglued_flat_sector`'s refusal only when there is no verdict. No finer sector reading is needed. (Read, not run.)
- **Stop 2 is partly the same verdict.** `same_construction` in `sectors.rs` already says two cut edges are one when their faces pair up as glued carriers, but only for a plane with a cylinder or cone. Its argument does not carry over as it stands, since a plane can meet a spline in several branches. So the edge pair still needs its own reading (below).

## Ratified text to change

1. `crates/topo/README.md`, "What else tier 3 asks": *"Two splines are never decided equal from their values."*
   - **Provenance:** agent-written. PR 7891's body has it as a caveat inside ruling 1, giving the loft's per-segment walls as the case; Ev answered "1 and 2 sound good" (2026-11-30). Its present wording is from the README rewrite `1cb7dc884` (2026-12-23). So Ev approved it in passing, as a limit of that check, not as a principle. On PR 5913, Ev had asked how such walls differ from coplanar faces, and was told they do not in principle.
   - **Proposed:** "Two spline faces are read by the same door as any other pair. It answers one surface, two, or undecided, and undecided refuses."
2. Same page, `[topo.one-record.token]`: *"Where no bound exists, as for a spline, it refuses."* Proposed: "Where no bound is found, it refuses." (Same rewrite.)
3. `crates/geom-brep/README.md`, C12.5: *"by the same ladder, and never by comparing numbers."* This contradicts `[verdicts]`. Proposed: "by the same ladder, on a margined verdict." (`a94b23380`, 2026-12-23. I did not trace older wordings; the checkout is shallow.)
4. Same page, C11: *"The NURBS* is *the wall and approximates nothing."* Proposed addition: "A wall that has a kind of its own is stored as that kind (DESIGN [surfaces])."

**`docs/DESIGN.md` needs no change.** It already asks for this:
- `[verdicts]`: a coincidence is a margined verdict.
- `[coincidence.booleans]`: a split's halves meet structurally, "and `h1 ∪ h2` glues it".
- `[surfaces]`: only "a wall swept from a segment **with no kind of its own** is the exact rational surface".

## Why it is right

- **One way.** The kernel already decides two spline *curves* to be one this way: `one_spline_over` in `curve_pair/walk.rs`, same bound, same argument. Refusing it for surfaces is the anomaly.
- **It fits "closeness is not identity".** The pair verdict only proposes. The class reading still holds every moved cell against the one kept record. That reading needs a spline arm too: `implicit_residual` is poison on a NURBS, so each cell is read against the kept net at its own chart point.
- **The lint follows.** Structure is the same verdict replayed on symbols, so copies of one net should be proved structural with no lineage rule.
- **Native and imported bodies agree.** STEP import already promotes a spline patch to its analytic kind on a whole-patch certificate (`recognize.rs`), so a flat loft wall exported and read back changes kind today.
- **It stops a silent answer.** The merge and tier 3 now turn "cannot compare" into "do not merge" (`pair_continues`: `OutsideInventory => Ok(None)`), against `[loud-failure]`.

## What each reader does

| Reader | On "one" |
|---|---|
| Edge against a wall | The edge lies in that surface. Nothing is searched; the face's boundary and the edge's ends place it |
| Sector stage | Lumps by sense, unchanged |
| Join, merge | One record. A reversed copy's chart images map exactly (`u → −u`) |
| Tier 3 | Refuses a pair left unmerged, or undecided |

Needed beside it, with no ruling: the curve-pair walk must read a net against its reversal (stop 2; filed as `work/boxfinish/coincident-spline-copies-on-two-nets-walk-to-the-piece-budget.md`, now P3, should rise), and a spline cut edge must be read against the cap's plane (stop 3).

## Alternatives

- **Same surface by key, shared allocation or lineage.** Exact and cheap for halves. It misses lofts built apart, makes a body depend on its history against `[intent.geometry]`, and is a second way to decide one fact. The net rung gives halves a gap of exactly 0 anyway.
- **Compare as point sets, on any nets, by certified search.** The most general, and the rung could grow into it. But no case on file needs it, and near a true coincidence such a search runs to its floor, which is stop 1. Undecided refuses meanwhile, so adding it later only retires refusals.
- **Bring nets to a common basis by knot insertion or degree raising.** A sound later extension of "one"; I would leave it as a *Not yet*.
- **Give a flat net a plane description in the ladder only** (the open COINCIDE row's idea). The verdict would say "one", but no record worn could hold both slabs.
- **Teach each stage to step round the coincidence.** Four local rules for one fact, which can disagree in the band.
- **Leave it.** Contradicts `[topology]`'s maximal faces and `[coincidence.booleans]`.

## Ran

At ε 1e-6, `f64`, on a degree-2 barrel, a round loft and a degree-1 loft, each cut across and along, both operand orders:
- **Baseline:** all 12 unions refuse `SplineCrossingUnsettled { why: Floor }`. Every wall net in both halves is bitwise the operand's.
- **Throwaway net rung, plus skipping the interior search on a glued carrier:** all 12 get past that refusal, and now stop at a cut edge: 6 at `BoundaryMeeting` in band, 6 at `SplineCrossingUnsettled { why: Tangency }`. My shim for reversed edges did not clear these. **So no union has been built end to end.**
- **Cut edges** (barrel, across): each is its copy's net run backwards on negated knots, gap exactly 0.
- **Two lofts built apart sharing a curved wall:** gap exactly 0 after reversing `u`; no match without it. So the reversal is needed, not decoration.

The probe is reverted.

## Only read, or unsure

- Nothing probed at `Interval` or `Sym`. The flat-wall decision must be made there too: `f64` may propose the plane, and the lane certifies it.
- **Unsure:** how often "undecided" would refuse a body that passes tier 3 today. I expect rarely, since neighbouring patches rarely overlap. Measure it over the corpus before landing the tier 3 half.
- **Unsure:** whether to promote only planes now or every kind import recognises. The rule is the same; only planes have a case on file. I would do planes and mark the rest *Not yet*, which would also narrow `work/censusread/a-spline-and-an-analytic-surface-are-not-seen-as-one-surface.md`.

## For Ev, two questions

1. Are two spline faces decided one surface by a margined reading of their nets, like every other kind, with "undecided" refusing?
2. Is a loft's flat wall stored as a plane?

I'm available for reconciliation.
