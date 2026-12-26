# PR 10552: confirmation of M2 at `a84e36951e`

**M2 is fixed at this head.** No new MAJOR or MINOR; 2 NOTE. The branch has since
to merge main again, so this holds for `a84e36951e` and not for what comes next.
The base is the merge base, `61d1f36fd3`, built on its own.

1. **M2.** `r52_slivers`, 342 files at stated uncertainties 1e-9, 1e-7 and
   1e-6 m: 253, 188 and 162 import at ε 1e-9, 1.37e-12 and 1e-6, on base and head
   alike. None changed its answer, volume or edges. A finer set of my own
   (`r52_fine`, 2,640 files: five half-angles from 0.02 to 1.55, uncertainties
   from 1e-9 to 1e-4 m, half-widths from 1e-6 to 1 rad) also changed nothing at the three ε.
   DEMONSTRATED.
2. **m6.** Through import (`r52_ball`), with PR 10476 in the head: an s-bend's
   ball joins to 0.9 ε in each of the three directions tried, at the three ε. I
   did not run `ball-on-the-merge.rs` itself. The new unit test covers its
   rings and directions in both orders, and I read it but did not run it.
3. **The delta, by reading.** M2: an edge on the ruling that the run reads the
   walls apart on goes to the section, and the edge is asked before the walls.
   m1: walls whose apexes each lie on the other are offered a finer tolerance.
   m5: its test pins the split between the two bands; I did not run its mutant.
   **m2 and m3 are not fixed in code.** The doc of `shared_ruling` now says so
   and a P3 row holds the figures. That is honest, and it is a choice to know of.
   The PR's own bar tests pass at the three ε.

**NOTE 1.** The body says that a ball up to 0.9 ε off "in any direction, joins".
Between bends to one side of rings 1 and 3 m, it joins to 0.6 ε and refuses at
0.9 ε, with a miss of 1.00 to 1.03 ε at ε 1e-9 and 1e-6 (up to 1.42 ε at 1.37e-12).
The refusal looks true; the sentence is too wide. DEMONSTRATED.

**NOTE 2.** No hosted tests ran on this head. Its one check, `merge ref`, failed
because the branch conflicts with main (`build.rs`, `tangent`: main renamed how a
section's escalation is read). The gate is still to run on the merged head.

## Again at the merged head `f13404a1cc`

**Still fixed**, against its merge base `cfe2003885`. The PR is merged since, at
`ba7a676705`. The same 342 and 2,640 files import on both, 253, 188 and 162 of the
first at ε 1e-9, 1.37e-12 and 1e-6, with equal volumes and edges, and no answer
changed from `a84e36951e`. The balls answer as before. The PR's bar and pipe tests
pass at the three ε (11 and 14). Nothing new.
