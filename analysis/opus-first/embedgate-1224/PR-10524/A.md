**Review report, PR 10524**

**APPROVE-WITH-FIXES.** I found no refusal of either parent that the merge drops, and no certificate that rests on the other side's premises unsoundly. The worst fault is a refusal that hides its cap.

"Run" means a topo lib build at default ε, with 13 runtime mutants over chosen rows. Lines are at the frozen head unless noted.

## Findings

**1. MINOR, sure, run. Past the depth floor, a refusal does not name the decision budget that stopped it.** `clearance.rs:3690` and `:3964`.
- `Taken::Past(floor) => floor`, and `floor_refusal.take()` in `keep_below`, overwrite `CellBudget::Decisions`, the gate's cap.
- I asked `near_run_bodies`' 300ε corner at falling `max_decisions`:
  - 10,398 refuses `Budget{Decisions}`.
  - 10,572 refuses `Uncertified{Departure}` at the vertex.
  - 12,072 gives `Embedded`.
- So the cap is what ran out, more work answers, and the refusal names neither. DESIGN, "Every traversal is bounded", says "The refusal names the cap".
- `floor_refusal` also outlives its pair. A pair cut past the floor and then certified can name the refusal of a different, later pair (inspection).
- Main does the same with the pair budget and pins it (`rows.rs:603`). The merge extends it to the gate's cap. The PR body discloses this, but not its conflict with the clause.
- No row I ran covers it. Naming the decision budget instead, or not counting it past the floor, leaves the 22 floor and budget rows I ran green.

**2. MINOR, sure, inspection. A premise of `closed_line_at` is now false, and nothing guards it.** `injective.rs:10998`.
- Main's text says the rim's "ends are one vertex, so their longitudes are whole turns apart".
- On the gate, `closed()` is also true of an open edge whose two ends a record ties (`Rim::tied_ends`, `:980`). Three other readers ask `closed && !tied_ends`; this one does not.
- I believe it stays sound (likely). Each wall's start is held within the band of `V`, so the gap falls in the concession already made.
- It needs the guard, or the argument and a row.

**3. MINOR, sure, inspection. Coverage was dropped.** `sweep/tests/face_face_touch.rs:1447`.
- Main asserted that the census finds exactly one `FaceFaceTangent` on the bridged rod at three poses. The merge drops this.
- The fourth instance is in `a_bridged_rods_…`. It comes after `bridged_rod(…, true)`, in a row the PR body lists as red.
- So neither assertion of that same-solid finding runs in this file today.
- The row's comment explains it. The PR body does not say an assertion was lost.

**4. MINOR, sure. A stray generated file.** `533304f3231` adds `analysis/oneround/line-foot/battery/Cargo.lock` (281 lines). It has nothing to do with that commit's row, and the PR body does not mention it.

**5. NOTE, sure on the code, unsure it is reachable. `Coincidences::holds` means more than its reader assumes.** `rest_facts.rs:700`.
- On the gate it held only pairs that tier 3 met at a vertex. Main's loop arm now hands on `EdgeEdgeOverlap` for runs anywhere on a loop (`validate.rs:11247`), before `edge_in_corner` reads it.
- Two arcs of one circle that leave a vertex opposite ways and overlap on the far side would read `Settled`. `EdgeAlongFaceUnread` would then go unsaid.
- The embedding question still runs, so I see a lost or renamed tier 3 finding, not a false pass.

**6. NOTE, sure, inspection. `leaves_rim` gained a caller contract that moved.** `:11057`, `:16323`.
- Main's `bends_onto_face` refused any rate with a decided sign. The gate's reads the rate by size.
- `leaves_rim` therefore now admits a tied wall whose rate is decided off the face, where the dip is within ε. That matches its stated concession, and `leaves_line` can only refuse more.
- The PR body's table does not list this change.

**7. NOTE, likely, inspection. A sphere's straight corner is not asked for a decided lean.** `:19471`.
- The argument written on `Leaning` ("none holds the face") does not depend on the chart.
- A sphere's straight corner decided `Convex` by a rounding would split to the floor, and now up to 2,048 times past it, before it refuses.

**8. NOTE, sure.** The comment at `:14030` still says the line-and-curve quadrant is read on "a plane, a cylinder or a sphere". A cone and a torus are read now.

## The rulings

1. **One list.** All five handed-on kinds arrive, and `states` has an arm for each. Backing every edge–face pair leaves the 59 corner, loop and pinch rows green; the pins are in `tier3_tests.rs` and `step-import`, which I did not run.
2. **Order of refusals.** Nothing is refused by neither. The embedding question still runs after tier 3.
3. **Two corner readings.** Their disagreement cannot certify by itself. `corner_holds_side` only keeps a bend fact, hands on a touch or refuses. The filed table matches the code. The slit's end, the flip and `holds` are each guarded (run).
4. **`leaving_inside`.** It matches the gate's old reading term by term. The new row goes red when the reversed half runs over the whole edge (run).
5. **One match on the carrier.** Each arm keeps its parent's tests. Loosening `Leaning`, or giving the sphere either other arm, turns a row red (run).
6. **Floor and budgets.** See finding 1. A kept cell is keyed by rectangle, near edges and near vertices, within one window and band. `present` reads no depth, so the floor cannot make one answer for another cell. `geometric_but_self_near_and` keeps the "never embedded" check in its row helpers.
7. **`leaves_rim` and `horn_beside`.** The release build is safe: `closed_line_at` returns `None` off a cylinder and is the only way in, and `horn_beside` returns off a plane. Dropping the tie turns two rows red (run).
8. **The tip on the slab.** The refusal is right. I tried the record on all 11 faces: it finishes on the slab's top, is `Incident` on two, and is stale on the other eight, as the issue says (run).
9. **The hair.** The refusal is right, since 8.3ε is inside the band. The row still reads the volume of both bodies.

**10 to 13.** I compared every Rust function that both parents changed, or that the merge settled its own way, against both parents by script, and read the production ones. `k_stats` to `scope` and `.key()` to `.erased()` are mechanical where I looked, and `replay_or_derive` moved unchanged. `demos/tour/tests/rim_tangent_loft.rs` is a hand change missing from the dispatch list; its new budget has the same value (65,536).

## Ratings

- **Idiom and structure: 4.** `LineCorner::on` and `kept_pair` each give one home to what was two spellings. `floor_refusal` is state that outlives its pair.
- **Test quality: 4.** Nine of the 13 mutants went red in the rows I ran. The decision cap past the floor has no row there.
- **Honesty of docs and comments: 4.** Deviations are mostly disclosed and filed. Findings 2, 3 and 8 are the exceptions.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7.

- **Q1, likely.** `TieReads` now has `ray_pair`, `sides_pair` and `kept_pair` under two corner readings. The filed row covers the top level only.
- **Q4, sure, matters most.** Findings 2, 5 and 6 are one class: a helper whose name stayed while its meaning widened (`closed`, `holds`, `bends_onto_face`). I would look next at main's new uses of `ends`, and of `vertices` as class names, in `past_line` and `hulls_of`.
- **Q6, sure.** The dropped pose assertion says "Once it builds" and cites a row about the link, not about restoring the assertion.
- **Q7, unsure.** `InCorner::Settled` stands for four different causes, and its one caller treats them all as "outside".

## Not checked

- Any ε but the default; any run of `sweep`, `editor-core`, `step-import` or topo's integration tests.
- `past_line` against tied vertex classes, beyond a read of its call site.
- The PR body's timings, its red and green lists, and its "48 PRs unchanged" count.
- The gate scripts, clippy and rustdoc.
