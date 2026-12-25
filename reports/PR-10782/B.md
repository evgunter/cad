
**Head reviewed:** 8ccb89c84b1aa818be5898ebcbfb4bd97ec2f0e9, confirmed. **Probes:** branch `review/10782-X` (bc9182ed5), files `crates/editor-core/tests/review_10782_x.rs` and `crates/viewer/tests/review_10782_x.rs`. **Isolation:** I read nothing of the other reviewer's and no `analysis/` branch.

## Verdict: APPROVE-WITH-FIXES

I found no wrong placement in the kernel for a mate as defined. The fix that matters is in the docs: as written, they lead a user to bury a part, and nothing refuses it (finding 1).

## Findings

**1. MAJOR (docs only). A flag mate written as the docs describe it buries the part, and nothing refuses.** DEMONSTRATED, sure.
- `docs/guide/assembly.md:150` says two flags "rests one face on the other". `crates/pncad-py/pncad.pyi:3071` (`PoseDef.flag`) and `crates/pncad-py/src/py/pose.rs:237` say "Two flags mated rest the faces". `crates/editor-core/ASSEMBLY.md` (the "A mate equates two poses" sentence) says the same.
- That holds only with a `flip` on one side. Without it the two outward normals agree.
- Case: a 4×3×1 plate and a 2×1.5×0.5 block, `Mate(flag(block, bottom, low_edge), flag(plate, top, front_edge))`, slide 0.25. The block stands at z 0.5 to 1.0, inside the plate, and at x -1.75 to 0.25. There is no fault.
- The guide says how a plane, axis, pivot or direction mate says which way it faces. It never says that a flag mate needs the flip.

**2. MINOR. Two spellings of one turned-over cut slide opposite ways, and a flip inside a cut escapes the sense walk.** DEMONSTRATED, sure of the behaviour, unsure whether it is wanted.
- `flip(cut(top, front))` and `cut(flip(top), front)` are the same pose: at slide 0 the two maps agree. At slide 0.5 the copies stand 1.0 apart, on opposite sides.
- `FlagLine::own_line` (`crates/editor-core/src/pose.rs:191`) says "with every flip along its definition undone". `odd_flips` (`mate/value.rs:160`) stops at a `Cut`, so that is not true of a cut's operands.
- By the same stop, a plane mate whose `to` is `RoleRead(cut(flip(top), front), "plane")` is admitted, where `RoleRead(flip(cut(top, front)), "plane")` refuses `Reversed`.
- `Meet` and `Through` stop the walk in the same way, so there is precedent. The flip of `by` (the fence) must stay admitted. The question is only the flip of the first plane.

**3. MINOR. The text that says what each mate leaves does not name the two new kinds.** BY-INSPECTION, sure. The tracker row closes with "The page is `crates/editor-core/ASSEMBLY.md`". Not updated:
- `ASSEMBLY.md:115`, the table "The mates / Leave / A value may run";
- `crates/editor-core/src/mate.rs:786` (`Coord`: "The freedoms each bundle's mates leave");
- `pncad.pyi:7394-7405` (`Coord`) and `crates/pncad-py/src/py/mate.rs:313`;
- the module header of `mate/value.rs`;
- the guide's "Values" section.

A Python user is told nowhere in `Coord` that a flag leaves `Coord.slide()` and a pivot `Coord.spin()`. This is the class to sweep.

**4. MINOR. Text on orientations still says that a flag mate carries one (claim 3).** BY-INSPECTION, sure.
- The author is right: with every turn fixed there is no least turn, as for a frame mate.
- `docs/INTENT-STAGE3-SPEC.md:187` must change in three places: "a flag's plane" in its first list; "A point or a frame mate carries the identity"; and its last sentence, which puts both kinds' charts "on this rule". Only the pivot's chart is.
- DESIGN `[placement.values]` (`docs/DESIGN.md:1787`) says that where the mates fix a direction the placement writes an orientation. A flag fixes directions and writes none, and which line its slide runs along is not stated there. The PR body does not mention that clause. It is ratified text, so somebody has to decide whether it may be re-worded here.
- No code that I found relies on the old sentence.

**5. MINOR. Refusals that send a flag's author the wrong way.** DEMONSTRATED, sure.
- (a) A flag whose edge does not bound its face says "…the edge does not bound the face. Recourse: read it off geometry whose carrier has one" (`eval/mod.rs:3783`). The carrier is fine. The recourse should be to pick an edge of that face. By inspection, the vertex case and `BothSides` get the same recourse.
- (b) A read slide off the line ends "…or slide along a target axis or the mated direction" (`mate.rs:1702`). A flag mate admits no target axis.
- (c) `Coord.slide("x")`, the form the guide teaches, refuses as "each of constraints 1, 2 fixes an equation…, delete one". `Coord.slide()` is never named, there or in the unpinned refusal.

**6. MINOR. Real faults that the PR's rows do not catch.** DEMONSTRATED, sure. I planted 15 faults. The PR's rows caught three (carrying a pivot, carrying a flag, and the read-back's flip). Of the twelve that survived, these seven change behaviour:
- `Slide` of a pivot, `Slide` of a flag, `Spin` of a pivot, `Spin` of a flag, each made a no-op;
- `flip_reverses` answering "no" for a pivot's axis and a flag's plane and line, which switches off the `Reversed` refusal through those roles;
- a pivot's `point` role giving the axis's foot;
- the pivot arm of `unobservable.rs`.

The other five look equivalent or invisible at `f64` (key tags of roles or definitions that cannot meet, the pivot's `tightened`, the chart's fallback line, a lever). My `x_a_flag_and_a_pivot_are_moved_whole` catches the four moves and passes on the head, so the code is right there. The body's "Would they fail?" does not say that this group is unheld.

**7. MINOR. The enclosure row encloses nothing.** BY-INSPECTION, sure. `a_flags_slide_keeps_its_tangent_and_its_enclosure` (`flag_and_pivot_mates.rs:1053`) says "a box encloses it", but it runs `Interval` under default options, with no parameter box, so it checks a point. No row runs a pivot mate at a dual or an interval scalar, and no row differentiates by the target's own motion. My probes do all of that and pass.

**8. MINOR. A pivot mate's box is much wider than its axis mate's.** DEMONSTRATED, sure of the numbers. One seat, spin ±0.1:

| Mate | Width in x | Width in z |
|---|---|---|
| pivot | 0.90 | 1.33 |
| axis with a slide of 0 | 0.17 | 0.36 |

The turn entries are identical. The axis mate's translation is set in closed form (`Chart::seated`). The pivot's is carried through the measured spin, since `Seat::Point` returns `None` there (comment at `mate/value.rs:117`). It is sound, and it will escalate in an analysis where the axis mate would not.

**9. NOTE. One new row is over the 0.25 s bar here.** DEMONSTRATED on this box, unsure for the hosted runner. Under `ci.yml`'s compile settings, alone, best of five:

| Row | Time |
|---|---|
| `a_gesture_keeps_the_freedom_a_flag_or_a_pivot_leaves` | 0.257 s |
| `a_flag_mate_seats_a_block_flush_and_slides_it_along_the_edge` | 0.240 s |
| `a_pivot_mate_seats_a_rim_on_a_rim_and_leaves_the_spin` | 0.229 s |

None is on the slow list. On a plain debug build all 13 take 0.36 to 1.55 s.

**10. NOTE. No row saves and loads one of the four new roles.** BY-INSPECTION, sure. The persistence row holds the four definitions only.

## The claims

1. **Held.** 120 face-edge pairs on a plate with a blind pocket, a through hole, a front notch and a boss, and 120 more on its mirror image, against an analytic box model of the solid. Sampled edges that do not bound the face all refused. The cut's side also held, in the random mates below.
2. **Held, except finding 2.** 60 random flag mates (edge or cut, `by` flipped or not, either side flipped) match `T_to · T_on⁻¹` to 1e-9 on a turned base. A flip carried by a copy does not reverse the slide.
3. **The author is right; the text must change** (finding 4).
4. **Held.** Over all 24 orientations and both senses, a pivot mate and the axis mate of its axes stand (40) or refuse backwards (8) together, naming one orientation, with equal turns. `Reversed` is held by the PR's row and by inspection.
5. **Held for a mate's sides, a cut's `by`, and a copy. Fell for the walk through a cut's first operand** (finding 2).
6. **Held.** One closure serves `Meet` and `Cut`, so there is one margin (by inspection). Exactly parallel planes refuse. I did not run nearly parallel ones. Faces that share no edge work.
7. **Admission held.** The words did not (finding 5). A read direction off the line is admitted at value 0, as the rule's text allows.
8. **`mate_implies` held**, by the PR's 49-pair rows at three tolerances. The code lists I read are right. **The documentation lists fell** (finding 3). `SeatReads::read` in the viewer has a wildcard that says "as written" for the four definitions, which the viewer row covers in general terms.
9. **Held as far as run.** The corpus placement bits, persisted text, name tables and sweep digests are unchanged. 571 of the 573 rows I selected by name pass. The other two are main's: one is `work/sym/main-red-the-minted-names-rows-holed-plate-mints-no-value-without-an-expression.md`. The other, `intent_s2_c_world::the_migrated_world_is_the_pre_c_product`, reads the same digest (200ec33b3cae82e8) on the merge base. I found no open row that clearly holds it.
10. **Held.** The definitions round-trip. An evaluation over a prior recomputes for all 81 ordered pairs of nine target spellings, swapped and flipped cuts included. An older reader meets an unknown variant; I did not run one, and the format has no version by policy.
11. **Held.** Tangents by the slide or spin and by the base's turn match central differences at `Dual64` and `Dual&lt;Interval&gt;`, including a base exactly on the axes. Boxes over both parameters hold their sampled members. See finding 8 for width.
12. **The PR body's examples work as written.** The docs do not agree with the behaviour (findings 1, 3, 5). The whole Python suite passes: 1,141 run, 2 skipped as slow.
13. **Held.** Both edits say what PR 8497's last comment settled, and the body names the clauses it changed. It is silent on `[placement.values]` (finding 4).
14. **Partly.** The rows hold their names except finding 7, and finding 6 lists what they miss. The limits are true: on a moved base the flush seat by a flag carries 2 findings, where the same seat by a plane mate carries 0. The viewer opens, proposes and re-commits both kinds with no change to the document.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for the files that the diff touches.

- **Matters most. Q1, a flag's slide is its own path in three places** (likely): `slid_along_a_flag` (`mate/value.rs:1743`), an early return in `read_back` (`:1206`) and one in `seat_after` (`mate/seat.rs:393`). Each re-spells what the chart does for other kinds, and only `own_line` ties them. The class is "a kind handled before the chart". A frame cut from a flag will meet it next.
- **Q7, `read_off_face_with`** (`eval/wire/pose.rs:815`) (likely): it takes `(PoseRead, VarId)`, picks the kind with `PoseRead::Vertex =&gt; Pivot, _ =&gt; Flag`, then dispatches again on the entity key. It is two functions in one, joined by a wildcard. `(plus, _) =&gt; plus` at `:867` needs its comment to be read.
- **Q1, `leaves`** (`mate/solve.rs:794`) (unsure): `Slide(None)` still lists three families by hand, beside arms that now read `turns()` and `slides_left()`.
- **Q2, "Two axes kept keep the third"** (`mate/coset.rs:954`) (sure): it was the frame arm's comment and now stands over the flag arm. It is true there, but says nothing of the flag's line.
- **Q5, "no reader sees a slide along it"** (`PoseValue::Flag`'s doc) (unsure): the invariant rests on the private field and `through`, which is good. The sentence promises more than the type shows.
- **Q3**: findings 6 and 7.
- **Small** (sure): several re-wrapped doc comments run well past their neighbours' width, for example `Mate` in `pncad.pyi` and `Flip` in `pose.rs`.

## Ratings

- **Idiom and structure: 4.** `SubgroupFamily::turns` replaces two hand lists cleanly, and `FlagLine` keeps its foot canonical by construction. The three flag side paths cost a point.
- **Test quality: 3.** Geometry is judged through the document's doors on a turned base, but slides, spins, roles and real boxes are unheld.
- **Honesty of docs and comments: 3.** The limits are candid and true. The user docs say "rests" where the default buries, and the value tables are stale.

## Deviations from the row

- **Reported:** the rung-1 composition and the viewer's pick are split into two P1 rows, and the pivot and frame cuts are left to their own row.
- **Silent:** the row's "0 findings" and drafted-wall rows moved with the split, and are in the new row. The spec sentence in finding 4 was left as it stood.

## What I ran

- The PR's rows, the pair table, the outputs rows and the value-chart rows at ε 1e-9, 1e-6 and 1.37e-12: all pass, with 11 of my probes alongside.
- The probes above, 15 planted faults, and timings under CI's compile settings.
- The whole Python suite, and about 40 Python calls as a first-time user.
- The viewer's fast set without `app`: 1,417 pass. `cargo check` of the viewer with `app` for wasm32 passes; I did not run CI's clippy on it.
- One red row on the merge base.

## Not checked

- Hosted CI: the PR is a draft, and its check runs at this head are skipped.
- The viewer's `app` rows, clippy, demos, and the full editor-core fast and slow sets.
- Splits that divide a flag's face or edge, instances of another document, and near-parallel cuts at the edge of the band.
- The interaction with PR 10857. A trial merge with today's main is clean.



Correction from the reviewer, 02:18Z: ten of the probes, not eleven, ran at all three tolerances. The two written later (the moved flag and pivot, and the role keys) ran at the default ε only.
