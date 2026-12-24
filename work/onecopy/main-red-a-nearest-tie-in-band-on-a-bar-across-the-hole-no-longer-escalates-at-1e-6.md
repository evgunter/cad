---
id: main-red-a-nearest-tie-in-band-on-a-bar-across-the-hole-no-longer-escalates-at-1e-6
kind: issue
title: Main red at eps 1e-6: since PR 6752, the plane-torus bar across the hole whose germ ends tie in band no longer escalates bool_join_nearest
status: closed
opened: 2026-11-11
priority: P1
cost: M
closed: 2026-12-24
---

Found by PCERT's nightly-reds lane (`pcert/nightly-slowset-reds`), in nightly 42965378060 (main `b2916558d9`). Red at ε 1e-6 only, where the row's tie lies in band. It was green in the nightly before (42761779270, `50cfcf499d`).

**What fails.** `sweep::all germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name` (`crates/sweep/tests/germ_plane_torus_frame.rs`): `T ∪ P: the tie escalates the ranking: None`. At 1e-6 the row expects every op to escalate `bool_join_nearest` as a join coincidence, because the two germ candidates' 3.2e-6 m tie sits in the band. The union now does not escalate it.

**Bisected, first-parent, at ε 1e-6:**
- green at `2459d705`, `eeb308be` (PR 6764);
- red at `cc58938c`, the merge of PR 6752 (`onecopy/first-pair-all-mutual`);
- also red at `8c65db4d`, `dd2dd683`, `b9b97c8d`, `2e4c44de` and main `019bed88`.

Decide whether the union's new outcome is right: a join that no longer reads the in-band tie, or a pairing that no longer reaches the ranking. If it is right, re-pin the row with the argument. If not, the first-pair change lost an escalation.

## Pinned (GREEN, 2026-11-14)

Still red on main `b363f5fa1` with the same message, `T ∪ P: the tie escalates the ranking: None`: the union returns `Ok`. `T ∪ P` is the first of the row's six ops, so the other five are unread. The bisect above was re-run at its boundary and holds: green at `eeb308be6`, red at `cc58938c0`. The nightly agrees: it passed on 11-10 (main `50cfcf49`) and failed on 11-11 (main `b2916558`).

The row is under `test_utils::pinned_red::row` at ε 1e-6 on that message (`green/eps-1e-6`). Take the pin off with the fix.

Reproduce: `CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p sweep --test all -E 'test(=germ_plane_torus_frame::a_nearest_tie_in_band_on_a_bar_across_the_hole_escalates_by_name)'` (under a second; take the `pinned_red` wrapper off the test to see the message).


## Closed: the union is right, and the escalation was one that the join did not need (`onecopy/nearest-tie`)

**What the matcher reads at 1e-6**, the same in all six ops: 16 germs at the bar's eight corners, matched in eight rounds, and every round is all mutual.
- **No germ has two partners in band.** A germ on `x ± w` has one partner. A germ on `y = ±w` has two, `0.35` and `3.5` round the arc's circle from it (chords of 0.55 m and 3.1 m). No reading there is near the band.
- **The 3.2e-6 m is between pairs that share no germ**: the chord of an arc on `x ± w` (0.554) against that of an arc on `y = ±w` (0.5540032). `first_pair` reads it to say which of the pairs joins first.
- So the two were never candidates for joining one germ, as the test's premise and this row's report had it. PR 6752's theorem (`an-argmin-by-decided-comparison-is-spelled-three-ways`) says that such a round has one matching in any order. A probe that committed each of the pairs first in turn gave one set of segments and one volume per op in all eight orders.

**The bodies at 1e-6** are the truth in all six ops: their volumes agree with a Gauss quadrature of the two solids, written apart from the kernel, to 2.1e-10 m³, and `germ_plane_torus_spiric` holds each to tier 3 and to sampled membership.

**What now pins an escalation that a matching rests on:** `topo`'s `boolean::join::in_band_partner_rows` runs the matcher on a real reduction, at a band wide enough that a germ has two partners in band, and at one where two pairs tie in band beside a germ that is not mutual. Each escalates, and goes red where the pick is freed. No public pose found reaches either: a zigzag that would put two of one section's ends in band is refused by the profile's own validation, since its apex stands as far off its neighbour's line as the two ends stand apart.

**The same loss elsewhere:** PR 6752 freed a reading at `first_pair` alone. Its change in `link.rs` stops on more readings than before, and not on fewer.
