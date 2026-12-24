# PR 10228: blind correspondence coding (reviewers A and B)

Sources: protocol.md, A.md and B.md only. The code was not opened, so nothing here rules on which reviewer is right.
Both verdicts: APPROVE-WITH-FIXES.

"DEMONSTRATED" means the reviewer ran or computed it; "BY-INSPECTION" means read only. "Unlabelled" means the report gives no severity.

## 1. Findings

| # | Finding | A severity | B severity | A established | B established | Coding |
|---|---|---|---|---|---|---|
| 1 | `is_notch`'s conic test on the SHARED edge has no row (dropping it stays green) | MINOR (1) | MINOR (3) | DEMONSTRATED | DEMONSTRATED | BILATERAL |
| 2 | `is_curved` in `is_notch` has no row (dropping it stays green) | MINOR (2) | MINOR (3) | DEMONSTRATED | DEMONSTRATED | BILATERAL |
| 3 | Doc of the no-notch row lists two own-edge cases the body lacks | MINOR (2) | MINOR (3) | BY-INSPECTION | BY-INSPECTION | BILATERAL |
| 4 | The conic test on the OWN edge is not needed by the argument given for it (source doc per A, PR body per both) | style ("matters most") | MINOR (3) | BY-INSPECTION | BY-INSPECTION | BILATERAL |
| 5 | Stale "torus notch" text at `Presentation::Pair` (`injective.rs:4608`) | MINOR (3) | MINOR (4) | BY-INSPECTION | BY-INSPECTION | BILATERAL |
| 6 | Tracker row's title still says the notch reads only a torus wedge | MINOR (3) | MINOR (4) | BY-INSPECTION | BY-INSPECTION | BILATERAL |
| 7 | The partner along the continued conic is refused by some gate other than the piece checks, so it is no witness for the reason given | NOTE (7) | MINOR (2) | DEMONSTRATED (gate not identified) | DEMONSTRATED (gate: partner is `Structural`) | BILATERAL |
| 8 | `is_notch` returns `Option<bool>`; its caller treats `None` and `Some(false)` alike | style | style | BY-INSPECTION | BY-INSPECTION | BILATERAL |
| 9 | Row and tracker call a pose a "true crossing" that does not cross | not raised | MINOR (1) | - | DEMONSTRATED | UNILATERAL B |
| 10 | Stale text at `through_of` (`injective.rs:12093`): cap justified by a wall image's `v` only | not raised | MINOR (4) | - | BY-INSPECTION | UNILATERAL B |
| 11 | Stale text at `reading_in` (`injective.rs:15255`): "read alone or not at all" | not raised | MINOR (4) | - | BY-INSPECTION | UNILATERAL B |
| 12 | `notch_apart`'s one-shared-edge test has no row (removing it stays green) | not raised (cites the test as sound) | unlabelled (under claim 4) | - | DEMONSTRATED | UNILATERAL B |
| 13 | 75 table pairs overlap at first order only and do not meet, so the table pins a limit a later order-two reading would redden | not raised | NOTE (1) | - | DEMONSTRATED (computed) | UNILATERAL B |
| 14 | PR is a draft: "gate ok" is green with every test job skipped | not raised | NOTE (2) | - | BY-INSPECTION (CI state) | UNILATERAL B |
| 15 | Must-refuse rows do not assert why they refuse; reasons written from the design | not raised | style ("worth most") | - | BY-INSPECTION | UNILATERAL B |
| 16 | Another ellipse fixture beside `ellipse_wall` and `ellipse_rim` | not raised | style | - | BY-INSPECTION | UNILATERAL B |
| 17 | `present_notch`'s doc is overlong and runs two arguments together | not raised | style | - | BY-INSPECTION | UNILATERAL B |
| 18 | The table omits nearly tangent cylinders, where `Pose::meet` is not valid | NOTE (4) | not raised (fuzzed the poses) | DEMONSTRATED (benign today) | - | UNILATERAL A |
| 19 | "A conic" is decided on the 3D carrier, not the chart row read; nothing ties the two | NOTE (5) | not raised | BY-INSPECTION | - | UNILATERAL A |
| 20 | The surface-kind restriction has no row (admitting a cone stays green) | NOTE (8, "as expected") | not raised | DEMONSTRATED | - | UNILATERAL A |
| 21 | Fixture `enum On` shadows injective's own `On` | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 22 | `rim()` hand-pairs a 3D ellipse and a harmonic row, with no agreement check | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 23 | Two-pieces row: `rising` always true, `XLo`/`XHi` arms probably never taken | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 24 | Two-pieces row samples three circles, not the cell's corners, with a 0.02 rad margin | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 25 | The tee's volume check eases as `volume_pad` grows | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 26 | Disclosed narrowings (tangent partner within about 4-10 degrees; order-two parting) are not scheduled | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 27 | "One 5 degrees away is refused" (PR body) is asserted by no row | style | not raised | BY-INSPECTION | - | UNILATERAL A |
| 28 | The "non-conic own edge" row changes carrier and chart row together | style ("fine, noted") | not raised | DEMONSTRATED (mutant shows which bites) | - | UNILATERAL A |

Coding choices:
- Confirmations are not counted as findings: A's NOTE 6 and the mutant-table part of its NOTE 8; B's NOTE 3; both reports' "claim holds" lines.
- Row 7 is joined because both saw the same pose still refuse with either piece check removed. A cites `past_read`'s bullet and B cites `injective.rs:23750`; whether those are the same text was not checked.
- Rows 5, 6, 10 and 11 are one class (stale "torus only" text) split by site, since A named two sites and B four. Joined as one, the class would be bilateral: total 25, bilateral 7, unilateral to B 7.
- Row 15 generalises rows 7 and 9; it is kept apart as a separate recommendation.

## 2. Counts

| | Total | Bilateral | Unilateral A | Unilateral B |
|---|---|---|---|---|
| All findings | 28 | 8 | 11 | 9 |
| MAJOR | 0 | 0 | 0 | 0 |
| MINOR (either reviewer) | 10 | 7 | 0 | 3 |
| NOTE | 5 | 0 | 3 | 2 |
| Style | 12 | 1 | 8 | 3 |
| Unlabelled | 1 | 0 | 0 | 1 |

Bilateral findings are placed by the higher of their two severities.

## 3. Divergences and contradictions

Severity divergences:
- Row 4: A style, B MINOR.
- Row 7: A NOTE, B MINOR. B names the refusing gate; A says it is unsure which gate refuses.

Contradictions:
- **Row 9.** A praises "real must-refuse poses that redden per piece" and says refusals are "stated plainly and proved true". B says the row's "true crossing" does not meet, and that neither pose that reddens a check in that row is a wrong certificate. A's run results do not conflict with B's: A confirmed that the mutants go red and checked `Pose::meet` on the 1,296 table pairs, and does not report running its oracle on this pose. The conflict is over what the poses are.
- **Rows 10, 11 (extent, weaker).** A counts "two 'torus' leftovers"; B lists four sites, both of A's among them.

No contradiction on the main result: both report no wrong certificate and no hole in the cover.

## 4. Tally candidates

**None.** Neither report raises a MAJOR, so no finding meets rule 6(a).

Fair-pair note (rule 6(e)): B says its time limit stopped `sweep`'s torus body rows. Whether that makes the review truncated is for the orchestrator; it changes nothing in the tally.
