# Designer A — first report (verbatim)

## For Ev

**Recommendation (likely):** a span end that is decided ON a face gets one owned stretch of the span, its **hold**. No reader places a point inside the hold: those points belong to the end, and the vertex rows read the end once. Every point outside the hold is placed by the band and nothing else. The exit's `prove` on a side in metres goes away. The hold is the union of two parts:
1. **The chord cell:** the points whose chord to the end is not decided apart (below `escalate`, gap included). This applies only when the end itself is decided Zero on the face's carrier. Otherwise a chord in the gap still refuses, as it does today.
2. **The exit run**, at an end decided Zero on a boundary edge E with the curve leaving the face. It runs from the end to the first point whose side of E the band decides Out (past `escalate`), and needs two things. The side must fall monotonically along that stretch, proved in ℝ as a derivative bound; that is a proof's inequality, not a placement. And every point of the run decided apart from the end must be decided not Zero on E (side below −ε).

**The question is slightly off (sure).** It asks what the band says about *points* it cannot separate from the end. The band says nothing about them, and nothing should ask it to. DESIGN `[verdicts]` already states the stance for rays: "within the band of a vertex it reads nothing". The decided facts are the end's incidence (on E, on the carrier) and its exit germ (the curve leaving E monotonically). "Is there a meeting event at q?" is answered by those facts and is a different question from "where is q?". The second stays undecided, and nobody asks it. So "every reader answers the same about one point" becomes **one owner per point**: chord cell, then exit run, then the band's placement door.

**Why each part is there (sure, by construction):**
- *Without the chord cell*, the pieces at chord ε–10ε from the end are refused by every reader, which is today's stop.
- *An unconditional chord cell is unsafe.* Take a root q within ε of the other object and 9.5ε from the end p. Then p can be 10.5ε off that object, so p's own row decides it off, and the absorbed root is lost. That is why the cell applies only when the end is decided Zero.
- *Without the exit run*, a sliver remains just past the chord cell. There the chord is decided apart (>10ε) but the side of E is still in E's gap. Its width is the end's offset inside the band plus a curvature term, about 1e-16 m on the witnesses, which is real at f64. A piece holding it is neither absorbed nor cleared, so bisection never finishes. The two gaps end at the same 10ε, so any rule built from two separate band readings leaves that seam.
- *The monotone condition* rules out a near-touch of E at 2–10ε inside the run, which the door would refuse.
- *The not-Zero condition* is transversality, stated in band terms: the curve leaves E's zero band while still inside the end's chord gap. A grazing exit, which runs along E within ε over a decided length, is a near-coincidence with the edge. It gets no run, and the door keeps or refuses it.
- *The review's crossing* sits 0.1·R along the rim (R the exit's reach: √(radius × escalate), 1e-4 at ε 1e-9; 0.1·R is about 10⁴ ε) and 0.5ε outside the edge. It lies far beyond any run, because the run ends at chord ≈ 10ε where the side is first decided Out. The door reads it `OnEdge` and it is kept. The PR's exit dropped it.

**Worked example (perpendicular exit, ε = 1e-9).** p is on the rim within 1e-16. At chord s:
- s < 10 nm: chord cell, p's.
- 10 nm < s < about 10 nm + 1e-16 m: side ≈ −10ε, so E's gap, monotone and below −ε: exit run, p's.
- s past that: side decided Out, cleared by the band. The quartic contact with the wall is then irrelevant.
- The curve returning to E's band far away (the review's case): a meeting, placed by the door.

**Options as final states:**
- **A (recommended): the hold.** One topo reading, `EndHold`, computed once per span × face. `face_reading` (window localization and roots), `carrier_touch::off_face` and `composite_count` all consult it. Pro: no reader places a point the band cannot place; no `prove` on a gap in metres; the reasoning is the vertex rule DESIGN already has. Con: a new concept with two parts; the run needs a derivative bound on the carrier, which a carrier with no bound, like a spline crease, cannot give (it reads no run and refuses, honestly). Easy to reverse: it is one function.
- **B: band only.** The side is decided by the band, and the chord cell alone is absorbed (no run). Pro: smallest. Con: the seam above at the edge of the 10ε gap. Each witness then refuses at that seam, or does not, depending on the end's offset inside ε, which is not geometry (likely).
- **C: PR 7876 as it stands** (`prove` on the side). Rejected (sure). It *places* points in ℝ that the door places in band, so the two contradict each other on the review's crossing. It also reads a gap in metres with `prove`, which `k_stats::prove`'s own doc forbids ("a gap in metres asked whether it is in band is `decide`'s").

**Ratified text I would change:** `[verdicts]`'s instrument sentence ("within the band of a vertex it reads nothing"). Extend it to spans: "a stretch of a span that the band cannot separate from an end decided on the object, or that leaves it as a transversal exit run, is that end's, and no reader places its points." It was written in PR 7622 (orchestrator text); I have not checked that you worded it. `reduce.rs`'s `wall_crossing` doc should become conditional, as in part 1 (not ratified text).

**Confidence:**
- Recommendation: likely.
- The seam in B: sure, by construction.
- Unconditional absorption is unsafe: sure.
- The witnesses clear under A: likely, unmeasured. It assumes their exits are steep and monotone, as the brief's "side ≈ −s" says. The PR shows the pieces past the chord cell already clear by sign, and klein moves on to `GermFrameUnsupported`.

## For the orchestrator (summary)

- Code-versus-doc disagreement: `wall_crossing`'s doc vs `curve_face::cross::place` (`PlaceWhy::End` refuses a root whose end chord is in the gap) vs `Span::place_param` (errors) vs `Span::held_end` (absorbs an undecided order). Three answers today.
- Implementation sketch: `EndHold { start, stop }`; chord cell `decide(chord + ℓ)` not Positive, gated on the end's carrier reading Zero; the run keeps the PR's `exit()` near-edge/foot/probe machinery, replacing `clears` with a proved monotone bound, the not-Zero side, and a `decide`d far end. `face_reading::localize` takes the same hold.
- Rows A needs: an end 10.5ε off with a root 9.5ε along (must refuse); an oblique exit sinθ ≈ 0.05 (no run, the door reads a second meeting on E); a near-touch return at 3ε inside the run's reach (must refuse); the 7876c probe at δ = 0.5ε (kept).
- Not measured: the witnesses under A. Assumed: the vertex rows read every end decided on the face independently of the interior.
