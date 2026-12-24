# Designer B, round 3: position as it stands

I move on both open points. On linking I now agree with the other two: link every pair not decided two. On asking again I take a middle position: an operation asks again of faces it changed, never of faces it left whole, and the check at rest compares records. I checked the dimple's arithmetic by hand and read `[intrinsic.contingent]`; I ran no kernel build.

## 1. What links a set: pairs not decided two; the run is closed before it acts, and merges whole or stays whole (likely)

**What moved me, by name:**
- **The rounded cone, built and run.** Linking on Zero refuses a body the kernel itself would build (`MissInBand`, 1.00 to 1.07ε), and a kept edge must move about 23ε. My round-2 reply was "fix what *holds* means, so it covers the edges it re-describes". That needs a second mechanism, and noise still picks which short chains merge.
- **The width fact.** A pair is in band only where both faces are narrow, so a wide top reads two against a fine facet. With facets turning 0.02 to 0.06 rad, my split flat top stays split only if a half is under roughly 170 to 500ε wide.
- **Closing the run before it acts** removes the listing-order dependence I attributed to the kept-record rule (0 of 4,000 simulated profiles, points moved at most 1.0ε).

**My split flat top under this rule: less neat, not wrong.** Two coplanar faces on two records stand. The solid is right, and a blend reads two supports consistently.

**What did not move me:** nothing remains against it. An isolated pair at exactly ε is still one face or two by rounding under every answer.

## 2. Asking again: an operation asks of every edge with a face it made or changed; the check at rest compares records (likely)

**Rule.** A face the operation trimmed, divided or newly made a neighbour is asked again, in whole runs. A pair whose two faces the operation held whole is not.

**What moved me from "asked once, only of new neighbours":**
- **The two half-bars.** Asked once gives 7 and 6 faces for one solid, by build order. That is a decision taken on "the order things were built", which `[intrinsic.contingent]` forbids. Under my rule the `∩ narrow` trims both tops, so both orders ask and both give 6.
- **PR 7948's own text**: a some-point claim "stands over any extent that holds that point". A trimmed face may no longer hold the point that proved "two", so the old verdict is not a verdict about these cells. Asking again of a changed extent is therefore not what `[intrinsic.absolute]` forbids. Asking again of untouched cells is.

**What did not move me toward asking of everything:**
- **A cut at the far end must not alter faces it never met.** `[topology.tiers]` says "An op answers only for what it made", and its lineage already says which faces were held whole.
- **The check at rest must not read values.** The operation reads the cells it was handed; the finished body holds fewer.
  - *The dimple, checked by hand:* the merged face stands 0.35 to 0.45ε off the third face's record and the far corner is 8.35ε, so a value check calls the result mergeable. The dimple the operation was handed stood 1.30ε off.
  - *Closing the run first* answers that body: the closed run is unheld, so nothing merges and the dimple stays.
  - *It does not answer the general case:* a vertex that proved "two" can vanish inside a merged run, and the value check then reads the operation's correct result as in band. A record comparison cannot be undecided or disagree with the operation.

**The bodies under my rule:**
- **Half-bars:** 6 and 6. Right.
- **Dimple:** valid. With closure nothing merges.
- **Ramp to 13:** one closed pass; whatever it leaves is valid. No second pass is needed.
- **Strip trimmed beside a wide face:** stays a face, since the wide face is decided two. This corrects my round-1 example.

**The cost.** A door that forgets to ask leaves two records on a correct solid, uncaught at rest. Keep the value reading as a test oracle over edges an operation changed.

## The question beneath, as one sentence for `docs/DESIGN.md`

> How a finished body's boundary is divided into faces is what its author drew, less what an operation showed to be one surface. An operation reads that from the faces it made or changed, as they stand, and never from the order they were built in.

**Which clause gives way: "the unique complex with maximal faces".** It cannot hold while closeness is not transitive and undecided neighbours stay as drawn. It becomes "a complex in which no two neighbours wear one record".
- `[intrinsic.contingent]` stands whole.
- `[intrinsic.absolute]` stands, read as "a verdict is over the extent it was read over".

## Ev's, or detail

**Ev's:**
1. May neighbours not shown to be one stay two in a valid body, runs that no record holds included? Yes from all three.
2. Is the division read from the body as it stands, so that a cut narrowing two faces to within ε of one plane merges them, and untouched faces are never re-asked?
3. Does maximal faces at rest become "no two neighbours on one record"? This changes PR 7891's "exactly what the merge leaves" and drops "unique".

**Detail, changeable without asking:** what links a run; closing it; which record is kept; the oracle; the edge certificate's form for a near-flat edge.

**Other answers I could accept as final states:**
- **Asked only of new neighbours:** coherent, but 7 against 6 contradicts `[intrinsic.contingent]`. Less neat, and I would not choose it.
- **Values at rest:** only if the check is shown never to disagree with the operation on the operation's own output. Otherwise it gives wrong refusals.
- **Linking on Zero:** no. It refuses a built body.

## Text, where it differs from my round 2

- **`[verdicts.consumers]`:** take the shared *simplification* paragraph, ending "It takes a run whole, or leaves it whole."
- **`[topology.conventions]`**, replacing "So every door … always reported":
  > Two neighbouring faces are one only where an operation showed that one record they wear holds both, and otherwise they are two. An operation asks this of every edge with a face it made or changed, reading the cells its operands handed it, and ends with the merge, always reported. Faces it held whole are not asked again. *Today's means:* a run links every pair not decided two, is closed before the merge acts, and merges whole where a record worn in it holds it all.

  The opening sentence drops "the unique".
- **`[topology.tiers]`:** "**Maximal faces**: no two neighbours wear one record facing one way, but for the cuts [topology.conventions] keeps. *Today's means* compares records and reads no value."
- **`[import]` step 3:** as in round 2.

## Confidence and open items

- 1: likely. Built on planes only, by another designer.
- 2: likely. Unchecked: that every operation's lineage names the faces it held whole, and that the half-bars give 6 under "changed faces" (reasoned, not run).
- Records at rest: likely, near sure.
- **RESTFRONT needs telling:** `one_plane_along` must not refuse an edge kept inside an unmerged run once the narrower meter lands. The edge should be the curve through its vertices.
- **Sequencing:** the needle must stay refused, by its blade thickness or by main's loop-turn reading, before the undecided arm goes.
