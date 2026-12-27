# Review of PR 11824: a plane section inside one round wall

Head `8cf6b87be`, merge base `defc1d09a`. **Verdict: APPROVE-WITH-FIXES.** No
MAJOR. Nothing unsound came in, and nothing that main reads was lost or changed.
The fixes are a wrong cause stated in three places, and a missing test.

"Ran" is a build at optimisation level 1, "read" is the source alone. My
hand-written files have R = 10 mm, state an uncertainty of 1e-5 mm, and were
read at ε 1e-9. The findings that matter most are 1, 2 and 6.

## MINOR

**1. The P1 row's cause and scope are wrong: a trimmed spline is read over its
whole knot domain** (ran, sure).

- **Cause.** Export writes a hyperbola edge that a later cut shortened with its
  whole spline, the edge's vertices inside it. `endpoint_params`
  (`geometry.rs:182`) gives a spline edge the whole domain, and `use_edges`
  (`normalize/singularity.rs:447`) hands that span to `walk_loop`. One edge's
  last sample is then up to 4.4 units from the next one's first, that step
  cannot be certified, and the walk answers `None`. The half turn plays no part.
- **Proof.** In 44 refusing files I cut those splines at their edges' vertices
  and changed nothing else. 42 come back on the head. The other two pass the
  winding and refuse at rest.
- **Scope.** The row says one body, and none in a random draw. It also refuses
  with the slot at `x = ±0.05` and `−0.3`, at half-width 0.1, and at lean 0.9;
  for one half of the cut cone, slotted and never united, so with **no** edge
  inside a wall; for eight slabs of the cone; and for 2 of the 49 bodies of my
  draw at 1e-9 and 2 of the 67 at 1e-6.
- **Separate cause?** Yes: main refuses alike, before any edge is built. But the
  PR's hyperbolas come back only while no later cut trims them.
- **Also wrong because of it:** the PR body ("one body"; the refusals sampled
  each stop at a drilled hole's edge) and the test comment "Import reads no face
  of a cone round whose axis such a window's hyperbolas wind".
  `partial-bspline-edges-are-refused-for-domain-pinned-parameters` recorded this
  pin and was closed on 2026-11-18, while the winding pass still reads by it.
- **Class:** whatever reads a printed spline edge's `t0, t1` before the build.
  `printed_normal` does, harmlessly, since the plane is the same.

**2. No test holds the check that keeps a wrong curve out** (ran, sure). With
both readings of the printed curve taken out of `plane_section` (`lies_on` and
`on_description`), all of `step-import`'s `all` binary still passes, and so do
the 41 tests of `build`. That mutant takes in, from my files, an ellipse 8
uncertainties off its section, a bump of 10 between the sample points, and waves
of 10 out of the plane. The PR's tests ask only that good files come in.

**3. The plane hangs on the chord of the built ends, so a long arc can refuse
because of a short one beside it** (ran, sure). Main refuses these too.

- Exact files refuse: lean 1e-3 with the ellipse split 1e-3 rad apart, and lean
  1e-5 split 0.3 rad apart. The short arc reads as a parallel, its vertex is
  footed there, and that shift over the short chord tilts the long arc's plane.
- With both vertices 0.3 uncertainties off along the ruling, splits of 0.1 rad
  (1 mm) or less refuse. The same files with a circle come in.
- With the printed normal used as it is (mutant 1), ten such files come in and
  others refuse, so neither plane serves all.

**4. A small miss is told as a missing construction** (ran, sure). A print 1.5
uncertainties off its section refuses `NotYetSupported` and points at the "no
plane cuts" row. `lies_on` (`build.rs:2264`) answers before `on_description`
(`:2271`), which would say by how much the file misses, and does say so once
`lies_on` is taken out (mutant 4).

**5. Spheres changed too, and no text or test says so** (ran, sure). A sphere in
two faces that share a leaning circle now comes back: 30 of 36 files, against
main's 6, and correctly. The other 6, at lean 1e-6, refuse typed.

**6. An open conic whose print runs past its vertices refuses** (ran, sure;
found by the author, and main refuses it). From 1e-5 mm of overrun, hyperbolas
and parabolas refuse, and only the whole ellipse comes in. **Leaving it to
`on_description` does not fix it:** without `lies_on` (mutant 4) no verdict of
232 such files changes, since `on_description` measures the whole trim too, and
then blames the file for a miss. **Taking both out is unsound:** the later check
lets in prints that wave by 10 uncertainties between the vertices (mutant 6).
The print has to be cut at its vertices and still held to the file's band.

## NOTE

- **7. "The certificate then reads whether the second lies on it" is not so**
  (ran, sure). Where the ends are in the band of each other, both checks read
  the printed curve and never the second built end. A second end off the plane
  is caught later: by the edge description's end residual, by the span, or at
  rest. All refuse typed, so it is sound. The PR body says the same.
- **8. Short spline arcs refuse where the same `ELLIPSE` comes in** (ran, sure).
  0.03 mm refuses and 0.1 mm comes in. The P3 row discloses it. With the width
  gate gone (mutant 8), 20 more come in, each within its print's uncertainty, so
  "the file's precision" is arguable (unsure).
- **9. A generator that reads undecided is now passed over for the section**
  (read, likely), where main refused. `[surfaces]` supports it. Undisclosed.
- **10. "Printed to 7 and to 8 digits come back" holds for the five bodies
  tested** (ran, sure). In my draw at 1e-9, 19 of 39 cut trips at 7 digits and 27
  of 39 at 8 refuse, mostly at rest or at a drilled hole. Main refuses them.
- **11. The dispatch names `crates/step-import/README.md`,** which does not
  exist on main or on the head (sure).

## The dispatch's questions

1. **Unsound? No** (ran). All 268 accepted files that I sampled, with a check
   that uses no kernel code, are built within the uncertainty of their print.
   Refused: an ellipse shifted by 1.5 or scaled by 0.9 uncertainties or more,
   waves out of the plane from 0.9, bumps between the 17 points from 2
   uncertainties to 1 mm, an arc run twice, a back-and-forth print, the other arc
   and the ellipse turned round. Right, or refused typed: leans from 1e-7 to 1.565
   rad, arcs within 1e-6 of a half and a whole turn, parabola, hyperbola, near
   the apex. A spline longer than its ellipse, or closed with its start inside the
   edge, gives the right arc (76 files). For open conics, see finding 6.
2. **Lost? No** (ran). Volume, cells and face kinds, paired with main:

   | set | ε | trips | newly read | lost or changed |
   |---|---|---|---|---|
   | random tubes, 3 uncertainties, 7 and 8 digits | 1e-9 | 245 | 126 | 0 |
   | the same | 1e-6 | 335 | 200 | 0 |
   | the same | 1.37e-12 | 145 | 90 | 0 |
   | controls: slots, halves, balls | 1e-9 | 520 | 73 | 0 |
   | hand-written | 1e-9 | 493 | 238 | 0 |

3. **Ends in one band:** finding 7. 4. **`printed_normal`:** 1 above, finding 8.
5. **Cost: no concern** (ran). Tubes cut 4, 8, 16 and 32 times, two ellipses to a
   cut, import whole in 0.04, 0.09, 0.20 and 0.63 s.
6. **Rows:** P1, finding 1. P3 is true as tested. The closed one omits spheres.

## Mutants

18, each on 73 tests (32 related ones of `all`, 41 of `build`) and 609 files.

- **Killed (6):** chord's part never removed, chord's part always removed, 2
  points for 16, ellipse's stated axis unused, section built once either end is
  ready, open conics refused.
- **Survive and change files (4):** both checks gone (+51, wrong curves among
  them: finding 2); width gate gone (+20, good); width in band counted as wide
  (+4, good); area taken from the first pair of points alone (−4).
- **Survive and change no verdict (8):** `lies_on` alone gone, `on_description`
  alone gone (each covers the other), the "ends stand across" refusal gone,
  `running_with` gone, 3 points for 16, circle's stated axis unused, section
  offered inside one face too, undecided conic arc told as text.

## Style

Exercised: Q1 to Q7.
- **`build.rs:2277` `open_conic`** (Q1, sure). It cuts the section a second time, and
  repeats `topo::chord_join::open_conic_arc`, which is `pub(crate)`.
  `ConicBranch::arc` returns the `Curve3::Nurbs` that is wrapped by hand here.
- **`build.rs:2283`, its error type** (Q7, likely). `Result<Indeterminate,
  String>` as an error holds a refusal in an `Ok`.
- **`build.rs:2264`, `:2271`** (Q7, sure). One print is measured twice
  against one curve. The generator path chooses among candidates; this does not.
- **`build.rs:2209`** (Q2, Q5, sure). Finding 7's comment describes no check here.
- **`bands_of_one_round_wall_come_back.rs:186`** (Q3, Q4, sure). The test skips
  the windowed hyperbola for finding 1's wrong cause, so nothing covers a
  hyperbola inside a wall that a later cut trims.

# Second look, at the fixed head `07f9eaf1b`

Main as merged there: `ab6c93b63`. **Verdict: APPROVE.** Findings 1, 2, 3, 5
and 6 are met, and 4 is answered in the body, with a reason I accept: a helix
too is a curve inside one wall. Nothing below has to hold the merge.

**Is the cut stretch the one held to the file's band? Yes** (read, and ran).
`plane_section` cuts an open conic's print at the feet of the built ends and
gives that stretch to `lies_on`, at ε_in. `on_description` is gone from it.

**What came in** (ran, 1e-9). The first look's 609 files: ten more read, the
exact ones of finding 3, and none is lost. The 232 cones and 292 new ones:
overrun hyperbolas and parabolas come in. A wave or bump of 1.5 to 1000
uncertainties between the vertices refuses at every overrun, and so does a print
run three times, run backwards, or stopped short. The 44 cones with trimmed
splines all come back (42 before).

**Against main** (ran). Volume, cells and face kinds:

| set | ε | trips | read here | read on main | lost or changed |
|---|---|---|---|---|---|
| random tubes | 1e-9 | 245 | 171 | 46 | 0 |
| random tubes | 1e-6 | 335 | 296 | 95 | 0 |
| random tubes | 1.37e-12 | 145 | 121 | 32 | 0 |
| controls | 1e-9 | 600 | 374 | 302 | 0 |

**Mutants.** Clean, the whole `all` binary passes at 1e-9 (571), and `build`'s
41. The four telling ones are now killed: no check of the print, the width gate
gone, in band counted as wide, the area from the first pair alone. So are three
new ones: the print not cut, the printed plane never kept, and always kept. One
new one survives, and is finding 12.

**12. MINOR. A small overrun refuses where a large one comes in** (ran, sure).
`between_vertices` keeps a print's end that stands within `file.band().escalate()`
of its vertex, ten uncertainties, and `lies_on` then allows one. So a hyperbola
or parabola that overruns by about 1 to 10 uncertainties refuses, and one by more
comes in. Main refuses both. Handing `zero()` in place of `escalate()` (mutant 8)
reads all 37 such files. It lets in no print that
strays between its vertices by more than the file's band, and no test fails.

**13. NOTE. Keeping the printed plane costs a few rounded files** (ran, sure).
Two 8-digit trips at 1e-9 (a tube, and a slotted cone) came in on the first
head and refuse now, at rest and at a slot's edge, both undecided. With the plane always leaned (mutant 6) both read. The
plane may now miss the second end by up to ε, which later readings add to. It
buys ten exact files, so the trade looks right. Main refuses both.
