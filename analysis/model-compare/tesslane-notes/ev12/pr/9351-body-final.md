Builds the rule Ev approved on PR 9335: a face's rims and its lattice divide the turn about its axis once. This PR merges into that PR's branch, which carries the text and the code to main together.

## What it does

A face of revolution is meshed from chord points on its boundary and a grid of points inside, the *lattice*. A *rim* is a boundary edge that runs round the face's axis. Until now each rim's chord points and each lattice's columns were placed along the same angle by separate rules, and on a thin face they could disagree by enough to wind a triangle against the face (a *fold*), which no added point cures. A thin torus less a box refused to mesh at some positions of the cut.

Now the lattice faces joined through shared rims (a *run*) are divided once (`crates/mesh/src/division.rs`, laid by the chord pass):

- The run's count is the finest anything in it asks over a whole turn: each lattice, each rim's own curvature, and a face beside a rim that chords its boundary to a lattice it does not lay.
- Every rim takes the division's points inside its arc and its own ends. A rim's end is a line on every face of the run. Lines too close to keep apart are one line, standing at a rim's end where one of them is an end. A chain of lines each that close to the next is one line.
- Each face reads the run's lines in its own chart as its lattice's columns.
- Where the first attempt folds beside a rim's end because the boundary clearance left a node out on a division line, that division point is not laid and the rim's end serves (the *decline*), provided every rim piece left stays within the sizing's bound. The faces it moves are meshed a second time before any fold is read.
- A face the certificate reads over δ is read again (main's re-read, PR 9026). Its run is then laid again from one count more, every face and rim together, and a decline there must keep the rim's piece within its own count one chord finer.

The lattice-node removal that PR 8761 first carried is not built; Ev struck it on PR 9335.

## What moved

The implementer's figures, on the tree with main merged:

| | before | after |
|---|---|---|
| `mesh`'s ci set, 1,074 common meshings | | no outcome changed; 289,632 → 291,222 triangles (+0.55%); 120 digests moved |
| the 100 control runs (cut thin tori) | 28 mesh | 100 mesh |
| the five cells that fold under the division without the decline, and the worked case | 108 triangles each | 108 triangles each, two division points declined |

Re-pinned, with the cause: 14 `d9_mesh_goldens` digests (walls whose rims are now divided) and the cone's K-stream in `route_rows` (the chord pass now reads a walk-shaped face's apex to know it lays no lattice; the mesh's bytes are unchanged). Re-pinned, cause not traced: the cut frustum's thin-triangle count (165 → 166) and two points inserted on a wide-notch wall. A tracker row holds both.

## Review

Two independent reviews of one frozen head (`e59df31466`), each with claims to falsify. Both: approve with fixes, nothing major. Both built the old and the new tree and meshed their own bodies on each (270 and 687 meshings on the new tree): no refusal, panic or invalid mesh, and every body that folded before meshes now.

The fix pass took the union of their findings. The four that changed behaviour:

1. **Chained near-lines.** Lines a, b, c with a near b and b near c, but a not near c, came out as two lines, and a rim could keep two chord points closer than the merge distance. They are one line now.
2. **Declines judged together.** Each declined point was tested against its neighbours as laid, then all were applied at once. Now every rim piece a decline leaves is read with all declines applied, and where one passes the bound its declined points stand again.
3. **A decline names its count.** A declined point was recorded by index; at another count that index is another angle. It now carries its count and drops nothing at another.
4. **A declining face is always meshed again.** Fixes 2 and 3 opened a path where such a face kept its first answer; found and closed in the pass, with a test.

Also in the pass: a test that turns the torus and turns it over, so faces of one run read the division in charts with different origins and senses (before it, a broken chart map passed every test); one home for "is this edge a rim"; stale comments that still described per-edge counts; and a test for the half of the re-mesh selection that had none.

## Not in this PR

Each has a tracker row under `work/tesslane/`:

- A lattice face of another run, or a spline face, that holds a rim's edge does not get a say in the rim's count. The tolerance check still holds every triangle, so the cost is a correction round or a refusal.
- Bodies no test builds: a run both re-read and declining, a short two-rim loop held by a floor inside a run, runs of three or more faces, cone rims at two radii.
- The two untraced moves above.
- The two merge constants are picked inside measured brackets, not derived, and no test re-takes the measurement: it was made with the merge off, and the mesher has no switch for that.

## Checks

On the fix pass's head `f360d6043b`, hosted: lint, tests at three ε, the cost meter, the downstream crates and the merge check are green. The slow tests are 64 of 67; the three red rows are red on main with the same digests (`work/green/main-red-four-slow-mesh-rows-since-prs-9006-and-7272.md`). Two commits follow that head, and their runs were not waited for: `a635fb26f6` moves one test into the division's own tests and makes it assert that its bodies' faces join one run (test and doc only), and `eba1ef4bdc` is the tracker and the review's record (`docs/second-reviewer-log/rows/PR-9351.md`).

The rulings made on the way, with the alternative each time, are in `work/tesslane/log.md`, the entry "The one division of the turn is built and reviewed".

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
