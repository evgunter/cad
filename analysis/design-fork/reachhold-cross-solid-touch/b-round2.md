# Reconciliation round 2, designer B

## Recommendation

**Both answers establish one fact, and that fact is the principle (sure). The kernel should have one way to decide each piece (likely): a piece that reaches a tie is read at the tie, and a shell with no tie by one point.** I hold my round 1 answer. A missed side refuses because the search accepts only ties whose sides have been read (part 3). I have no objection to the settled items.

## 1. The same fact

Yes. Given the search, a piece never meets the other boundary, so it is outside beside its tie exactly when it is outside everywhere. I found no body on which the two must differ in principle. The principle:

> Two solids of a body share no material: every piece of either boundary between their ties lies outside the other solid, and where they share an area their materials lie on opposite sides of it.

A piece is a connected part of the boundary with every tie's whole locus removed, areas and their rims included.

## 2. One means per piece

| consideration | what it shows |
|---|---|
| **spool** | Both catch it. At the tie this needs the area's rim read as a tie of its own. |
| **narrow groove** (1 to 2 bands wide) | A says the search already refuses a piece lying wholly in the band. It does not: `[topology.tiers]` asks that neither **face** lie wholly in the band, and the slab's face is large. The strip over the groove has no point to place, so a point reader refuses a legal body. The rim's 90° angle passes it. |
| **cutting faces** | A point per piece needs each face cut along the ties inside it, on every surface kind. That is a per-kind burden too, which A's "no per-kind completeness to argue" omits. A missed cut also passes overlaps: two pieces read as one, and one outside point clears both. |
| **cylinder stubs** | Not a gap in the reader. `link/lens_rows.rs` has this configuration: `rod ∩ bore` at one node, "two slivers" of material, asserted `Rest`. The bore's material is the outside of `B`, so this is `A ∖ B` there. The row's axes are at 90°. What is missing is handing the reader both solids' faces. |
| **wrong or missing reading** | Missing: part 3 makes it refuse. Wrong: a real risk that a far point would catch. See below. |
| **sides inside one solid** | Tier 3′ must read them anyway, and the search uses how the sheets leave a tie. The tie reader exists whichever we choose. |

**A's three "known holes", checked:**
- `TouchUnreadable` is a refusal. It blocks valid bodies but ships nothing.
- `tier-3-prime-reads-no-side-between-coincident-curved-edges` closed on 2026-12-04; `census::curved_overlap_sides` reads those sides.
- Events taken on a face pair's word are a real hole. So is one A does not list: `the-edge-edge-and-point-record-confirms-read-no-material-sides` (P1, open).

A also says a tie reading fails at tangencies. It does not have to: `link::second_order` reads them one order down. A is right that a tie reading decides the piece leaving there.

**Why not both on one piece.** A's current answer allows a point or a wedge. The groove can use only the wedge, so which reader answers would depend on which one could read. That is two readers of one fact. In mine the domain is structural: a piece either reaches a tie or is a whole untied shell. There is no fallback from one to the other.

**What a far point is good for.** It is independent of the tie readers, so it belongs in the tests. A battery that places sampled points of each piece against the other solid would expose a wrong tie reading, with nothing in the gate depending on it.

**A correction to my round 1.** I said two solids are apart at a point exactly when their links taken together pass `one_material`. That is not enough. It accepts any common winding `m`, so two solids that both fill the space around a point, except for two separate pits, read as rest with every direction covered once or twice. For two solids the reading must also show that the region in front of the sheets is outside both. Sure of the gap; the fix is small.

## 3. What makes a missed side refuse

**Today it would pass.** On EMBEDGATE's branch the gate keeps `ties` and `sides` as separate fields (`SelfTies`), and the search takes point keys straight from the body. A side nobody read leaves no trace.

**The rule: the search accepts as shared only a *sided tie*, a value that only the side reading can make.** It holds the locus, the faces of both solids that were read there, and how they leave.

1. **An unread tie is not shared.** The search then finds the faces meeting where nothing is stated, and refuses.
2. **The face pairs set what is owed, not a list of ties.** A pair may use a sided tie only if both its faces are among those read. Suppose a piece reaches a tie. It does so in some face, and the tie lies on some face of the other solid. Those two faces touch, so the pair is asked, and the unread face refuses there. No sheet can be left out.
3. **An area tie answers only the pair on its one carrier.** Its rim is a separate curve tie with its own reading. In the spool, the pair "waist wall, slab face" needs the rim, and the rim's reading finds the waist going into the slab.
4. **Each reading must be of a closed set of faces.** `Cone::closes` already refuses a link with a missing face, since its edges no longer pair up.
5. **One reading covers a whole run of a curve.** Runs end at point ties, which are read themselves. Along a run the sides can change only where faces meet off the curve, which the search catches.
6. **A shell counts as untied only if no sided tie names a face of it.** Otherwise it owes the point probe.

Two mechanisms must go for this to hold: `Declared::confine` dropping side verdicts under a confirmed face pair, and `records_on_their_word`.

**What this does not cover:** a reader that answers wrongly. It closes gaps in coverage only. The test battery is the guard for the rest.

## What would change my answer

- A door that builds a valid cross-solid touch whose sides the tie reader cannot decide, but which a far point can. I know of none. If the measurement finds one, the answer is a new tie reading or a refusal, unless the class is common.
- Evidence that how the sheets leave a tie is not needed by the search. The in-solid reader would then be the only reason to keep it, and the choice would be closer.

## Confidence

- One fact, one principle: **sure**.
- Tie reading for tied pieces, a point for untied shells: **likely**.
- The groove is legal and a point reader refuses it: **likely** (by hand, from the ratified text).
- Sided ties make a missed side refuse: **likely**. It rests on the search refusing an untied touch, as EMBEDGATE's PR 8618 row reports within one solid.
- The lens reader covers the stubs: **likely**. The row is in the tree at 90°; I ran nothing, and other angles and both solids' faces together are unchecked.

All of this is by reading code and by hand. Nothing was built or committed.

