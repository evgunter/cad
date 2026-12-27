# Delta review of PR 11867

PR 11867 in evgunter/cad carries on PR 11050: a polished pair is taken for a found meeting only where
every member's pair is its own (`crates/geom-brep/src/curve_pair/walk.rs`, `polish.rs`). **FROZEN HEAD
3e1aeefd9863ecc4232549ae8876024e3e4478a1** (`git fetch origin <sha>`). Read its body first, then the
last review, made at 40714eb69b00dedaef782f39370fa0c09dce6484: `review-report.md` on branch
`attempts/review-strayed-c` (its harness is on that branch too).

You review what has come since: `git log --first-parent 40714eb69b0..3e1aeefd986`. Two code commits
(e6ce586e702, 31c9c19da80), the hand-resolved merge of main 98554cc9066, and a file of rows
(`walk/member_rows.rs`).

## Claims to falsify

1. **That review's MAJOR is cured**: a leg whose polish runs over its own corner is held to the leg
   (`Read::leg`, `off_leg`, `on_leg`), and no corner in the band's gap or within the zero is answered
   over, in either order, at 1e-9 and 1e-6. Look at what its draws leave out: an endless span
   (`on_leg`'s "a turn past it is far enough"), a crease inside a piece no longer than the band, a pair
   whose place on a leg is undecided over a box, creases closer together than the zero.
2. The crease snap (`at_crease`) that was removed is covered by `on_leg` everywhere it did something.
3. In `read_polished` exactly one pair's places stand on the record, and the others are passed with a
   reason. Whichever branch is taken, a box and its members leave the same record where the box answers.
4. The merge with main: `Found::read_pair` reads a pair with no window by its first point alone, rightly
   at every caller; both proofs ask by `OneSided::prunes`, and nothing that a box leaves open there parts
   it from its members.
5. The three rows of `walk/member_rows.rs` go red for the faults that they name, and their truths do not
   rest on the code under test.
6. The body's tables, and its "Not in this PR": nothing is claimed there that was not run.

Another harness worth running is that of PR 11002's review, branch `review/walk-answers-second` at
d208b1664a, with this head under it.

## How to work

- `docs/prompts/reviewer-style-lane.md` in full, for the style half, on the delta.
- A worktree and a target directory of your own; one compile at a time on the box.
- Run probes; a claim held is held by a run or by an argument that you give. Do not repeat the lane's
  whole battery: your own draws and mutants are what is wanted.
- Comment nowhere on GitHub, change nothing on the PR's branch, name no model.
- **Report, at most 60 lines**: verdict (APPROVE, APPROVE-WITH-FIXES, NOT-MERGEABLE-AS-IS, REJECT);
  each claim held or broken and how; findings MAJOR / MINOR / NOTE with file:line and how shown; a
  `## Style` section with confidences; the rubric (structure, tests, honesty, 1 to 5); what you did not
  look at.
