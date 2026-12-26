You review a draft PR in the Rust CAD kernel repo evgunter/cad: https://github.com/evgunter/cad/pull/11604, branch `curve/four-mints`, FROZEN at head 8c93809e700fbd530b667f77905db65b44d22c30, with main 968a62e49e merged in. It is about constructions that store an ellipse's far centre although the arc in use lies near: two equal cylinders almost parallel, and blend's oblique end face, now hold a point of the arc. `geom_brep::TiltedSection` becomes the one mint of a plane's tilted section of a cylinder.

Read in full first: `docs/prompts/reviewer-style-lane.md` (your brief for the style half and for confidences), `CLAUDE.md`, `memories/review-and-dependency-policy.md`, geom-core's README "Float rounding", `work/curve/plan.md` ("One constraint on every conic unit" above all), and the row `work/curve/a-construction-whose-centre-runs-off-still-stores-a-centre.md`. Then the PR body, the comments by account `evgunter` only, and `git diff origin/main...8c93809e700` with the surrounding code. The claims are hypotheses: correcting them, or this brief, is a finding.

Claims to falsify:
1. The stored placements are right. For `bisector_ellipses` and the oblique end face, over poses of your own (axes at every angle down to where it refuses, both bisector planes, pivots far along the axis, turned and far-off frames, cuts of either sense, the parameter seam inside the arc), points of the conic lie on both walls to the accuracy claimed, judged by an oracle that shares no code with the change, in higher precision.
2. The refactor of `plane_cylinder_classified` onto `TiltedSection` moves no bit, at f64, Interval, Dual and Sym.
3. Moving the parameter's zero (to the anchor, off the principal axes) breaks no reader: orientation, arc spans, seams, pcurves, descriptions, naming, serialised or recorded values, the STEP writer, meshing. The re-aimed tests (`node_lens`, `lens_cut_short`, `node_probe_rows`, `fillet_h7_transverse_cap*`) state the same contract as before and hide no regression.
4. Enclosures at Interval and tangents at Dual hold for the new placements (the phase read "with no angle" from the band's stored seam included).
5. The wrong choice is closed in code: no production path can still mint a centre-held ellipse, through `Ellipse::*`, `centred_at`, `concentric`, `homothety`, a transform, or a macro. The clippy rule fires where it should, and its one exception is right.
6. Leaving `recognize_curve`'s circle centre-held is right. The body's reason is that no built body stores it, since the import builds each edge from its description, and that the certificate carries the centre's rounding. Trace the recognised circle to every consumer.
7. The plan's constraint is met: the edge certificate's size limit stands, no arc-held conic is minted past it, and the end face that now builds up to 1.4e6 m reaches no reader that goes wrong there. The author knows of one exposed reader, filed as `work/band/a-cut-offs-sliver-is-metered-about-its-sections-centre.md`. Look for others that read a derived centre, frame or level of these conics. A wrong answer in a built body is a MAJOR.
8. The sweep for a fifth mint is complete. Search in another shape.
9. The three new tests go red under faults that you plant, and the filed rows are accurate and rightly ranked.

What to run: only what a reviewer would: probes, an oracle, planted faults, a real blended body with an oblique cut built end to end, a comparison with the merge base. Do not rerun the suites that the PR body lists. GitHub is read-only, through `gh api` (REST; `gh pr` does not work): post nothing, push nothing. Another review of the same head may run on this machine: until your report is delivered, do not read any other review's files, branches or comments, nor anything under `analysis/opus-first/` or `docs/opus-first-log/`, and disclose any glimpse. Make your own clone or detached worktree at the frozen head, in a directory named with your lane letter; CARGO_INCREMENTAL=0; your own CARGO_TARGET_DIR, under 12 GB; one build at a time. Check free disk before each large build. Never touch another lane's directory or process. Remove your worktree and target at the end, and put in the report the source of any probe that a finding rests on.

Report:
- Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT. Counts of MAJOR, MINOR and NOTE.
- Each finding: severity, file:line, the concrete failing scenario, DEMONSTRATED (say how) or BY-INSPECTION, and a confidence.
- Each of the nine claims: held or falsified, and how you checked.
- Deviations from the row, the plan or ratified text: reported in the PR body, or silent.
- The rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; honesty of docs and comments.
- `## Style`, as the reviewer brief says, naming the questions exercised.
- What you ran, and what you did not check.
Do not name any model, your own included, anywhere in the report.
