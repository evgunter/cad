# An op does not join two pieces that rest on each other along a curved face

Row: `work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md` (P0, M), on `scalar/orchestrator`. Common brief: `briefs/implementer-common.md`. Read with it PR 11129 (its body and `Held::joined` in `crates/topo/src/boolean/ops.rs`), which does this for flat faces and which you stack on: `scalar/an-op-joins-two-pieces-that-may-lie-on-each-other`. Single FULL review.

## The defect

Two solids of one operand lie on each other along a curved face, and no record says so. An op joins them elsewhere, and the seat is built in as a crack: two faces on each other inside one solid, returned as `Ok`. A pin of its bore's own radius, clamped to its block round the outside, is the body, live on main.

## The ruling

**The result gate asks a curved pair what it asks a flat one, and only a pair certified to share no area passes.** The contact is read from the two faces (`[topology.records]`), and no class is stored. The pairs, the solids and the lineage are PR 11129's: only the filter that leaves curved pairs out goes, with a reading in its place.

What the tree has already, by my reading, for you to check:

- **Door 1** (`census::door_one`, over `carrier_pair_relation`) says whether two faces lie on one carrier, and which way they face. Its exact curved kinds are the cylinder and the sphere (`carrier_eq::exact_curved`). Two decided apart are clear: a pin in a wider bore, touching along a line, is sound.
- **`face_interiors_meet(…, Facing::Opposite, …)`** certifies two faces' interiors apart on a carrier, a curved one included. `curved_same_side_pairs` asks it of pairs that face the same way, after a cheap look at their axial spans. "Apart" is an answer there. "Meet" holds inside the band too, so it proves no area.
- **The region door** proves an area where it reads one. Of a whole round wall it says `SeamBranch` or `LoopWinds`, and with PR 11121 `RestOfSurface`.

So by reading: apart → passes; an area proved → `TouchesItself`; anything else on one carrier → `JoinedRestUnread`. A refusal that is wrong costs a user one body, and a crack costs them trust in every body.

## First, an answer to me before you build

1. **What does Door 1 say of the other kinds**: two cones, two tori, two spline walls, a spline against a cylinder, one carrier and two? Where it cannot say, the pair refuses as unread. Is that ever a sound everyday body?
2. **Count it.** Over the fast sets of `sweep` and `editor-core`: how many ops join two pieces of one operand, how many opposed curved pairs with meeting boxes they have, and what each reading says of them. Throwaway logging, on PR 11129's branch.
3. Which sound results would refuse? If there is one that a user would draw, tell me before you go on.

## Rows

- **Refuse**: the pin of the bore's radius, in both operand orders; with a square head; a flush pin; a ball in its socket; a cone in its seat if Door 1 reads it; a dual as its base; the pin cut wholly inside a target (two cavities).
- **Build**: the pin short of the bore by 1e-6, and loose; a pin that touches a wider bore along a line; two pins end to end on one axis; a pin seated in a bore that the op does not join to its block; a boss declared on its socket, as PR 11106 records it, wherever it builds on main and is sound.
- PR 11129's row `a_pin_clamped_to_its_bored_block_is_not_refused_for_its_curved_pair` turns round.
- Every result that builds passes `validate_pseudomanifold`. The comparison is of verdicts over the fast sets between the two trees, and any sound result that refuses comes to me at once.

## Around it

- `work/seal/a-seat-held-apart-across-two-shells-of-one-solid-passes-the-gate.md`: `Held::apart` compares shells, and this asks by solid. If your change closes that row, say so and close it.
- `crates/topo/src/census.rs` is ATREST's ground, and an orchestrator holds it. Its P3 row wants this reading for the at-rest record (`the-census-cannot-record-a-curved-seat-between-two-solids`). Build it so that the census could ask it, and record nothing at rest.
- The *Not yet* on `Held::joined` and its line in `crates/topo/README.md` go.
- No new recourse wording: PR 11129's sentence serves, if it is true of a curved pair.
