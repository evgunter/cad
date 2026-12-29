---
id: circle-side-reads-a-far-segment-ends-rim-uncharged
kind: issue
title: circle_side reads a segment end's rim against a circle uncharged, which a line end far from the origin rounds past the band
status: open
opened: 2026-10-21
priority: P3
cost: E
---


Found writing PR 5552 and disclosed in its body; filed by its FULL review
(MINOR 3).

**What.** `circle_side` (`crates/profile/src/seg.rs:989`) decides
`|q − c| − r` with no charge. The end `q` is stored, but the margin is
computed: the difference `q − c`, its norm and the subtraction of `r`
round at `|q|`, `|c|` and `r`. Its one reader is `carrier_side`
(`seg.rs:2264`), which `touches_from` and `end_in_stretch` read for a
segment's end against an arc's carrier.

**Where it binds.** Inside the arcs' reach (about 2.8 km at ε `1e-12`)
the review's oracle bounds the uncharged rim error by about `0.4·Kε`. A
line's end has no reach, though: an end `10⁵`–`10⁶` m out, read against a
circle inside the reach, rounds past the band. PR 5552's own sweep found
one at about `7·10⁵` m that read outside at `f64` and not in ℝ, which
is why its certificates read the ends through the charged
`end_clear_of_circle` (`circle_end_clear`) instead.

**Proposed.** Read the end's rim through `end_clear_of_circle`'s charge
wherever `carrier_side` meets an arc, or show that a wrong definite
reading there only moves a refusal. Measure first: no witness through
`validate` yet. A sibling of
`computed-points-read-uncharged-where-err-means-no-contact`, in the same
regime.

**The charge is gone, and the question covers the certificates too**
(PR 11879). `end_clear_of_circle` now reads `circle_side`'s own margin with no
charge: a circle is no longer than the kernel reads at the run's tolerance
(`seg::length_within_reach`), and a coordinate inside the session box rounds
inside the band's headroom. So the proposal above has no charge left to read
through, and what is left is one question for every reading of an end against
a circle: a segment past the session box, which validation accepts and for
which it promises nothing (`crates/profile/README.md`). The review of PR 11879
drew pairs about 700 km out at the least ε and found crossings deeper than 10ε
read clear, 78 in 79,011, against 70 on main. It carried none into a whole
profile, in 480,000 drawn. Any remedy is a bound on where a profile lies, not a
charge.

## Re-homed at PATHS's close (2026-10-21)

Filed on PATHS's slate on the day it closed (PR 5552's review) and moved to PROFILETAIL (`work/profiletail/`) with the merge that closes PATHS. PROFILEREST holds validation's other reads but was at budget. The item's id, content and history are unchanged.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.
