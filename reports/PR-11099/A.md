# Review Reviewer A of PR 11099, frozen head 9549517f42

**Verdict: NOT-MERGEABLE-AS-IS.** Two MAJORs, one cause, one line to fix. With that line in, both probes pass and the PR's 12 rows stay green. The rest of the design held under everything I ran.

Probes: `review/11099-A` @ 3ab36766cc, `crates/editor-core/tests/review_11099_A.rs`, in a small test target `x` (builds in about 15 s once the libraries are built): `cargo test -p editor-core --test x -- review_11099_A`. Two rows there are red on purpose.

## Correction to the brief
- **The frozen head is not on GitHub.** `git ls-remote` gives dd7937760 for both the PR branch and `refs/pull/11099/head`. I reviewed 9549517f42 from the local object. No hosted check ran on the code: the check runs I read are a draft's, `gate ok` with every test job skipped. So the verdict rests on the PR body's local runs and mine.

## Findings

**1. MAJOR, DEMONSTRATED, sure. A flag whose *plane* alone is mated is taken for the whole flag, so faces level by a number are proven one.** `coincide/stated.rs:257`.
- `mated` passes `*read` to `spelled`, which ignores `read.role`. A mate side that reads `flag.plane` is recorded under the flag's spelling with a key of kind Plane. The next mate that reads the same flag plainly is "written alike", and the two keys are unioned across kinds.
- Two such joins, one on each side of a plane mate, put two *flags* in one class although only their *planes* are mated.
- Scene (`a_flags_plane_mated_alone_does_not_make_the_flags_one`): two plinths with level tops by a plane mate, their fronts level by one typed slide. A block sits on each plinth's flag, and a third is mated to the second's `flag.plane`. The two blocks' fronts read `SameOriented MarginIdentity`. Move the slide by 0.25 and they are 0.25 apart. Without the third block the row is `unproven`, and on the base it is `unproven` in both. So a real finding is silenced.
- Same at 1e-6 and 1.37e-12.
- `flag.plane`, `pivot.axis` and `pivot.point` are public roles, and existing tests mate by them.

**2. MAJOR, DEMONSTRATED, sure. The same join reaches `unreachable!` (`stated.rs:355`), so the check panics.**
- A pin on a plate by *opposed* pivots, plus parts mated to the `.axis` and the `.point` of each of the two pivots. Axis and Point keys of one pivot are joined with no sense, and the opposed axes then contradict the unsensed points.
- Row `x_a_pivots_roles_read_alone_state_no_two_senses`. The base proves all 12 of its rows. Same at the other two tolerances.

**Fix tried for 1 and 2:** `(role.is_none() &amp;&amp; read.role.is_none()).then(|| spelled(..))`. Both probes pass and the 12 rows stay green.

**3. MINOR, by inspection, sure. The no-panic argument at `stated.rs:347` is stale.** It says two keys are joined twice only through `to` keys one mate reads alike. This PR added two more ways to join (roles, and `written`), and the prose was not re-derived. That is how 2 got in.

**4. MINOR, DEMONSTRATED, sure. Faults that make false proofs leave all 12 rows green.** I planted 14 of my own; 4 turn a row red, 10 survive.

| Fault | Rows | What it means |
|---|---|---|
| height off the pivot's point dropped (`mated.rs:318`) | survive | false proof. My row `x_a_face_off_the_pivots_point_...` turns red |
| alike flags joined across copies (maps test at `stated.rs:267`) | survive | false proof. My row `x_one_flag_in_two_copies_...` turns red |
| a cylinder's tilt off the axis dropped (`mated.rs:335`) | survive | false proof by reading; no row from me |
| `settle` ignored for `Against::Plane` (`replay.rs:474, 734`) | survive | no row rests on a Zero with a finding |
| `Against::Axis` rests dropped (`replay.rs:1015`) | survive | same |
| the `whole` guard for picks and yielded copies dropped (`mated.rs:168`) | survive | no row has a pick or a family |
| only the second maker states "alike" | survive | the cut-document case has no row |
| second wall's `across` unread (`mated.rs:212`) | survive | equivalent: unit normals with equal leans imply it |
| a point reverses; roles only the pose holds are stated | survive | look inert to me; likely |
| turn-over on the side; on both; second cylinder unread; holder compared loosely | red | |

The first two of my rows are ready to take.

**5. MINOR, DEMONSTRATED, sure. The rounded-corner row is true but too narrow, and its cause can now be named.**
- Reproduced: 0 findings and 2 rows square, 14 findings and 1 row rounded.
- **A plain round hole anywhere in the plate does the same: 15 findings, 1 row.** So it is any flat face with an arc in its boundary, not a rounded corner. P1 is right, and the title should widen.
- Where it is lost: `glued_pair_overlap` refuses the pair in both orders, `ChartRegionError::NonPlanarTrim` ("Harmonic trig channels are not exact-structural zeros"). By reading, `opposed_area` (`topo/src/census.rs:9742`) then answers `Meeting` or `Unread`, and a rest is recorded on the region door's area alone.

**6. NOTE, by inspection, sure.** The doc of `a_drafted_wall_is_no_part_of_the_seat` (test file :301) claims "at no draft but by today's value, a finding". The row tries 0.05 only.

**7. NOTE, by inspection, sure.** That file's header (:8) says the base is stood by typed slides and spins "so no row proves by where the parts happen to stand". Several rows' bases are not turned. The PR body says so; the header does not.

**8. NOTE, by inspection, likely.** `mated::against` (`mated.rs:205`) returns the first pair of poses that proves. If that one then fails `settle`, no later pair is tried. It errs loud.

## Claims
1. **Held.** Derived by hand: `n·u = 0`, both leans and the offset fix a plane under a slide. For a pivot, a sine of zero, the lean and the offset do. The sweeps agree.
2. **Held for what I ran**: nested copies, mirrors, gathered bodies, two copies of one body. Family members, picks and two instances of one part: by reading only.
3. **Held.** Flips on either side, on neither, and inside cuts were in the sweep; pivots under both senses.
4. **FELL** (finding 2). Without mates by a role I found no panic: 81 random documents of flag or pivot chains.
5. **Held for the spelling itself**: a selection names a body variable, which has one value. What fell is `spelled` answering for a read through a role (finding 1).
6. **Held apart from finding 1.** 145 random documents (flags cut and read, quarter, typed and variable corners, typed corners, pivots, washers), 268 proven rows, each checked at up to 3 other settings of *every* number: 1170 checks, 0 false. With the fix and altered bodies (mirror, draft typed 0 or 0.05, chamfer, gathered pair): 14 documents, 32 proven rows, 0 false. **The random role mates did not hit findings 1 or 2; those came from reading.** 17 of 41 flag documents with role mates were refused by my builder.
7. **Held** on the PR's rows; the sweep mixes the same corner kinds with no false proof.
8. **The choice is right.** The second rung asks for the construction's own code with variables as symbols, and that is what is read. The clause's sentence was agreed by Ev on PR 10787. The DESIGN diff re-wraps it and replaces the *Not yet*, so no ratified decision changes.
9. **Held.** All 34 corpus documents give the same rows, proofs and finding counts on head and base. The corpus holds no flag or pivot definitions, so I also ran 16 of the sweep's documents on both: head proves as many or more in each.
10. **Partly fell** (finding 4).
11. **Rounded corner**: true, P1 right, too narrow (finding 5). **Union row**: P1 fair, not re-measured. **Part cut** and **split by `flag.plane`**: read, not run; P2 and P3 look right.

## Style
Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Most important first.
- **Q4/Q2, `stated.rs:340-355`, sure.** The invariant behind an `unreachable!` lives in prose and went false in this PR. Nothing in the types stops a union of keys of two kinds; `state` could refuse it, and would have caught finding 1 at once.
- **Q7, `stated.rs` `mated`, likely.** One loop does two jobs: stating roles, and joining poses written alike, the second only on the pass where `role` is `None`. The name `role` there means the loop's role and not the read's, which is how the bug hides.
- **Q7, `stated.rs:127`, sure.** `reverses` builds a fake `RoleRead` of `VarId::WORLD` to ask a question about a role alone. The rule belongs on `PoseRole`.
- **Q1, likely.** `PoseAt`, `Held`, `Written`, `Beside` and `Mated` are five small structs for "a pose, and where it is held". `PoseAt` and `Held` differ by one field each way.
- **Q3, sure.** Finding 4: the pivot half is the thin one.
- **Q2, unsure.** `mated.rs:212` checks `across` of both walls where one suffices. Harmless; a word on it would help.
- **Q7, sure.** `flag_and_pivot_mates.rs` was made `pub(crate)` wholesale, its `#[test]` functions included.
- **Q5, sure.** Unwrapped comment lines in the new test file (:242, :437).
- Good: `Reading` replaces a bare `(bool, Option&lt;Heading&gt;)` pair and a duplicated match; `identically_zero` and `longest` each gave a repeated step one home.

## Ratings
- **Idiom and structure: 4.** `mated.rs` is small and derived; the cross-kind join in `stated.rs` is the blemish.
- **Test quality: 3.** Good scenes through the doors, but at least two one-line faults that make false proofs pass.
- **Honesty of docs and comments: 4.** The limits are stated unusually plainly; three sentences are untrue (findings 3, 6, 7).

## Deviations from the row
- Reported: the bolt judged in a union and not at rest; corners on the mated edge and instanced parts under an operator left, filed; a flag on a split's edge over budget. Each has a row.
- Not reported: the "written alike" join is more than the row asked for. The PR's tracker note names it, but the body mentions it only among the faults. It is where both MAJORs are.

## Not checked
The full editor-core suite, clippy and the gate scripts; the viewer, Python, demos and wasm; interval and dual lanes; revolved bolts in the sweep; families, picks and instanced parts at other values. The sweeps ran at the default tolerance only.

