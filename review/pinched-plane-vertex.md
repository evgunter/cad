# Review A: pinched plane vertex (PR 8651, frozen head `21991d421d`)

**Verdict: APPROVE.** No MAJOR. There are two MINORs, both about tests and texts; neither is a soundness gap.
Probes: `injective.rs` rows marked `REVIEW PROBES` on this branch. Mutants, census files and the probe
patch are in `review/pinched-plane-vertex-a/`. Dev profile at opt-level 1, private targets.

## Claims
1. **Coverage: HOLDS (sure).** The arm fires only for exactly 4 line edges, all at `v`, with
   `local.vertices == [v]` (`injective.rs:6693-6697`). `pieces` asks both edges short of their far ends.
   A fifth edge or vertex goes `Local`, and more than 4 edges at `v` goes `Structural`. Probes: a reflex
   sector (210°) and samples at 0.1 to 0.9 of each sector's angle all land in a piece, and gaps land in
   none. Overlapping sectors would mean a face on both sides of an edge (a self-overlapping face). The
   pieces would still cover the union, so the read stays sound. Mutant M9 (dropping the
   `vertices == [v]` guard) survives because it is *equivalent*: `pieces` itself refuses another vertex
   (`:6449`).
2. **The visits: HOLDS (sure).** `pieces` reads its sector from the edges' toward-face normals, not from
   the order of its two edges, so only the pairing matters. The pairing is cyclic and consecutive in the
   walk. Probes that pass: a walk starting mid-visit (the visit wraps the walk's end), the two visits
   listed in the other order, and a reversed face (sense false, uses and walk reversed). A walk
   inconsistent with the uses' directions finds fewer than two visits and refuses `Structural`. It
   never mispairs (probe `bad_step`). A face with rings has `outer = None`, so it is `Structural`
   wherever the vertex lies, on the outer loop or on a ring. That is fail-closed, an incompleteness (see Style).
3. **Every consumer of `Sectors`: HOLDS (sure).** The matches on `Presentation` are `pieces`,
   `into_pieces`, `rebind` (`:5656`, maps every piece), `stuck` (`:14493`, `None` like `Pair`), and test
   helpers that panic. The other readers go through `pieces()`: `end_parted`, `by_enclosure`, the
   carrier arm's `each_piece`, `every_piece_pair` for the planes, the graph and `tied_apart`,
   the vertex-alone path, `needs_smaller` and the `corner` fold. `present_posed`'s `let Presentation::Of`
   (`:5591`) and `:14968`/`:15091` are curved or chart readings, and a plane never reaches them. No
   reader takes the first piece only, a hull, or a single convex piece. The executed checks are mutants M6
   (first piece only: the crossing control *certifies*, red) and M7 (one piece over the cell: red on the
   coverage and fold rows).
4. **`Structural` typing: HOLDS (likely).** Each new `Structural` is a fact of the face: no walk, more
   than 4 edges at `v`, a walk with no two visits, or a spike or slit already in `pieces`. Every cell
   holding `v` holds all of `v`'s edges. Readers:
   - `end_exit` refuses, where `Local` would split to the floor.
   - The carrier arm runs first (`:14024`) and needs only the partner presented, so it is unchanged.
   - The stuck path: `unsigned_against` refuses at once only where the partner holds `v` with two shared
     non-straight arcs on the plane's carrier. No partner cell holding `v` is signed there at any depth.
     Elsewhere `refine` drops from `First` to `None`, so *both* cells split. That helps the carrier door
     on a smaller partner rather than starving it.
   - `lens` and the pencil are now reachable from a both-`Structural` pair. `corner_lean` is `Decided`
     for two non-collinear lines (`:9726`). So the pencil can fire only against a curved partner tangent
     to the plane at `v`. Plane spike/slit `Structural` already reached it, so the door is not new.
   I built no door that now refuses where it read before. **The census cannot see this class**: it is
   byte-identical (claim 7), so no census body has a pinched plane face.
5. **Witness: HOLDS (sure).** The gate-on tree is `origin/embedchart/departure-planar-edge-measure`
   plus the diff (clean apply). Slab (0.3, 0.7) passes. The test stops at slab (0.5, 0.6) on
   `SelfContactUnread { Vertex(27v1), Edge(30v3) }`. Without the diff, (0.3, 0.7) refuses
   `Uncertified { 11v1, 16v3, Vertex(55v1), Departure }`. **Embedded: yes (likely, by construction).**
   55v1 = (0.5, −0.5, 1.5). There the box's (1,1) edge `(0.5, −0.5+t, 1.5+t)` grazes the slab's
   top-front edge. Both of its rays lie outside the slab, and the box's interior directions −u and −v lie
   strictly inside the slab's wedge. So the two wedges overlap in one strip of the link: the union's link
   is one circle (a manifold vertex). Each slab face, and each box face at that edge, is notched with its
   apex at 55v1. That is the pinch.
6. **Rows and mutants: HOLDS, with MINOR-1.** M1 to M5 reproduce the PR's table exactly, run singly and
   in the pairs M2+M3, M1+M5 and M4+M6: every pair is red. M6 and M7 are red (claim 3). **M8 (more than
   4 edges back to `Local`) is red on no PR row**, only on my probe `six_edges`. Crossing controls: I
   added a face through the first sector (60° ray) and one through the second sector (−60°), each
   sharing the vertex alone. Both refuse, and the −60° one goes red under M2, M3 and M6. Its control, the
   same face standing in the gap at 0°, certifies, so these controls can go red. I could build no
   crossing that the union admits. **A reflex sector cannot certify:** every line through `v` meets a
   sector over 180°, so no plane through `v` signs it strictly off `v`. The PR body says less: it frames
   this as "the two-line corner's question".
7. **Nothing certifies that should not: HOLDS (sure).** I re-ran the census door myself
   (`probe-main.patch`, 90 tests, `TMP_GATE` at `validate`) on main `2970819785` and on the head.
   The two outputs are byte-identical (`cmp`), receipts included: 3171 asks, 2923 Embedded / 97 Crosses /
   151 Refused, 90 of 90 tests passing. `presentation_rows` + `margin_rows`: 361/361. mesh
   `winding_rows`: 4/4. The ε 1e-6/1e-9/1e-12 sweep of the new rows was **not run**.
8. **Blind spot (likely, BY-INSPECTION).** A chart face pinched by four coordinate-line edges has its
   face in two opposite quadrants. `present_chart_in` takes an XLo and an XHi clip at one value, so the
   rectangle has no width and it is `Err(Local)` (`injective.rs:4757-4760`). That repeats in every cell
   holding `v`, down to `Budget(Depth)`: wasteful, never a certificate. It is reachable wherever a
   boolean grazes two edges on a chart face (the witness's shape, on a cylinder or a NURBS face). I
   did not build one. The row must carry the shape (checkerboard quadrants at `v`), the site (the
   no-width refusal), the cost (`Local` to the depth floor), and the typing ask (`Structural` at `v`,
   as here).
9. **Texts: HOLDS, with MINOR-2.** The site argument, the row and the body match the code. Exceptions:
   - The reflex sentence (claim 6).
   - "The census set holds no plane face pinched by four line edges" is asserted without a probe. It
     follows from byte-identity only if a pinched face would move a receipt (likely, since `Budget`
     becomes `Structural`).
10. **CI: HOLDS (sure).** All check runs on `21991d421d` are success or skipped. `work.py lint` is ok.

**8644 dependency.** Soundness does not depend on it: `sectors` takes whatever `pieces` returns
through `into_pieces`. The witness's *certificate* does. Its sectors are acute and each shares one
edge, which is exactly what 8644 re-reads as one quadrant piece. Whichever PR lands second must re-run
the witness and `two_pinched_faces_...`.

## Findings
- **MINOR-1 (DEMONSTRATED).** The `at(v) > 4 => Structural` arm (`:6695`) has no row: mutant M8 is red
  only on a probe.
- **MINOR-2.** The PR body's reflex-sector reason is narrower than the truth (claim 6).
- **NOTE.** The new rows do not pin the reversed face, a wrapping walk, or a crossing through a sector.
  My probes do, and M2, M3, M5 and M6 go red on them.

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 was skimmed only (the `Presentation` doc). **Q8 was
not done**: injective.rs is 47k lines. I read `present_plane` in full and the departure section.
- `injective.rs:923` `self_vertices` already finds "a loop starts two half-edges here" from the uses.
  `sectors` (`:6604`) re-derives the twice-passed vertex from `outer`. These are two undisclosed
  readings of one fact. (likely)
- `:2594` `into_pieces` and `:2604` `pieces` are owned and borrowed spellings of one match, and
  `rebind`'s `*one(Box::new(p))` is a box round-trip. (sure; minor)
- `:6627-6636` `sectors` makes `Structural` win over `Local`: find on references, clone, then a second
  loop of `r?`. One fold would read more directly. (taste; sure)
- A pinched vertex on any face with a ring is `Structural` forever, because `outer` is `None`. That is a
  narrowing with no scheduled followup, and the chart blind spot is unscheduled too. Q6. (likely)
- `pieces` computes `vertex_shared` per corner. A sector that holds no shared edge, where
  `near_vertices` omits `v`, reads `Zero::None` though `v` is common to both faces. It is fail-closed (it
  refuses), but the site argument says each piece's zero is "else the vertex", which is not so then.
  (unsure)
- The site's line "A piece's points off the face are points of the plane its reading holds anyway"
  carries the argument that the supersets are sound. It does not say that one sector's pieces may cover
  the other sector's shared edge without naming it as a zero, which costs refusals. (unsure)
- Q3: the census door is blind by construction to this unit's class (claim 4). "Byte-identical"
  vouches for main's bodies and says nothing about the new arm. (sure)
- The `_ =>` arm's `find` takes the first vertex with 4 or more edges. That is inconsequential today,
  but the order is the vertex list's. (unsure)
