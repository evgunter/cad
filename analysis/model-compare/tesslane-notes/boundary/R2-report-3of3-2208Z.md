PR 9299 review, ADDENDUM against the implementer's report (your message about it was queued at 21:06 but reached me only after my two-part report went out; head unchanged at 94984909c1). Verdict unchanged: APPROVE-WITH-FIXES, no MAJOR.

**Confirmed from the report, by my own runs**
- Mutation table: mine agrees row for row where they overlap (skip (a), coplanar overlap, no class ray, no wedge check, touches as crossings, collinear as area, unsigned count). Its M8 note is right: no mesh-level row goes red when an undecided interval is decided by its midpoint; only the arith row guards it. I did not run that arith row under the mutant; by inspection it goes red.
- Hosted timings: thin ring 0.16–0.18 s, bored ball 0.07–0.09 s. Snowman's edited row `a_cap_thinner_than_delta_encloses_its_volume` ran 0.240, 0.369, 0.381 and 0.394 s in the job logs, so three of four are over the 0.25 s bar, and I see no entry for it in `.config/nextest.toml`'s slow list. That open item is real.
- The two gate reds: confirmed not this unit's from their payloads (part 1).
- The reason for a big-integer fallback (Expansion's range against degree-16 predicates on f32 inputs) matches what I found.

**Where the report is wrong or says more than the code**
- "Refusal order: solids in patch order" — DEMONSTRATED false for the corrupt arms: solid 1 inside out plus a bad index in solid 2 names solid 2 (the index/finite scan covers all patches first). MINOR 3 stands.
- `reach_probes`: "it used to pass vacuously" — not so. `check_volume` there is still the two-sided band |got − V| ≤ δ·area; with V ≤ δ·area < 2V an inside-out mesh fails it. An assertion that could go red was dropped. MINOR 4 stands.
- "Oracle: not written; an exact winding at sample points can only refute (b), never confirm (c)" — sampling just behind and just in front of points on every triangle does test (c), statistically. I wrote and ran one (440k soups); it is in my container. On non-dyadic coordinates it needs an exact adjudicator, as reported.
- Cost "17–19 µs a triangle at opt 2": I measured 5–9 µs in release on spheres and a real ball; not contradictory, a different profile. The report says nothing of the quadratic shapes or the out-of-memory case (MINOR 1).

**Deviations I found that the report's list does not carry** (claim 14)
- An empty mesh, an empty patch and a solid of only no-area triangles pass, so a writer can be handed nothing; the open row `work/export/stl-writes-a-solid-for-a-mesh-with-no-triangles.md` is not cited.
- Two components of one solid sharing an area of a plane are refused (1 behind, 1 in front). The report's "(+,+,−) stack" remark is the nearest thing; the face-to-face case itself is not listed and has no row.
- The index/finite scan precedes every solid's read (above).
- The `Edge` arm carries the "finer δ may separate the faces" tail.
- pncad-py sets `chordal` on the two corrupt-mesh arms whose Display names no δ.
- `at` is a float estimate that can be far off the mesh at subnormal scale (MINOR 2); the report calls it "a point on the mesh".
- f32 narrowing can turn an exact touch into a real crossing, which the read refuses; not mentioned.
- `Mesh::chordal` and `FacePatch::solid` are public and settable before the read.
- Listed by the report and matching what I saw: the two corrupt arms, no-area triangles counting for (a) only, the edge chosen by coordinate id, `faces`' meaning, `DegenerateTriangle` kept on f64 positions.

**Not listed by the report, from my style lane**: `bounds/bvh.rs` duplicating `crates/bvh`; `arith::Dy` duplicating geom-brep's test-only `exact_dyadic::Dy`. The report names only the interval filter as a possible duplicate.

**Not checked by me**: the re-count (508 stl meshes / 2 refused; 11,970 mesh-suite meshes / 1 refused; 84 tour files), the δ at which the bored ball and thin ring start to pass (my probe died before those cells), the local ε 1e-6 and 1e-12 runs, the Python suite. No mutant of mine covered reading f64 instead of f32 positions (its M10); the type made mine a no-op and I dropped it.
