
## # Delta review: PR 8359

# Delta review: PR 8359 `embed/wedge-clears` @ 29b0908fcb (fix pass, against 82b76ba8de)

Everything below was run on 87c90e8e5e except the section on its one further commit, 29b0908fcb (two files: the revolved-notch row and its work row), which was run with that row taken in.

**Verdict: APPROVE-WITH-FIXES.** Both MAJORs of the first round are closed and every fix I could test holds. No MAJOR. What is left is one residual gate gap (demonstrated), two places where the new words say more than was read, one assertion wider than its measurement, and style.

Probe branch: `embed/wedge-clears-review-fa4ba3-delta` (234c094ada, on 87c90e8e5e with 29b0908fcb's two files; started beside the first one). Mutants are runtime switches, `WC_MUT=<id>`; `WC_NOSKIP=1` turns off the new rows' skips. Unset, the tree is the head.

## MINOR

- **d1. An edit to the routing still turns a crossing `Embedded` with the whole fast set green** (claim 3; DEMONSTRATED; test gap). Mutant y2: a routed pair is discharged unasked when either cell holds no boundary of its face (`la` or `lb` empty). Whole fast set of topo and sweep: 7846 passed, 0 failed, the fast guard among them. The crossings read `Embedded`: `a_dip_through_…` (`t=5e-5 y0=0.01 d=0.05 g=0.05`, as built, 314 splits) and `a_face_through_…` (`t=1e-3 y0=0.01 xt=1.05`, 1997 splits), both scalars. Those two rows are slow rows, so the catch is nightly, or per PR only when their file is edited. The guard reads a far CORNER, whose cells hold boundary; a crossing through a face's inside is guarded only by slow rows. My other two edits are caught by the guard (x3, x8 below).
- **d2. The control tongue's row gives a cause for a refusal that was not traced** (claim 7; doc or claim only). `work/embedcorner/the-control-tongues-needle-face-…`: the title says the body "is refused at the depth floor: its needle face G is never presented beside its corners". The trace it quotes is of the pair A, G. The body's refusal is B, F at `Tb–Te` (F is the wall, not G), and the row's own last paragraph says B, F and B, G were not traced. "Neither the routing, the strip nor the distance asks is the cause" stands on the same A, G trace.
- **d3. The call-site argument is not the whole of what reads a near vertex** (claims 4, 5; doc; BY-INSPECTION, with a measurement). The comment in `Bound::pair` and commit 2d777f14d2 say the vertices "were read by no arm"; `as_near`'s doc says the weaker and true thing (read as no zero). They were read, as other than a zero: (a) `present_plane` answered `Local` for a cell holding no edge when `near_vertices` was non-empty (first head `:5893`); (b) `first_order`'s one-shared-vertex arm (`one_shared_vertex(&near.vertices)` with shared edges near) re-presents both faces against the vertex alone, live for a rim with one vertex; (c) `planes_through` offers the plane through two shared lines only `if !near.vertices.is_empty()`; (d) `anchor` takes the first near vertex; (e) `lens` searches `near.vertices` with no "holds" check (the comment says "the lens read only vertices a piece holds"; `stuck` does filter). Measured: with the vertices put back (jv), 73 of 251 printed receipts of the injectivity file move (sum of splits 276 474 without, 283 942 with), and no verdict moves: 146 pass and the same 3 fail either way. So J is safe on everything I ran, in both directions; the sentence that justifies it is too strong. None of (a)–(e) takes an unheld feature as a zero.
- **d4. Skips are by predicate, and I could confirm only the first of each** (claim 2). No row catches a failure: a fixture that does not build panics the row, and "as built" is in every pose set, so a control is asserted at every setting that is read. With the skips off, each of the three rows fails first on a fixture escalation and not a verdict: `WedgeEscalation` (`dihedral_wedge`) at 1e-6 at both scalars, Newell `Escalated` at 1e-12 at `Interval`. The row stops there, so the other skipped settings are not shown to escalate; `t < 0.1` at ε ≥ 1e-7 skips whole settings, which leaves one dip setting and two face-through settings at 1e-6.
- **d5. The notch row accepts three refusals in the one cell where one was measured** (the commit's claim 4; test). At the mirror, `Interval`, ε < 1e-10 the whole-body assertion passes on P,T at the depth floor, OR `Uncertified { Departure }` between S and `stepR`, OR the same with `stepL`, at any shared cell (`steps_depart` matches `..`). Measured there on the head: `Uncertified { S, stepR, Edge(4v1), Departure }`, one refusal. Pinning that one would keep the row as tight there as it is everywhere else. `departs_in` is as narrow as the measurement (mirror, `Interval`, 1e-12 is the only ε run under 1e-10).

## The commit 29b0908fcb (the revolved notch)

1. **Held.** On 87c90e8e5e the row fails at f64 and `Interval` with "mirrored … ["S", "P"]: pinned on its budget: Embedded". With the commit's row it passes at both scalars at 1e-6, 1e-9, 1e-12.
2. **Held, by the clause and by the trees.** S and P share the inner arc and leave it at a sine of 5e-5; S's far rim stands 5e-5 m over P, five thousand bands, so the pair is valid, and as built it is `Embedded` on main too. Mirrored: merge base `07f17395cb` reads S,P `Budget { Pairs 65536 }` at both scalars at 1e-9 and 1e-12; the head reads `Embedded`. An isometry of an `Embedded` pair reading `Embedded` is the verdict the tiers clause asks for. I did not re-measure the 248 splits or the trace's cell ranges.
3. **Held.** Read alone in the mirror, S,stepR and S,stepL are `Embedded` at f64 and at `Interval` 1e-9 on both trees, and at `Interval` 1e-12 `Uncertified { Departure }` on both trees at the same edges (`4v1`, `6v1`). The base's whole body refuses on S,P first; the head's reaches S,stepR. Nothing the base certifies refuses on the head here.
4. **The row is not weakened in what it pins of S,P** (stronger: `Embedded` in every pose). In the one cell it is looser than it needs to be: d5.

## NOTE

- The three main-red rows refuse alike on head and on the merge base `07f17395cb`: the same ten failure lines, each "Uncertified Departure plane x torus across an edge".
- `(the strip is not needed here)` is still in the clear tongue's doc (`rows.rs:353`) and "not the strip" in the PR body; my first trace had the strip discharge one of 73 routed pairs. Unchanged, not re-traced.
- The two P3 rows: "two implementations of one underlying logic" is P1's wording in `work/README.md`, plain code improvement P4's. P3 is neither; small either way.

## Claim 1: the first report, finding by finding

| first report | now |
|---|---|
| M1 no fast guard for "routed pair certified unasked" | **fixed**: fast guard red under a1 at both scalars; residue d1 |
| M2 no must-refuse plane body where the strip is live | **fixed**: three rows, red under a1 and a4, both scalars |
| n1 fallback unargued at the site | **fixed in part**: argued at the call; too strong on vertices and the lens (d3) |
| n2 `as_near`'s vertices exercised by nothing | **fixed** by taking them out (J); safe on what I ran (d3) |
| n3 curl-back pin missing | **fixed**: the far-corner row, both sides asserted |
| n4 carvetail arm not tied to ε | **fixed**: `SecondOrder` at ε ≥ 1e-7, else `Departure`, `assert_eq` |
| n5 sliver row swallows non-builds | **fixed**: only `newell_plane_residual` and `BooleanError::Escalated` pass; pose sets pinned and printed; they are what builds at 1e-9, 1e-6, 1e-12 |
| n6 two valid bodies pinned at a refusal, untracked | **fixed**: two rows, named by their tests; d2 on one title |
| n7 base's reds not named | **fixed** in the PR body |
| n8 slower valid slow rows unsaid | **fixed** as a report: confirmed below; not cut |
| stale sentences (walk doc, `unreachable!`, `Near`, `strip`'s first line) | **fixed**; each true of the head |
| `ball_over` beside `chart_ball` | **fixed**: one ball |
| plane chart image at five sites; the builder's home | **not fixed, filed** (P3 ×2) |
| `routed` flag far from its use | **fixed**: it travels in the `near` tuple; "asked twice" is said |
| rows named `…reads_violated…` | **fixed**: both renamed, slow-set entries follow |
| `Pose` knob never varied | **fixed**: a `fn(P) -> P`, three values, all used |
| hand-written Rodrigues turn | **not fixed, and one more**: `rows.rs:183` is a second copy beside `contact9_side_codes.rs:438` |
| `#[path]` double compile | **not taken**; the reason is not in the tree (style) |
| "(the strip is not needed here)" | **not fixed** (NOTE) |
| flat cone's turned assertion cannot go red on a refusal | **not fixed**, now tracked by the P1 row |

## The other claims

2. **Held, with d4.** a1 and a4 each turn `a_face_through_…`, `a_far_corner_back_…`, `a_dip_through_…` and the fast guard red at f64 and Interval (eight rows each).
3. **Held, with d1.** The guard is selected by `--profile ci` (the eight slow tongue rows are not); alone under load 0.039 s f64, 0.054 s Interval; red under a1.
4. **Not broken** (d3): no body found where dropping the vertices moves a verdict.
5. **Read every line of `planes_through` and `graph_of`.** Neither takes an unheld near feature as a zero: `planes_through` lists the near edges and their ends as where ψ vanishes, which is true of the plane it builds whatever the cells hold; `graph_of` needs a piece of the edge inside the two images (`edge_piece`), widens only by a piece's own side on that edge, and a graph has no value reading, so a zero-less piece is not signed under it. The near-vertex guard in `planes_through` is d3(c).
6. **Held** (table, n4 and n5). A pose failing for another reason is a red: `resume_unwind` on any other panic, `panic!` on any other boolean error.
7. **Held, with d2.** The flat-cone rows say what was read and what was not; the closing row is P0.
8. **Held.** Each E7 sentence is the smallest change I can find that is true of the head, and I found nothing else in E7 made false: the certificate list of (1) still covers what a routed pair is read by. `clearance.rs`'s walk doc, `Sweep::run`, the `unreachable!`, editor-core's `self_intersection`, `strip`'s doc and `Near`'s are each true after J.
9. **The account is right.** Side by side under one load, drum row: head 72.1 s, head with the strip off 69.0 s, base 51.7 s (1.39×, the lane's ratio); lunes row 85.2, 87.9, 83.8 s. I found no cheap cut and did not profile.
10. **Mutants on the head** (rows: 12 tongue rows, the concession row, sliver ×2, mitre, carvetail, seam cylinder, flat cone, tipped base, four flap rows):

| id | definition | red |
|---|---|---|
| a1 | routed pair `Certified` unasked | face-through, far-corner grid, dip, **fast guard**, ×2 scalars |
| a4 | `strip_rect`'s hull starts empty | the same eight |
| m5 | `strip` returns the grown pair's answer whatever it is | far-corner grid, fast guard, clear tongue, ×2 |
| m9 | a routed pair the strip does not certify goes to distance | all 12 tongue rows, mitre, carvetail, seam cylinder, flat cone, tipped base |
| x3 (mine) | a routed pair still splitting at depth ≥ 30 is discharged | the eight of a1, and seam cylinder |
| x8 (mine) | `strip` takes a grown pair's `Split` as `Certified` | the eight of a1 |
| y1 (mine) | discharged unasked when BOTH cells hold no boundary | none; it turns no crossing I have `Embedded` |
| y2 (mine) | the same when EITHER cell holds none | dip and face-through ×2 only: **survives the fast set** (d1) |
| jv | `as_near` keeps the vertices (the first head) | none |

11. **Held on what ran.** Injectivity file with slow rows on the head: 146 pass, the 3 main-red rows fail, as on the merge base. Tongue rows pass at 1e-9, 1e-6, 1e-12. Tour walk whole (release) on the head (87c90e8e5e with my switches unset) and on the merge base `07f17395cb`: 85 bodies, every verdict identical, 82 of 85 hold on each; receipts differ on 14, every one fewer splits on the head (impeller12 3110 → 2631, table 634 → 502, diechamfer 1641 → 1477, lily_bud_a 460 → 398); none rises now (diecomposed, budfillet and teapotlid no longer move); summed walk 53.7 s base, 55.2 s head.

## Style

Exercised: Q1, Q2 (the comments added by the fix), Q3, Q4, Q6, Q7. Q8 not done.

- `crates/topo/src/clearance.rs:2505–2518` — the call now says the pair is asked twice and why a near edge it does not hold is harmless; legible without the PR body. Its last third argues for the fix (what `stuck`, the lens and `extent_of` do) and one clause of it is wrong about the lens (d3). **sure**
- `crates/topo/src/injective.rs:1000–1004` — `as_near`'s doc explains why the vertices were left out by citing an argument elsewhere; the invariant ("the near set of a routed pair is the shared edges") would do. **likely**
- `crates/topo/src/tongue_rows/rows.rs:183` — a second Rodrigues `turned` in topo, written to close "the pose knob is never varied"; the fix for one style finding mints another's instance. `contact9_side_codes.rs:438` and `sweep::test_support::turn_about` are the others. **sure**
- `crates/topo/src/tongue_rows/at_f64.rs:6` — the `#[path]` double compile is kept and the only reason at the site is "One file, compiled once per scalar", which restates it. Whatever the reason was, it is not in the tree. **sure**
- `rows.rs:479` and `:602` — `read_at_this_eps` and the dip's `d < 1e-2` are thresholds on ε standing in for "this fixture escalates here"; nothing ties them to the escalation, so a fixture that starts building at 1e-6 goes on being skipped. **likely**
- `rows.rs:502`, `:608` — "never embedded" rows accept any `Refused(_)`, a `Budget` among them; the far-corner row's `assert_eq!(embedded, gap > 10.0)` likewise does not say which refusal. Fine as guards; they will not notice a refusal changing kind. **unsure**
- `rows.rs:557–577` — the fast guard repeats one setting of the grid row by hand (`t, y0, xt`, the `ya` formula): two spellings of one body. **likely**
- `work/embedcorner/the-control-tongues-…` — a title that is a diagnosis (d2). **sure**
- `crates/topo/src/revolved_notch_bodies/rows.rs` (`steps_depart`, the `||`) — d5. **sure**

## Rubric

- Idiom and structure: **4**. The routing reads at its call; one ball; one `Near` doc.
- Test quality: **4**. Both-sided curl-back row, plane must-refuse rows, a fast guard, pinned pose sets; d1 is the gap.
- Doc and comment honesty: **3**. The sentences are true; one comment and one row title claim more than was read.

## Executed and read

Executed (gate env, this box): head and merge-base builds, an instrumented head build; ten mutants on the row set; y2 against the whole topo + sweep fast set; the tongue and sliver rows at three ε; the three new rows with skips off at 1e-6 and 1e-12; the injectivity file with slow rows with and without the vertices; the three main-red rows on both trees; two rows timed three ways; the fast rows as the gate selects them; the notch row on 87c90e8e5e and with 29b0908fcb's row, at three ε, and its mirror's pairs alone on both trees; the tour walk on both trees. Read only: the PR body, the fix brief, the unit's diff from the merge base, the new rows, E7 whole, `planes_through` and `graph_of` whole. Not run: sweep or topo whole, hosted CI (yours).
Wall clock: about 2 h 35 min, most of it builds and the tour. Tokens: not reported by my harness.
