You are the second reading of PR 11528 of evgunter/cad (branch shell/re-entrant-opening), a fresh reviewer. Two reviewers read the frozen head before you and both said NOT-MERGEABLE-AS-IS. The fix pass is done. You read whether it answers them, and you read the whole unit again, not the delta alone.

FROZEN HEAD: f46964102dd0270dc8e45a1dc3728eecdf1e1c1c. Take the merge base with origin/main yourself and name it. Do not review a later head.

Read first, in full: CLAUDE.md, docs/prompts/reviewer-style-lane.md, crates/geom-brep/README.md O4 (*Opened*), the PR's body and all its comments and threads, and the row work/shell/an-opening-beside-a-re-entrant-edge-refuses.md on the branch. Then the two earlier reports: REPORT.md (or the report file at the root) on origin/shell/review-11528-r1 (78d07812f3) and origin/shell/review-11528-r2 (006787e5f5), with their probes, which you may reuse.

What the unit does: main refuses to open a face of a body beside a wall that stands up from it, as the inner side of an L. With flat rims the rim is the opened face less the hollow, and the walls that rise beside it end in the hollow less the opened face. This PR builds both as plane regions, cut and spliced.

CLAIMS TO FALSIFY
1. No opening gives a wrong body in silence. Above all the shared finding of both reviews, rim faces that overlapped when a hole stood within a wall's thickness of a rising wall, or an arm's foot stood near an edge: that whole class is gone, and not only the bodies that showed it. Hunt for it with families of your own: several holes, holes that touch or nearly touch a moved wall, slots, an arm on an arm, tilted and curved risers, openings of several faces, wall thicknesses on both sides of each event.
2. Every volume is right against a computation that is not the kernel's.
3. Nothing that main opens refuses now, and no volume of those moved.
4. No name that main gives means another face now; `Rim`, `RimStrip` and `WallEnd` each mean what their docs say, and stay with their face when a dimension changes.
5. The new refusals (`OpeningTouched`, `OpeningFilled`, `NoCrossings`) are raised exactly where their words are true, and their advice works when followed.
6. An edge or carrier that is not read is refused by name: no panic, no silent pass. Read the call in check 9 that passes over one.
7. On a curved opened face and on a chart that wraps, holes land in the right face. The author is least sure here.
8. A body read back from STEP behaves as the one built here. Include at least one family through STEP.
9. Each of the two reports' findings is answered. List them by number: answered, argued down (and is the argument right?), or open.
10. The new rows go red when the thing they pin is broken. Try mutants of your own choice in outline.rs.

Run your probes at the default ε, 1e-6 and 1.37e-12 where they read geometry. Reds on main too are not this PR's: check before you report one.

RULES. Push only to shell/review-11528-r3, never to the unit's branch, and post nothing on GitHub. Do not open docs/opus-first-log/, docs/OPUS-FIRST-LOG.md or any analysis/ branch. Your report names no model, and your commits carry NO Co-Authored-By trailer. Severity: MAJOR blocks, MINOR should be fixed, NOTE need not. Mark each finding DEMONSTRATED or BY-INSPECTION, with your confidence. Verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT. Then the rubric (structure, tests, honesty of docs, 1 to 5, a line of evidence each), the ## Style section, and what you ran and did not. Put the time you started and ended in it, and your tokens. Commit it as REPORT.md on your branch and hand it over in full.
