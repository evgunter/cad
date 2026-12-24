---
id: main-red-decide-6s-read-profile-sees-no-read-of-the-plate
kind: issue
title: main red: decide_6_the_profile_decides_nothing finds that the read profile saw no read of the plate
status: open
opened: 2026-12-24
priority: P3
cost: E
---


`editor-core`'s `decide_6_read_cost_interval::decide_6_the_profile_decides_nothing`
(`crates/editor-core/tests/decide_6_read_cost_interval.rs`) fails at the
default ε on main at 3ce826a0c5, in 1.3 s. It is in the slow set. BOXFINISH's
lane on PR 10099 found it on 2026-12-24 while it was sorting its own reds; it
fails there and on main alike.

The split with the profile installed is the split without it, so the row's
first assertion holds. Its second does not: the instrument saw nothing.

```
the instrument saw the plate's reads: read: select 0 order 0 (a-b refused 0, built in 0ns)  asked Some(0)  settled 0  declined Some(0)
```

The row's doc says what it expects: one `atan` that the decision path asks
about, which declines. Either no read of the plate comes to
`geom_core::sym::profile` any more, or the plate has none left to ask.
Neither was looked at, and the commit that turned it red is not known. The
last change to the instrument's file is 1b37cc9e79 ("geom-core and geom
compare the decision, not its text"), which may have nothing to do with it.

**Done** when the row is green, with a plate that does ask if this one no
longer does, or when the instrument is found to be cut off and is joined up
again.
