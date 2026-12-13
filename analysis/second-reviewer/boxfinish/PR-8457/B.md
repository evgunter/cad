REVIEW B — PR 8457 at 653fe28eb3 (unit diff = 6de718b296..head)

VERDICT: NOT-MERGEABLE-AS-IS. One slow-set row is red on the head and green on the merge base (M1); the fix looks small. Everything else is APPROVE-WITH-FIXES grade. The door itself held against every path I tried.

## MAJOR

M1. DEMONSTRATED, sure (cause: likely). `editor-core::all revalue_corpus::revalue_boss_union_apart_to_its_parting` and `revalue_plate_param_apart_to_its_parting` FAIL on the head and PASS on the merge base, alone and unloaded, deterministic. Head: `(decisions in step, checks paired)` left (2557, 3896), pinned (2557, 4030). Both are slow-set rows, so CI on this PR never ran them (their file is not edited); the nightly would. The row splits the symbolic recorder's decisions by `Decision.role` (`revalue_corpus.rs` `streams`). The diff removed the check scope around the rays and the volume (`side_reader.rs`: was `checking(|| cast_aims(..))` and `checking(volume)`, now only `checking(|| face_geos(..))` at :609), so an attempt's decisions are stamped with the caller's role. Frames are dropped, the sym recorder is not: it is a second record the door does not own. I did not run the fix (attempts inside `checking`) to confirm. The PR body's "Reds: none on the head, locally or hosted" is wrong.

M2. DEMONSTRATED, sure. The editor acceptance row cannot fail for the unit's subject. `a_tilted_cut_certifies_whole_over_its_box` is green under M1, M5 and my OWN_C (an abandoned attempt's verdicts logged when a later one answers: the M19 shape), on the head and at 11930ab50f; red only under M6 ((2,1) for (4,3)). A door watch over the whole drive shows why: at ±0.025, ±0.05 and ±0.1 every side read answers on attempt 0 (39/39, 73/73, 141/141); no leaf ever abandons a first ray. So the body's account ("a leaf whose first ray is undecided has an answering ray that read past an edge in band, and so bisects") is not what happens on this head. The file's module doc and name claim "certifies … on the side reader's answer, not its route". No topo row of the PR pins the record on a reroute either (OWN_C green on all 24 side-reader rows). Per review policy an untested axis that is the row's subject blocks. My row `review_a_box_answering_on_another_aim_holds_its_witness_record` closes it at the reader: the tilted cap does reroute with a clean record (4 boxes), green on head, red under M1, M5, OWN_C.

M3. BY-INSPECTION + DEMONSTRATED, sure. The gate is a table that copies the tree, the form `scripts/gates/README.md` "What a census compares the tree against" (PR 8965) retires: "never … an exact count per file or crate, a roster of names". `reader-door-catches.counts` holds 123 per-file `logged` counts red both ways (I raised one registered count by 1: red), a `detached` roster of 48 lines pinning every call of two named fns (the README's clippy `disallowed-methods` + `#[expect(reason)]` case), and a `ladder` roster whose 55 (file, fn) keys are exactly `any-climb-pins.counts`'s 55: a second copy of an existing roster. The merge of main already cost a re-take commit (b0ee853142, 13 files). `work/ciw/census-site-marker-conversions.md` does not list it, so nothing schedules the conversion. Owed: convert (merge-base delta for `logged`, drop the duplicate `ladder`, markers for the pinned shapes) or a filed row.

## MINOR

m1. DEMONSTRATED, sure. `read_in_turn`'s doc: terminal "only where every undecided ending was terminal and none was Unsettled". An attempt that caught a reading wholly in band and ended `Unsettled` comes out terminal: the frame's first escalation replaces the ending (`(_, Some(source))` arm). Row `an_unsettled_ending_over_a_terminal_reading_is_not_terminal`, red on the head. Consequence is small (a sliver named `side_read` where the ending said refinable); doc or code should move.

m2. DEMONSTRATED, sure. Two door behaviours have no row in the PR: `par_map` carrying the attempt count (OWN_D green on every PR row in geom-core and topo) and the fault path recording the faulting attempt's escalations (OWN_E likewise). My rows `a_check_on_a_worker_inside_an_attempt_reaches_the_record` and `a_fault_records_the_faulting_attempts_readings_alone` go red under each.

m3. DEMONSTRATED, sure. The scanner misses ordinary spellings its "cannot see" list does not name: `if let Err(_) = door(..)`, `let Err(e) = door(..) else`, `door(..).map(..).unwrap_or(..)`, `.map_err(..).ok()`, `.and_then(..)`, a named catch-all arm (`other =>`), `Err(e) if e.in_band() =>` (10 of 18 plants MISSED). Live uncounted sites of those spellings: `geom-brep/src/props/curved.rs` `sphere_boundary` and `torus_classify` (`if let Err(miss) = require_zero`), `topo/src/census/curved.rs:86` (`decide(..).map_err(push).ok()`). On reading, all three hand the undecided outcome on or push it as a finding: no hidden catch found, but the count is not what the header says it is.

m4. BY-INSPECTION, likely. Ruling (B) leaves the answering attempt's escalations on the node; ratified E6 says "an attempt, abandoned or answering, leaves no step and no escalation" and "an escalation on a node's log means a question ended unanswered". Disclosed and filed (`design: true`), and I agree it is the conservative choice against the first cut. But the code now departs from a ratified sentence on an orchestrator's ruling with E6 unedited; that reads to me as Ev's call. Measured cost on the tilted cut: under E6's letter (M6) it certifies in 2 leaves, 1 split, members equal; under (B) 4 and 3.

## NOTE

n1. Separation asked for, DEMONSTRATED, sure: at 11930ab50f (the final door, before main's ball-centre rays) M1 leaves the tilted pin green, as on the head. The door's rule moved it, not main's rays: only the first cut made leaves certify on a later aim, which M1 then bisected.
n2. Claim 6, DEMONSTRATED, sure: f64 differential of my own, every `side_at_infinity` result dumped on both trees, topo + editor-core default profile (slow set included): 3,545 shared tests, 2,229,252 reads, no attributable difference (Out, In, Fallback with its set-asides; f64, Interval, Sym, Dual). 8 files differ: 2 I killed on base (load), 2 are my dump's interleaved writes with equal counts, 4 are `review_cleave_farplane` fuzz rows that vary run to run on one binary. No test reaches `SideUnread::InBand` or a fault, so those two paths are equal to main by reading only.
n3. Failures: 14 on each tree. Head-only: M1's two. Base-only: the two I killed. 12 shared (source-reading rows tripped by my instrument in both trees, and `revolved_notch_bodies::…refused_in_every_pose` at f64 and Interval, which spins past 5 CPU-minutes on the merge base too).
n4. Claim 8, BY-INSPECTION + n2, likely: the volume is attempted exactly where main read it (no ray answered, none kept a pair); Fallback counts are equal. I did not build the wrong-sense cavity (a face the rays cannot read is one the volume walk refuses too; not cheap).
n5. Claim 9: at ±0.1 the tilted cut certifies whole, 16 leaves, 15 splits; at ±0.2, 25 and 24, none refused, 3 of 207 answers on a later aim. Merge base at those widths not taken.
n6. Claim 5, BY-INSPECTION, likely: no silent `unlogged` scope I read decides a member's answer inside an attempt (F31 period/azimuth pick a copy of one point; F48 runs only at a rounding witness). Not exhaustive: 20-odd sites, I read four. M3 is green on every topo and editor row: F23's fault already declares `Undecided`, so the forwarding is unexercised outside geom-core.
n7. Claim 13: on the head, gate ok; lint (gates step), kernel (default eps and the eps rows), app, slow set (10 tests, the PR's three among them) all ran green. Skipped: interval, both demos jobs, python, sym instrument, step export, viewer wasm. `closure tests` is red on `pncad the_north_star_audit…`, a filed main red.
n8. Corrections. Body: `cast (4)`, register holds 6 (`aimed_ray` 3, `missed_side` 2, `walk` 1), same before the merge. Body's territory lists `solid_contain.rs` and `shell_role_reader.rs`; neither is in the diff. Dispatch: nothing in `turned_inside` was converted; it is still `check_unlogged`, the change is the forwarding. Body: M1 reds the choice row; mine does not (my M1 relogs the attempt's frame; an implementation difference).
n9. The PR 8455 pocket document: not done, I could not find the fixture cheaply.

## Claims 1, 2, 4, 11, 12
1. Held. Nested door, inner unanswered door, panic in an attempt, fault, parallel map: rows below, all green on head. No production `par_map` job inside an attempt runs outside `detached`.
2. Held by reading every caller. `missed_side` and `shell_role_reading` rank reports into refusals only; check 7's `Fallback { volume: None }` arm pushes nothing but `VolumeUncomputable` is already pushed on both ways to it.
4. Held: PR's thread row green; my order row over all 6 orders of three endings: one escalation, same flag.
11. No sentence for: `name` equal to a funnel predicate's name; an empty `attempts` (records nothing, returns `Unread`); an `attempts` iterator whose items depend on earlier attempts (the side reader's own volume filter does); `Undecided(Indeterminate)` not minted by the funnel; `R` or `F` carrying a sign or an in-band reading (`PointInSolidError` can).
12. Re-run as runtime switches in one build: M1 5 geom-core rows + 2 topo; M2 1; M3 2; M5 4 + 2 topo; M6 1 + the tilted pin; M7 1. Mine: per-ending mint 3 rows + 1 topo; terminal-if-any 1; abandoned verdicts kept 1 (geom-core only, see M2).

## Deviations
Reported: ruling (B) (m4: owed to Ev, I think); forwarding narrowed to `check_unlogged` (improvement, pinned by M7's row); rerouted-member row moved to topo (fair, but the editor row's doc was not moved with it: M2); `face_geos` in `checking` (half of what M1 needed). Silent: the unit's "census, pinned at zero" delivered as a register of 290 lines with a `row` disposition; attempts leaving the check scope (M1).

## Rubric
Idiom/structure 3: the door is small and its two conditions are in the types; the side reader's use leans on a lazy `filter` over a `Cell`, a `Cell<Option<FnOnce>>` and three `unreachable!`.
Test quality 3: door rows are sharp and every author mutant reds what is claimed; the editor row and two door behaviours are unpinned (M2, m2).
Doc/comment honesty 3: the door's doc states (B) plainly; one sentence is false (m1), one module doc claims what its rows do not show (M2), the body misstates the head's reds.

## Style
Exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 in part (side_reader.rs whole, k_stats.rs from the frame types through the door, not the rest).
- Q1, sure. `scripts/gates/reader-door-catches.counts` `ladder` lines duplicate `any-climb-pins.counts` key for key. Class: any gate added beside an older one over the same shape.
- Q1, likely. `side_reader.rs:830` `cast_aims` (test-support) is now a second copy of the reader's attempt loop "read as its attempts are", with no frame rule and its own `aimed` count; nothing holds the two together.
- Q1, sure. `k_stats.rs` `check_unlogged` re-spells `unlogged`'s body (bracket, classify, finish) where it used to call it.
- Q2, sure. `k_stats.rs` `unlogged`: a stray empty `///` line added at the end of its doc.
- Q4, likely. The deleted paragraph over `SIDE` ("Why its rays and its volume are checks") was the only statement of the invariant M1 breaks; a doc deleted where the code drifted.
- Q5, likely. `Unanswered::Unread` also holds `Unsettled` endings, which are not "read nothing at every member".
- Q7, likely. `VolumeRefusal` implemented on `Option<Result<Option<Indeterminate>, SignLimit>>` (`validate.rs:7863`) and on `&str` and `()` for tests: a trait on anonymous shapes.
- Q7, unsure. `side_reader.rs:620`: whether the volume is attempted is decided by a side effect of earlier attempts read lazily by the iterator.
- Q3, sure. `members_of_every_certified_leaf_build_the_witness_part` is green on the base and under every mutant, mine included.

## Executed
Builds of head, merge base and 11930ab50f at CI's profile. The differential (n2). Author mutants M1, M2, M3, M5, M6, M7 and five of mine over `the_reader_door`, the 24 topo side-reader rows and the tilted cut. Tilted cut on head and pre-merge under M1, M5, M6. Door watch over the drive at four widths. Gate, selftest, a planted catch (red), a lowered count (red), 18 scanner plants. CI check runs and step lists on the head. Read only: claims 2, 5, 8.

## Rows pushed (on review branch B)
geom-core `the_reader_door_review`: `a_door_inside_an_attempt_leaves_its_caught_reading_and_not_its_answer` (red: M1, M3, M5, M6, per-ending mint); `an_unanswered_inner_door_is_the_outer_attempts_ending` (M1); `a_check_on_a_worker_inside_an_attempt_reaches_the_record` (M3, M6, count not carried); `an_attempt_that_unwinds_leaves_no_attempt_open`; `a_fault_records_the_faulting_attempts_readings_alone` (M1, fault escalations dropped, per-ending mint); `an_unanswered_questions_flag_is_the_same_in_every_order` (per-ending mint, terminal-if-any); `an_unsettled_ending_over_a_terminal_reading_is_not_terminal` (RED ON THE HEAD, m1).
topo `tilted_cap_rows::review_a_box_answering_on_another_aim_holds_its_witness_record` (M1, M5, abandoned verdicts kept, per-ending mint; 0.14 s).

Holding for a delta read.
