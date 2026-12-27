# Blind coding: reports A and B on PR 11910

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-M1 (MAJOR), A-m1 to A-m5 (MINOR) and A-n1 to A-n5 (NOTE). B's are B-m1 to B-m8 (MINOR) and B-n1 to B-n9 (NOTE). A's
style bullets have no numbers, and are numbered here in report order (A-S1 to A-S10); B's are its own s1 to s24.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| M1 | **MAJOR** | an oblique plane whose section misses the seam is refused at any lean (`FallbackExtentUnsupported`); the body and two work rows say otherwise | code (or claim: sections 5, 7) | yes | UNILATERAL | none; B-m2 is the nearest (section 7) |
| m1 | MINOR | a brick less a spheroid ends in `ResultInvalid { NegativeVolume }`, stopped only by the finish | code | yes | UNILATERAL | |
| m2 | MINOR | a slight lean on a long body is refused by a work cap (`KernelLimit`) | code | yes | BILATERAL | B-m1 MINOR, same severity |
| m3 | MINOR | what is refused at ε 1e-6, and why, is understated (the sector's curvature charge) | claim | yes | BILATERAL (part) | B-n1 **NOTE**, the same refusals at 1e-9 on (1, 0.01) |
| m4 | MINOR | nine of 14 mutants survive; the ring path's travel is shown to matter | test-gap | yes (mutants) | BILATERAL (part) | B-m4 MINOR, same severity |
| m5 | MINOR | three places of prose made untrue (`slit.rs:274`, `reduce.rs:814` and `:704`, `pcurve_cache.rs:1116`) | doc | no (by inspection) | UNILATERAL | B-s23 looked and found none (section 4) |
| n1 | NOTE | `AzimuthPeriodExceeded` on a rim arc short of a period, at the sphere's rate | code | yes | UNILATERAL | near a line of B's claim 9 (section 7) |
| n2 | NOTE | the first sentence of `spheroid_radius_beside`'s doc is contradicted by its second | doc | no | UNILATERAL | |
| n3 | NOTE | two pieces glued on their curved faces refuse as `InvalidInput`, where the input is valid and unbuilt | code | yes | UNILATERAL | near B-n2 (sections 4, 7) |
| n4 | NOTE | at `Interval`, 44 of 88 half-space pairs refuse, typed; the lane was asked of one shape | code | yes | BILATERAL (part) | B-m8 **MINOR** |
| n5 | NOTE | the shallow crossing's near row is still unmeasured: no boolean reaches it | claim | yes (claim 4's runs) | BILATERAL | B-n2 NOTE, same severity |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | a needle refuses a window of slight leans (`KernelLimit`) that the body and a row's doc say build | code | yes | BILATERAL | A-m2 MINOR, same severity |
| m2 | MINOR | a disc refuses a plane within about 1e-3 rad of holding its axis, as `ResultInvalid` (`NoGeneralLane`) | code | yes | UNILATERAL | A-M1 is the nearest (section 7) |
| m3 | MINOR | the second-cut row does not cross the rim at two of its six ratios, and asserts only a sum | test-gap | yes (an oracle outside the kernel) | UNILATERAL | |
| m4 | MINOR | nine of 13 mutants survive | test-gap | yes (mutants) | BILATERAL (part) | A-m4 MINOR, same severity |
| m5 | MINOR | the touch row passes on any refusal, and does not exclude "on" | test-gap | no (by inspection) | UNILATERAL | |
| m6 | MINOR | the oblique row asks two of the four operations that the body names | test-gap | no (by inspection) | UNILATERAL | |
| m7 | MINOR | new code charges rounding by hand (`implicit.rs:935`, `pose.rs:2839`) | code | no (by inspection) | UNILATERAL | A's claim 9 says the contrary (section 4) |
| m8 | MINOR | no certified measure is asked over a box, and none exists at a `Dual` | test-gap | yes | BILATERAL (part) | A-n4 **NOTE** |
| n1 | NOTE | a brick at a pole of (1, 0.01) is refused in the band (`PierceCurvature`, `CurvedSectorSideUnsupported`) | code | yes | BILATERAL (part) | A-m3 **MINOR** |
| n2 | NOTE | a cut body with the whole spheroid or another cut of it is `CurvedPierceUnsupported`; so no boolean reaches the conic reading | code | yes | BILATERAL | A-n5 NOTE (and A's claim 4), same severity |
| n3 | NOTE | an image decided not round is refused as `RayExhausted` | code | no (by inspection) | UNILATERAL | |
| n4 | NOTE | `chart_normal`'s spheroid arm is not the spheroid's normal; production does not reach it | code | no (by inspection) | UNILATERAL | its mutant 10 is perhaps A's 14 (section 6) |
| n5 | NOTE | `ConicForm`'s docs leave the spheroid out, and "`\|F\| ≤ \|res\|` everywhere" holds to first order only | doc | no (by inspection) | BILATERAL (part) | A-S8 (style, no severity) |
| n6 | NOTE | `if let Ok` drops `Escalated` and `OffSurface` alike; judged sound | code | no (by inspection, "with the probe") | UNILATERAL | |
| n7 | NOTE | the refused row was deleted, and not turned into one that builds | claim | no | UNILATERAL | |
| n8 | NOTE | `radii()` drops ratios by ε, and more than the reasons cover | test-gap | yes | UNILATERAL | |
| n9 | NOTE | the body's ten mutants were not run again at the head | claim | no | UNILATERAL | |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| S1 `half_space`'s parameter fixes the premise under test | UNILATERAL | its own M1 again |
| S2 the three stale sentences are one class | UNILATERAL | its own m5 again; near B-s21 (section 7) |
| S3 `ConeOnSurface`, `ConeGraze`, `cone` now carry a spheroid | UNILATERAL | |
| S4 the test-only door answers a spheroid with `DESYNC` | UNILATERAL | |
| S5 the ratio back to the body is written out in several places | BILATERAL | B-s1 |
| S6 two image spheres, which no type tells apart | BILATERAL | B-s1 |
| S7 the constants 8/27, 0.72, 0.56; nothing ties 0.56 to the charge's reach | BILATERAL | B-s24 |
| S8 "the form is at most the distance" fails at second order | BILATERAL (part) | B-n5, its last sentences |
| S9 a tracker row rests on "no boolean reaches it yet", and nothing goes red when one does | UNILATERAL | B-s18 says only that the row exists |
| S10 grammar at `curvature_arm.rs:110` | UNILATERAL | its own n2 in part |

| B style | coding | counterpart |
|---|---|---|
| s1 four spellings of "the spheroid as a sphere" | BILATERAL | A-S5, A-S6 |
| s2 the image circle is built twice, "round" is decided in three places | UNILATERAL | |
| s3 "As in `run_loop_arcs`" marks a copy that differs | UNILATERAL | |
| s4 an invariant held by a comment | UNILATERAL | |
| s5 code for a carrier that the lane refuses | UNILATERAL | |
| s6 `spheroid_region.rs`'s opening premise | UNILATERAL | |
| s7 a refusal reused for what it does not say | UNILATERAL | its own n3 again |
| s8 a wrong normal described as the normal | UNILATERAL | its own n4 again |
| s9 `ConicForm`'s `per` and `floor` undocumented for a spheroid | UNILATERAL | its own n5, the half that A lacks |
| s10 "at every ratio" depends on ε | UNILATERAL | its own n8 again |
| s11 `map_or(0.0, ..)` | UNILATERAL | its own m3 again |
| s12 an assertion that a refusal always meets | UNILATERAL | its own m5 again |
| s13 tightness asserted over the best case | UNILATERAL | the lever's mutant that it cites is also A's 4 |
| s14 a test-side allowance for rounding | UNILATERAL | |
| s15 the interval row measures nothing and asks one shape | BILATERAL (part) | A-n4 (one shape); its own m8 again |
| s16 the oblique row's stated mutant is far from its least tilt | UNILATERAL | its own m1 in part |
| s17 a marker comment stands in for the re-posing | UNILATERAL | its own m7 again |
| s18 disclosed and not scheduled | UNILATERAL | its own n9 in part |
| s19 a bare `bool` for "square" | UNILATERAL | its own m4 in part |
| s20 `if let Ok(..)` drops two errors | UNILATERAL | its own n6 again |
| s21 lists of kinds written out by hand | UNILATERAL | near A-S2 |
| s22 three very long files | UNILATERAL | |
| s23 the refused row deleted, its case moved | UNILATERAL | its own n7 again; against A-m5 (section 4) |
| s24 constants argued in a comment, the caller's side held by no row | BILATERAL | A-S7 |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-M1, a section that misses the seam | **MAJOR** | code (or claim) | yes: 9 of 12 azimuths at one lean, 305 of 900 random half-spaces, spheres beside them |
| A-m1, `NegativeVolume` | MINOR | code | yes, two poses, one of them on the build before the PR |
| A-m5, stale prose | MINOR | doc | no |
| A-n1, `AzimuthPeriodExceeded` | NOTE | code | yes; "not this change's" |
| A-n2, the doc's first sentence | NOTE | doc | no |
| A-n3, `InvalidInput` for a valid input | NOTE | code | yes; not run on the base |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-m2, a disc cut nearly along its axis | MINOR | code | yes |
| B-m3, the vacuous second cut | MINOR | test-gap | yes |
| B-m5, the touch row | MINOR | test-gap | no |
| B-m6, two of four operations | MINOR | test-gap | no; it ran the other two and they are right |
| B-m7, a hand charge of rounding | MINOR | code | no |
| B-n3, `RayExhausted` | NOTE | code | no |
| B-n4, `chart_normal` | NOTE | code | no |
| B-n6, two errors dropped | NOTE | code | no |
| B-n7, the deleted row | NOTE | claim | no |
| B-n8, `radii()` | NOTE | test-gap | yes |
| B-n9, mutants not run again | NOTE | claim | no |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-m3: at ε 1e-6, refusals at ratios under 60, 10 and 2; the edges that cross square or steeply, against the reason given | MINOR | claim | yes |
| A-m4: the ring path's travel, with 16 more of 48 bricks refused; the other survivors that B did not make (section 6) | MINOR | test-gap | yes |
| A-n4: the rate, 44 of 88 | NOTE | code | yes |
| B-m4: `read_kind`, the two "square" flags, `per` as `2a` | MINOR | test-gap | yes |
| B-m8: the PR's own row measures nothing; no measure at `Dual64` (PR 11774's) | MINOR | test-gap | yes (the second) |
| B-n1: that the poses are at a pole, and that (100, 1) builds | NOTE | code | yes |
| B-n5: `per` and `floor` documented without the spheroid | NOTE | doc | no |

## 3. Bilateral headline and severity

**A has one MAJOR and B has none; both give APPROVE-WITH-FIXES.** They share two MINORs at equal severity: the work cap on a
long body at a slight lean, and the mutants of the new arms that no row catches. Of A's six findings of MINOR or above,
three have no counterpart in B; of B's eight MINORs, five have none in A.

Severity differs in:

- the sector's curvature refusals: MINOR in A (m3, as a fault of the statement), NOTE in B (n1, "Typed and in band");
- the `Interval` lane: NOTE in A (n4), MINOR in B (m8, as what no row asks);
- the form against the distance at second order: style in A (S8), NOTE in B (n5).

Same severity: A-m2 and B-m1, A-m4 and B-m4 (MINOR); A-n5 and B-n2 (NOTE).

## 4. Contradictions on a fact

1. **Does an oblique plane's cut build at every lean and azimuth?** (A-M1; B-m2, claims 1 and 7)
   - A: "An oblique plane is refused wherever its section misses the seam, at any lean"; at a plane 48° off parallel,
     "it builds at 3 of the 12 azimuths (330°, 0°, 30°) and is refused at the other 9".
   - B: "Tilt 1.565 and less builds everywhere" (of the discs), "the prolate bodies and the mild oblate ones build it",
     and of 1,248 cases "1,196 right, 52 refused (m1, m2)". It never names `FallbackExtentUnsupported` or the seam.
   - The populations look disjoint. B's cuts are "the PR's oblique half-space", "raised `level·c`". A says of that helper
     that `|level| < 1`, so that its plane "parts the two poles, so it always crosses the seam". A's own plane meets the
     axis at 1.0574 / 0.7422 = 1.42 c, beyond the pole. B names one of its four levels (0.9), and does not say
     that it turned the plane about the body's axis. If all four are under 1, both sets of runs can be true, and B's
     "everywhere" holds for planes that part the poles only.
   - B's 300 refused corner and edge cases are "typed", with no breakdown, so they may hold A's refusal unnamed. Six of
     A's 311 refusals are not of this kind and are not named, so they may hold B-m2's.
   - *Settles it*: A's pose (`rA_fuzz turn 0 12 1.5,1`) run again at the head; B's half-space with a level past 1, turned
     about the body's axis; the levels that B used; a count by kind of B's 300.
2. **Is rounding charged?** (claim 9) A: "First half held by reading"; "By reading: nothing pads. `lane_noise` was there
   before." B-m7: `implicit.rs:935` carries "a hand charge of rounding, owed a re-posing" in the new `conic_spheroid_form`,
   and "this is a new instance". *Settles it*: the diff at `implicit.rs:935` and `pose.rs:2839`.
3. **Are the reasons for the left-out ratios true?** (claim 9) A: "second **broken in part** (m3)", since the shallow
   crossing "is not the only one" and milder ratios refuse at 1e-6. B: "the reasons true", "The reasons hold as far as I
   asked", from corners and edges 20 ε from the wall of 100:1 and 1:100 bodies. B asked no milder brick at 1e-6 that it
   reports, and gives no crossing angle. *Settles it*: A's random bricks at 1e-6 by ratio, with the angle and the bound
   charged (A: "I did not trace which bound is charged").
4. **Which slight leans refuse on (0.01, 1) at ε 1e-9?** (A-m2, B-m1) A: "normal within 1e-6 of the axis". B: refused at
   1e-4 and 3e-4 rad, while 3e-5 builds and "Leans slighter than the window build (down to 1e-9 rad)". Read as an angle,
   A's 1e-6 lies where B builds. A also says that its planes lean "0.2 to 1000 ε over their rim"; 1000 ε over a rim of
   0.01 is about 1e-4 rad, which is in B's window, so the units may be the whole difference. *Settles it*: the angle of
   one of A's refused poses.
5. **Is every refusal typed and true?** (claim 7) A: "**Broken** (M1, m1, m2)". B: "Every refusal typed, none panics:
   held", with two that arrive "in a form that says less than it could". Both hold "typed"; B's heading leaves out "true".
   It had A-m2's refusal in hand and judged it so; it never met A-M1 or A-m1. *Settles it*: the claim's wording, and A-m1's pose.
6. **What do two pieces of a spheroid refuse with?** A-n3: glued on their curved faces, `InvalidInput`. B-n2: every
   boolean of a cut body with another cut body, "moved or not", is `CurvedPierceUnsupported`. A's own claim 4 says that
   "every glued pair" stops at `CurvedPierceUnsupported`, so A differs with itself unless the pairs are of two sorts.
   *Settles it*: `rA_fuzz mate 46 1` beside one of B's 17 recombinations.
7. **Is there stale prose about what a spheroid cannot do?** A-m5: three places. B-s23: it looked for prose that still
   cites the removed refusal "and found none: that half of Q4 came back empty". B gives its search words, and A's
   sentences ("no lane yet", "no carrier is read") are not among them, so both can be true. *Settles it*: the three places.
8. **The loop's side and the ring's paths** (claim 6). A: "Not settled". B: "held", but "no probe of mine put a path in
   band of a hole's edge on the image and off it on the body". They agree on what was not run; the verdicts differ. A's
   mutant 13 shows that rows are missing here, and B's "the slab rows of the PR pass" does not answer it.
9. **How often a box refuses at `Interval`.** A: 44 of 88, boxes 1e-13 to 1e-10. B: 8 of 48, boxes of 1e-12. Different
   populations, and no contradiction by itself.
10. Apparent only. *The floor's mutant*: B-m5 relays the body, that it "is caught in topo"; A's 7 and 8 (the noise and the
    graze without the floor) are caught by no row, and B's own 4 (the noise) agrees with A. Which floor the body means is
    not said. *The envelope's stretch mutant*: caught in both, by a different row in each. *Second cuts*: 36 of 36 right
    in B, one refused in A-n1, on a shape that B did not ask.

They agree that no wrong body escaped, that the envelope bounds the stray (nearest 0.99999991 in A, 0.9999989 in B), on
"on" for a conic, on the radius beside a vertex, that no boolean reaches the shallow crossing, and that no other kind was
seen to move.

## 5. Tally, rule 6 (a) to (e)

**One candidate: A-M1.** It is the only MAJOR in either report. B has no candidate, since (a) fails for all its findings.

| item | A-M1 by the rule's words |
|---|---|
| (a) UNILATERAL, and raised as MAJOR | raised as MAJOR; coded unilateral, since B does not mention the refusal, the seam or the azimuth at any severity. It would fail if B-m2 were read as the same defect (section 7) |
| (b) code / test-gap / contract-API, and not doc- or claim-only | **for the orchestrator.** For it: a class of valid inputs is refused, where the sphere builds; the row "cannot pose the refused case". Against it: A's own headline is that "the headline claim is false", and "It is closed by code, or by saying it in all three places"; "The refusal is typed and builds nothing wrong" |
| (c) DEDUP | one defect, counted once; A-S1 and A's first unreported deviation are the same one |
| (d) DEMONSTRATED BY EXECUTION | A marks it DEMONSTRATED, by a named probe with counts and the sphere as control. The evidence is a typed refusal of a pose that the PR says builds; no row or mutant went red. Whether that is "a red probe" is **for the orchestrator**. B did not reproduce it |
| (e) FAIR PAIR | **for the orchestrator**, on the disclosures below |

Disclosures that bear on (e). A: five of its compiles were killed for memory; two compiles of other agents died beside a
build of its own; it stopped a check of its own by its command line. It does not say that its review was cut short, though it
heads this "What was cut short or went wrong". B: under "Cut short", its "on" probe was cut to a quarter of its cases,
since its oracle was slow, and waits for the build slot are "why there is no base build and no second pass at Interval".
Neither reports a lost session, a relaxed method or a sight of the other's findings. The briefs were not given to the coder,
so item 4 cannot be checked here. B does not say whether one of its builds was among those that died.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 11 (1 MAJOR, 5 MINOR, 5 NOTE) | 17 (0 MAJOR, 8 MINOR, 9 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 5 (0, 3, 2) | 6 (0, 3, 3) |
| of these, in part | 3 (m3, m4, n4) | 4 (m4, m8, n1, n5) |
| unilateral (MAJOR, MINOR, NOTE) | 6 (1, 2, 3) | 11 (0, 5, 6) |
| unilateral, demonstrated | 4 (M1, m1, n1, n3) | 3 (m2, m3, n8) |
| tally candidates | 1 (M1) | 0 |
| style items, counted apart | 10 | 24 |
| style, bilateral / unilateral | 4 / 6 | 3 / 21 |
| mutants run | 14 | 13 |
| mutants red | 5 (one by a cone's row only) | 4 |
| mutants surviving | 9 | 9 |

A's bilateral count is one lower than B's because B-n5 matches a style item of A's (S8).

The rows differ. A ran its mutants against the spheroid, aslant, ring-path, chord-join and slit rows of `geom-brep`, `topo`
and `sweep`, and 11 to 14 against 993 further `topo` rows. B ran its six `topo` mutants against 136 `topo` rows and 22 of
`sweep`, and its three surviving `geom-brep` ones against the rows of all three crates (mutant 3 is given as
`geom-brep` and `sweep` in its table).

Mutants matched by their descriptions alone:

| | pairs (A / B) |
|---|---|
| survive in both, sure | 3: the image speed's height rate (4 / 3), the noise not over the floor (7 / 4), the loop arc's miss not asked (11 / 16) |
| survive in both, likely | 2: no section for a divider (12 / 7), the ring path's normal (14 / 10) |
| red in both | 2: the envelope's stretch (3 / 1), the cull on the body's offset (6 / 5) |
| red in both, other mutations of one function | 1: the radius beside a point (5 / 15) |
| A only | surviving 4 (1, 8, 10, 13); red 2 (2, 9) |
| B only | surviving 4 (8, 9, 12, 19); red 1 (2) |

## 7. Where I was unsure

- **A-M1 against B-m2.** Both are planes "not parallel" that the body's list of refusals leaves out, and one corrected
  sentence there could name both. They are coded as two: the refusals differ (`FallbackExtentUnsupported` for a loop
  interior to both faces; `NoGeneralLane` at the result's gate), as do the poses (every lean and most azimuths; discs
  within 1e-3 rad of the axis, by planes that A's argument has crossing the seam), and no one code repair is shown to mend
  both. Were they one, A would have 6 bilateral and 5 unilateral, B 7 and 10, the severity would split MAJOR against MINOR,
  and **the tally would have no candidate**.
- A-M1's class. "Code" since a valid input is refused; "claim" if the refusal is accepted scope and the fault is the
  statement. The counts do not change; the tally does, by (b).
- A-m3 against B-n1. The same two refusals on the same shape at 1e-9, but A faults the statement at 1e-6 and B records a
  refusal. Were they two, A would have 4 bilateral and 7 unilateral, and B 5 and 12.
- A-n4 against B-m8. The shared part is that boxes refuse, typed, and that the lane was asked of little. B's repair is a
  row that measures; A asks for none. Were they two, A would have 4 and 7, B 5 and 12, and B-s15 would be unilateral.
- A-n5 against B-n2 is matched on "no boolean reaches it". B-n2's own subject is the filed curved partner. If it were matched
  to A-n3 instead (two pieces of one body), A-n5 would still match by its claim 4. If to neither, A would have 4 and 7, B 5 and 12.
- B-n5 is bilateral only through a style item of A's, on the same inequality in another file. Were that not to count, B
  would have 5 and 12, A's findings would not change, and A's style would be 3 / 7.
- A-n1 against B's claim 9 ("refused in 12 of 32 cases by `AzimuthPeriod`" at 1.37e-12): perhaps one gate, but B puts it
  down to rounding at a coordinate of 100, and A to near-full arcs past a pole. Were they one, A would have 6 and 5; B's
  line has no severity and is not counted.
- A-m2 and B-m1 are coded as whole. A alone has it at ε 1e-6 and four to one, and B alone faults the row's doc
  (`:231-232`); a repair of the cap mends both.
- A-m5 against B-n5, B-s6 and B-s21 are one class of fault (text not taken along) at different sentences, so no repair is
  shared. The same holds of A-S2 and B-s21; as one, style would be 5 / 5 and 4 / 20.
- A-m4 and B-m4 are one finding by its subject, and five mutants at most are shared. Coded mutant by mutant, the ring
  path's travel (A's 13) would be a unilateral MINOR of A's, demonstrated.
- B-m7 could be "claim", B-n3 "contract-API", and A-m1 "contract-API"; the counts do not change.
- A-n2 and B-n7 to B-n9 carry the demonstration that I read from the text: only B-n8 is marked by its author.
- Many style items repeat the report's own findings, in whole or in part, and are counted only as style.
