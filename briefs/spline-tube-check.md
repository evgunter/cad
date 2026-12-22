(ONEROUND orchestrator) You are the IMPLEMENTER of ONEROUND's spline tube check. Repo `evgunter/cad`. Branch `oneround/spline-tube-check` from `origin/oneround/ev-definite-sign` (PR 7948's branch, with PR 9594 merged into it); push interim work to `oneround/spline-tube-check-wip` and the finished branch once. Open one PR into `oneround/ev-definite-sign` when done.

READ FIRST, in full:
- `CLAUDE.md`, and `docs/prompts/implementer-discipline.md` (binding).
- `work/README.md`.
- `crates/geom-core/README.md`, "Float rounding", above all "Re-posing, never charging", the lever bullet, and the three claims over an extent. The clause approved in PR 9594 is what this unit is read against: an arm read as where geometry stands is a claim over the extent it is used over; an arm that only lets a formula divide is a licence.
- The item `work/oneround/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md` (on `origin/oneround/orchestrator`), above all its section "Recast by the design fork". The older half names sites at lines that have moved, and a remedy that is NOT dispatched.
- `work/oneround/a-spline-samples-budget-is-a-length-across-the-edge.md` and `work/oneround/the-offset-doors-pose-words-claim-more-than-their-arms-prove.md`, for what is out of scope.

THE QUESTION. An edge stored as `Intersection` says that its two surfaces cross transversally along the whole span, against `TangentIntersection`. That is a claim about every point. Samples prove it at the samples. Only a bound over the span's cover, the lane's uniqueness tube, proves it between them. For each lane that certifies such an edge, what does the claim rest on?

STEP 1, the audit. Send it to me before you build anything.
- List every lane in geom-brep that mints a certified `Intersection`, analytic lanes included. Find them from the constructors, not from this list: `certify.rs` (the closed-form and residual lanes; the residual × NURBS lane), `edge_nurbs.rs`, `ssi::certify::certify_branch` (`Limbs::Tube` and its other limbs). `tube_separated` is `TangentIntersection`'s, as its docs read at the time of writing: say what the `Intersection` counterpart is, or that there is none.
- For each lane, name: what proves transversality between samples (a tube, a closed form that decides the whole span, or nothing), with file and line; what extent that proof covers against the edge's whole span, seam and ends included; and who acts on whole-span transversality downstream.
- For a lane that rests on samples alone, build the witness: a pair of surfaces and a span whose transversality dips into or through the band between two samples, and what the kernel answers for it today. If you cannot make one, say what prevents it, and whether that is a proof or a failure to find one.
- Run nothing in the audit that could pass vacuously: for each lane said to rest on its tube, disable the tube and show a row that goes red. A lane where nothing goes red has an unpinned tube, which is a finding.

STEP 2, after I answer.
- Pin each sound lane: one row whose samples all read transversal and whose tube refuses, which goes red with the tube disabled.
- A lane found resting on samples alone is a defect of its own. File it on `work/oneround/` with its witness and a priority argued from who acts on the answer. Fix it here only if I say so.
- Where a doc or a name says that the samples prove the span, correct it.

OUT OF SCOPE: the length of a sample's budget; `boundary_section`'s root graze; `contact_verify` (sound from above). Change no lever.

STANDING RULES OF THIS TRACK.
- Nothing at `f64` holds, combines or decides a rounding bound (Ev, PR 8299). No door is added to `geom_core::running`.
- A fix that would newly refuse a class of bodies comes to me before you push it, with the smallest body that shows it.
- Where a ratified sentence cannot be turned into an instruction, stop and tell me; do not choose.
- GitHub is `gh api` REST only (no `gh pr`, no GraphQL). Do not comment on GitHub.

RUNS for step 2: your rows at ε default, 1e-6 and 1e-12 and at `Interval`; geom-brep's whole suite with its slow set (`--ignore-default-filter`), and the slow set of any crate that reads a function you changed; clippy `--workspace --all-targets --all-features -D warnings`, fmt, `scripts/run-gates.sh`, `check-python-lint`, and `python3 scripts/work.py lint`. Close the item in the PR (`python3 scripts/work.py set spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter status=closed closed=<date>`), merging `origin/oneround/orchestrator`'s copy of it first if the branch's is older.

REPORT to me (the session that created yours), at most 60 lines each time. The PR then gets one full review. Commits end with the attribution lines your session was given; the PR body names no model.
