## For Ev

**Recommendation.** Both loops stop on their own progress and hold no number that stands for rounding. A march state is kept when its `f64` residual is within ε, with no share of ε and no `Interval` reading; a state not kept refuses on the arm the band reads for its residual. Limb 2 stops on the stall and work stops it already has. Last round I held a different march state; I withdraw it on two measurements below, and what I now recommend for the march and limb 2 is the state the other reports recommended last round. Three things in it are new this round and are yours to rule on: a narrow band just above the admission floor where the kernel still refuses, some of it slowly; the arm of the march's refusal; and a third loop of the same kind, limb 1's foot projection.

**The question.** Some iterations cannot improve past the spacing of adjacent floats at the coordinates they work on. What do they stop on, and what does their refusal say, with no fitted constant standing for rounding? Your principle (`crates/geom-core/README.md`, "Float rounding"): no `f64` site holds a rounding bound; what must account for rounding is evaluated at `Interval`.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 and 1024 m.
- *Session box*: no model coordinate exceeds 1000 m. *Admission floor*: the smallest ε a run is admitted at, 2e-13 m at K = 10 (the rule: (K − 1)·ε covers 16 unit roundoffs of the box, 1.8e-12 m).
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided. A refusal's *arm* says which of these its reading was.
- *March*: traces an intersection curve; each step ends with Newton *settling* a *state* onto both surfaces. *Residual*: the state's distance off the partner surface, in metres, at `f64`.
- *Certificate*: the proof run after the march. Its *limb 1* projects sample points onto a spline face (the *foot*); its *limb 2* subdivides a hull until its bound clears the band.

**What the code holds today, and why it goes.** The march predicts its rounding as a count of spacings (`SSI_QUADRIC_NOISE_ULPS = 2`, `SSI_SPLINE_NOISE_ULPS = 8`, times the spacing at the operands) and refuses before marching (`SettlingUnresolvable`) when that exceeds half of ε (`SSI_SETTLE_MAX`). Limb 2 stops early when its bound is under 16 times a rounding estimate (`round_floored`, `ROUND_FLOOR_FACTOR`) and then tells the user to split the edge. Each is a rounding bound held and compared at `f64`.

**The state.**
1. *March settle.* Newton keeps its lowest-residual state and stops when two corrections in a row do not lower it, or at its cap of 8. The state is kept when that residual is within ε. `Readout`, both noise counts, `SSI_SETTLE_MAX`, the refusal before the march and `SettlingUnresolvable` go. Boundary roots and corner crossings settle by the same rule.
2. *March refusal.* A state not kept refuses as today (`StepRefinementFailed` and its siblings), carrying its residual, on the arm the band reads for it: undecided up to K·ε, sign-certain past it. Today that ending is always sign-certain, and its comment justifies that by "`SettlingUnresolvable` refuses first".
3. *Limb 2.* It stops on the stall rule (two rounds that do not lower the bound) and the work cap it already has. `round_floored`, `ROUND_FLOOR_FACTOR`, the kernel-limit story's rounding and extent factors and its "split the edge into shorter edges" ending go; the story names the stop that fired.
4. *Limb 1's foot* (new this round). The projector stops on its own progress, instead of accepting only within an absolute 1e-13 m (`PROJECT_EPS_POINT`), which is less than one spacing past 512 m.
5. *Sentences for "Float rounding".* "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."
6. Re-posing an operand stated far from the origin is its own tracker row.

**What it costs inside the box.** A plane against a cubic spline wall about 1 m across, both moved along y and z; release build; `origin/main` at `4e91ffa08a`. "Final state" is items 1 and 4.

| ε (m) | today | final state |
|---|---|---|
| 2e-13 (the floor) | certifies at 0 m; refuses from 100 m | certifies to 100 m; 300 m: the certificate refuses after 9.7 s; 520, 700, 900 m: the march refuses in 12 ms |
| 4e-13 | certifies to 100 m; refuses from 300 m | certifies to 300 m; 520, 700, 900 m: the certificate refuses after 8.4 to 8.9 s |
| 6e-13 | as at 4e-13 | certifies everywhere (2.4 s past 512 m, 0.4 s nearer) |
| 1e-12 | certifies to 300 m; refuses from 520 m | certifies everywhere (0.4 s) |
| 2e-12 to 1e-10 | certifies, except the foot refusing at 520 m (4e-12, 1e-10) and 900 m (1e-11) | certifies everywhere |

- Today's refusals at 2e-13 to 1e-12 are immediate and say "move the geometry nearer the origin". The foot refusals end "nothing the caller changes settles it"; they are the open row `work/sectarms/a-chart-limb-1-foot-refuses-a-pose-far-from-the-origin.md`.
- Cylinder against sphere: certifies at 500 and 1000 m at the floor, worst state half of ε, where today refuses (measured last round, at `2c357c9f08`).
- A wall moved along x only: its residual never reads the far coordinate (2000 states, all under 0.001·ε at 1000 m), so the settle is untouched. The certificate refuses it from 600 m at 2e-13 and from 800 m at 4e-13 (debug-build figures from an earlier round, not rerun).
- Limb 2: rims of radius 335 to 900 m at 4e-13 to 1e-12 refuse with the kernel-limit story in 16 to 64 ms, with the early stop or without. Across the suite the early stop fired twice; without it the same tests pass, at hull work 264,788 against 264,780 (last round).
- The whole `geom-brep` suite at 1e-9: today 1261 pass and 1 fails (it fails on main already); final state 1256 pass. The five that change are the four tests pinning `SettlingUnresolvable` and the foot's guard row, whose 2000 m pose now certifies.

**Two alternatives measured and rejected** (they were my state last round).
- *Keep a state only within half of ε.* Then the 6e-13 rows at 700 and 900 m refuse; kept within ε they certify. Half of ε buys only speed on rows that refuse either way (12 ms instead of 9 s).
- *Read a refused state's residual once at `Interval`*, and say "the coordinates cannot resolve this" where the enclosure contains zero. At the refused states the enclosure is typically 16·ε wide at 520 m at the floor and up to 27·ε (29 to 48 at 1000 m), and a state must be 16·ε off the curve before it excludes zero. The band already calls 10·ε definitely apart. So the reading answers "cannot resolve" for every state the band leaves undecided and for some it decides: it adds nothing to item 2. The `f64` residual at those states is at most 2.3·ε, about 4 unit roundoffs of the box and inside the 16 the admission rule allows. A state stalled by rounding in an admitted run is therefore always within the band, which is what makes item 2's arm right by construction.

**Rulings.**
1. *The band above the floor.* For a spline operand from about 300 m out, ε under about three times the floor still refuses: three rows of the table at the march at once, four at the certificate after 8 to 10 s with an undecided reading. Today these rows refuse at once with the true lever; that story is lost. No report stated this before; the earlier figure for the march inside the box was "nothing refuses". I recommend accepting it, and filing the slow refusal (the one-arc tube runs all 20 rungs). The alternatives: a typed "move it nearer the origin" needs either the `Interval` reading above, which cannot tell these states apart, or a count of spacings, which the sentences forbid; or the admission floor rises about three times, a number fitted to one body, which I do not recommend on this evidence.
2. *Item 2*: the refusal's arm read from the band.
3. *Item 4*: the foot projector joins the two loops. Its tracker row proposes closing it by an acceptance "relative to the coordinates' resolution", which is a count of spacings; under the sentences it closes by the stop instead.
4. *The sentences* as in item 5. I drop my clause "and claims a cause only where an enclosure shows one": with no reading left it binds nothing.

**Confidence.** Items 1 and 3 and the table: sure, measured. No `Interval` reading: sure of the widths, likely of the conclusion. Item 2: likely; not built. Item 4: likely; I measured a crude form (the lowest-distance iterate returned at the cap, which is still a point of the surface with its distance certified), and the stop rule proper is not designed.

## For the orchestrator

**What moved me.** Not the other reports' arguments. Both rest on figures of mine from two rounds ago that I withdrew ("no state refused", "the share inert"), and neither answers my round-3 point that a state can stall past ε inside the box. That point stands and is measured again: at the floor the wall at 520 to 900 m has a state between ε and 2·ε, so "the march: nothing" is wrong there. What moved me is this round's two measurements: the half-ε share loses certifications, and the enclosure at the refused states is wider than the band. I now hold the other reports' march state, with items 2 and 4 and ruling 1 added. One report's addition, the stall stop in `ssi::refine::refine_by_certificate`, I support; the 9 s `TubeNotOneArc` rows are the same kind of defect. I am no longer apart from the other reports on the state; what is left for Ev is the four rulings.

**What I ran.** A scratch worktree of `origin/main` at `4e91ffa08a`, release, my own target directory, every build and run through the build slot.
1. A standalone test. Wall and plane moved 0 to 1000 m along y and z, along x, and the wall with knots offset to [100, 101], [1000, 1001], [3000, 3001]; ε 2e-13, 4e-13, 1e-12. At 2000 stations a Newton on the residual keeping its lowest state, then the residual at `Interval` (`implicit_residual` over the lifted wall and plane) at the state and over the state's adjacent floats. Worst `f64` residual at the floor: 0.47·ε (100 m), 0.83·ε (300 m), 2.07·ε (520 m), 2.34·ε (1000 m); at 4e-13, 1.03·ε and 1.17·ε; at 1e-12 at most 0.47·ε. Zero lay inside the point and the cell enclosure at all 2000 states of every row. Along x and with offset knots every state was under 0.001·ε.
2. The march under patches switched by an environment variable: settle target 1% of ε with no noise term and no refusal; Newton as item 1; accept at a share of ε (0.5 and 1.0); the step test's allowance ε plus the starting state's own residual; the boundary root settle keeping its lowest residual. Rows: ε 2e-13 to 1e-10 by 0 to 1000 m. At share 1.0 the results are the table. At share 0.5 the rows 2e-13 at 300 m, 4e-13 at 520 to 1000 m and 6e-13 at 700 to 1000 m refuse `StepRefinementFailed` in 10 to 17 ms.
3. Today's code on the same rows (the "today" column).
4. The foot projector returning its lowest-distance iterate at the cap: all 20 rows at 2e-12 to 1e-10 by 300 to 1000 m certify.
5. The whole suite at 1e-9: as today, and with 2 (share 1.0) and 4 together.

**Limits.**
- One spline body. The quadric and offset-knot march figures are last round's, on `2c357c9f08`. The 1000 m rows reach 1000.8 m, just outside the box, and are left out of the table; they behave as the 900 m rows.
- The ℝ⁴ crossings (`ssi/pair.rs`) were not patched this round; the rows run the chart lane only.
- The suite was not rerun at 1e-12. Last round, at share 0.5, two more tests changed there: `plane_nurbs_readings::the_plane_reads_the_section_its_lane_read` and `implicit_chart_section::a_very_large_sphere_cuts_the_strip_in_two_arcs`.
- A row I reported last round, this wall certifying at 1000 m at 1e-12, did not reproduce on this commit: without item 4 it refuses `FootPointInconclusive`.
- Item 2, a proper stall rule for the foot, and the curve projector (`crates/geom/src/curves/projection.rs`, same acceptance) are not built or measured.

**To file** (I am read-only).
- On the open foot row: the frontier is inside the box at ordinary tolerances (520 m at 4e-12 and 1e-10, 900 m at 1e-11), and its "what closes it" becomes the stop rule if ruling 3 is taken.
- An issue: `TubeNotOneArc` after 20 rungs and 8 to 10 s on poses whose coordinates cannot resolve ε.
- With `SettlingUnresolvable` gone, the comment at `crates/geom-brep/src/ssi.rs` near line 1681 and the ending below it are re-worded (item 2). Past a build that sign-certain arm ends in the defect ending, which is wrong for a state stalled by rounding.
- Already failing on main: `recourse_roster::every_decided_name_is_read`.

**Clean-up.** Worktree, target directory, logs and scripts removed; nothing running; `/home/user/cad` untouched.
