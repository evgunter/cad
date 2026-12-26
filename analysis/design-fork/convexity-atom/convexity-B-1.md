
# Selecting edges by how their faces meet

## Recommendation

**Build it. An edge description can say which way the edge turns: convex, concave or smooth, as a set of those three.** (likely; sure that it should be sayable, likely on the exact form)

- **One quantity defines it: the angle of material at the edge.** Below a half turn is *convex* (outside of a box, rim of a hole). Above is *concave* (floor of a pocket, inside of a notch). A half turn is *smooth*: the faces share a tangent plane and carry on past each other. Every edge of a finished body is exactly one of these.
- **It takes a set**, as the kinds and `FaceLean` do. "Sharp" is {convex, concave}, with no word of its own.
- **The answer is the class the body was accepted with, read and not decided again.** Tier 3's check 4 reads every edge whole, and a finished body keeps the result (`Tier3Facts::class`, `EdgeClass`).
- **Where check 4 read no class, the selection refuses and names the edge**, unless the set asked for is all three or none.

Names, freely changeable: `GeomPred::EdgeTurn(TurnSet)` over `Turn { Convex, Concave, Smooth }`; Python `GeomPred.edge_turn([Turn.Convex, Turn.Concave])`. Use *Concave*, as the kernel, the blend and Ev's PRs do, not GS-Q2's reserved *Reflex*.

**Reason:** the author's description should be true of the edges it returns. Today "lines between a cylinder and a plane" returns 8 edges on the rocker plate where 2 are meant, and no conjunction of kinds removes the other 6. The kernel already holds the missing fact for each edge and the author cannot ask for it.

## Premise check

1. **The ground for not building is gone** (sure). GS-Q2 said no whole-edge verdict existed and demand was a comment. `topo::edge_wedge` is now a whole-edge verdict. Since PR 10571 (Ev, 2026-12-24: "better to keep edges either convex or concave and not switching") a finished body has no edge that changes sign, so the question has one answer per edge.
2. **The demand rows are out of date, and their strongest claim is now false** (sure). They say filleting the rocker's 8 edges refuses. Since PR 6344 a blend silently leaves a smooth edge alone, so 8 and 2 give the same solid; `rocker.rs` and `TestSnowman` both assert this. **Neither demo needs the atom to build.** What still does:
   - **Convex against concave.** The blend rule cannot tell "round the outside, leave the inside sharp" from "round everything", and no description can say it.
   - **A selection is stored.** Six smooth edges stored by accident are six the author never meant. If a later edit makes one a crease, the fillet rounds it. If one is divided or disappears, its name no longer resolves, over an edge that was never wanted.
   - **Workarounds describe place, not kind.** The rocker's Python twin uses three plane distances to fence in the keyhole. The snowman's calls `rim_of` and uses its `CoSurface` refusal as a filter; its Python twin falls back on the boolean's seam role.
3. **"Which layer owns it" is mostly settled by the tree.** The class is decided once, at rest, by `topo`. A selector that ran the reading again would be a second decision of a decided fact.
4. The snowman row says six edges; it is now three (one closed waist, two meridians).

## What it means on every edge a finished body can have

| Edge | Answer |
|---|---|
| Crease, material angle strictly between 0 and a half turn, or between a half and a full turn | convex / concave |
| Two faces tangent, carrying on past each other: a fillet arc into a straight side, a fillet band against its support | smooth |
| One face or one analytic surface on both sides: a ball's meridian, a bore's strut | smooth (by identity) |
| *Cusp*: faces tangent and folded, material thinning to nothing (angle 0) | convex |
| *Slit*: the same with the gap thinning to nothing (full turn) | concave |
| Crease that goes flat, or leans the other way by no more than ε, along part of its length | its crease's side (C7) |
| Edge that changes side | not on a finished body: a loft ends the edge there, other doors refuse |
| Faces folded together with no opening (*lamina*), or a reading inside the band | not on a finished body: tier 3 refuses |
| Edge beside a spline face whose reading is not carried along its whole length | no class: undecided |

- **Cusp is convex and slit is concave** because the definition is the angle, and 0 is below a half turn. The blend already reads them so (a cusp's ball rests in the material, a slit's in the void). A crease can also close toward angle 0 at its ends, so a separate "knife" word would put a boundary where nothing changes for the author. (likely)
- **It is about material, not looks.** The rim of a through-hole is convex; every edge of a box-shaped cavity is concave. Mirroring keeps the class; swapping material for void exchanges convex and concave.
- **"Smooth" is a length, not an angle.** The angle is metered over the faces' reach, so a definite 1° facet edge is convex (DESIGN `[tolerance.epsilon]`).

**Worked example.** Rocker: *lines between a cylinder and a plane* gives 8; add *convex* and it gives the 2 keyhole creases, with no distances. Snowman: *edges between two spheres* gives 3; add *concave* and it gives the waist. Both follow from rows that pass today (the fillet leaves the other edges alone, removes material on the rocker, adds it on the snowman). I did not run the atom.

**What it opens.** On a bracket whose boss stands on a plate, "the convex edges" leaves the concave foot out. At those corners the sweep README says that "the other two alone" build.

## Where the kernel cannot tell

Only one case reaches a finished body: check 4 leaves some edges beside spline faces unmarked and passes the body (`WedgeRung::Span`). **Refuse, naming the edge.** Leaving it out or putting it in would each be a guess (`docs/SELECT-DESIGN.md` §2).

- The author's way through is the one `FaceLean` has: put a kind atom first, which leaves those edges out unread.
- **It is a limit that is going away.** Ev has ruled (PR 9374) that such an edge be refused at rest (`an-unread-edge-is-left-unmarked-not-refused-at-rest`, parked). Once that lands, every edge has a class and this refusal can be deleted. So do not build partial answers for it.
- **Tempting and wrong:** answering from the sample points ("all read convex, and no finished edge changes side"). On exactly these edges nobody has checked that rule. The fillet refuses there too, so selection and fillet stay in agreement.
- Tied names follow GS-Q4 unchanged. Names of faces and vertices never match.

## Ownership

- **`topo` owns the class and the three-way reading of it.** One function from the kept `EdgeClass` to the turn. The blend battery's own mapping (cusp to convex, slit to concave) should call the same one.
- **The body-level query takes a finished body, not any `Body`.** Lamina, mixed and in-band are then excluded by the type (`[unrepresentable]`), and what is left is a turn or "not read".
- **`editor-core` owns only the atom, its set and the refusal that names the edge.**
- **The viewer owns whether to offer it** ("select the convex edges" beside "Select all edges"). That is not part of this decision. `all_edges` keeps meaning every edge.
- `rim_of` stays: "the whole closed rim through this edge" is a different question, and picking uses it.

## Ratified text to change

- **SELECT-DESIGN, "Convexity is reserved, not built (GS-Q2)"**: replace. Provenance: PR 286. Agent-written; Ev approved in passing ("not very confident in my judgments here (going quick, it's late) but your suggestions seem good"). The sentence about one class per edge came with PR 10571, which Ev read and approved. This reverses a ratified decision, so it is Ev's.
- **SELECT-DESIGN §1, "Decided"** says every decided atom is its own `k_stats::decide` site named `sel_*` (GS-Q1, same provenance). Add the principle it misses: *an atom that asks what the kernel has already decided of the body reads that decision, under the kernel's name; only a comparison that the selection itself makes is a site of its own.* Without this the atom would have to decide the class a second time to satisfy the wording.

Suggested text for the first:
> **Which way an edge turns** is read from the angle of material at it: *convex* below a half turn, *concave* above, *smooth* at a half turn, where the faces share a tangent plane and carry on past each other. A cusp is convex and a slit concave, being the two ends of that range. An edge has one class along its whole length ([topology.conventions]), and the atom takes a set, so the sharp edges are *convex* or *concave*. It is not decided here: it is the class that the body was accepted with ([topology.tiers]). *Not yet:* some edges beside a spline face are accepted with no class (`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`), and the atom refuses such an edge, naming it.

**Principles it follows:** one decision per fact, `[tolerance.epsilon]`, `[loud-failure]`, `[unrepresentable]`, and §1's rule that a selection is read from the body itself.

## The alternatives, as final states

1. **Do not build; delete the reservation.** The real rival, since the blend already ignores smooth edges. Simplest, and no refusal is added. Lost because convex against concave stays unsayable, and stored selections keep edges nobody described. If Ev weighs only what fails today, this is defensible.
2. **Only "sharp".** Fixes both demos. Lost: same reading, same refusal, and it hides the half that has no workaround. It is the set {convex, concave}.
3. **Two atoms, `Convex` and `Concave`** (the reservation as written). Lost: atoms are a conjunction, so "sharp" needs two calls and a merge, and smooth edges cannot be asked for.
4. **An exact atom, "the two faces lie on different surfaces"** (the snowman row's proposal). Never refuses. Lost: it leaves in all six of the rocker's tangent seams, which join different surfaces, and it reads how surfaces are stored rather than how the faces meet. Not worth having beside the turn either: no caller wants to split smooth edges by it.
5. **Four or five classes, with cusp and slit apart.** Closest to `EdgeClass`. Lost: an author asking for convex edges would miss a cusp, and no caller wants the split. Can be added later.
6. **An angle: "sharper than 30°".** What some CAD tools offer. Lost: the angle varies along an edge, so it needs bounds from both sides over the whole edge, and there is no caller. Can be added later beside this one.
7. **Run `topo::edge_wedge` afresh in the selector.** Same answers, works on unfinished bodies. Lost: it decides a decided fact again, and must then explain lamina, mixed and in-band outcomes that no finished body has.

**Reversibility:** nothing is stored in a recipe (a selection stores names, not its query), so the atom can be renamed, widened or removed without touching a document.

## Is this a question for Ev?

Yes, one: *"May a description say which way an edge turns (convex, concave, smooth), with cusp counted convex and slit concave?"* The `sel_*` amendment follows from it and can ride in the same diff. All three rows then close as one unit.

## Confidence

- Three classes by material angle, exhaustive on finished edges that have a class: **sure**.
- The unmarked spline edge is the only undecided case at rest: **sure** at `f64`, from `wedge_reading`. **Unsure** how often it occurs. The parked row reports 27 `sweep` tests and one demo, the skinned scene's twisted loft, as red if it were refused.
- Reading the kept class rather than the fold: **likely**. `AtRestBody::geometric().facts().class(e)` exists. A swept body at the `Interval` and symbolic scalars is held as an unfinished leaf (`Held::Leaf`, `Replay`), and I did not check that a selection there can go through `Held::finished`. If it cannot, that one case calls `edge_wedge`.

## For the orchestrator

- No probe run: existing rows settle the deciding facts. No worktree made.
- Stale text to fix with the unit:
  - `geompred.rs` module doc ("No 3D edge-convexity predicate exists in the kernel") and its `Convex` / `Reflex` slot comment
  - `docs/guide/selecting.md`, its *Not yet*
  - `snowman.rs` module doc and `waist`
  - `TestSnowman`'s docstring, which cites a `work/tquery/` path that has moved
  - `docs/guide/north-star-audit.md`, `snowman` (its star can go)
- After the unit, `rocker.rs` and its Python twin should drop their scoping, and `snowman.rs` its `rim_of` filter.
- `TurnSet` would be a fourth hand-written small bitset; `work/onehome/three-sets-of-a-small-enum-are-each-their-own-bitset.md` already covers the other three.
- No new defects found.
