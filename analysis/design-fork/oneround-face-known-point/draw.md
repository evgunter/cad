# Draw: oneround-face-known-point

- Date: 2026-12-19 (bytes drawn at 00:58:58Z, before dispatch).
- Protocol: `e4f7f90fbdb` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 184, 52.
- The first byte, 184, is not below 86: two designers.
- The second byte, 52, is even: **Opus is A, Fable is B**.
- Program: ONEROUND. The question comes from U1b (the face-pair door, `oneround/face-pair-door`, `session_01EdpJs5JDdy7X3HUV3iyoWy`). Faces whose whole boundary lies on both carriers (the bicylinder's lunes, two cylinders kissing along a line, self-loop dihedral bodies) have no known point off the other carrier, so the door reads in band where the base decided `Two`.
- Statement: `problem.md`, identical for both but for the letter (`oneround/briefs` @ `f1eef87e21b`, `briefs/face-known-point-to-{A,B}.md`).
- Models as dispatched, each its own cloud session at main `04a3f9b35bb` (`create_session`, 2026-12-19 01:00Z; both connected with no init error at 01:00:45Z):
  - A = `claude-opus-5-5`, `session_01EdpJs5LZXxgvRaFoHdKSQG`;
  - B = `claude-fable-5-2`, `session_01EdpJs52t9qawLPn6RFMnd4`.
- Round 1, A delivered (message queued 01:08:15Z) (`round-1/A.md`, verbatim); B delivered (message queued 01:17:13Z) (`round-1/B.md`, verbatim). Both recorded before any reconciliation.

## First reports (before reconciliation)

| | A | B |
|---|---|---|
| Recommendation | R: a known point inside the face, added to the reach; door, claims, merge scan unchanged | R: a point decided `In` the face is known on it; door unchanged |
| Confidence | likely | likely |
| Current means | per boundary edge: from the edge's middle, the chart segment square to its pcurve into the face, to its first decided crossing with the loops; the segment's middle, confirmed by winding | candidates at the middle of the face's chart window and a step across each edge's middle; known where `topo::contain::face_placement` decides `In`; carried as a token only a decided `In` mints (or the decision's margins) |
| README sentence | add "or a point of a face's carrier that the face's loops are decided to hold" | add "a point of a face's carrier that the face's boundary is decided to enclose"; also sharpen "never where a caller computes it" (Ev's call) |
| Second change | none | the refusal names which: a number in the band, or no point known inside the face (`NotKnown` vs `InBand`) |
| Rejected | carriers differ (main), wedge, keep without refusing, `AllNonzero` sub-region, tessellation | carriers differ (main), shared edge, keep without refusing, existence with no point; a known inner patch is the general form, not built |
| Measured | nothing (arithmetic) | the bicylinder's lune centres read `In` on their own lune at `Tol::witness()`, stand-off 1 |
| Off the question | `merge_faces`' `OutsideInventory` arm never refuses at check 12; the lens belongs in the class; the self-loop fixture is invalid | `Reach::of_face_region` takes vertices as bare caller points under a reason string |

- Round 2 dispatched at 01:18Z to both by send_message (brief `oneround/briefs` @ `194cbd5016d`, `briefs/face-known-point-r2-to-{A,B}.md`, each holding the other's round-1 report verbatim): five points (the means, the sentence, the refusal's two causes, provenance into geom-brep, the class).
- Round 2, B delivered (message queued 01:21:43Z) (`round-2/B.md`, verbatim).
- Round 2, A delivered (message queued 01:39:11Z) (`round-2/A.md`, verbatim).
- After round 2: agreed on the means (candidates kept where `face_placement` decides `In`; A's chart-segment crossing dropped, no door for it), on re-wording "never where a caller computes it", on the refusal naming its two causes, on the lens in the class and the self-loop fixture outside it. Apart on four: the fourth case's wording (region vs boundary), the refusal sentence's wording, the point's form into geom-brep (token vs `KnownPoint` carrying the decision), and the kissing rows (I read the fixture's doc: "deliberately degenerate (zero-area faces)", a digon of two coincident chords). Round 3 dispatched at 01:40Z (brief `oneround/briefs` @ `ce96416c542`).
- Round 3, B delivered (message queued 01:43:55Z) (`round-3/B.md`, verbatim).
- Round 3, A delivered (message queued 01:50:44Z) (`round-3/A.md`, verbatim).
- **After round 3: reconciliation ends, all agree on substance.** Agreed: R; the means (candidates kept where `face_placement` decides `In`, built lazily); the clause's frame ("A point is known on it only where what places it shows it lies there (…), never on a caller's word"), put to Ev as a statement of the principle, not a tidy-up; the refusal names its two causes; the point reaches geom-brep as the inside case of a `KnownPoint` that records its construction, minted at one fenced site; the kissing rows refuse for want of a point (both measured `RegionRayExhausted` at every point tried; a deliberately degenerate fixture, not a valid body newly refused); the natural members of the class are the bicylinder, the lens and two cone caps on one circle (tori unchecked).
- Three crossings, which I ruled (wording and sequencing, no design difference; each designer said it would not hold the PR on either):
  - The fourth case: A "decided inside the face", B "decided to lie in the face". Taken: "decided to lie in the face", which echoes "shows it lies there".
  - The refusal sentence: each accepted the other's. Taken: both joined, "the reading is refused, and its refusal says which: in band where a number it read lies in the band, unread where no point it needs is known".
  - The decision's margin on the inside case: A would hold it now; B notes the region readers hand out a bare `In` today (`contains -> Result<Option<bool>, _>`). Taken: the inside case carries its construction now, and the margin is threaded out of the three region readers under a row of its own.
  - The kissing rows' error lists (the unit's call; I take A's): keep each list exact and add the merge check's unread refusal as an expected entry.
