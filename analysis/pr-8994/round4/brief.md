You are a reviewer doing a focused confirming re-review of evgunter/cad PR 8994 (branch band/line-contact-site, frozen head e7e480d64c7a166748b4b97977ce25d19b1e523c). Repo checkout: /home/user/cad. Do not push to band/line-contact-site, do not comment on GitHub, and do not merge.

Read first: docs/prompts/reviewer-style-lane.md (your discipline) and the PR body's "Review fix pass 4" section (gh api repos/evgunter/cad/pulls/8994 --jq .body).

The scope is the fix-pass-4 delta 9bd3450a7d..e7e480d64c (it includes a merge of main; review only what is the PR's own). Most weight goes to the MAJOR it claims fixed. Before, the contact cap fuse called kfmrh with whichever cap came first in cell order, and kfmrh requires the dying face to be ring-free. So a ring on that cap gave a defect-class Op{FaceHasRings}, decided by union operand order or by an unrelated hole. The new `fuse(keep, die)` helper does three things:
- it bridges each of die's rings to its outer loop with mekr, then calls kfmrh, then kemr's the bridges;
- it chooses keep structurally (the cap whose touch vertex lies on one of its rings);
- it serves both kfmrh sites.
Probe:
- the round-3 repros on band/line-contact-rereview3-9d2d7d (rr3_probes.rs, p10) and band/line-contact-rereview3-4463ec (rr3_probes.rs);
- layouts the new pin file a_line_contact_fuses_its_caps_whatever_rings_they_hold.rs does not cover: several rings on the dying cap; rings on both caps; a ring near the touch; a bridge chord that would cross another ring or the touch; a cap that is the same face as another contact's cap; a non-planar or multi-loop die face;
- the topology and lineage the fuse leaves behind: ring placement, face keys, record fates, and whether the kemr leaves any sliver edge or self-touching loop.
Also check that the Held recourse text, the new filed rows and the style items match their claims, and that nothing else regressed (the 36 slow contact rows plus the new pin file).

Work inside the discipline:
- Make your own worktree off e7e480d64c on a new local branch named band/line-contact-rereview4-<6 random hex>.
- Use a private CARGO_TARGET_DIR and scratch under `mktemp -d ~/.local/share/cad-work/band-8994-rr4-XXXX`.
- Wrap every cargo invocation in local-scripts/with-build-slot.sh. Run long jobs with setsid and poll them in the foreground. Never kill processes by pattern; stop only processes you started, by pid. Do not arm monitors.
- Commits on your branch carry no Co-Authored-By trailer. Push that branch only.
- Known main red, not this PR's: three sweep rows at eps 1e-12, filed in work/green/.

Report (your final message; name no model):
- verdict: MERGEABLE / MERGEABLE-WITH-NITS / NOT-MERGEABLE;
- per claimed item: CONFIRMED / PARTLY / NOT, each tagged DEMONSTRATED / BY-INSPECTION / likely, with file:line;
- new findings: MAJOR / MINOR / NOTE / style;
- your probe branch and its head sha, and what you executed.