---
id: a-missing-end-of-a-touch-is-said-last-after-findings-that-say-no-way-through
kind: issue
title: The census says a touch's missing end last, after findings that say there is no way through
status: open
priority: P3
cost: E
opened: 2026-12-30
---

A rod lies on a plate and ends flush with its side, and the record of one end
of the touch is left out. `validate_pseudomanifold` then says six things:

1. the crossing of the rod's rim and the plate's edge at that end has no
   record;
2. three pairs with a curved face in them are not read, with "There is no way
   through yet for a designed contact";
3. the two solids are not told apart;
4. last, the touch has an end with no record.

The last is what the caller can act on: with that one record on, the first item
and what follows from it go. A reader who stops at the third finding is told that
there is no way through.

The order comes from `crates/topo/src/census.rs`: the record confirms run
after the sweeps, and what they find is added to the end (`errors.extend(confirmed)`).
The rest are there because a pair with an end unstated is not confirmed, so it
answers for none of the touches in it (`Declared::confirm`).

Either the confirms' findings come first, or the ones that a missing end leaves
standing name it as what to resolve first, as the finding on the two solids
already can.
