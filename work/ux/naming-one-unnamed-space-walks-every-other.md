---
id: naming-one-unnamed-space-walks-every-other
kind: issue
title: Naming one unnamed space names every other, so a still frame of a hundred copies of a part takes a tenth of a second
status: closed
opened: 2026-12-23
priority: P1
cost: M
refs: [a-frame-of-a-few-hundred-nodes-takes-a-tenth-of-a-second]
branch: ux/space-names
closed: 2026-12-24
pr: 10401
---

Found by the second review of PR 10107, which drove a release build.

An assembly of 100 copies of a part, with nothing moving, took about
120 ms a frame on main at `41e77190d8e`, where that PR's first review, on
an earlier main the same day, had measured 4 ms. The stack samples all
stood in `spaces::name_of` (`crates/viewer/src/spaces.rs`): to say one
space that has neither name nor label, it lists all such spaces (`unnamed`) and says each of them, to
number the ones that would read alike. A frame asks it once or more for
each copy, so a frame costs the square of the copies.

With every space labelled the same frame still took about 38 ms, and that
cause is not known.

PR 10171 (what a document derives is kept with it) landed after these
measurements and changed `spaces.rs` in another place. Measure again on
main first. `frame_steps` cannot see this one: it counts tables built, and
this is a plain walk.

What done looks like: a still frame of 100 and of 400 copies of a part
costs what the other shapes in PR 10171's table cost at that size, with
its spaces labelled and not.

## Closed (2026-12-24)

PR 10401. Which of the spaces that read alike one is, is a table that the document keeps (`Doc::space_index`), and so is the first reader of each variable (`Doc::first_reader`). A frame at 400 copies takes 16 ms, where it took 7.7 s. No name reads differently.
