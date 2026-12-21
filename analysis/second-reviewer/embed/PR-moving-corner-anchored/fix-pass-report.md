MOVING-CORNER-2 FIX PASS 3c27c4b997

Branch `embed/moving-corner-anchored`: 29f5b00cba → 617ef61e1e (origin/main merged) → 79ab8ad23a (code + rows) → 3c27c4b997 (docs + filings). Merge-only. No PR opened. Commits carry no trailer and name no model. The PR body is not edited; the claims below that it states (AnchorRefused, "two residuals", "no f64 verdict can move", `charge`, the mutant table, 14 rows) need re-wording by whoever owns the body.

## Items

1. **Production chain pinned.** Four new rows in `corner_on_its_edge_rows.rs`:
   - `a_slot_whose_floor_moves_is_embedded_in_pose_0` / `_1`: a body row. The slotted plate (PR 9639's reviewer's), floor t∈[0.999,1.001] at Sym<Interval>, goes through real `geometric` → `embedded` and asserts `Embedded`. A trace showed it reaches all three arms: Through/Through, At/At, and the composed At/Through with real Identity pins and held residuals. So a body row reaches the composed read inside the cost bar, and the "if none can" branch (commit the harness) did not trigger.
   - `a_corner_spelled_from_an_edge_carries_its_certificates_pin_at_that_vertex`: a unit cube at Interval with its origin vertex stored 0.6ε off its edges' ends. It runs real tier 3 → `Certificate::ends` → `validate::end_pins` → `Tier3Facts` → `Side::windows_of` → `Facts::of` → `Facts::pin` → `present_plane`/`two_edges`. It asserts:
     - each edge's pin at the vertex reads 0.6ε and its far pin reads ~0;
     - the corner piece spelled from each edge carries (vertex, that pin).
     - This needed a test-only accessor, `Windows::boundaries` (`#[cfg(test)]`, clearance.rs).
   - `the_vertex_plane_reads_a_corner_at_the_stored_vertex_by_check_threes_verdict`: R1's probe_e shape, the floor vs a face sharing vertex 1 alone, run through present_plane → planes_through → sign_on.
     - At/At is read in parts and signed.
     - With the stored vertex lifted 10ε, real check 3 refuses it: on_plane is false, it is not read in parts and not signed. This is the must-refuse guard for R10.
   - All six item-1 mutants are now red (table below). Measuring harness: see item 6.
2. **Sliver count.** One full statement, in the module doc "The sliver past a corner's unspelled rim", counted by spelling:
   - from one edge's end, r ≤ pin1+pin2, so three residuals;
   - at the stored vertex, two (one pin per rim);
   - on the e1 fallback, r is not bounded by tier 3.
   `two_edges`' comment and the three hold claims now point to it. The sliver work row says the same.
3. **Module doc.**
   - The ε-slab sentence now says the sliver is its one exception.
   - S11 (the quadrant can drop face points when the other rim is near π/2) is stated beside the sliver.
   - S10: line ~82's summary names the sliver, within the edge's miss of the rim.
4. **Band.**
   - `DecidedBy::Band`'s doc says a check 5 pass bounds the residual by band.zero plus the rounding `charged_distance` discounted, the same concession the one-fact read makes.
   - `Recorded::count`'s doc says an end pin's pass has no discount.
   - The code is unchanged.
5. **Records closed by type.**
   - `crossed<U: Certifies>`.
   - `Recorded::of` panics via `unreachable!` (D9's sanctioned form) on a non-Zero decision, naming the misuse.
   - S6: `Origin.pin` is now `(VertexKey, Recorded)`, and the composed arm reads only when the pin's vertex equals the At vertex.
6. **Filings.**
   - Round-hole P1 row: new dated section.
     - Asks 11 and 17 `Embedded` (0.16 s, 468/472 splits). Asks 13 and 19 not measured, nor 5/7/8/10/14/16.
     - The harness was not committed. The nearest re-runnable one is `embed/moving-corner-scope-measure`@c0ecaaeb46 `moving-corner-measure/round-hole/`, against an earlier head.
     - Nothing in the suite re-takes the round-hole numbers. The slot rows take the same reads.
   - Closed box-body row: a dated section saying part 2 certifies 11/17; `corner_on_its_edge` renamed to `corner_on_its_anchor`.
   - shown-to-cross row: name fixed, plus a dated note that the slot body row exists.
7. **f64 claim.** The round-hole row says it is not by construction (the spelling moves o and both chords; the one-fact read now covers At and e2). It says the claim held over the rows measured, and names R1's three f64 body rows and R2's six f64 and four Interval rows. No code doc carried the claim.
8. **floor().** Its doc and the naming row now say the pins are stated by hand, in a state tier 3 does not reach, so the row tests the shared spelling's naming alone. The production pins are read by the cube row (item 1).
9. **Dead refusal removed.** Gone: `AnchorRefused`, `Parts`, the `Result`, `.ok()?`, the rounding guard, the "refused … never read by value" sentence, and the turning-frame row's defence of it. `corner_on_its_anchor` now returns `bool`. Its frame-part doc keeps why the part is zero at an enclosure scalar. I found no buildable non-rotation frame at Interval.
10. **One spelling per incidence read** (pcurve_cache.rs):
    - `incidence_read_at` is `incidence_at`'s one body. It returns (distance, Decided) or the margin.
    - `incident_read` is `incident_as`'s one body: Some((d, Decided)) only on the line arm, None on shown, skip_incidence, spline, cone and others. `incident_as` is its verdict.
    - `point_read` is `point_incident`'s body.
    - `line_recorded`, `point_recorded` and `incidence_recorded_at` are deleted.
    - The `ran: &mut bool` side channel is gone. Each held read runs the one generic read once, then mints the record through a single certify half, `Mint<T>(Option<(T, Decided)>)`. A dual reads the same verdict and holds none.
    - `validate::end_pins`' `Pins` half stays: it has no side channel.
    - `end_residual` now goes through `residual_verdict`, which returns the Decided; `decide_residual` maps it to ().
    - Sweep: `rg 'fn .*_(recorded|held)\b|ran: &' crates/geom-brep crates/topo` finds only the two pub `*_held` doors. Blind spot: a twin under another name. Second pass, `rg 'Recorded::of\('`: only `end_residual` and `Mint::run`.
11. **Docs.**
    - `keep_first` and `keep_once` docs split.
    - `sign_on`'s doc and its Point-arm comment describe the vertex anchor and the composed sum. "Three parts" is gone from the code and the rows.
    - Rows header and naming row updated; the work rows' `corner_on_its_edge` names fixed.
    - "Check 3": tier 3's vertex-on-plane check keeps the name. The certificate's end pinning is named "the certificate's endpoint pinning" in certify.rs (`ends` field and accessor), `Origin`'s doc, rest_facts and `corner_on_its_anchor`. DESIGN's "check 3 for the vertex" is tier 3's and stays.
    - Spelling condition parenthesised.
    - `Recorded::charge` renamed `count`.
    - DESIGN: "as before" dropped, and it now says the first edge read wins where both are shared. That sentence came from this PR's own 024d4447b4, not from Ev.

Argued down, not done. I also kept the unused `value` payload for Identity and Band.

## Mutants
Env switches on a scratch build, all reverted. "Unit set" is the 18 rows in the rows file plus the thin-face and straight-corner rows. R6–R11 were also run over the whole topo lib fast set (4400), and only the rows listed went red. The slot rows go red after 27–34 s with a verdict other than Embedded.
- R1 value_mid: kinds row
- R2 band_esc: kinds row
- R3 identity_any: check_five, cube-pin row
- R4 unpinned: thin-face, straight-corner
- R5 / sum_nearest: SURVIVES (argued down, equivalent)
- R6 no end pins kept: cube-pin, slot 0, slot 1
- R7 = R2's pin_swap: cube-pin
- R8 Facts::of drops pins: cube-pin, slot 0, slot 1
- R9 Certificate.ends swapped: cube-pin
- R10 ignore check 3 at At: check-3 row
- R11 vertex arm → Linear: check-3 row, slot 0, slot 1
- A1 band0: kinds row
- A2 identity_value: kinds row
- A3 composed_off: composed row, kinds row, slot 0/1
- A4 frame over family: turning-frame, short-normal, slot 0/1
- A5 e1_always: naming, reached, cube-pin, check-3 row
- R2's sum_lo (folded inward): kinds row
- OFF (anchored read off): 10 rows, including slot 0/1

## Ran
All at the gate profile, local, ε 1e-9. No hosted CI: there is no PR.
- `cargo fmt --check`: ok.
- clippy `-D warnings --all-features --all-targets` for geom-brep, topo and sweep: clean.
- `scripts/run-gates.sh`: rc 0.
- rustdoc (`-D warnings -A rustdoc::private_intra_doc_links`, `--document-private-items --all-features`) for topo and geom-brep: clean.
- `work.py lint`: ok.
- topo lib fast set: 4400/4400 (16 s).
- geom-brep fast set: 3190/3190, run because item 10 changed incidence.
- Sweep rows: `a_box_family_holds_at_sym_interval`, `a_flush_union…`, `a_slab_whose_depth…`, `a_cone_top…` (11.3 s), `a_notched_rod…` (14.3 s): 5/5.

Times, each row alone with -j1, three runs:
- slot pose 0: 0.17–0.20 s
- slot pose 1: 0.16–0.19 s
- cube-pin row: 0.017 s
- check-3 row: 0.010 s
- `a_straight_corner_sharing_one_edge_is_parted_in_every_pose`: 0.057–0.059 s (the reviewers saw 0.20–0.22 s)
- every other row in the file: ≤ 0.011 s.
The slot rows are under the 0.25 s bar but within 0.05–0.09 s of it. Hosted scaling could move them; if the gate reads one over, it goes in the `ci` filter.

Not done: the notch (sweep) and round-hole (editor-core) asks as committed rows, since their harnesses are uncommitted and the slot covers the chain. Filed rows: none new; three existing embed rows edited.
