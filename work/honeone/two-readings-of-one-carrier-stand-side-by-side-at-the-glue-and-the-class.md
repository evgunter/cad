---
id: two-readings-of-one-carrier-stand-side-by-side-at-the-glue-and-the-class
kind: issue
title: Two readings of 'these faces are one carrier' stand side by side: the glue proposes on a ball round both faces, the class decides on cells and descriptions
status: open
opened: 2026-12-11
priority: P2
cost: M
---

Found by ONEROUND on 2026-12-05 (PR 8330, since retired) and re-read against `origin/main` at `c87e3da600` on 2026-12-11.

## The defect

Main decides "these faces are one carrier" twice, by two readings that need not agree.

- **The proposal:** the glue door proposes a pair on `boolean::carrier_pair_decided`, the carrier ladder over one ball round both faces (`crates/topo/src/boolean/carrier_pair.rs`, through `verdict::read` and `seated_extent`), then `glue_extent` over the census. The same ball reading serves the circle guard's `uncut` and `own` closures inside `glue::decided_glue`, and the public door `topo::boolean::carrier_pair_decided`.
- **The decision:** the class reading (`one_record::mint`, `[topo.one-record.token]`) reads every moved cell with the write gate's instruments, and each moved face's description against the kept record over the face's region.

A pair the class reading would hold is never offered when the ball round both faces reads it apart. The reverse cannot reach the class.

## Measured (`origin/main`, 2026-12-11)

- **A tool on a face a hundred deep.** A slab 2 x 100 with a vertex in the middle of one side, bent in by 0.01; a tool cornered on that vertex, its bottom tilted 0.5 eps per unit of depth either way.
  - The ball reading reads the pair apart: the slab's far side stands 50 eps off the tool's plane.
  - Every operation, both orders, refuses `Escalated { Coincidence(CornerBound, Moot), margin -/+2.5e-10, bool_chord_side }`.
  - The tool's bottom lies within 0.25 eps of the slab's top over its whole footprint. A reading of the tool's bottom over itself (PR 8330 built one) holds the slab's record, and every operation builds at its closed form: union 200.49, intersection empty, slab minus tool 199.99, tool minus slab 0.5.
- **A wedge on a block's top**, opening 5 or 60 degrees, standing or sunk, tilted +/-0.5 eps: all 48 results refuse `CornerBound` on main and on `877b48a052`. Under a reading over the moving face they build at their closed forms.
- The probes are on `oneround/one-record-on-main-probes`, `crates/sweep/tests/one_record_on_main_probes.rs`.

## Owed

One reading of "one carrier": the proposal and the class read the same question, or the ball reading is renamed for what it answers (two faces over one ball) and no reader takes it for the glue's question. Whether a pose within the band should glue at all is `work/onedoor/a-boolean-that-glues-before-it-computes.md`'s question, not this row's.

## Read 2026-12-26 (nothing run)

Does the glue still propose on one ball round both faces? Yes. `glue::decided_glue` asks `carrier_pair_decided`, whose extent is `enclosing_pair`, the ball enclosing the two faces' balls. Only a pair it reads `PairVerdict::One` goes on to `carrier_pair_decided_over`.

That second reading cannot recover a pair the first reads apart: it is asked of the proposed pairs alone, and `glue_extent` starts from the same pair ball and adds the moved faces' balls, so its extent is never smaller. The false reading of the 100-deep slab therefore has to be fixed at the first call. The circle guard's `uncut` and `own` make the same call.

## 2026-12-30: two planes are asked over their faces first

The first call reads two planes as one where neither face stands off the other's
plane by the band's zero, however far they reach
(`geom_brep::carrier_eq::pair_door_reading_over`). That settles neither pose above:

- **The slab a hundred deep.** Its far side stands 50 ε off the tool's plane, so
  over both whole faces the two are apart, and truly so.
- **The wedge on a block's top.** Over both faces the gap is 1.15 ε, in band.

Both build only where the pair is asked over the face that moves alone. The
glue's pairs are "each read over both faces and every face that would move"
(`[topo.one-record.boolean]`, `crates/topo/README.md`), so that is a change of the
clause and not of this reading.

Where that sentence comes from: PR 6505 (2026-11-12) wrote the clause, as the
build of DESIGN `[coincidence.door]` in PR 6511, which Ev approved ("this looks
good!"); PR 9948 gave it today's words. No answer of Ev's to the sentence itself
was found on either.
