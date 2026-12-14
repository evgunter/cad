You are a reviewer doing a confirming re-review of evgunter/cad PR 8994 (branch band/line-contact-site, frozen head cc4635bb4cc51de9925563b0c799958f45adc7ce). Repo checkout: /home/user/cad. Do not push to band/line-contact-site, do not comment on GitHub, and do not merge.

Read first: docs/prompts/reviewer-style-lane.md (your discipline), the PR body (gh api repos/evgunter/cad/pulls/8994 --jq .body), and ~/.local/share/cad-work/band-8994-rereview/union.md. That file is the adjudicated union of the first review round, and the fix pass ran off it.

Task: the fix pass went from round-1 head d9d5a7e59f to cc4635bb4c. The PR body's "Review fix pass (2026-12-14)" section claims an outcome for each union item. Confirm or refute each claim. Most weight goes to:
- MAJOR A (now: the support's fate names every live piece, source faces wholly in the annulus are Removed, and a two-rods-one-plate pin covers both orders).
- MAJOR B (now: the foot search crosses same-surface seams, the annulus is a flood fill, and the pin a_seam_inside_the_crescent_changes_nothing covers it). Probe for new failure modes the flood fill could add: a flood that leaks past the crescent, opposite-sense faces on the same surface, a seam on the line itself, or a support whose stored surface spans faces that are not adjacent.
- MINOR 1 (loop_turn now samples curves; 2·area/length; new CONTACT_CAP_RING_RECOURSE).
Also check that nothing in the fix-pass delta (it includes a merge of origin/main) breaks the round-1 ruling: one Link per crescent, doors take Meet via Into<Meet>, the payload is topo::Contact.

Work inside the discipline:
- Make your own worktree off cc4635bb4c on a new local branch named band/line-contact-rereview-<6 random hex>. Re-run the round-1 probes (on the two branches named in union.md) against the new head where they still apply, and add probes of your own.
- Use a private CARGO_TARGET_DIR and private scratch under a new directory `mktemp -d ~/.local/share/cad-work/band-8994-rr-XXXX`, never the session scratchpad.
- Wrap every cargo invocation in local-scripts/with-build-slot.sh. Run long jobs with setsid and poll them in the foreground. Never kill processes by pattern; stop only processes you started, by pid. Do not arm monitors.
- You may commit probes to your local branch. Commits carry no Co-Authored-By trailer. Push that branch only (git push -u origin <your branch>).
- Known main red, not this PR's: three sweep rows fail at eps 1e-12 (a_cylinder_split_just_off_its_rim_vertex::at_1e_12..., a_rigid_turn_keeps_a_slivers_volume::..., section_end_poses::a_section_ends_own_rounding_is_a_kernel_limitation). They are filed in work/green/.

Report (your final message; name no model):
- verdict: MERGEABLE / MERGEABLE-WITH-NITS / NOT-MERGEABLE;
- per union item: CONFIRMED-FIXED, PARTLY or NOT-FIXED, each tagged DEMONSTRATED / BY-INSPECTION / likely, with file:line;
- new findings: MAJOR / MINOR / NOTE / style, same tags;
- your probe branch and its head sha, and what you executed.