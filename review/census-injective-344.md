# Review: PR 8843 (`embedcorner/census-injective-344`, head `990c53f8e5`)

Correctness lane (the five claims), then the style lane
(`docs/prompts/reviewer-style-lane.md`). Base checked: main `2d4c4270f`.
Method as in PR 8827's review (`review/census-injective-341.md`): run the census
binary on the head, then again with only `injective.rs` swapped.

## Correctness

**C1. The dot read is not decided while uncertified: holds (sure). But the PR's
argument covers only one branch (see S1).**

- **The false branch is a refusal, not a verdict.**
  - `join_smooth` (`injective.rs:9733`) has one production caller, `join_of`
    (`injective.rs:9712`). A `false` makes `join_of` return `None`.
  - `join_of` has one production caller, `curved_walls` (`injective.rs:7622`). It
    passes that `None` as `corner` to `present_curved` → `present_curved_as`, with
    the same `near_edges` and `near_vertices`.
  - `join_smooth` runs only after `vertex_alone` returned `Some`. That requires
    `near_edges` empty and `near_vertices == [v]` (`injective.rs:9677-9678`).
  - So in `present_curved_as`, `zeroed = corner.is_some_and(..) || sharing(..)?`
    (`injective.rs:8257`) calls `sharing`. There `shared` is false and
    `near_vertices` is not empty, so it returns `Err(Unpresented::Local)`
    (`injective.rs:7965`). The `?` propagates that refusal.
  - Nothing before line 8257 returns `Ok`. On a `false` join, the cell is
    refused `Local` (split smaller), whatever the dot said.
- **A poisoned or wide dot cannot cause a wrong decision.**
  - A wide dot whose `lo() ≤ 0` while the true value is positive costs a
    certificate, never soundness. It takes the refusal above.
  - A dot below `Def` whose `lo() > 0` reaches `decide`. The dot is only `*` and
    `+` of the six components (`linalg/vec.rs:623-625`), and those operations
    never lower a decoration below their operands' minimum. So an uncertified dot
    means some component is below `Def`.
  - The cross product (`vec.rs:635-641`) reads all six components. `norm`
    (`vec.rs:654`) and the product with `chord` keep the minimum. So
    `Margin::of(sine * chord)` is below `Def`.
  - `Interval::sign_within` then returns `Err` (`interval.rs:1496-1503`).
    `matches!(.., Ok(Sign::Zero))` is false, which takes the same refusal.
- **No row can red without the ask.** With an `is_certified()` ask, and without
  one, `join_smooth` returns the same value on every input: an uncertified dot
  gives `false` either way. So no mutant row is owed, and the PR is right not to
  add the ask.

**C2. The two `mid_param` reads take a certified span: holds (likely).**
- `join_smooth`'s `e` is `b.edges.get(ei)` with `b = piece.boundary`
  (`injective.rs:9709`, `7622`).
- C1 of PR 8827's review established that every production `Rim::arc` comes
  from `boundary_of`'s `certified_lift`. `posed_boundary` still copies `arc`
  unchanged (`injective.rs:5313`).
- The only other callers are test rows (`injective.rs:53066-53068`, `53083`,
  `53197`, `53204`).
- The read only places the point that scales the margin (`chord`). See S6.

**C3. Attribution: holds (sure).**
- I built the census once and ran it three times. Only `crates/topo/src/injective.rs`
  was swapped in the head's tree:

  | `injective.rs` from | census reads |
  |---|---|
  | `43746c1491^1` | (341, 117) |
  | `43746c1491` | (344, 117) |
  | PR head | (344, 117) |

- The production diff of `43746c1491^1..43746c1491` adds exactly two endpoint-reading
  lines, both in `join_smooth`: the `mid_param` line (2 reads) and the dot (1 read).
  The third hit is test code.
- Since 8191, `injective.rs` has changed only by this PR's five comment lines.

**C4. Count and prose: holds (sure), with prose nits (S2, S3).**
- The census on the head reads `("crates/topo/src/injective.rs", 344, 117)`, which
  matches the pin.
- Of the 63 roster rows, the only one where the tree and the pin differ is `clearance.rs`.
- The diff in `crates/` is the pin (`certified_endpoint_census.rs:835`), two prose
  edits (`:862-864` class (1), `:868` class (2)) and the two site comments
  (`injective.rs:9749-9750`, `9754-9756`).
- The site comments say what the prose says, and both have the gap S1 names.

**C5. CI: holds (sure).**
- On the head, the census reds only on `clearance.rs`: (67, 20) against (65, 20).
- That is EMBEDWALK's red. It is on main, and this PR's own issue file defers it to
  `work/embedwalk/main-red-the-endpoint-census-reads-clearance-at-73-against-71-since-thin-torus.md`.
- `work.py lint` is ok.
- Hosted run 48471105351, job `test (kernel)`, on head `990c53f8e5`, has one
  FAIL: the census, slow set. Its only differing roster pair is `clearance.rs`
  (67, 20) against (65, 20). Every other nextest run in the job passes.
- `lint`, `corrupt input` and `mesh budget meter` are green. `gate ok` is red
  only because of the kernel job.

## Style

Questions exercised: Q1 (other `lo() > 0.0` reads in `injective.rs`), Q2 (the
site comments against the code), Q3 (the `join_smooth` and `join_of` rows), Q4
(who depends on `false` meaning a refusal), Q6. Q5 was light: I read only
`join_smooth`'s and `join_of`'s docs. Q8 was partial: the file is about 53k
lines, so I read `join_of`, `join_smooth`, `sharing`, `through_of` and the head
of `present_curved_as`, not the whole file.

- **S1 (likely).** The argument written down covers the branch that is not the risk.
  - The site comment (`injective.rs:9754-9756`) and the class (1) prose
    (`certified_endpoint_census.rs:862-864`) argue only `dot.lo() > 0.0` true:
    then `decide` refuses an uncertified margin.
  - When the dot is false, `decide` never runs. That branch is safe for a
    different reason that neither text states. `vertex_alone`'s precondition
    (`injective.rs:9677`) holds near the call, and `sharing`'s refusal
    (`injective.rs:7965`, used at `8257`) depends on it. That is three functions away.
  - So a `false` is a refusal only because `present_curved` happens to refuse a
    `None` corner beside a lone vertex. Nothing at `join_smooth` says the
    function's `false` must stay a refusal. The doc (`injective.rs:9725`) reads it
    as "the two … opposed", a fact, where it means "opposed or undecided".
  - A future caller that took `false` as "not G1" (for example, to choose
    another reading) would turn the uncertified dot into a verdict. The census
    would not move.
- **S2 (likely).** `join_smooth`'s dot is filed under class (1), "BEHIND AN ASK
  WHERE THE VALUE WAS MADE" (`certified_endpoint_census.rs:850`, `862`).
  - It is not behind any ask. Its safety is that the read is subsumed by a
    `decide` on a value that is not the read itself.
  - The `away_product` entries beside it at least read a value that asks. This
    is a fourth argument shape filed in a class named for a different one.
  - The class headers are drifting from their members. Other subsumption
    entries in other rows of the roster would be where to look.
- **S3 (sure, trivial).**
  - In "not opposed (1) is conjoined" (`certified_endpoint_census.rs:862`),
    the "(1)" is a read count. In a paragraph whose class headers are "(1)" to
    "(4)", it reads as a class label.
  - Lines 862 and 868 run well past the row's wrap width.
- **S4 (likely, Q1/Q2/Q7).** The same file asks explicitly at its sibling sites:
  `n.is_certified() && n.lo() > 0.0` (`injective.rs:5241`),
  `m.is_certified() && d.lo() > 0.0` (`:7401`), `off.is_certified() && …`
  (`:7911`).
  - Here one `d0.dot(d1).is_certified() &&` would remove the census entry's
    clause, the site comment and S1's gap together. The PR instead wrote three
    lines of comment and three lines of roster prose to defend leaving it out.
  - The defence is correct (C1), but it is longer than the code. It also rests
    on decoration-propagation facts in `geom-core`, which the reader of
    `injective.rs` cannot see. I would have asked.
- **S5 (unsure, Q3).** I found no row that pins the false branch as a refusal at
  the presentation level.
  - The rows assert the bool: `join_smooth` at `injective.rs:53066-53068` and
    `53204` ("opposed: no join"), and `join_of` at `53083` and `53197`.
  - None asserts that `present_curved` refuses a lone-vertex closed edge whose
    join is not smooth. So removing `sharing`'s vertex guard might keep every
    `join_*` row green. I did not search the whole test module.
- **S6 (unsure, a class carried from PR 8827's N1).** The half point is placed at
  `at(mid_param(t0.lo(), t1.hi()))`. That is a point chosen from the lifted span's
  outer ends, not an enclosure of the edge's half.
  - On an `Interval`-witness body, `chord` is the chord to a nearby point. It only
    scales the margin, and over a whole turn it is near a diameter, so this is
    very likely harmless.
  - It is the same "outer ends as the parameter" convention as `graph_pieces`,
    `present_curved_as` and `lens_*`.
- **S7 (sure, not this PR's).** EMBEDWALK's red row's id and title still say "73
  against 71", while the tree says 67 against 65. This repeats PR 8827's S4,
  still unfixed.

## Verdict

**MERGEABLE.** No blockers: C1–C4 hold. C5 holds locally and on the hosted run. S1 and S4 are the findings most worth the author's attention.
