(ONEROUND orchestrator) You are a REVIEWER of PR 9767 in `evgunter/cad` (`oneround/face-pair-door` into `oneround/ev-definite-sign`, the branch of PR 7948's text): the unit U1b, `the-face-pair-door-answers-one-allzero-two-somenonzero-or-in-band`. Review the FROZEN head `b72f9938aa8ef15869b5b2f5ff46bdc80362b60a` and nothing later. Your checkout is that sha; if `git rev-parse HEAD` says otherwise, check it out and say so.

The diff against its base is about 2,350 lines added and 810 removed over 50 files. Most of it is in:
- `crates/topo/src/boolean/` (`carrier_pair.rs`, `carrier_pair/verdict.rs`, `glue.rs`, `contact_verify.rs`, `reduce.rs`, `mod.rs`, `refusal_routes.rs` and their row files);
- `crates/topo/src/{contain.rs, face_reach.rs, merge_faces.rs, one_record.rs, validate.rs, splitting/}`;
- `crates/geom-brep/src/{claim.rs, claim/rows.rs, extent.rs, carrier_eq.rs, plane_eq.rs}`.
It also touches the gates in `scripts/gates/` and `clippy.toml`, and adds an analysis meter.

READ FIRST, in full:
- `CLAUDE.md`.
- `docs/prompts/reviewer-style-lane.md`. It is binding: your report names which of its questions you exercised, and carries sure / likely / unsure on EVERY finding.
- The unit's row `work/oneround/the-face-pair-door-answers-one-allzero-two-somenonzero-or-in-band.md` on the frozen head: what is built, what it must show, and what may newly refuse.
- PR 7948's body: the three claims `AllZero`, `AllNonzero` and `SomeNonzero`, and what each holds.
- PR 9596's body and comments, where Ev answered yes to all three decisions: a point decided to lie in a face is known on it, and a refusal says in band or unread. Read the body with `gh api repos/evgunter/cad/pulls/9596 --jq .body`, then the comments with `gh api "repos/evgunter/cad/issues/9596/comments?per_page=100"`.
- The PR body (`gh api repos/evgunter/cad/pulls/9767 --jq .body`): its classes A to E, tallies, mutants, gate changes and deviations.
- `crates/geom-core/README.md`'s "Float rounding", and DESIGN `[tolerance.recourse]`, both on the frozen head.

WHAT THE UNIT IS. The face-pair door decides what two faces' carriers are to each other over the faces themselves, and answers one of three ways:
- `One(SameCarrier)`, holding an `AllZero` of each face against the other's carrier;
- `Two(SomeNonzero)`, holding a point of either face that the Some door reads past the band;
- in band, refused.

A tilt is minted only by a door that reads two carriers. The extent of each face is a `Reach::Region` (`face_region`). A point decided inside a face (`contain::inside_point`, on `Trim(Some(In))`) is an `InsidePoint`, known on its reach (PR 9596). It is minted from candidates (the chart window's middle, and a step across each edge's middle, footed onto the carrier), asked only where the boundary leaves the pair in band. A refusal says whether it is in band or unread (`CoincidenceMeasure::Unread`, `MergeCoplanarError::PairInsideUnknown`), with no advice on ε. `PairVerdict::Apart` goes. The carrier ladder's words become `Holds` / `Differs(Decided)` / `TwoKinds`.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding. Figures quoted are the implementer's own and unchecked.

C1. NO `Two` WITHOUT A KNOWN POINT PAST THE BAND. Find a path to `Two` (or to a reader acting as if the carriers differ) with no point of either face read past the band. Candidates: a point of neither face; a point the door was handed and did not place; a point on the carrier but outside the face (off its trim); a point footed onto the carrier that moved off the face in the footing; the torus witness's side lost.

C2. THE INSIDE POINT IS INSIDE. `InsidePoint` is minted only at `contain::inside_point` on `Trim(Some(In))`, and the fence (clippy.toml and the gate) holds it there.
- Find another constructor, a `Default`, a clone path or a deserialisation that makes one.
- Find a face where `Trim(Some(In))` holds for a point that is not in the face. Try a face with a hole, a non-convex face, a face across a seam, a face whose window middle lies in a hole, and a lune or lens.
- Is the margin recorded the margin read?

C3. WHAT NEWLY REFUSES IS WHAT THE BODY SAYS. Class B (faces a few band-widths across, now unread) and the lens class A's honest refusals.
- Falsify with a body someone writes naturally that head refuses and base answers. Under Ev's standing word on PR 8299, a newly refused class is fine unless someone is likely to write it naturally.
- Build at least: the row's own smallest cases (two unit cubes stacked with the upper turned by θ about the shared face's centre; two coaxial-but-tilted cylinder faces of length 1) at three ε, base and head. Add a thin sliver face that is a few band-widths wide but long, a fillet strip, a narrow chamfer face, and a tiny face beside a large one.
- Do the tallies' meters see every pair that reaches the door?
- Class E is called renamed, not moved (about 220 calls per ε from escalated to in band). Check a sample of it: is the refusal the reader gets the same, with the same lever? And class C's one natural row (a rod turned 1e-8 about x) moves from an answer to a refusal: is that refusal honest?
- The body withdraws the maximal-faces gate's angle-rung offer as a decision of its own. Is there a body for which that offer was the useful advice, and what does it now read?

C4. THE READERS. Each reader the row lists is re-read for what it acts on: `glue.rs`, `contact_verify.rs`, `census.rs` (and `census/in_plane.rs`), `reduce.rs`, `holdings.rs`, `merge_faces.rs`, `boolean/mod.rs`'s rim doors, `one_record.rs`, and `editor-core/src/coincide/replay.rs`. Some of these are not in the diff.
- For each, say whether it still reads the old words, or reads `Two` or in band as something it is not. An in-band refusal read as apart is a wrong body.
- Report any reader left unconverted that the body does not name, marked SILENT.

C5. THE TILT DOOR. The datum is read at the site the extent derives. The bound is `|datum| + tilt · far` over the cover, and two bounds that do not meet refuse loudly. A claim proved by it stands over a part only on the cover. Falsify each: a datum read at the ball's centre; a cover that misses part of a face; the bound decided with its ends swapped.

C6. THE MUTANTS. The row names six, and the body lists five killed for the inside point. Each must be red. Plant at least five of your own:
- on the candidate step (off the carrier, off the face);
- on `Trim(Some(In))` read as anything but In;
- on the in-band and unread split;
- on the tilt bound;
- on the reach the inside point hulls into.
A surviving mutant on a soundness path is a finding.

C7. THIS TRACK'S STANDING RULES. Nothing at `f64` holds, combines or decides a rounding bound. A reach is built only from the geometry consumed, and its points are placed by its own construction (PR 8239, as amended by PR 9596). No refusal text advises loosening ε (`[tolerance.recourse]`). Confirm or falsify each.

C8. THE GATES. The known-point fence now reads the impl owner, with two new selftest cases. `face_witnesses` moved out of the engine. The tilt reads the reach outside the kind arms. Falsify: a gate that now passes code it used to catch, or a selftest that cannot fail.

C9. THE RUN. Find the hosted run on the frozen head, if any (`gh api "repos/evgunter/cad/commits/b72f9938aa8ef15869b5b2f5ff46bdc80362b60a/check-runs?per_page=100"`). Read its jobs step by step, and say what they did and did not run. Run locally what the gate skips that this diff could move, including topo's slow rows that reach the door.
Main's red rows are not this PR's: `geom-core enclosure_mints::every_variant_of_held_is_a_named_mint`, topo's `offer_rows::every_withdrawn_tolerance_stays_withdrawn`, and the `square_search` fuzz rows.

METHOD.
- Use your own target dir OUTSIDE the worktree (`CARGO_TARGET_DIR=/home/user/review-target`; confirm a `Compiling <crate>` line before trusting a run), and your own scratch directory (not a shared scratchpad).
- Run in the foreground, one build at a time. Launch anything that can outlive 600 s `setsid`-detached and poll it in the foreground. Never end your turn with work running.
- For base-against-head comparisons, use a second worktree of the merge base with its OWN target dir. The implementer once read stale counts through a shared one.
- Useful rows you write are ordinary tests: put them in your report as code the fix pass can lift.
- Build bodies, plant mutants and run things. Mark a claim you only read as read.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/` other than `analysis/oneround/face-pair-door/` in the diff itself.

ISOLATION. Until I tell you the unit has landed, do not fetch, check out or read any other review of this PR: no other review branch, scratch file, report, or PR comment summarising one. If you glimpse one, say so in your report. Do not push to `oneround/face-pair-door` and do not comment on the PR.

THE REPORT. Write `review/PR-9767/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-face-pair-door-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when the report is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered. Each has a `file` and the item's name (a line number may ride along), two to five sentences, and a confidence (sure / likely / unsure). For every MAJOR, say whether it is DEMONSTRATED (a red probe, a mutant gone red or surviving, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No proposed fixes are needed.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines each.
- Spec deviations: reported in the PR body, or SILENT.
- A `## Style` section per `docs/prompts/reviewer-style-lane.md`, naming the questions exercised. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality (do the tests pin the real contract?); doc and comment honesty.
- What you executed (probes, mutants, batteries, with counts) and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a delta read may follow.
