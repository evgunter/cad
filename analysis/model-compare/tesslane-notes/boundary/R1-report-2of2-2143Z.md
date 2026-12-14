(PR 9299 reviewer) REPORT 2/2, head 94984909c1.

**14. Deviations and choices.** Against the implementer's list, these I did not find in it:
- an empty mesh, a patch with no triangles, and a solid of only zero-area triangles all pass (the first two write an 84-byte file of no facets; `check_mesh` calls the same mesh `NoTriangles`);
- a mesh that passed is still refused by the writers when a triangle has no area in f64 (reported for two corners; not said for a collinear filler, which the clause's "narrowed onto a line" lets through the read);
- the index and finiteness sweep runs over every patch before any solid is read, so the refusal is not the first solid's;
- a non-finite position no triangle names is ignored;
- patches are grouped by key equality alone, so null keys are one solid and a caller's relabelling changes the verdict;
- internal searches end in `unreachable!` (about fifteen), so an exhausted bound would be a panic on the export path and in Python, not a typed refusal;
- the report depends on triangle order;
- `chordal` is not checked (a NaN δ is printed as given);
- the cost shapes of M2; the subnormal report of N1.
Reported and confirmed: the two corrupt-mesh arms, zero-area triangles counted in (a) only, `at` on the mesh, `faces` of a class failure being one triangle's face (the clause says "the faces around it"), (+,+,−) failing, −0 matched with 0.

**15. Not named.** `held_by`'s float prefilter (claim 4). Nothing else.

**Rubric**
- Idiom and structure 3: the Ring-generic predicate evaluated twice is clean and `pred.rs` is readable; `solid.rs` carries copies of its own closures and three hand-rolled O(n) membership scans.
- Test quality 3: every arm and every licensed touch has a row and the logic mutants die, but exactness is pinned by one unit row and the families only ever show winding −1.
- Doc and comment honesty 4 inside `bounds/` (the module argument matches the code); 2 for the edits to the old understanding (M3, M4).

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8 (`solid.rs` read end to end). Q6 only through claim 14.
- S1 `bounds/arith.rs:29–197` `Iv` — a second outward-rounded interval that keeps exact results as points; `interval-transcendentals/src/round.rs:62–133` already does that with 2Sum/2Prod witnesses, and `EXACT_PRODUCT_FLOOR = 1e-280` is an unlinked twin of that file's 2^-960 floor. `mesh` already depends on geom-core, no cycle. The author says the existing one was not evaluated. likely.
- S2 `bounds/arith.rs:199–278` `Dy` — a fifth `m·2^e` BigInt dyadic; the other four are test-only (`geom-brep/src/exact_dyadic.rs:14–60` near line for line, `geom-core/src/test_support.rs:486`, `topo/src/props.rs:10569`, `topo/src/props/quad_lane.rs:2503`). This is the first shipped one and it lives in a leaf consumer; the shared home would be geom-core. sure.
- S3 `bounds/bvh.rs` — duplicates `crates/bvh` (closed boxes, median split on the longest axis, index tie-break, leaf size 8 against `LEAF = 8` here). Differences: built over a subset, no query site, no NaN poison. `bvh` depends only on geom-core, so a direct edge makes no cycle. likely.
- S4 `solid.rs:567–576` and `solid.rs:914–923` — the turning-order `class` closure written twice, word for word; `wedges`' comparator and `before_in_turn` are one order with two spellings. sure.
- S5 `solid.rs:374–381`, `810–816` — `o2` and the inside/separated tests re-made in `coplanar` and `overlap`; `holds` (710) and the `flat` closure (837–844) are the same containment, one closed and one open. likely.
- S6 `solid.rs:907–910`, `952–957` — `along_diff` and `cross_held` are predicates over `Ring` living in `solid.rs` while `pred.rs` says it holds "the read's predicates". sure.
- S7 `solid.rs:698` — `v.abs() * 1e-6 + 1e-200`, two unexplained constants on which an exact test's candidate set rests; the reason it is safe (the enclosure is 1e-12 relative inside [1e-290, 1e300]) is written nowhere. sure.
- S8 `solid.rs:775` — the search for a point "on no other" triangle looks unnecessary: weakening it to "on this one" changes no verdict in 1,500 fuzzed soups or any row. unsure.
- S9 `solid.rs:758–764`, `630`, `724`, `bounds.rs:200` — `seen.contains`, `tris.contains`, `skip.contains`, `solids.contains`: linear scans inside loops, beside a union-find and a box tree. The class loop is where M2's component cost comes from. likely.
- S10 `solid.rs:1–28` — the module doc is the proof, and it is the only place the invariant "every triangle through a stretch is a contact of every other" is stated; the two `unreachable!`s in `wedges` are that sentence's only enforcement. It reads as an argument the code depends on, not one it carries. unsure.
- S11 `solid.rs:159–165` — `Along::Interior`'s doc names `plane` and `chord`, fields of a tuple that has no names. sure.
- S12 `bounds.rs:219` — `unwrap_or(u32::MAX)` on an impossible overflow; a silent fallback in a fail-loud file. sure.
- S13 `arith.rs:81–82`, `pred.rs:57` — `estimate` documented "for reporting where a failure is" and used to pick candidates. sure.
- S14 `crates/stl/examples/export_acceptance.rs:46–47`, `demos/tour/src/lib.rs:570–571`, `demos/wild/src/main.rs:240–241` — still assert a positive signed volume as the pre-flight before export, now beside the read; the reason given is the retired one. Class: every `signed_volume(..) > 0` used as an orientation check; I would also look in `crates/pncad/tests` and `docs/guide/`. likely.
- S15 `pncad-py/src/tags.rs:25,442`, `py/mesh.rs:198` — "the boundary's own" means the language boundary there, next to the new `boundary_failure_tag` for the mesh's. sure.
- S16 `pncad-py/src/py/mesh.rs:230–236` — `filter_map(position(..))` silently drops a face that has no patch. likely.
- S17 `crates/sweep/tests/snowman.rs:1498` — the row is still named `…encloses_its_volume` and no longer asserts that. sure.
- S18 `a_mesh_that_bounds_no_region_is_not_written.rs:62–82` — `refused_crossing` accepts only winding −1, so both families pin one arm; a regression that reported them as `Side` would read as a failure of the body, not the report. unsure.

**Executed**: the oracle fuzz (27,000 soups × 8 reads; scratch crate at `/tmp/claude-0/s/380505921423/scratchpad/fuzz`, `src/main.rs` the oracle, `src/bin/{probes,perf,tess}.rs`; worth keeping is `main.rs`, about 300 lines, no dependencies beyond mesh/topo/slotmap); 10 mutants against the 18 new rows and 3 of them against the fuzz (tree restored, `git status` clean); 28 hand probes through `read_bounds` and `stl::write_binary`; cost runs; the bored ball, thin ring and a thick bored ball through `tessellate` at 11 δ each against a float winding sampler (agreement everywhere except the two thin-ring slivers, which the cloud confirmed for the read). Check runs and job logs read through the REST API.
**Read only**: `pncad-py` and its stubs (no wheel built; the hosted python suite is green on this head), the existing-row edits, `tessellate.rs`'s `solid` site, the demos. Not run: the full mesh/stl/sweep suites (hosted), a multi-solid body through `tessellate`, the implementer's re-count.
