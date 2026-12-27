# Delta review of PR 11845

PR 11845 in evgunter/cad: the feet that a fitted image is read at leave the record where that image's
certificate holds, and whether the wall closes on itself stands there, read once by the certificate.
**FROZEN HEAD 386e201b062d87ce222b3353d206fcb828962c5b** (`git fetch origin <sha>`). Read its body first,
then the last review with my decisions, made at 4b4bbe78879616bc22141432f17a5eb72d8e6173:
`git show 90bb1d8bb0e18ba5adf2201c557d15194b2345d0:probe/briefs/11845/findings.md`. That review's harness
is on `review/a-wall-images-feet` (32f45575c45910a02d9dbeb30d010d087a633874):
`crates/geom-brep/tests/review_11845_family.rs` and `probe/review-11845/`.

You review what has come since: five code commits, b527699be58 to 386e201b062, after a merge of main.

## Claims to falsify

1. Whether the wall closes stands beside every certified image: the certificate reads it once, first, of
   both channels, at every member (`NetClosure`), and every limb takes that one answer. The earlier
   family's parted pairs with images a lap apart are gone, and no pair is alike with its images a lap
   apart. A held certificate and a fresh one leave the same record.
2. The search's own copy of that answer, which leaves with the feet (F100), can never have said something
   else than the certificate's reading of the same net at the same band: at a box, at a member, and at a
   search whose image is refused.
3. Nothing that certified on the reviewed head or on main refuses now because the closure is asked where
   it was not asked before: walls whose two sides stand in the band's gap of each other, open walls
   narrower than the band, a channel that no image leaves.
4. `chart_escape` still charges a seam's gap only where the image leaves the rectangle in that channel,
   and composites read the wall as before at `f64`, value for value.
5. The new rows go red for the faults that they name; the pose in
   `an_open_foot_goes_with_its_images_certificate` has its foot really open.
6. What is left is said to be the turns of a coordinate on a closed wall's seam (the P1 row
   `an-edge-on-a-spline-walls-side-is-named-in-the-domain-only-where-an-enclosure-leaves-it`). Is anything
   else left?

Run the harness's seam set, its closed set and its edges on `v = 1` on this head: box against members,
whole records, images compared.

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
