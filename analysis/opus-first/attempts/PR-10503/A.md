# Review of PR 10503 at 95f4a40c05
    
    **Verdict: NOT-MERGEABLE-AS-IS**, for one finding (M1): leaves now certify over members that build another body, where the base refuses them. The rest is sound as far as I could push it. The gain is real, and I found no `f64` change.
    
    Tests: `<tests branch>` (one commit on the frozen head). I saw no other review and no new comment.
    
    ## MAJOR
    
    **M1. A leaf certifies although every member of it builds a body its witness does not (claims 5 and 8).**
    Pose: unit-high prisms over the square [1,2]x[2,3] and the triangle (2+t,0),(2.5+t,0),(2.5+t,2). They never touch. Their boxes meet only for t &lt;= 0. Union, nominal t = 0, ±0.02, read door open, 6 leaves, through the real `drive`:
    
    | | certified | members rebuilt with another body |
    |---|---|---|
    | base | 0 (`FlipCrossing`, budget) | 0 |
    | head | 4 | 10 of 10 in the leaves (0.005,0.01) and (0.01,0.02) |
    
    - Same on all five union boxes tried (45 members in all; none on the base), and at ε 1e-6 and 1e-12. The subtract keeps its body, but its members' records are not the certified one.
    - What happens: at the witness the boxes meet, so the glue door puts the triangle's top and bottom on the square's records. The leaf's boxes are wider than its members', so they still meet, and the leaf holds the same `bool_glue_pairs` [0,0] and [1,1]. No member's boxes meet there, so none is glued: 11 surface records against 9.
    - **The hole is older than this PR.** With a diamond for the square, base and head both certify wrongly. For the square the base refused; by inspection, because `VertexFaceSide` against the plane x = 2, a clear reading, turned at t = 0. This PR drops that reading.
    - The two filed rows miss it. `two-bodies-on-one-plane-…` describes only a wrong *refusal*, and `a-face-the-other-operand-never-touches-…` only a sub-ε `f64` move. The missing direction: witness and leaf both glue, members do not.
    - Size: same cells and names. Surface records and coincidence state differ. With tops 4e-10 apart the described plane should differ too (inferred, not measured).
    - Rows: `no_leaf_certifies_past_the_slide_at_which_the_boxes_part` (red on head, green on base); `what_certifies_where_two_boxes_part` prints both poses.
    - To merge: the glue row's cure (a pair read certainly apart is not glued) lands before or with this, or you accept it knowingly and both rows say so. The cure moves `f64` bodies.
    - `bool_section_pairs` names a coincidence without asking whether the faces meet, so I would expect the same hole there (inspection only).
    
    ## MINOR
    
    **m1. An n-ary intersect of members that stand apart still parts, and nothing says so.** Three members, the first two about 0.9 apart, slide 1e-3 ± 5e-4. The leaf judges that pair, gets `Empty`, which stands, and stops (14 decisions). The witness passes the pair by and goes on (7,617). Refused, so safe, and the same on the base. But the body's table says of `nary_judged_pairs` that a clear pair changes nothing: for `Intersect` it ends the run. Union and both subtracts are cured. Red row: `an_intersect_whose_first_two_members_stand_apart_holds_its_record`.
    
    **m2. "Clear" is answered where nothing was decided (claim 3).** Inspection; I found no wrong certificate from these.
    - `glue.rs:512`: `TangencyFailure::Unsupported` ("no witness locus derives, or the jet certificate does not reach it").
    - `glue.rs:733`: a section that refused leaves no row, so it is clear.
    - `node.rs:511`: `Some(Err(_))` is clear.
    
    `CandidateRead::Stands` is documented to cover "a reading was not taken or did not decide".
    
    **m3. 13 searches can throw away every standing answer and no fast integration test notices.** I forced `bool_walk_pairs`, `bool_unsupported_pairs`, `bool_held_pierces`, the ball, circle and sphere searches, the four `separation_*`, `shell_enclosers` and the two blend searches clear, all at once: 7,047 of 7,047 pass (topo, sweep, editor-core, `--test all`; slow set and unit tests not run). The PR admits that no row pins them. I pinned two (`a_separation_names_the_copies_it_does_not_part`).
    
    **m4. `Kept` switches off the check that a held value is the derived one.** `kept_reading.rs:27` passes `|(), ()| true`, so test builds compare the records and never the values. `ChartCache` and `SelectionInfinity` do compare.
    
    ## NOTE
    
    - **n1. Hosted CI shows nothing for this head.** The PR is a draft, every test job was skipped, and "gate ok" is green over skips. GitHub reports the branch `dirty`.
    - **n2. `OperandAxes` keeps an in-band normal's escalation with the first pair to ask only.** So that pair stands, and which one it is depends on the boxes. It is documented, and the leaf is undecided either way.
    - **n3. Other leaves still part, outside this unit.** About 40 of some 360 drawn documents, mostly at `topo::LinkRead` (Wedge in the witness, Arc in the leaf), some at `LoopRead::PolygonBoundary` against `PolygonSegment`. I found no row under `work/` that names `LinkRead`.
    - **n4. "0 parted" needs its next sentence.** The harness still prints 23 `PARTS`, all `SplitOrderRead::OrderU` Zero against a sign: the split's turned ones.
    
    ## Claims
    
    1. **Broken for the intersect (m1); held elsewhere**, by reading every site. `LineSides`, `lying_in` and `in_face` are written by clear pairs, and each later reader asks again.
    2. **Held, no sixth found.** I read the caches in topo's Boolean, `solid_contain`, `finish` and the curve and section memos. `germ_foot` logs to its first asker only, but no candidate asks it. The injectivity caches were not reached.
    3. **Broken in the letter (m2).** Early exits go in index order; held by reading.
    4. **Held by reading**: `searched` sorts, and places are arena indices.
    5. **Broken (M1).** 1 wrong document in about 360 drawn; the directed poses then reproduce it at will.
    6. **Held.** Digests of bodies, names and contacts, and refusal words, equal the base's: 35 corpus documents at 1e-9, 1e-6 and 1e-12, 60 drawn at the last two, 200 more at 1e-9. For the re-pinned goldens I read the diffs; I did not decompose the hashes.
    7. **Held for the draws.** 1,291 -&gt; 1,305, the 14 gained are the row's own, none lost, and `VerdictRow` equality agrees on every certified draw. The escalation rule is still the harness's copy. **The tilted cut's counts I did not re-run.**
    8. **The defect is real and on the base** (the second top moves to z = 1 + 4e-10 as d passes 0). No clear pair hides it. **But the PR does make it worse: M1.**
    
    ## Design
    
    - `read_candidate` is the right shape. What it cannot promise is that a *standing* pair stands at every member: standing here still means "the boxes met, and".
    - `Kept` is the right type for claim 2's duty, but nothing makes a cache use it, and `ChartCache` in this same PR hand-writes the replay.
    - `reduce.rs` is not more than the unit needs: 291 changed lines with `-w`; the other 1,450 or so are indentation.
    
    **Where `Unread` will matter most:** the searches built on `apart`/`faces_apart` (walk, unsupported, circle, sphere, `separation_*`). Those return a bool that means "not shown apart", so what stands there is mostly unread, and a user is told that something turned. Then m2's three sites, which must move from `Clear`, not from `Stands`. `Unread` does not cure M1: that pair is decided.
    
    ## Departures from the row
    
    - "Where a leaf still parts, the next cause is named and filed": not for m1; the PR does not say so.
    - The door-shut 49 of 64 was measured once and is not pinned: stated.
    - The `boss_union` and `die_pips` rows exist; I did not run them on their own.
    
    ## Ratings
    
    - Idiom and structure: **3**. A sound rule applied evenly, but a 700-line closure and one adapter written seven times.
    - Test quality: **3**. The new rows catch what they claim (glue, reduce, lying-in, settle, touch, section and fold all go red when cleared; nodes do not, as stated). No row rebuilds members of a leaf that a glued pair stands in.
    - Honesty of docs and comments: **4**. Gaps are listed plainly; the intersect and the certificate side of the glue defect are missing.
    
    ## What I ran
    
    Both trees built, each with its own target directory. 1,600 draws on each. The `f64` comparison above. About 360 drawn documents driven on the head, with members of every certified leaf rebuilt at `f64`. Directed poses on both trees. 8 single-site clear mutants, 5 keep mutants, one 13-site mutant. The mutants used an uncommitted environment dial in `read_candidate`; M1 was confirmed without it. Not run: slow sets, topo's unit tests (the link ran out of memory), clippy, gates.
    
    ## Style
    
    Questions exercised: Q1 to Q8. The first three matter most.
    
    1. **`sweep_direction` is now an 830-line function whose body is one closure inside another inside `read_candidate`** (`reduce.rs:1119-1952`, closure at 1201). Seven kinds of early `return Ok(Examined::…)` now carry the certificate's meaning, far from the doc on `REDUCE_EDGE_FACES` that defines clear. (Q7, sure)
    2. **One adapter, seven times**: `Ok(read) =&gt; (read, Ok(())), Err(refused) =&gt; (Stands, Err(refused))` at `glue.rs:394`, `node.rs:580`, `mod.rs:8140`, `reduce.rs:1941` and `8230`, `reach.rs:3526` and `3610`; `settle_in_face` is a variant. That a refusal stands is a rule of the door, kept by hand at each site. (Q1, sure)
    3. **Clear is inferred from an empty list, which the door's doc forbids** ("never inferred from an empty list of findings", `k_stats.rs:1079`): `rows.len() == before` (`glue.rs:747`), three `is_empty()` in `judged_read` (`nary.rs:1302`), `escalations.is_empty()` in `point_touch.rs:327`. (Q4/Q5, sure)
    4. **Three holders of one idea**: `Kept`, `ChartCache`'s pair with a `Replayable`, `SelectionInfinity`. The new home was not used for the cache changed beside it. (Q1, sure)
    5. **`Kept::get` takes a reading again on every ask from the other scope** (inside an attempt or not) and keeps nothing, so a marched section could be marched each time. No such caller seen. (Q7, unsure)
    6. **`section_table.rs:31` says "every ask leaves the decisions its answer stands on"**, but `germ_foot`, in the same table, does not. (Q5, sure)
    7. **`fragments.next().unwrap_or(usize::MAX)`** (`reduce.rs:1165`): a counter as an iterator, with a fallback that would give two fragments one place. (Q7, likely)
    8. **Tuples made to stay under an argument count**: `(nth, plan)`, `(y, (at, y_row))`, `(place, LyingIn)`. The place travels by hand through five signatures. (Q7, likely)
    9. **Why a clear pair is harmless lives in prose at about 16 sites**, with the PR's table as the only overview. M1 and m1 are both places where that prose was believed. (Q2, sure)
    10. **The PR's glue row says "an empty slot"**, but a clear pair now pushes no slot. (Q4, sure)
    11. **`face_boundary_meets` skips isolated vertices** under a `loop-discard: unaudited` comment (`ops.rs:2733`). Older than this PR; worth mentioning. (unsure)
