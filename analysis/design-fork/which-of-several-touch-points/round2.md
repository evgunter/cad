# Round 2: what was measured since, and what you are asked

Read the other two reports in this folder (`report-A.md`, `report-B.md`, `report-C.md`). Read-only job as before: no builds, no pushes, nothing on GitHub. The tree at `/root/.local/share/cad-work/orch` may move while you read: use `git show origin/main:<path>` there.

## Facts (measured on branches and on main, 2026-12-29)

1. **PR 12230 lands without its touching-edge rule.** It ends the refusal and leaves the names to N2 as it stood: the point is named by the run of the seams through it. So what your reports say of "named by the rod's edge" is not on main.
2. **The seams' names do tell the two points apart in some poses**, against the brief: at 0,0, for two drawn rods, the senses of the seams at the point differ (they read the loop direction of the faces). A mirrored rod: mirroring either rod or both across the plane between the points leaves the names as they are, and in the mirror image the two names stand on opposite points. The lane reads that as handed.
3. **With a block, drawn rods** (each wall two arcs): the names at the points are the same in every member order in 332 of 333 scenes. Over a whole turn in 10 degree steps, no turn of a rod moves a name to the other point, for circles of 100/260, 60/300, 50/130/180 and 90/180/90 degrees.
4. **The silent move is real.** At turns 0,90 and 90,0: the block cuts off one point, then is moved to cut off the other; the same untied name stands at each, no rod having moved. Main does the same in the orders that it builds. At the four other pairs of turns tried, no name crossed.
5. **Rods revolved whole (one wall each): it moves at every turn tried** (0,0; 0,45; 45,45; 30,70; three member orders).
6. **How often a tie narrows to one**, over the workspace's editor suite (4,836 tests): 1,107 writes of such a row, 168 different names, in at least 10 tests. Two tests look such a name up (both in `docm2_part`, three names). No lookup of a stored reference (`NameTable::denotes`) met one. **Limit:** a touch point that an n-ary intersect leaves alone is not in the count: its name is made afresh with one holder and was never written as one of several. So a rule that reads `Candidate::Of` on the row does not see the rods' case at all.
7. **The kernel** can read which of a member's own faces, from before any merge, hold a vertex of the finished intersect; it cannot inside a fold step.
8. **Provenance.** N4's sentence "moves the names with their roles" was agreed by Ev on PR 3523 with the words "i'm not sure if i'm visualizing the situation correctly … the behavior you suggest seems safe and principled". Rulings since: a selection that cannot hold says so (PR 10510); "What a name cites bare, its entity has alone" (PR 11176); and on PR 12215, today: whether another edge has a part of the thing is asked of what the name cites.

## The question for this round

You differ on two things:

- **Q1, what the name says**: the operand's own cell at the point (A with the side, C without), or a true tie with only the sense added (B).
- **Q2, a name that fits several places, one of which is left**: it stays a tie (A, B), or it resolves to the one that is left (C).

Say for each whether you hold, move or join another report, and why, answering the others' strongest argument against you by name (A, B, C). In particular:

- Q2 against fact 6's limit: how is the rule stated so that it covers a point that was alone from birth, in every member order, and what does it cost to know that? Is it the same rule as N2's "what a name cites bare, its entity has alone", asked of vertices?
- Q2 for a user: after cutting a cross-drilled rod in half, may they still select the one corner that is left? If it refuses, what do they do instead, in one step?
- Q1 against B's proof: is an arc of a circle that the author never drew something a name may cite? The walls of such a rod are named by those arcs today.
- Could the question to Ev be smaller than both? For instance Q2 alone, with Q1 left as main has it.

At most 70 lines, to `round2-<your letter>.md` in this folder. Close with: answer in one line, confidence, what moved, and the ratified sentence(s) as they would stand.
