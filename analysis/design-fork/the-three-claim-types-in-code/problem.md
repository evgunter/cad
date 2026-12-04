# The problem: what the three claim types are in code

You are a DESIGNER lane. Read `docs/prompts/designer.md` in the worktree in full before anything else; it is binding. Your report is your final message (two sections, `## For Ev` and `## For the orchestrator`, at most 150 lines in total). Write no file outside a scratch directory of your own, change nothing in the worktree, push nothing, and read nothing under `~/.local/share/cad-work/oneround-forks/` except the two files this statement names. Do not use any session or messaging tool.

**Where to read.** The worktree `~/.local/share/cad-work/oneround-dsscope` (detached at `origin/oneround/ev-definite-sign`, `f57f3e0907`): the code of `oneround/ev-sector-bound` (level with main as of today) with the approved text on top. Other branches are in the clone as `origin/<branch>`; read them with `git show` / `git diff`, do not check them out. Nothing needs building.

## What is settled (not in question)

Ev approved, on PR 7948 and then PR 8214 (names), the text in `crates/geom-core/README.md`, "Float rounding", the bullet **The consumed extent**: a verdict over an extent is a claim about a point's stand-off, quantified over the extent's points. `AllZero` (a bound from above over the cover, decided Zero), `AllNonzero` (a bound from below over the cover, decided past the band), `SomeNonzero` (a known point's own stand-off past the band). "Each is a type that holds what proves it: an All claim its cover, `SomeNonzero` its point and that point's stand-off." "`AllNonzero` proves `SomeNonzero` at any known point"; nothing converts back. A number decided past the band that is neither proves none. The names, the meaning of the three claims, and that the face-pair door's two-carrier answer is `Two(SomeNonzero)`, are Ev's and are not reopened here. Read the whole bullet.

## What needs deciding, and why

The row `work/oneround/a-definite-sign-over-a-face-is-levered-past-its-displacement-arm.md` is the work that mints these types and moves the kernel's readings onto them. A read-only scoping of the tree found the class at some 260 production sites (its facts, by reading and by grep, are in `~/.local/share/cad-work/oneround-forks/dsu/designers/site-facts.md`: treat them as a hypothesis and check what you build on). The work will be cut into about ten units; the first builds the types and moves no decision, and every later unit takes them as its input. So the shape of the types binds all of it and is costly to change later. Reading the text against the code, these are the places where no approved sentence says what the code is to be:

1. **What "holds its cover" is.** The one door that decides a far row and a floor together is `geom_core::k_stats::decide_across` (and `decide_across_reported`). It is handed two lengths, `datum` and `swing` (its doc: "it is handed a length, not how the length was made"). Every cover type lives above `geom-core` (`geom::cover::Cover`, `geom_brep::{ExtentBall, Reach}`, topo's `PairExtent`, `FaceReach`, `ScopeRegion`). Nothing today ties a bound to the cover it was taken over.
2. **Callers whose swing is no bound over a cover.** Of that door's 18 production calls, the scoping found four that pass a rounding charge or a band-scaled slack (`pair_section::torus`'s `ST_GAP`, `cone_torus`'s `APEX_ON_TORUS`, `topo::boolean::join`'s arc-clear and `off_conic_slack`), and one in `geom` (`geom::curves`, the spiric regime), below `Reach`. The text does not say what these readings are.
3. **The other deciding doors.** Beside `decide_across` there are the both-bounds families: `geom_brep::extent::LeverBounds` with `topo::validate::{decide_agreed, decide_levered, decide_at_lever}`, and, on `origin/oneround/turn-lever` (PR 7262, in review, not yet in this tree), `geom_brep::reach::{decide_at_reach, decide_past_a_zero, gate_at_reach}` over `ReachBounds`; and the `Margin::{levered, levered_at, bound_levered, sagitta, …}` constructors in `geom_core::predicate`, which make a margin from a tilt and a lever with no claim attached. The text does not say which doors mint which claim, or what a door that mints none returns.
4. **The conversion.** "`AllNonzero` proves `SomeNonzero` at any known point" stands beside "`SomeNonzero` [holds] its point and that point's stand-off". An All claim knows a floor over its cover, not that point's stand-off.
5. **Which points are known.** "A claim about some point is proved at a point the extent is known to hold." The tree has vertices, edge midpoints (`carrier_pair::torus_pair_witnessed` uses both, and drops the point and the side), samples of a curved edge, a point straight out of a corner along an edge. The text does not say what makes a point known, or who vouches for it.

**The question:** what should the three claims be in code — where each type lives, what each holds, what can mint each and from what, what the deciding doors take and return, what a reading that proves none of them is — such that a false claim is hard or impossible to write, the first unit can build it while moving no decision, and each later unit converts its sites onto it without reshaping it? Say also where the approved text itself should change, if the best shape needs a sentence it lacks or contradicts one it has.

## Not yours

- Which sites convert in which unit, and in what order (the orchestrator's cut).
- What a dihedral along a curved edge holds each face against, and the joint turn at a pole: the text's own Open item.
- The datum-level verdicts' words (`Holds` / `Differs`): answered, their own row.
- The units in flight, which you should know of because they rewrite neighbouring code: `origin/oneround/sector-departure` (PR 7942; corners, `LeverBounds`), `origin/oneround/turn-lever` (PR 7262; the dihedral, `geom_brep::reach`), `origin/oneround/verdict-use` (the face-pair verdict's types and its actors). Design for the tree after they land, and say where your answer depends on how one of them ends.

## Report

As `docs/prompts/designer.md` §5. Confidence on the recommendation and on each load-bearing claim; cite by name. If the statement is too thin to design from, return early with your questions.
