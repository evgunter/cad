PR 8233 review: INTERIM at about 60 minutes. Verdict so far: NOT-MERGEABLE-AS-IS. The code is sound where it reads. The blockers are text and governance, and fixable.
Executed so far:
- the 8 new and changed rows, green locally;
- my three mutants:
  - allowance halved: SURVIVES every row;
  - anchor at origin in place of the box centre: SURVIVES every row;
  - roles by first shell: red, the void row only;
- probes: hollow balls, lump in a cavity, offset cavities, ball∖cube, rod∖n-gon prism, open meshes, ties;
- an exact rational reference over 20,000 randomized near-zero meshes (far from the origin up to 1e9, needles, squash 1e-17 to 0). 0 wrong signs; max |err|/allowance 5e-13.
Findings so far:
- MAJOR (sent): claim 8 is falsified. rod ∖ 16-gon prism, at rest, is refused at δ 1e9 to 0.1, exactly where admesh reverses all facets. The PR body, the unit's "none fails" and pydoor's premise are all false.
- MAJOR (governance): the README sentence the PR calls "elaborated (not changed)" changes what ratified text decides. The PR 7592 text (21835d7f6f, merged by Ev) says the check "takes the body and reads ... that the mesh's signed volume has THAT SHELL'S sign". The added sentence makes the owed sign a function of mesh size. On rod∖prism the two disagree: the body's cavity shell 2v1 is negative, and the check owes it positive and names it "a solid's outer shell". The disclosed gap and the cavity-larger refusal are not in the README. Needs Ev, or a rewording.
- MINOR (demonstrated): the door never establishes closedness. A cube mesh with one or three patches dropped gives check_shell_signs Ok, so solid_boundary hands an open mesh on as "the boundary".
- MINOR (demonstrated): no net check per solid. A hollow cube with its cavity scaled ×2(1-1e-15) passes with a total of 2e-13, which is under the 7e-13 allowance. At an exact tie (×2) the verdict depends on max_by returning the last shell in storage order.
- MINOR (demonstrated): NoInside's Display literals carry runs of 18 spaces mid-sentence (solid.rs, all three arms; a lost line continuation).
- MINOR: halving the allowance and moving the anchor to the origin both survive every row. The allowance's size and the far-body anchor are unpinned.
- CI on the head: test (kernel) is red on one topo ruled_region row. Main's pushes skip that job, so I am reproducing it on the base. demos is still running.
Still to do: claim 7 (whole sweep suite with every tessellate logged, running now; then the four TiedVertexUnread rows on the base), the CI reds on the base, admesh, style.
