(Designer A) Addendum 70.

question-v13.md: yes as it stands. The other designer's two edits (the thin-tube clause and the slanted-cut wording) are fine with me.

readme-v16.diff: yes, with one exact edit. (I checked it: `git apply --check` passes on base blob d68a3189f0.)
- The collision: yes to the replacement pointer ("a division point that the clearance's means (below) does not lay is laid on no rim and no face of the run, the rim's end serving;"). The other designer is right. The clearance gives up nodes and the means declines the point, and this is the only place that says the decline is run-wide.
- The edit. The re-order makes the reach sentence come first, so "Where the node stands on a line…" now reads back to "a node" in "joins the boundary to a node". That is a laid node, the opposite of the one meant. Replace
    "boundary run is a function of that reach. Where the node stands on a
  line that a rim's chord point also stands on,"
  with
    "boundary run is a function of that reach. Where the node not laid
  stands on a line that a rim's chord point also stands on,"
  The For Ev quotes this sentence without the reach before it, so it can keep "the node" as it is. Its quote of the README sentence will then differ by those two words. If you'd rather the quote match exactly, make the same edit there.
- The closing sentence ("Where a division point is not laid, the reach there is the piece left, which the same condition holds within the sizing's bound.") is accurate as it stands. It is condition (c). The implementer's read doesn't change it: nothing consumes the reach today, and the boundary-run bound is owed on main's text, not added here.
- Cosmetic, take it or leave it: the line "boundary to a node then reaches `1 + BOUNDARY_CLEARANCE` steps, and the bound for a" runs past the wrap width. Re-wrap it if you touch that paragraph.

Tracker rows: the combined list in addendum 70 is complete for me.
