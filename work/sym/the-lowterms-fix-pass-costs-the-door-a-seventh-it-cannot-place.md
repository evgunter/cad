---
id: the-lowterms-fix-pass-costs-the-door-a-seventh-it-cannot-place
kind: issue
title: The lowest-terms fix pass costs the door's corpus about 15%, at a cause not yet placed
status: open
opened: 2026-12-10
priority: P3
cost: M
---


Found by the `sym/lowterms` fix pass (`the-mitres-feet-distance-freezes-at-sym`).

The door's corpus census, paired on hosted runners:

- main 9007f10902: 58.5 s and 59.0 s (runs 48724613036, 48729307903);
- the pre-fix head efe187c279: 104.8 s, 1.78× (48729303385);
- the fix-pass head: 129.7 s and 119.1 s, 2.02–2.22× (48724618817, 48726830232).

So the fix pass added about 15%. Two causes are ruled out:

- **The metered Brown work:** unmetered, the head reads 130.8 s.
- **The sum's root reduction:** unreduced, the head reads 125.6 s.

Unmeasured candidates:

- the gcd memo now keyed on work and the ring bound, and the per-node reduction memo on the session's rules (fewer hits);
- the saved budget-short flags;
- `Form::mul`'s reduce-then-settle.

The orchestrator accepted the time at merge: the target was about 2× main, the fixes are correctness fixes, and the two head runs differ by 9%. Done when the cost is placed, and either recovered without changing a form or a proof count, or shown to be the price of a correct key.
