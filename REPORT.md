# Review of PR 10930, frozen head 7fc23eb07f2 (r2)

**Verdict: NOT-MERGEABLE-AS-IS.** The square mode makes bodies whose hollow crosses itself, M1's on ordinary parts that
flat opens soundly. They pass tier 3 and mesh. The kernel has the check that would refuse them and does not ask it on the way that makes them.
Everything else I found is a wrong or missing refusal text, or an undisclosed limit. Where no two parts come close, the ends are right.

Probes: `crates/sweep/examples/r2sq_probe.rs [filter]`, `r2sq_rows.rs` (the PR's rows alone), and mutants switched by `MUT`, on
`shell/review-10930-square-r2`. The volumes come from a section oracle of mine that reads the outline alone (each kept edge's wall as a
strip along its normal, mitred at re-entrant corners). "CROSSES" is the kernel's own `topo::clearance::embedded`.

## MAJOR

**M1. A square end runs through the wall across from it.** `shell_open_at` (`shell.rs`), `first_to_stand` and `square::clear`.
DEMONSTRATED, sure.
- Body: a turned plate, radius 3, with a tapered blind pocket (floor radius 0.5, wall slope k). Its floor is opened, wall t = 0.2. The
  web under the floor is w thick. The pocket's wall leans in over its floor, so its end goes past the floor's plane, by t·sin(lean),
  into the hollow between floor and base. That hollow is only w - t deep, and nothing asks whether the end fits.

| k | w | flat hollow | square hollow | drawing (square) | tier 3 / mesh | `embedded` |
|---|---|---|---|---|---|---|
| 1 | 0.21 | 16.2999644 | 16.2193611 | 16.2889684 | ok / ok | CROSSES |
| 1 | 0.30 | 18.5166722 | 18.4360688 | 18.4429835 | ok / ok | CROSSES |
| 0.5 | 0.25 | 18.7581158 | 18.7182701 | 18.7263242 | ok / ok | CROSSES |
| 0.176 (10° draft) | 0.21 | 18.4426215 | 18.4286139 | 18.4359114 | ok / ok | CROSSES |
| 1 | 0.35 | 19.7481765 | 19.6675732 | 19.6675732 | ok / ok | EMBEDDED |

- It happens wherever t < w < t(1 + sin lean): up to 1.7 t at 45°. It is the same at 1e-9, 1e-6 and 1.37e-12.
- A mouth on a cavity's own wall does it too: a block with a conical void whose small end is opened, roof 0.21, 0.25 and 0.30
  (hollow 36.8384 for 36.9080 at 0.21).
- **This is not the known f64 gap about two curved walls.** The hollow before the cut is sound, and flat builds it. The cut makes the
  crossing.
- `OpeningShallow` is the refusal for this, and O4 says that it is given. It is asked only on the *second* way (opened faces moved in).
  With that way forced (`MUT=deep`) every crossing row above refuses `OpeningShallow`, with the right numbers ("gap 0.3, needed
  0.3414"), and w = 0.35 and 0.5 still open. So the choice of way decides between a refusal and a wrong body, against claim 6 and the
  body's "both ways give one body".
- The flat-walled twin (a bar with a leaning step) refuses `OffsetsCross`, because `moved_walls_cross` reads planes. Only where the
  leaning wall is round does nothing look.

**M2. Two ends that pass each other across a narrow mouth.** `square::cut`. DEMONSTRATED, sure.
- Body: a turned ring whose top is a flat of width g between a rounded outer rim (radius 0.5) and a 45° countersink; t = 0.2. For g
  below t·cos 45° = 0.141 the countersink's end passes through the round's. g = 0.06, 0.08, 0.09, 0.10, 0.12 and 0.14 all open, pass
  tier 3 and mesh. `embedded` says CROSSES for each. At g = 0.10 the hollow is 30.2594 and the drawing's is 30.2926. g = 0.16 is right.
- The same section as a straight bar refuses (`OffsetsCross`).
- Flat sends the user here: "A square end would have one. Recourse: open it square".
- M1 and M2 share a cause: at f64 nothing reads the cut hollow's round strips and walls against each other. The body names no such gap,
  and O4's *Not yet* about curved walls does not cover it, since there "the walls are closer than 2t" and the hollow itself crosses.

## MINOR

**m1. A small chamfer beside the mouth refuses, unlisted, with false words.** `corner` / `lay_reaches`, `SquareEndBar::Short`.
DEMONSTRATED, sure. A 6 x 3 bar (and a turned disc) with a 45° chamfer of leg 0.05 or 0.02 beside the opened top, t = 0.2, refuses.
Flat opens both. The limit is a leg under about 0.29 t, so a 0.5 mm edge break on a 2 mm wall is the case, and the GUI now starts at the
mode that refuses it. `Short` is in none of O4's *Not yet*, the body's list or a row. The words, "the ends of the walls on either side
of it take its whole length", are not what happened: the chamfer's own inner side ends above its end's foot.

**m2. Every `NoSquareEnd` ends "There is no way through yet", and mostly there is one.** `ShellError::write`. DEMONSTRATED for `Short`,
BY-INSPECTION for the rest, sure. Flat opens the slanted tube, the slid seam and the small chamfer: the PR's own rows assert the first
two. O4: "A mode that has no such place at an edge refuses, and names one that has." These name none.

**m3. A shallow drafted tray gets the wrong reason.** DEMONSTRATED, sure. Leaning walls on a tray 0.21 or 0.25 deep, t = 0.2 (or 0.3 deep
at slope 1), refuse `NoSquareEnd::Short` with "no way through yet". The reason is the depth. O4 and the shallow row promise
`OpeningShallow`, with its advice, there. Forcing the second way gives it in the pocket's case.

**m4. `OpeningShallow` is given where no end comes near anything.** DEMONSTRATED, sure. The 6 x 4 x 3 block rounded all over (r = 0.4,
t = 0.2) with a 1 x 1 x 1 box void in its middle, 0.21, 0.25 or 0.35 under the opened top, refuses: "the body is too shallow ... 0.21 m
deep". The ends stand at the rim, over a metre away. A ball in the same place opens. The way to the hollow moves the *whole* face in, and
that depth, which "shows in no answer", shows in this one.

**m5. Two opened faces that meet at one vertex never open.** DEMONSTRATED, sure. On a rounded 3 x 2 x 2 block all 48 such pairs refuse
(a flat and the ball at its corner, two rounds at one ball) at t = 0.15, 0.05, 0.01 and 0.002: 40 say `OffsetsCross`, "use a thinner
wall", which never helps, and 8 say that a reading is undecided at a margin of 9.4e-9 and advise a tighter tolerance. The 29 sampled
pairs that touch nowhere all open. O4 and the body list only faces that share an *edge*.

**m6. `NoFlatEnd` offers square where square refuses.** `ends_square` (`shell.rs`). DEMONSTRATED, sure. The row's own tray (0.35 deep,
round 0.25, t 0.2): flat says "A square end would have one ... open it square", and square says too shallow. The same for m4's body and
for the 13 of m5's pairs that I opened flat. There the two messages send a person nowhere. The function reads `n·m` at one edge, and nothing of depth, of the
other edges of that mouth, or of the edge's kind.

**m7. The second-shell limit is wider than told.** DEMONSTRATED, sure. Shelled again at 0.03: a bar with **one** leaning side, one with
**two sides leaning alike**, one with a chamfer beside the mouth, and bars with a round beside, on both sides of, or at the mouth all
refuse. The first three shell again when opened flat. The body and the row name the *uneven* cup and the block rounded *all over*. The
truth is nearer to: any mouth with a strip beside a wall that ends flat, or beside a round. Turned cups do shell again.

**m8. Rules with no row that goes red.** DEMONSTRATED by mutants, sure for the 16 rows of `shell_square_ends`. Survivors at all three ε:
the foot's part of "starts below, and has its foot below" (`starts.min(foot)`), so half of O4's "if that comes first"; the snap to the
whole thickness; the zero arm of `EndRunsOn` in `corner`. The `FootRound` arm survives at 1e-9, the one ε it ran at. The ruling check in
`between` goes red at 1e-6 alone, where its case is. No
geometric row holds `SquareEndBar::Corner`, `Curved`, `Short`, `Round` or `BesideOpen` to its reason (`Round` is only in a text fixture).
O4 states most of them as behaviour.

**m9. `demos/tour/tests/klein.rs` is not formatted at the frozen head.** DEMONSTRATED, sure. `rustfmt --edition 2024 --check` gives
three differences there, and none at the merge base. The push hook refused my branch for it, and `ci.yml`'s tour step (`cd demos/tour &&
cargo fmt --check`) should go red. The body says "fmt and the gates, on both". One commit of my branch formats the file, only to push.

## NOTE

- **n1.** "No wall is thinner at its end than its thickness" is not true of a wall *next to* a small chamfer. With a leg of 0.4 t the
  upright wall's top is 0.8 t thick, since the chamfer's end cuts across it: the hollow is 0.00288 larger than the union of the walls,
  just the missing triangle. From a leg of 0.29 t to 0.5 t it is between about 0.6 t and t. The letter of O4 allows it. DEMONSTRATED, likely.
- **n2.** `SquareEndBar::Edge` says "neither straight nor round". `lowest_foot` also gives it for a straight edge whose wall twists, for
  a circle on a spline wall, and for any narrowing edge of a spline opened face. BY-INSPECTION, likely.
- **n3.** `STARTS_AT`'s doc (`viewer/src/shelltool.rs`): "the mode that has a place to end at any edge of an opening". An elliptic edge
  has none, and flat has one. BY-INSPECTION, sure.
- **n4.** `moved_walls_cross`'s doc says that every face of the cavity is "its own inward offset, bounded by the corners those doors
  solved". The cut runs first now, so strips are among them. BY-INSPECTION, sure.

## The claims

1. **Ends as O4 says**: fell. True where nothing is near (70 hand-made sections opened right, and 111 of 111 random ones that opened in
   the last run). M1 and M2 break it, and n1 breaks its last sentence.
2. **No wrong body**: fell (M1, M2). Held for a groove between two mouths, both sides of a chamfer or a round, opposite ends, bar mouths
   of 0.05 to 0.5, and shallow trays.
3. **Flat as it was**: not settled. By reading, `cut` returns before any write and `ties` is empty. I ran no main-side binary.
4. **Refusals**: fell (m1 to m6). No panic in any set tried: over 300 openings of one or two faces on the rounded block, and all bars.
5. **Corners**: held on the PR's rows and on mine. The swapped step goes red. I made no new body for an ellipse or hyperbola.
6. **Two ways**: fell (M1). Elsewhere it held: 51 random bodies that open the default way open the same with the second forced.
7. **Names**: held by inspection only. The three roles are appended, and the `held` count is per kind, which `EndCorner` needs. m5 keeps
   one vertex from being two mouths' corner. Arena order and stored names: not run.
8. **What follows**: the extent fell (m7). STEP, split, union and measure: not run beyond the PR's rows.
9. **Rows go red**: direction (11 of 16 fail), height (15), the step (2), the undecided arm (1), either way forced (1 and 7), `clear`
   (1). Survivors are in m8.
10. **The three ε**: my rows for pockets, narrow bars, sinks, trays and two mouths give the same answers at each, M1 and M2 included.
11. **Callers**: held by inspection, with n3.
12. **The text**: fell. O4 leaves out `Short`, m5 and M1/M2. "Moot: nothing leaves the body" for *an end runs through another part of
    the body* (r1 M1, M2; r2 MAJOR 1) is untrue: the end stays inside the body and still runs through another wall. That is M1.

## Deviations

- Disclosed: elliptic edge, slid seam, shallow tray, second shell (extent understated), faces that share an edge.
- Silent: M1, M2, m1, m4, m5, and m6 at 1e-9. The body's "all 189 open square" is of its sample, and the row's own tray is outside it.

## Rubric

- Idiom and structure: **3**. The read / cut / join split is clear and typed. The depth check hangs on one of two ways, which is M1.
- Test quality: **3**. Closed forms, meshes and band rows are strong and go red. One row alone puts anything near an end, and five of the
  seven reasons have no body.
- Doc and comment honesty: **3**. Candid on what it found. The "moot" rows and the two-ways claim were not tried where they fail.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Not Q6's registers, and Q8 only for `shell.rs` and `outline.rs`.

**The two that matter most:**
1. **Q1, sure.** `ends_square` (`shell.rs`) and `lowest_foot` (`shell/square.rs`) both answer "has this edge a square end?", by
   different readings: three points of `n·m` under `SquareEndInside`, against the start and the foot under `StripStands`, with the edge's
   kind. m6 is that drift. The offer could ask the module that builds the end.
2. **Q7, sure.** "How deep it goes shows in no answer" (module doc of `square.rs`) is an invariant held by prose. Depth shows in m4's
   refusal and in M1's missing one. Whether an end is clear of the body is a question about the strip, and it is asked of a face that was
   moved for another reason.

Others:
- **Q1, sure.** `EndEdge` names two things: `topo::EndEdge` (an edge of an end, in the result) and `square_end::EndEdge` (the edge that an
  end stands on), and `square.rs` works between the two.
- **Q1, sure.** `square.rs` mints `start`, `edge_of`, `next_of`, `mate_of` and `ahead`. `outline.rs` has its own `start` and an `edge_of`
  closure, and `shell.rs` gains `face_across`, which is `face_of_linked(mate_of(..))`. The class is small half-edge walkers for each file.
  The body calls it "carried over in part".
- **Q5, sure.** `lowest_foot` gives the *deepest* foot (`reduce(T::max)`) or the middle's, and `None` for "flat". Its name and first doc
  line say neither.
- **Q2, likely.** `Ends::stays` / `any`, the `(bool, bool)` into `first_to_stand`, and three comments between them carry one three-way
  choice (stay, go deep, only deep). A tuple of flags "one at least" of which must hold is an enum in prose.
- **Q7, likely.** `first_to_stand` drops the first way's refusal. The user then reads the second's, which can be about a depth that they
  never asked for (m4).
- **Q7, likely.** `strips` is over 200 lines under an `allow(too_many_lines)`, with `starts`, `stops`, `stepped` and `charts` as
  parallel vectors indexed by corner, and `stops` rewritten in the walk. It was the hardest part to check.
- **Q3, likely.** `a_shallow_tray_with_a_round_edge_refuses` is the only row on clearance, and it is a tray that takes the second way, so
  it could not show M1.
- **Q2, unsure.** O4's new sentence "Where flat has no one place to end, the refusal says so (`NoFlatEnd`), and to end the walls square
  where that has one" does not parse on a first reading.
- **Q4, likely.** The module doc of `square.rs` has a line of about 125 columns ("Then its mouth is cut to where ..."), left by an edit.

## Executed, and not

- Executed: the probes (control, boss, void, pocket, narrow, chamfer, shallow, sink, two, under, tray, pairs, touch, again, fuzz) at
  1e-9, and seven of them at 1e-6 and 1.37e-12. The PR's 16 sweep rows: 16 of 16 at 1e-9, 1e-6 and 1.37e-12. Thirteen settings of `MUT`,
  one of them none. The random bars: 130 cases to the end at one seed. Two longer runs were cut off by their time limit, one with only
  differences of 1e-4 or less from my faceted arcs, and so printed no tally.
- The mutant binary with `MUT` unset gives the frozen head's
  answers on the rows that I ran on both. Binaries differ by checksum.
- Not run: topo's unit tests; editor-core, step-import, Python, viewer and tour rows; a main-side comparison (claim 3); names under a
  permuted arena or an edit (claim 7); cost; the interval lane.
- I saw no other review and nothing on the isolation list, beyond the PR body's own table of old findings.
- Start 2026-12-30 00:59 UTC, end 02:32 UTC, of which about 45 minutes were clone and queue.
- Tokens: input missing, output missing, cache write missing, cache read missing.
