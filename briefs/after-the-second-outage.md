# After the second outage (2026-12-02 about 14:10 UTC to 2026-12-04 17:39 UTC)

Usage ran out for two days; it is back. Read the section with your lane's name. Confirm receipt in one line, **and say first what survived in your container** (`git status`, `git log -3`, `git stash list`, whether your target directory is there).

## What changed while we were away (all lanes)

- **Main moved 1,734 commits**, to `eb01dbd0265`. `git fetch origin main` before anything.
- **Main's slowdown is fixed.** PR 8040 landed on 2026-12-02: `spline_incidence::refined` looks a knot up instead of scanning the runs. The `mesh` row that took 1,097 s takes about 31 s; the mesh budget job runs in about 12 minutes and has a 45-minute timeout, and it now runs nextest's `ci` profile. So every "run it once at ε 1e-9, hours" caveat in your earlier briefs is lifted once you hold that main: `quadric_pair_sections`' rows still take minutes each (the cost left is `geom_core::spline::algebra::refine_plan`, another program's), nothing takes hours.
- Push early. A container that sits idle for two days can be reclaimed, and commits that were only local go with it.

## join-split implementer (PR 7573)

Your V2 report of 15:50 UTC on 12-02 is read: V2 passes the quick probes and fails rule 3 on `sweep` (+7.02%, the lattice-backed sphere and cylinder patches with no thin region), so V2 does not land. Thank you for bringing it back and for the answer on the retired rule.

1. **Push what you hold, now**, before anything else, as it is (the V2 commit `e8f4d0b640` included: it will be superseded by a later commit, not rewritten). Both delta reviews are delivered, so the head is not frozen for anyone.
2. **V3** (V2 only on sides of a triangle whose three corners are all shared points) is the right next form and I rule nothing until its table is in: family, class, bored ball, then the overhead over `mesh` and `sweep` against the split off, by surface kind, every row that moves, and `a_pierce_held_in_a_curved_face::a_wall_the_ruling_pierces_twice…` re-timed without the cap. The same rule as before decides it (`briefs/PR-7573-delta-major-2-ruling.md`, points 1 and 3): if it passes every line it lands without coming back; if it fails one, send me the table and stop. If the V3 runs died with the outage, start them again on a tree that holds today's main (they are quick now).
3. **If V3 fails too, the pair trigger as reviewed stays** and the three-face family goes to the owner with V2's and V3's numbers. Do not build a fourth form without telling me.
4. Then merge main again, the rest of the delta-fix list and the integration, one push, the report.

## certificate-decides implementer (PR 7615)

Your progress note of 13:00 UTC on 12-02 was the last I have; the report had not come. Merge main again (it holds PR 8040, so the slow legs you were waiting hours on are minutes), re-run what the merge moves, and finish the report as `briefs/PR-7615-after-the-outage.md` step 4 asks. The two fold cells stay red and un-re-pinned. The integration with PR 7573 still waits for that PR's final rule; I send its head.

## projected-spline implementer (PR 8033)

One review is delivered (no MAJOR); the other was cut off by the outage and is being resumed on the same frozen head `ffec9dcd479b`. Until it reports you get no findings from me, and you do not change anything a finding could be about. What you can do now, and push (the reviewer reads the head by its SHA, detached):

1. **Merge main.** It conflicts with what PR 8068 (another program's) landed in `demos/tour/src/teapot.rs`, `demos/tour/src/walls.rs` and two tracker rows: main now pins teapot wall 3 (the spout's union builds and does not mesh, its section edge on the belly's sphere a projected spline) on the very row this unit closes, with one sphere-trim pin for walls 2 and 3 (`teapot::sphere_trim_unmeshed`). Resolve by meaning: with this unit, does the joined pot with handle AND spout mesh closed and wound? If it does, wall 3's pin retires as wall 2's did and its row on the other program is updated as you did for wall 2; if it does not, say what stops it and leave main's pin for that wall.
2. **The slow rows on the merged tree** (fast now): the unit's ten slow rows, `mesh` whole with its slow set at ε 1e-9, the two mutants on the head's filter.
3. Send me a short note with the merge's resolution and what ran. Then wait for the fix list.
