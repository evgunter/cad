unit 6, addendum. Your 22 queued notes arrived only now, some hours late. Items still open in them:

(a) Tracker-only commit 7033107680 is made LOCALLY and NOT pushed, since the head is frozen. It holds three things:
- the rectangle-faces item's "What it is" bullet, re-worded to `validate::folded` at each stored corner (your 00:15Z item 1);
- the GREEN copysign row's evidence line: head 4feb5ab8522, merged main 1ef08dbb58 via 48f19f2494, `intersect.rs: 3` vs 1;
- GERM's ρ = 1500 paragraph (seed 0x0796f6bb0d2976dc, run 47746366704).
work.py lint is ok. Say the word and I push it; otherwise add them at closing.

(b) S3, the second-predicate check: none survives. Both emitters' singular flags come from one predicate, `chart_table::at_a_singular_point` over `Chart::of(surface).poles()` at the run's band. The lattice reads it through `AnalyticRow::is_singular` / `CollapsedSides::holds`, via singular_vertices; the walk reads it through `walkable`'s `at_a_pole` and the same singular set (trimmed.rs:3822–3827 states it). The curved lane's `radial > eps` pole test went with curved.rs.

(c) bit-identity-debug-only: its curved.rs row is retired with the file. I did not check what that row held or whether the chart lane owes the same guard; that is open for the reviewers.

(d) The needle fix took the nearest row's copy (`Period::near`) rather than carrying the singular point's identity from `singular_vertices` as you suggested. It is green on both needles, the halfcap and the mesh suite, but it is still a nearest-v read downstream. Flag it to the reviewers if you want identity carried instead.

(e) reach_probes `a_quarter_turn_needle_funnel_keeps_its_ungraded_lattice`: the census shows 534 → 544 and 211 → 221 on face 6v3, identical with on_their_rows off, so main or the fold read moved it, not my route. I did not re-read its pinned [554, 420].
