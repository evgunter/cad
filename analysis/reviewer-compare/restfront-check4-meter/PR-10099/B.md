# Review of PR 10099 at `954846265e4c40e5057ac805fc3cbc0844043883`

## Verdict: NOT-MERGEABLE-AS-IS

**1 MAJOR, 5 MINOR, 4 NOTE.** The meter's closed form, the bend's bounds and the new run straight across all held under attack. The fault is in what the meter is given for `R`: the older of its two bounds is not a run at the station. The strip this PR exists to refuse is still blessed as a crease once its face is wide anywhere else.

---

## MAJOR

### M1. The first bound on the run is not a bound at a station, so slivers are still blessed as creases
**Where**
- `crates/topo/src/wedge_reach.rs:691-705`: `run`, and `run.max(run_across)` in `run_at`.
- `crates/geom-brep/src/reach.rs:54-56`: "the run from below at every station alike: the farthest a point of each face stands from the edge's carrier, whole".
- `crates/geom-brep/src/parting.rs`, `decide_parting`: tries that bound first and stops if it reads a crease.

**DEMONSTRATED, sure.**

The farthest boundary point from the whole carrier says nothing about how far the face runs at this station. If the face widens at one end, or past the edge's end, every station reads the wide part. `run_across` reads the right width there, and `max` throws it away. The PR's own row "a strip that widens" pins `run_across` at `STRIP`, but the meter never uses that value.

All of these go through public doors at ε 1e-9:

| Body | True parting at the stations | Head | Main |
|---|---|---|---|
| Strip `w`=1e-7 at slope 5e-5, cut full height (control) | 5e-12 | refused | OK |
| Same strip, cut only for z > 0.1, so the face is an L | 5e-12 on 0.1 < z < 1 | **OK, `validate_geometric` Ok** | OK |
| Same L with the neighbour removed for z < 0.1, so the **whole edge** lies beside the strip | 5e-12 at every station | **OK, valid** | OK |
| `w`=5e-5 and 5e-6 at slope 1e-5, both flared forms | 5e-10, 5e-11 | **OK** | OK |
| Arc wall, r = 0.5, 1e-3 off tangent, `w`=2e-7: control / L / past the end | 2e-10 | refused / **OK** / **OK** | OK |

Main blesses these too, so it is no regression. It is the defect the P1 row was filed for, it fails the README's principle, and the brief calls it MAJOR.

**Reproducer** (`ext` = bulge-loop extrude by 1, `sub` = `topo::subtract`, `bk` = brick):
```rust
let wedge = ext(&[(-1.,0.),(0.,0.),(1.,5e-5),(1.,1.),(-1.,1.)], 1.0);
let l  = sub(&wedge, &bk((1e-7,2.),(-1.,2.),(0.1,2.)));   // Ok, valid
let l2 = sub(&l,     &bk((-2.,0.),(-1.,2.),(-1.,0.1)));   // Ok, valid: all of the edge beside the strip
```

**What a fix runs into.** I tried a mutant that reads `run_across` alone:
- It refuses every L form above.
- In the rows I ran it reddens only two: `a_cusp_whose_walls_part_definitely_builds_legal` and `a_wedge_in_band_at_its_vertices_and_past_it_at_its_faces_straddles`.
- It also refuses real slivers near their tips: crescents 11ε, 15ε and 20ε thick, and D-shaft slivers 1.2e-8 and 2e-8 deep. The first station there is in band.

So the old bound is what keeps those tips building. Whether a tip is judged at the station or over the edge has to be settled and written down. The body states the bound as sound and discloses none of this.

---

## MINOR

**m1. `crates/topo/README.md:502-512` still says "*Not yet*: check 4 reads the farther face's run, and the angle alone".** The PR changes no README. This is the governing clause's own status line, and it is now false. The body doesn't mention it. BY INSPECTION, sure.

**m2. The sliver's recourse misleads.** For an exact `f64` sketch (r = 1e-3, 1e-3 rad off tangent) `SliverJoin` prints: "enclosure [4.99e-10, 9.99e-7] cannot be classified … Recourse: subdivide the parameter box for a tighter enclosure, or move the geometry, or … tighten the tolerance below 4.999e-11 m".
- There is no parameter box.
- The two numbers are not an enclosure. One is the parting and the other is `sin θ` times the arm (`parting.rs`, `sliver_at`, through `straddle`).
- The profile gate's message for a neighbouring pose gives the useful advice: construct the tangency with `.fillet(r)`.
- The edge named is right.

DEMONSTRATED, sure.

**m3. The strip through a boolean or split refuses at the finish with an odd story.** `subtract`, `intersect` and `split` say "the Boolean's result is not a finished body" (or the split's equivalent), "its faces are tangent where its description says they cross".
- The kind is `ResultInvalid`. The doc on `BooleanError::LineWedges` calls a definite finding there "otherwise a kernel defect", but these operands are valid and merely thin.
- `refusal()` does return a margin, so the caller gets a usable class.
- `boolean/ops.rs` describes the edge at the farther reach, so the operation itself never sees the sliver.

DEMONSTRATED for the text; likely for the severity.

**m4. Several guards are pinned by no row I ran.** The mutant table is below. The one that matters most is "a tangency is read from above": returning a tangency straight off the lower reading passed everything I ran. That is half of the approved meter. DEMONSTRATED within my filters, likely beyond them.

**m5. Doc text states the old lever as current.** BY INSPECTION, sure.
- `crates/sweep/src/extrude.rs:421-428` and `1012-1030`: "no admitted input is known to reach" `SliverRim`, because the wedge is levered at the faces' extent. This PR's own thin-slab issue file says the extrude refuses `SliverRim`.
- `crates/topo/src/splitting/rules.rs:558-561`: "levered at the faces' extent …, the lever tier 3's check 4 reads it at". Check 4 no longer does.
- `crates/geom-brep/src/edge_wedge.rs:3528`: "D1 meters `sin θ · r(t)`". The rows under it now assert the parting.

---

## NOTE

**n1. Past a radius of curvature, the meter reads up to twice the true parting.** Two equal circles crossing at θ part by at most `rθ`. The meter gives `sin θ·2r` over a chord of `2r`, because the lever has no curvature cap when a run is read.
- `reach.rs`, `run()`, itself says a face leaves the first two orders past its radius, and folds only when no run is read.
- By my arithmetic, crescents 5ε to 10ε thick would read as creases.
- I found no public door that builds one. The profile's `CarrierCirclesIdentity` and `CarrierCirclesInternal` gates refuse them first.
- The PR's spec asks for cases where the formula misses the principle, so I record it.

By arithmetic, sure; reachability unsure.

**n2. Readers at a vertex use the farther face's reach.** `splitting/rules.rs` and `boolean/edge_join.rs` are listed as "moved to the meter", but `decide_parting` drops the run when there is no station. The body says so two paragraphs later. "Moved" is generous. Sure.

**n3. `a_wedge_in_band_at_its_vertices_…_straddles` has largely lost its subject.** It now asserts the predicate `contact_crossing`, not the straddle of the reach's two bounds it was written for. Its name and its doc still claim the old subject. Likely.

**n4. `run_across` is safe but often short.** In the fuzz below, 174 of 8,505 readings were under half the true crossing. Sure.

---

## The claims

1. **Closed form: holds.** I fuzzed 200,000 cases at `f64` and `Interval`, with widths up to ±90% and zeros in sine, bend and run. There were no violations. `None` came back 958 times, only at `0/0`. Infinite and poisoned inputs I checked by reading.
2. **Bend's bounds: hold.** I fuzzed 200,000 pairs, θ in [0, 90°], in either face's frame. None were broken. The sign at exactly 90° is harmless. I did not test the per-surface curvatures (`sharpest_bend`, charts) numerically.
3. **Run from below: false for bound 1 (M1), holds for bound 2.** I ran 8,505 stations on 600 random boundaries at both scalars: star polygons, arc-chord-corner loops, thin ellipses, holes. The worst ratio to the sampled truth was 1.00000005. I tested seams, poles and even-use edges by reading only.
4. **Doors against tier 3:** no untyped refusal, and no tangency certified over a crease. See m3 for the story told.
5. **The old-lever readers:** I read them and built no body that exploits one. The PR files the contact reader's crossing itself.
6. **Losses: none beyond the body's.** I ran 300 poses on head and main: near-tangent joints, shallow walls, plates, pins, D-shafts, ball caps, fillets and chamfers from 0.1 down to 3e-8, shells, partial revolves, tilted splits, cone with ball, bores. Every pose main finishes and head refuses parts by 5e-10 or less by my arithmetic. Spline walls and lofts were not in the set.
7. **Repinned rows:** by hand I checked the dome, the lune `δ²/2`, the kinked junction's δ, the villarceau spacing, the sphere caps, the seam census `ψ/64`, the hairline ring and the dimple. The numbers agree with the table. n3 is the one row whose subject is lost.
8. **Refusals:** the edge named is right in each case I looked at; see m2 and m3. I did not re-run at the offered tolerances.
9. **Mutants:** 18 applied to the meter, bounds, run and reach.

| Killed | Survived what I ran |
|---|---|
| `\|k₁−k₂\|` alone from above; `k₁+k₂` alone; `\|k₁−k₂\|` alone from below; zero from below | tangency accepted off the lower reading |
| no bend; the lesser-of-two form; the ½ dropped from the closed form | fallback to the greatest curvature for a wide bend |
| second normal's sign ignored | sine met with the cosine's |
| `sliver_at` always passes | wrapped window pieces dropped |
| `run_at` ignored | plane-clearance pad set to 0 |
| every piece counted as a crossing | `one_conic` off |
| a conic's second meeting ignored | "no crossing found means zero" removed |
| window ×8 | even-use edges kept in the boundary |
| old bound dropped | `section_above`'s `2r + D` arm dropped |
| farther face for narrower; no bound from above; the run not attached at all | |

That is 17 killed and 9 survived: 26 in all, not 18; I miscounted in the line above.

The rows I ran:
- `geom-brep` lib: `parting`, `dihedral`, `edge_wedge`, `certify`, `reach`, `contact`, for the meter's mutants.
- `topo` lib: `section_run`, `wedge_reach`, `edge_wedge`, `tier3_tests`, `splitting::finish`, `boxes`.
- `sweep`: `a_crease_parts`, `a_shallow_dome`, `a_tangent_joint_on`, `bool5r`, `shell_curved`, `a_boxed_motion`.

The `topo` and `sweep` rows ran for the survivors above and for the run and reach mutants. A wider `sweep` pass timed out with no result, so a survivor may be killed elsewhere.

---

## Spec deviations

- **Reported:** `R` from above falls back to the session box; vertex readers stay on the reach; `describe_edges` is levered at the extent; five readers left behind; losses to loose readings.
- **Not reported:** M1, that `R` from below is not a per-station run; the README's "Not yet" left standing (m1).

## Scores

- **Idiom and structure: 3.** One home for the meter, but `ReachBounds` now carries two notions of reach and four ways to answer "from above".
- **Test quality: 3.** The meter's own rows are sharp. No row has a face wide in one place and thin in another through the whole meter, and nine guards are unpinned in what I ran.
- **Doc and comment honesty: 3.** The body is unusually candid about losses. The bound at fault is asserted as proven, and four stale passages remain.

## Style

I exercised Q1 to Q8. The two that matter most are marked **★**.

- **★ Two bounds under one name.** `reach.rs:54-56`, `wedge_reach.rs:12-26`, `section_run.rs:1-6`. "Run from the edge" means the distance from the whole carrier, and also the section at a station. `section_run.rs` even says the first tells "only the edge's far neighbourhood", yet it is used as a floor. This is probably a class: `keep_edge_run` keeps the same quantity for the embedding question. (Q1, Q5; sure)
- **★ Invariants argued in prose, with no row that fails.** `section_run.rs`: the wrapped-window comment, "a run no crossing ends is a reading that missed one", and the even-use rule. Each has a paragraph, and each mutant survived what I ran. (Q2, Q3; sure)
- **Magic switches for wide boxes.** `hi > 2.0 * most` (`parting.rs`, `AcrossBend::along`), `hi > 2.0` (`sine`), `hi > 2.0 * lo` (`extent.rs`, `Locus::distance_below`). It is one idea, "too wide to trust, use the coarse bound", written three times with an unexplained 2. (Q1, Q7; likely)
- **Hand-managed logs.** `decide_parting` and `at_run` interleave `detached`, `splice` and `splice_superseded` over five exits. I could not easily convince myself that each path logs once. A ladder helper exists (`climb`). (Q7; unsure)
- **`station: Option<&Station>` silently changes the lever.** Passing `None` swaps the narrower run for the farther reach, so `classify_dihedral` and `classify_dihedral_across` answer a different question from the walk, with nothing in the return type to show it. (Q7; likely)
- **`OWN_DOUBLINGS`, `OWN_CUTS` and `OWN_REST`** have no stated reason for 12, 4 and 32. (Q2; likely)
- **Weakened assertion.** `splitting/finish.rs`, `a_refused_pairing_ends_as_the_pairing_decision`, now accepts a refusal at any other edge, and at the bend for `K = 10`, where it used to require success. The follow-up is filed; the row's title still promises "a tolerance that decides it". (Q3, Q6; likely)
- **`narrow()` in `bisector_nodes.rs`** returns `true` for any `SliverDihedral` or `NotTransverse`, whatever the edge or margin, so it no longer tests the lune's width. (Q3; likely)
- **Rewrapping leftovers.** Over-long comment lines at `parting.rs:158` and `186-187`, `reach.rs:62`, `dihedral.rs` near 70, and a doubled blank line after the front matter of each new work file. (Q8; sure)

## Not checked

- ε 1e-6 and 1e-12, and M1 at `Interval`.
- Slow sets, `step-import`, other crates, clippy and the gates.
- `near_run_bodies`, `tongue_rows` and the two censuses timed out here.

