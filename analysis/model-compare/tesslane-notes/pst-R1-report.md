PR 8033 review, FINAL. Head ffec9dcd47, base 985009a7b7.

VERDICT: APPROVE-WITH-FIXES. No MAJOR. The bound is sound, every face I admitted meshes, and the per-patch differential is clean. The fixes are to the rows: two mutants survive every committed row, and one row's "Breaks if" is false.

CLAIMS
1 HELD (executed). My own geom-brep probe: 200 random nets, degree 1–5, interior multiplicity up to p, rational weights 0.1–10, scales 1e-3..1e3, rings round/near the axis with jitter. Charts: plane, cylinder, cone on both nappes, sphere, torus. Spans: whole, random, knot-to-knot, and half-spans ending on knots. 44,006 answered asks, 0 violations (least bound/sampled 1.0004), 4,084 refused ThroughSingularSet. By inspection:
- The window i−p..=i equals speed_pieces' span.window().
- Weights are strictly positive at NurbsCurve::new, so the hull argument holds.
- Controls are chart-frame (framed_net), the same frame as the levers.
- The tube, rho and norm box levers are true lower bounds.
- Cone v = h·cosα+σρ·sinα gives |v′| ≤ |C′|.
- A reversed span is refused earlier (NotASpan).
- Open overlap is equivalent to the closed filter for every nonzero span, so the closure only loosens.
2 HELD by inspection: per-span pieces are emitted in span order, halving_count each, the same filter as speed_upper_bound, so the chunks align. Two corrections to its doc: a poisoned piece gives Some(..NaN) rather than None (net_stretches then refuses only if that span is asked); and the `%` guard cannot fire. geom has no row of its own for this pub fn.
3 HELD (executed). Callers of carrier_speed, Levers::of and projected_speeds are private to speed.rs; Pcurve::speed_bound's production reader is chords.rs:640 only (trimmed.rs:5108 is a test). I added a per-patch digest hook in tessellate_impl (hash of every patch's triangle-corner bits per call, keyed by test thread). I ran ALL of mesh (local default profile = every row, ε 1e-9) on base and head. 278 common tests: 276 identical, and the anon-thread bucket is equal as a multiset. The only movers are the two quadric_pair_sections rows (base: every line the chart_image refusal; head: every line meshed); 8 head-only rows are the PR's new/renamed ones. sweep's meshing modules: NOT run.
4 HELD by inspection: project_ending keeps pole only for (Conic, Sphere, Some(span)), and the other constructors set None. So pole_azimuth_speed cannot see a net, and the net arms of carrier_speed/Levers::of are unreachable from their one call site. The tube closure is only called inside the Torus arm.
5 HELD (executed, ε 1e-9, closed + wound + volume + within δ via reach_probes::got):
- Ball r 0.3 on the cylinder wall, turned 1.3 and 2.9 about its own pole axis to move the chart seam: 6 ops × 4 δ all Meshed (352/1114/4620/21364 for ∪). I did NOT verify the seam actually crosses the section.
- The turned ball × cylinder at scale 1e-3 (δ ×1e-3, 4 δ) and 1e3 (3 δ): 6 ops all Meshed.
- A rod through a donut's inner side: the boolean refuses CurvedPairUnsupported{InteriorLoopGuard} on every op, upstream and not this unit.
- Not tried: tangent to a parallel/meridian, a cone's second nappe (a solid cone has one).
6 CORRECTED/UNBUILT. No body built with a span as wide as its turn. At unit level 8% of my random asks refuse ThroughSingularSet, and the PR's search row refuses about half its asks (4 seeds).
7 MEASURED. One ask costs 9 ms / 66 ms / 180 ms / 605 ms at 160 / 1000 / 2937 / 10000 controls: linear, not quadratic. A 1e-4-wide sub-span costs the same as the whole domain. That matches the old unmemoised whole-net read (184 ms at 2937). One ask per edge side per tessellate, so seconds-scale faces pay well under 5%.
8 NOT REPRODUCED (no time). The table is unchecked by me.
9 Mostly HELD (executed).
- Head run passes: the reach row (760 s, its never-run 1.1 assertion included), the quadric rows, and all 7 spline_section_trims rows (turned ball 1099 s).
- PR mutants reproduce: whole box turns the ring row red only; one span turns all relations red.
- My mutants: first stretch only goes red; open overlap survives everything, but it is equivalent (see 1).
- Window one control off (i+1−p..=i) SURVIVES every committed row; only my probe catches it.
- Span pieces paired to the wrong span (chunks(per).rev()) SURVIVES every committed row.
- 1.1 is a margin over 1.03/1.0005/1.016.
- The search row logs its seed and replays.
- The slow rows stand down loudly via vacuity::stood_down.
10 HELD. Teapot: plain API asserts; the user-facing text is consistent. My script shows CURVED_JOIN_STOPS rows == the umbrella's blocked_on. The registry row is truly compiled out (lib test=false). every_teapot_wall row: not run by CI or me. CI's tour_runs_green_at_eps_1e_12 PASSED (1138 s), and that walk calls stops → wall_probes.
11 Gap searched: rg `domain_hull()|.control())|point_hull(` over geom-brep/mesh src. pcurve_cache.rs net_span_box already reads a per-span restriction (projected::image_controls_over). Its whole-net point_hull fallback and projected.rs piece boxes (one knot span each) are upper extents or per-span. No new whole-net lower distance found.
12 HELD. work.py lint ok. The cone row's title already hands its cone half elsewhere, so review is right.
13 Mostly true. Its "not run on this head" list is now run by me and green (above). Its three "main's reds" are red on head locally; their messages are unrelated (on_carrier seed census, recourse_roster const names, m5_pr7_ssi). I did not run them on base. Lever-form table unverified.
14 CI run 46892060562 on this SHA. kernel: ruled_region (default, 1e-6, 1e-12); at 1e-12 ruling_reading_rows and sweep prism-corner. The kernel job excludes mesh; speed_net_rows passed at all three ε. tools: baseline_census. sym: sym11. demos: impeller only. viewer, lint, python, corrupt-input: green. test(app) and the mesh budget meter are STILL in_progress at 16:00 (2.5 h+). The PR's three geom/geom-brep reds do not run in CI.
15 Nothing further beyond the style notes.

FINDINGS
- MINOR DEMONSTRATED. speed_net_rows.rs a_nets_bound_dominates_its_image_on_every_span: "Breaks if … a span's speed off another span" is false; the rev-chunks mutant stays green (uniform rings give every span nearly the same speed).
- MINOR DEMONSTRATED. A window one control off in geom nurbs.rs span_speed_upper_bounds survives all committed rows.
- MINOR BY-INSPECTION. geom::NurbsCurve3::span_speed_upper_bounds has no row in geom. Its contract (span order, count, ≤ whole, rational) is pinned nowhere directly.
- NOTE DEMONSTRATED. mesh quadric_pair_sections::a_loops_edges_read_simple_knots_at_every_scale was OOM-killed on both trees in this container (dmesg cgroup OOM). The row builds only, so it is not attributed.
- NOTE. Reviewer row worth keeping: my random-net probe (degree, multiplicity, rational, knot-ending spans, 6 charts) is the only row that kills both surviving mutants. It ran 118 s release at fuzz scale 200, so it belongs in the slow set at a reduced scale. Code on request.

SPEC DEVIATIONS
- Rows at ε 1e-9 only, where the unit asked three ε: REPORTED, with no scheduled followup.
- Per-patch digests owed by the unit: replaced by a reader argument plus the golden rows, SILENT as a deviation; my differential supplies it.
- sweep meshing modules, tess-budget sweep, mesh at other ε: REPORTED not run.

## Style
- S1 Q1 sure. nurbs.rs span_speed_upper_bounds re-spells length_upper_bound's span/pieces pairing (span filter, % guard, per, held), same file. Two copies of one rule; speed_upper_bound is a third reader of the same pieces.
- S2 Q1 likely. speed.rs net_stretches reads raw-net span windows, while pcurve_cache.rs net_span_box / projected::image_controls_over already restricts a net to [t0,t1]. Two ways to box a net over a span. The restriction would also be the cure for the filed coarse-span issue.
- S3 Q3 sure. The false "Breaks if" (finding above).
- S4 Q3 likely. The search row accepts every ThroughSingularSet with no floor on answers. A bound that refused everything would pass it; only the static ring row guards.
- S5 Q3 sure. The search row draws only clamped uniform non-rational cubics, so claim 1's axes (degree, multiplicity, weights) are undrawn.
- S6 Q2 likely. The span_speed_upper_bounds doc says "None where the statement refuses", but a poisoned piece gives Some(NaN), and the `%` guard is unreachable.
- S7 Q7 likely. speed.rs projected_speeds: three closures taking an unused or unreachable chart argument, with an unreachable! for tube. The invariant is held by which match arm calls it; a lever-per-axis value would avoid the fn-pointer dance.
- S8 Q7 unsure. net_stretches recomputes the whole net's interval pieces per ask, so a tiny span costs as much as the whole. Unmemoised, unlike speed_upper_bound. Harmless today.
- S9 Q5 unsure. net_stretches' empty-stretches branch returns NetUnbounded (mislabelled; unreachable after the domain check). The doc makes the closed overlap sound "where its closure meets", yet open is equally sound.
- S10 Q2 unsure. The chords.rs test doc "and so does a spline chart's form" means an IsoLine; it reads oddly.
- S11 Q3 unsure. The reach row's sampled azimuth differences are not wrapped (speed_net_rows' are), so it relies on the stored lift being continuous.
- S12 Q6 unsure. The umbrella row edit says "closed and wound at δ 2e-2 to 2e-4"; wall_probes asserts δ 2e-4 only, and no CI default row runs it.
Questions exercised: Q1 (prose + shape grep near nurbs.rs/pcurve_cache.rs), Q2, Q3 (mutants), Q4 (callers of the changed premise), Q5, Q6, Q7. Q8: read speed.rs whole (763 lines), not pcurve_cache.rs.

RUBRIC
- Idiom/structure 4: small, one-formula change; the duplicated pairing and the closure dance cost a point.
- Test quality 3: a good static witness and the slow rows pass, but two plausible mutants survive and the search row's draw is narrow.
- Doc/comment honesty 4: accurate except the one false Breaks-if and the None/NaN wording.

EXECUTED: everything marked executed above. All local edits were reverted; the tree is clean at the head. READ ONLY: the PR body, the diff whole, the work files, and the CI job logs.
