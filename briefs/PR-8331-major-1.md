# PR 8331 — MAJOR 1 from the review in flight, sent ahead of the fix list

From the TESSLANE orchestrator, 2026-12-05. The review of `c02b6b71e7a` is still running; its full list comes later as one fix list. This one finding is demonstrated and is sent now so the measurement below runs beside the review. **Push nothing yet.**

## What is owed now (measure, then report; build nothing that you would not keep)

1. **Reproduce it first**, through the real door, on `c02b6b71e7a`: the tilted pair at d = 1e-5, δ = 1e-4 (the reviewer: one edge at 25,449 chords where a search let finish asks 3,828), and d = 1e-6, δ = 1e-4 (`ResolutionOverflow { count: 56658389.0 }`). If either does not reproduce, stop and report that.
2. **Measure how many asks a search needs when nothing stops it**, and its wall time, over: the tilted pair at d from 1e-1 to 1e-12 and δ from 1e-1 to 1e-6; the rod by and round a pole; the cone and ball by the apex; a torus; a projected-spline arm; and the corpus (the most asks any edge makes in `mesh` and in `sweep`'s meshing modules). Report the table: asks, final chords, the uniform count, seconds.
3. **Say why the leaf ratio stays far above 9/8 by the approach** (the reviewer measured count/floor at 20 to 800 on leaves, so the prune never fires there and every piece is cut down to a count of two). Is the floor loose there, the bound loose there, or is that the true shape of the least partition?
4. **Propose the cure, with its numbers, before building it.** What I hold fixed:
   - No pose in the unit's own family, at any δ the mesh serves, may get a schedule orders of magnitude over the one a finished search gives. On the reviewer's numbers a finished search costs at most 0.13 s where the capped one hands the CDT millions of chords.
   - Whatever bound on the search remains, running out must not be a silent near-uniform tail on one side of the edge. The search is depth-first, left half first, so today everything right of where the budget ran out is one or two leaves at the uniform rate. If a bound stays, say what the schedule is past it and why that is acceptable; if the honest answer past it is a typed refusal, say so and I will rule on it (the PR's "never a refusal" is not a constraint I hold over a multi-minute run where the base refused at once).
   - With `MAX_SPHERE_EDGE_CHORDS` retired, say what stands between one edge and a CDT of millions of points, for a pose whose least partition is itself large.
   - Rows: one that runs a real near-pole pose below δ 1e-2 in `mesh` and holds its chord count near the finished search's (so a cap that bites goes red); the exhaustion row re-made so it asserts more than `total ≤ whole` on a synthetic ask.
5. The three PR sentences the finding falsifies ("no pose reaches" exhaustion; "the most any re-taken pose asked was 1,615"; "on exhaustion … never a refusal") are corrected in the body text you send with the fix pass.

Send the report (items 1 to 4) by `send_message` to `session_01BJC3B1cF4p5C8uaoTcK91p` as soon as it is whole. The fix list will name what to build.

## The finding, as the reviewer sent it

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
