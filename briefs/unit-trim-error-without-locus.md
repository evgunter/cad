# Unit G: a trim whose edge has no locus certificate has a certified error

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`). **Branch:** `embed/trim-error-without-locus`, cut from `embed/moved-trim-bound` (PR 9890, 3d260fb4e1 or later; merge it again when it moves). File the unit's row (P1) as your first commit.

## Why

A set of points on a face's carrier is placed inside the face when it is clear of every **stop** of the trim (its edges and vertices) by more than that stop's error, and one station of it is inside. The error is how far the stored edge may lie from the face's carrier. An edge with a **locus certificate** (an `Intersection` of two analytic surfaces) has a certified one, about ε or less. Every other edge gives none, and its stop is read at the whole band, K·ε with K = 10. A foot inside the face but within the band of such an edge is then placed by nothing.

With the rest ask on (`embed/rest-ask-wired`, not on main), valid bodies refuse for it. The measured one: a circle elbow tilted 0.3, whose strut's foot is inside the cap beside an edge the cap shares with a spline wall. It needs this and `embed/head-on-any-carrier` both. A pinned corner's steep heads fall short for it too.

## The lead, to check and not to take

The face's own pcurve row of that edge already certifies `sup |S(P(t)) − C(t)|`: `PcurveCertificate::envelope` and `limbs` (`crates/geom-brep/src/pcurve_cache.rs`). `S(P(t))` is on the carrier, so that is a bound on the distance.

## Answer first (`TRIM ERROR DESIGN`, at most 25 lines, then hold for my answer)

1. **Which edges give no error today**, by kind (`EdgeErrors::of`, `crates/topo/src/cell_region.rs`), and for each: is there a pcurve row on the face, what does its `EnvelopeStatement` bound, and is that metres from the carrier? Name every kind it does not hold for (a fitted row's quantity depends on the chart).
2. **What the number is worth at a point scalar.** Its doc says it is the lane's bound and not a sup above every rounding. A stop's error is used on the unsafe side: one too small places a foot inside that is outside. Say what must be added, or how the bound is read at `Interval` instead.
3. **Its support.** `[topology.tiers]`: a certificate is read where its support is bit-identical and derived where it is not. What is a pcurve row's support, what compares it, and what becomes of a moved body, `Sym` and `Probe`?
4. **One representation.** PR 9890 made `EdgeErrors { along, at_ends }` with a read arm and a derived arm. Yours should be a source of the same two numbers, not a third path beside them. Or should it replace the locus reading? Say which is simpler as a final state.
5. **The vertices' errors** (`at_ends`): what pins an edge's end to its vertex on these kinds.
6. **What it buys**, measured with a scratch merge with `embed/rest-ask-wired`: the tilted elbow (the head's half is still missing, so read the foot's placement and not the verdict), and any body on that branch's list of rows red with the ask on (tracker row `the-rest-of-an-edge-that-meets-what-two-faces-share-is-asked-past-where-it-first-leaves-the-band`, "Wired") whose stop has no error.

If an existing reading already gives a bound on these edges, say so: a smaller answer is better.

## Beside you

- `embed/head-on-any-carrier` (session_018u3gVGNF4D6U8cWqHdYfqw) found this. It and `embed/rest-feet-run` read stops through `StopError`; keep that type's meaning.
- `embed/placement-near-stops` changes which stops set the band a station is placed at, not what each stop's error is.

**Tier: dual, letter M** (EMBED orchestrator, before any draw): a mistake is a silent wrong verdict on a short argument. Put that line in the row.

**Markers:** `TRIM ERROR DESIGN`, then after my answer `TRIM ERROR READY <head>` with the common report.
