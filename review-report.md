# Second review of PR 11234, at `6fa5e2ca3f`

**Verdict: APPROVE-WITH-FIXES.** 1 MAJOR, 3 MINOR, 6 NOTE.

All three red findings of the first review are cured in the code. My wider draws found no answering box over a refusing member at the walk or at `end_root`. The MAJOR is about a test: the last edit to the knot row left it unable to fail, so the main new cure (`SpeedsBySpan::over`) has no row that goes red without it. The PR body and the row's own doc both say that it has one. The repair is small.

My rows are on `attempts/review-one-sided-door-2`, commit `6e67914614b`. Nothing went to the PR's branch or its comments. Two of my rows are red at the head by design: MINOR 1 and NOTE 1. "Certified" below means the middle member has the box's answer and record while another member does otherwise.

## First report's findings

| Finding | Now |
|---|---|
| MAJOR 1, `walk_kept` on a span ending about a knot | **cured**; its row no longer guards it (MAJOR 1 below) |
| MAJOR 2, `nearer` drops what the walk left | **cured**; red at all three ε when the drop is put back. Another cause of the same symptom is left (NOTE 1) |
| MAJOR 3, `end_root`'s windows | **cured** for refusals: 0 in every draw. The records still part, which the body says |
| MINOR 1, `answers`' doc too narrow | cured |
| MINOR 2, near end of a passage overstated | cured |
| MINOR 3, that row's draw narrow, floor nearly empty | cured in part: bricks, vertices and thin bodies added (floor 50). The nearly-parallel half still asks for 1 box |
| NOTE 1, conflict with main; `shows` still public | cured |
| NOTE 2, the ladder row not filed | cured |
| NOTE 3, table omits `bisect.rs` | still omitted, harmless |
| NOTE 4, `ray_walk` place read early | not cured; completeness only, on main too |
| NOTES 5 and 6 | nothing owed |
| NOTE 7, sites called proof with no row | mostly stands; see the claims table |
| Style: `ShownBy`, `window_gap`, two reasons, hand-rolled loop, public `shows` | cured |
| Style: `why` thrown away | not cured (`k_stats.rs`, four `let _ = why`) |
| Style: measured counts and dates in test docs | half cured: gone from `near_parallel_rows`, still in `line_patch.rs:2215` |
| Style: overlong doc line | not cured (`line_patch.rs:2214`) |
| Style: two import paths; borrow against consume | not cured |

## MAJOR

**1. The knot row cannot fail for the fault it names. DEMONSTRATED.**
`crates/geom/src/curves/on_carrier/members_rows.rs:40`, `a_span_that_ends_about_a_knot_is_clear_where_its_members_are`.
- Its doc says "Red where the box reads that bound alone". The body lists "the fast span's speed alone over a box" as a planted fault that goes red.
- I made `over` return the greatest bound alone. The row passes at 1e-9, 1e-6 and 1.37e-12, and so do the other `members_rows`.
- The cause is `ac3387144f9`, which cut 200 poses to 90 and moved the gaps outward (10.1 dropped; 11.5 and 12.0 added).

| Draw, with the cure out, 1e-9 | Boxes answered | With a refusing member | Certified | Row |
|---|---|---|---|---|
| today's | 34 | 0 | 0 | passes |
| before `ac3387144f9` | 15 | 1 | 0 | red |
| today's, 4,000 poses | 1,684 | 49 | 32 | red |

- `over` has no row of its own. Dropping either half of its `every` test, or its fallback to the least bound, also leaves the PR's walk rows green. My row `a_boxed_runs_speed_holds_every_members` goes red on all four faults.

## MINOR

**1. `curved_edges::passes`' walk arm does certify leaves wrongly until PR 11018 lands. DEMONSTRATED. Main has the same arm.**
`crates/topo/src/solid_contain/curved_edges.rs:375`, the `None` arm.
- **Pose:** a straight spline whose length is about 2^k·ε and moves with the box; the seed 10.2 to 10.95 ε off it.
- **Box:** `Clear`, with an empty record. **Member:** `Inside` with an unplaced gap, which is a mark.
- At 1e-9, 188 of 300 boxes answered. All 188 hold such a member, and 90 are certified. The row is red at the other two ε as well.
- The body names the site but does not say it is reachable. The code beside it still gives a reason that denies the harm: "what is read at the ray's closest approach holds wherever the point it came from lies". There is no *Not yet* and no link there. PR 11018 is open.

**2. `end_root`'s comment gives a false reason for a sound result. DEMONSTRATED.**
`crates/geom-brep/src/curve_face/end_root.rs`, above `if found.halved` in `end_window`, and again in `Pivot::window`'s doc.
- It says "A member shown a window that the box was not has a wider one". Where the box took a later pivot, the member's window was the *narrower* one every time: 1,593 of 1,593 at 1e-9, 463 of 463 at 1e-6, 3,369 of 3,369 at 1.37e-12.
- **Example:** elbow, azimuth 1.56897 ± 1e-3, length 0.767. The box reads pivot 4, `whole` true, spread 0.273. The member reads pivot 2, `whole` false, spread 0.002. Nothing is open, and `found.halved` is false, so the mended block is not reached.
- No refusal follows, because what such a member has left is long and is decided. The written argument does not cover the case.

**3. `end_root`'s module doc contradicts the mend. BY-INSPECTION.**
"**The steps of a search leave nothing.** … What it hands on is shown for every member." The windows' tests now go on the record, and `at`, `whole`, `pivot` and `spread` do not hold for every member.

## NOTE

1. **`nearer`: a box says "tie" over a member in the band. DEMONSTRATED. Main has the same code.** `crates/topo/src/offset_derive.rs`, the `closer` bound.
   - `seek_foot` fails over the box (`Unproved`), so the box takes the gap at the kept piece's middle. The member finds the foot. The second try then compares different numbers: `Zero` for the box, 1.02 ε (undecided) for the member. Nothing is left open.
   - 4 box-and-member pairs in a 30,000-pose draw, 1 certified; all have the farther branch 11 ε off and the nearer bound at 12 ε.
   - By inspection `nearest` refuses a tie (`BranchesTied`), so I see no wrong answer reaching a caller. It is the "margin made of what an earlier reading chose" that `prunes`' doc warns of.
2. **Carrying `open` over both tries is guarded by no row.** Keeping only the last try's leavings, or not resting it on a tie, leaves the PR's row green. My own wider draw did not separate them either.
3. **`walk_kept` resting its parted reach on `Near`** is likewise unguarded: dropping it there turns nothing red.
4. **`over` does not hold members that lie wholly off the domain.** They read `None`, and the caller falls back to the whole curve's bound (1.6e8 against 42.7 in one draw). BY-INSPECTION for the walk: I did not reach it through a walk.
5. **Other bounds chosen by the spans met still give the greater bound alone over a box**: acceleration, curvature and length in `nurbs.rs`. None is a one-sided site today.
6. **`spline_region.rs`'s `none_within` takes `Decide<Value = T>`, so it runs at `f64` alone.** The table calls it a proof about members.

## What I attacked

| Claim or attack | Result |
|---|---|
| `over` holds every member's speed | **held** in 36,000 boxes on 3,000 nets (9,905 widened), at three ε, except NOTE 4 |
| `over` at `f64` unmoved to the bit | **held**, asserted in the same row |
| Callers of `over` | **held** by inspection: all want a bound, and lower ends are unchanged. `hi_over`'s value now has a lower end that is no upper bound |
| `nearer`, both orders, ties, both tries | **held** for what the walk leaves; NOTE 1 apart |
| Other callers that run the walk aside | reasons **held** by inspection; `passes` as in MINOR 1 |
| `end_root`: does a member still refuse? | **no**: 0 refusals over about 13,300 answering boxes at 1e-9, and none at the other two ε |
| `end_root`: what callers go on from | `whole` parts with nothing open in about 200 boxes a draw, 62 to 73 of them certified. That is the P1 BOXFINISH row, which the body cites |
| `junction_end_window`, the main reader of `spread` | **no member refused or answered otherwise**: about 26,000 answering boxes at 1e-9. In 822 of them the records part. This partly fills that row's "Not measured"; I did not draw `junction_end_boundary_clear` |
| `line_patch`'s draw | **weak**, and its doc says so. Mine, at cuts, near tangents and at ends: 388 answering boxes, 5,796 members, no bad one. Again **no member reached the overlap rule**, the one step without a proof |
| `spline_face`, called a proof | **held** in one draw past a dome by 10 to 11 ε: 320 boxes |
| Other "proof" sites | read, not drawn |
| Planted faults, each red | **false for the fast span's speed** (MAJOR 1). True for `prunes` at the walk, for `nearer`'s drop, and for windows left open only where the rest is decided. I did not replant the faults at the door |
| `ShownBy` into `SizedPass` | **held**: every site keeps its sign set, zero included. `passes`' closed form moved from `shows_positive` to `answers`, on purpose |
| 6,955 and 6,870 fast tests | **held**: 13,825 passed, 0 failed, 1e-9 |
| New draws at 1e-6 and 1.37e-12 | **held** |
| 28 documents, no counter fired; `sweep`'s 3,219; clippy | not checked |

## Style
Exercised: Q1 to Q7. The first three matter most.

- **Draws trimmed for time, then their floors lowered to fit** (Q3, sure). `members_rows.rs` went 10 to 5 and `nearer_rows` 30 to 10 to 5, in commits named for speed. One trim killed its row. `tally.open > 5` shows only that something was left open, not that the fault would be seen. I would look at every draw cut in `d892d266bad`, `82cf5d535fb`, `ac3387144f9` and `6fa5e2ca3f0`; I re-planted faults only for the walk, `nearer` and `end_root`.
- **`why` still carries the safety argument and is still thrown away** (Q2/Q5, sure). The new rule is that a reason says "a proof" or names its draw. `HALVED` (`end_root.rs`), `past_a_clearance`'s reason (`curve_face/pose.rs`) and `behind`'s reason (`edge_gap.rs`) do neither.
- **`HALVED` is given to four different questions** (Q2, likely). They include the spread's bracket and `least`, neither of which is a search halving on. For `least` the string is simply untrue.
- **`SupSpeed` now wraps an enclosure whose lower end is not an upper bound** (Q4, likely). `curve_pair/walk.rs:215` still documents `hi_over` as "the greatest over the knot spans".
- **`least` in `end_window` is a one-sided test asked by neither `prunes` nor `answers`** (Q1/Q5, likely). It reads `undecided()` directly, so the body's "`OneSided` is asked by one of two methods" is not quite so. `stands.rs` does the same.
- **Dated counts in a test doc** (Q6, sure). `line_patch.rs:2215`, "Drawn 2026-12-25 …". Nothing goes red when they stop being true.
- **Overlong doc line** at `line_patch.rs:2214` (sure).
- **`SizedPass` now names two things** (Q5, unsure): the passing signs of a sized decision, and the signs that show an off-the-record test. The name says only the first.

## Ran and not run
- **Ran:** the fast sets of the four crates; the PR's new rows and all of `near_parallel_rows` at three ε; my draws (nets, windows and `passes` at three ε, the rest at 1e-9); 12 planted faults at `over`, the walk, `end_root` and `nearer`; `work.py lint` (clean).
- **Not run:** `sweep`, `editor-core`, `viewer`, clippy, the leaf counts, any whole document or boolean, and my own rows on main ("main has it" is from reading its code).
- **Lock:** I ran built test binaries directly, outside the build lock. Every build went through it.
- **Clean-up:** the worktree, its target directory and the local branch are removed.
