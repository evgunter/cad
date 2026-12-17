# tangent-lump-shared-run: lever the sector lump's second order at the shared run

Base: `main` (at or after cf4eac4675, PR 9314's merge). Branch: `heldrecords/tangent-lump-shared-run`.

Rows:
- `work/heldrecords/two-rods-touching-along-a-short-strip-refuse-or-build-by-their-seam-phase.md` (P1);
- `work/heldrecords/the-tangent-lump-levers-its-second-order-at-a-bounds-own-reach.md`, whose fix the P1 owes.

Read both in full, and `briefs/common.md` (standing rules).

## The defect

`sectors::tangent_lump` (`crates/topo/src/boolean/sectors.rs`, through `tangent_relative_side`) reads a declared-Tangent sector pair's side at second order, levered at each bound's OWN reach. Nothing caps that reach at where the other face is.
- Its callers are `recl.rs` (two) and `vtxfac.rs`.
- Two rods touching along a 3e-5 strip refuse `TangentSide` at seam phases (0,0) and (0,π/2), and build at the other phases. The margin is κ·h²/2 levered along the strip where the walls do not part.

## The ruling (already ratified; do not re-decide)

`[ev]` PR 9384, the three-arm rule, now in `crates/topo/README.md` tier 3′. The arm of a face–face touch's second order is the shared run off the locus, `geom_brep::shared_run` (landed in PR 9314):
- a **Zero** run: the second order is not read, and the pair holds on its first order;
- a run **in the sliver band**: refuse (the sliver escalation, F6);
- a definite **Arm**: lever the second order there.

Re-use `shared_run` and its census/door reader as PR 9314 calls it (look at how the glue door and the at-rest table call it). Do NOT build a second reach reader. PR 9314 took eight review rounds to make that reader sound: every cover grant reads an inner bound, and every skip reads the outer box. Read its module doc (`crates/geom-brep/src/shared_run.rs`, top) before you touch it, and do not change it unless you must. If you must, every change keeps that rule and is named in the PR body.

## Owed

1. `tangent_lump` / `tangent_relative_side` lever at the shared run, by the three-arm rule, instead of a bound's own reach. Do this at every caller (`recl.rs` ×2, `vtxfac.rs`). Say per caller what locus and which faces it reads.
2. Pins:
   - the h = 3e-5 phases (0,0) and (0,π/2) build, as the others do, with the record count each phase gets;
   - the row's witness: a bound far longer than the other face's extent, whose sagitta at the shared reach is in band, reads the sliver escalation and not a definite side. Build it first, red on the old code.
3. The injective arm (`injective::extent_of`) is OUT of scope. If it is the same class, file it as a row.
4. Evidence per `briefs/common.md`: a per-test verdict diff over topo, sweep and editor-core at the default ε, plus 1e-12 for the touched crates, against the merge base. List every built→refused by name with the arm it read. A built→refused that is not a sliver refusing truthfully is a stop-and-report.
5. Close both rows in your PR with a dated section. The orchestrator writes the status headers and the log.

Report to session_01BJC3B4hMz7j6aCEF4MEnj2 by send_message when the PR is open with `gate ok`, or when blocked. Do not merge.
