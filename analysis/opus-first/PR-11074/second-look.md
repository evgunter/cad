**No wrong body found at the new head.** The self-crossing `∪` I reported now refuses.

# Delta check of PR 11074 at `7428f3775c` / `e65eb2e17d`

**Verdict: APPROVE-WITH-FIXES.** All findings are MINOR or NOTE. Two matter most: the `∪` gate misses a piece that is swallowed flush (D1), and near-touching unions that main builds now refuse, which no row or test says (D2).

The scene batches ran at `7428f3775c`. The planted faults and near-wall runs used a build with `e65eb2e17d` merged in. The base is `9e4c0fc6a0`.

## The old findings

| Finding | State |
|---|---|
| N1: wrong body from `∪` | **Cured.** All three scenes refuse `SolidsOverlap`. 211 drawn unions that the base builds wrongly also refuse now |
| N2: three cuts main builds | **Cured.** They build 36, 4.0 and 22, each right |
| N3: order of a cut's tool | **Mostly cured, the rest filed.** 6 of 500 poses still build in one order and refuse in another (16 before). Never two answers |
| N4: `SolidsOverlap` where main was right | **Cured as asked.** The row gives the counts for cuts and meets. It gives none for `∪` (D3) |
| N5: undecided pairs near ε | **Stands, now disclosed.** The refusal says that the pair was not read |

## Counts

**Brick batches, f64, 9,700 scenes at both heads** (`−`, `∩`, `∪`; flush, loose, mixed, shaped, a few ε apart):

| Verb | Right at both | Right only at the head | Base right, head `SolidsOverlap` | Base right, other refusal |
|---|---|---|---|---|
| `−` | 3139 | 1643 | 32 | 1 (`ToolFuseRefused`, near ε) |
| `∩` | 915 | 32 | 13 | 0 |
| `∪` | 270 | 7 | 5 | 0 |

- Two near-ε cuts disagree with my oracle on solid count, over gaps under 1 ε. The base answers the same.

**Unions, 7,100 more scenes at both heads.** 4,600 are general batches (binary and n-ary, 1–4 solids a side). 2,500 are crossing bars against caps, L-joins, sleeves and plugs. My oracle classes each one:

| Class | Head | Base |
|---|---|---|
| Joins two overlapping pieces | 571 `SolidsOverlap`; 4,543 another refusal, which the base gives too | Of the 571: 211 wrong, 79 right, 281 refuse |
| The same class, but the head builds | 6 with the right material (D1), 4 where `t` lies inside both pieces (D5) | 3 of the 6 right; the same 4 |
| Joins one or none | 1,437 right; 339 refuse | **No scene that the base builds right is refused** |

- One n-ary union panics on `unreachable!` in the holdings check, at both heads (my old N6).
- **Orders of an n-ary union:** 520 poses, up to 6 orders each. None gives two answers, and every pose that must refuse does so in every order tried. 10 poses build in one order and refuse in another (8 `Pieces`, 2 `CarryRefused`). I did not run those on the base.
- **ε 1e-6:** 1,439 scenes, identical to f64.
- **`Interval`:** the same scenes. All 489 union scenes agree. 26 of 950 cuts and meets refuse where f64 may build (D4).

## New findings

**D1. MINOR, DEMONSTRATED, sure. The `∪` gate misses a piece that lies wholly in the other operand and flush with its skin.**
- **Where:** `fuses_no_overlap`, `crates/topo/src/boolean/ops.rs:1123`.
- **Scene:** `t = 0..4 × 0..4 × 0..4`, `p = 1..3 × 1..3 × 2..4`, `q = 2..6 × 1.2..1.8 × 3..3.5`. `t ∪ (p ⊔ q)` builds one solid of 64.6. Move `p` to `1..3 × 1..3 × 1..3`, clear of the skin, with `q` at z 2..2.5, and it refuses.
- **Cause, by reading:** the holdings say that a face of the result holds `p`'s face, so `p` is not "gone". `CameFrom` follows only faces that survive, so `p` is not "joined". Neither test asks about the pair.
- **Effect:** the material is right, and I see no way for it to be wrong here, since all that `p` shares lies in `t`. But the overlap is decided away without a word, against `[topo.one-run]`. 6 of the 7,100 drawn unions, and 3 by hand.

**D2. MINOR, DEMONSTRATED, sure. Unions of near-touching round pieces that main builds rightly now refuse.**
- A block and its coin joined by a strap, `SolidsOverlap { unread: Some }`: at 20 ε all 8 pairs that the base builds, at 50 ε 2 of 8, at 100 ε none.
- The base's bodies pass `validate_pseudomanifold`.
- `a-cut-by-two-round-pieces-that-nearly-touch-refuses-unread.md` speaks only of a cut, and no test pins the union.

**D3. NOTE, DEMONSTRATED, sure.** 84 drawn unions that the base built with the right material now refuse. The rule asks for that, but the tracker row's cost paragraph counts only cuts and meets.

**D4. NOTE, DEMONSTRATED, sure.** At `Interval`, 26 cuts refuse `ToolFuseRefused` (`Holding`, `Unread(TouchUndecided)`).
- The base builds 1 of the 26 and refuses the other 25, so this is one regression: `30..`-volume scene `tllat200-279` of my batch.
- At least one scene that built at my last head is among them. That suggests main's changed overlap reader (`overlap.rs`) as the cause, not this delta (likely).

**D5. NOTE, DEMONSTRATED, unsure whether it breaks the rule.** Where `t` lies wholly inside both overlapping pieces, the union returns `p ⊔ q` as it was. If `t` sticks out of both, it refuses. The base does the same. Leaving both pieces standing seems defensible, but the README does not cover it.

**D6. MINOR, BY-INSPECTION, likely. The recourse is wrong for a union.** `SolidsOverlap` tells the reader to "act on each piece in turn, and assemble the results" (`mod.rs`, near l. 7870). For a `∪` that gives `(p ∪ t) ⊔ (q ∪ t)`, which holds `t` twice. Uniting the two pieces first is what would help.

**D7. NOTE, DEMONSTRATED, sure.** One cut now refuses `LineageRow`, "this is a kernel defect" (it was `JoinDesync`; the base refuses `VertexReadTwice`): target `0..3 × 1..6 × 2..3`; tools `1..4 × 1..3 × 0..4`, `2..4 × 1..2 × 3..5`, `2..5 × 1..2 × 1..4`. Material 11.

## Planted faults

Run on two `topo` suites (`a_boolean_of_overlapping_solids`, `a_vertex_through_a_declared_seat`) and two `sweep` suites. I did not run the `topo` unit tests.

- **G9, F6, G3 and G7 all turn a row red now.**
- **Seven of my eight faults in the `∪` gate are red**, as is the whole gate switched off:
  - joined pairs ignored, gone pieces ignored, every pair asked;
  - the rest arm dropped, undecided pairs passed;
  - either operand skipped.
- **Also red:** a record forwarded by key alone, edge ends ignored, and both arms of the seat-and-touch refusal.
- **Four survive, and none changes any of 3,118 scenes:**
  - U8: `CameFrom::joined` ignoring a face that several solids became;
  - V2, V4, V5: in `Through::whole`, the `many_edges`, "holds that face alone" and "same bounding edges" conditions.

The face branch of `whole` is close to unpinned: V4 and V5 each remove one of its two conditions.

## Time

| Union, 40 solids | Head | Base |
|---|---|---|
| Apart, all joined | 4480 ms | 4151 ms |
| Touching or overlapping, all joined | refuses | refuses the same |

At 20 solids: 780 ms against 735 apart. The n-ary form takes 745 against 842 apart, 579 against 544 touching, and 908 against 1034 overlapping. These are single runs on a shared machine, so differences of 10% mean little.

## The change `7428f3775c..e65eb2e17d`

**Is the ground true at the base? Only for two of the eleven pairs.** I ran all eleven at the base, sunk 20, 100 and 1,000 ε into each other:
- **Two build a crossing cavity** that `validate_pseudomanifold` refuses: the taper of 3e-4, and the round coin in a cone's hole.
- **The other nine refuse `ResultInvalid`.** At a gap of 20 ε the base builds all eleven, valid. So for those nine the base told the gap from the overlap, and "It was luck and not a reading" is too strong. The ground also fails for the interlocking pair, which was never tried sunk.
- The row's narrower statement, that the two slow cones build when sunk, is true. Refusing the nine is still a loss that the row should call one.

**Do the rows still pin the seat question? In part:**

| Row | Still pinned |
|---|---|
| `a_seat_on_two_carriers_that_the_faces_never_leave_refuses` | The six turned coins, by the strap. The tapers of 3e-3 and 1e-3 do refuse as a rest, but the row would accept `Unread`, and any refusal once strapped. Asserting them would pin them. The three slowest are not pinned: the strap refuses there for another reason |
| `two_near_walls_on_two_carriers_are_joined` | Weaker: 100 ε in place of 20. A seat reader that took walls 20 to 99 ε apart for a rest would pass |
| `a_coin_too_close_to_call_refuses_by_its_margin` | Yes, by the strap |
| `a_wall_that_interlocks_…_is_no_rest` | **No.** The refusal comes before the run, so the seat question is never asked. The name claims what the row cannot show |
| `two_near_walls_that_cross_are_not_left_standing` (new) | A fair guard. Today all of its pairs refuse, so the check inside never runs |

A strapped pair at 20 ε could pin the seat reader again: by the code the gate runs first, and `SolidsOverlap { unread }` in place of `JoinedRestUnread` shows that it passed the pair. All of the file's near-wall and seat rows pass at the head.

## Style

1. **Q4, `an_op_never_joins_…rs:1222`** (sure). "is no rest" names something that the row no longer tests.
2. **Q5, the `SolidsOverlap` text in `mod.rs`** (likely). One sentence covers a cut, a meet and a union ("hold what each of them leaves, or fuse the two"), and the reader has to pick which applies. The recourse fits two of the three.
3. **Q1, `ops.rs:1123`** (likely). `fuses_no_overlap` works out who was joined from two records, the holdings and `CameFrom`, which disagree on a face held through the other operand's copy. D1 sits exactly there. Its comment states the "no face left" rule as complete.

## Branch

`bypiece/review-11074-cq8z4`, commit `893afabfd65ee261e504ebca1302f3b9f13d407e`, pushed. In `crates/sweep/tests/rev_c_data/`:
- `hole.tsv` holds the D1 scenes;
- `uni.py`, `genu.py` and `permu.py` hold the union oracle and generators;
- `mut2.py` holds the faults;
- `near_base.txt` and `near_head.txt` hold the near-wall answers.

The target directory, the base worktree and the binaries are deleted.

## Not reached

- **Curved unions**, beyond the eleven near-wall pairs.
- **Documents:** I did not rerun the doc probes at this head.
- **Unions where pieces touch as well as overlap:** only what the flush batches drew, most of which refuse on flush corners (`VertexReadTwice`), and the PR's own rows.
- **The base's answers for the n-ary order poses.**
- **Full `topo::all` and `sweep::all`**, and main's own changes that came in with the merge.
- **Hosted checks:** at `e65eb2e17d` the only one is `merge ref`, which failed.

