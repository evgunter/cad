REVIEW storing door, frozen head 4d3bc80bc3bf83af4f5c6c3b994145b511ae9f2d on map commit 1bf887b6e0 (17 files).

VERDICT: APPROVE-WITH-FIXES. The door is right as built: I could not make a dual store what its base refuses, keep a reach or value the base did not give, or get a derivative to the admit. No MAJOR. The fixes are one type-level hole the derive opens, and rows that could not fail (two closed by rows I pushed).

## MINOR
1. DEMONSTRATED, sure. The derive makes a proposal and its proof types cross scalars from any crate, by every sealed lift, not only the value channel (`cross.rs` `Proposal`/`Held`/`Along`, `half_angle.rs` `Bisected`, `line_patch.rs` `Advance`). Scratch probe in geom-brep's integration tests (an outside crate, production lifts only): an `f64` search's `Proposal`, taken to `Interval` by `scalar_map::mapped(&amp;p, &amp;lift::Bracket)` (same with `Embed`), is stored by `Place::Proposed(p).stored(..)` against a wall whose radius is 2e-10 either way with reach.along 1.593e-9, where the `Interval` search's own proposal is stored with 2.164e-9. So a reach no search at that scalar stated is admitted. No production caller does this (the door's `store.rs:359` is the only `map_scalar` on these types). Claim 1's answer: sound as built, by an argument that should be a type (a value-channel-only view, not `MapScalar`).
   - Sentence "a Lift keeps a decided sign decided": true of each lift, but beside the point; the proof is about the residual on the carrier and the piece's monotonicity, jointly with a carrier nothing ties to the bracket.
   - Sentence "the door re-reads the bracket's signs": true for `Bisected` only (`certify.rs` `admit_stored`, `conic_stored_root_bracket`). `Stretch`'s lever and `Advance`'s region are read as proof with no re-read; one-root-ness is never re-read.
   - Sentence "the only closure lift (Stated) is cfg(test)": false. `lift.rs` has it under `cfg(any(test, feature = "test-support"))`, which `demos/tour` turns on in its normal dependencies, and `Tangentless` is a crate-private closure lift. Under `test-support` a `Stated` closure is handed the iterate `T` of any `Proposal`, which the compile-fail pins on `Proposal` say cannot leave without the door (BY-INSPECTION).
   - What makes the door's own use sound, DEMONSTRATED: the dual search proposes the base search's candidate, bracket and point bit for bit (`Proposal`'s Debug equal at `f64`/`Dual64` and `Interval`/`Dual&lt;Interval&gt;` on four searched fixtures, in my differential row).
2. DEMONSTRATED, sure. The author's rows pin only `Off` and `Unbounded` as refusals at a dual. A dual side answering `OutsideBracket` as `Desync`, or `Unbracketed`/`Undecided` as another kind, is green on all of `store_rows` and `door_reach_rows` at the frozen head. Closed by my row 1.
3. DEMONSTRATED, sure. `∂F/∂p` read with the iterate's own tangent left in (not "the value held fixed") is green on every author row: no row plants an iterate with a tangent. Closed by my row 3.
4. DEMONSTRATED, sure. The record row (`a_dual_stores_a_searched_crossing_as_its_record_does.rs`) witnesses that the base's check ran at the dual (the verdict log) and the stored value's bits, and nothing else. It is green with the base's answer ignored after the call, with the candidate kept where the base refuses (M1), with the reach dropped (M2), with the admit at a band 1000 times looser, and with the stored tangent's sign flipped. It is red only under value +1e-12 (M4). So it cannot go red when the guarantee degrades at this fixture, only when the value moves or the call is absent. The closed row's own complaint ("its tangent and the reach ... are never compared at the document level") still holds for the tangent: these three stores are the only ones at a dual in editor-core, so no document compares a searched crossing's tangent. The row is closed without saying so.
5. BY-INSPECTION, sure. Doc honesty: the record row's header says the trace states no reach for a bisected conic "(`Candidates::Unbounded`)"; that variant does not exist at the head and the census shows `Within(Reach)`. `splitting/classify.rs:526` and `boolean/reduce.rs:5668` still say "lifted at a dual".

## NOTE
6. DEMONSTRATED, sure. `Span::mapped` (`span.rs`) maps six fields nothing reads: `admit_stored` reads `span.carrier()` only. With `t0` and both ends swapped in the image, every row including the record row is green. `InfSpeed`/`SupSpeed` (certified bounds) gained `MapScalar` only to feed it.
7. BY-INSPECTION, likely. For `SplineFace` at a dual the base's admit now runs first (foot search, a verdict logged), then `NotBuilt`; a base refusal masks `NotBuilt`. The dual's `Desync` arm is unreachable (the base refuses those doors first). Neither is wrong.
8. BY-INSPECTION, unsure. At `Dual&lt;Interval&gt;` the stored tangent encloses `−F_p/F′` over the family at the one stored number, not any member's own root's derivative; the trait's sentence does not say which.
9. BY-INSPECTION, likely. geom-core README DL5.2 "the dual side makes no finding of its own" sits beside `FlatSlope`, a refusal only the dual makes. DL3's last clause licenses it; the README sentence does not mention it. Not this unit's text.

## Claims
1. Above (MINOR 1): sound as built, should be a type.
2. Held. Differential row: 4 searched fixtures × 19 proposals (the search's own plus the candidate planted 1e-13 to 1e-3 either way) at f64/Dual64 and Interval/Dual&lt;Interval&gt; (points, and the datum 1e-12 either way): same value bits, reach and refusal payload everywhere (stored, Off, Undecided, OutsideBracket all reached). The only deciding arms of the dual's own are `FlatSlope` and `NotBuilt`, both after the base admits.
3. Held. Value and reach are `B::store`'s. The band argument of `candidates` served only `Lifted` (it restated the reader's zero and `along.metres`); the one reader (`face_reading.rs:335`) stores and reads at one band, so nothing is wider. Newly refused at a dual: a non-finite reach. The Within-for-bisected attribution to main is right (read): at 99118af79d the unit had `Unstated`→`Unbounded`; main's side at 1bf887b6e0 returns `Admitted(reach)` (`certify.rs:3049`).
4. Held by type: `B::store` takes `Proposal&lt;B&gt;`, `Span&lt;B&gt;`, `Surface&lt;B&gt;`, and `Dual` has only `f64` and `Interval` bases (`KinkJacobian`). The closure's dual captures are read only for the tangent. Pins ran green (below).
5. Held. My FD row on a fourth geometry, the derivative entering through the carrier (a circle's centre moving across a cone): closed form within 1e-9, central difference within 1e-6. The moved-value case is the author's `Dual&lt;Interval&gt;` row, red under M3.
6. Held for what I ran. Stores at a dual: editor-core dual files 3 (trace, ConicTorus, admitted); geom-brep + topo ci sets 19 = 18 `store_rows` + 1 reduce, split 0 (my own rows subtracted). Tour dual drives RUN: `tolerance` and `chaintol`, 5 tests green, no proposal reaches `Place::stored` at any scalar. Sweep and profile sets not run. The three callers are as named (`classify.rs:538`, `reduce.rs:6146`, `trace.rs:246`). The closed row's reasons, read and not run: a split is by a plane and refuses NURBS faces (`classify.rs:70`); I did not find or run the `Section::NoLane` it cites.
7. MINOR 4.
8. Author's M1, M1', M2, M3, M4 reproduce on the geom-brep rows as claimed. On the record row only M4 is red in my build; my M1' still calls the base and drops its answer, so the author's "no base call → red" is consistent with it but not reproduced. "Reach taken from the search" cannot be written: `Reach` has no constructor left. "One field left dual" does not compile.
9. Read against main's side as it stands; the door adds nothing to it and matches its `(door, held)` arms.
10. Sentences present for f64, Interval, Sym, Probe, Dual&lt;f64&gt;, Dual&lt;Interval&gt;; a dual of Sym, Probe or a dual is no scalar. `Along`/`Held`/`Bisected`/`Advance` have private fields; the new way to make one is the map (MINOR 1).
11. Below.

## Spec deviations
- Reported: `Span::mapped` by hand, not the derive.
- Silent: none found.

## Rubric
- Idiom/structure 4: the dual side is one call to `B::store` plus the tangent; `Span::mapped` carries more than is read.
- Test quality 3: five mutants die, but refusal kinds, the iterate's tangent and the record row's reach were unpinned.
- Doc honesty 3: the door's docs are accurate; one stale variant name, two stale callers' docs, one wrong sentence in the report.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 on `store.rs` whole (`cross.rs` 100–520 and 1020–1160 only).
- Q1, sure. `store.rs` `Bounded {Model, Admitted(Reach)}` and `Candidates {Model, Within(Reach)}` are now the same enum; `candidates()` is an identity.
- Q1, likely. In one function the surface's value view is `surface.value_view()` and the carrier's is the map (`span.mapped`), while the module doc names only the map.
- Q3, sure. MINOR 2–4, and `a_dual_refuses_a_planted_candidate...` plants 1e-3 off, so it cannot see a looser band (the reach equality beside it does).
- Q4, sure. MINOR 5; also `cross.rs` `Proposal` ("at a dual, the base build's candidate") and `docs/GERM-CROSSING-U4-SPEC.md:564,578` still cite a base build. Class: sweep "base build" and "lifted at a dual".
- Q5, likely. `Bisected`/`Advance` docs say "never a pair of numbers a caller states" beside a derive that lets a caller's lift state them.
- Q6, likely. `Span::mapped` is a disclosed write-around with no follow-up filed.
- Q7, likely. `StoresCrossing::store` takes a `Span` and reads its carrier; I would hand the admit the carrier.

## Executed (my target dirs, CI profile unless said)
- geom-core + geom-brep + topo ci sets: 9258/9258 at default, 1e-6, 1e-12 (the head plus my first row).
- editor-core dual files (32 naming a dual): 301/301 ci, 359/359 with the slow set.
- Eleven env-switched mutants on the geom-brep rows, nine on the record row; census by caller.
- Doctests: geom-core `solved`/`scalar_map`/`lift` 7 (4 compile-fail), geom-brep `curve_face` 8 (7 compile-fail), all standing.
- clippy `--all-features --all-targets -D warnings`: geom-core, geom-brep, topo, editor-core clean; `demos/tour` and `demos/wild` clean (at the head plus my rows). `work.py lint` ok; fmt clean.
- Not run: the base tree (no red to compare), sweep/profile sets, hosted CI (none exists).

## Rows pushed: `boxfinish/review-storing-door` at b78e57779f (appended to `store_rows.rs`)
1. `a_dual_answers_every_planted_candidate_as_its_base_does`: red under M1, M1', M2, M4, the looser band, and both refusal-kind mutants (the only row red under those two).
2. `a_circles_crossing_of_a_cone_is_stored_with_the_tangent_of_its_moving_centre`: red under M4 and a flipped slope sign.
3. `an_iterates_own_tangent_does_not_reach_the_stored_tangent`: red under the iterate's tangent left in `∂F/∂p` (the only row that is).

Build directories removed; holding for a delta read.
