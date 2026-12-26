---
id: a-profile-program-refers-to-its-entry-and-its-own-copy
kind: issue
title: A profile's program refers to its entry, the next copy's entry and its own copy's pieces in one way
status: review
opened: 2026-12-26
priority: P1
cost: H
design: true
parent: a-profile-cannot-refer-to-its-own-earlier-parts
pr: 11422
---

PATHS §1b lets a step read a piece by its step, its role and its member. Three references have no settled stored form:

1. **`Start`**, the loop's entry, which as a target also closes the loop. Ev (2026-12-08): it "should become one reference within [this scheme], read like any other earlier part, and not stay a separate token beside it".
2. **`Next`**, in a ring: the following copy's entry, and `Start` at the last copy. Ev: the same goes for it.
3. **A piece of the reader's own copy**, inside `each k`. `DrawnPiece::member` holds fixed numbers, so "this copy" cannot be written.

What each means is ratified (PATHS §1b, and §2 *Closure* and *Composition*). What a document holds for it is not. Found by the scoping of U3 and U4 on 2026-12-26. With two designers since that day.

It does not hold up U3 or U4, which refuse these reads. `work/repeat/a-ring-closes-each-k-from-its-start-point.md` meets it at `Next`.
