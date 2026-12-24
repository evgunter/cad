# Review of the fix pass of PR 10328 (`Surface::Spheroid`), at `5e75527c1`

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 4 NOTE, and the style findings below.

Both old MAJORs are fixed. No body with a spheroid face that I drove was judged valid, and none crashed a door. No other kind's answer moved. The residual's bounds hold. What is left is one shape, four times: a door that still speaks before the kind is asked, or drops the kind from what it says.

Every body here is a sphere's with its surface restated as a spheroid, since nothing mints one. So each MINOR is a wrong sentence and never a wrong answer, and none is reachable from a public constructor today.

## Findings

### MINOR 1. The unjoined-edges check reads the poison curvature, not the kind. DEMONSTRATED

`crates/topo/src/boolean/edge_join.rs:~938` (`joinable`) calls `geom_brep::classify_dihedral` directly. It does not go through the wedge's `read_stations`, where the fix put the kind question (`edge_wedge.rs:784`), so the lever arm is NaN.

- **Input:** a half ball whose rim is two arcs of one circle, its sphere restated with radii `(1, c)`, `c` = 0.5, 1 and 3 (`topo/src/review_u3.rs`, `u3_a_vertex_between_two_arcs_of_a_spheroids_rim`).
- **Answer**, at `validate_geometric` and `finish`, once for each of the two vertices: "whether two edges meeting at a vertex on one curve are one edge is undecided (margin is invalid (NaN or a refused enclosure) against the ambiguity band (1e-9, 1e-8))".
- It stands as `Refusal::Margin(Invalid)`, where every other finding on the body stands as `Limit`. At a run door the same finding ends in `JOIN_LEVER`, "move the vertex clear of the pole, apex or tangency it sits near" (that ending by inspection, `validate.rs:5757`).
- The sphere's body is told the two edges are one edge. So this body is unfinished, not sound, but the reason given for not saying so is false.
- The row `every_finding_on_a_sound_spheroid_body_is_of_its_kind` would reject this finding. None of its five bodies has a joinable vertex, so it does not see it.

### MINOR 2. `chart_region` advises on the loop before it asks the kind, and more widely than the PR says. DEMONSTRATED

`crates/topo/src/chart_region.rs:1270`, `:1281`, `:1319` and `:1915` extract the loops first. The kind is refused in `certified_arms` (`:3124`), after them.

- **Input:** the same dome with its cap's pcurve rows dropped (`u3_a_spheroid_face_with_no_rows`), through `chart_region_overlap` and `glued_pair_overlap`.
- **Answer:** "half-edge 4v1 has no stored pcurve cache on a minting chart — complete the body's rows (finish it) before region queries".
- No image is ever written on a spheroid, so a face that is really minted as one will always be in this state, and `finish` always refuses it. The advice cannot be followed. `KindUnbuilt` is reached only by a restated sphere that keeps its sphere's rows.
- The stated exception (a dome's two-edge loop, "too few segments, repair the loop") is the same order at the next check. The sphere's precedent does not cover it: on a sphere three segments would be read, and on a spheroid no loop would.

**On whether to leave the exception: no.** `boolean/overlap.rs:344` already asks the kind before anything else, and answers the same faces rightly.

### MINOR 3. Tier 3 and the finish drop the kind from the certificate and image findings, and blame the edge. DEMONSTRATED

`crates/topo/src/validate.rs:4207` and `:4914` send `CertifyError::KindUnbuilt` and `PcurveCertifyError::UnsupportedChart` to generic words.

- **Input:** any of the domes above.
- **Answer:** "an edge's stored curve does not certify against its faces: the kernel cannot yet check an edge of this kind", and "the kernel cannot yet map a boundary of this kind".
- The edge is a circle, a kind that the kernel does check. The unread kind is the face's. The error itself says so ("the edge lies on a spheroid surface, on which no edge is certified yet"), and the tier-3 text loses it.
- The ending is right, a limit. The PR's row checks the payload's `kind` and the absence of "Recourse" and "undecided", so it does not see this.

### MINOR 4. Two readers of `WedgeRung` were not given the kind. The first DEMONSTRATED, the second BY-INSPECTION

- `crates/topo/src/rim_wedge.rs:1518` (`classify_shared_rim`) names `Image | Normal | Span` by hand as the chart-limit rungs, beside `WedgeRung::is_chart_limit`, which the fix pass did extend. A spheroid and a plane on one rim answer "margin is invalid (NaN or a refused enclosure) … Recourse: check the operation's inputs upstream … may indicate a kernel bug worth reporting", where `RimRouting::ChartUnread` was meant (`u3_a_shared_rim_beside_a_spheroid`).
- `crates/sweep/src/blend/mod.rs:409` (`BlendDecision::of_wedge`) sends `Kind(_)` to `ChainArm`, whose words are "whether a link of the chain is long enough to measure an angle over".

Both callers take finished bodies, so neither is reached by a spheroid today.

### NOTE 1. The largest distance that reads as on the surface is √5·ε, not 2.07ε. DEMONSTRATED

A directed search at 90 digits finds a least outside ratio of 0.44727, which is 2.236ε. At `f64` the band itself reads Zero at 2.227ε from a thin rim's tip (`u3_band_zero_is_within_three_eps`). The bound of 3ε holds. Only the PR body's sentence "the largest found is 2.07ε" is beaten.

### NOTE 2. At `Dual64` the `max` has tangents that the module docs do not state. DEMONSTRATED

- On the axis inside a prolate spheroid, `ρ − a` wins and its tangent is NaN in every direction, along the axis too, where the residual is constant. A cone's `ρ` does the same (by inspection).
- Where two terms tie to rounding, the tangent is the first one's. At `a` = 2.68e-8, `c` = 0.3125, 6.5e-10 past the pole, the slope across the axis reads −56 where the greatest term's is 0.
- At the poles and the equator the tangent is right. Nothing reads a dual residual of a spheroid today.

### NOTE 3. Over a box, the residual of a needle is unbounded well away from the centre. DEMONSTRATED

The docs say that an enclosure holding the centre is poison, which is so. The converse fails: `w = q − axis·h` keeps the box's height, so `|g|` reaches zero on a needle's box a long way up the axis. An example is `a` = 1.94e-4, `c` = 1.288, `h` = 0.2305 ± 0.0013, which reads `[−1.94e-4, ∞]`, uncertified. 87 of my 900 boxes are of this sort. All enclosures were sound.

### NOTE 4. The five dropped test modules are all back

`crates/sweep/tests/all.rs` at head lists main's modules and the PR's one. Every file under `tests/` of `sweep`, `topo`, `geom-brep`, `geom`, `mesh`, `step-export` and `editor-core` is listed. No test function or file is deleted against main.

## The claims

1. **A spheroid face is never judged valid and never crashes: HELD.** Bands, domes, a lantern, a lens, a ball, a dome with two rim arcs and one with no rows were refused by both `validate_geometric` and `finish`. I read about a hundred matches that name a sphere and not a spheroid, with the `matches!`, `if let` and `==` forms. In `topo` and at rest, none gives a spheroid another kind's answer. The `unreachable!`s I met stand behind a refusal.
2. **Check 6 and the two questions: HELD.** `closes_over_poles` is asked at the whole-surface readings and the chart's second name, and `unbuilt_kind` before the lanes. They are different questions. `merge_faces.rs:89` (`simply_connected_kind`) is a third list but a third fact, since it holds the spindle too.
3. **The kind, everywhere and first: BROKEN** by MINORs 1 to 4. It holds at the edge certificate (every description, either order, beside a plane, cone, spline and spheroid), the wedge, the measures, point-in-solid, `overlap`, the pcurve doors and the offsets.
4. **The residual: HELD**, with NOTEs 1 to 3. I derived each bound in `implicit.rs` by hand, and compared about 30,000 points with the true distance at 90 digits, `a/c` up to 1e8 either way, with the poles, equator, axis and focal discs. Outside, the ratio is in [0.447, 1]; inside it is at least 1. 900 of those points agree at `f64` to 1e-16 of the scale, and are held at `Interval` and `Sym`.
5. **No other kind's answer moved: HELD**, now after the last merge of main too. v1's corpus prints 396 lines on main at `bdaa1d4acf`, which is head's merge base, and 396 at head, the same byte for byte, with no panic in either. By reading every removed line against main, the one change is the slit's words for a spindle sheet, which the PR states. The corpus drives eleven bodies through validation, measures, booleans, shell, offsets, meshing and STEP. It holds no spindle, and I did not check that it reaches each changed arm of `splitting/rules.rs` or of the slit.
6. **v1's edited assertion: right in substance, its text NOT SETTLED.** For equal radii `F` is the sphere's residual times `a/q`, and past a pole the true distance `q − r` is greater than `F`, so holding the residual to `F` alone is wrong once the `max` is in. The unedited probe fails at head, as it must. My own row holds the residual to the `max` written out by hand, at 2,360 points for each of five radii, and passes; so nothing is hidden there. The edited file is on no branch that I could find, so I have not read the edit itself.

## Style

What the fix pass added. Questions exercised: Q1 to Q7. Findings 1 to 3 matter most.

1. **Q1. A rung's meaning kept in hand-written lists** (`sure`). `WedgeRung` gained a variant, and the predicate that says what it is, `is_chart_limit`, was extended. `classify_shared_rim` spells the same set out by hand and kept the old one. That is MINOR 4, and it is the class: a `matches!` on the variants beside a predicate goes stale with no compile error.
2. **Q1, Q5. The kind question is asked lane by lane** (`likely`). `unbuilt_kind` is called in seven places, each the head of one lane. Its doc says that a door "asks this before it reads a margin", and nothing makes a door do so. A reader that calls `classify_dihedral` directly has no head and is missed, which is MINOR 1. `splitting/rules.rs:617` calls the classifier the same way.
3. **Q3. The row that says "every finding" picks bodies that cannot have the other kind** (`sure`). `every_finding_on_a_sound_spheroid_body_is_of_its_kind` runs five bodies, none with a joinable vertex, so the join's NaN margin cannot fail it. The row for the chart-region refusal uses a body that still holds its sphere's rows, which no minted spheroid would have. Both premises leave out the case that breaks.
4. **Q6. The disclosed exception is scheduled only in part** (`likely`). `work/standing/chart-region-short-loop-mixes-a-periodic-wrap-with-a-collapsed-loop.md` covers the two-edge loop, as a limit on any periodic chart. It does not say that the kind goes unasked, and nothing covers the missing-rows refusal (MINOR 2). I found no row for the PR body's remark that at `Sym` the `max` may hide an exact zero, "which a reader has to look at".
5. **Q2, Q7. An arm that says it was answered above** (`sure`). `WedgeCheck::lead` in `validate.rs` takes `Kind` in an `if let`, then lists it again in the match as `unreachable!("answered above")`. One arm formats and the others are literals. The reader has to check the two against each other.
6. **Q7. A result carried out through a captured variable** (`likely`). In `one_region.rs`, `read_cycle` sets `unbuilt` inside the closure and returns `Rung::Passes`, which is not what happened, then reads the variable after the search. The kind is a property of the face and of no vertex, as the doc on `SideRefused::Kind` says, but it is found by asking a vertex.
7. **Q1, Q7. "Once a face" is kept by searching the errors** (`unsure`). `validate.rs:10283` and `:10654` each push `FaceRegionUnbuilt` only if `errors` does not already hold it. The same rule is written twice, against the output, and `one_region.rs` keeps a third version with a `break`.
8. **Q4. Words left behind by the change** (`sure`). `validate.rs:10279`'s comment, on a boundary reading in band, now stands over the new `Kind` arm and not over the `InBand` arm that it explains. `pcurve_cache.rs:9646` reads `let sphere = surface.closes_over_poles()`. The slit's `CarrierUnread` doc (`slit.rs:271`) still speaks only of an edge's carrier that is a spline or a spiric, though it now also stands for a face whose surface is unread.
9. **Q1. The kind is written down where the question exists** (`likely`). `PcurveCertifyError::write_payload` (`pcurve_cache.rs:3297`) picks its "not yet" words by matching `SurfaceKind::Spheroid`, while the doors that raise the refusal ask `unbuilt_kind`. The next unbuilt kind passes the doors and gets the other words.
10. **Lines not wrapped again after an edit** (`sure`, small). Among them the `is_analytic` doc in `edge_nurbs.rs`, `validate.rs` at "whole surface, signed by its", and `slit.rs:271`.

## What was run

Four cores, my own target directories, `CARGO_INCREMENTAL=0`.

- `cargo nextest run --profile ci --no-fail-fast` on `geom`, `geom-brep`, `topo`, `sweep`, `mesh` and `step-export` at head, with the probes in: 14,499 run, 14,496 passed, 3,818 skipped by the profile. The three failures are probes: v1's unedited `v1_across_equal_radii` (claim 6), and two asserts of my own that were too strict (an exact upper bound on a ratio at `f64`; NOTE 3's boxes). Corrected, mine pass.
- v1's and p5's probes, with main's `WorkAllowance` argument added. No panic was printed.
- `v1_corpus_fingerprint` on a second worktree of main at `bdaa1d4acf` and on head, and the two prints compared.
- The 90-digit comparison and the directed search, outside the repo's code.

**Not run:** the tests that the profile skips; the suites of any other crate, `editor-core`, `pncad-py` and the viewer among them; `clippy`, `fmt` and the lints; the author's named mutants. I resolved no conflict with main.

The probes are on this branch and are not for merge: `review_u3.rs` in `topo/src` and `geom-brep/src/pcurve_cache`, helpers `review_shared_rim` (`rim_wedge.rs`) and `review_parts` (`implicit.rs`), and v1's and p5's files.
