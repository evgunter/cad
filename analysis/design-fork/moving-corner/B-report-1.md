# Moving corner: report, designer B

## Recommendation (likely)

**Read the departure from what is shared: present each piece beside a
shared vertex or edge by how it leaves that part (its frame), not by
where it sits in the chart.** The shared part's position then cancels,
and its motion over a family cancels with it. The frame's signs (the
leaving directions, the corner's class, the sines off a separator) are
read through E12's door (the value's expression), as every other
decision at `Sym` already is.

The family verdict keeps its promise: *Embedded* means every member is
embedded. It is earned at a corner that moves by any amount, provided
the frame's signs are definite over the leaf. Those signs are tier 3's
corner facts. Where one turns over a box (here at h = 0, where the
corner turns from convex to reflex), the leaf is a flip or an
`Indeterminate`, which the drive already splits.

The principle: **a width the family gives a value is not an error of
that value.** Today one interval at the shared part carries two widths:
- the stored data's residual, an error the proof concedes within ε;
- the members' motion, which is no error: each member's corner lies
  exactly on its own separator through it.

The question cannot tell the two apart, so it concedes the motion as if
it were error, up to ε. That is the measured threshold: "single-height
leaves certify once their h spread is about the band".

## Premise check

1. **The defect is not "a moving corner".** It is that the embedding
   walk reads a `Sym` body on its `Interval` lane alone (sure): in
   `injective.rs` a piece's surface is `&Surface<Interval>`, so no
   expression reaches the departure.
   The measurement found each single input's enclosure (the corner's
   height, the wall's x, the lean) to be the members' own, which is
   right. But the departure decides on *relative* readings (ψ at the
   presented corner; `sign_on`'s `zero_on`, `banded`, `centred`), each
   a difference of two values that both move with h: exactly zero or a
   fixed-sign sine per member, as wide as the motion over the box. "The
   spread is the members' own" holds of the inputs, not of what is
   decided.
   *Likely* that this is what binds: it fits the band-wide threshold,
   and the threshold's tightening with the turn (a turning wall widens
   n as well as q). It is not traced line by line; see check 1 below.
2. **The ratified mechanism that refuses** (likely) is the order-zero
   sentence of `[topology.tiers]` ("A side, and the order it is read
   at"): a shared vertex "lies on each of its faces' surfaces only to
   within its residual … the proof reads it as on a separator through
   it where its offset is decided within ε. Today's means: the value of
   the separator's implicit at the point the corner is presented from
   … decided zero at the band."
   - Provenance: PR 9439, an agent-written question that Ev answered
     "yes, good catch!" on 2026-12-16.
   - Its principle is the stored data's *residual*. A family's motion
     was not in view.
   - Its means, an enclosure at a point, misreads motion as offset. By
     CLAUDE.md, a detail in ratified text is the current means: the
     principle stands and the means changes.
3. **The drive does not own it** (sure): 1e7–1e8 band-wide leaves.
4. **Refusing is not a coherent final state** (likely). Every notch,
   slot or pocket whose corner a parameter drives refuses over its box.
   That is the class E12 was opened to make usable (Ev: "we need to
   make this parameter-aware so it's usable"). The brief's two sibling
   families (a moving V tip, a moving slot floor) belong to it.
5. **The straddling cells** (the row's first section) are the same
   defect at the cover's level: a fixed chart rectangle holds different
   parts of M (E7's abstract surface) at different members. Near what
   is shared, a frame presentation makes it harmless (each member's
   piece lies in its own sector, so signing the sector bounds it; the
   cell need only hold no *other* boundary at any member, a distance
   fact). Away from shared parts it remains (answer C).

## Ratified text to change

`[topology.tiers]`, the order-zero sentence. Keep the principle, and say
what it does not cover. In substance:
> …that offset the proof concedes within ε. Over a family the shared
> part moves with the members, and that motion is no offset: the
> separator through it is each member's own. Today's means: a piece
> beside what is shared is presented by its leaving directions there,
> so the part's position cancels, and the frame's signs are read
> through the value's expression (ERROR-DESIGN E12).

E7 gains one sentence: the inner subdivision reads a family's values
through E12's door too, not as a separate `Interval` pass.

## The answers, as final states

**A. Frame-relative departure, with signs read through expressions
(recommended).**
- *Makes true:* a moving shared part certifies at any leaf width over
  which tier 3's facts there are definite. The order-zero term becomes
  an identity, and E12 decides identities `Zero` at any box width. Only
  the residual is conceded.
- *Ask 11's leaf* (turn 1.8°–7.1°): the rate `n·d13 ≈ sin(turn) ≥
  0.031`, levered against a band of 1e-8, should decide at the first
  cell that holds only the corner (likely; not run).
- *Generalizes:* to curved faces (a jet at the shared part, the
  remainder bounded over the cell's reach from it). At `f64` it reads
  as today's departure does.
- *Leaves possible:* a corner whose class turns inside a leaf splits.
- *Cost (not ranked):* the presentations near a shared part
  (`present_plane`'s corners, `along`, the cone, the graph's `On`) are
  rebuilt around it, and a `Sym` handle reaches the frame. Large, but
  feasible, and reversible.

**B. The whole walk at `Sym`.** Lost as an answer: expressions alone do
not fix a cell holding the corner at some members only. Fine as A's
means, though only the frame's scalars need expressions.

**C. A cover of M uniform over the family**: cells in a member-invariant
parametrization of each face. It is the most principled at the cover's
level, and it also cures straddling away from corners. It lost for now:
there is no home for re-parametrizing a trimmed curved face, and A
covers the corner without it. If straddling refusals show up away from
shared parts, C is the next fork, and A does not preclude it.

**D. The drive owns it** (split on budget, changing E6). Lost: band-wide
leaves, and the walk refuses what it could decide.

**E. Weaken the family promise at ties** (trust tier 3's per-member
facts, no cell proof). Lost: tier 3 settles the side at the point only;
the departure proves the neighbourhood, and A keeps that proof.

**F. Keep refusing, but typed and fast** (an `Uncertified` naming the
moving shared part, instead of 65k pairs). It is sound and coherent,
but it is the final state of a defect: driven notches would stay
unanalyzable for good. As a stopgap it beats a 10–30 s budget burn;
file it if A will be slow to land.

## What the orchestrator needs

1. **The check for premise 1 (not run).** In ask 11's refusing pair,
   log `sign_on`'s `zero_on` and `banded` failures (the instrument logs
   only `read_apart`'s result). Then evaluate ψ at the corner with q
   and n taken from one member. Expect about 1e-16 per member against
   about 1e-2 over the box. A per-member failure would refute A.
2. **The carrier arm** (`first_order`, "One face's carrier, the other
   departing it"). The cap's own plane z = 1 should part the wall,
   which reaches z = 1 only on edge 14v1, whatever the corner does. That
   arm is not instrumented, so why it fails here is unknown. My guess
   is the wall's notch-end piece's positional `Zero` reading (the same
   defect) or `held_to_turns`. Worth logging.
3. Shallow checkout: provenance from PR search (9439). Nothing pushed.

Confidence: answer A, *likely*. Premise 1, *likely*. Premise 3, *sure*.

— designer B
