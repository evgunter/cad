# Review of PR 11763 at 266489e32b3 (merge base deb9561035e)

## Verdict: APPROVE-WITH-FIXES

The count is right on every region I could build and read. No unsound turned body that the head counts passes. One class of sound body that main builds is newly refused (finding 1). Main's yes there was no knowledge, because main passes the turned body too. So the refusal is defensible, but the PR's "none is newly refused" is false. It has to be stated, get a row, and get a tracker entry.

## Findings

**1. MAJOR, DEMONSTRATED, sure. A slot across a seam whose mean width is in the band is newly refused.**
Where: `crates/geom-brep/src/props/quad/rotational/region_cover.rs:340-343` (`told` gives `Open`, so `Unresolved`), reported by check 6 at `crates/topo/src/validate.rs:10295`.

Body: the unit ball in two lunes, less a thin curved slot 0.6 long that crosses the seam. The head's only finding is `SeamRegionCoverUnresolved`.

| cut | eps | main | head |
|---|---|---|---|
| lens 11, 14, 20 eps; slot 14 eps | 1e-6, 1e-9 | builds, tier 3 Ok | refused |
| lens 22 eps; slot 20 and 22 eps | 1e-6, 1e-9 | builds | builds |
| slot 14 eps | 1.37e-12 | builds | refused |
| slot 30 eps | 1.37e-12 | builds | builds |

Reproduce with the row `a_slot_in_the_band_is_refused_across_a_seam_as_it_is_inside_a_face` in `crates/sweep/tests/seam_region_cover_census.rs`. It is on branch `scalar/review-a-sphere-region-is-counted-whatever-its-edges-are`, commit f2a14550d2c (one commit on the frozen head, no trailers).

Answers to the orchestrator's five questions:

1. **Does main pass the turned ball? Yes.** With the loops reversed, slot 14, slot 22 and lens 14 pass tier 3 at 1e-9 with volume 4.1887902, the same as the right one. Three lunes with slot 14 turned pass at 8.3775804. With only the bits flipped, main says NegativeVolume.
2. **Does the head refuse the turned one? Yes.** At 14 eps it is `SeamRegionCoverUnresolved` at tier 3 and at the door, for bits and for loops. At 22 eps it is `SeamRegionOvercovered`, times 2 for two lunes and 3 for three. The 14 eps body was obtained by an environment hook of mine that let the unresolved census through during the cut only; tier 3 was then asked unmodified.
3. **Is the same slot inside one lune refused on main? Yes**, by `VolumeUncomputable` from `Escalated`, predicate `geom_brep::FaceRead::RingWinding`, margin -9.75e-9. At 22 eps it builds. On the head the same slot is refused by check 6 as `SeamRegionCoverUnresolved`. So the seam case now agrees with the one-face case.
4. **Does any existing reading tell the bits? None that is safe.**
   - `told` drops the nearest whole count when the side is in band, so three lunes read Unresolved too (run, right and turned).
   - Using it would not be safe in general. In band, a right region of n lunes means "once or twice" and a turned one "n-1 or n", and these meet at two lunes. A count of 2 or more could be named Over, but that is still a refusal.
   - `region_width_side` (`crates/geom-brep/src/props/curved.rs`, about line 5543) serves the circles' reading and gives a width, not bits.
   - With one or both polar caps cut off, the gap is no longer the only one. The head then builds the 14 eps slot, and main already refuses the turned body (`ChartSingularityNotAVertex`, `CurvedSenseInverted`).
   - Not settled: faces split at the equator, where each holds one pole. The Boolean refuses to build that slot on the head (`CurvedSectorSideUnsupported`) even at 30 eps.
5. **Is a later widening cut lost? Yes.** Slot 14 eps and then a rod of radius 0.5 that swallows it: main builds, volume 3.4592982; the head refuses at the slot. In the other order both build, same volume.

Owed: correct the claim in the PR, say it for a sphere in the README rule (`crates/geom-brep/README.md:1135-1143`), take the row, and file a tracker row. The class is already described at `region_cover.rs:227-229` and in the `SeamRegionCoverUnresolved` doc in `validate.rs`. I found no `work/` row for it.

**2. MINOR, DEMONSTRATED for the rows I ran, likely beyond them. The new "census refused" arms have no witness.**
Where: `crates/topo/src/props.rs`, the `(_, _, Some(Err(refusal)))` arm of `seam_refusals`, and `unread_census` for a sphere (`validate.rs:10298`).
- Dropping a sphere census's refusal altogether leaves all 64 tests of my combined binary green.
- Dropping only the door's arm leaves the 28 seam and torus tests green.
- The spheroid row asserts `KindUnbuilt { Spheroid }` at the door, and still gets it with the arm removed. So it does not show that the count says it.
- That row does go red when the refusal is reported as over-covered, and when `chart_of` stops refusing the kind.
- I did not run topo's own unit rows against these mutants.

**3. MINOR, BY-INSPECTION, sure. The contract on `seam_refusals` does not match its match.**
`crates/topo/src/props.rs:7785-7789` says a member whose own read fails "is given no seam refusal", and that an over-cover refuses every member but two kinds. The arms for Over and Unresolved refuse such a member. The PR adds two more that do so (`(None, _, MixedSense) if !parsed` at 7881, and `Some(Err)`). A census refusal is described only in the torus paragraph.

**4. NOTE, BY-INSPECTION, sure.** `References::of` (`props.rs:7017`) says regions are read "but for a torus's that check 6 counted". A sphere's counted by areas is skipped too.

## Claims

1. **No sound body newly refused: FALSIFIED**, by finding 1 only. Elsewhere, 879 generated cases were compared on both trees with no difference in verdict or volume; 562 pass on both. The rest are refused on both, mostly by the Booleans or profile gates; for some thin slots the finding named differs.
   - Coverage is uneven: most cases are at 1e-6, fewer at 1e-9, and only 11 at 1.37e-12.
   - Holes tied to a pole and boundaries touching themselves are mostly refused by the Booleans, so no pinched region was built.
   - Lunes imported by STEP: the row's ball timed out in the import probe. Of 6 random files, 5 imported and 1 was refused by the importer with a `Topology` refusal. Main's importer was not run, so this part is not settled.
2. **No turned body passes that main refuses: held.**
   - On the head, 18 bodies pass with all sphere faces reversed. All are whole balls of two lunes. Reversing the loops swaps the lunes, so it is the same sound ball. Main passes them too. With bits flipped they read NegativeVolume.
   - On main, 93 bodies pass turned; on the head only those 18.
   - The row's ball at 1e-9: each face alone is LaminaWedge, and both together are over-covered twice.
   - Subsets of faces were run on generated bodies at 1e-6 and 1e-9, few at 1.37e-12.
   - Sphere analogue of two faces closing the whole: only that harmless swap was found.
3. **Circles first, and saying the same as areas: held on what I ran, except for `times`.** On cut balls of 2 to 4 lunes at 1e-9, the configurations I looked at (the 40 most frequent) agree on Once, MixedSense and Over, `times` included. On a void region (seed 26), turned, circles say Once and areas say twice; check 7 refuses it by the faces' own sides (`CurvedSenseInverted`). Asking areas first turns 5 rows red, so the order is held by rows.
4. **Lune through both poles: held** by reading and by rows. Pole count forced to 0 turns 1 row red, forced to 1 turns 4. A lune over half a turn is covered by the PR's row. Corners within the band of a pole: not run.
5. **Newly reported census refusals: not settled.** No sound body in my runs got one, but no row reaches the path either (finding 2). By reading, with no lane `cover_by_area` returns `None`, so Interval and Sym say what main says. Neither was run.
6. **Torus unmoved: held at 1e-9.** `a_torus_is_claimed_once`, 16 of 16 on both trees, none ignored. No code, docs or tools use the old decision names. Other eps not run.
7. **`EnteredFaceQ::enter` reading round 0: held as far as run.** Without round 0 the 28 seam and torus tests stay green, as does dropping the "already counted" set, so both are economies and no row pins them. The torus suite takes 75.4 s on main and 76.6 s on the head, on a loaded machine. No other suite was timed.
8. **The spheroid and one face turned alone: held for what is said, weak for who says it** (finding 2).

**Mutants (28 seam and torus tests, 1e-9)**
- Red: refusal reported as over-covered 1, areas first 5, poles off by one 4 and 1, whole surface doubled 2, halved 4, one member dropped 5, bits ignored 4, mixed-sense arm off 1, spheroid not refused by kind 1. My own added row is among the reds of five of these.
- Green: census refusal dropped, door arm dropped, counted set off, round 0 off, and the neighbour-count mismatch check in `region_cover.rs` replaced by a pass.

## Style
Questions exercised: Q1, Q5, Q7. No fixes proposed.

- **Most important. Q5, likely.** `region_cover.rs:167-169` says the count reads "a ring torus, a sphere or a spheroid", and the module head (line 4) says the same. `chart_of` (`crates/topo/src/props/quad_lane.rs:638`) refuses every spheroid by kind. A spheroid reaches the count only if every member has a closed form. A reader of the module believes in a coverage the caller does not give.
- **Q1, sure.** In `seam_refusals` (`props.rs:7804` on) the torus arm and the sphere arm each map a `SeamCover` to a `PropsError`. The PR extends the sphere's copy towards the torus's. The two spellings now say nearly the same thing and must be kept in step by hand.
- **Q7, sure.** `let parsed;` (`props.rs:7824`) is declared before a match, set in one arm at 7856, and read inside a guard at 7881. The reader has to work out that the other arms never reach the read. It stands for "the circles were not read", which the name does not say.
- **Q5, likely.** Two `work/` notes still use `torus_region_cover` or `torus_claim`: `work/scalar/a-loop-of-arcs-on-a-torus-is-read-for-a-side.md:41` and a bend-over-a-box note in `work/scalar/` (lines 24 and 34).
- **Q7, sure, small.** Some reworded comments are left ragged or overlong, for example the `SeamRegionCoverUnresolved` doc in `validate.rs` ("within the band / of a half-sphere threshold, which / no region").

## What I executed
Release builds of both trees; the comparisons; the orchestrator's five questions on both trees; 15 mutants; the torus suite on both trees; the 64-test combined binary on the head at 1e-9; the import probe on the head. My new row passed at 1e-6, 1e-9 and 1.37e-12. It ran in my instrumented tree with mutants off, before a formatting-only reflow; the pushed commit was not built by itself.

## Not executed
Interval and Sym; topo and geom-brep unit suites; the whole workspace suite; torus at other eps; STEP import on main; corners in the band of a pole; the merge with PR 11325 (excluded). The slow last batches (random at 1e-9 and 1.37e-12) were stopped early for time.

## Deviations of the PR from its brief
- **Areas used only where circles do not read, disclosed:** better than replacing the circles; five rows depend on it.
- **Pinched regions counted by areas with no body to show it, disclosed** in `work/measuredoor/a-pinched-seam-region-has-no-witness.md`: acceptable, already scheduled there.
- **New refusal of a sound ball (finding 1), not disclosed as new:** owes the correction and a scheduled follow-up.

## State left behind
Both my target directories and the base worktree are deleted, no job of mine is running, and the head worktree is clean at 266489e32b3. Nothing was pushed to the PR's branch or posted on GitHub. One command of mine that would have stopped my mutant loop by name pattern was refused by the permission check; I later stopped that loop by PID.
