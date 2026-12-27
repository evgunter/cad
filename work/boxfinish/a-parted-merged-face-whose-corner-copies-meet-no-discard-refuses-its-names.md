---
id: a-parted-merged-face-whose-corner-copies-meet-no-discard-refuses-its-names
kind: issue
title: Two wedge documents that built before the line rule changed refuse, since a parted merged face's corner copies meet no recorded discard
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-27
branch: boxfinish/a-corner-is-divided-by-a-line-that-ends-at-it
pr: 11857
---

**Found** by the ring-stack lane's run of 2,100 wedge documents, after PR 11693 merged, and run again here.

Both documents fail at their last step, where the lump of wedges meets the slab: `Naming(Emission { what: "a copy of a corner held as several meets no recorded discard between them" })` (`crates/editor-core/src/names/borders.rs`, the corner copies' `walls`). The kernel builds that step, with one merged face that is then parted, and each face's holdings agree with sampled area. So a document is lost whose body is right.

| Document | Main at 3dffda8e3f, before PR 11693 | Main at 7c4146d9eb, with it |
|---|---|---|
| `wlong/41` | builds, with a wrong name | refuses |
| `wlong/1405` | refuses, the same text | refuses |

At PR 11693's head before its fix pass (ad21f50a88) both built. The fix pass changed what a line row names: from the faces that the line touches to the faces that it runs in or along. That is the place (**Closed**, below).

**The poses.** Each line is a prism along x: its two x, then its corners as `y,z`. The first six are united in turn, and the lump is intersected with the seventh, the slab. `f64`, default ε.

`wlong/41`:

```
prism 0.75 1.875 1.3066029886911523,1.0 2.0,0.22053836591783538 2.0,1.0
prism 0.875 1.625 1.1767435094519065,1.0 2.0,1.0 2.0,1.6991131483379869
prism 0.625 1.625 2.4379333267268297,1.4379333267268297 2.0,1.407280078044954 2.0,1.0
prism 1.375 1.875 2.522253259455729,0.4777467405442709 2.546703300313723,1.5467033003137232 2.0,1.0
prism 1.0 1.375 2.4227334272669228,1.0 2.4428599159677065,1.4428599159677065 2.0,1.0
prism 1.75 2.75 1.6258553598644068,0.625855359864407 2.0,1.0 1.24419496571244,1.0
prism -1.0 5.0 5.0,-0.5 5.0,1.0 -1.0,1.0 -1.0,-0.5
```

`wlong/1405`:

```
prism 1.375 2.25 2.0,1.0 1.594253532297259,0.5942535322972593 2.0,0.3803675273545908
prism 0.625 1.25 2.0,1.0 2.7979595442321883,1.0 2.0,1.5726313263367506
prism 0.875 2.25 1.4661630240505887,1.5338369759494113 2.0,1.0 2.0,1.643691779602785
prism 1.75 3.0 2.0,1.0 1.5075424488349056,0.5075424488349058 2.3920365720469303,0.6079634279530693
prism 1.0 1.375 1.703784397381345,1.296215602618655 1.6412749204082857,0.6412749204082857 2.0,1.0
prism 0.625 1.5 2.8462577669049853,1.0 2.0,1.0 2.0,0.5185528093223647
prism -1.0 5.0 -1.0,-0.5 5.0,-0.5 5.0,1.0 -1.0,1.0
```

**Done when** both build with the right names, or the refusal is shown to be the right answer for one, and why.

## Closed

**The cause.** The line ends at a corner of an operand, and the parting holds that corner as two vertices. `Obstacles::split_corner` looked for what divides them among the regions that the corner's own faces lost. The corner's faces meet the line at its end alone, so since the line's row names the faces that it runs in or along, it was none of theirs.

**The cure.** A corner is divided by a line that ends at it, whichever face the line runs in: a line that runs along an edge of a piece at a copy is an obstacle of the corner too. What a line's row names is as it was.

**More documents had it.** Of the 2,100, 86 refused the same way where the slab is cut by the lump, 4 where the slab is met with the lump, and 2 where the lump is united in one step. The least is a block less two tunnels end to end whose keels touch its top.

The rows are `a_corner_divided_by_a_line_that_ends_at_it.rs`.
