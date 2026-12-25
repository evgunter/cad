# Review of PR 11224 at 004f7ce526, against main 590ae90d2c

**Verdict: NOT-MERGEABLE-AS-IS.** I found no unsound certificate, no wrong volume and no lost build. What stops it: no gate has run on this head, two readings that are `Met` on main are not `Met` here, and the cost at ε 1e-6 beside spline walls is wider than the PR says, with a wrong reason given.

Probes, planted faults and raw output: branch `<probe branch>`, folder `<probe folder>` (its README says how to run them). My probe is its own crate without sweep's `read-pins-testing`, so **held readings are not derived again** in any figure below. The box had 4 cores and was loaded, so I give wall times only as ratios of two builds running side by side, and CPU time where I say so. The PR's branch moved to f1134c40fc while I worked; I did not read it. I saw nothing of any other review.

## Findings

### MAJOR

**M1. The gate has not run.** The only CI run on the head is `merge ref`, run 51842750285, and it failed: the PR conflicts with main, so GitHub made no `ci.yml` run. The API lists no `ci.yml` run for this branch at any head. With main at 9604c3f0a the one conflict is `crates/sweep/tests/a_ball_and_rod_boolean_reads_what_its_doors_keep.rs`. The body itself lists several suites as "Still running, and not claimed" (370 sweep rows at 1e-9, the topo and geom-brep unit suites on this merge, the 1e-6 sweep suite), and says its figures were not retaken after the last merge.
Cure: merge main, get `gate ok` on the result, finish or drop the unclaimed suites.

**M2. `Met` on main, not `Met` here.** This is false against the body ("every reading that is `Met` on main is `Met` here", "No resolution that main reaches is floored here") and against the ruling of 2026-12-25. Shown by run:
- **Barrel ∩ torus, near-tangent, ε 1e-9, the DEFAULT resolution**: main `Met`, pad 4.508e-6; here `Wall`, pad 5.382e-6. Again at another gap: 4.158e-6 `Met` against 4.904e-6 `Wall`. Main reproduced bit for bit on a second run. The torus is R 0.97796, r 0.58558. Reproduce with `TOUCH=1e-4` (or `1e-8`), seed 13, op `inter`.
- **Cone ∩ cone (the row's own pose), ε 1e-11, 1/256**: main `Met`, pad 2.67e-12; here `Floor`, pad 5.09e-12. At 1e-10 both are `Met`; at 1.37e-12 both are `Floor`. The head's pad on this body is about 1.5 to 6 times main's at every ε, and at 1e-11 the ceiling falls between the two.

Both poses are close to main's own limit. No test holds "1/16 and 1/256 are still `Met`" (grep of the diff), so nothing would show the next loss.
Cure: find what widens the pad at the budget's end, or put the exception to Ev; either way pin these two poses.

**M3. The cost at 1e-6 beside a spline wall is a class, and the stated reason is wrong.** The body names one such pose (2.15×) and says "the certificate refuses several times before its spans are short enough".
- Barrel ∪ torus, 9 random poses: 121 → 217 s over their operations (1.80×). Twisted loft with torus, 9 poses: 144 → 245 s (1.71×). Both builds ran side by side.
- Not named in the PR, whole-process CPU: barrel with cone, 5.3 → 17.2 s (3.3×); round loft with cone, near-tangent, 12.7 → 39.9 s (3.1×); barrel with torus, near-tangent, 23.8 → 58.2 s (2.4×).
- I counted the rounds of `refine_by_certificate` in a debugger. Three barrel–torus poses at 1e-6 have **exactly one refusal per operation, by limb 3, and none by limbs 1 or 2**. In one, that single undecided limb-3 round takes 5.8 s of a 9.7 s union. The barrel–cone pose has **no refusal at all**: one branch's single certified round takes 9.4 s.

So the price is limb 3's walk on long spans, and not repeated refusals. The PR's own pose is not given in the body, so I could not test that one.
Cure: correct the reason and the table; bound what limb 3 spends on a long span before it asks for halving, or file it.

### MINOR

**m1. An unsound winding reading reds nothing.** `pair_section/winds.rs:310`: I changed `s.lo() > 0.0` to `s.hi() > 0.0`, which accepts a box lying across the axis. All 47 rows of `pair_section::winds` and `pair_section::wiring` stay green. I did not run sweep against it. The code as written is right; this comparison is what makes the new reading sound. Cure: a row with one part across the plane.

**m2. A row does not red for its own fault.** `pcurve_cache/projected.rs:5460`, `a_short_span_on_the_apex_is_refused_before_its_halvings_run_out`, says "Red if the halving goes on". I removed the check at `:2838` and it stays green, as do the other 16 rows of the module. By my arithmetic its span (6e-11) has about 19 halvings in it and `MAX_REFINE` is 20, so the cap answers first. Cure: a shorter span.

**m3. The narrow rung's shortening has no row.** Turning `CoverBase::shortened` off (`ssi/certify.rs:2137`), or letting it cut a node's cube, leaves all 122 rows of `ssi::certify`, `ssi::refine` and `wiring` green. `NARROW_LINK` and `NARROW_PARTS` are held by nothing there.

**m4. Untold change: `CarriedComponent::runs`** (`pair_section.rs:3129`) now holds the narrow chain plus an open arc's two tube end boxes, where it held the tube's own. `witness` uses it to say a point is not on the component. By reading it is sound. The body does not mention it, and the prose still says "tube's pieces" at `:2898`, `:3127`, `:4790`, `:4852`, `:5356`.

**m5. The ruling's "at no more work than on main" is not met in the PR's own table**, and the body does not say so: barrel–rod 3.15 → 3.62 s and 3.64 → 4.22 s; nt1 at 1/256 0.19 → 0.26 s.

**m6. False doc.** `ssi.rs:182-184` says the degree is lower "beside a wall whose composite with it would pass the exact Bernstein degree (`fit::Shape`)". There is no `fit::Shape`, and one degree serves every wall.

### NOTE

- The volume guards' "half the gap to a wrong body" is implied by the resolution ceiling beside it except near 1e-6 (reading), so a pad could grow by orders and red nothing. M2 is a case of that.
- `topo/src/injective.rs:28961`: `graph_run` calls `edge_piece` on the unwidened box. It is told in a `work/` row and not in the PR body.
- One barrel–torus pose at 1e-6 (`PAIR=4,3`, seed 1006) is refused by both builds, for another reason here: `Escalated … Coincidence(Section, Moot)` with an enclosure of −17.0 to 0.34 on metre-sized bodies. It may be a reader widening on a long span; I did not trace it.
- Stale: "periodic cubic" at `stated_curve.rs:31`; `work/pcert/check-4s-first-reading-…md:33` still cites `MEASURED_PAD`.

## The claims

1. **Soundness: not broken.** I ran 22 random pairs at each of four near-tangent gaps (1e-3 to 1e-8) at ε 1e-9, and more at 1e-6 and 1e-11. Wherever both built, the topology was the same. Limb 3 was exercised only through poses where two sheets nearly touch; I built no planted carrier across two branches. `fit_loose` and `fit_never` both red.
2. **Enclosures: hold by reading.** Dropping one Bézier point reds 8 rows; going back to the window's hull reds 1. The winding is sound by reading, but see m1.
3. **No lost build.** Over 925 operations run on both: 557 built on both, **all 557 with the same faces, edges and vertices**; 331 refused on both (327 for the same reason); 33 were empty on both; 4 panicked on main and build here. `Met` was lost as in M2. 14 readings went from `Wall` to `Met` at 1e-9.
4. **Volumes right.** My reference integrates ray exits. Where it stood off a build, it stood off both alike, and on the two cone-apex poses I chased the error was mine (too coarse at the apex; refined, it falls inside both builds' pads). **Cone ∩ cone at 1e-6, settled** by a separate slice integral, 7.4394070522392e-3 m³: main is 5.6e-11 off, the head 2.35e-10 off, both far past their own pads. At 1e-9 they are 4.0e-14 and 1.4e-13 off, inside their pads. The error scales with ε. By a rough estimate ε allows about 1e-7, so both are fine, and the body's explanation is right.
5. **Refinement ends**, by reading: breaks only get finer, and each halving needs two gaps. The raised `COVERAGE_CELLS_PER_BOX` hides nothing I could find: on a cone–rod pose at gap 1e-6 main panics in that assertion, and the head's volume there is within its pad of the reference (2e-11 off). The midpoint refusal is right but untested (m2). A fault that halves a span with no new sample ran past my 600 s limit, so I got no verdict on it.
6. **Readers: no wrong body met.** By reading, the ones I followed in geom-brep, topo and mesh hold. Taking the injectivity widening away reds its new row. Widening a million-fold reds none of the 42 rows I ran; that can only withhold a certificate.
7. **Tests.** Red as they should: placement (4 faults), grading at a node (3), halving on limb 3's refusal, the boxes (2), the winding always accepted, the widened boxes. **Green under a fault**: `wind_hi`, `proj_go`, `short_off`, `short_cube`, and `fit_noplace` in the unit rows (its commit names a far quadric pair, 2.2e6 m out, that needs it; I did not run that row).
8. **Cost: broken at 1e-6**, see M3. At 1e-9 the gain is real: 1082 → 483 s over 187 random operations.
9. **README C1 and C3** match the code, except that they leave out that a span stops being halved once its miss no longer falls. I saw no new rule.

**Deviations.** Told: wider pads, two dearer poses, limb 3's clearance not re-read, suites not claimed, volume guards re-posed. Untold: m4, m5, `graph_run`.

## Ratings

- **Idiom and structure: 4.** One rule for every fitted curve, in one new module; marked down for S1.
- **Test quality: 3.** Most planted faults red, but the two new soundness and termination checks (m1, m2) do not.
- **Honesty of docs and comments: 3.** The body volunteers its losses, but three of its flat statements are false (two in M2, the reason in M3), and so is one doc.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q8. S1 and S2 matter most.

- **S1 (Q1, sure).** `ssi/fit.rs:333` `place_of` writes out again the rule of `ssi/pose.rs` `Anchor::of`: per axis the coordinate nearest zero, or else zero. One takes a ratio of 2 and the other 1.5, and only `Anchor` checks that the subtraction is exact and reads a non-finite coordinate about zero. Neither names the other.
- **S2 (Q3, sure).** The class is a "Red if…" sentence that nobody ran. `projected.rs:5460` is the one I caught (m2). The PR adds other such sentences, and I tried only those my faults reached.
- **S3 (Q4, sure).** The class is prose still written for the old carrier: "tube's pieces" (m4), "periodic cubic" (`stated_curve.rs:31`), "one per sample" on `stored_knots` in `tests/m5_pr7_ssi.rs`.
- **S4 (Q5, sure).** `SSI_FIT_DEGREE`'s doc promises a fallback that does not exist (m6).
- **S5 (Q2, likely).** `NARROW_LINK` 1/200, `NARROW_PARTS` 256, `CUT_SPAN` 1/256, `LOOP_SPANS` 8 and `MISS_FALL` 0.5 are justified in prose. For the first two I found no row that moves when they do.
- **S6 (Q6, likely).** Limb 3's thinner clearance is disclosed as "not read again since", and I found no row in the body that schedules it.
- **S7 (Q8, unsure).** Doc lines of 110 to 126 characters sit in wrapped paragraphs (`fit.rs:27`, `march.rs:173`, `certify.rs:5459`), which look like edits nobody re-wrapped.

## What I did not check

- No existing sweep, mesh, step-export or step-import suite, and no main-red comparison. Of topo's rows I ran 42 of the injectivity ones to the end.
- At the least ε, only the cone pair. At 1e-11, 9 random operations and 7 near-tangent ones finished.
- Distances past 500 m: at 1000 m my operands do not build. That includes the 2.2e6 m pair.
- step-export and step-import with long spans by running; the clearance figures for limb 3; the callgrind table.
- No planted fault was run against sweep's integration rows, so "green under a fault" means the geom-brep and topo unit rows I named.

Correction sent by the same reviewer:
Correction to my review of PR 11224, claim 1. No finding and no verdict changes.

I wrote that I ran "22 random pairs at each of four near-tangent gaps" at ε 1e-9. That was the plan; my time limit cut the batches short. Compared on both builds:

| ε | contact or distance | pairs compared |
|---|---|---|
| 1e-9 | near-tangent, gap 1e-3 | 18 |
| 1e-9 | near-tangent, gap 1e-4 | 17 |
| 1e-9 | near-tangent, gap 1e-6 | 14 |
| 1e-9 | near-tangent, gap 1e-8 | 14 |
| 1e-6 | near-tangent, gap 1e-3 | 22 |
| 1e-11 | near-tangent, gap 1e-5 | 2 |
| 1e-9 | 100 m from the origin | 4 |
| 1e-9 | 500 m from the origin | 9 |

The missing pairs at 1e-9 are the last ones in seed order, so mostly the spline-wall pairs: at gaps 1e-4 to 1e-8 most of the twisted loft's pairs were not reached. The far-origin coverage is thin. The operation counts in claim 3 (925 on both builds) were taken from the output files and stand.
