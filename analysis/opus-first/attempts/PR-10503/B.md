# Review of PR 10503 at 95f4a40c05
    
    **Verdict: APPROVE-WITH-FIXES.** The rule is right and I could not break any clear at `f64`. But claim 5 is broken. The PR newly certifies a leaf that the base refuses and whose members build differently, and neither the PR nor the tracker says so. The hole itself is older than the PR. Before merge: M1 filed at P1 and stated in the body; m1 and m2 fixed or filed.
    
    Tests: branch `<tests branch>` <commit>, 1 red row and 3 green.
    
    ## MAJOR
    
    **M1. A leaf certifies though some members do not make the witness's decisions, and this PR makes more such leaves certify.** The glue door glues two coplanar faces that never touch as soon as their boxes meet. If the boxes meet at the witness and over the leaf, `bool_glue_pairs` stands in both and the records agree. A member whose boxes miss is never asked, and nothing on the record says so. The oneround row files the `f64` defect, and `two-bodies-on-one-plane-…` files only the direction that is refused. This is the other direction.
    - Pose: the prism (0,0),(1,-1),(2,0),(1.5,.25),(1.998,.5),(1,1) and the prism (2-d,.9),(4-d,-.6),(4.3-d,2.1), both z 0..1, always clear of each other. d = 1e-3 ± 2e-3.
    - By the real `drive` on a two-extrude document (second prism 0.4 ε taller): 1 leaf certified, 0 refused, for the union and the subtract. Members at d = -1e-3 and -6e-4 do not have the witness's `certifying_vector`. The union has 13 faces on 13 surfaces there, against 11 at the witness.
    - Base against head (kernel level, `Sym&lt;Interval&gt;`): the base leaf's record differs from the witness's (3323 decisions against 2921), so it is refused. On the head they are equal, so it certifies. What parted it on the base was the notch's clear candidate.
    - Without the notch (vertices 4 and 5 removed) the base certifies the same false leaf. So the cause is not this PR's, but its reach is widened.
    - Red row: `review_pair_walk::a_leaf_that_certifies_holds_no_member_on_other_plane_records`.
    - The known cure moves `f64` bodies. One that may not (not tried): at a box scalar, leave a glued pair undecided where its boxes do not meet for every member.
    - I did not measure whether a later operation turns the plane-record difference into different topology or names.
    
    ## MINOR
    
    **m1. The node's record grows by up to 40 times, and the PR does not say so.** `SectionTable::held/listed/carried` replay the pair's whole march on every ask (`section_table.rs`, `Kept::get`).
    - 500 random `f64` pairs: 1.44 M → 3.38 M decisions. 200 three-member folds: 3.45 M → 15.7 M.
    - Worst pair, two crossing rods: 57,004 → 1,180,356. Worst fold: 70,797 → 2,798,316. Nearly all are `MarchRead::*`.
    - Run time did not move (84.3 s against 83.8 s). But every node keeps its record, and the drive compares and hashes it.
    
    **m2. A refused section is answered Clear, at two searches.** `glue.rs` `section_door` infers clear from `rows.len() == before`, and `node.rs` returns Clear on `Some(Err(_))`.
    - The door's doc rules this out twice: Clear is for readings that decided, and is "never inferred from an empty list of findings". Claim 3 says that a refused candidate is on the record.
    - Reached: instrumented, 54 `CoincidentSurfaces` refusals at each site in a part of `sweep`'s tests, all answered Clear.
    - I found no false certificate from it. By inspection, a later stage that meets the pair refuses.
    - **When 10267 lands these arms must become `Unread` too.** The body plans only for the arms that answer `Stands`, so they would be missed.
    
    **m3. The body's check reaches less than it reads.** "All 1,600 drawn models … leave the same record" covers prisms only. On curved operands, handing on every candidate does change an outcome: two parallel rods 0.79 apart (radii 0.25 and 0.5) subtract with the boxes, and refuse `FallbackExtentUnsupported`, with no escalation, without them. That is loud, so it only costs leaves, but "I found no search that builds otherwise" needs "with a clear candidate, on prisms".
    
    ## NOTE
    
    - **n1.** `LineSides` is a reading taken for one candidate and kept for a later one. The sweep stores a side, or "lying in the plane", from a pair it then calls Clear, and `vtxfac.rs:2298` reads it with no trace. It is harmless to a leaf, since a side decided over the box is every member's. It is argued in a comment and enforced by nothing (inspection).
    - **n2.** `OperandAxes`: an escalation goes only to the first asker. Sound, since a candidate that escalated is kept whole.
    - **n3.** `Kept::get` passes `|(), ()| true` as `agree`, so test builds no longer compare a re-derived value with the held one. `ChartCache` and `SelectionInfinity` do compare.
    - **n4.** The hosted gate has not run on this commit: every job is skipped (draft). The evidence is the author's local runs and mine.
    
    ## Claims
    
    1. **Held**, as far as I reached. I planted "every search hands on every candidate" and ran `topo`'s fast set: 6,093 of 6,116 pass. The 23 failures are rows about pruning or judged pairs, or in-band refusals. None builds another body silently. The blend searches: inspection only.
    2. **Held for certificates.** No sixth place that can hide a decision from a leaf; n1 and n2 are the near misses.
    3. **Broken in the letter** (m2). Early exits and order held, by inspection.
    4. **Held.** Candidates are read in ascending place. Record equality held over every certified draw.
    5. **Broken** (M1). My other random boxes (blocks, balls, rods, folds, near touches) found nothing: about 90 certified, about 1,200 members rebuilt, 0 differ.
    6. **Held.** 700 random `f64` draws, curved ones and folds included: no body, name, row or refusal differs from the base. The keys golden moved in its hashes only, with `dropped=1` unchanged; I read the other re-pins and did not re-derive them.
    7. **Held for the draws.** 1,291 → 1,305 of 1,600, 14 gained, none lost. The 23 left are `SplitOrderRead::OrderU` sign turns. Compared with `VerdictRow`'s own equality; the escalation step is still the harness's copy, since `classify_replay` needs a document. The tilted cut's counts: **not reached**.
    8. **The defect is real**; I reproduced its body change on the head with the row's pose, and on the base with the M1 pose. "Not made worse" is **broken** (M1). A clear glue pair does not hide a moved face; a standing one does.
    
    **Design.** `read_candidate` is the right shape at each site. `Kept` is the right type for claim 2's duty but is not enforced: nothing stops a plain `OnceCell` or a map (n1). It should also not replay a long derivation on every ask (m1). `reduce.rs` is not more than the unit needs: 940/799 lines, but 216/75 with whitespace ignored.
    
    **Departures from the row.** ±0.4 leaves one acceptance line unmet: the row says that the four leaves certify, the PR says "none parted". The body does not call that a departure. `apart_by` and the axes follow the row, and the seven extra searches are stated.
    
    **Ratings.**
    - Idiom and structure **3**: sound door, but a 739-line closure and eight copies of one adapter.
    - Test quality **4**: the names written out are a real contract. Eleven searches were unpinned (stated); three are pinned now.
    - Honesty of docs and comments **4**: gaps are listed frankly; m1 is missing and m3 over-reads.
    
    ## What I ran
    
    - `topo` and `sweep` fast sets on the head at **ε 1e-6 and 1e-12**: 9,126 of 9,127 pass at each. The one failure is my own test file, not yet registered.
    - 1,600 draws on both trees; 700 `f64` draws on both trees; the hand-on-everything fault; the real `drive` on M1.
    - New pins for `bool_walk_pairs`, `shell_enclosers` and `separation_placed_copies`, each green, and red with its own search forced Clear.
    - Not run: `editor-core`'s suite, the slow set, the corpus.
    - I saw no other review of this head.
    
    ## Style
    
    Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8. **Most important: S1, S2, S3.**
    
    - **S1 (Q7, sure).** `reduce.rs:1202-1941`. The sweep's whole body is a 739-line closure inside the `read_candidate` closure, with `return Ok(Examined::…)` standing in for `continue` and `break`. As a function it would have been a small diff and readable. `blend/reach.rs` has the same shape.
    - **S2 (Q1, sure).** The adapter "`Ok(read) =&gt; (read, Ok(()))`, `Err =&gt; (Stands, Err)`" is written out eight times: `glue.rs:394`, `node.rs:582`, `mod.rs:8140`, `reduce.rs:1943, 2196, 8232`, `reach.rs:3528, 3612`. The door has no fallible form, so each site restates that a refusal stands. A ninth can get it wrong, and m2 is that kind of mistake.
    - **S3 (Q1, sure).** `Kept` calls itself the reading that readers share, but `ChartCache` (`ops.rs:2144`, same PR) and `SelectionInfinity` (`solid_contain.rs:4641`) are hand-written versions of it. The three differ in whether they compare values.
    - **S4 (Q2, likely).** `REDUCE_EDGE_FACES`' doc spends about 20 lines on why a side or a lying edge may be kept from a clear pair. It names "its one reader", and nothing goes red if a second reader appears.
    - **S5 (Q2/Q7, likely).** `nary::judged_read` calls a judgement clear by testing three lists for emptiness. A new field on `BooleanBody` or `BooleanNaming` that the fold reads would pass unnoticed; destructuring would stop it.
    - **S6 (Q3, likely).** `a_unions_slide_sweep_…` now accepts either of two searches at all eight places, where it named one. A change of search at one place no longer shows.
    - **S7 (Q4, sure).** Ledger F66 says why a pair clear at the witness and not at a member stays on the record. It says nothing of a pair that stands in both and that a member's boxes pass by, which is M1. The same silence is in `read_candidate`'s doc.
    - **S8 (Q7, unsure).** `let mut fragments = 0..; fragments.next().unwrap_or(usize::MAX)` is an odd counter, and its fallback would give two fragments one place.
    - **S9 (Q1, likely).** `CandidateRead::of` is new here, yet `glue.rs`, `point_touch.rs` and `ops.rs`' walk spell the same `if … { Clear } else { Stands }` by hand.
    - **S10 (Q5, likely).** `walk_pairs` still returns the pairs that pass, while its comment says that readers go only by those that refuse. The passes seem to serve the test reports alone.
    - **S11 (Q6, sure).** "49 of 64 certify" for the pocket with the door shut was measured once, and the row that would take it again was dropped. The body says so, but no register is scheduled.
