# PR 11972: decisions of the orchestrator, and the review

Review of 81808e7d039: NOT-MERGEABLE-AS-IS, 1 MAJOR, 2 MINOR, 3 NOTE. After the fix pass the orchestrator reads the delta whole, and then the SAME reviewer reads it: the form changes for marched pairs.

| Finding | Decision |
|---|---|
| M1 (a conic edge on a pair whose section is marched) | TAKEN, by form A: where the pair's section has closed forms (`PairSection::components`) the germ rides the held section; where it is marched the edge keeps its own curve and the lane that main has. The choice is read off the pair's pose alone, on the record, and an undecided choice over a box stays open (a row, whole records). Rows: the elbow on the ball and the aslant cone's ellipse on a rod, at `f64`, `Interval` and `Sym<Interval>`, both operand orders, answer, curve kinds, volume and `validate_geometric_structural`. Count by pair of kinds against main BUILT, `f64` and `Sym` at ±1e-6, with the frozen head as the control that shows the loss: 0 lost. "A box takes the same path as a point" goes from the body or is said of closed forms alone. |
| What is left of M1 | The better end is an edge's own conic held as an exact component of a marched pair, so that one curve serves every chord there too. A row of its own (P1 M), and `[one-way.region]` gets its *Not yet* with a link to it. |
| m1 (nothing holds `GermSite`'s key) | TAKEN: rows red under each of the two half keys. The reviewer's own scenes that broke (138 of 600) are the place to look for the smallest. |
| m2 (three texts on the deleted lane) | TAKEN, each worded for what is so after form A. The SECTARMS row stays open where its case is a marched pair, and says what now answers the rest. |
| n1 (0.9 of the zero) | TAKEN: the body gives the 64 and the 95 beside the author's numbers, as one table. No cure here: every one stands in the band's gap and no volume is wrong. |
| n2, and Q7 on `feet` (a miss that reads as nothing) | TAKEN: both become the kernel-bug refusal that `carried_seats` has. |
| n3 (two faults that main has) | TAKEN: search `work/` first; a row each if none. `validate_pseudomanifold` refusing a rod and slab union with no offset is P1 unless a row says why not. |
| Q1 and Q7 on `Ridden` (one reading remembered in three places) | A row, P2 `cost: M`, not P3: three memories of one fact is what entrenches. In this PR one sentence at each of the three on what it holds that the others do not, and `foot: None`'s three meanings become three names if that is no larger than the comment that explains them. |
| Q3 (no curved partner, no vertices apart) | TAKEN: M1's rows have the curved partner; one row with the vertices 0.5 of the zero apart, at a point and over a box of the shift. |
| Q3 (`"SiteFootAlong"` as text) | TAKEN if the predicate's own name can be compared; else leave it. |
| Q2 (`GermSite::on`, "ends the reduction that asked") | TAKEN: said as what the caller does, or dropped. |
| Q4 (spline and spiric edges ride too) | TAKEN: comment and body say so, with "no scene reaches it". If form A leaves such an edge main's refusal, that is simpler, and preferred. |
| Not drawn by either (claims 2 and 6) | One count each, small: a box with the two vertices apart; an edge tangent to the partner's section at its site; a piece a few zeros long. A loss comes to the orchestrator at once. |

# Review of PR 11972 at 81808e7d (merge base 963c9442)

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR: certified builds that main has are lost. The foot hand-on held in every hunt below.

## MAJOR

**M1. A conic edge on a pair whose section must be marched no longer builds over a box, and at `f64` its exact circle can become a fitted spline.** DEMONSTRATED, sure.

`join::germ_branch` now sends every one-sided edge germ to the pair's carried section. A marched section has no lane at `Interval` or `Sym<Interval>`. Main's edge-plane lane copied the edge and cut the other wall by the edge's plane, so it needed no march.

| scene | scalar | main | head |
| --- | --- | --- | --- |
| elbow end rim on a ball (torus R 2, r 0.5, swept 1.2; ball radius √(0.25+d²) centred d along the end's normal, d = 0.5 and 2; ball turned 0 and 0.7) | thin `Interval` | 24 of 24 op runs build | 24 refuse, `GermSectionUnbuilt { Torus, Sphere, Carry(NoLane { "interval" }) }` |
| the same, d = 0.5, unturned, both solids moved by one parameter, ±1e-7 and ±1e-10 | `Sym<Interval>` | 12 of 12 build | 12 refuse, `NoLane { "symbolic" }` |
| a cone cut aslant, its ellipse rim on a rod's wall | thin `Interval` | 6 of 6 build | 6 refuse, `NoLane` (Cone × Cylinder) |

- The refusal names a missing lane and no margin, and ±1e-10 refuses as ±1e-7 does. So splitting the box does not help (inferred; I did not run the driver).
- At `f64` all of these still build on head, but:
  - The elbow and ball results hold 1 or 2 splines where main has only conics. In those 20 bodies `validate_geometric_structural` passes on main and fails on head. The full `validate_geometric` passes on both.
  - The aslant cone gives a spline when the rod is first (∪, ∩, rod less cone), and conics when the cone is first. So the curve kind depends on operand order.
- The body's certificate table covers rods and slabs only, so it cannot show this. "A box takes the same path as a point" is false for a marched pair: the point marches and the box has no march.
- My early notice said the `Sym` case was unmeasured. It is now measured, as above.
- Class: any conic edge lying in a curved wall whose pair is not closed form. Not lost: coaxial pairs, equal rods (closed form), and a flat-cut ball end on a torus, whose germ reads plane × torus.

## MINOR

**m1. `GermSite`'s key is not held by the PR's new rows.** DEMONSTRATED, sure for those rows.
- Keyed by B's surface alone, all three rows of `a_germs_foot_is_read_once.rs` stay green. My hunt then breaks 138 of 600 runs, mostly in a second operation (`DescriptionUncertified`, `JoinPairsTied`, loose ends).
- Keyed by A's surface alone, the new rows also pass, and so did the 486 hunt runs that finished.
- I did not run the hosted suites, so another row may catch it.

**m2. Tracker and spec text still describes the deleted lane.** Read, sure.
- `work/sectarms/a-conic-edge-inside-a-spline-face-takes-the-edge-plane-lane-and-refuses-unarmed.md` is open at P2. Its mechanism is gone, and `germ_branch` now does what its "What it needs" section asks. The PR neither closes nor updates it.
- `docs/GERM-TORUS-PLANE-FRAME-SPEC.md` still names `edge_lane` / `GermLane::EdgePlane` in the present tense, in the TANG rows of two tables and in the corrections list.
- `work/boxfinish/a-boolean-reads-a-plane-pairs-section-once-for-each-chord.md` still says under "What to build" that the choice "has to be settled first … for the edge-plane lane", above the new section that settles it.
- No live caller of the lane is left in the code (searched).

## NOTE

**n1. Near the edge of the zero, outcomes move both ways.** DEMONSTRATED, sure. Over 3,000 `f64` op runs with the solids 0 to 0.9 of the zero apart:
- About 64 that built on main refuse on head, nearly all as `Coincidence(Section)`. About 95 go the other way.
- Every one of these stands at 0.9. None is at 0.3 or 0.5. No volume came out wrong on either side.
- The body's "build and refuse as on main" holds for its four unions, not in general.

**n2. The `filter(|foot| foot.component == k)` in `bool_connect` was never false.** An assertion there did not fire in 600 op runs or in the PR's rows. By reading, it should not: the matcher pairs equal branches, and `carried_seats` treats the same mismatch as a desync. Here it would silently read the foot again. Likely.

**n3. Two things main has too.**
- A rod on a ball, slab-like order 1, at ±1e-10: the box's record parts from its members' at `StoredRootRead::ConicBracket`.
- A rod and slab union (hunt seed 9, no offset): `validate_pseudomanifold` refuses the result.
- I did not search `work/` for either.

## Claims

1. **Falsified** at the box scalars (M1).
   - At `f64`, 740 op runs over about 100 curved scenes gave the same build, empty or refuse outcome as main. No volume was off by inclusion-exclusion, and tier 3′ and a second operation were fine.
   - At 1e-6, turned: same as main.
   - Spheroids refuse earlier (`CurvedPierceUnsupported`), and lofted walls and a spiric rim refuse earlier, on both sides. An elliptic cylinder does not extrude (`EllipseUnbuilt`).
   - Far from the origin is **barely tested**: at 1e-9 most operands would not finish there.
2. Holds at 0.3 and 0.5 of the zero at `f64`; see n1 for 0.9. **Not tested over a box with the two vertices apart.**
3. Holds. Swapping the ends, or swapping B's two feet, goes red.
4. No counterexample found. A `GermSite` lives inside one mint, and `vtxfac` reads all germs before it mints any (read).
5. Holds on my poses: 545 box runs at ±1e-10 to ±1e-5 on 29 scenes, with sites near the seat and the arcs' joint. None certified on one side only, and no record parted that does not part on main. I did not reproduce the four refusals the body names. One refusal of mine moved to the seat reading at ±1e-5, [0, 1.4e-9], a straddle, so open.
6. No counterexample in the hunts, which run edges both ways. An edge tangent at its site and a piece of a few ε were **not** drawn.
7. The code holds; the text does not (m2).
8. Mutants, each alone, against the PR's rows:

| mutant | result |
| --- | --- |
| the two ends' feet swapped | red |
| B's two feet swapped | red |
| the feet dropped | red |
| `GermSite` never keeps a reading | red |
| keyed by A's surface alone | **green** |
| keyed by B's surface alone | **green** |

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. The first two matter most.

- **Q4/Q6, sure.** The edge-plane lane was also the only way to join such an edge without a march, and nothing in the PR says so. The loss is neither disclosed nor scheduled.
- **Q1, sure.** `section_table::GermSite`, `HalfGerm::foot` and the table's `germ_foot` cache each remember where a site stands on its section, under three keys (surface pair; the germ; operand, half-edge and pair). `germ_foot` now adds only the heading for a germ that holds a foot.
- **Q7, likely.** `join::Ridden` with `foot: None` means an edge's own curve, a section's one loop, or an arc's end at a node. Readers then ask the section again, so a mint that forgets its foot is silently slower, not a desync. `pick` and `foot.component` also state one fact twice.
- **Q7, likely.** `feet` travels as `[(HalfEdgeKey, Option<T>); 2]`, is looked up by key in `carried_curve`, and yields `None` when the key is not found. A miss should be impossible, and nothing says so when it happens.
- **Q3, likely.** Both row sets use one rod and slabs whose top is in the rim's plane. No row has a curved partner, or two solids whose vertices differ, though the hand-on's risk is there.
- **Q3, unsure.** `feet_read` matches the debug text `"SiteFootAlong"`. A rename would trip `minted > 0`, so it fails loudly, but on the wrong message.
- **Q2, unsure.** `GermSite::on` says a refusal "ends the reduction that asked", which nothing enforces.
- **Q4, unsure.** Spline and spiric edges in a held pair now ride the section too, where main left them to refuse. The comment says "whatever the edge's curve"; the PR body does not mention the widening. I found no scene that reaches it.

## Ran and read

- **Ran**, on main and head built side by side: the curved scenes, the 500-seed offset hunt, the box-against-members records, the thin and `Sym` scenes, and the PR's new test file, compiled in my own crate, with the mutants.
- **Only read**: node pass, `held_reads`, ERROR-DESIGN E6 and E12, `[one-way.region]`.
- **Not run**: topo's unit tests, sweep's `all` binary, clippy, the doc gate, and the author's 294-line scene set.
- The aslant scenes at `Sym` ran out of memory or time on both sides, so they have no `Sym` result.

Probes and the switchable mutants (`RVMUT=…`) are commit 2bc158594751a6ffa6d34dae6f378ab110fee1da in `/home/user/rv-11972`, under `probe/rv-11972/`: `src/bin/{ival,curv,gap,rec,more}.rs`. `ival` shows M1. Nothing was pushed, and nothing was posted on GitHub.
