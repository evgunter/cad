# Review A: lens-second-order (PR 8188, frozen head `774bcff4b`)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR found. Two MINORs: in both, a guard's disclosure names more than its mutant pins.
- Probes are on `embedcorner/review-lens-second-order-a`: `TMP_MUT` takes a comma list, and there are 3 extra mutants, 3 spelling ablations and the body probe `probe_lens_tilts`.
- Diffed with `git diff e2c120fcd...774bcff4b`. The dev profile was used throughout.

## Claims

**1. Taylor at each end: HOLDS** (by inspection and by mutant).
- `H″ = n̂·C″` with `n` = `S_v`, a constant on a cylinder (`rect_jet`). On a plane it is `left_turn(a)`, which is square to `E`. That is the brief's formula with `g` constant.
- It is enclosed over each run (`lens_runs`), never the hull. `lhull` reds the body row.
- The sign is decided toward the face (`lsign`), at `end.arm`.
- The concession: with `|H′| ≤ ε/L` at the arm and `κL²/2 > Kε`, the worst dip is `−H′²/(2κ) ≥ −ε/(4K)`. That holds whatever the run's length, as the module states.
- The arm *selection* is unpinned. See MINOR-1.

**2. The middle: HOLDS** (by inspection; `lmiddle`/`lhull` rows).
- Every piece of `O` in `R`, on every copy, lies in a run from one end. `H″ > 0` holds over each run, from `H ≈ 0` and `H′ ≥ ≈0`.
- So an S-shaped `O` cannot certify. Its crossing point is on `E`, so it is in `R` and in a run, and `H″` must change sign there.
- The same holds for an interior gap closing to within the band: `H` convex from 0 cannot return.
- A closed `O` (`End::of` gives `Start` for both legs) makes the runs overlap, so it refuses. `corner_of` refuses closed walls anyway (`injective.rs:7826`).

**3. Pitfall 2: HOLDS.**
- Each run starts at its own end. Runs that overlap refuse (`runs > 1`). A gap piece must miss `R`.
- The witness's two vertex keys at one point (`5v3`, `6v3`) are the zero-apart case. It is read with two ties, one per key.

**4. Pitfall 5, direction from the fact: HOLDS.**
- `probe_lens_tilts` covers both normals (which swaps which half holds the lens) × 4 poses, including the mirror. The lens half is `Embedded` in all 8 at t=0.2, az ∈ {0.3, 2.0}.
- No `Crosses` appeared anywhere in the probe: 64 asks, every half a valid split.
- Ends that part opposite ways refuse (`a_lens_whose_second_end_bends_off_the_face_is_not_parted`).
- My `lorder` mutant drops the tie's edge-order sign on `past`. It reds the body row, so that part of "from the fact" is pinned.

**5. Near misses: HOLDS at unit level. Body level is UNSURE: no invalid lens body was built.**
- The unit rows bracket the escalation at ±1%.
- At the body level I narrowed the curvature gap by tilt: t = 0.2, 0.02, 1e-3.
  - At t=0.02 the lens half is `Embedded` as built and 100 out, and refused (typed `Edge Departure`) when turned and mirrored. See NOTE-1.
  - At t=1e-3 the split itself refuses (`SliverSector`, pre-existing).
- A split cannot make a crossing body, so "a true crossing never certifies" rests on the unit rows alone.

**6. Guards and mutants: HOLDS, with MINOR-1 and MINOR-2.**
- Each of the lane's 11 mutants reds its stated row on the frozen head (re-run).
- **Unit pairs:** all 91 pairs of 14 mutants were run. A pair's red set differs from the union of its singles only where `ltoward` is in the pair. `ltoward` makes the controls refuse, so it masks `loneend`, `lsign`, `lslope` and `lnofact`.
  - So no guard covers another, and the lane's "no pair cover" claim is true.
- **Body pairs:** `lhull` paired with `lsign`, `loneend` and `lmiddle` still reds.
  - `lorder,lnofact` is green. That is expected: `lnofact` removes the check that `lorder` acts through, and `lnofact` reds its own row.
- **Ablations** (`noline`, `nograph`, `nochord`): each reds `a_solid_holding_a_tied_vertex_is_read_at_second_order`. All three spellings are load-bearing, which confirms the lane's three-shape trace.
- No subsumption is disclosed beside a guard, so there was none to falsify.

**7. Composition: HOLDS** (by inspection).
- The reading is a presentation, not a separator (judgment (a)). That is sound: each spelling carries `present_corner`'s region argument, which I checked per spelling.
- `departure`, `Facts` and the composed exit are untouched by the diff, so 8142's MINOR-1 disclosure stays true.
- "No other corner reading changes" holds for every path gated on `Corner::lens`. The one ungated addition is `chord_on` at `injective.rs:9290`, which runs on every plane line corner. It returns `Some` only in the lens configuration, and the PR's Territory section discloses it.

**8. Nothing certifies that should not: HOLDS** (from the lane's census files, re-tallied).
- The `Crosses` lines are byte-identical before and after (97).
- The only moves are on the four lens rows: +32, +4, +5, +5 = 46, all refused → `Embedded`.
- Caveat: both censuses ran on the arm head `143cc0d38`, not the frozen head. On the frozen head locally, the witness rows pass: tied-vertex module 14.5 s; the two split rows 3.8 s without the door.

**9. CI: HOLDS.** Run 47306686879 (head `774bcff4b`): kernel's only red is `a_cones_circle_legs_read_no_chart_frame_at_the_escalation`, at all three ε. App and corrupt-input are green.

## Findings

**MINOR-1 (DEMONSTRATED): the "lever is the tie's arm" guard is pinned only in the pure core.**
- Where the arm is chosen, `arm: tie.arm` (`injective.rs:10387`), the mutant `lcellarm` uses `Lever::session_box()` instead, and every row stays green: unit rows, body rows and the witnesses.
- `lvertex` drops `on_vertex` at both ends (`:10359`), which is Taylor's `H(t_W)≈0` premise. It is green on every row too.
- The pitfall-1 mutant the brief asks for, "lever at another arm", has no red row.

**MINOR-2 (DEMONSTRATED): the PR body's mutant table names `llever` (bend ×10¹²) as the test of "the lever is the tie's arm".**
- Its row `a_lens_bend_is_read_by_its_sagitta_at_the_ties_arm` passes the arm in as a parameter. It pins the sagitta threshold, not the arm's origin.
- That is the "wrongly disclosed guard" shape the brief warns of. The disclosure should name what the row pins.

**NOTE-1 (DEMONSTRATED, completeness only):** at tilt 0.02 the lens half certifies in 2 of 4 poses (as built and 100 out, not turned or mirrored), in both azimuths and both normals.
- The refusals are typed and walk about 400 discharges.
- Before this PR all four poses refused, so this is not a regression. A row would pin the band edge.

**NOTE-2 (unsure):** the chord concession states the face strip *below* `y = 0` that goes unread.
- `W` above the line within the band also puts a non-face sliver inside the presented `R`.
- That costs certificates, not soundness, but the concession states only one direction (`injective.rs:129–136`).

**NOTE-3:** the census ran on `143cc0d38`, before main's merge. The PR body says so. A re-run on the frozen head was not done, here or by the lane.

## Style
Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Q4: grep over `corner_of`'s callers only. Q8: **not exercised**. `injective.rs` is 40k lines, and I read only the lens-touched regions.

- **S1 (`injective.rs:10499` vs `:10625`), likely:** `lens_runs` is a second "run of consecutive pieces from the vertex meeting `R`, every other piece on every copy missing it" beside `walk_from_vertex`. It has the same `pieces_of` / `reach_of` / `copies` skeleton, two ends instead of one, and no halving. No prose admits the parallel. Look also at `leaves_curve`'s walk for a third.
- **S2 (`:10301` vs `:1832`), sure:** `HORN_PIECES = 64` restates `PIECES = 64`. `PIECES`'s doc says the count is levered, so changing it moves what margins decide. `HORN_PIECES` inherits the same hazard: its runs are whole 1/64ths of a turn, never halved. Nothing ties the two constants or says why they are separate.
- **S3 (`:7808`), likely:** `corner_of`'s doc still says "A lens is read at one end like any corner, and its other end is refused by every reading", one sentence after it now reads a lens at both ends. That sentence is about the one-end-in-cell case, but nothing says so.
- **S4 (`:10336`), unsure:** `lens_leaves` takes 8 arguments under `too_many_arguments`. It packs `lines: [EdgeKey; 2]`, whose two entries are equal in two of its three callers, and `ends` as parallel arrays. A small struct per end, like `LensEnd`, would read better.
- **S5 (`mod lens_reading_rows`), likely (Q3):** every soundness row calls `lens_parts` or `lens_runs` directly. The choices made in `lens_leaves` (the arm, the vertex check, the tie lookup, the order sign) are reachable only through the body row, which is valid and can red only on completeness. This is the same class as 8142's P2 `an-e7-guard-whose-negatives-tier-3-refuses-first-is-pinned-by-no-body`. Sweep `tied_apart`'s arm selection for the same gap.
- **S6 (`:9290`), unsure (Q7):** `chord_on` runs before `corner_reach` on every plane line corner, not behind `Corner::lens`. The lens is then detected twice by different tests (`corner_of`'s `at.contains` on a cylinder, `chord_on`'s far-end geometry on a plane).

## Addendum: the head moved to `a72eb41e1` (main merged)
- `git diff 774bcff4b a72eb41e1 -- crates/topo/src/injective.rs` is empty.
- Every other changed file equals main's `fef1dd75` version. The exception is `.config/nextest.toml`, whose only difference from main is this PR's own slow-set comment.
- Run 47310595387 on `a72eb41e1`: kernel's only red is the cone-legs row at all three ε. App, corrupt-input, lint and the meter are green. Claim 9 HOLDS on the new head too.
