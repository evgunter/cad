# Review of PR 11378 at fcd47c83dae

## Verdict: APPROVE-WITH-FIXES

I found no wrong geometry and no program wrongly admitted by the new code. The fixes are two gates without tests, one false statement in the PR body, one written point whose trim is not checked, and one overstated paragraph.

**The hosted gate has tested nothing at this head.** The PR is a draft. The check runs show `change filter`, `merge ref` and `gate ok` as success, and every test, lint, interval, Python and demo job as `skipped`. The evidence so far is the author's local runs and mine below, so the real gate still has to run before the pair lands.

## Findings

**1. MINOR. Two gates of the new verb can be deleted with `profile`'s integration suite still green.** DEMONSTRATED by mutants. I ran `cargo test -p profile --test all` at ε = 1e-9, not the lib tests or doctests.
- `crates/profile/src/path/fillet_one.rs:402`, `leave_self_aimed`'s `pend_junction` for a self-aimed spec at a leg end. Without it, a `Bulge`/`Via`/`Center` side that leaves smoothly along the arriving leg is no longer refused `JunctionTurnWithinTolerance`. In a 100,000-chain probe that refusal vanished everywhere, and hundreds more undeclared joints drew (for `Arc::center(.., Start)`, 1425 → 1729).
- `fillet_one.rs:761`, `positive_radius`. Without it, r = 0 and r = −0.1 refuse for unrelated reasons (`FilletArcFlattenedInStorage`, `NoCornerForFillet`, `NoCornerOfPair`) and never as `NonpositiveFilletRadius`.

**2. MINOR. A replay refusal still tells its reader to write `FilletOne`, and the PR body says it does not.**
- `Takes`' `Display` (`crates/profile/src/path/program.rs`, about 2705–2785) lists `state.verbs()` without `Verb::is_offered`.
- An unclosed chain says "Recourse: continue with … ArcFillet, ArcFilletArc or FilletOne", and `crates/profile/tests/path_program.rs` (about 1093) pins that sentence.
- The body says "the sentences that tell a person what to write next leave it out by the same predicate".
- DEMONSTRATED by the pinned test, which passes. By inspection, the viewer (`sketch.rs:4989`) and editor-core (`program.rs:4041`) match on the error kind and do not print this text, so it reaches direct users of `profile`.

**3. MINOR. A trim past `Arc::via`'s through-point `q` draws without refusing.**
- PATHS-DESIGN line 463 counts "a point on an arc" as a written point. The rule at line 189 says a trim past a written point refuses, but then lists only three: the incoming arc's endpoint, an arrival's endpoint, and the entry.
- Failing input: tip (5, −1) heading west, radius 0.3, `Arc::via(q, …)` on the circle of radius 2 about the origin, `q` 0.02 rad past the corner. The tangent point lands at angle −0.309 while `q` is at −0.504. It draws, and `q` is on no piece.
- DEMONSTRATED (`p_via_q_trimmed`). The old verb does the same, so this is inherited. The code or the doc's list has to say which is meant.

**4. MINOR. "Its point refuses no corner … and has no say" is not true near parallel.**
- Places: `crates/profile/README.md:407-409`, `Line::along`'s doc (`fillet_one.rs:197-200`), `ArrivalSide::Through`'s doc (`arc_fillet.rs:130`).
- `fit_lines` still levers the turn by the distance between the two sides' points.
- Failing input: `Ahead` from (0, 0) heading east, a line through (1, 0) at 1e-4 rad, r = 10. The pose's point 1 m past the corner draws. The point 1 m before it refuses as undecided. At 1e-5 rad the same pair is draw against `NoCornerForFillet`.
- DEMONSTRATED (`p_along_lever`). The PR body discloses this; the README and rustdoc do not.
- The refusal's advice, "move both anchors away from the corner", is also odd for a point that is said not to matter, though following it works.

**5. NOTE. The body's "All the differences are `along(pose)`'s" misses one class.** `Arc::via(q, Start.arrives_tangent())` as a first step now refuses `ClosesWithNothingDrawn`, where the old verb said "the two carriers touch tangentially". There were 50,066 cases in 1,000,000 chains, and the old verb refused every one. DEMONSTRATED. The new sentence is the better one. The body's "Decisions" section discloses the rule but not that the words differ from the old verb.

**6. NOTE. With an ellipse arc in the loop, the walk closes and validation never accepts.** DEMONSTRATED (`p_ellipse_first`). In 60,000 chains whose first side is `EllipseTo`, 10,121 closed, by `along(Start)` or the `Via` token. All 10,121 refused `EllipsePairUnbuilt`. The limit is the validator's own and older than this PR: "use an ellipse only as a whole loop". So "works for an ellipse arc" holds for the walk only. No test in the PR covers it.

**7. NOTE. The radius a refusal names does not always build.** DEMONSTRATED (`p_radius_lever`). I took the "use a radius of X m or less" radius exactly as printed in 1,791 refusals. 1,730 then built and 61 refused again, `along(Start)` among them, because the trimmed arc would then end before the incoming arc's own point. This comes from the shared fit. README's "the fillet it names builds past this gate" is literally right, but the author still ends at a second refusal.

**8. NOTE. At ε = 1.37e-12 some arc arrivals refuse "There is no way through: this is a kernel defect; report it"** (`PathArcStartOnCarrier`). DEMONSTRATED: 27 cases in 1,000,000 random chains, each with the old verb alike but for the verb's name in the sentence. Inherited; I did not check whether it is filed.

**9. NOTE. The next unit's leftovers are in this PR's body and not in its row.** `work/repeat/the-four-fillet-verbs-and-their-arrival-states-retire.md` does not mention deleting `is_offered` and `NoStepForVerb`, the GUIDE example that moves, the 12 `profile` outlines, or the duplicates shared with `arc-onto`. BY-INSPECTION.

## Claims

1. **Nothing remembered: held.**
   - `p_after` built 99,822 chains twice, once with `fillet_one` (`along` and `ends_at`) and once with the same pieces written by hand. Each took one random continuation: `tangent`, `cusp`, `turn`, in-band directors, `line_to`, arcs, an old fillet, a new fillet, or `along(Start)`. Every pair either ended at the same points (within 1e-6) or refused with the same kind.
   - After `along`, the tip does carry a `Run` anchored at the pose's point. Dropping it changed no outcome in 100,000 single-fillet chains or in the suite.
2. **Same as the old verbs: held, except finding 5 and the verb's name inside finding 8's sentence.**
   - Whole debug-printed loops and refusal sentences compared, with 300,000 chains at each of ε = 1e-9, 1e-6 and 1e-12, then 1,000,000 at each of 1e-9 and 1.37e-12. No pair drew differently, and none drew on one side only.
   - For the refactor, I compiled the merge base separately and hashed every old-verb outcome (bits, step numbers and words): 60,000 chains at 1e-9 and 200,000 at each of 1e-6 and 1.37e-12. The hashes are identical. The one normalisation was the `FilletOne` entry in the "continue with" list.
3. **`along(Start)`: held, except the ellipse half (finding 6).**
   - `p_no_move` compared the entry and every earlier vertex bit for bit over random chains; none moved.
   - 100,000 random chains at each of three ε gave no joint refusal from validation. What it refuses is real self-crossing, or in-band contacts and near-full arcs. At 1e-6 that included one `TangentialContact` after `along(pose)`, and 9 undecided loops for `along(Start)` whose sites I did not trace.
4. **Trim past a written point: held for the three points PATHS lists, broken for `Via`'s `q`** (finding 3). Exact fit and ±0.5, 5 and 100 ε around it behave (`p_edges`).
5. **Admission as `arc_to`: held.** 60,000 tilts at 1e-9, 20,000 at each of 1e-6 and 1.37e-12.
   - Whatever `arc_to` refuses, `fillet_one` refuses with the same kind.
   - Where `arc_to` accepts and the fillet refuses the departure, the drawn arm is the longer one, and that is the arm validation reads.
   - The second check is pinned by a test. The first is not (see claim 9).
6. **Replay: held.** I typed all 110 (from, to) pairs. Each replays to the same loop as debug-printed over f64, and each replays over an interval by its own record. In random chains 14,426 of 14,473 interval replays passed. The other 47 were undecided, a wider box in the examples I read.
7. **Types: held.** 21 calls that should not type-check each fail with their own error:
   - `Ahead`, `Sweep`, `ArcLen`, `End` or `Radius` at a point;
   - specs aimed at `Start` as `from`, and a `Stretched` `from`;
   - `Via` or `ends_at` with a bare `Start`;
   - tips with no position;
   - a second fillet straight after `along`.

   I found no pair in PATHS that is missing.
8. **Cannot reach a document: held by inspection only.** `LoopProgram::from_recorded` refuses `NoStepForVerb`, the viewer uses `offered_verbs`, and the Python census lists the verb as not bound. I built none of those crates.
9. **Mutants.** 37 in all, 21 killed and 16 survived, with the suite and ε of finding 1.
   - **Survive and change behaviour:** the two in finding 1.
   - **Survive and changed no outcome class in 100,000 chains, so perhaps equivalent:**
     - dropping the first `departure_check`, or using the radius alone as its arm;
     - `along`'s forgotten `Run`;
     - `Supplied` read as `Checked`;
     - `end_at` at half the distance, or without the radius.
   - **Survive, effect not measured:**
     - the arm on `along`'s tip;
     - `on_its_rays` swapped in `along(Start)`;
     - the written radius of `Arc::radius` dropped;
     - `Via`'s through-point dropped from the run out;
     - the recording of the arrival side and of the incoming side (what a refused fillet's drawing shows);
     - `StepForm::roles`' narrowing for `along`;
     - `is_offered` returning true (other crates may catch it).

## Deviations from the spec

- **Disclosed:** the turn lever between two lines; `along` always takes the ladder's corner; no document, viewer or Python step; the old verbs' order guards kept; duplicates with `arc-onto`.
- **Silent:** findings 2, 3 and 6.
- **The two-corner rule does what the body says for its example.** The shipped test on that circle and line passes and reaches the first corner through `ends_at`. I did not re-derive the body's counts.

## Ratings

- **Idiom and structure: 4/5.** The corner choice is truly shared, not copied. The cost is several parallel vocabularies.
- **Test quality: 3/5.** All 110 pairs are drawn and validated, but two gates and most recorded data have no test.
- **Honesty of docs and comments: 4/5.** The body discloses its costs with numbers. Findings 2, 4 and 5 are where the text goes past the code.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6. Not Q7 or Q8. **The ones that matter most are S1, S3 and S4.**

- **S1 (Q1, likely).** `fillet_one.rs:297-420` and `530-735`; `path/shape.rs:170-240`. One concept has four spellings: the typed values (`Along`, `EndsAt`, `ArrivingVia`…), the wire `FilletTo`/`Arriving`, the form `ToForm`/`FromForm`, and the internal `ArrivalSide`. Each new arrival has to be added to all of them. The class is every spec family in this module.
- **S2 (Q1, likely).** `fillet_one.rs`, the `written()` methods (304–723); `path/program.rs:1913-1929`. A typed call writes itself to the wire form, and replay turns the wire form back into the typed one. The pair agrees by convention and tests, not by construction.
- **S3 (Q5, sure).** `README.md:407-409`, `fillet_one.rs:197-200`, `arc_fillet.rs:130`. Three places promise that the pose's point has no effect, and one gate reads it (finding 4). The class is an absolute sentence about a value that a margin still uses.
- **S4 (Q3, sure).** `crates/profile/tests/one_fillet.rs`, `a_trim_past_a_written_point_refuses`. The entry case accepts `Outgoing` or `Both` and looks only at the first corner. By my arithmetic both legs overrun there (setback about 12 against 9 and 5.7), so the answer is fixed and the test does not say which. The assertion also matches substrings of debug text.
- **S5 (Q3, likely).** `one_fillet.rs`, `every_pair_of_sides_draws`. The different ways of writing one incoming arc are compared to 1e-9 only, at every ε row including the least, where that is hundreds of times ε. A disagreement larger than ε passes there.
- **S6 (Q3, likely).** The old-against-new comparison was "made once and not kept". It is the only evidence for bit equality, and no committed test holds that property while both verbs exist. The surviving mutants on the written radius and the through-point fall in this gap.
- **S7 (Q1, likely).** `path/shape.rs:189` and `198-200`. `ToForm::AlongStart` reports its target as `TargetKind::StartArriving` so that `reads_the_start` can test one value. The kind then means both "the author wrote the token" and "the arrival reads the entry's direction". The doc comment carries what the type does not.
- **S8 (Q4, likely).** `arc_fillet.rs:49-60`, the module's "Order of operations". Step 2 still says each corner is gated for reach against the arrival's anchor. For `ArrivalSide::Through` there is no such gate. The enum's own doc says so, and the overview does not.
- **S9 (Q4, sure).** `README.md:82-83` says no later step moves a piece "but for a seam fillet's close, which retrims the first". There are now two seam fillets and only the old one does. The same phrase stands at about 196–199. The sentence is ambiguous until the old verb goes.
- **S10 (Q6, likely).** `path/words.rs:118-123`. `is_offered` hard-codes one verb and names the work row that will delete it, but that row does not list it (finding 9). The schedule is one-way.
- **S11 (Q2, unsure).** `arc_fillet.rs:147-158`, `end_at`. The comment bounds the foot at 2R + r and the code uses 2(R + r). Half that distance changed nothing in 100,000 chains, so the margin rests on the comment alone.
- **S12 (Q1, unsure).** The `profile` crate root now exports `Line`, `Arc`, `Along`, `Pose` and `Bearing`. They are very general names beside `Segment::Arc` and `geom_core::Line2`. The body flags the overlap with `arc-onto`, but not the generality.

## What I ran, and what I did not look at

**Ran:** the probes above, the mutants, the 21 compile failures, and the merge-base comparison. All builds went through the build slot.

**Not looked at:** `editor-core`, `pncad`, `viewer` and `pncad-py` were read in the diff and not built. I did not run the lib tests and doctests of `profile` on their own, clippy, fmt or the demos, and did not re-check the body's list of outlines that would move.

**Isolation:** I read no other agent's branch, checkout or scratch directory. While waiting for the slot I listed processes and saw two other agents' command lines (`fxb`, `arc-onto`); they name directories and commands, nothing about this PR.

**State:** the checkout is clean at fcd47c83dae and the target directory is deleted. Probes are in `/tmp/claude-0/s/523781484013/scratchpad/rfil-x/probes/` (`rfil-x_probe.rs`, `rfil-x_old.rs`, `rfil-x_cf.rs`). The mutant lists are `mut.py`, `mut2.py` and `mut3.py` one level up, with results in `mut_A.txt`, `mut_B.txt` and `mut_C.txt`.
