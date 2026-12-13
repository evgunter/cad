**Fix pass: widths-as-signs (PR 9120), off the adjudicated union of both reviews.** Frozen head `3b6b60477e`. Both reviews are APPROVE-WITH-FIXES with no MAJOR. Below is what is TAKEN, then what is NOT taken and why. Each item names the review finding it comes from as (R1 n) or (R2 n). You are not given the reports; this brief is the whole of what you owe. Standing discipline: `docs/prompts/implementer-discipline.md`. Gates: `scripts/gates/` whole as the `ci.yml` lint job runs it (`GATE_BASE` = main's sha), rustfmt, `cargo clippy --workspace --exclude viewer --all-targets --all-features -- -D warnings`, the doc gate, `work.py lint`, and geom-core's `certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned` with `--run-ignored all --ignore-default-filter`. A red is fixed at its cause, never by raising a pin or a list entry the change does not owe.

## TAKEN

### 1. Each site is one of `[topology.tiers]`' two kinds, and says which (R1 NOTE a; the orchestrator's ruling)

`[topology.tiers]` (ratified 2026-12-06 09:27Z, before my 23:06Z ruling on the leans) gives each reading a certified pair stands on one of two kinds:
- **a sign**, read off its enclosure and held against no band. This is the side of a piece that touches its separator on what is shared, read at its order of contact;
- **a distance**, decided within ε where the proof concedes it beside what the cells share, and **past the band where it stands a piece clear of a separator**.

The cap's base lean, "the base's points on `f`'s face side over the reach", is the position of an edge that does not meet the cap's line, measured in metres along `f`'s unit normal (`lean` already divides by the normal's length). That is a piece standing clear of a separator. By the clause it is a **distance decided past the band**, not a sign. It is not a lever: no rate is multiplied by a length.

Do this:
- **(a)** For every site this unit turned, and for `ray_inside`, the strip end's two far ends and `present_vertex_corner`'s side, decide which kind it is. The test is whether the piece read touches its separator on something shared (a vertex or an edge), so that its side is read at its order of contact, or stands clear of it. Put a table in the PR body: site, piece, separator, what they share (or "clear"), kind.
- **(b)** Where a site is the second kind, read it as a distance past the band at its predicate row, and say so in its doc in one sentence.
- **(c)** If a site fits neither kind cleanly, STOP and report it with the reason. Do not choose.
- **(d)** Re-state the rows the change moves. Each must-refuse leg must be red under `flip`, `zero` (an enclosure holding zero read positive) and `abs` (any decided sign read positive) at the cap and the strip end (R1 MINOR 3). Build these mutants and name the rows that go red.
- **(e)** Re-run the narrow-face population (both scalars, as built, turned and mirrored) and the 534/675-row mutant table on the result.

The two closures in `present_plane` (`positive` at the band, `leans_in` by sign) then carry the two kinds. Each closure's doc names its kind.

### 2. The headline claim (R1 MINOR 1, R2 MINOR 1)

On the base `c5f57c3545` the fillet model's pair `2v1` × `9v1` already certifies, with a receipt identical to the head's. Only the whole body's receipt moves (discharged 505 → 490, certified 57 → 52), and its verdict is the same on both. Re-measure it on the base you end on, then correct the PR body, the unit row and every sentence that says the pair newly certifies or "was refused only by `leaves_line`'s lever". Under that correction, nothing newly certifies in any population.

### 3. Docs that still describe the lever (R1 MINOR 2, R2 MINOR 2, R2's class)

- `PIECES` (`injective.rs` about 2540): "the width two margins are levered at … a longer edge or a different count moves what those two decide".
- `SELF_INTERSECTION_COLUMN` (about 7949), `SELF_INTERSECTION_CORNER_DEPARTS` (about 10294), `SELF_INTERSECTION_MONOTONE` (about 326).
- `docs/predicate-dimension-audit.md`, the rows for these predicates (about 820–832), which still give unit `m` and "Levered at an extent of the engine's own subdivision". A row re-worded because this change moved what it describes lands with the change.
- Sweep every `SELF_INTERSECTION_*` constant whose readers this unit touched, and list what you checked.
- `enclosure_sign_as`'s doc says "a rate's sign" but also reads sides and an eigenvalue: say what it reads.
- Docs in present tense only. Take out the paragraphs that argue against the removed lever ("as before", "no length … is left", "would multiply that sign by a positive length") at about 1513, 11588, 11724, 13606 and 15175–15182.
- Wrap the long comment lines at about 7721 and 10260.
- Separate the two merged comments in `present_vertex_corner` (about 12645).
- A row title says a cell "1e-12 across" where it is ±1e-12 (about 41736).

### 4. The spike rows rest on `in_quadrant`, not on a rounding (R2 MINOR 3, R1 MINOR 5 and style)

The spike rows' `Structural` at `1e-17` rad comes from `in_quadrant` (levered, filed) taking the normals' sum as the ray. There `1 − cos θ` cancels to about `1.5e-8` rad, so `1e-9` reads the same as `1e-17`, and the threshold moves with the reach and with ε. Under `in_quadrant` read by sign, every spike reads `Pair`, and three spike rows go red.
- Re-state the rows' docs to say what they actually rest on, naming the filed `in_quadrant` row.
- Correct the comment that calls the test "the sine's sign" (about 7717).
- Give the `1e-17` a name, or replace it by the threshold it stands for.
- Correct the filed row `a-two-line-corner-is-decided-acute-by-its-far-ends-leans-in-metres-at-the-band`. Its band decides refuse-or-cut for thin spikes, not "between two sound readings". Add the two measurements: the reach scan (rim 1e-2 `Structural` to 1e-7, `Pair` from 3.2e-7; rim 1 from 3.2e-9; rim 1e3 from 3.2e-11) and the `quadrant:sign` mutant's three red rows. Price it honestly: it owes re-stated rows and a population measurement, so not `E`.

### 5. Rows that do not pin what they say

- **The three acute-corner rows** (R2 MINOR 6, R1 style). They are `an_acute_corner_on_a_shared_rim_reads_apart_down_to_the_band`, `an_acute_corners_ray_off_a_shared_vertex_is_read_off_its_edges` and `an_acute_sectors_pieces_are_bounded_by_the_cells_projections`. Their in-band legs accept `Local | Structural` and stay green under `ray:lever` at 1e-6. Pin the reading per θ as their docs say, and show each row red under `ray:lever` at 1e-6.
- **`monotone`** (R1 MINOR 4, R2 MINOR 4). Add a row with sphere cells holding the pole off centre, such as `(0,1e-6)×(pole−3e-6, pole+1e-6)` and `(0,1)×(pole−0.3, pole+0.1)`. The head reads `false` there and the `mid` mutant reads `true`, so the row turns `mid` red. Correct the PR body's reason for that cell, which is "differs at any cell not yet small", not "only at a fold". Add a cell whose least eigenvalue is decided negative, so `abs` goes red (R1).
- **`narrow_faces_rows`** (R2 MINOR 5, R1 NOTE b and style).
  - Its module sentence "No body built here puts the narrow face on the leans' own path" is asserted by nothing. Either assert it or remove it.
  - `half_a_band` is ε/2, inside ε. Name it for what it is.
  - Add in-band narrow bodies (3ε, 0.7Kε; turned and mirrored) pinned at what refuses them. Where that is `Budget { Pairs }`, say so in the row's doc and in the PR body's "a face narrower than the band" section, rather than "refused by a distance".
- After item 1, the cap and strip-end rows' must-refuse legs are red under `zero` and `abs` (R1 MINOR 3).

### 6. Filings and the PR body (R1 MINOR 5, R2 NOTE 7, 9, 10; R1 NOTE d; R1 style)

- `work/embedcorner/a-strips-middle-…`: "measured that no buildable body puts a face narrower than the band on these leans' path". The unit built five candidates; say that.
- The unit row's date of the five-more note: it is headed 2026-11-23, ruled 2026-11-24. Cite it consistently.
- The germ seed line: re-run it, or say it was not re-run.
- The PR body:
  - the mutant row set is 675 rows now, not 534;
  - name the six sweep reds and, for each, the row that holds it;
  - if a red has no row (the reviewers name `a_cone_apex_meets_a_vertex::the_body_two_tipped_cones_share_is_refused_within_a_few_splits` reading `Embedded`, a must-refuse body, on main and head alike), file it under `work/green/` as a main red;
  - item 2 for `present_vertex_corner` names what stands now, not only what the band held;
  - every count and sentence from before the merges is re-checked.
- R1's two `unsure` notes:
  - `leaving` now returns `Leaves::Undecided` on a degenerate scale and `graph_read` goes on to `line_onward`, which can type `Structural` where main returned nothing;
  - a strictly negative enclosure of any size now types `Structural` where main split to depth.

  Say in the body whether either changes a refusal's type or receipt anywhere in your populations.

### 7. One helper (R1 style, R2 style, both `sure`)

Seven older sites in `injective.rs` spell `decide(row, Margin::sign_of(x), Band::enclosure_sign())` by hand beside `enclosure_sign_as`: about 1575, 2150, 12482, 13792, 17520, 18145 and 19212. Route them through the helper, with behaviour unchanged (show it: the row set and the census at the same counts, or say what moved).

### 8. Merge main, then freeze

After 1–7, merge current `origin/main`. It carries:
- EMBEDCORNER PR 9056: the strip middle read again, which reuses `capped`. Item 1 may change what it reads.
- EMBEDSMOOTH PR 8900: second order across a tangent seam.
- PR 8652: the torus carrier.

Read every hunk against main. Then re-run:
- topo whole and sweep's embedding modules (slow set, both scalars, default ε) against that main, plus the tour;
- the narrow-face population;
- the mutant table;
- all gates, including the census.

Push, and report with the PR body's changed sections (the whole body if more than three change). That head is the frozen head for the delta review. corner-order-up (PR 9110) merges it afterwards; don't touch that branch.

## NOT TAKEN

- **A row telling `present_vertex_corner`'s sign from its lever or midpoint** (R2 MINOR 4, R1). Neither reviewer could build one. The PR's argument stands: the cases differ only at an angle where the quadrant is near-degenerate and refused elsewhere. Keep that argument in the body.
- **A row on `leaves_line`'s midpoint and zero mutants through the fillet body** (R1 NOTE e). The pair that tells them apart is `2v1` × `12v1`, the straight-angle pair that corner-order-up certifies. A row pinning it refused would go red when that unit lands. Note it in the body as the pair that would tell them apart once read.
- **Rotation dependence of narrow bodies** (R1 NOTE c): a sliver `1e-2 × 2Kε` and a spike `w = 2Kε` read `Embedded` axis-aligned and `Refused(Budget)` turned, on main and head alike. Not this unit's: file it as a P3 row on this slate, with the measurement.
- **`ray:mid` moving only a refusal's name** (R2): covered by item 5's per-θ pins. If it is not, say so.

Report to the orchestrator (`session_018u3gVFQSECnnYvnvggrF2a`) with `send_message`. Put no trailer on commits.
