chord-lens-cut: the lens-read cost item is done LOCALLY, head 199b9c120d (on 2eaba27a07), NOT pushed.

WHAT CHANGED (crates/mesh/src/lens.rs; crates/mesh/Cargo.toml gains bvh = { path = "../bvh" }, plus the Cargo.lock line)
- read_face builds one bvh::Bvh over the face's boundary points per round (point boxes from Aabb::from_points). Each curved chord queries it with its lens region (site "mesh::lens::read_face"). Only the points the region holds get the foot read.
- `feet` (every chord of a chain against one point) is replaced by foot_on(chain, j, p): one chord.
  - Circle: azimuth.near(chord middle) instead of near(chain middle). Same bits: near depends on its anchor only through the whole turns, and a foot inside the chord is within half a turn of both.
  - Other curves: the same slope-sign test and bisection, per chord.
- The sagitta is computed once per chord and passed into in_lens.
- lens_region(chain, j, sag), argued in its doc:
  - A lens point is within sag of its foot (condition 4), and the foot is a carrier point on the arc.
  - Circle arc ≤ half a turn (guarded at run time; every chord the pass makes is under the angular cap): every arc point is within sag of the chord between the carrier's own end points. Region = that chord's box grown by 2·sag + rounding_allowance(box's coordinate scale).
  - Any other arc: Curve3::cover_over_at over the chord's span, .aabb(0), grown by sag + allowance. An arc with no cover gives the poison box, so every point is read.
  - Chain ends use carrier.eval, not the vertex points (those are only within ε of the carrier); interior points are the carrier's own.
- Module doc, "Its cost": a round on a face of n boundary points and c curved chords costs O(n log n) to build the tree plus O(c log n + k) to query, k being the points the regions hold. Where chords are short beside the gaps between loops, k is about the chords' neighbours and a round is O((n + c) log n): linear in a perforated plate's holes, where the old read was quadratic.

COST ROW: lens::tests::the_lens_read_grows_with_the_holes_not_their_square.
- What it counts: the (chord, point) pairs the regions hand to the read, through a cfg(test) counter (READ, beside CUTS/ROUNDS). I chose a count over a clock because it is deterministic, exact, and runs in the fast set.
- The bodies: plates of 1 and 4 holes at δ 1e9 and 0.1; both mesh with 0 cuts. It asserts pairs(4 holes) == 4 × pairs(1 hole), exactly, and holds.
- The old read gives 16×.
- 0.128 s alone, local debug: fast set.

MUTATIONS (the 15 rows lens::tests + a_ring_outside…)
- no cull (every point a candidate): red the cost row only.
- region not grown at all: 6 red (frustum, ring, budget, three a_ring mended rows).
- circle region grown by sag instead of 2·sag: ALL GREEN. On every body read, a lens point is within one sagitta of its chord. The second sagitta is the bound for a point a sagitta off an arc point that is itself a sagitta from the chord; no row reaches that case.

FIGURES, measured in this container (the same method as yours: tessellate best of 3, triangle counts identical across all three trees). base = 671265c43b, head = 2eaba27a07, fix = 199b9c120d. The collar body is my own (60 steps between radius 0.9 and 1, 0.05 high, revolved), not yours.
Debug (test profile), seconds:
 plate n=10 δ1e9: base 0.0142, head 0.2645, fix 0.0240
 plate n=10 δ0.01: 0.0310, 0.5262, 0.0518
 plate n=10 δ0.001: 0.0949, 1.6376, 0.1721
 plate n=20 δ1e9: 0.0533, 4.0217, 0.0949
 plate n=20 δ0.01: 0.1168, 8.0102, 0.2023
 plate n=20 δ0.001: 0.4073, 25.718, 0.6955
 collars 60 δ0.001: 0.0885, 0.1327, 0.1806
Release:
 plate n=10 δ1e9: 0.0075, 0.0608, 0.0088
 plate n=10 δ0.01: 0.0146, 0.1210, 0.0171
 plate n=10 δ0.001: 0.0487, 0.3900, 0.0591
 plate n=20 δ1e9: 0.0387, 0.8381, 0.0354
 plate n=20 δ0.01: 0.0833, 1.6611, 0.0722
 plate n=20 δ0.001: 0.2550, 5.4358, 0.2534
 collars 60 δ0.001: 0.1015, 0.0598, 0.0562
So, release: the plates sit at 0.9–1.2× of base; head was 8–22× (n=10) and 22–21× (n=20). Debug: fix is 1.7–1.9× base on the plates. On the collars fix is 2.0× base in debug and 1.4× head; in release it is below both. The base collars release figure (0.10) is above head's, so treat collar figures as noise-prone. The debug overhead is per chord: a cos for the sagitta, two evals at a chain's ends, one tree query, plus one tree build per face per round. I did not chase it further.

UNCHANGED, measured: mesh digests (positions + triangles hashed bit for bit) on frustum (δ 0.0728, 0.075, 0.1, 0.01), frustum h 0.0231, ring (0.0728, 0.075, 0.1), disc hole 0.97 (1e9, 1, 0.1, 0.01), disc hole 0.90 (1e9, 0.01), the 3×3 perforated plate (1e9, 0.01) and a 10-collar revolve (0.01). All identical between head and fix in debug and release, including every cut body. Rows: cargo nextest run --profile ci -p mesh 431/431; --features budget 439/439; clippy -p mesh --all-targets --all-features -D warnings clean; scripts/run-gates.sh exit 0 (cover-kind-match, bracket-mid-by-hand and no-ambient-env OK).

NOT CHECKED: the mesh slow set and sweep against the new head (the bytes on cut bodies were checked by digest only on the probe bodies above); an ellipse/non-conic body's region by a dedicated row (the cover path is exercised by the oblique-cylinder rows, which go red if the region is not grown); demos.
Scratch worktrees /home/user/chordlens-base and /home/user/chordlens-head are still on disk with their own target dirs, for re-measuring; I'll remove them on your word. Waiting for the rest of the review before pushing.
