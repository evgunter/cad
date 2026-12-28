# PR 11975: findings and the orchestrator's decisions

Reviewed at 35558a1dd99f2a46a46378ac67c1bebf2d255f8b, single FULL. APPROVE-WITH-FIXES: 0 MAJOR, 1 MINOR, 6 NOTE. No second review: the fix pass is read by the orchestrator from the reviewed head.

| finding | decision |
|---|---|
| MINOR 1, times in `nextest.toml` | TAKEN: 45.9 s and 10.6 s, hosted |
| NOTE 1, only a slow row holds "never its twin's" | TAKEN: a fast topo row where the edge's own side alone has a row on the wall; the mutant seen red in it |
| NOTE 2, periodic edges on quadric walls | TAKEN: a row on a cylinder (whole, and past the seam), and a sentence in the body |
| NOTE 3, the order's length | TAKEN: the row asserts nine |
| NOTE 4, `split.rs`'s stale note | TAKEN, once read against `split_cache` |
| NOTE 5, `Piece` against `Clear` over a box | TAKEN as a row, reproduced first (P2: two words for one answer in the curve-pair walk) |
| NOTE 6, main has moved | the merge, with LATHE's elliptic walls, as told at 05:52Z |
| Style: three constructors; "the arc a spline"; the fixture's name; the unparsable sentence and unwrapped lines | TAKEN. `meet_refused`'s `unreachable!` states the reason that holds: `curve_pair::method` covers every pair of kinds |
| Style: names `spline_crossings`, `spline_flips`, `SplinePiece` | TAKEN where the thing is no longer a spline only |
| Style: "lies on the surface" said five times | TAKEN: `CertifiedArc`'s doc says it, the others point there |
| Style: `of_side` may ask what the topology says | the author looks: the doc names the edge that comes with neither record, or the check goes |
| Style: `LoopArc::Certified` | ARGUED DOWN: its reader rests on the certificate, and the name says that |

---

# Review of PR 11975 at 35558a1dd99

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. I found no ring homed wrong, no order of the join that refuses, and no answer of main's lost. The fixes are small: one MINOR and stale prose.

"Main" below means main's reader, switched on at run time in a patched copy of this head (`RV_MODE=1`: splines only, by description only). I did not build main itself. The switch covers the whole production change, but nothing else that main has.

## Findings

**MINOR 1. `.config/nextest.toml:246` and `:248` hold unfilled placeholders.** They read `LOFT s` and `PATCH s` where every neighbour states a time.
- Demonstrated, sure.
- On this box at opt 1, the patch row alone took 6.6 s, with other work running. It passes, so the body's "has run nowhere yet" can be closed.
- I did not time the loft row. The body says 42 s.

**NOTE 1. Only a slow row can kill the "twin's row" mutant.**
- Reading `body.pcurve(twin)` leaves all 33 of topo's `spline_wall` tests green, the PR's fast row among them.
- In the halved sheet, both sides of an edge lie on the wall, so both have rows.
- Over the starts and directions of the loft and rod, the mutant refuses 7 of 18, for each of `−` and `∩`. The sweep loft row should therefore go red; I did not run that row under the mutant.
- `of_side`'s doc makes a point of "never its twin's". Nothing fast holds it.
- Demonstrated, sure.

**NOTE 2. The change is wider than the body says: quadric walls take more too.**
- `run_loop_arcs` now reads `Periodic` carriers on every carrier kind, and a clamped spline by its row alone. On main a periodic edge on a cylinder refused.
- The body speaks of spline walls only, and no row of the PR covers this.
- I tested periodic loops on a cylinder and a sphere, whole and past the seam: 342 readings right, 0 wrong, 90 said nothing.
- The code looks right. The body or a row should say it.
- Demonstrated, sure.

**NOTE 3. The loft row's two extra orders can go vacuous.**
- `join_segments_in_order` silently ignores an order whose length is not the join's segment count.
- The row hard-codes nine indices and never asserts nine. If the join ever cuts this pose into another number of segments, both reruns test the default order and stay green.
- The count is 9 today, and main's reader refuses both of those orders.
- By inspection, sure.

**NOTE 4. The posture page is cited for a claim that one door's own note denies.**
- `of_side` says a row is "never one of another carrier, interval or chart". `split_edge`'s posture note (`crates/topo/src/split.rs`) says a `Fitted`/`General` row is "the one lane it leaves as found".
- The code (`pcurves/site.rs`, `split_cache`) does restate those rows, so the claim holds and the older note is stale.
- By inspection, likely.

**NOTE 5. Over a box, the answers agree but the record sometimes does not.**
- In 10 member comparisons (one seed of three), the box logged `PairWalkRead::Piece` where the member logged `PairWalkRead::Clear`.
- This is inside the curve-pair walk, not this PR, and no body reaches it over a box today.
- Demonstrated; that it predates the PR is likely.

**NOTE 6. Main has since taken commits that touch these files or `curve_pair.rs`** (`5388b2200d0` and its merges). I did not test the merge.

## The claims

1. **A row is evidence: holds.**
   - I read `split_cache`, `drop_rows`, `plan_moved_rows`, `same_chart`, `swap_edge_curve` and `mirror_body` (which clears the rows), and the posture notes of the other doors. I found no door that leaves a stale row.
   - I built lofts notched or bossed at seven places before the rod, and the plain loft and one notched loft moved rigidly. Each of the 17 poses was cut in 10 to 14 orders, and the volumes add in all of them.
   - Mirrored and grafted operands were only read, not run.
2. **The side is this side's own: holds.** A strut used twice counts twice and flips nothing. I ran it for every hair and wall kind.
3. **No ring is homed wrong: holds where I looked.**
   - 17 loop shapes: line, circle, ellipse, spiric, periodic, conic net, whole turns, spans given backwards, struts, and sides at slopes down to 1e-7.
   - On five flat walls: bilinear, cubic, transposed, rational, and one with a side collapsed to a point.
   - Points stood clear, and at 2, 5, 11, 30 and 1000 ε. There were 0 wrong over 5 seeds.
   - At 2 and 5 ε, inside the escalation band, nothing decides. From 11 ε every point is homed.
   - A few clear points beside a whole spiric oval were unhomed (at most 12 of 150 in a run), because I offered that oval one place to aim at.
4. **A path along or through the rim: holds.** Every point on the rim was homed by another path. Where none decides, the reader says nothing; I read the join's refusal by name and did not run it.
5. **An edge off the wall: holds.** Edges stood up to 0.99 ε off flat walls. They stood 0.9 ε off a closed round wall and off walls bent to a radius between 1e-5 and 0.3. 0 wrong.
6. **Users' cuts: hold.**
   - I drew 202 random cuts: lofts of rectangles, circles, pills and three sections, cut by rods, blocks, forks and wedges. That is 3964 runs, up to five orders each, four operations.
   - This head refused none, and no order changed the cells.
   - In the given order main's reader refuses 131 of 796 operations, all `RingIslandUnread`, and all build here. The other 665 have the same cell counts on both.
   - Volumes agree with an independent point count (two-section lofts). The two cuts that stood out agree to 1.1e-4 at 60 million points.
   - A second operation on each first-order result builds, and its volumes add.
   - `validate_pseudomanifold` passes, or answers `CensusUndecidable.MayOverlap`. Main's reader gives that word too, on bodies it builds the same way.
   - 2044 homes on spline walls agree with my own sampled winding, and none differs. That includes homes with sides on lines and circles.
   - The body's order counts for the loft and rod reproduce: 7 of 18 refuse for `−` over all starts and directions, or 8 of 19 with the given order counted again.
7. **Over a box: holds for the reader.**
   - 3641 readings decided over a box, each against five members: 0 answered otherwise. See NOTE 5 for the record.
   - A whole re-homing cannot run over a box, as the body says, because an edge's midpoint has no foot there.
8. **`of_side` and `of_column` cannot differ.** Both end in `Self::spline(curve.carrier(), curve.params())`, and `of_side` goes first. An edge neither takes refuses by name. By inspection.
9. **The rows can fail.** My mutants, each alone, against topo's `spline_wall` rows:
   - row only: 3 red;
   - accept with no evidence: 1 red;
   - description only: 1 red;
   - main's reader: 1 red;
   - twin's row: 0 red (NOTE 1);
   - `of_column` removed: 0 red, as expected, since the body puts its rows in sweep. I did not run those.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first three findings matter most.

- **`CertifiedArc`'s doc says "one of two constructors" (`ring_path.rs:1125`), and there are three.** `of_column` is missing, and it is the one whose evidence is a geometric decision, not a record. The list is where a reader learns what "certified" means. (Q5, sure)
- **The premise "the arc is a spline" is still cited where it no longer holds.** (Q4, sure)
  - `meet_refused` (`ring_path.rs:2319`) justifies its `unreachable!` with "a piece is a circle, a line or a spline and the arc a spline"; its message (`:2327`) says the same.
  - `spline_flips` (`:2185`) and the module docs say it too, and the names `spline_crossings`, `spline_flips` and `SplinePiece` carry it.
  - The conclusion is safe, because `curve_pair::method` covers every pair of kinds. The argument given for it is not the true one.
- **`on_by_construction` certifies nothing, and one fixture contradicts its name.** The patch row passes it edges 1 to 3 ε off the wall, which that row itself calls "edges no certificate puts on the wall". (Q3, sure)
- **`LoopArc::Certified` sits beside `Conic`, `Line` and `Oval`, which are certified edges too.** What sets it apart is that the curve-pair table reads it, not that it is certified. (Q7, likely)
- **"Lies on the surface" is stated in several places**: `CertifiedArc`'s doc, `of_side`'s doc, `run_loop_arcs`' doc, `certified_arc`'s doc and the test docs. The code has one home for it and the prose has four or five. (Q1, Q2, likely)
- **`of_side` may ask what the topology already says.** An edge of a face's own loop lies on that face in any valid body. The check seems to guard only a half-described edge in mid-join, and the doc does not say which edge would really arrive with neither record. (Q7, unsure)
- **`RingWall::certified_arc`'s first sentence does not parse easily** ("read by its evidence of lying there, a spline, or any on a spline wall"), and several edited doc lines are left unwrapped. (Q2, sure)

## What I ran and what I only read

- **Ran:** a probe crate with three programs (random cuts with a home oracle, the loft and rod in every order, and chained or moved operands); topo's unit binary at opt 1 with four rows of mine; topo's `spline_wall` rows in seven modes, the PR's two topo rows among them; `work.py lint`, which is clean. All at ε 1e-9.
- **Only read:** the three sweep rows of the PR, the screw rows for `of_column`, clippy, the gates and the hosted runs. I ran no whole suite.
- **Kept:** one local commit, `0cbc84766c3`, in `/home/user/rv-11975`, not pushed. It holds `crates/topo/src/chord_join/rv_rows.rs`, the `RV_MODE` switch with the `RV_ORACLE` check, and the programs in `probe/rv-11975/`. Raw outputs are in `/home/user/rv-11975-lab`. I deleted the target directory to free disk.
- I posted nothing on GitHub.
