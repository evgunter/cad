# Blind coding: reports A and B on PR 11789

Instrument: `DUAL-REVIEW-PROTOCOL.md`, rules 6 and 7. "(part)" means that some of the finding matches and the rest does
not; such a finding counts as bilateral, and its unmatched rest is listed in section 2. Two findings are one defect only
where one repair would mend both. "Demonstrated" is taken from what the report says; nothing was re-run. A's findings are
A-m1 to A-m5 (MINOR), A-n1 to A-n3, A-X and A-n5 to A-n9 (NOTE; "X" is the label as it stands in the report, in the place
of n4). B's are B-1 to B-3 (MINOR) and B-N1 to B-N5 (NOTE). Style bullets have no numbers, and are numbered here in
report order.

## 1. Correspondence

### Report A (APPROVE-WITH-FIXES)

| A | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| m1 | MINOR | a slab that takes a small cap off a long spheroid is refused, and the words blame the body | code | yes | BILATERAL | B-2 MINOR, same severity |
| m2 | MINOR | a brick with a corner within ε of the wall is refused, as undecided or as an internal fault, where a sphere builds | code | yes | UNILATERAL | B says that it did not measure this reading |
| m3 | MINOR | an edge beside a spheroid is refused in the words of a cone | code | yes | BILATERAL | B-1 MINOR, same severity |
| m4 | MINOR | a slab flush on a fresh cut and wider than it is refused, and no row files it | code | yes | UNILATERAL | |
| m5 | MINOR | the rim's choice is not tested between 1 and 10 ε (a loosened rim passes at the fine ε) | test-gap | yes (mutant) | UNILATERAL | |
| n1 | NOTE | a `Parallel` may stand far from the true section near a pole; worth a sentence at the enum | doc | yes | BILATERAL (part) | B-3 **MINOR**, its cause |
| n2 | NOTE | `RESOLUTION_ROUNDINGS` does not bound a small section far from the origin; 0.25 is a fit | claim | yes | UNILATERAL | near B-S6 (section 7) |
| n3 | NOTE | two mutants survive: the lever at its call site, and the ray's image in world coordinates | test-gap | yes | BILATERAL (part) | B-N5 NOTE, first bullet, same severity |
| X | NOTE | the route also opens `replace_face_offset` on a cut face; not said, and held by no row | contract-API | yes | UNILATERAL | |
| n5 | NOTE | at ε 1.37e-12, 44 of 500 slabs refuse near a pole or on the longest body, 25 of them by "a site lies on no component" | code | yes | BILATERAL (part) | B-3 **MINOR**, last lines of its first paragraph; also a line of B-2 |
| n6 | NOTE | at `Interval` and ε 1e-9, (1, 100) cut at its equator refuses on `TangentSide` | code | yes | UNILATERAL | |
| n7 | NOTE | zones 11 to 20 ε thick on long spheroids refuse | code | yes | BILATERAL | B-N3 NOTE, same severity |
| n8 | NOTE | 19 roots of shallow crossings with a span end within ε read `Inside` | code | yes | UNILATERAL | same tracker row as A-m2 |
| n9 | NOTE | a clear line is refused where it need not be, rarely | code | yes | BILATERAL (part) | B's claim 3 (no severity) |

### Report B (APPROVE-WITH-FIXES)

| B | sev. | subject | class | demonstrated | coding | counterpart |
|---|---|---|---|---|---|---|
| 1 | MINOR | an edge undecided against a spheroid is reported as undecided against a cone | code | yes | BILATERAL | A-m3 MINOR, same severity |
| 2 | MINOR | a square cut near the pole of a long spheroid refuses, and blames the stored boundary | code | yes | BILATERAL | A-m1 MINOR, same severity |
| 3 | MINOR | a cut that leans within the band is refused as a kernel fault near a pole (`JoinDesync`) | code | yes (its cause by reasoning) | BILATERAL (part) | A-n5 **NOTE**, A-n1 **NOTE** |
| N1 | NOTE | the depth of a line deep inside is below what the doc says | doc | no (by inspection) | UNILATERAL | A's claim 3 says the contrary (section 4) |
| N2 | NOTE | `Touch::reach` is understated where the sharpest radius is a few ε | code | yes | UNILATERAL | |
| N3 | NOTE | slices of 10 to 20 ε refuse on prolate shapes | code | yes | BILATERAL | A-n7 NOTE, same severity |
| N4 | NOTE | three sentences elsewhere went stale | doc | no (by inspection) | BILATERAL (part) | A-S2 (style, no severity) |
| N5 | NOTE | four mutants survive every row that was run | test-gap | yes | BILATERAL (part) | A-n3 NOTE, same severity |

### Style (none carries a severity)

| A style | coding | counterpart |
|---|---|---|
| 1 the wildcard at `refusal_routes.rs:2515` and `:2519` | BILATERAL | B-S2, B-1; its own m3 again |
| 2 `reduce.rs:800` is stale | BILATERAL | B-N4, first bullet |
| 3 `PlaneSpherePose` and `plane_sphere` copied | UNILATERAL | |
| 4 the graze confirmation in three places | UNILATERAL | |
| 5 `discriminant`'s three bare lengths | BILATERAL | B-S5 |
| 6 the 0.25 limit, picked by a string compare | BILATERAL (part) | B-S6; the paragraph and the fitted number are A's alone |
| 7 the `Interval` row asserts no volume | UNILATERAL | |
| 8 `Parallel`'s "square to the axis" | BILATERAL (part) | B-3, as its own n1 |
| 9 a P2 row filed on a reading | UNILATERAL | its own m2 again |
| 10 `slit.rs:2352` lists sphere and torus alone | UNILATERAL | |

| B style | coding | counterpart |
|---|---|---|
| S1 two frames in one type, `ToSphere::line` and `depth_factor` | UNILATERAL | |
| S2 the wildcard over surface kinds | BILATERAL | A-S1, A-m3; its own 1 again |
| S3 `scaled` and `scaled_locally` | UNILATERAL | |
| S4 the spheroid's and the torus's sector arms are one expression | UNILATERAL | |
| S5 the bare triple of lengths | BILATERAL | A-S5 |
| S6 a looser threshold chosen by a string | BILATERAL | A-S6 |
| S7 "at every ratio" tries no height past 0.6 | BILATERAL | A-m1 (its last sentence, and A's rubric) |
| S8 `docs/KERNEL-VERBS.md` does not name the spheroid's pairs | UNILATERAL | |
| S9 the doc of `line_spheroid_read` is longer than the function | UNILATERAL | its own N1 in part |

## 2. Unilateral findings

A's, not in B:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| A-m2, a corner within ε of the wall | MINOR | code | yes, 1,400 poses, spheres beside them |
| A-m4, a flush slab wider than the cut | MINOR | code | yes; where it is refused was not traced |
| A-m5, the rim between 1 and 10 ε | MINOR | test-gap | yes, a mutant live at 1e-9 and (section rows) at 1.37e-12, red at 1e-6 |
| A-n2, `RESOLUTION_ROUNDINGS` | NOTE | claim | yes |
| A-X, the offset door opened | NOTE | contract-API | yes; it works |
| A-n6, the equator at `Interval` | NOTE | code | yes |
| A-n8, roots read `Inside` | NOTE | code | yes |

B's, not in A:

| finding | sev. | class | demonstrated |
|---|---|---|---|
| B-N1, the depth's doc | NOTE | doc | no |
| B-N2, a touch's reach | NOTE | code | yes, 7 of 1064; "not the PR's" by reasoning |

Unmatched rests of bilateral findings, not counted above:

| rest | raised under | class | demonstrated |
|---|---|---|---|
| A-n1: the circle's distance as a fault of the doc, measured (2011 ε at (100, 1)) | NOTE | doc | yes |
| A-n3: the ray's image in world coordinates survives, so that half of `ToSphere` has no row | NOTE | test-gap | yes |
| A-n5: the 19 refusals of 44 that are not "a site lies on no component" | NOTE | code | yes |
| A-n9: five refusals at `Interval`, all at 100:1 | NOTE | code | yes |
| B-3: the leaning cuts, at every ε and some at half height; the text calls it a kernel bug | MINOR | code | yes |
| B-N4: `meeting.rs:97`, and `line_touch_inside` near `reduce.rs:4744` | NOTE | doc | no |
| B-N5: the graze's `bend` halved, its `value` zeroed; `neighborhood.rs:124` naming a sphere | NOTE | test-gap | yes |

## 3. Bilateral headline and severity

**Neither report has a MAJOR, and both give APPROVE-WITH-FIXES.** They share the two leading MINORs: the refusal near the
pole of a long spheroid, with the same gate and the same formula for its cause, and the cone's words at
`refusal_routes.rs:2515`. All three of B's MINORs have a counterpart in A; three of A's five have none in B.

Severity differs in:

- "a site lies on no component of its section": NOTE in A (n5), MINOR in B (3);
- the circle that stands far from the true section near a pole: NOTE in A (n1), the cause of a MINOR in B (3);
- the stale sentence at `reduce.rs:800`: style in A (S2), NOTE in B (N4);
- needless refusals of clear lines: NOTE in A (n9), a line of claim 3 in B;
- the rows that stop at 0.6 of the way to a pole: inside a MINOR in A (m1), style in B (S7), and inside B-2.

Same severity: A-m1 and B-2, A-m3 and B-1 (MINOR); A-n7 and B-N3, A-n3 and B-N5 (NOTE).

## 4. Contradictions on a fact

1. **Does a world-coordinate mutant of `ToSphere` go red?** (claim 4) A-n3: the ray's image in world coordinates
   (`line_quadric.rs:769`) survives every row it ran. B: "The world-coordinate mutant goes red". B does not say which of
   the two readers its mutant is in; if it is the other one, both can be true. B's "held by a row" for the map is wider
   than A allows.
2. **The depth's bounds** (claim 3). A: "I also checked the depth's two bounds by hand", and "the depth's argument is
   right". B-N1: the doc's lower bound is false for deep lines (0.75 where the depth is 1). Both hold that no verdict
   is wrong by it.
3. **Are crossings ever miscounted?** (claim 3) A: about 39,000 lines, "none missed or invented". B: 6 wrong counts at
   ε 1.37e-12, all at sizes from 7e4 to 1e5. A does not give its sizes. Both say "held".
4. **How often a clear line is refused at ε 1e-6.** A: 1 of 8,000. B: 11 (12,000 lines at each ε), "just past 10 ε".
   Different populations.
5. **Do spheres pass near a pole at ε 1.37e-12?** A-n5: a sphere of 1.5 refuses there as well. B-2: the sphere (1, 1)
   builds at every one of its depths. Different radii, so both can be true.
6. **Why "a site lies on no component" appears.** A-n5 puts its refusals down as "mostly rounding", though the spheres
   that it ran did not say this. B-3 gives a geometric cause, ε over the sine of the angle between wall and plane, by
   reasoning, for leaning cuts, and adds square ones at 1.37e-12 to the same words without a separate cause.
7. **What refuses a thin slice.** A-n7: `ChartSingularityUndecided` and `SolidsOverlap`. B-N3: `ResultInvalid`, often
   `ArcSpanForward`. Shapes agree in the long ones; B also has (1, 1.5) and (0.003, 0.004) at 10.5 ε. Neither traced it.
8. **What builds within the band** (claim 1). A: the slabs that built in the band are spheres, its controls. B: "what
   builds within the band is a coincidence read as one", with no limit to spheres. The wording may cover other poses.
9. **Corners beside the wall** (claim 1). A-m2: most poses with a corner within 0.95 ε refuse on long shapes. B ran
   blocks "by a face or a corner … 0 to ±1000 ε" and names no refusal of them, only that those clear by more than 10 ε
   build. An omission, and not a denial.
10. Apparent only. The margins at 100 and 300 ε are 2.0e-9 and 6.0e-9 in A and −2.0e-9 and −6.0e-9 in B: same size, with
    the sign dropped or the pose turned. A's touch mutants are caught and B's survive: other mutations of the same
    reader. A's probe panicked 81 times in making its operands and B has "No panic": A puts none in the kernel.

They agree that no wrong body and no wrong section was found, on the gate and formula of the near-pole refusal, on the
shapes and depths at which it occurs, that flipping the sector's normal reds five boolean rows, that no other kind moved
in sections and line crossings, and that claim 6 is broken on "true" and held on "typed".

## 5. Tally, rule 6 (a) to (e)

**No candidate.** Neither report raises a MAJOR, so (a) fails for every finding.

For (e), what the orchestrator has to weigh. Both reports say that a container restart killed processes and that the work
was run again; neither says that the review was cut short, that its method was relaxed, or that it saw the other's
findings. B discloses that it ended another reviewer's wait in the build queue (pid 29667, `target-X`), which was queued
again within seconds; A does not mention it.

## 6. Counts

| | A | B |
|---|---|---|
| findings | 14 (0 MAJOR, 5 MINOR, 9 NOTE) | 8 (0 MAJOR, 3 MINOR, 5 NOTE) |
| bilateral (MAJOR, MINOR, NOTE) | 7 (0, 2, 5) | 6 (0, 3, 3) |
| of these, in part | 4 (n1, n3, n5, n9) | 3 (3, N4, N5) |
| unilateral (MAJOR, MINOR, NOTE) | 7 (0, 3, 4) | 2 (0, 0, 2) |
| unilateral, demonstrated | 7 | 1 (N2) |
| style items, counted apart | 10 | 9 |
| style, bilateral / unilateral | 5 / 5 | 4 / 5 |
| mutants run | 16 | 17 |
| mutants red | 10 (one of them at ε 1e-6 alone) | 11 |
| mutants surviving | 6 (2 in n3, 4 "hardly visible") | 6 (4 in N5, 2 "equivalent within the band") |

The rows differ. A ran the six boolean rows, and the section, line, routing and resolution rows, and none of `topo`'s own.
B ran six `sweep` rows, 29 of `geom-brep` and 21 of `topo` (the last under mutants 18 to 23 only).

Survivors in both, 3: the lever at its call site, `u_ref` not projected again, and the parallel's radius in another form
(the last two harmless in both reports; the third is the coder's match by description). In A only: 3 (the ray, the rim
tightened, the shape's `h + c` as `2h`). In B only: 3 (`bend`, `value`, `neighborhood.rs:124`). A's loosened rim, live at
the fine ε, is counted as red.

## 7. Where I was unsure

- A-n1 against B-3: the same geometric fact, but A asks for a sentence and B faults a refusal. A gate that measured along
  the wall would mend both; a sentence would mend only A's. As two, A would have 6 bilateral and 8 unilateral, and B's
  count would not change, since A-n5 still matches B-3.
- A-n5 against B-3 and B-2: the match with B-3 is the same words at the same ε near a pole; the leaning cuts are B's
  alone. The rest of A-n5 may be B-2's refusals at 1.37e-12. A gives no list. Were it not to match B-3, and A-n1 not
  either, B-3 would be unilateral.
- A-n7 and B-N3 are coded as one by shape, depth and operation, though the refusals differ and neither has a cause.
- A-n9 is bilateral only through a line of B's claims table that has no severity, and B-N4 only through a style item of
  A's. Were those not to count, A would have 6 bilateral and 8 unilateral, and B 5 and 3.
- A-n2 against B-S6: both name `carrier_resolution.rs:418`, but B faults the string and A the bound. Coded as two. Its
  class, "claim", could be "test-gap".
- A-X is coded "contract-API", since a door opens undeclared; it could be "claim" or "test-gap".
- A-m2 and A-n8 trace to one tracker row, by A's own word. A numbers them apart, so they are counted apart; deduplicated,
  A has 6 unilateral.
- A-m3 and B-1 are coded "code", since a wrong decision is returned; they could be "contract-API".
- A-S1, A-S8, A-S9, B-S2 and B-S9 repeat the report's own findings, in whole or in part, and are counted only as style.
