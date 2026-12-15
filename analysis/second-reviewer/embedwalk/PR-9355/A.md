# Review r1 of PR #9355 (`embedwalk/lune-meridian`), frozen head `67e1d0259b`

## Verdict: APPROVE-WITH-FIXES

I found no unsound answer. Every falsification row I wrote answered the sound way, and a whole sweep over an overlapping two-face body did not hold. The fixes are pin gaps and stale docs: no row exercises the distance-path site, ten soundness-bearing checks survive mutation, and two module docs are now false by implication.

## Claims

| # | Claim | Result | How |
|---|---|---|---|
| 1 | Soundness | Not broken | DEMONSTRATED, run 49491620911, plus inspection |
| 2 | One sphere as values | Holds in code; pinned for radius only | BY INSPECTION; survivor DEMONSTRATED, run 49491850989 |
| 3 | Cluster width and column check | Holds, modulo premise P | BY INSPECTION |
| 4 | Gate cannot mask a crossing | Holds in code; mostly unpinned | BY INSPECTION; runs 49491850989, 49491715577 |
| 5 | Pins not vacuous | Walk row is real; eight mutants confirmed; eleven survivors | DEMONSTRATED, runs below |
| 6 | Census | Counts match | BY INSPECTION |
| 7 | Docs say what the code does | Two module docs stale, one wording overstatement | BY INSPECTION |

**Claim 1 detail.** Run 49491620911 is "failure" only because my dump test panics on purpose; all 12 assertion rows passed.
- **Hand-stated frontiers** (`one_sphere_meets_on_shared`):
  - an unshared meridian one turn back, on either face, refuses;
  - an unshared meridian three turns on refuses;
  - two faces overlapping a turn apart refuse;
  - the north pole is conceded only where the vertex is shared, and refused where it is a vertex of one face only;
  - the south pole of one face only refuses;
  - a latitude line in the band refuses;
  - cells 5e-15 past the pole with no shared pole refuse, including the fold onto the opposite meridian;
  - a pole-to-pole meridian with the north vertex unshared refuses.
- **Real lune body** (`one_sphere`):
  - two copies of the lune at the south and north pole are not read;
  - one face against itself is not read;
  - the north-pole pair and five seam-copy variants (u = 0.3 and 1.9, b or a moved by ±1 or −2 turns) all read true.
- **Whole sweep, overlapping body**: the lune sheet with the second face's sense not turned has both faces placed `In` at u = 1 and `Out` at u = 2.6. `Sweep::run` gives `Refused(Uncertified { arm: SecondOrder })`, not `Holds`. The properly turned sheet gives `Holds` with 0 splits and 1 certified pair.
- **Tilted lune**:
  - at tilt 1e-9 and 1e-13 the rows are marked `Meridian` and the 1.9 pair is refused;
  - at 1e-16 it is read;
  - at 0.3 the rows are 128 `Row` boxes.
  - I infer, without having printed the mark's `u`, that the refusals at 1e-9 and 1e-13 come from the cluster-width check at `injective.rs:4275`.
- **Not tried**: a body with faces sharing only part of a meridian, or a shared edge that is not a meridian on a real body. These were covered only by hand-stated frontiers and inspection.

**Claim 2 detail.** `geom::Frame::v_ref` is derived as `axis × u_ref` (`crates/geom/src/frame.rs:131`) and `Surface::Sphere` has no orientation field, so origin, axis, `u_ref` and radius determine the chart function.

**Claim 4 detail.** Only `Outcome::Split` is overridden (`clearance.rs:2652`); `Refuse`, `Cusp` and `Certified` pass through. Both sites are behind `self.injective`, which is `same_body` with no motion (`clearance.rs:1876-1880`), so the edge, vertex and face key comparisons are within one body.

**Claim 6 detail.** I counted the new reads by hand:
- `injective.rs` +10:
  - `boxed`, 4;
  - `s.hi`, `n.lo` and the two twins, 4;
  - `copy`, 2.
  - Each is behind an `is_certified()`.
- `clearance.rs` +2: `one_sphere_value`'s `bits`.

The lane's census run 49473086204 was on `711d4dbc5e`, not the final head; the later commits touch only test code and `work/`.

## Findings

**1. MINOR — the distance-path site has no pin.** `clearance.rs:2797`. With that line deleted, all 11 rows of `one_sphere_rows | pole_part_rows` stay green. DEMONSTRATED, run 49491715577. This is the site the row's own trace says matters most: the pair at the budget is on the distance path, and 10,075 of the traced splits are distance splits. Its placement after `parted_on_faces` is correct BY INSPECTION only.

**2. MINOR — ten soundness-bearing checks survive mutation together.** All ten applied at once leave all 11 rows green. DEMONSTRATED, run 49491850989. Each mutant only relaxes a refusal, so each survives alone too.
- **(a)** `injective.rs:4205`: the north-pole clause of step 2 dropped. The PR pins only the south pole.
- **(b)** `clearance.rs:3322-3324`: the origin, axis and `u_ref` comparisons dropped. Only the radius is pinned, so "frame and seam" in claim 2 has no row.
- **(c)** `clearance.rs:3279`: the capped-cell and same-face gates dropped.
- **(d)** `clearance.rs:2652`: the site widened to override `Refuse` and `Cusp` as well. "A departure refusal stands" has no row.
- **(e)** `injective.rs:4223`: the pair ladder restricted to k = 0.
- **(f)** `injective.rs:4241`: the mark ladder restricted to j = 0. Turn copies have no row.
- **(g)** `injective.rs:4192-4193`: the latitude condition on a pole joint dropped, so any shared vertex counts as a pole.
- **(h)** `injective.rs:4303`: the `inside` station check dropped.
- **(i)** `injective.rs:4043`: the closed-form meridian slack widened to 0.5.

My probe rows for (a), (e) and (f) pass on the head and would serve as pins.

**3. MINOR — `sphere_frontier`'s closed-form and latitude-line arms are run by no row.** `injective.rs:4029-4065`. Every PR row that goes through `sphere_frontier` uses the untilted lune, whose rows are `Iso` held in `u` (dump, run 49491620911). The hand-stated rows bypass it. So the `Row` boxes, the 64-piece hull and the latitude line are unpinned; (i) above is one symptom. `lune_tilted` already exists in `pole_part_rows` and produces these marks.

**4. MINOR — two module docs are false by implication.**
- `clearance.rs:100-126`, *Where a verdict is loose*: "The pair is parted only where the hulls' gap is decided `Positive` at the band". The new distance-path arm sets `Reading::Clear` with no gap decided, for two faces at distance 0.
- `injective.rs:24-70` and `:72-78`: *The arms* lists monotone, departure and second order. *The ε concessions* says "seven places" and that `few_ulps` grants are all listed there (`:2448`). The one-sphere reading is a fourth certificate on the touching path, and its cluster and polar-sliver concessions are not listed.
- No DESIGN.md or `crates/topo/README.md` clause is contradicted. I checked README:271-275 (`declared_chart`) and grepped both for the sliver and concession vocabulary.

**5. NOTE — "a few ulps" is modulo P.** PR body, the row's new section, and the reader's summary sentence (`injective.rs:4141`). The columns are argued from the rows, while the door decides against the 3-D edges at the band. So the real worst case is the joint concession, `4ε` in metres, which near a pole is a large part of a turn of azimuth. Step 6 does say this; the summaries do not. Same premise as `sphere_pole_slivers`. BY INSPECTION.

**6. NOTE — `one_sphere_value` asks `is_certified()` but does not require it.** `clearance.rs:3319`. Two uncertified or NaN enclosures with equal bits compare equal. This is harmless today: the reader never reads the frame, and `window_of` refuses uncertified carriers. But the census note counts these as "reads that ask". BY INSPECTION.

**7. NOTE — the walk row is not vacuous.** With the touching-path guard forced false, the row goes red at the walk assertion (`splits: 1, certified: 0`). DEMONSTRATED, run 49491707998. All eight of the lane's mutants are red on their named rows, confirmed from the lane's logs. The witness table is also confirmed from runs 49469728242 and 49475165820, though the "head" probe there was `ffb9f80c6c`, not the final head.

**8. NOTE — the census note omits the pole latitudes.** `certified_endpoint_census.rs:882-884` names "the turn copies and the twin latitudes" but not the two reads `s.hi()` and `n.lo()`. They are asked; the count is right.

**9. NOTE — "12 rows green" needs the slow set.** The same filter without `slow=true` runs 11.

## Style

Questions exercised: Q1 (prose and constants grep over the diff and touched areas), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only partly: I read the touched regions, the `injective.rs` module header and `LocalMemo`, not the 56,800-line file end to end.

- **S1 (Q1, sure).** `injective.rs:3993` against `:3931`. `sphere_frontier` is `pole_boxes` again: the same `boxed`, `free`, span check and piece loop, plus the `Iso`-in-`u` arm and kinds. The boxes are now derivable from the marks, but both stay. Its doc says "as `pole_boxes` refuses it", yet it reads the one row `pole_boxes` documents as unread.
- **S2 (Q1, sure).** `injective.rs:4157-4181` against `:3848-3876`. Step 1 (pole latitudes, twin latitudes, `south`, `north`, the order check) is `sphere_pole_slivers`' preamble line for line. `copy` (`:4211`) is a second spelling of the `apart` closure (`:3900`).
- **S3 (Q1, likely).** `clearance.rs:3305` against `chart_region.rs:2606` (`declared_chart`, `surface_bits_equal`, README:274).
  - The project already has a "do two faces share one chart" gate: one surface key, or bit-identical descriptions through an exact comparator where NaN never equals.
  - `one_sphere_value` is a second one, on the lifted enclosures, without the key shortcut or the NaN rule.
  - The lune's two faces share one surface key.
- **S4 (Q1, sure).** `clearance.rs:2655-2662` against `:2787-2793`. The touching-path closure is the distance path's `off` closure again.
- **S5 (Q1/Q7, likely).** `clearance.rs:12519-12585`. `walked` hand-builds a 16-field `Bound`, the fourth such in the test modules (`:10804`, `:10871`, `:12127`). My `Sweep::run` probe needed 15 lines for the same windows. I would look for this class across the other three.
- **S6 (Q5/Q2, likely).** `clearance.rs:3262-3288`. `one_sphere` handles `placed` and documents the question carrier "moved by the one motion". Under `injective`, `placed` is always `None` (`:1876` debug assert), so the second `one_sphere_value(ox, oy)` is dead. The function compares face, edge and vertex keys, which mean nothing across two bodies, and nothing in it checks `injective`; only the callers do.
- **S7 (Q4, likely).** Three docs name their readers and now miss one:
  - `clearance.rs:1448-1455`: `BoundReport::across` is documented as departure certificates. It now also counts one-sphere certificates.
  - `:5389-5403`: the list of readers of a cell's bare rectangle omits `one_sphere`.
  - `:5647-5650`: `Off`'s doc names `LocalMemo::poles` as its reader.
  - I read these as rotted docs, not drifted code.
- **S8 (Q2, likely).** `injective.rs:4083-4146`. The reader's doc is 64 lines of argument over about 150 lines of code. Its step numbers are repeated in the PR body and the row, and only two comments in the body (`// Step 1.` and so on) tie them to the code.
- **S9 (Q3, likely).** `clearance.rs:12578-12636`. The positive row asserts `read` twice before the walk, so any mutant that breaks the reader hides the walk assertion. That is how the lane saw "the walk goes on" red in all eight mutants without learning anything about the walk. The walk needs its own test.
- **S10 (Q7, unsure).** `injective.rs:3971-3983`. `Meridian` marks take their `v` from the joints' hull, not the pieces' boxes. This is right for a monotone row, but nothing checks it, and the slack test at `:4043` is all that keeps a bulging row out.
- **S11 (Q7, unsure).** Two test modules are both named `one_sphere_rows` (`clearance.rs`, `injective.rs`), so a filter on the name cannot select one.
- **S12 (Q6, sure — nothing owed).** The narrowing to a sphere and the witnesses' residue are both scheduled by the open row's dated "Owed" section and by `the-pole-sliver-reading-stops-at-a-sphere-cell-reaching-its-pole`.

## Runs

Mine (hosted `probe.yml`, `topo`, default ε):

| Run | Branch | Result |
|---|---|---|
| 49491620911 | rows | 12 rows pass; dump panics by design |
| 49491707998 | m1, touching site off | walk row red |
| 49491715577 | m2, distance site off | all green |
| 49491850989 | surv, ten relaxations | all green |

Lane runs I read: 49482266935, 49482270962, 49482275646, 49473090157, 49473094540, 49473097936, 49473101541, 49473105262, 49473109272, 49473113215, 49473116807, 49473086204, 49469728242, 49475165820.

## Housekeeping

- All four probe branches (`embedwalk/review-9355-r1-{rows,m1,m2,surv}`) are deleted, and the workspace is removed (`rm -rf`, a partial clone).
- Nothing was posted to the PR. It has no comments or reviews, so no foreign comments.
- `python3 scripts/work.py lint` passes at the head.
- No local builds.
- Usage: tokens unknown; about 1 h 40 min wall, roughly 45 min of it waiting on queued hosted runs.
- My probe commits carry a generic author name and no personal identifier.
- Two of the four commit messages have the trailers run into the subject line; the branches are gone.