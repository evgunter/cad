# Fix pass: cover-gauge (PR 8493), the adjudicated review

Frozen head reviewed: `161d091996`. Verdict: NOT-MERGEABLE-AS-IS on one
mechanical blocker (A); with it fixed, APPROVE-WITH-FIXES. The reviewer could
not break the arithmetic. Probe branch (port rows from it; every mutant is an
env switch `REVIEW_MUTANT=<name>` read once in `gauge.rs`):
`embed/cover-gauge-review-a750db` @d43071911, probes A–G as `review_probe_*`.

Standing discipline: `docs/prompts/implementer-discipline.md`. Every mutant
BUILT, red by row name, tree diffed clean after. No main-certified body may
refuse on the head. Long jobs `setsid`-detached and polled in the foreground;
gate-profile builds `CARGO_BUILD_JOBS=3`; your own target dir outside the
worktree. Every timing quoted with its cargo profile.

Items are lettered; the report answers each by letter (done / not done and
why). "Your call" means decide and say what decided it. If a premise below is
wrong on the tree, say so first and do not build on it.

## A. The lint gate (first commit, alone)

`scripts/gates/bare-rounding-sites.tsv`: `held_arc_sweep.rs` (test) 2 → 4.
Then `scripts/run-gates.sh` on the NEW head, and the PR body says which head
it was run on. Any reviewer row you port that uses `f64::EPSILON` moves the
same census line in the commit that ports it.

## B. What newly clears is pinned where it is read

With the centre-held gauge zeroed (`no_centre`), 86 of 86 topo reader rows
stay green: the two re-spelled rows moved their balls to where the gauge
reads under the radius, and the old balls ((0.5, 0.025), (1.0, 0.45)), which
the cover now clears by itself, are asserted nowhere. Add a topo row at
reader level asserting the cover alone clears them, red by name under
`no_centre`, in the fast set of the crate that reads it. The must-refuse side
is already pinned there (`sigma_max`, four rows): name those rows beside the
new one in the PR body.

## C. The reader table

`topo::cover::holds_points` (callers in `cover.rs` and `wedge_reach.rs`) reads
a cover's near distance and is missing from the table; its direction is the
other one (a LARGE reading drops the cover, and on a plane face
`wedge_reach::held` panics). The reviewer traced it to sphere/torus surface
covers and plane-face hulls and expects no verdict to move. Add it with its
direction and that trace, and say in one sentence whether an ellipse arc's
cover can reach it on any path; if it can, a row. Say also what your sweep
pattern could not match that let this one through, and run a second pass
shaped at that gap.

## D. The gauge's doors

1. **Axes read exactly.** `Ellipse::gauge_axes` rebuilds A and B by
   differencing three evaluated points; an arc-held ellipse far from the
   origin then carries ulps of `|anchor| + a` in B (probe F: σ reads 6.6e-8
   relative ABOVE the true least semi-axis at `|o|` 3.7e4, a 20, b 2e-5).
   The ellipse holds `u_ref·semi_u` and `v_ref·semi_v`. Read the axes from
   those; only the base point is a point of the arc. If something forbids
   that reading, say what, and then state the over-read at the site. Either
   way `extent.rs`'s `oval_middle` and this are one reading, not two.
2. **The phase is not taken on trust.** `through` admits any `(T, T)` as the
   phase and holds k at 0, so a non-unit pair is a scaled ellipse read with
   the wrong denominator; `new` passes a phase it does not mean and
   overwrites it. Make the unit pair follow from what the caller hands over
   (an angle, or a constructor that cannot be given a non-unit pair), with
   `new` and `through` each saying only what they mean.
3. **Nothing public without a reader on main.** `coords` has no caller and no
   row; `sigma` is public for a branch. Neither is public here unless a
   reader on main exists (name it). The PR body's near-run note lists what
   that branch will add back with its own rows. If `coords` stays in any
   form, it and `distance_below` take one Cramer step, not two with
   different degenerate behaviour.
4. **One spelling of the top.** `gram_top` and `semi_axes` are kept apart by a
   comment telling the reader which to call. `semi_axes` reads the top
   through `gram_top` (or the reverse); the comment goes.

## E. Sentences stronger than the measurement (fix the code or the sentence)

- `semi_axes`' "cancels at no angle": the cross product cancels as the pair
  nears parallel (ulps × `|x||y| / |x × y|`; probe C: 5.4e-7 m on 4.5 at
  condition 1.7e9; your own table reads +1.8e-7 relative at shear 3). State
  the condition in the function's and the type's doc. The slack for it lives
  in the test only; and nothing goes red if a caller hands a sheared pair, so
  say at the claim site why every in-tree caller's pair is orthogonal
  (structural for `Arc`; after D1, structural for the ellipse too).
- "The stand-in determinant alone removed: equivalent" is false at `Interval`
  (probe G: decoration `Def` at the head, `Trv` under the mutant, and a near
  reading whose high end is `inf` where the annulus alone is finite). Correct
  the claim. Then your call: either the undecided determinant yields a
  reading whose high end is no worse than the annulus's, or the near
  reading's doc says its high end bounds nothing and names that no reader
  takes it. Pin whichever with probe G as a row.
- The doc numbers ("0.0049", "0.0096") are asserted from above only: assert
  them from both sides or drop them from the doc.
- Two doc lines past the wrap (`cover.rs`, "…a meet and a hull fold their");
  `segment_range`'s doc sits on `chord_near` (older; drive-by).

## F. Tests

1. `gram_low` is caught by `an_arcs_near_reading…` on some seeds only (not on
   the reviewer's). A mutant's catch is a witness you can write down: a
   static fixture row, red by name under `gram_low`.
2. The upper slack `1e-12 × (a + |p − c| + |c|)` passes a 10% over-read of a
   site 1e-9 off the curve. Bring the slack to the rounding it stands for
   (ulps of the scale, the count stated with its reason at the site), or add
   a row for sites near the curve whose bound is relative to the distance.
   Show the row red under an over-read of that size.
3. The long-window reading (probe A): at `f64` a whole-turn window of an
   ellipse with a = 2.2e7 anchored 41 m out over-reads its own arc by
   9.6e-9, which is ulps of `|p − x|` and so within the stated convention.
   The regression row reads short windows only. Port probe A's long windows
   as a row whose bound is that rounding, stated (so a change that makes it
   worse than ulps of `|p − x|` goes red), and put one sentence in the
   arc-held doc saying which length the rounding scales with.
4. Port probes D and F as rows where they pin something the suite does not;
   after D1, F should read at or under the truth: assert that.

## G. Filings (grep the owner's directory first; `work.py territory --files -`)

- **A cone's surface is covered as its solid frustum**, so a point inside the
  cone reads 0 however far from the surface; `Net` and `Convex` read 0 inside
  the hull's box by construction. Same class as this unit's row. File it on
  the slate that owns the cover, P2, cost M, with the first step written in:
  which body, if any, a reader refuses for it.
- **`topo/src/injective.rs`'s `monotone`** reads the least eigenvalue of a
  symmetric 2×2 as the mean less the root, at `Interval`, decided positive:
  the cancelling shape this unit removed elsewhere. It loses power and
  certifies nothing wrongly. Do NOT edit `injective.rs` here (two lanes are
  mid-flight in it): file it on EMBED's slate, P4, cost E, with the stable
  form and where the mutant rows would go.
- **The vertex-fraction row**
  (`work/embed/the-gauge-reads-a-station-near-an-ellipses-vertex-at-a-fraction-of-its-distance.md`)
  names `Gauge::distance_below` and `Locus::distance_below`'s join, both gone
  here, and its looseness now reaches every reader of the cover. Re-word it
  to the head's names and say so.
- **GERM's open row** (the greatest semi-axis spelled in `harmonic.rs`,
  `speed.rs`, `cover.rs`): add that `harmonic_sup(a, b)` is `semi_axes(a,
  b).0` to the letter, and that the shared reading now lives in `geom::cover`,
  a consumer; where it should live is that row's question.

## H. PR body

- The gates line with its head (A). The reader table (C). The equivalence
  claim (E). Public surface as it now is and near-run's list (D3).
- Spec deviations the review found unreported: the public `coords`/`sigma`,
  the stale vertex-fraction row, the census line. Each now says what was done.
- Hosted run 47643517387 on `161d091996`: `test (kernel)` red on
  `curves_elevation_conditioning::high_degree_clusters_elevate_within_their_measured_envelope`
  at `CAD_FUZZ_SEED=0x28ab2acd993deb15`, NURBS's open row
  `work/nurbs/elevation-past-degree-ten-agrees-to-1e-11-with-no-bound.md`;
  not this unit's code. Add this run and seed to that row as evidence.
- Send me the body as a file path; do not PATCH it (its review is out).

## Not taken

- A NaN or overflowing determinant at `f64` (reviewer's n3): the covers
  screen finite data at construction and the subnormal side under-reads. One
  sentence at the site on what an overflowing `|A||B|` reads is enough; no
  row owed.
- Base-point dependence of 6–10 ulps of a (n4): inside rounding; recorded.
- The gauge constructed twice per reading path (`Near::Chords` and
  `HeldArc::range`): your call; if you leave it, nothing is owed.
- A locus with a piece that has no cover now reads 0 where it read the
  gauge: needs a non-finite datum; recorded.
- `speed.rs`'s `gram_max` stays apart, as ruled.

## Report (≤100 lines)

Per letter: done or not, with the row or mutant that shows it. The mutant
table re-run on the new head (the reviewer's twelve, with any that D retires
said so). Before/after on the same populations as your first report (tour
walk against main: no body moves; say the base). Timings of added or edited
fast-set rows alone, gate profile. The new frozen head, then HOLD: no push
after you name it. What you ran and did not run.
