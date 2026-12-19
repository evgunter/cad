corner-readings, round 11, step 3: hosted, on the state as pushed. That is the prototype 86914329a, with CORNER_MODE=encl and SLACK2 forced on in probe commit 653642c43; shard 0 and the eight bodies ran on 87ade8744, which also makes every reflex-corner test end by listing every leg's verdict, so every pin is read and not just the first.

SLOW SET, default ε, all 6 shards read, against main's lists:
- Shards 1, 2, 3, 5: identical to main.
- Shard 0: identical to main for every test except the reflex-corner ones, whose failures here are the survey's own. The survey shows nothing refused that main doesn't refuse; newly embedding is the bar ∪/− mirrored at Interval.
- Shard 4, new against main, exactly two:
  - a_cone_top_against_a_box_edge_across_its_apex: 28 of 30 legs refuse, as traced in step 1 (the 1-ulp strip at the outward end of the turn, then the exact reach).
  - a_wedge_through_a_collar_holds_beside_the_seam. Read past its first pin by running it locally with every leg printed:
    - f64: embedded in all 5 poses;
    - Interval: as built, turned and 100 units off refuse, Departure 1v11/7v7 e20v1; mirrored and ×1.1 embed.
- Nothing main passes is read as crossing, and none of the soundness guards fail. The three ball guards pass in step 2's local runs too.

THE EIGHT BODIES, every leg read:
- Hosted at default / 1e-6 / 1e-12, 115 reflex legs each: NO refusal main lacks, and NO pinned refusal left at any of those ε.
  - Newly embedding: the bar ∪/− mirrored at Interval, at every ε. At 1e-12 also the coaxial seam at Interval (A ∪ B: 100 out, mirrored, turned; B − A: all 5 poses) and the vertex on the face ∪/− mirrored at Interval.
  - The non-reflex five pass at all three ε: cone through its axis, cone wedge past a half turn, cylinder tee, cut rod with stub, revolved ball.
- Locally at 2e-13 (the workflow has no 2e-13): 81 legs embed as pinned, 28 of them newly (main refuses them); 1 pinned refusal remains (notched T − P mirrored at Interval, as main). No new refusal. The failing tests are a subset of main's at 2e-13:
  - vertex and bar at Interval fail in their build, as main;
  - the tee and the cone wedge, as main;
  - the rod ∪ mirrored refuses on 7v3/8v3 e7v3, the same leg and pair as main;
  - the seam tests that fail on main pass here.

SUMMARY OF THE PUSHED STATE against main: on everything I ran, the only refusals main lacks are the cone top (28 legs) and the wedge–collar at Interval (3 poses). Gains: every reflex-corner leg embeds at default/1e-6/1e-12, plus 28 legs at 2e-13.

Aside, candidate 2 (CR_SEAMSTART) on the wedge–collar, run locally because 2 does not hold: it flips the failure. Interval embeds in all 5 poses, but f64 refuses in 4 (as built, turned, 100 off, ×1.1: Departure 1v11/3v3 e21v1); only mirrored embeds at f64. Not traced.

Nothing is running. Probe branches added: oneround/corner-readings-probe-proto-{0..5}, -proto-e8-{default,1e-6,1e-12}. The probe worktrees are ~/.local/share/cad-work/corner-readings/{proto-wt, hosted-wt}. Nothing was pushed to the unit's branches.
