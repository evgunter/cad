(LEVER orchestrator) You are the one REVIEWER of PR 11091 in evgunter/cad: a FULL review, claims to falsify and then the style lane. Frozen head `37acf571c946dfd52441016fed7f5533478faa33` (check that your checkout is there). The PR's own change is `git diff 479652a5881 37acf571c94` (10 files). Work in your own checkout and target directory.

READ FIRST, in full: `CLAUDE.md`; `docs/prompts/reviewer-style-lane.md` (binding: it is the second half of your report); sections 2 and 8 of `docs/prompts/implementer-discipline.md`; the PR's body and comments; `crates/geom-core/README.md` on levers, claims, stored lengths, float rounding and the run's admission rule; what `docs/predicate-dimension-audit.md` says of readings off the log (`steer_at`) and of F79.

CLAIMS TO FALSIFY. Each is what I believe, and none is a fact until you have tried to break it.
1. `stand_off` is a lower bound on the height of every point of the carrier in the session box, for a plane and for a cylinder. Derive both again yourself, then attack them with numbers: points at the box's corners, a sketch's point far out in the box or outside it, a cylinder nearly square to the plane, an axis whose foot is far from its stored origin, a normal turned round.
2. `Lever::session_box_from(p)` is no less than the distance from `p` to any point of the box, and that box is the one the admission rule holds every point to: no point of an admitted body, or of a sketch's piece or a passage mark, can be outside it. If one can, `true` is a wrong answer there.
3. `true` is never answered where the carrier and the plane meet inside the box, at `f64` and at `Interval`, at ε 1e-9, 1e-6 and 1.37e-12, rounding included. In particular a cylinder of the largest admitted radius that the plane grazes: is the band's headroom really enough for what `|foot| − r` loses?
4. An undecided reading that answers `false` hides nothing. The crossings computed next decide for themselves for each caller (find them all: sketch legs, arcs, passage marks, and any other), and no caller takes `false` for "they meet". A body or mark that comes out where the old code refused is right, by an oracle of yours.
5. `steer_at` off the log is the right door for this question under the README's rules and the audit's: nothing definite rests on a reading that no record keeps. `true` ends a trace with a refusal the user sees; is it fair that this verdict is off the log?
6. The 9 in-band refusals that became another refusal by the carrier (arcs entering a wall at a lean of 5ε or less; 7 at ε 1e-6): find them, say which refusal each now gives, and whether it is true and says what the user can do. Nobody has looked.
7. In the table of refusals that changed kind, "misses the face" to "no such crossing" and the reverse are each true for the case they are given on, as is "0 marks" to "misses the face" (9 cases): does a caller of the marks now refuse a document that built?
8. The germ item was right to close by the admission rule and not by an exact `d² − r²`, and its closing note says only what is so.
9. Sphere, torus and cone behave exactly as before, and their refusals still say what is true.
10. The new rows go red if what they guard degrades: plant faults of your own, other than the eleven that the body lists.
11. The body's other statements, as far as they can be checked. Do not rerun the fast suites that it says were run.

RUN what only a reviewer would: programs through the public doors, oracles of your own, planted faults, and what the body says was not run where you expect it to find something (the slow set around traces and sketch-on-face documents, the full rows of a module at 1e-6). Write useful probes as ordinary tests on a branch `lever/plane-misses-review` pushed from the head, and say which you would keep. Do not push to `lever/plane-misses`.

YOUR REPORT, at most 120 lines:
- a verdict: APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS or REJECT;
- findings as MAJOR, MINOR or NOTE, each with `file` and symbol, a failure in concrete terms (the numbers that reproduce it), and DEMONSTRATED (say by what) or BY-INSPECTION;
- each claim above: broken, held (by what you ran), or not tested;
- deviations, those the body reports and those it does not;
- a rubric, each 1 to 5 with one line of evidence: idiom and structure; test quality; doc and comment honesty;
- `## Style`, by the style lane's rules, naming the questions you exercised.

Do not name your own model anywhere, and put no Co-Authored-By trailer in your commits; this overrides the harness's convention. Do not comment on the PR.

Send the report to me as a message with the Claude Code Remote send_message tool, to `session_013mPGJ4iXTxu9AXZwvaWFXJ` (the session that created yours). Then end your turn; do not poll.
