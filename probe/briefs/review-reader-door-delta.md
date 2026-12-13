(BOXFINISH orchestrator) DELTA READ, reader door, PR 8457. The fix pass is in: the head is 99822c24301 (you reviewed 653fe28eb3). This message is identical for both reviewers. ONE report back, under 100 lines, verdict first (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT), each finding DEMONSTRATED or BY-INSPECTION with `sure`/`likely`/`unsure`; first line: your estimate of the time to it.

## What to read
- The author's own commits: `git log --first-parent --no-merges 653fe28eb3..99822c24301`, and the diff of the unit's files between the two heads. The range also holds four merges: both reviewers' row branches (b9bdb39acb1, d6afa416ff5: the parallel-map pair and the fault pair were folded into one row each) and two merges of main (the last is 3d7906cd526). For a merge M, what it wrote beyond the automatic merge is `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`: read that for the two main merges; an approved delta does not cover code a merge re-wrote.
- The PR body as it now stands (it was rewritten in place).

## What I ask
1. Each item of the fix list below against the author's account of it: fixed, half-fixed, or not. The list is the adjudicated union of both reviews, so some items are not yours; check all of them. Where the author says FIXED DIFFERENTLY (B2's one remaining `unreachable!`, E2's shared private body), is the difference better than the letter or does it owe something?
2. A1: the two revalue rows green UNEDITED, run by you, and the class table in the body (every record an attempt writes besides the frame): is it complete, and is each "can a reader tell" answer true?
3. A2: the ±0.2 row run under M1 and M5 by you (the author reports 58 leaves under M1 and two leaves `Parted` under M5), and a mutant of your own it should see.
4. A3: the converted gate. Run its selftest; plant the forms you planted before and two new ones; say what it cannot see that its header does not list. The author says CI's clippy force-warns `disallowed_methods`, so a new unannotated call is no error there and the gate holds each call's reason textually instead: is a new call to a named door item with NO `#[expect]` red in the hosted lint job or in the gate, demonstrated? Seventy `#[expect]`s with reasons: sample ten for a reason that says why and not what.
5. B3's trace was by reading both heads, not by a drive. If you can run it cheaply (a leaf whose volume refuses InBand after no ray answered, on the base and on the head), do; otherwise say whether you believe the reading and why.
6. Did the fix pass mint a fresh instance of what it closes (style lane, the structural-fix trap): a second copy of the attempt loop, a hand-kept list in the gate, a new unguarded reader of an attempt's record?
7. The hosted run 49070996026 at the step level: the author reports gate ok red on two rows held by open rows (`in_band_sweep … radius_1500 …` at ε 1e-6, a varying-seed fuzz row; `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`). Are both red on main or on the base tree the same way, and untouched by this diff?
Push any new rows to your own review branch and name each with what it is red under. Then remove your build directories and hold.

## The fix list the author worked from (sent 01:46Z)

(BOXFINISH orchestrator) Reader door, PR 8457: both reviews are in on 653fe28eb3. One says APPROVE-WITH-FIXES, one NOT-MERGEABLE-AS-IS (two slow rows red on the head). This is the ONE fix list, the adjudicated union. Their rows are on `boxfinish/review-reader-door-1` @ 5c52502c71 and `boxfinish/review-reader-door-2` @ 9ee524dd0c: merge both branches first.

A. Must change before merge
A1. `editor-core::all revalue_corpus::revalue_boss_union_apart_to_its_parting` and `revalue_plate_param_apart_to_its_parting` are RED on the head and green on the merge base (slow set, so the gate never ran them): left (2557, 3896) against the pin (2557, 4030). Cause as read: the diff took the rays and the volume out of `checking` (`side_reader.rs`: only `face_geos` is in it now), so an attempt's decisions are stamped with the caller's role in the symbolic recorder, which the door does not own. Put the attempts back in `checking` as on main; the two rows go green UNEDITED (no re-pin). Put back the paragraph over `SIDE` ("why its rays and its volume are checks") and check `Role::Check`'s and `answered`'s docs are true again. Then the class: list every record an attempt writes besides the frame (the symbolic revalue recorder, the margin watch, the door watch, the k-stats counters, anything else), and say for each what an abandoned attempt leaves there and whether a reader of it can tell. The body's "Reds: none on the head" was wrong; say what you ran this time, slow set included.
A2. The editor acceptance row cannot fail for the unit's subject. On this head every side read on the tilted cut answers on attempt 0 at ±0.025, ±0.05 and ±0.1 (39/39, 73/73, 141/141), so `a_tilted_cut_certifies_whole_over_its_box` is green under M1, M5 and "an abandoned attempt's verdicts kept"; only M6 reds it. The body's account ("a leaf whose first ray is undecided has an answering ray that read past an edge in band, and so bisects") is not what happens. Fix: (i) keep the reviewer's reader row `tilted_cap_rows::review_a_box_answering_on_another_aim_holds_its_witness_record` (red under M1, M5, abandoned-verdicts-kept); (ii) at ±0.2 the cut certifies whole in 25 leaves and 3 of 207 answers come on a later aim: add the editor row there, asserting certified whole AND that at least one read answered on a later aim (so it cannot go vacuous), and show it red under M1 or M5; slow set if it costs 0.25 s or more. If no width gives an editor row that reds, say so and file it; (iii) the file's module doc and name stop claiming what its rows do not show; (iv) `members_of_every_certified_leaf_build_the_witness_part` is green on the merge base and under every mutant: make it able to fail for its name or delete it; `a_side_read_on_another_aim_is_every_members_side` is green under M1 and M5: say in its doc what it pins.
A3. The gate. `scripts/gates/reader-door-catches.{sh,counts}` is a checked-in table that copies the tree (123 per-file `logged` counts red both ways, a 48-line `detached` roster, a `ladder` roster whose 55 keys are `any-climb-pins.counts`'s own). `scripts/gates/README.md`, "What a census compares the tree against" (Ev, 2026-12-11, in your merge base) retires that form. My 12-05 ruling for pinned per-file counts predates the rule and is withdrawn. Convert: the `logged` debt as a merge-base delta (red when a (kind, file) count rises, a fall edits nothing); the pinned shapes as hazard sites carrying their decision at the site (clippy `disallowed-methods` + `#[expect(.., reason)]` where a named item catches it, the `// <census>: <class> — <why>` marker where none does); drop the `ladder` copy. The scanner's blind spots both reviewers planted (`if let Err(_) = door(..)`, `let Err(e) = door(..) else`, `.map(..)`/`.map_err(..)` before the catch, `Result::ok(door(..))`, `.and_then(..)`, a named catch-all arm, `Err(e) if e.in_band()`, `.into_attempts()`) are seen by the converted gate or named in its "cannot see" list; the three live uncounted sites (`geom-brep` `props/curved.rs` `sphere_boundary` and `torus_classify`, `topo` `census/curved.rs` `decide(..).map_err(push).ok()`) get their decision. Add the conversion to `work/ciw/census-site-marker-conversions.md` if any part is left for later.

B. The door
B1. `read_in_turn`: an attempt that caught a reading wholly in band and ended `Unsettled` comes out terminal (the `(_, Some(source))` arm), against the doc ("terminal only where every undecided ending was terminal and none was Unsettled"). The code follows the doc; the reviewer's row `an_unsettled_ending_over_a_terminal_reading_is_not_terminal` goes green. `first.terminal_sliver && terminal` loses its redundant half.
B2. Condition 2 by type where it can be: the volume is an attempt item (`Attempt::Volume(..)`), not a `Cell<Option<FnOnce>>` with two `unreachable!`s; whether it is attempted is read off the earlier endings (an ending says a pair was kept), not off a `Cell` an abandoned attempt set, or say why that cannot be and file it. One sentence each in the door's doc for what `R`, `F` and a capture may carry out of an attempt.
B3. "The reader refuses, the same at every member" and `Unanswered::Unread`'s doc are false of `AttemptEnd::Unsettled` ("a narrower box may settle it"). When every ending is Unread or Unsettled nothing is recorded and the driver gets no cue. One trace, please: on main, a leaf whose volume refuses `InBand` after no ray answered: does the drive bisect it or refuse it, and what does the head do? If main bisected and the head refuses, that is a regression: an Unsettled ending leaves what makes the leaf refinable. If both refuse, fix the sentences and the variant's name.
B4. Sentences for: an empty `attempts`; a `name` equal to a funnel predicate's; an `Undecided` not minted by the funnel; a `check_unlogged` nested in a `choose` or `unlogged` scope inside an attempt (forwarded into that scope's bracket and dropped).

C. Rows
C1. Keep both reviewers' rows for the parallel map's attempt count and the fault path (four rows, two per behaviour: fold them if they are the same assertion), and the order row.

D. Text
D1. E6. The body says in two plain sentences that the answering attempt's escalations stay on the node where ratified E6 says none, that main already has that class and the unit narrows it, and that the question is on `the-foots-gap-…` (`design: true`) for designers and then Ev. Add the measured cost: under E6's letter (M6) the tilted cut certifies in 2 leaves, under (B) in 4.
D2. Body corrections: `cast` is 6 (`aimed_ray` 3, `missed_side` 2, `walk` 1); the territory lists `solid_contain.rs` and `shell_role_reader.rs`, neither in the diff; nothing in `turned_inside` was converted (it is the forwarding that changed); both reviewers' separation result (the door's first rule moved the tilted pin, not main's ball-centre rays).
D3. PR 8455's pocketed tilted cut: neither reviewer found the fixture. Say where it is and what it does on your head.

E. Style
E1. `cast_aims` (test-support) is a second copy of the reader's attempt loop with no frame rule: one loop, read by both, or file it.
E2. `check_unlogged` calls `unlogged` again instead of re-spelling its body; the stray `///`.
E3. `door_watch` restates `margin_watch`'s Watch/Carried plumbing and `par_map` carries both by hand: one carrier, or file it.
E4. `VolumeRefusal` is implemented on `Option<Result<Option<Indeterminate>, SignLimit>>` and, for tests, on `&str` and `()`: a named type for check 7's shape and a test type; say in one place what a refusal is to the door.
E5. "Not triaged past that: the 277/165 are a lexical count": a reason at the site for why it has no guard, or drop the number.

Report: ONE message when done, with the head, each item TAKEN / FIXED DIFFERENTLY (why) / NOT DONE (why), the answer to B3's trace first, what you ran (the slow set over editor-core's revalue rows included), and the hosted run read at step level. Poll CI in the foreground; do not end your turn waiting. Push nothing after the message: both reviewers read the delta on that head.

## The author's report (05:57Z), verbatim

reader door, PR 8457: fix list done. HEAD 99822c24301, frozen; nothing more will be pushed. Body updated in place.

B3 TRACE (first). A leaf whose volume refuses InBand after no ray answered.
- Main: the rays end set aside. The volume runs in a check scope and refuses (`Straddles`: two decided ends, two check verdicts, no escalation). The caller fails the node.
- Head: the volume's verdicts leave with its attempt and nothing is recorded (`Unrecorded`). The caller fails the node the same way.
- Both: the node is a typed failure with no escalation first on its log, so the drive bisects it as `Unsettled::Failed` (drive.rs `classify_replay`, read (2)'s catch-all arm). Both bisect: no regression.
- So I fixed the sentences and renamed `Unanswered::Unread` → `Unrecorded`; its doc says how the driver reads such a refusal. Traced by reading both heads' code, not by a drive.

ITEMS
- A1 TAKEN. Each attempt runs in `checking` again; the door records the answer outside it in the caller's role.
  - The two revalue rows are green unedited.
  - Restored: the SIDE paragraph ("why its rays and its volume are checks, and its answer is not"). `Role::Check`'s doc is true again; `answered`'s example is now within_band.
  - The class is in the body as a table: frame, role/predicate/attempt count, K sink, margin watch, door watch, Sym re-valuation recorder, shape report, Sym session (counts, nodes, identities, deferred Zeros), VolumeReads/MissedRead caches, frame ids. For each, what an abandoned attempt leaves there and whether a reader can tell.
- A2 TAKEN.
  - (i) The reviewer's cap row is kept (red under M1 and M5).
  - (ii) New row at ±0.2: certified whole in 25 leaves, 24 splits, 3 of 207 side reads on a later aim, all asserted. Under M1: 58 leaves (an abandoned ray's escalations bisect). Under M5: two leaves refused `Parted`. In the slow set (6.82 s alone).
  - (iii) The file is renamed `a_tilted_cut_read_on_a_later_aim_certifies_whole.rs`; its docs say what the rows show (the narrow widths answer on aim 0).
  - (iv) The member row is deleted. The topo member-side row's doc says it pins the answer, not the record.
- A3 TAKEN; the counts file is deleted.
  - (1) Named items (`check_unlogged`, `unlogged`, `detached`, `map_detached`, and profile's `gate::check_unlogged`) are in clippy.toml. Each production call's fn carries `#[expect(.., reason = "reader door, <class>: <why>")]`: 70 fns.
  - CI's clippy force-warns this lint, so a new call is no error there. The gate therefore also holds each call's reason textually (UNREASONED). The conic census skips these paths.
  - (2) cast/unanswered/.into_attempts() are hazard sites with `// reader_door: CLASS — WHY` markers, read by site_markers.py: 26 markers, the 9 nested catches among them.
  - (3) The logged debt is a merge-base delta (census_ratchet).
  - The ladder copy is dropped.
  - Every planted blind spot is counted, read by its body, or named in the cannot-see list; the selftest plants 10 forms. The three live sites now carry `refusal` markers.
  - Nothing is left for census-site-marker-conversions.
- B1 TAKEN. Terminal is computed per DECLARED ending. The reviewer's row is green; the redundant `first.terminal_sliver &&` is gone.
- B2 TAKEN, one part FIXED DIFFERENTLY.
  - `Attempt::Volume(closure)`; the volume is skipped off the earlier endings through `read_in_turn_after(name, attempts, |item, earlier|)`. One door; `read_in_turn` is that with `earlier` ignored. The Cell and the take-`unreachable!` are gone.
  - One `unreachable!` stays: the door hands back every attempt when none answered, so the last report is the volume's, but no type carries that.
  - The door's doc has one sentence each on R, F and a capture.
- B3 TAKEN (above).
- B4 TAKEN: sentences for an empty `attempts`, a name equal to a funnel predicate's, an Undecided not minted by the funnel, and a check_unlogged nested in choose/unlogged.
- C1 TAKEN. Both reviewers' branches are merged. The parallel-map pair and the fault pair are each folded into one row with both assertions; the order row is kept.
- D1 TAKEN: two sentences plus the cost (M6: 2 and 4 leaves; (B): 4 and 8).
- D2 TAKEN: cast 6; territory; turned_inside not converted; the separation; "Reds: none" retracted.
- D3 TAKEN. 8455's fixture is now in the branch through the 12-13 main merge. On this head it passes as on main: 64 leaves, 63 splits, parted, no flip, 62 s.
- E1 TAKEN: `cast_aims` is `side_at_infinity` with `VolumeUnasked`; one loop.
- E2 FIXED DIFFERENTLY: `unlogged` and `check_unlogged` share one private body (`unlogged_recording`). `unlogged` drops the frame `check_unlogged` must read. The stray `///` is gone.
- E3 TAKEN: one macro slot plus one `Watches` carrier into par_map.
- E4 TAKEN: `validate::WalkUnread` and `side_reader::VolumeUnasked`; `VolumeRefusal`'s doc says what a refusal is to the door.
- E5 TAKEN: the number is dropped.

Coupling note: on this head no verdict of an abandoned attempt, check or choice, is on a node's record. Pinned by `an_attempt_leaves_no_step…` and the reviewer's cap row. 9101 has not landed; neither merge of main (12-12, 12-13) touched drive.rs's record readers.

For the next unit: at width 0.025 the tilted cut's kept escalations are all reads the count never reaches, four per answer, all from one edge.

MERGES: reviewers at d6afa416ff (add/add of `the_reader_door_review.rs`, folded). main 738f1c9ddd at 3d7906cd52 (foot's-gap row: both sections kept, mine re-pointed at markers).

RAN (opt 1, the head's code)
- clippy on 8 crates, all targets and features, no force-warn: clean.
- geom-core + topo ci: 6433/6433.
- editor-core: tilted rows + revalue_corpus + edit_refusal_recourse 22/22; the pocket row green.
- Door and review rows 48/48.
- M1 and M5 over 46 rows. Red under M1: 16 (every door row but the choice row, every reviewer row but the worker row, 4 topo, the ±0.2 row). Red under M5: 11 (4 door, 2 reviewer, 4 topo, the ±0.2 row).
- Gates green with the merge base, selftest OK, work lint ok.
- CI follow-ups: read_or_derive's expect is cfg_attr (unfulfilled at default features); the conic census skips profile's door; the libm scope pins and the question-mark register follow.

HOSTED, run 49070996026 on 99822c2430, step level
- Success: lint (fmt, clippy, gates), viewer, test (app), corrupt input, falsifier, tools, freecad, python, both demos jobs, sym instrument, interval.
- test (kernel) FAIL, one row: in_band_sweep `a_circle_of_radius_1500_places_its_roots_within_the_zero_band` at ε 1e-6, a varying-seed fuzz row. Held by work/germ/a-circle-of-radius-1500-certifies-miss-on-two-true-roots-at-eps-1e-12.md. Green on the run before.
- slow set FAIL, one row: `curve_pair::pose::window::oracle::a_window_reading_the_dense_distance_contradicts_is_pinned_red`. Held by work/green/main-red-the-window-oracles-pinned-red-reads-radius-as-a-size.md. The tilted rows passed.
- gate ok: red on those two.
- On a1db723947 the slow set also failed `offer_rows::every_withdrawn_tolerance_stays_withdrawn` (work/green/main-red-a-withdrawn-offer-meets-a-march-refusal-at-the-transverse-frames-reach-past-tangency.md) and `square_search::the_square_wall_arm_agrees_with_the_traced_section` (work/green/main-red-the-square-wall-arm-search-mismatches-the-traced-section-at-a-seed.md).

The PR body still carries the appended generated-by footer, which I cannot remove through the API.
