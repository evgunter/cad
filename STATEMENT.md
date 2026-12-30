# The problem

You are one of the designers of this question. Read `docs/prompts/designer.md` in full first (repo root /home/user/cad, `git show origin/main:docs/prompts/designer.md`): it binds you. Work alone: read no other designer's report, and nothing on a branch under `analysis/`. The machine is shared by other agents: read with `git show` and `git grep`, do not change the checkout, and build nothing. Small Python scripts are fine.

## What needs deciding

A shell opened at a face may have a kept wall that is not itself beside the opened face, but whose neighbour is. Under the *square* mode the neighbour ends straight in from the edge that it shares with the opened face. **Where does the wall that is not beside the opened face stop?** The page does not settle it for every body.

## The case that showed it

A bar in section, wall thickness t, opened at its flat top, at height H. Its left side is upright at x = 0. Between the side and the top runs a flat 45° chamfer of leg 0.4 t, from (0, H - 0.4t) to (0.4t, H). All three are ordinary faces; the side and the chamfer are kept. By the square mode the chamfer's wall ends on the strip from (0.4t, H) straight in to (1.107t, H - 0.707t). The side's inner surface is x = t. The side shares no edge with the opened face.

What the unmerged code of PR 10930 makes there today is a fact about the code and has no standing: the chamfer's strip bounds everything beyond it, so the side's wall is less than t thick near the top of its own face (0.8 t there), and for a leg below about 0.29 t the opening is refused. Two reviewers of that code read the page in different ways.

A small chamfer or round between a side and the face that is opened is a common thing on real parts.

## Where to look

- The clause: O4 in `crates/geom-brep/README.md`, *Opened*, on main (`git show origin/main:crates/geom-brep/README.md`) and with the square mode's text as PR 10930 has it (`git show 7fc23eb07f2:crates/geom-brep/README.md`, from "**O4"). The sentences on what a wall is, on where it ends beside an opened face, and on how two walls join ("At a convex edge ...") are the ones that speak to it.
- Where it was ratified, and what Ev said: PR 10226 and PR 10989, bodies and comments (`gh api repos/evgunter/cad/pulls/10989 --jq .body`, `gh api repos/evgunter/cad/issues/10989/comments --jq '.[].body'`; REST only).
- The code: PR 10930, head 7fc23eb07f2; `crates/topo/src/shell.rs` and the files beside it that it adds.
- DESIGN.md (`[intrinsic.no-guess]`, `[intent.stored]`) and `work/shell/`.

## What your answer has to cover

Not the chamfer alone. Say what the answer gives for: a chamfer as its leg goes from nothing to more than t; a small round in place of the chamfer; a side that leans in or out; a re-entrant edge; a wall two or more faces away from the opening; a corner where several walls meet, seen in three dimensions; two opened faces beside each other; and the other two modes, flat and mitred. Say what a person sees, whether anything jumps as the part's dimensions change, and whether the sentence that you would put on the page is one rule or adds a case. If the page already settles it, say which words do, and that no question is needed.

## The report

By `docs/prompts/designer.md` section 5, at most 150 lines, written to the path that your dispatch names. Do not say in it which model you are. Your final message is the recommendation in at most ten lines.
