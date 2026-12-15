chord-lens-cut: second fix list done, pushed. Head 24f45829cb, FROZEN. Hosted CI is queued on it; I'll send its gate ok result when it lands.

Commits since dc7151ffdb:
- 17ad… F1–F4 (the "non-circle foot is the proved root's" commit)
- b60e221e68 merge of origin/main
- 24f45829cb Cargo.toml: main also added bvh to mesh; now one entry, naming both readers

F1. lens.rs foot_on: a non-circle carrier's foot is now geom::one_foot::with_reads + one_foot::search(reads, p, seed = chord middle, hold = chord's span, band, SESSION_BOX_EXTENT as the rounding reach, per search's doc for a caller holding only a band), and only FootSearch::Root(root) counts, as root.candidate(), the root inside the bracket the search proved. End, Unproved and Farthest are no foot. I did not widen geom.
- Why not Foot::on_carrier: it certifies a parameter only for a point within band of the carrier (On { t, reach }); a lens point is off the carrier and reads Off, with no t.
- The circle arm keeps Curve3::nearest.
- Rows unchanged; the ellipse-rim rows (oblique-cylinder pockets, elliptic cap) pass on the new foot.

F2.
- Docs: lens_region now says the condition is the rule and the region is a cull derived from it, an axis-aligned box, so a read by the box alone would turn with the frame. The module doc's cost paragraph says the same.
- New row lens::tests::a_point_the_region_holds_past_the_sagitta_is_in_no_lens, on the unit disc's top face with a quarter-turn chord. The point under the arc's middle 1.5·sag outside the arc is held by the region, reads folded and has its foot inside, so (3) alone excludes it. The point 0.5·sag inside stands in the lens. Dropping (3) from the read alone reds this row (measured).
- The rod-at-60° doc in the_lens_finds_no_point_on_faces_that_mesh_right now says what the row holds: no cut at any δ; with (3) gone from both the read and its region, the rod's chords are cut (measured earlier: that mutant reds it).

F3.
- Row lens::tests::a_chords_region_holds_every_point_within_its_sagitta_of_its_arc, the cull's own claim, written as an enumeration rather than a seeded draw because its content is an edge-value table: 9 places along each arc × 26 cube directions × a sagitta's step. Circle arm on the disc's rim at 1/8, 1/4, 3/8 and 1/2 turn; cover arm on the ellipse of a rod cut 60° to its axis at 0.03, 0.06 and 0.125 turn. 1,638 points.
- Halving the circle reach (2·sag → sag) reds it; halving the cover reach (sag → sag/2) reds it (both measured).
- Allowance scale: the region's allowance is now k·(s + r)/(1 − k), with k = rounding_allowance(1), s the largest coordinate norm over the arc box's farthest corner and both chord ends, and r the reach. The doc derives it: the read's allowance is k·max(|A|, |B|, |P|), with |P| ≤ s + r + a, so a ≤ k·(s + r)/(1 − k), and the region's allowance bounds the read's.

F4. No new refusal. faces_read's AnalyticRow::of(body, fk, surface) is the same call, with the same arguments, that the chord pass's lattice read makes before the lens for every routed non-plane face. Every non-plane face that routes is Lane::Trimmed. rule_sides, inside tighten, calls FaceLattice::of → ChartRow::of → AnalyticRow::of(...)? for every Trimmed face on each edge. So any refusal of AnalyticRow::of on a cylinder or cone face would already be raised in tighten, before cut runs. A face whose route refused (lane None) is skipped by both. A comment at the call says so. No body that meshes at base can refuse there (inferred from the call graph, not by a body).

F5. Merged origin/main (merge commit b60e221e68). Two conflicts, both kept both sides:
- .config/nextest.toml: main's new slow entries (snowman, stl ×2, geom-brep polygon_orientation) and my three lens rows, comments included;
- crates/mesh/src/planar.rs module doc: main's TrimLoopOrientation sentence and my lens sentence.
work/tesslane/log.md merged clean. Then crates/mesh/Cargo.toml had bvh twice (main's read added it), now one entry.

RAN at 24f45829cb (local, debug):
- cargo clippy -p mesh --all-targets --all-features -D warnings: clean.
- scripts/run-gates.sh: exit 0.
- cargo nextest run --profile ci -p mesh: 462/462.
- cargo nextest run -p mesh (slow set included): 568 run, 568 pass, 4 skipped. The d9 pair is now green, from main's re-pin.
Mutations above were run at the pre-merge commit 17ad…; the merge touched no lens code.
NOT RUN: sweep at this head (last run was at dc7151ffdb: all 28 release reds identical at base); pncad-py beyond what CI runs.
Housekeeping: the disk filled mid-run, so I deleted the two scratch worktrees' TARGET dirs (build output only). The worktrees /home/user/chordlens-base and /home/user/chordlens-head are still there.
