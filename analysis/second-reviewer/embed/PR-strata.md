# The rest head's three strata (`embed/rest-head-strata`, PR 9718)

- **Tier: dual, letter H.** Logged in `work/embed/log.md` by PR 9709 (merged 02:22Z), before the draw.
- **Frozen head:** `a3a86a0c8b14827e940224b125b4ecded23ac477`. It is stacked on the placement's frozen head `2b81a56124` (PR 9713), which it merged, and it has not merged main. The unit's diff is `2b81a56124...a3a86a0c8b`. PR 9718's base is `embed/rest-trim-bound`.
- **The lane's checks** at the frozen head (opt level 1):
  - fmt, clippy `-D warnings`, gates, rustdoc and lint are clean;
  - topo ci 5543/5543; sweep ci 3060/3060; the diff's slow set 71/71;
  - ε at 1e-9, 1e-6 and 1e-12 on the new and edited rows: 9/9.

## The draw (05:04:32Z, /dev/urandom)

- **The R2 byte is 78.** Even, so R2 is the FO pair's (R1 Fable, R2 Opus).
- **The blind byte is 224.** Even, so A = R1.

## Dispatch (05:06Z)

- PR 9718 is opened with base `embed/rest-trim-bound`.
- The brief is `briefs/review-strata.md` on `embed/w3-briefs` @ `7c7dbf5ccf`.
- Both reviewers were dispatched together, at 05:06:41Z and 05:06:44Z:
  - R1 (Fable): `session_018u3gVGvEeFBVL8qPGJ1QW6`
  - R2 (Opus, by draw): `session_018u3gVJK1PLwUebqJA7W5kr`

## R1's report (05:45Z)

Saved verbatim in `PR-strata-R1-report.md`. R1 approves with fixes: no MAJOR, four MINORs, five NOTEs.
- No wrong `true` was found, by reading or in about 84,000 seeded random readings.
- The MINORs:
  1. The foot parameter's step term is unpinned, DEMONSTRATED (under the mutant, a wrong `true`).
  2. `inside_span`'s strictness is unpinned.
  3. The `plane_feet` hull rule and its defect are unpinned.
  4. The brackets against the vertices' error in item 3's text.

## R2's report (06:16Z)

R2's report is saved verbatim in `PR-strata-R2-report.md`. R2 approves with fixes: no MAJOR, three MINORs and seven NOTEs.

R1's report is A and R2's is B (blind byte 224 is even, so A = R1). The blinded copies sit with the blind coder's inputs, off this branch.

## Correspondence pre-note

This is the orchestrator's note, UNBLINDED, written before the blind coding.

**BILATERAL:**
- **The `plane_feet` hull rule and the defect it fixes are unpinned.** R1 M3 and R2 MINOR-2 are both MINOR, both DEMONSTRATED by surviving mutants (the old rule, no hull). R2 adds the cut counts under the old rule: 12 `Cuts`, 58,552 cuts.
- **`inside_span`'s strictness is unpinned.** R1 M2 (MINOR) against R2 NOTE-2 (NOTE): a severity divergence.
- **The changed test double is more generous than the placement near the trim.** R1 N1 and R2 NOTE-5.
- **The 45° taper is measured only in an ignored row.** R1 N3 and R2 NOTE-4.
- **The timings of `walls_parting_…` disagree.** R1 N4, and R2 claim 10.
- **The README row describes 9713's placement**, and will drift with 9713's fix pass. R1 claim 10, and R2's spec deviations.
- **Style, on both sides:**
  - `PAST_A_HALF_TURN`;
  - the span-enclosure/mean-value homes (`Stretch::of` against `piece_of` and `off_carrier_along`);
  - the chart-point idiom, repeated;
  - `off_edge` re-spelling the line's foot and offset;
  - the third test counter, and `head_cuts`' read-and-reset;
  - `piece_within` widened for a test door;
  - `the_taper_charted`'s hook for an ignored row;
  - the double re-implementing the placement.
- Both found that the Lipschitz arm moved first survives, as reported.

**UNI-A (R1):**
- M1: the foot parameter's step term in the curved-against-a-line case is unpinned. DEMONSTRATED: under the mutant there is a wrong `true`. R2 ran the offset term alone, and both terms together, never the foot term alone.
- M4: item 3's "past the end vertices' error" against the code's brackets (contract, by inspection).
- N2: the lens section's reach was lost with `foot_on`.
- N5: `every_carrier_floor_…` sits near the bar.
- Style:
  - the `off_` prefix used in two directions;
  - `on_surface` answers a bool;
  - `plane_feet` against `foot_uv`;
  - `off_surface`'s `flat`;
  - the chord spellings in the rows;
  - the taper's `cuts <= 1024` bar;
  - the README cell's size;
  - "two at a time" in the nextest comment.

**UNI-B (R2):**
- MINOR-1: the circle stratum's height term is unpinned. DEMONSTRATED: under M7 there is a wrong `true`, which only R2's probe sees. R1 never dropped the height.
- MINOR-3: the surface stratum's curved and non-plane arm is unexercised (M8 survives).
- NOTE-1: `plane_feet`'s causal story is not what the mutants show.
- NOTE-3: the taper rows' 1% slack.
- NOTE-6: concentric looseness.
- NOTE-7: the stored vertex lies off the carrier.
- Style:
  - `off_carrier_along`'s step from f64 subtractions, not rounded outward. It is pre-existing, and "a hair unsound for a bound from below";
  - the circle arm belongs to the conic direction class;
  - the turned taper's stand-down text;
  - `station_near` sits in the middle arm only.

**Tally candidates:** none. Neither review raises a MAJOR.

## Blind coding (06:30Z)

The blind coder read only `rules-5-6.md`, A.md, B.md and `format-example.md`. Its coding is saved in `PR-strata-blind-coding.md`: 41 findings coded, **tally 0**.
- Neither review raises a MAJOR, so criterion (a) empties the tally.
- The near misses are two unilateral, execution-demonstrated wrong-`true` test gaps, each labelled MINOR: A's (R1's) foot-parameter step term, and B's (R2's) circle height term.
- The unilateral MINORs run two each way.
  - From A: the foot term, and the brackets against the vertices' error.
  - From B: the circle height, and the surface stratum's self-placed arm.

It agrees with the pre-note. The coder codes the lens's lost reach as BILATERAL, since B names the fact as an author-reported deviation; the pre-note had it UNI-A. That is a NOTE either way.

## Adjudication

Taken, in the fix-pass brief `briefs/fix-strata.md` on `embed/w3-briefs` @ `2d9f1df3c9`:
1. Pin the foot term.
2. Pin the circle's height.
3. Pin the hull rule and the stall it fixes by the head-cut counter, and correct the causal story.
4. Pin `inside_span`'s strictness, or argue it at the site.
5. Exercise the surface stratum's cylinder arm.
6. Make the code read the vertices' error, or correct item 3 with the argument.
7. The real placement in the heads row, or an honest double.
8. Guards for the measured claims; the taper's 1% slack bounded; the stand-down text.
9. The lens's lost reach, stated.
10. The README row and timings after the merges.
11. One home for the mean value, rounded outward (R2's pre-existing note).
12. Names that say the direction.
13. Small style.

Argued down:
- the Lipschitz order;
- concentric looseness;
- where `station_near` is asked;
- the README cell's length.

The fix pass is dispatched after the placement's fix pass lands, since it merges the fixed placement first.

## Fix pass dispatched (06:33Z)

The fix pass runs in `session_018u3gVJKKk79NRtmaA1dSTJ` (Opus, fresh), from the brief at `2d9f1df3c9`. It merges the fixed placement (`4ed2a9380a`), then main.

## Merged

2026-12-22, PR 9718, merge commit 78e26a0173, after R1 closed the delta at 6ec1163e24 with no MAJOR or MINOR. No row in either experiment (the second-reviewer experiment has concluded).
