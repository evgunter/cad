# Designer brief — the second order of a glued tangency whose faces share no run

Read `docs/prompts/designer.md` in full first; it binds you. Read
`briefs/common.md` for the repo conventions. Work read-only on a fresh
checkout; you may write probe tests on a branch named
`heldrecords/design-zero-run-<A|B>` (your label is in your prompt).
Report in your final message (≤150 lines), per designer.md §5.

## The problem (a hypothesis — check it)

Ev ratified a three-arm rule in PR 9384 (crates/topo/README.md,
tier 3′; `geom_brep::shared_run`): the second order of a face–face
touch is levered at the run the two faces share off the tangency
locus.
- Definite run (Beside): lever the sagitta there.
- Sliver band: refuse (F6).
- Zero run (the faces meet only on the locus): the second order is
  not read; the pair holds on first order.

PR 9565 (branch `heldrecords/tangent-lump-shared-run`) implements it
in `crates/topo/src/boolean/sectors.rs`: `SecondArm::{Beside,
LocusOnly, Unkept}` and `tangent_relative_side`. At `LocusOnly` (the
Zero run) it does not hold On. It reads the second order at the
sector bound's OWN reach, and falls to On only if that read escalates:
`SecondArm::LocusOnly => return Ok(side(reach).unwrap_or(SideCode::On))`.
`Unkept` (the door kept no locus, e.g. a rim both faces end on) also
reads at the bound's own reach. Through `touch_side` that result
replaces the departure reading at every caller (pair_search,
across_tangent, the folded germ, flank_keys, the line cone).

The facts:
1. **Applying the rule as written breaks two rows.** Holding On at
   LocusOnly turns two sweep rows, `sheets_part_on_slanted_rims::*`,
   from built to refused.
2. **The PR's reading depends on the bound's length.** A review
   probe (branch `heldrecords/review-tangent-lump-shared-run-probes`,
   test `review_probe_a_zero_run_decides_a_side_at_the_bounds_own_reach`)
   takes a pair of near-equal bores whose sheets lie on opposite sides
   of the ruling, so the door glues them. At LocusOnly it reads In at
   reach 0.5 and On at reach 1e-4, so the verdict depends on how long
   the bound is. That is the thing the three-arm rule was ratified to
   stop: a bound's own reach standing in for the faces' extent.
3. **Doing nothing blocks the rods row.** The program's P1 row
   `work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md`
   needs the shared-run lever. Without it the rods refuse or build by
   seam phase.
4. **The reviewer suggested holding On in band and never returning
   In/Out at LocusOnly**, falling to the departure reading. I am NOT
   offering this as a candidate; weigh it as you would any idea. The
   PR lane is running it as an experiment on branch
   `heldrecords/tangent-lump-shared-run-optD`. I will forward its
   numbers if they arrive while you work.
5. **Related things to weigh with it:**
   - `Unkept` keeps the own-reach lever live (the rim route in
     boolean/mod.rs and `GivenDecision::Tangent` without a locus).
   - `unwrap_or(On)` swallows refusals and Indeterminate.
   - `Beside` levers at the greater side's run, per 9384's letter.

Questions the fork turns on (answer them; do not stop at them):
- What does the second order of a tangency whose faces share no run
  MEAN for classification? Is "hold On" right, and is the slanted-rim
  regression a defect in the rule, in how LocusOnly is detected, or
  in the rows/downstream?
- Is `SecondArm` the right concept, given LocusOnly vs Unkept vs a
  departure reading downstream? Should the Zero run be represented
  at all at this layer?
- Does PR 9384's ratified text need revising? Check its provenance
  and say so if it does.

Pointers:
- PR 9384 (its body and Ev's comments) and PR 9314 (shared_run at
  rest; the soundness rule is in the `crates/geom-brep/src/shared_run.rs`
  module doc: "only within" claims read the outer box, "over" claims
  read inner bounds).
- crates/topo/README.md tier 3′.
- The sweep slanted-rim rows: find them with
  `git grep -n sheets_part_on_slanted_rims`.
