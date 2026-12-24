(ONEROUND orchestrator) You are the REVIEWER of the unit `a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation` in `evgunter/cad`: every product of frames and every turn takes one step to the rotation nearest it, every frame made from an axis and a reference has each column divided by its length, and nothing measures how far a frame stands from a rotation. A FULL review. Review the FROZEN head `1e9eded12e52a4a8c46d537483f676a704d604ec` (on `oneround/motion-step`) and nothing later. If `git rev-parse HEAD` says otherwise, check that sha out and say so.

There is no PR yet: the unit is stacked on PR 9031, which is reviewed and waits to merge. **Diff against `ca18c0256e`**, the head it branched from. What PR 9031 itself changes is reviewed and not yours.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/reviewer-style-lane.md`. The second is binding.
- The item, `work/oneround/a-rigid-motion-is-made-by-a-construction-and-a-product-steps-to-its-nearest-rotation.md`, as it stands on `origin/main` and on the branch. The doors from twelve numbers (`check_rigid`'s callers) are the next unit's and out of scope.
- `crates/geom-core/README.md` on `origin/main`: "A stored frame" (ratified, PR 9007), "A stored direction", and "Float rounding".
- `crates/geom-core/src/linalg/rigid_motion.rs` down to its first test module, `linalg/reflection.rs`, and `Real::nearest_rotation` and `Real::nearest_unit` with every implementation of the two.
- `crates/topo/src/transform.rs`'s `map_frame` and its callers.

CLAIMS TO FALSIFY. Each is the implementer's belief, not a finding.

C1. NO FRAME IS STORED BY ANOTHER DOOR. The axes' type has private fields, so every stored frame comes from one of its doors: stepped, squared, a relabelling of a held frame's own numbers, a written world frame, an enclosure, or poison. Find a production path that stores computed columns raw, or takes a step or a squaring twice. A door that claims "no arithmetic is taken on them" is checked for arithmetic.

C2. ONE STEP IS ENOUGH. The columns that reach the step are a rotation to their own rounding, so it leaves its own rounding alone: at most 4 units of roundoff off the nearest rotation at any depth of product. Which input is worst: a product of two frames each at the bound, a turn about an axis that is not quite unit, the two least-turn forms near their switch and near opposed directions, `check_rigid`'s widest admitted map, a reflection? Measure in more than `f64`.

C3. THE EXACT ARM. A product with a factor whose nine entries are each exactly 0 or ±1 is stored as computed, bit for bit, and no other product is. Is the arm ever taken where the product did round, or missed where it did not? It reads a dual's and a formal scalar's value alone: what of a turn whose value is a permutation and whose derivative is not zero?

C4. THE DERIVATIVE AND THE FORM are the plain columns' own, since the step is the identity on a rotation. Is that so for every matrix that a caller passes? Name each caller and say why its columns are a rotation over the reals: check the derivative against a closed form or a difference quotient, and the form by evaluating it. `nearest_unit` is owed the same.

C5. AT `Interval` the columns are stored as the construction made them, and enclose the rotation at every value in the box. Sample members of the enclosures for a product, a spin, a squaring about a held axis and a reflection. Does any arm now drop an axis that enclosed less, or keep one that no longer encloses?

C6. A HELD AXIS NO LONGER KEEPS ITS BITS. A direction that a caller holds beside the frame it minted about it is now the frame's to a rounding only. The lane traced every exact comparison of frame content. Repeat that search with a pattern of your own, over geom-brep, topo, sweep, mesh, editor-core and step-import: which reader compares bits, or decides at a band thinner than the rounding, and what does it then answer? Two carriers that were one before a move and are read apart after it are a MAJOR.

C7. A MIRROR, A SCALE OR A SHEAR CANNOT BE SPELLED through the image doors: `reflected_by` takes a `Reflection` and no affine map. Try. Is each image right-handed, with the axis reversed that each kind of carrier needs?

C8. WHAT MOVES. The lane ran the workspace's fast set on both heads at 1e-9 and found no verdict that moves, and found the failures at 1e-6 and at the least ε (`.config/least-eps`) the same on both, over fewer crates on the base. In eleven meshed bodies no vertex moves by a bit, and in five another diagonal is taken on 4 to 11 triangles. Look for a body that builds on one head and not on the other: turned, mirrored and moved many times, then united, cut, offset or filleted, at the three ε.

C9. THE TESTS. Several rows were restated: a brick moved 40 and 160 times, a quarter-turned ellipse's seam, mesh digests, the frames a recognizer and a snap mint. For each, does it still fail for the defect that it was written for, and is what it now claims a contract? Plant at least four mutants of your own: the step left out of one door, the exact arm widened, one column's correction dropped, a squared column left raw.

C10. THE SENTENCES NOBODY CHANGED. Sweep code and pages for prose that still says a frame's bits are kept within a rounding, that a defect is measured, or that an axis is truer than another.

METHOD.
- Use your own target dir outside the worktree, and confirm a `Compiling <crate>` line before trusting a run. For base against head use a second worktree of `ca18c0256e` with its OWN target dir.
- One build at a time. Launch anything that can outlive 600 s detached (`setsid`) and poll it in the foreground. Never end your turn with work running.
- Run geom-core's and geom's fast sets at the default ε, and the unit's own rows at 1e-6 and at the least ε. **`CAD_TOLERANCE_EPS=1e-12` is refused on this branch, and a refused value runs at the default without saying so**: use `.config/least-eps`'s. The slow sets are the lane's to run. Dispatch nothing.
- Build bodies, plant mutants and run things. Mark a claim you only read as read. Rows worth keeping go in your report as code the fix pass can lift.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not read any branch under `analysis/`. Do not push to the unit's branches.

THE REPORT. Write `review/motion-step/report.md` on a branch of your own, cut from the frozen head and named `oneround/review-motion-step-<8 hex digits you draw from /dev/urandom>`. Commit with NO Co-Authored-By trailer and no model or tool name in the message. Push it ONCE, when it is final. The report names no model. It holds:
- A VERDICT on the ladder APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT.
- Findings as MAJOR / MINOR / NOTE, numbered: the file and the item's name, two to five sentences, and a confidence. For every MAJOR say whether it is DEMONSTRATED (a red probe, a mutant, a compile-fail pin, a red CI row, a measured wrong value: give the command and the output) or BY-INSPECTION. No fixes need proposing.
- Per claim: falsified, stands (executed), or stands (read only), in one or two lines.
- Spec deviations: reported in the item or the claims above, or SILENT.
- A `## Style` section per the style lane's page. A long tail is expected.
- The rubric, each rated 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty.
- What you executed, with counts, and what you only read.

Then send me (the session that created yours) at most 50 lines: the branch, the sha, the verdict, the MAJORs in one line each, and the counts. Then stop and wait; a read of the fix pass may follow.
