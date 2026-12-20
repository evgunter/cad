# Build: a corner that moves across a family, read in two parts at order zero

**You are an implementer lane of the EMBED program** in `evgunter/cad`. The orchestrator is `session_018u3gVFQSECnnYvnvggrF2a`. Read first, in full:
- `CLAUDE.md`;
- `docs/prompts/implementer-discipline.md` (binding);
- `memories/refusal-text-is-not-cause.md` and `memories/output-stability-as-justification.md`.

Work on a new branch `embed/moving-corner-order-zero` off `origin/main`. Open no PR: report to the orchestrator with `send_message`, then end your turn. Name no model in commits, and add no `Co-Authored-By` trailer.

## The problem

Row `work/embed/a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners.md` (P1). Read it on `origin/embed/round-hole-notch-measure` @ f4ef9708fc, whose later sections have the measurements; main's copy is older.

- A body built over a document box at `Sym<Interval>` (the round hole: asks 11 and 17) refuses on the pair budget.
- **The stopping read** is `sign_on`'s `Zero::Point` arm (`Psi::corner_value` over |∇ψ|, decided zero within ε): the offset of the cap's corner at vertex 9v1 off a separator built through the shared edge 14v1.
- At every member the offset is exactly 0. Over a leaf it reads about 2× the vertex's motion wide, because the corner and the separator's anchor are enclosed separately.
- A test-only switch reading it as 0 (`CAD_ORDER_ZERO`, in `round-hole-measure/instrument4.patch` on that branch) certifies both asks in 0.2 s, where they refused after 19–36 s.

## The means (agreed by three designers, no change of principle)

Write ψ = n·(x − q). For a separator built through a shared line edge E (`planes_through`'s one-line arm, `about`/`line_of`), q = L_E(t_mid), the edge's line at a mid parameter, and n = m − d·(m·d)/(d·d), with d the line's direction. The corner as presented from edge E's carrier (`segment`/`chart_line` → `two_edges` → `Presented::corner`) is c = P(L_E(t_e)): the line's end projected onto the face's plane through its frame. So:

ψ(c) = n·(L_E(t_e) − L_E(t_mid)) + n·(P(L_E(t_e)) − L_E(t_e))

1. **The along-part, n·(L_E(t_e) − L_E(t_mid)) = (t_e − t_mid)·(n·d), is zero by the separator's construction (n ⊥ d), and is not read.**
   - This is the part that holds the whole interval width.
   - **Key it by derived provenance, not by a declared list and never by `on.holds`'s vertex key.** The separator carries the edge it was built through, and only the function that forms n square to E's direction and q on E's line can produce that. The presented corner carries the edge whose carrier it was read from.
   - The along-part is dropped exactly where the two edges are the same. A `Banded` listing is not built through the edge, so it falls out without being named.
   - The proof goes in the doc comment at the constructor.
2. **The rest, n·(P(L_E(t_e)) − L_E(t_e)), is the conceded order-zero offset, decided at the band.**
   - Where the corner is presented from the separator's own edge on a plane face, at a parameter inside the span check 5 read, it is read from the gate's check 5 (planar-boundary containment, `validate.rs` ≈9109, `read_edge_incidence(carrier, t0, t1, plane, band)` at the lane scalar). A finished body passed it, so the bound holds of every member. It is not decided again over the cell.
   - The bound must carry the plane frame's departure from orthonormal: |P(x) − x| = dist(x, plane) only for an exactly orthonormal frame. Carry the rounding; don't assume it.
   - Everywhere else (a corner presented from another edge, a corner on a curved face, the Graph arm, the carrier arm), it is read by value as today.
3. **Parity:** at f64 and at a `Sym` that does not move, every existing row reads as today. The along-part is exactly zero there too, so a zero-width replay must record as its witness does. Check that no f64 verdict changes anywhere.

**Text.** `docs/DESIGN.md` `[topology.tiers]`, "A side, and the order it is read at", order zero. Its last sentence, "Today's means: the value of the separator's implicit at the point the corner is presented from, over its gradient's length, decided zero at the band.", becomes false where the new read applies.
- Reword that sentence with the code, on the means side of PR 9181's ruling ("a detail in ratified text is the current means"); the principle before it stays word for word.
- The three designers' drafts:
  - "Today's means: where the corner is presented from the carrier the separator is built through, the part along that carrier is zero by the separator's construction and the rest is that carrier's offset off the face, which tier 3 decided zero at the band; elsewhere, the value of the separator's implicit at the presented corner, over its gradient's length, decided zero at the band."
  - "Today's means: of the separator's implicit at the point the corner is presented from, over its gradient's length, the part along the edge the separator is built through is zero by that construction and is not read, and the rest is decided zero at the band: by tier 3's reading of that edge on the face where the corner is presented from that same edge, and by its value elsewhere."
- Write one that is true of your code. Quote it before and after in the report.

## Scope still open: a measurement decides it

A lane is running restricted switches at asks 11 and 17:
- (S1) the line plane with the corner from the same edge, which is exactly the means above;
- (S2) the line plane with the corner from either edge;
- (S3) the vertex-alone plane only (`one_shared_vertex`, q = the stored vertex). About 286k of ask 11's failing reads are this kind, against about 120k for the line plane.

Build steps 1–3 now. I will send the S results.
- If S1 alone certifies the asks, the unit is complete with them.
- If the corner is presented from the other edge, the designers' agreed next step is a presentation choice: beside a shared edge, `two_edges` takes the frame's origin from that edge's carrier end. You must show the quadrant still holds the face's part of the cell; check it, don't assume it.
- If the vertex-alone plane is needed, I will send the means after one more round with the designers.

## Rows

- **Must refuse:** each at `Sym<Interval>` and at f64, built at the topo level from presentation fixtures or a `Sym` body. The lane found that the profile checks refuse sweep-built crossing families first.
  - (a) Two faces sharing a moving edge whose sectors overlap at one end of the box and part at the other, so they cross at some members. Not Embedded.
  - (b) A separator whose q is off the edge's line by 10ε at some members, carrying the same key. It reads by value and refuses; this pins provenance over the key.
  - (c) A corner presented off the face by more than the band (check 5 bypassed in the fixture). It refuses.
  - (d) A corner presented from the OTHER edge, with both edges' end offsets near ε. It reads by value, not the shortcut.
  - (e) A moving corner whose wall comes within the band of a non-adjacent face at some members. It refuses.
- **Must hold:** asks 11 and 17's leaves, if S1 alone certifies them; otherwise a fixture of the S1 case. Also a member row: every member's offset lies inside what the read concedes.
- **Mutants**, each red by row name:
  - the along-part dropped for any separator listing the vertex key, provenance ignored;
  - the residual taken as zero, with no check-5 bound;
  - the frame's orthonormality slack dropped;
  - the along-part dropped when the corner's edge differs from the separator's.

## Measure and gates

- Asks 11 and 17: verdict, splits, time.
- topo's and sweep's fast sets at the head against the base, failures compared by name.
- The slow-set filter for the diff.
- The tour walk on the box bodies.
- New rows' times alone in the gate env (0.25 s for an added fast-set row).
- fmt, clippy `-D warnings`, `scripts/run-gates.sh`, and `python3 scripts/work.py lint`.
- Add a dated section to the row.

How to run: one `CARGO_TARGET_DIR` outside the checkout; long runs `setsid`-detached and polled; one heavy build at a time; the sweep tests at `CARGO_BUILD_JOBS=3`.
