---
id: a-profile-program-refers-to-its-entry-and-its-own-copy
kind: issue
title: A profile's program refers to its entry, the next copy's entry and its own copy's pieces in one way
status: parked
opened: 2026-12-26
priority: P1
cost: H
parent: a-profile-cannot-refer-to-its-own-earlier-parts
blocked_on: [a-profile-director-holds-one-direction2-and-reads-a-straight-pieces-heading, the-four-fillet-verbs-and-their-arrival-states-retire]
refs: [11422]
---

PATHS §1b lets a step read a piece by its step, its role and its member. Three references have no settled stored form:

1. **`Start`**, the loop's entry, which as a target also closes the loop. Ev (2026-12-08): it "should become one reference within [this scheme], read like any other earlier part, and not stay a separate token beside it".
2. **`Next`**, in a ring: the following copy's entry, and `Start` at the last copy. Ev: the same goes for it.
3. **A piece of the reader's own copy**, inside `each k`. `DrawnPiece::member` holds fixed numbers, so "this copy" cannot be written.

What each means is ratified (PATHS §1b, and §2 *Closure* and *Composition*). What a document holds for it is not. Found by the scoping of U3 and U4 on 2026-12-26. With two designers since that day.

It does not hold up U3 or U4, which refuse these reads. `work/repeat/a-ring-closes-each-k-from-its-start-point.md` meets it at `Next`.

## Ruled 2026-12-26 (Ev, `[ev]` PR 11422), and what is left to build

The design is PATHS §1b and §2 (*Closure*, *Composition*): a step that ends at its own loop's entry closes the loop, decided by what it reads; `Next` goes; the seam fillet is `Line::ends_at` the entry; a read of a part inside a block carries a key.

Three pieces are built elsewhere: the keyed locator and `Vertex` of the entry in `a-profile-point-reads-an-earlier-pieces-centre-or-vertex`, `Heading` of the entry in `a-profile-director-holds-one-direction2-and-reads-a-straight-pieces-heading`, and `P[(k + 1) mod N]` in `a-point-or-direction-family-is-read-at-an-index-key`.

This row is the rest:

- **The document's `Start` target goes.** A target holds a `Point2` like every point argument. Lowering writes the kernel's `Target::Start` where the point a step *ends at* comes to the variable, at the key, that its loop's `start` holds. Keys are compared as integers, and nothing else is compared.
- **The arrival mark** stays on the leg, or fills the direction slot where there is one. A read of the entry's direction declares nothing.
- **An edit that redefines a named point checks again the profiles that read it**, since it can open or close a loop.
- **The surfaces go on saying `Start`**: Python writes the read, and the editor shows the word where a step reads its own entry.
- **Tests:** a start that is re-pointed stays closed; `line_to(p)` on the entry's own named `p` closes; two written `(0, 0)` do not; a loop that is copied closes on its own entry.

## 2026-12-26: what U3 leaves for this (SELFREF orchestrator)

- **The read exists and one door refuses it.** `Vertex` reads a loop's entry, named by its `start` step, and a leg that ends at its own loop's entry by a read refuses `PointFault::ClosesByRead` (PR 11664). This unit takes that refusal away and lowers the step to the kernel's `Target::Start`. Everything else about the read stands.
- **U3's refusal is only one of the two ways in.** It catches a read of the entry (`Vertex` of the `start` step). The rule above also closes a leg that ends at the entry's own named point, since both seats come to one variable. U1 made that program writable (a `start` and a later leg that read one named `p`), and until this unit it is not taken as a close. See first what it does today.
- **So the comparison is of the variable and its key**, after a `Vertex` of the entry is followed to the point that `start` holds. One function answers it for the doors, for lowering and for the editor's word `Start`, and the ring's last copy, `P[(k + 1) mod N]`, asks the same one.
- **Sharing is now geometry.** Anything that parts a shared point opens a closed loop, so split, inline and the path editor's un-sharing (`the-path-editor-unshares-a-named-point-it-moves`) each need a row with a loop that closes at a named entry.
