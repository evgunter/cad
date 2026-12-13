# Delta read: fillet-radials (PR 9119)

You read the FIX PASS of a unit whose full single review is done. The reviewer who wrote that review cannot continue, so you take its place for the delta read. You are not re-reviewing the whole unit, but you may read anything the fixes touch or rest on.

**First read `docs/prompts/reviewer-style-lane.md` in full.** It is the standing second half of every review.

**Range: `77ccf97e79b..24aa4a3fbc8`** on `boxfinish/fillet-radials`. The head is frozen: `git fetch origin boxfinish/fillet-radials && git checkout 24aa4a3fbc8`.

Below, in order: the review report, the orchestrator's ONE fix list to the author, and the author's fix report, all verbatim.

## What to answer

1. **Each item on the fix list.** Is it TAKEN as stated, or is the author's different form at least as good as the letter? Where the item was a defect, show the fix with a mutant or a row that goes red without it (DEMONSTRATED), or say BY-INSPECTION. Check every ARGUED item's argument.
2. **The merges in the range.** What did each write beyond the automatic merge? `t=$(git merge-tree --write-tree M^1 M^2 | head -1); git diff $t M`. A merge that re-wrote reviewed code is part of what you read.
3. **Does the fix pass mint a fresh instance of what it closes** (the style lane's last stance bullet)?
4. **The hosted run on the head, read at the step level** (the jobs API's step conclusions, not job names). Name each red and whether it is red on main.
5. **Anything the review report raised that neither the fix list nor the author's report addresses.**

## Rules

- Verdict on the ladder: APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS.
- Findings are MAJOR / MINOR / NOTE, each DEMONSTRATED or BY-INSPECTION, plus a `## Style` section with sure / likely / unsure.
- Report in ≤150 lines.
- A row worth keeping is pushed to `boxfinish/review-fillet-radials-delta`. Give it a doc line saying what it pins and which mutant reds it.
- Use a private `CARGO_TARGET_DIR` outside the checkout, and a private scratch directory; never the session scratchpad.
- Launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground. Never end a turn with a build, a test or a wait still running.
- Send one line with your time estimate within ten minutes, then ONE report, both with the `send_message` tool of the claude-code-remote MCP server to session_id `session_013QoYWYDafoXFXBkoDoWM5w`. Load the tool with ToolSearch if it is not listed.
- GitHub is `gh api` REST only, for reading. No Co-Authored-By trailer, no model names, no email addresses or personal identifiers anywhere.

Also read the line-pair coupling: the line-pair unit (PR 9083, not yet merged) re-spells line arms. The author's A1 says what this unit now hands it; judge whether that account is true.

## The review report

===== 2026-12-13T03:54:01.613Z (13280 chars)
review-fillet-radials: ONE report. Frozen head 77ccf97e79b (boxfinish/fillet-radials), base = merge base a8b282678f.
    
    VERDICT: APPROVE-WITH-FIXES. No MAJOR. Every recorded radial I could probe points at its own vertex on both handednesses; geometry is bit-identical to base; every moved pin reproduces. The fixes are in the rows, one exemption, one loose pin, the tracker and two doc sentences.
    
    ## MINOR
    1. DEMONSTRATED. The unit's rows see one handedness only. Mutant: turn sense dropped at the line×line fillet (`path.rs:5196`, `.sensed(ArcSweep::Cw)`), so every clockwise and reflex corner records the radial pointing away from its vertex. All of `recorded_directions.rs` stays green (its `rounded_square` and the rounded square of `each_verb_records…` are counterclockwise right angles). In the whole profile suite it is red only through `generic_replay::no_corpus_row_escalates_at_interval` and `…the_corpus_replays_at_interval…`; nothing at `f64`. My pushed rows are red under it.
    2. DEMONSTRATED (measurement) + BY-INSPECTION (cause). A fillet's START radial is not an identity of the plain algebra. At `Sym&lt;Interval&gt;`, box 1e-4 on the first side's anchor and the radius, 6 filleted fixtures: `on_radial(end radial) − t2` renders as the form `0` at every fillet; `on_radial(start radial) − t1` is a non-zero form with `sqrt` and `select` atoms at every fillet, and reads Zero only through its registration. (Swept legs: both ends are the form `0`.) With the registry off the filleted loops refuse to build over that box, so I could not read it unregistered. Cause as read: `sugar.rs:271` spells `t1 = corner − v1·(setback/len1)`, the leg's direction a second time from the corner and the chord over a root, while the radial recorded is `pending.dir` turned. Against the ruling ("the unit each end was built FROM"), radial 0 is the unit the end is equal to wherever both `PathCornerAdvance` windows decided Positive, not the one it was built from. It adds no axiom main lacked (`register_incoming_tangency` states the same fact in another spelling) and the witness accepts it everywhere I ran. The sentences at `lib.rs` `Facts::Registered` ("the proof built the ends from") and `path.rs:5193` say more than the code does for `t1`. Yours to weigh against the ruling. likely.
    3. DEMONSTRATED. `decide_3_split_rows_interval.rs:164`: `carrier_on_surface_2` is added to the `traded` exemption with no pin, no comment and no need. With it removed the row passes on head (`[243, 0] -&gt; [243, 0]`; the same on base). The comment above now says neither side trades any, so the bracket's whole `traded` arm exempts three predicates from "no predicate loses a decision", and this one has no pin behind it: a loss on it would be silent.
    4. DEMONSTRATED. `sym11` pad: base reads 1572 / 1785 numeric / 40 frozen, head 1572 / 1773 / 46. Six more frozen forms under this unit, no cause stated (the report says "unchanged"), absorbed by main's ceiling 59 and floor 1527. Your pin rule (re-cut to what the head reads, with the cause) was applied to the bracket (1398 / 12, exact) and not to the pad.
    5. BY-INSPECTION. A site that holds one unit takes the third arm. In a mixed line×arc fillet (`path.rs:4962` `resolve_arc_pending_ray_arrival`, `arc_fillet.rs:151`), the tangent point on the straight leg is `center − left_normal(dir)·(sgn·radius)` (`sugar.rs:1286`): that end's radial is the held director turned, no root. `Facts::Registered` takes the pair or nothing, so it is minted. The row's sentence "their tangent points are the same projections" is false for that end, and the site is not named with its reason. sure of the code, likely of the reading.
    6. Tracker (BY-INSPECTION unless said). (a) GREEN row, "Documents that freeze on main today": bracket at 1e3ε "2 leaves, frozen 377, NEED [375, 375]". The report and `a_drive_serves…`'s own comment say that drive certifies whole (one leaf) under lowest terms; my `sym11` read has the bracket at 12 frozen on head and 366 on base. Measured before lowest terms reached the branch and reads as today; not re-measured by me. (b) `work/sym/the-bracket-proves-fewer-and-freezes-more-…` and `work/sym/the-canonical-root-trades-…` are both `open` and untouched; this unit removes the subject of each (366 → 12; no trade). `sym11`'s doc dropped its pointer to the first; `decide_3`'s new comment cites the second for a trade it says is gone. (c) `a-retrying-drives…` has no section for what the head measures.
    
    ## Spec deviations
    - Silent: the class hit list (discipline §5) is in neither the report nor a row; the `fillet-side…` row lists only the cannot-record sites.
    - Silent: the ruling on the `(1, −6.1e-17)` director asked for the verb to be named and filed. It is in a test comment (`recorded_directions.rs:865`, `of_angle`) and on no row.
    - Reported: the retry rows stay on main's pad at 64 terms. Checked in part: the key-rows file is byte-for-byte base's; the bracket's past-ceiling replay at the shipped budget reads `retried: 0` on base and head. I did not replay the 10ε bracket at the default budget.
    - Reported: the rule-G rung row closes 2 `carrier_matches_mapped_source` at `LADDER_TERMS = 64`, against the 72 M2 measured at the default. The rung has a row only under a test budget. Green on head.
    - The pad ceiling 59 → 63 of your claim 7 does not exist on this head (see MINOR 4 for what does).
    
    ## NOTE
    - Claim 2, DEMONSTRATED. Differential base → head, my own harness, 10 fixtures (ccw and cw square, ccw and cw skew triangle, an L with a reflex corner, a hairpin near π, a corner turning 0.02 rad, swept legs left and right, an arc_fillet side) at `f64` and `Sym&lt;Interval&gt;`: 215 lines each side; vertices, centres, radii, sweeps, turns, kinds and refusals identical bit for bit; nothing builds or refuses differently. Only directions differ (53 validated lines: recorded against minted; worst component 2.05e-14, at the hairpin, where the mint is the ill-conditioned one). The arc_fillet side is unchanged. At `Sym` only the three non-fillet fixtures validate; the seven filleted ones refuse identically on both trees (unguided validation Indeterminate at a box of ε/64), so the validated symbolic differential covers no fillet.
    - Same run, unsure. Head records three negative zeros where base minted `+0.0` (cw square: radial `(−0.0, 1)`, director `(−1, −0.0)`). Not chased to a reader that keys on the sign bit. And axis-aligned legs spelled by angle now give fillet radials `(1, −6.1e-17)` where base minted `(1, 0)` (the unfiled `of_angle` item).
    - Claim 3. `Held` is `Facts` without its radials (`ByConstruction` ⇔ `registers()`); they cannot disagree, since every `Facts` at these sites is made from a `Held`. No site lost a registration against base (each old `Registered` site is `Registered{…}` or `RegisteredRadialMinted`; both register endpoints).
    - Claim 4. `seg.rs:820` mints only on `None`. Mutant "mints anyway" is red in `a_reversed_constructed_loop_validates…` and `a_tables_arcs_radials_are_minted…`.
    - Claim 5. Doors read: `BuiltArc::reversed` (swap), `decided()` (drops, named), `ConstructedSegment::reversed` and `value_channel`, `retrim_first` (refused unless the first side is straight, `path.rs:4975`). After a clockwise loop's canonical reversal each validated radial still points at its own end (my `f64` row, on the validated loop).
    - Claim 6. `geom-core/src/arc.rs` is base's and main's, untouched: 8 endpoint facts and 8 radial facts, no rim, nothing about a sign.
    - Claim 8, by my runs (default ε only). `decide_3` bracket cmms `[315, 18]` → `[333, 0]` both sides, `carrier_on_surface_1` `[243, 0]` held. `m10_9` door `Buys(77)` → `Buys(27)`. `sym11` bracket pin (1324, 376) → (1398, 12); reads 1372 / 366 → 1398 / 12. `sym_9` 1510 (11 retried) → 1535 (13). `a_drive…` `bracket_split` 2e3ε → 5e3ε: green on base at 2e3, green on head at 5e3; its guard (`certified + refused &gt; 1`) is what turned. The 23 rows of the five files pass on head; the five I ran on base pass at base's values. The `nextest.toml` line adds the rung row to the slow set.
    - Claim 11, read. `f64`: radials are carried to validation and stored (registration is a no-op). `Interval`: the same, and the registration is a witness check. `Sym`: registered, read by the door. `Dual`: as its value channel. Nothing is carried that no scalar reads.
    - Claim 12. No hosted run. Mine: profile 801/802 on head, 799/800 on base, the one red `raw_door_census::no_production_source_writes_a_vertex_table` on both. The two editor-core reds the report names are red on both trees. `cargo fmt --check` clean on head. Sweep was not run by me; the report's 29 reds and its one unrowed red ("rim arc beside spline wall") are unchecked. Three ε not run.
    - The report's mutants. Abs setback: red in `a_line_line_fillets_radials…` only, through `!form.contains("abs")` on a rendered form. Leg minted: red. Minted fillet radial: red. Rung: not re-run.
    
    ## Mutants (mine, each against `recorded_directions` + my two rows)
    - fillet radials swapped; radial unturned; leg radials swapped; leg end = start: author's rows red, mine red.
    - turn sense dropped: author's rows GREEN, mine red (MINOR 1).
    - third arm at the fillet; leg minted; run-in director dropped or negated: author's rows red.
    - `BuiltArc::reversed` without the swap: red (`each_arc_verbs_stored_arc_is_exact_over_a_box`, `each_verb_records…`). `ConstructedSegment::reversed` without it: red (3 author rows, my `f64` row).
    - tangent arc radials swapped: 4 author rows red. End radial minted at the fillet: 2 author rows and my symbolic row red.
    - No mutant survived every row.
    
    ## Rubric
    - Idiom/structure 4: the enum removes the live assert and the `Option` beside the proof; `Held` is a clean input. One point for the all-or-nothing pair (MINOR 5) and three copies of `away`.
    - Test quality 3: node-identity rows are sharp, but one handedness, right angles only, no row asks `on_radial = vertex` for a fillet, and the abs row reads a rendered string.
    - Doc/comment honesty 3: MINOR 2's two sentences, `reversed()`'s "the radials stay where they were proved" beside "swapped", pin comments that carry history (`1510 -&gt; 1535`), and the tracker items.
    
    ## Style (exercised Q1, Q2, Q3, Q4, Q5, Q6, Q7; Q8 not: `path.rs` is 8,700 lines and I read its changed regions and their callers, not the file)
    - Q1, sure. `path.rs:4088`, `path.rs:5196`, `family.rs:1493`: "a tangent turned a quarter away from the centre" is three identical closures, each under its own comment restating the rule. Base had one; this unit wrote two more.
    - Q1, likely. `sugar.rs:316` `centre_facts: Held`, `sugar.rs:1639` `OffsetCentres.facts: Held`, `arc_fillet.rs:137`, `path.rs:4617` `fillet_facts → Held`: fields and a function still named "facts" hold the other type.
    - Q2/Q5, sure. `lib.rs:641` `BuiltArc::reversed`: "the radials swapped. Its facts are the arc's, so the radials stay where they were proved" reads as two opposite things.
    - Q2, likely. `sym_9_retry_interval.rs:499` and `decide_3…:150`: the pin comments narrate how the number got here rather than what holds.
    - Q3, sure. `recorded_directions.rs` `an_endpoint_free_legs_radials…`: the end radial is checked at `f64` to 1e-15 and for "no sqrt" only, left side only; my rows add the right side and the form.
    - Q3, likely. `a_line_line_fillets_radials…`: `!form.contains("abs")` passes on any spelling of a sign the renderer names otherwise.
    - Q4, sure. MINOR 6(b): two open rows and two doc pointers cite a premise this unit removed.
    - Q6, sure. Three measured pins (`Buys(27)`, 1535, 5e3ε) are guarded by their own rows; the pad's is not re-cut (MINOR 4).
    - Q7, unsure. I would have spelled `t1` from the held director so the start radial is the same kind of identity as the end's; and a `Facts` that can hold one radial.
    - Class, likely. MINOR 1's shape (rows on one handedness) is worth a look in the tangent-arc and bulge rows of the same file; not swept.
    
    ## Executed
    Two trees built at CI's profile; profile suites on both; 23 editor-core pin rows on head and 5 on base; the `sym11` receipt on both; `decide_3` with the exemption removed; the two reported editor-core reds on both; 15 mutants; the dump differential; the registry-off measurement; clippy (CI's flags) and fmt on the rows.
    
    ## Rows pushed
    `boxfinish/review-fillet-radials` at 252ad6a6e0 (the frozen head + one commit), `crates/profile/tests/a_recorded_radial_points_at_its_own_vertex.rs`:
    - `a_recorded_radial_points_at_its_own_vertex_at_f64`: red under swapped radials, the turn sense dropped, a radial unturned, a fillet or leg recording nothing, leg radials swapped or end = start, `ConstructedSegment::reversed` without the swap. Green on head, red on base.
    - `a_recorded_radial_points_at_its_own_vertex_at_the_symbolic_scalar`: red under the same, and under an end radial minted from its vertex (not the zero form). Green on head, about 12 s.
    
    Note: `boxfinish/fillet-radials` now reads fe5dbe7ceb; I reviewed 77ccf97e79b only. Build directories are being removed; holding for the delta.

## The orchestrator's fix list

===== 2026-12-13T03:55:09.276Z
(BOXFINISH orchestrator) fillet-radials: the review is in. APPROVE-WITH-FIXES, no MAJOR: every recorded radial it could probe points at its own vertex on both handednesses, geometry is bit-identical to base, every moved pin reproduces, no mutant survived every row. This is the ONE fix list. Its rows are on `origin/boxfinish/review-fillet-radials` (252ad6a6e0 = the frozen head + one commit, `crates/profile/tests/a_recorded_radial_points_at_its_own_vertex.rs`): merge that branch. Finish your merge of main and the PR first if they are not done; the fixes go on top, and you send ONE report at the end (head, PR, hosted run read at step level, each item taken or argued with the reason).

A. Code
A1. The start radial is not built from what is recorded. `sugar.rs` spells `t1 = corner − v1·(setback/len1)`: the leg's direction a second time, from the corner and the chord over a root, while the radial recorded is `pending.dir` turned. Measured by the reviewer at `Sym<Interval>` (box 1e-4 on the first side's anchor and the radius, 6 filleted fixtures): `on_radial(end radial) − t2` is the form `0` at every fillet; `on_radial(start radial) − t1` is a non-zero form with `sqrt` and `select` atoms, Zero only through its registration. My ruling was "the unit each end was built FROM". So build `t1` from the held director where one is held, so the start radial is the same kind of identity as the end's; where none is held, that end is minted and says so. Acceptance: the start form is `0` at those fixtures; say what moved at f64 (bits, pins) and re-cut. Correct `lib.rs` `Facts::Registered` ("the proof built the ends from") and the sentence at the line×line fillet in `path.rs` to what is then true. This touches the line arm the line-pair lane (PR 9083) is moving: say in the report what you changed there.
A2. A site that holds ONE unit records nothing. In the mixed line×arc fillet (`resolve_arc_pending_ray_arrival`, `arc_fillet.rs`), the tangent point on the straight leg is `center − left_normal(dir)·(sgn·radius)`: that end's radial is the held director turned, no root, but `Facts::Registered` takes the pair or nothing, so it is minted. Let an end record what it holds independently of the other, unless that changes the fact set in `geom-core/src/arc.rs`; if it does, stop there, correct the row's false sentence ("their tangent points are the same projections"), name the site with its reason, and file a row.
A3. From the parked row `work/boxfinish/the-fillet-reads-two-signs-off-numbers-into-what-it-stores` (read it; you already removed its site 2): site 1, `Leg::tangent_point`'s circular-leg arm, `spoke.norm().copysign(rho)`: a sign read off a number into a stored point, and the gate refuses only a definite Negative, so a ρ in band reaches it at either sign. The sign comes from the gate's decision, carried as a literal as you did for the setback; where the gate does not decide it, a typed refusal. The row's two closing tests are the acceptance; then close the row in this PR. If you judge this is not this unit's ground, say why in one line and I re-open the row instead.
A4. `decide_3_split_rows_interval.rs`: `carrier_on_surface_2` is in the `traded` exemption with no pin, no comment and no need (the row passes without it on head and base). Remove it.
A5. One home for "a tangent turned a quarter away from the centre": three identical closures (`path.rs` twice, `family.rs`), base had one. Fields and a function named "facts" that hold `Held` (`sugar.rs` `centre_facts`, `OffsetCentres.facts`, `arc_fillet.rs`, `fillet_facts`): rename. `BuiltArc::reversed`'s doc says "the radials swapped" and "the radials stay where they were proved": say one thing.

B. Rows
B1. The unit's rows see one handedness: with the turn sense dropped at the line×line fillet (`.sensed(ArcSweep::Cw)`), all of `recorded_directions.rs` stays green; only two interval corpus rows see it, nothing at f64. The reviewer's rows are red under it. Then sweep the same shape in the tangent-arc and bulge rows of that file (counterclockwise right angles only?) and add the other handedness and a non-right angle where it is missing. Hit list in the report.
B2. `sym11` pad: base 1572 / 1785 numeric / 40 frozen, head 1572 / 1773 / 46. Six more frozen forms with no cause stated, absorbed by a loose ceiling. Find the cause (which forms), re-cut the pin to what the head reads, as you did for the bracket.
B3. `a_line_line_fillets_radials…`: `!form.contains("abs")` passes on any spelling the renderer names otherwise. Assert on the form's structure if a reader exists; if none does, say so at the row.
B4. Pin comments state what holds, not how the number got here (`sym_9_retry_interval.rs`, `decide_3…`).
B5. The retry rows stay at 64 terms: replay the 10ε bracket at the default budget once and report the reading. The rule-G rung closes 2 `carrier_matches_mapped_source` at `LADDER_TERMS = 64` against the 72 measured at the default: the rung has a row only under a test budget. Add the default-budget row (slow set) or say what it costs and why not.

C. Tracker and text
C1. The class hit list (implementer-discipline §5): one line per construction that records, mints or cannot record, in the PR body and on the `fillet-side…` row.
C2. The `of_angle` director `(1, −6.1e-17)` on axis-aligned legs spelled by angle (base minted `(1, 0)`): I ruled it named and filed; it is in a test comment only. File it on the slate `work.py territory --files -` gives.
C3. Head records three negative zeros where base minted `+0.0` (cw square: radial `(−0.0, 1)`, director `(−1, −0.0)`). Sweep for a reader that keys on the bits of a stored unit (key hashes, `to_bits`, the STEP writer, the signed-zero fold) and say what you find; file if one does.
C4. GREEN row "Documents that freeze on main today": its bracket line (2 leaves, frozen 377) predates lowest terms on your branch; re-measure it or mark it dated. On SYM's slate, `the-bracket-proves-fewer-and-freezes-more-…` and `the-canonical-root-trades-…` are open and this unit removes the subject of each (366 → 12; no trade): add a dated note with your measurement to each (do not close another program's row), restore or correct `sym11`'s pointer and `decide_3`'s comment that cites a trade it says is gone. `a-retrying-drives…` gets a section for what the head measures.

D. Still owed from my 02:35Z note if not done: the "rim arc beside spline wall" sweep red confirmed on clean `origin/main` and filed on GREEN; where your records change when a line's arm holds the director and signed length as one value.

The reviewer holds for ONE delta read on the head you report.

## The author's fix report (2026-12-13T10:25Z)

fillet-radials fix-list report (ONE). PR #9119, head 24aa4a3fbc85b6bdb1ce2fa55106619184e57143 (review branch 252ad6a6e0 merged; main merged twice, last time the only conflict was the slow-set line). Hosted run 49092203273 on that head: gate ok GREEN; every job that ran green at step level (change filter, lint fmt/clippy/gates, test kernel at default + 1e-6/1e-12, test app, slow set, mesh meter). The earlier pushed head f8dab45 was red on 3 things, all from the reviewer's new file: gates (its f64::EPSILON oracle unlisted in bare-rounding-sites.tsv), kernel 1e-6 (its "nearly straight corner" r=0.05 has sagitta 2.5e-6, in band at 1e-6), fast-set bar (its symbolic row 11.5s hosted). Fixed: listed; r=0.5 (sagitta 2.5e-5); the symbolic row and my 5-polygon fillet row are in the slow set. Head merges main clean now.

A1 TAKEN, in a different form than asked: t1 from the centre (c − σr·n̂₁) makes the start form 0, but takes t1 off the incoming ray's algebra and the stored-form joint check run-in↔arc escalates over a box (boxed rounded square refuses, PathFilletJointTurn). Taken instead: line_line_fillet_trims takes dirs [pending.dir, arr_ang]; tan(φ/2) = split_half_tan over the unit directors (len 1); t1 = corner − d̂₁·setback, t2 = corner + d̂₂·setback. No root in turn/setback/tangent points; chord lengths read by the fit gates only. Start form: Zero via registration, not form 0 (select atom of tan(φ/2) remains), no sqrt — reviewer's row now asserts end/swept-leg forms "0" and the fillet start form holds no sqrt (mutant t1 spelled from the chord: red). Docs corrected: Facts::Registered (radials are the construction's own unit at each end turned; zero form where the centre is spelled from that vertex, registered tangency at a line×line start), fillet_arc doc, trims docs. f64 moves: fillet_stored_tangency corpus 40–54 fields in 15–21 loops (per ε) by 1–6 ulps, one 0.0→3.06e-17 (of_angle residue, C2), no verdict/joint moved, 3 goldens re-derived; path_differential rounded-square hand chain re-blessed (3 sweeps +1 ulp); sugar quotient test reads unit directors. LINE-PAIR (PR 9083): this is the line arm — the trims now take the two held unit directors (pending.dir = incoming ray unit, arr_ang = arrival unit) and never the chords for geometry; the run-in records pending.dir; when a line's arm holds (director, signed length) the trims should take its director half, and the setback's sign/length stays σ·r·tan(φ/2).

A2 STOPPED as ruled: recording one end changes the geom-core fact set (Arc2::register_radials ties the turned start radial to the end; ConstructedSegment::Arc radials and Facts::Registered are pairs read by sweep). Row's false sentence corrected on fillet-side row; filed work/boxfinish/one-end-of-a-mixed-line-arc-fillet-holds-its-radial-and-records-none.md.

A3 TAKEN, closing variant argued: Leg::tangent_point circular arm is c + spoke·(R/‖spoke‖); the sign is the fillet_enclosing_carrier verdict "not Negative" as the literal. A typed refusal at ρ decided Zero was implemented and measured: grid A authors r equal to its carriers' (ρ exactly 0 at ~1 corner in 8), it turns 1530 of 10694 NoCornerOfPair envelopes into whole-path OffsetLeverTooShort and moves 5 recourse censuses (fillet_overrun_nearest_fit, fillet_radius_at_anchor, both review_fillet_overrun_nearest_fit probes, review_fillet_attr_r2_probes) — so not taken; the row's first closing condition ("same point at either sign") is the closing test: sugar::tests::a_tangent_point_is_the_same_at_either_sign_of_an_offset_radius_in_band (mutant copysign restored: red). Second closing test: the line×line no-abs row. Row closed (PR 9119) with that account. Say if you want the refusal variant instead.

A4 TAKEN: carrier_on_surface_2 out of traded. A5 TAKEN: one home crate::radial_from_tangent (3 sites); centre_facts→centre_held, OffsetCentres.facts→held, fillet_facts→fillet_held; BuiltArc::reversed doc says one thing.

B1 TAKEN: fillet row over 5 polygons (ccw/cw square, ccw/cw skew triangle, ccw L with reflex corner), sense read from the stored arc, f64 bits + Sym nodes + no abs; swept-leg row both sides; tangent-arc row adds turns 0.4/−0.25 (bulge row already had both senses, non-right). Hit list: line×line fillet row (was ccw right angles only), swept-leg row (left only), tangent-arc row (right angles only); bulge row already covered. Mutants red: sense dropped at fillet (cw square), leg winding dropped (Right).
B2: after A1/A3 the pad reads 1572 / 1773 / frozen 22 (base 40; first head 46) identical at 3 ε; pin re-cut to (1572, 22). The first head's +6 were not attributed form by form — they are gone with A1/A3 (not separated between the two).
B3: no public structural reader (SymOp is private; render_of is the only one) — said at both rows.
B4 TAKEN: sym_9, decide_3, m10_9, sym11 comments state what holds.
B5: bracket 10ε at default budget: [symbolic 1399, numeric 1557, retried 0, frozen 4]; at 64 terms [1397, 1559, 0, 20]; no rung closes anything at either budget. After A1 the rule-G rung closes nothing on the bracket, so the rung row moved to the pad at 64 terms (rule G closes arc_span 1 + carrier_matches_mapped_source 4, FROZEN each; rule A nothing; shipped = G; mutant red), and a new slow row sym_9_the_brackets_leaf_needs_no_rung pins both budgets under all 4 ladder settings (~8 s). No document retries at default, so no default-budget rung row.
Other pins on head: decide_3 bracket cmms [333,0]x2, cos_1 [243,0]x2; m10_9 bracket door Idle (was Buys(27)); sym11 bracket (1399, 4); sym_9 receipt 1542 (5 retried); dup row bracket 5e3ε.

C1 TAKEN: class list one line per construction on fillet-side row + PR body table. C2 FILED: work/profile/an-axis-aligned-leg-spelled-by-angle-records-a-director-a-rounding-off-its-axis.md (territory: program.rs is profile's; now also reaches stored geometry, corpus 0.0→3.06e-17). C3: no reader keys on derived unit bits: fold_signed_zero folds document inputs only (editor-core distribution); content keys are of inputs; STEP fmt_real prints −0.0 bit-exact and step-export 68/68 green incl. filleted_die.step; editor-core digest rows green. Nothing filed. C4 TAKEN: dated notes on SYM's two bracket rows (not closed; both closing conditions read true on head); sym11 pointer restored; decide_3 comment now says the trade is not on this tree; memo-race row's bracket line dated; a-retrying-drives row has a "what the head measures" section.

D TAKEN: rim-arc row red on clean origin/main 0d4a962126 (334.7 s; expects PlaneNurbs TubeStraddles, gets Escalated TransversalityTube ssi_tube_transversality_straddle) — filed work/green/main-red-a-rim-arc-beside-a-bent-spline-wall-stops-describing-its-rim-edge-at-tube-transversality.md.

Sign check re-taken (7 docs, all leaves, head vs main's profile src): no sign change; only segment_direction_axis readings no longer asked (bracket 36→18, pad 35→5 / 45→15); bracket NumericZero→Symbolic: cmms 162, carrier_endpoint_start/_end 36 each, carrier_line_circle 9; bracket symbolic 12348→12591, numeric 14274→14013; pad numeric 8925→8865; link/plate/annulus/d_tabs identical.
Local suites (pre-last-merge code, re-run rows after): profile 803/804 at 3 ε (raw_door_census, main's); editor-core 4045/4047 (fix_loop_polygon_expr, m10_5 a_band_costs, main's); sweep 25 red all red on base (graze row stopped >780s); step-export 68/68; lint all steps 0. Head frozen for the delta read.
