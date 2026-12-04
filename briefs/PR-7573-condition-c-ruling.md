# PR 7573: condition (c) on the merged tree, ruled

Your report of 23:24Z (head `0ac014e78f`): `mesh` +0.01%, `sweep`'s meshing modules +4.96%, of which `spheres_crossing_off_every_edge` is +413,416 triangles and everything else +0.026%; 0 outcome flips; 6 rows move, all bodies with two faces within δ.

## The ruling

**Condition (c) reads as met, on what it was set to hold, provided the two facts below come out as you describe them. Carry on; do not change the trigger.**

- **On its letter it is not met on `sweep`**, and the PR body says so in those words: "under about 1%" was the condition and +4.96% is the measurement. Do not fold the module out of the headline number; give both.
- **What the condition was set to hold**: that the trigger reaches its own class and nothing else, at a price the suites do not notice. H1 failed it at +4.1% of `mesh` because it moved planes it had no reason to move, with eleven red rows and a new refusal. Here nothing flips, nothing goes red, six rows move and each is two faces within δ. The excess is three rows of one module whose faces are 10⁴ triangles before the trigger touches them.
- The trigger tripling a face it fires on is its design (every inside side split), and fix-list item 12 already has you say it is large locally. A cheaper trigger is not this PR.

## Two facts I need in the report (neither holds your push)

1. **Does the trigger do its job on those rows?** For the moved faces of the three lens rows (`a_circle_beside_a_pole_builds_though_the_mesher_refuses_it`, `a_trimmed_face_cut_beside_its_pole_builds`, `a_ball_near_tangency…`), the slanted bores and the snowman caps: the cell's volume with the trigger off, with it on, and the closed form. If the trigger-off mesh is flat, zero or negative there, the triangles buy the class's cure. **If the trigger-off mesh already has a positive volume near the body's, say so plainly**: that is triangles for nothing, and I want it named rather than argued.
2. **Why is a lens face of a 0.001 ball 15,998 triangles at δ 5e-3 before the trigger?** How many chord points the shared circle carries, what sized them (δ, the sphere's chart beside the pole, something else), how many a circle of that radius needs at that δ, and whether `origin/main` 080fefddfe alone lays the same count. If it is main's and no row holds it, file it (`python3 scripts/work.py new … --kind issue --program tesslane`, P2, with the three rows and both counts): the trigger's price on these rows is that density times three, and it is cured there, not in the trigger. Look first at `work/tesslane/a-tilted-circle-near-a-sphere-pole-refuses-at-the-sphere-arm.md` and `a-trimmed-sphere-face-holding-a-pole-inside-it-refuses.md`, which may already hold it.

## In the PR body

One section, "What the pair trigger costs": `mesh`, `sweep`, `sweep` less the one module, the six rows with their counts, how it is counted (your per-call digests, the cap alike on both sides), and one sentence that the orchestrator read the condition on its purpose where its letter was exceeded on `sweep`, with the two facts above as the grounds. The earlier "+0.002% over `sweep`" is said to be the pre-merge tree's.

Then as before: `sweep`'s moved list against `origin/main`, the rest of the pre-push list on the tree you push, one push, the report. The loft row's close is in `briefs/PR-7573-loft-row-close.md` if you have not read it.
