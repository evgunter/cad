REVIEWER lane, PR 8331 @ c02b6b71e7 — MAJOR 1 (DEMONSTRATED), sent as soon as shown. Review continues.

**MAJOR 1 — `schedule::MAX_PIECE_ASKS` exhausts on the unit's own pose (the tilted pair) at fine δ; the exhausted schedule is depth-first-left, so the rest of the edge keeps a near-uniform count: millions of chords on one edge (a practical hang in the face's CDT), or `ResolutionOverflow`.** Falsifies claim 6 and three PR sentences: "no pose reaches" exhaustion; "the most any re-taken pose asked was 1,615"; "on exhaustion … never a refusal". With `MAX_SPHERE_EDGE_CHORDS` retired nothing but `MAX_COUNT` (2²⁴) stands between such an edge and the CDT.

Where: `crates/mesh/src/schedule.rs` `best` (prune test `p.count <= max(2, ⌈9/8·floor⌉)`; `*budget < 2` → leaf) and `MAX_PIECE_ASKS`; `chords.rs` `Side::over` (floor = chart displacement).

Why (measured, not a story I am asking you to enshrine): on the tilted pair's near-pole circle the leaf ratio count/floor stays far above 9/8 (worst leaf ratio 20–800 in the runs below), so the 9/8 prune never fires near the approach and every piece is cut until it asks ≤ 2. The number of asks therefore grows with the chord total (≈ 2.4 asks per final chord... 3,751 asks for 3,088 chords), i.e. with 1/√δ, and passes 4,096 around a 3–4 thousand-chord edge. `best` recurses left half first, so on exhaustion everything right of where the budget ran out is one or two huge leaves at the uniform rate.

Raw lines (head tree, release, my rebuild of `Schedule::of`'s ask closure around `schedule::least_partition`, cap = MAX_PIECE_ASKS vs cap = 2²⁰; "whole" = the uniform count; "left" = budget left):
```
tilted d=1e-4 δ=1e-4: whole 2265711 | cap 4096 left 345 total 3088 pieces 256            (3,751 asks: not 1,615)
tilted d=1e-5 δ=1e-4: whole 22658538 | cap 4096 left 1 total 25449 pieces 272 biggest-piece 22128
tilted d=1e-5 δ=1e-4:                 | cap 1048576 left 1043857 total 3828 pieces 312 biggest-piece 44   search 0.043s
tilted d=1e-6 δ=1e-4: whole 226619762 | cap 4096 left 1 total 56658389 biggest-piece 56654941
tilted d=1e-6 δ=1e-4:                 | cap 1048576 left 1042899 total 4557 pieces 386 search 0.052s
tilted d=1e-3 δ=1e-5: whole 716039 | cap 4096 left 1 total 361662 biggest-piece 358020   (cap 2^20: total 7140, 0.078s)
tilted d=1e-4 δ=1e-5: whole 7164818 | cap 4096 left 1 total 3613768 biggest-piece 3582409 (cap 2^20: total 9332, 0.10s)
tilted d=1e-5 δ=1e-5: whole 71652721 | cap 4096 left 1 total 40307899                     (cap 2^20: total 11540, 0.13s)
```
Through the real door (`compute_chords` / `crate::tessellate`, head, release):
```
PROBE tilted d=1e-5 δ=1e-4: edges 3 chords 25782 max-edge 25449 … worst-end 0.999908     → Ok verts 188726 tris 377448, 1.473s
PROBE tilted d=1e-6 δ=1e-4: chord pass refused: ResolutionOverflow { count: 56658389.0 }  (δ=1e-3 meshes: 1,562 chords)
PROBE-MESH tilted d=1e-1 δ=1e-5: Ok verts 1555640 tris 3111276 check true 4.216s          (same balls, circle far from the pole)
PROBE-MESH tilted d=1e-3 δ=1e-5: Ok verts 1990441 tris 3980878 check true 10.928s         (361,662 chords on the circle)
PROBE-MESH-START tilted d=1e-4 δ=1e-5   … still running at 13 min 48 s CPU, 2.2 GB (3.6 M chords on one edge); I will report where it ends
```
On the base each of these cells refused `SphereTrimShape { ChordBudget }` at once by its rule (`s_u·Δt/h_u` = "whole" above > 65,536; base run to follow). So against the base: d=1e-5/δ=1e-4 and d=1e-3/δ=1e-5 are refusal → mesh (good, but 6–50× the chords a finished search gives); d=1e-6/δ=1e-4 is one refusal traded for another (the PR says the schedule never refuses on exhaustion); d=1e-4/δ=1e-5 is an instant typed refusal → a multi-minute run. The premise itself still holds in every cell I measured (worst chord 0.9999 of a step, dense sample): this is the work bound and its claims, not soundness.

Source. Probe is an uncommitted file `include!`d at the end of `chords::tests` (so it reads `rule_sides`, `Side::over`, `least_partition`). The search rebuild, verbatim:
```rust
let (sides, joints) = rule_sides(body, &routes, curve, ek, delta, &mut bounds, &mut lattices)?;   // skip edges with no span-reading side
let own = /* compute_chords' carrier match, copied */ as f64;
let mut asks = 0usize;
let mut ask = |a: f64, b: f64| { asks += 1; let share = (b - a) * own / span;
    sides.iter().fold(PieceAsk { count: share.ceil().max(1.0), floor: share }, |p, s| {
        let (c, f) = s.over(a, b); PieceAsk { count: p.count.max(c), floor: p.floor.max(f) } }) };
let whole = ask(t0, t1);
let mut budget = cap;                                    // MAX_PIECE_ASKS, then 1 << 20
let (total, pieces) = crate::schedule::least_partition(t0, t1, &mut budget, &mut ask);
```
bodies: `chords::tests::tilted_pair(d)`; door: `compute_chords` on `Routes::witness`, and `crate::tessellate(&body, δ, Tol::witness())` then `validate::check_mesh`. Command: `CARGO_TARGET_DIR=… RP_DELTAS=1e-2,1e-3,3e-4,1e-4,1e-5 cargo nextest run --release -p mesh --no-capture -E 'test(rp_search)'` (ε 1e-9).

What no committed row sees: `an_exhausted_search_keeps_every_piece_at_its_own_count` asserts only `total ≤ whole` on a synthetic ask; nothing asserts a real pose stays under the cap, and no row runs the tilted pair below δ 1e-2 in `mesh` (δ 1e-3 in the PR's table).
