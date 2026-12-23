(ONEROUND orchestrator) You are the IMPLEMENTER of `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation` (`work/oneround/`; read it on `origin/main`). Branch `oneround/motion-step`. Read `briefs/common-implementer.md` on this branch first; it binds you.

**What you stand on.** Your unit follows PR 9031 (a stored frame is read as its rotation), which is reviewed and waits to merge behind PR 9580. Do not wait for them: **branch from `origin/oneround/frame-rotation-floor` at `ca18c0256e`**, which holds both and main as of 16:00Z today. Both edit the file that you edit, so take them in again when I say, and no sooner. Open the PR only once PR 9031 is on main; until then push your branch and send me heads.

**The rules you build** are ratified (Ev, PR 9007): `crates/geom-core/README.md`, "A stored frame", which on main ends in a *Not yet* naming your item. Your PR takes that mark out. What follows yours is `a-directions-image-is-kept-squared-or-refuted-on-a-rounding-charge` (Ev, PR 9965, today): one type for every stored direction. It is not yours, and nothing you write should make it harder: leave `UnitVec3`'s doors and a line's length factor as they are, except where a frame's own product no longer needs them.

**First, a sheet, before the code.** Send me, in at most 60 lines:
1. **Every mint and every operation of `RigidMotion`**, each as one of: rounds nothing (keeps its bits); its arithmetic can add stretch (steps); a construction from an axis and a reference (squares). Take it from the code, not from the item's list, which has missed some before (the four rotations). `quarter_turned_renormalized`, `renormalized`, `from_linear`, `as_given`, `spun_toward` and the least turns are where I would look.
2. **What becomes of PR 9031's keep**: `keeps_its_bits`, `exact_gram_within` and the `Repair` arms test how far a new frame stands from orthonormal, and choose a repair by the answer. The ratified sentence says that nothing measures it. For each caller of the keep, say whether the step or an unconditional squaring takes its place, or why the test has to stay. Where a held axis would then lose its bits, say what reads those bits.
3. **The doors from twelve numbers**: every production caller of `check_rigid`, what construction it really holds, and what a saved layout stores in place of twelve numbers. A file already saved in the old form need not load: nothing is released. Say what a person sees.
4. **What newly refuses or newly moves**, as far as you can tell from reading.
I answer the sheet, and you build then. If something on it contradicts the ratified text, say which sentence.

**Then build**, with the item's own list of what it must show. Two more:
- A turn repeated 100 times: a point 1 km out stays within about 8e-12 m of the exact place (it was 5.7e-11 m). The probe is on `oneround/design-direction-1Edp`.
- Moved bodies at the least ε: `topo`'s and `sweep`'s rows that move a body, before and after, with every verdict that moves listed.

Goldens and counts that move are re-measured, not defended: the only question is whether the new value is right.
