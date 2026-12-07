# Lane: pi-seam-main-red — fix or honestly re-pin two pi_seam slow rows that are red on main

Read first: `CLAUDE.md`; `docs/prompts/implementer-discipline.md`; `briefs/common.md`. The row is `work/green/main-red-two-pi-seam-slow-rows-at-the-default-eps.md`. It was filed on `origin/heldrecords/rim-wrap`, not on main: copy it onto your branch.

**Why**: PR 8688 (rim-wrap) edits `crates/sweep/tests/pi_seam_and_kiss_through_the_boolean.rs`, so its gate runs that file's slow rows. Two of them fail identically on main:
- `a_rim_offset_inside_the_zero_band_answers_alike_in_both_member_orders` (:892): "k = 0.9, order 0: refuses". The union builds in order 0, where the row pins the wall root's escalation.
- `the_sphere_capped_tube_turned_within_a_hair_of_aligned` (:1530): it escalates on `Coincidence(SectorSide, Moot)` with margin −5e-9 at `curve_face_departure`.

The TANG rows that pinned them are closed. Find which merge turned each red (`git log` on main; bisect if cheap).

**Task**: for each row, either
- (a) green it with a fix, if the cause is a real defect that is small and in reach; or
- (b) re-pin it to what main does now, with the reason, under an OPEN row that owns the fix.

Rules for a re-pin:
- If the new behaviour is better (a build where the pin expected a refusal, at k = 0.9 order 0), assert the build and certify it, and check that order 1 agrees, or file the order asymmetry.
- If it is worse (a new escalation), use `pinned_red::row` citing an open row: file one if none exists, banded P1.
- Do not hide either behind a weaker assertion.

Check the 1e-6 listing in `main-red-eight-slow-rows-red-at-1e-6-on-main-c9cc651d9c` and keep it consistent.

Branch `heldrecords/pi-seam-main-red` off main. Do not touch rim-wrap's branch. Run the file's slow rows at default ε, 1e-6 and 1e-12 locally. Run `python3 scripts/work.py lint`.

Open a non-draft PR. Make the state-sync the last commit: close the row if both are settled, and append a line to log.md. Wait for gate ok green, then report the head to `session_01BJC3B4hMz7j6aCEF4MEnj2` by `mcp__claude-code-remote__send_message`, and stop. The review tier is the orchestrator's read (test-only), unless you change kernel code. If you change kernel code, say so and stop before opening the PR.

Foreground rule: never end your turn with background work running. No model names; no email or personal identifier anywhere.
