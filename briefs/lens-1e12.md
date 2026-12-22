# EMBEDCORNER: lens-1e12 (implementer brief, 2026-12-22): trace, then fix

- **Branch:** `embedcorner/lens-1e12`, from `origin/main` (`9881bc4c6d` or later).
- **Common terms:** `briefs/duet-common.md` is binding, with ONE CHANGE (the reviewer comparison's blinding,
  `docs/REVIEWER-COMPARE-PROTOCOL.md` rule 5): **NO Co-Authored-By trailer in lane commits (blinding overrides
  the harness convention); if one lands in a PUSHED commit, note it in the PR body and CARRY ON — never rewrite
  history.** Name no model anywhere in code, rows, PR text or commits. Lane name `lens-1e12`.
- **Review tier:** set by the orchestrator after your report, from what the fix turns out to be. Say in your
  report whether your fix changes what certifies (a reading, a guard, a tolerance in a check) or only a test.

**Unit:** `work/embedcorner/main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed.md` (P1).
Read it whole. `topo::all`
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval::…_reads_it_in_every_pose`
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`) has been red at ε = 1e-12 since PR 9520
landed it: the turned pose's split refuses `Join(Euler(DescriptionUncertified { edge: Minted, … SurfaceResidual
{ surface: SurfaceKey(1v3) }, sample 6, Indeterminate, enclosure about ±1.18e-12, band zero 1e-12 … predicate
"carrier_on_surface_1" }))`. The `at_f64` row is green at 1e-12, and the row is green at the default ε. The
row gives the reproduce command; hosted `probe.yml` runs it at ε 1e-12 (see `duet-common.md`).

**Trace first, then decide.** Do not loosen the test or pin the refusal to get green. Find out:
1. Where the minted edge and its carrier come from (which split, which construction), and why its residual on
   surface `1v3` at sample 6 straddles zero by about one ε at Interval only in the turned pose.
2. Whether the residual is honest: is the minted carrier really off the surface by up to ~1e-12 (a construction
   that loses accuracy when turned, e.g. a point built through a rotation or an un-snapped intersection), or is
   the enclosure merely wide (a check whose interval arithmetic widens past the band)?
3. Whether the row's expectation is right: at ε 1e-12, is the program's contract that this pose reads, or that
   it may refuse typed? Look for how sibling rows (other `at_interval` pose loops in `topo/tests`) treat 1e-12,
   and whether a refusal there is pinned or excused, and on whose authority.

Then fix the cause. If the cause is outside EMBEDCORNER's territory (`python3 scripts/work.py territory`), or the
only honest fix is a design choice (two defensible answers that change what is certified, or a band/tolerance
rule), stop after the trace and report it with the options; do not decide it. If the honest answer is that the
row over-asks at 1e-12 and a typed refusal is the contract, show the evidence for that from ratified text and
report it as a question, without changing the pin.

**Pin:** the fix gets a mutant that undoes it and a row that reds under it (at 1e-12 on hosted CI if that is the
only place it reds). The row's other poses and scalars stay as they are, at every ε (default, 1e-6, 1e-9,
1e-12).

**Report:** open a PR against `main` (title in plain words, body per `docs/prompts/implementer-discipline.md`,
with the trace, the mutant table and the 1e-12 evidence), push, poll until `gate ok` concludes, run the
conic-centre census, and end with: the PR number and head, `gate ok`'s result, the trace in a short table,
whether the fix changes what certifies, the claims a reviewer should try to falsify (numbered), and the files you
changed. Do not merge. Do not change the row's status or the program log.
