# this-lane: review of PR 10424 at 6e3c013d96a7d74539a607f056827eb179366139

## Verdict: APPROVE-WITH-FIXES

I found no wrong body. About 60 fitted bands (tee, shaft, oblique and offset rods, holes through a sphere, a plane out of square, scales 1000 to 0.001, offsets of 1 and 100 from the origin, radii down to 1e-7 and up to the growth stop) each lie within ε of a ball that I rolled without the kernel. All pass tiers 1 to 3.

The shared carve is byte-identical to the merge base on 9008 coaxial requests.

What needs fixing is small:
- two wrong refusals with an untrue sentence;
- a refusal table that is not complete;
- one new assertion that cannot go red for the fault it names;
- the known "far parts" gap, which the PR body leaves out;
- stale docs.

All probe results are on 6e3c013d, at ε 1e-9 unless noted.

## Findings

No MAJOR.

**MINOR 1. A crossing that exists is refused as "does not cross … exactly once", next to a tangent seam.** `crates/sweep/src/blend/fitted.rs:325-357` (closure), `:595` (message). DEMONSTRATED.
- Body: a tee (pipe 10 mm, branch 6 mm), with the pipe turned so its seam runs at height y inside the branch's rim.
- Every y from 3 to 5.995 mm builds, for balls of 1, 2 and 3 mm.
- These refuse `UnsupportedChain`, "a support's seam does not cross the band's edge on it exactly once":
  - ball 1 mm at 5.999 and 5.9999;
  - ball 2 mm at 5.999 (5.9999 builds);
  - ball 3 mm at 5.9999 (5.999 builds).
- Cause, seen by printing the values: near tangency the seam's half-plane holds two sections of the band, one for each piece of the seam. The start is the nearest growth sample (`nearest_center`). Where that sample falls past the middle (z = -4.2e-5 for a corner at z = +1.1e-4), the solve goes to the opposite section (witness z = -2.34e-3).
- The guard then refuses, so the body is safe. But the sentence is untrue, and whether it fires depends on where the growth sampled.
- The window is narrow: the 90 other tees at whole-degree turns showed no case.

**MINOR 2. A one-edge rim where both walls' seams meet at slanted half-planes refuses, with the same untrue sentence.** `fitted.rs:262-268, 311, 379-396, 589`. DEMONSTRATED.
- Body: a 10 mm ball with a 2 mm hole at offset (0, 1), the hole's seam at -30 degrees, so both seams end at the rim's only vertex.
- It refuses at ε 1e-9, 1e-6 and 1.37e-12. Turning the hole by 0.01 degrees builds (at 1e-6 that turn is still inside the tolerance and refuses).
- Cause: `plan` solves the closure in one support's half-plane, and `crossing(closes = true)` then requires the other support's seam to cross at the row's ends too. Each seam does cross its trim exactly once.
- With both seams in one half-plane it builds (offset (1, 0), hole seam 0).
- The body's table does not name this shape, nor does `work/canal/a-fillet-along-a-general-edge-that-ends-is-not-carved.md`.

**MINOR 3. The new "no two crossings share their record" assertion cannot see the fault it was written for.** `crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs:281-289`. DEMONSTRATED.
- I planted a carve that records `Leaves` at every crossing (`surgery.rs:4833`). All five kernel rows stayed green, the full tee and the shaft included.
- After the boolean, the pipe's seam on the two sides of the rim is two edges with two keys, so the records differ without the sense.
- The comment there ("two crossings can share their edge and their band") is untrue of these bodies. The body's sentence that the kernel's rows "now also hold" this overstates.
- Of the two new bodies, only `crates/pncad-py/tests/test_crossing_fillet.py` sees the names, and it is skipped unless `CAD_PY_SLOW=1`. `edit_ladder_rim.rs` pins `Enters` on another shape.

**MINOR 4. The PR body does not say that a band can now be carved without any check against itself.** `work/canal/a-grown-bands-far-parts-are-not-read-against-each-other.md` (P1, open). BY INSPECTION.
- That row says nothing reads whether a grown band runs into a far part of itself. Until this PR no grown band was carved, so it could make no body.
- The `sweep` README keeps the gap under *Not yet*. The PR body does not mention it, although its first claim depends on it.
- I looked by hand for a plane, cylinder or sphere rim that shows it and found none.

**MINOR 5. The refusal table is not complete.** PR body, "What is filleted, and what still refuses".
- DEMONSTRATED but not listed: `RingClearance`, `FaceClearance` and `ReachSpent` (the band meets an edge, face or other band), and the two shapes of MINOR 1 and 2.
- BY INSPECTION, not listed: `Unfitted` and the `UnsupportedGeometry` for a seam that touches or runs along the trim (`fitted.rs:553, 580`), "two seams of one support" (`:210`), "another band of the request takes this edge" (`:175`).
- The recourse printed with `UnsupportedChain` ("blend chains of plane–plane links … TRANSVERSE CAPS") does not help with any of these.

**MINOR 6. Several refusals and choices are held by no row.**
- A text search finds no test for the sentences at `fitted.rs:175, 204, 210, 217, 553, 580, 595`. So the table's row "a vertex where neither wall has a seam, or where an edge that is no seam meets it" is unheld.
- DEMONSTRATED by planted faults, run on all rows but the tee and the shaft (not run on those two): dropping the `in_a_section` check stayed green, and inverting the preference for a one-seam closure stayed green.

**NOTE 7. A real double mint of one crossing is now a silent tie.** `crates/editor-core/src/names/emit_blend.rs` (the `true` passed for every `BandCross`). BY INSPECTION. The comment gives N4 as the reason. The cost is that a crossing recorded twice by a carve fault no longer refuses as "minted twice", which is how this PR's own name defect was found.

**NOTE 8. `BandSlit` is unique but may not be stable.** `fitted.rs:262-268`. BY INSPECTION, likely. The slit starts at the first one-seam crossing in the run's order, and that order starts from an edge key. An edit that reorders keys could move the slit to another seam and change its name. "`BandSlit` beside it has no such defect" holds only for uniqueness.

**NOTE 9. Order can change which refusal is given, not whether one is.** DEMONSTRATED. Two tee roots at the touching radius: at r = 3.4999 mm one request refuses `ReachSpent` and two requests refuse `FaceClearance`. Nothing built in one order and refused in another.

## The eight claims

1. **No wrong body: holds in all I tried.**
   - Volume of the added or removed material, against my own quadrature:

     | body | kernel | mine |
     |---|---|---|
     | drilled ball | -9.4230e-9 ± 9.0e-11 | -9.4225e-9 |
     | oblique tee | 6.4664e-9 ± 7.6e-11 | 6.4604e-9 |
     | hole at 25°, offset 3 mm | -2.2444e-8 ± 9.9e-10 | -2.2456e-8 |
     | hole at 40° | -2.4667e-8 ± 1.1e-9 | -2.4671e-8 |

   - Radius bisected to the growth stop: hole 3.02825 mm, tee 18.7744 mm. The last radius that builds is still within 1.1e-10 of the ball.
   - ε 1e-6: oblique, sphere and seam cases pass. ε 1.37e-12: the sphere cases pass.
   - Later operations: mirror (axis and skew), split and boolean clear of the band, and blending the ends afterwards are right. Splits and booleans that meet the band refuse, typed. So does a bore of the pipe clear of the band, because the boolean gate reads the face's kind.
2. **Seam vertices: safe, but refuses wrongly in two places** (MINOR 1, 2). A seam that crosses the trim but not the rim (y 6.2 to 6.3636 mm) refuses `RingClearance`, as it should. So does a pole inside the trim.
3. **Order and reach: holds.**
   - Two roots in either order, and in one or two requests, give equal counts at r 1, 1.9 and 2.1 mm.
   - Ends together, before or after the root all build at 10 µm clear and all refuse at 10 µm past.
   - Planted: reading the reach on the body instead of the completed copy turned one row red; skipping the reach turned two red.
   - Validation of the operand read the same after every call, refused ones included.
4. **Direction of a trim: holds; I found no missed consumer.**
   - I read certify, placement, rigid move, mirror, the join test, `edge_join` and `chord_join`. Only `chord_join` reverses a parameter, and it turns the row.
   - Mirrored twice, the band is still on the ball. Planted, `back` always false: three rows red.
   - The trap that remains is style finding S1.
5. **Shared carve: holds, DEMONSTRATED.**
   - 9008 requests through `fillet_edges` and `chamfer_edges` at head and at 352cc1b5752: revolutions with cone, sphere, torus, cylinder and plane walls; discs, bosses, bores and collars of 2 to 5 arcs; the six flat-chamfer parts; single rims, reversed selections, pairs in both orders, short selections, all rims at once; four sizes.
   - 6643 built, 2365 refused, 0 panicked. Keys, surfaces, senses, rings, carriers, parameters, descriptions, vertices, naming records and refusal values were identical byte for byte, apart from the new sense field.
6. **Names: consistent by reading.** `BandSense`, `Enters`/`Leaves` and the N2 text agree. I ran no document round trip and no edit.
7. **Refusals: typed, no panic met.** Two sentences are untrue (MINOR 1, 2) and the table is incomplete (MINOR 5). I found no way to reach the eight `unreachable!`s of `fitted.rs` and `cycle.rs`.
8. **Tests.** Planted faults, run on the PR's own rows:

   | fault | result |
   |---|---|
   | half-plane test always true | 2 red |
   | trim direction dropped | 3 red |
   | band face's sense flipped | 3 red (refused as inside-out) |
   | reach skipped | 2 red |
   | reach on the uncompleted body | 1 red |
   | crossing sense constant | green, tee and shaft included |
   | closure preference inverted | green, tee and shaft not run |
   | section check dropped | green, tee and shaft not run |

   The drilled ball and the out-of-square rods have no volume check. The body's table shows that as a blank.

## Deviations from the spec

- Reported by the PR: the two unbuilt closed shapes; the tee and the shaft not re-run at 1e-6 and 1.37e-12; no full gate on a draft; the changed `BandCross` spelling.
- Not reported: MINOR 1, 2 and 4.

## Style

- **Idiom and structure: 4/5.** `cycle.rs` is one mechanism with two callers and a plain plan type, and the old rim gives identical output through it. The mixed rim still has its own trim loop.
- **Test quality: 4/5.** The rolling check is written without the kernel and the volumes are quadratures from the definition. Five of eight planted faults went red. One new assertion is vacuous, and most new refusals are unheld.
- **Doc and comment honesty: 3/5.** The new files' heads are short and true. Several older docs that this change made stale were left.

Questions exercised: Q1 to Q8. The ones marked * matter most.

- **S1*. `crates/geom-brep/src/description.rs:243-247`: `try_map_images` keeps a `BandRow` as it is, "and states no image".** Sure of the text, likely as a trap (Q1, Q2). The function is documented as the one walk for a selector whose carrier's parameter changed. A `BandRow` now carries a direction, so a caller that reverses the parameter gets a wrong row. `chord_join::run_back` has to patch it with a separate `turned()`. No caller is wrong today. Class: a doc that a new field made false.
- **S2*. `crates/sweep/src/blend/surgery.rs:85-112`: the module head still narrates the annulus's carve.** Sure (Q1, Q6). It lists the split, the strut, the closed-edge `mef`, the `kef` and the closure `kev`, and says "the same six moves", while `cycle.rs:12-24` states the same carve in four steps. One mechanism is described twice, and the older text sits where the code no longer is.
- **S3*. `crates/sweep/src/blend/build.rs:107-110`: `band_faces` is documented as "one per CLOSED chain (the fillet's torus, the chamfer's cone frustum), in first-link-edge order".** Sure (Q6). Fitted bands are now appended after those, in the verdict's order, and are splines. This is a public field.
- **S4. `surgery.rs:5285, 5340, 5346`: docs still give "the hostless host" as a user of `flank` and of the mixed rim's trims.** Sure (Q6). That case moved to `cycle.rs:407`, which now takes both supports. The class is the same as S2: the move left its explanations behind.
- **S5. `surgery.rs:5838-5878`: the mixed rim keeps its own loop of `flank`, feet check and trim.** Likely (Q1). `cycle::trim` is now the general form. Whether the mixed rim fits the shared carve is not said anywhere I read.
- **S6. `crates/sweep/src/blend/naming.rs:260-269`: `meridian_splits` says "where the band's MATE trimline crosses", and `rim_feet` says "on the HOST support".** Sure (Q6). In the fitted caller a seam may end on the host alone; then the crossing is on the host's trim and the plain foot is the mate's. One line of that comment is also unwrapped, at about twice the file's width.
- **S7. `crates/sweep/src/blend/cycle.rs`: operation and refusal strings still say "annulus" ("annulus rim kef", "the annulus band merged back into one of its own supports").** Sure (Q5). They now name failures of fitted runs, which no reader would call an annulus. `lone_trim` serves either support, but its strings say "lone host".
- **S8. `fitted.rs:447-453`: the fitted caller passes `trims: [None, None]` in every arc, then describes the trims itself after the carve.** Unsure (Q4). The optional spec exists for one of the two callers, and the other gets a scaffold chord or a made-up circle first. The reason (the surface must be worn first) is real and is stated in `cycle.rs`'s head, not at the field's use.
- **S9. `crates/sweep/tests/a_fillet_along_two_crossing_cylinders_is_carved.rs:281-284`: a comment that is untrue of the bodies under test** (MINOR 3). Sure (Q6, Q7). It reads as the reason for the assertion, so a reader will believe the kernel guards this.
- **S10. The sentence "a support's seam does not cross the band's edge on it exactly once" serves four states:** none, several, off the closure, and the wrong section chosen. Likely (Q5). In both cases I reached, the literal statement was false.

## What using the change showed about its scope

The scope is right, and the door is ordinary to use. What a user meets next is that a filleted tee can hardly be cut again: a split through the band, or a bore of the pipe even clear of it, refuses because of the band's surface kind. The body does not say so.

## Not checked

- Names through a document: radius and rod edits, save and load, the Python rows.
- The tee and the shaft at 1.37e-12. At 1e-6 I built other tees and oblique rods, not the PR's own rows.
- `demos/`, STEP export, the interval scalar, clippy and the gates.
- STATUS and tracker lint.
- `crates/sweep/README.md` and `crates/geom-brep/README.md` were read in their changed parts only.

## Runs looked up

- Probe runs 52350959055 (sweep, 1e-9), 52350889841 (1e-6), 52350924837 (1.37e-12), 52352705280 (geom-brep) and 52353675385 (topo): all success, on 2ed8a23cc28, which is the frozen head plus one commit to `.config/nextest.toml` only, as the body says.
- 52332655878 (editor-core): success, on 0391f8cbac5, which is 801a1128eff plus the same one file.
- Check runs on 6e3c013d itself: `gate ok`, `change filter` and `merge ref` succeeded and nearly all others were skipped, because the PR is a draft. The full gate has not run on this head.

## Housekeeping

- Nothing was pushed or posted. My clone is clean at the frozen head and my target directory is deleted.
- The brief was not wrong anywhere that I noticed.

