---
id: two-bracket-slots-of-a-ball-and-two-flats-refuse-their-names-as-a-kernel-defect
kind: issue
title: A ball with two bracket-shaped slots, against a tool of two flats, refuses its names as a kernel defect
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by the second review of PR 12263, on main `31004f8997e` and on that PR alike, and not run again here.

**Scene**: `cut123_two_bracket+bracket` of `review-probes/names-12230/zn_cutins.py 220 3`, at `24f04c32c6a` on
`doors/lists-keep-their-entries-review`. A ball of radius 1 has two bracket-shaped slots cut in, mirror images of each
other. Each is of three pieces: an upright, and an arm above and one below the place where the flat goes. The tool is
two blocks whose near faces cut the ball in circles at x = 0.9 and x = -0.9.

It refuses with "a piece of a face held as several borders no recorded discard", which blames the kernel.

P2: the scene has nine solids. **Tried for a plainer one**, through Python on main, all in one cut: such a ball with
both brackets and seams of its own, less one flat or both, builds; so does a ball with one bracket short of an arm or of
its upright. With one whole bracket it refuses for the ball's seam, which is another row's
(`a-flat-centred-on-the-seam-between-a-bracket-slots-arms-refuses`).

`a-held-edge-wholly-inside-a-dropped-face-is-recorded-nowhere`, closed, had the same words.

## Done when

The scene names in both orders, or refuses in words that say what to change.
