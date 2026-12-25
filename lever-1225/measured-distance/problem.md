# The problem: what a measured distance between two parts means when they are not quite parallel

Read `docs/prompts/designer.md` in full first; it binds you. You design an
answer; you build nothing and edit nothing in the tree.

**Where to look.** Two trees, neither to be changed:
- `/home/user/cad`: main as of 2026-12-25, with the current `docs/DESIGN.md`,
  `docs/ERROR-DESIGN.md` (E3 to E5) and `crates/editor-core/CHECKS.md`. Read
  design text here.
- `/root/.local/share/cad-work/lever/measure`: the head of PR 11261 with its
  reviewer's probes (`git log`, `git diff origin/main...HEAD`). The code is
  `crates/editor-core/src/eval/measure.rs` and
  `crates/geom-brep/src/carrier_pose.rs`.

**What is wrong.** A document measures `distance` or `gap` between two faces,
or between poses (points, axes, planes) that it reads off them. The value feeds
assertions, definitions, the at-rest checks and a stackup's sensitivities. One
number is reported, and yet two faces of a real document are parallel only to
rounding or to within ε, so their separation is not one number.

1. On main, whether they are parallel and how far apart they are is read at the
   points where the carriers are stored. A 10 mm cap resting over a 3-4-5 wall
   (4.1e-8 rad off) refuses wherever it is drawn, as undecided near its
   sketch's origin, and as "not parallel" at 0.3 m from it.
2. PR 11261 reads both over the faces: the tilt is levered at the radius of a
   ball that holds both faces, and the separation is read at that ball's
   centre. Each face's ball stands about the mean of the face's corners.
3. That mean depends on how the face was made. A turned disc has corners only
   on its seam and an extruded one has two, half a turn apart, so the same disc
   is read at its rim or at its middle. The value moves by under ε, but its
   derivative by a lean moves from 0 to −25 mm/rad for a 100 mm disc, and a
   turned 100 mm flange over a 1 mm plate now refuses at a lean of 8 to 14ε
   that main reads. A face's cover has a centre too, but at a dual scalar that
   centre's derivative is not defined.
4. E3 says that parallelism is levered at "an upper bound on the extent of both
   operands together", and that the verdict means "constant separation across
   the faces". With the arm of 2, any point's separation is within ε of the
   number, and two far points can differ from each other by 2ε.
5. Two axes are read as whole lines. Two pins of 2 mm radius that stand 10 mm
   apart, the second leaning toward the first by 1e-6 rad, read 0 apart, since
   their axes meet 10 km away. An assertion of "at most 1 mm" holds, and one of
   "at least 9 mm" is violated. The same pins' faces refuse as not parallel.

**What needs deciding.**
1. What `distance` and `gap` mean, for each pair of kinds that they admit, as a
   statement about the two parts and in words that the author of the
   assertion would accept. When there is no one number, and what is said then.
2. If a number is read at a place, which place, and why that one: what it may
   depend on (the faces as sets of points, their boundaries, how they were
   made, where they were drawn), and what the derivative then means to someone
   who reads a stackup.
3. What the test for "parallel" has to show, over what, at `f64`, at
   `Interval` over a parameter box, and at the dual scalars.
4. What a measure between two axes or two planes read off faces means, against
   one between the faces themselves.
5. Which ratified text your answer keeps, contradicts or shows to disagree
   with itself, and the text you would write in its place: E3, CHECKS.md's
   table of what quiets a finding, DESIGN `[assertions.quiet]`, and what
   `crates/geom-core/README.md` says of levers and extents.

**Bounds that Ev has already set.** A lever is read from the geometry that its
verdict is used over (PR 7141). A new record that flows to a reader is stated
in the PR (PR 7141). Nothing at `f64` holds or decides a rounding bound
(PR 8299). All of it is open to challenge under section 2 of `designer.md`.

Check the numbers that you lean on. Small programs of your own outside both
trees are fine; a build of the kernel is slow, and is not expected.

**Report** as `designer.md` section 5 asks, at most 150 lines, as your final
message. Do not name your model anywhere in it. Work through at least these:
the cap over the 3-4-5 wall; the turned and the extruded disc over a square
plate, with the sensitivity to a lean; the flange over the small plate; the two
leaning pins, and two pins that do cross; a small boss at the end of a 2 m
beam; and a case of your own where your answer is least comfortable. Do not
read any branch under `analysis/`, nor `docs/DESIGN-FORK-LOG.md`, nor the
comments of PR 11261, nor `lever/briefs`, nor
`work/tally/two-axes-that-would-meet-far-off-the-pins-read-zero-apart.md` in
the second tree, whose list of options would anchor you. If you glimpse one,
say so.
