(corner-readings lane) Landing branch oneround/corner-readings-land @ c898bda383 (pushed). The seam start is now one named function, clearance::seam_start(surface, boundary, axis, w). Its doc states the principle ("no window end lies inside a line's enclosure") and gives the full_turn()-plus-seam-edge key as its current means. window_of calls it for Trimmed windows only. This commit is a refactor only; d5ff6197b2's key legs stand.

Two read-only checks, on the landing branch:

1. Does any certify-path reader count a line and its copy twice? None found. What I read:
   - placed(): every reader places each edge use's line exactly once per cell, at the copy nearest the cell's midpoint or the sheet copy's (injective.rs ~5593). A cell never sees a line and its copy as two lines.
   - covered() (~4020): a union sweep over turned_copies. A copy listed twice only re-covers what is covered.
   - meets_core: any() over the copies k−1, k, k+1. Duplicates are harmless.
   - run_on and line_ranges/line_cores: ranges and unions; no counting.
   - vacuous and line_on_side: per-line predicates, no tally.
   - the past/departure reading: per-line, against the far side.
   - The only counts on the path:
     - joints()' `alone` filter (~5794) requires count == 1 per edge end and drops ambiguous joints, which only covers less.
     - present_plane's edges-at-a-vertex count (~8960) is by vertex key, not by copy. At ≥5 it refuses Structural, at 4 it reads sectors, otherwise Local.
   - shown_to_cross (~19699) reads the sign of stations on opposite sides, not a crossing count.
   - cell_region / place: containment by the face's own trim, not by window copies.
   No parity, winding number or crossing count over the window anywhere.

2. sheets' two-copies arm (injective.rs 5481–5494): the copies the cell meets are collected with .take(2). [] is Missed, [one] is Copy, and two or more is Err(Unpresented::Local(None)), which refuses as local, and the walk splits. It never picks one of two met copies.
   One caveat for the designers. "Met" is read three ways (line 5486: clo.max(s.hi()) < chi.min(e.lo()), each end its stored readings' enclosure). So when a cell overlaps a second copy only inside that copy's end enclosure, the second copy is not counted. The cell reads the first copy, and the sliver inside the other copy's end goes unread. That is the sheet concession the module doc now states. It is not "pick one and call the other half Missed": both copies are only ever counted where the cell meets them past their ends' enclosures.
   Also, a boundary with no facts reads the axis as Unknown (line 5474) before any copy is counted.

Running now:
- the eight bodies (eight.filter: the reflex-corner tests plus the five cone/rod/ball/tee legs) at default, 1e-6, 1e-12 and 2e-13 (main's least is still 2e-13), local, detached;
- the hosted slow set: probe.yml dispatched on the landing branch, packages `sweep topo`, slow=true, eps default, run 50536987959 at c898bda383. probe.yml offers eps only default/1e-6/1e-9/1e-12, and a re-dispatch on the same ref cancels the run before it, so it is one ε per dispatch, sequentially.
I'll list every pinned Interval refusal that now embeds as a pin to update.
