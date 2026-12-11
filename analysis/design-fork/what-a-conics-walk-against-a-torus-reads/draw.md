# Draw: what-a-conics-walk-against-a-torus-reads

- Date: 2026-12-11 (drawn at 19:31Z, at dispatch).
- Protocol: `01b2fbcb3f` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 165, 54.
- First byte 165 is not below 86: two designers.
- Second byte 54 is even: **Opus is A, Fable is B.**
- Models as dispatched: A = Opus 5.5 (Agent tool, model `opus`), B = Fable 5.2 (Agent tool, model `fable`). The harness's report of each agent's model is recorded with its first report.
- Program: ONEROUND; the question is one of the re-posing census's (`work/oneround/site-rounding-charges-owed-a-re-posing.md`).
- Dispatched 19:32Z as background agents of the orchestrator's session, each with a private copy of `problem.md`: A = agent `ac8a39aade5e4fd8e`, B = agent `a00305d8ad844d8c7`.
- A's first report delivered 19:42Z (saved as `round-1/A.md`, not read against B until B reports).
- A's first report, as the harness gives it: 257,799 tokens, 39 tool uses, 587 s.
- B's first report delivered 19:55Z (saved as `round-1/B.md`; harness: 348,203 tokens, 59 tool uses, 1,358 s).

## First reports (recorded before any reconciliation)

| | answer | one line of argument | confidence | rejected the framing | proposed changing ratified text |
|---|---|---|---|---|---|
| A | No reader takes a whole-turn harmonic expansion; each reads the form over a window, set up about a point near it, exact at f64. The torus walk reads the quartic F set up about the nearest point of the core circle (`TorusPose`), value and three derivatives at the cell's middle, with the remainder a bound of F's fourth derivative by magnitudes over the cell (no `Σk⁴Aₖ`). Whole-turn questions re-posed as lengths. Leans against reading the distance in place of F (unsure). | The rounding is in two places only (whole-turn harmonics; the expanded torus value, measured 3.2e-10 m off on a pinned row against 8e-16 m set up about the core point); the amplitude remainder can come out low. | likely | y (the jet's derivatives are not the problem; only the circle's walk reads the jet) | y (PR 7523's "with a rounding bound read at the point") |
| B | Every reader reads the residual at a point of the conic as a distance from the surface's spine; harmonics keep only amplitudes and phases, no value; `c₀` is no field. For quadrics the remainder stays the amplitudes' `Σk⁴Aₖ`. For the torus, leans to dropping F: the distance's own second-order remainder (`speed²/ℓ + bend`), value-only where ℓ is not positive. The half-angle ladder stops running in these doors. | F is itself the squared form the README says to re-pose (measured 2.1e-9 m off at R = 100, r = 1e-3 against 1.4e-14 m for the distance); a prototype of the distance walk placed roots in 18 to 110 cells. | sure on the function; likely on dropping F | y (a product form at a point is what to want; the jet is not a pad) | y (one sentence added to the README's "Re-posing, never charging") |

**Agreement:** values are read at the point from a well conditioned form, never from whole-turn harmonics; the jet's charge is load-bearing today and goes only with the re-posing; a shallow crossing is the tangent pose, reaching by the rounding reach. **Disagreement:** (1) the torus walk's function and remainder (F set up about a core point, fourth order, against the distance, second order); (2) a quadric's remainder (magnitudes over the cell against the amplitudes' sum); (3) whether the ladder retires here or its own row decides first. A fact one had and the other missed: `TorusPose` is `geom_core::spline::compose::TorusPose` (the statement mis-placed it in `curve_face/pose.rs`; B searched there and designed without it; A found it).

## Round 2 (dispatched 19:56Z)

Both designers resumed with the same message: the other's first report (a private copy of the whole of it, both sections), the three differences as the orchestrator reads them, the fact about where `TorusPose` lives, leave to measure, and a request for a full replacement report. The message's last clause about `TorusPose` ("the other designer did not find it") is true as sent to A and reversed as sent to B, who is the one that did not find it; the fact itself is stated the same to both.
- Round 2, A delivered 19:58Z (`round-2/A.md`): moved to the distance with its own second-order remainder for the torus (measured equal cell counts in two prototype walks) and to the ladder retiring here; did not move on a quadric's remainder (measured the amplitude sum coming out low by up to 3.5·u·T/2r over 300 poses) and now has the quadrics take the distance walk too.
- Round 2, A, as the harness gives it: 280,649 tokens in total after the round (4 tool uses, 147 s in the round).
- Round 2, B delivered 20:29Z (`round-2/B.md`; harness: 253,871 tokens and 26 tool uses in the round, 1,823 s): moved the other way on the torus's function, to the quartic set up about the nearest core point (`TorusPose`), withdrawing the distance walk on its own measurement (a prototype walk over about 60 poses: the distance with a second-order remainder takes 8,191 to more than 300,000 cells on carriers running along a thin tube, past the walk's budget of 4,096); new in this round, the remainder read through the form's two elementary factors (a squared distance and a height) by the product rule; did not move on amplitudes against speeds (measured the amplitude sums low by at most 6 u·size on a quadric and 33 u·size for the two-factor bound); the ladder is now a choice of two states, leaning to its leaving. B corrected the orchestrator's clause: B is the one that missed `TorusPose`.
- **After round 2 the two have crossed**: A recommends the distance with its second-order remainder (cells measured on seven poses, 28 to 160), B the quartic about a core point with the two-factor remainder (the distance measured past the budget on carriers along the tube). Positions moved and did not meet, so a third round runs.

## Round 3 (dispatched 20:27Z)

Both designers resumed with the same message: a private copy of the other's whole round-2 report, the statement that the two crossed, the one measurement that now separates them (the distance walk's cell count on carriers that run along the tube, which only one of the two prototypes held), leave to measure, and a request for a full replacement report.
- Correction: B's round-2 delivery time above (20:29Z) was written from memory and is wrong; the report arrived between 20:23Z and 20:26Z by the clock readings on either side of it. The round-3 dispatch time is the clock's.
- Round 3, A delivered by 20:29Z (`round-3/A.md`; harness: 297,032 tokens in total after the round, 3 tool uses and 91 s in it): withdrew the distance walk (its own prototype on the along-tube carriers ran past the budget; its seven round-2 poses held none) and now recommends the quartic about the core point with the two-factor remainder; accepts amplitude sums of the two simple forms as short chains, and draws the line at the expanded quartic's cancelling amplitudes; the ladder a choice of two, leaning to removal. Not acted on until B's round 3 is in.
