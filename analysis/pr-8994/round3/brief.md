You are a reviewer doing a confirming re-review of evgunter/cad PR 8994 (branch band/line-contact-site, frozen head 9bd3450a7daaefab4bdb0661e0a52a385c8dc116). Repo checkout: /home/user/cad. Do not push to band/line-contact-site, do not comment on GitHub, and do not merge.

Read first: docs/prompts/reviewer-style-lane.md (your discipline), the PR body (gh api repos/evgunter/cad/pulls/8994 --jq .body), and ~/.local/share/cad-work/band-8994-rereview2/union.md. That file is the adjudicated union of the previous review round, and fix pass 3 ran off it.

Task: confirm or refute each claim in the PR body's "Review fix pass 3" section. Most weight goes to:
- MAJOR A. The claim: another contact's record on a merged seam edge is carried onto the merged face through Fate::Substituted (BlendNaming::contact_substitutions), and refused typed as ContactUnbuilt::Held where the census cannot read it. Probe further mutual-touch layouts. Check whether a substituted record is truly a meeting the result still has. Check whether the Held refusal hides a buildable case.
- MAJOR B. The claim: reaches_line and its fallback are gone; the rim also splits at the touch; a trimline's side is read off the cap's cycle; an arc's side is the run holding a touch vertex; the annulus is seeded from the touch vertices. Probe for new failure modes, e.g. two touches on one cap, a touch on a seam, or crescents whose feet share a face.
- MINOR 2. The claim: a seam at a foot refuses typed as ContactUnbuilt::Foot. Check whether 1e-9 refuses and 1e-7 builds, and whether anything between is wrong.
Also re-run the earlier probes where they still apply (they are lifted into the PR as ordinary tests; the probe branches are named in union.md). Check that the round-1 ruling still holds: one Link per crescent, doors take Meet via Into<Meet>, the payload is topo::Contact.

Work inside the discipline:
- Make your own worktree off 9bd3450a7d on a new local branch named band/line-contact-rereview3-<6 random hex>.
- Use a private CARGO_TARGET_DIR and scratch under `mktemp -d ~/.local/share/cad-work/band-8994-rr3-XXXX`, never the session scratchpad.
- Wrap every cargo invocation in local-scripts/with-build-slot.sh. Run long jobs with setsid and poll them in the foreground. Never kill processes by pattern; stop only processes you started, by pid. Do not arm monitors.
- Commits on your branch carry no Co-Authored-By trailer. Push that branch only.
- Known main red, not this PR's: three sweep rows at eps 1e-12 (a_cylinder_split_just_off_its_rim_vertex::at_1e_12..., a_rigid_turn_keeps_a_slivers_volume::..., section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation), filed in work/green/.

Report (your final message; name no model):
- verdict: MERGEABLE / MERGEABLE-WITH-NITS / NOT-MERGEABLE;
- per union item: CONFIRMED-FIXED, PARTLY or NOT-FIXED, each tagged DEMONSTRATED / BY-INSPECTION / likely, with file:line;
- new findings: MAJOR / MINOR / NOTE / style, same tags;
- your probe branch and its head sha, and what you executed.