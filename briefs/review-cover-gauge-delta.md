# Delta review: cover-gauge (PR 8493), the fix pass

You reviewed PR 8493 at the frozen head `161d091996`. The fix pass ran off the
adjudication of that review. This is its delta review. The rules of your
first brief hold (`briefs/review-cover-gauge.md`: work alone, message no
session but the orchestrator, never name your model, no trailer on a commit),
and `docs/prompts/reviewer-style-lane.md` still binds.

**The frozen head is `ca9604ce5d60e43de4a1d8c780503c04d2aeff1e`**
(`git fetch origin embed/cover-gauge && git checkout --detach ca9604ce5d`).
The code is at `189742f252`; `ca9604ce5d` adds only the unit row's fix-pass
section. The fix pass is `git diff 161d091996...ca9604ce5d`; the unit is
`git diff $(git merge-base origin/main ca9604ce5d)...ca9604ce5d`. Review the
fix pass closely and the unit as it now stands: the gauge's doors were
rebuilt (D), so the arithmetic you could not break at the first head is not
the arithmetic on this one.

The PR body is the author's account of the head; read it once, as a
hypothesis. The fix brief is `briefs/fix-cover-gauge.md` on
`origin/embed/w3-briefs` (lettered A to H): it is the adjudication, and its
last section says what was not taken.

## Claims to falsify

1. **Your first report, finding by finding** (a table): fixed, fixed in part
   (what is left), not fixed, or not taken (and whether the reason given
   holds). A fix that mints a fresh instance of the defect it closes is the
   finding this round exists for.
2. **The axes are read exactly (D1).** `Ellipse::gauge_at(θ)` reads the
   stored `u_ref·semi_u`, `v_ref·semi_v` and `point_at(θ)` and derives no
   centre; `Ellipse::gauge()` is gone; `extent.rs`'s `oval_middle` and this
   are one reading. Re-take your probe F: the lane says σ is within 2 ulps of
   b at `|o|` 3.7e4 and the reading within 8 ulps of a double-double truth.
   Is the reading at or under the truth, or only near it? Attack the new
   door: an ellipse whose stored references are not exactly unit or not
   exactly perpendicular (what do the constructors admit?), a base angle at
   a window's end, a window wider than a turn.
3. **The phase follows from what the caller hands over (D2).** `new(c, A, B)`
   reads from the centre (k = −1), `through(x, θ, A, B)` takes an angle and
   derives the unit pair (k = 0), one private constructor. Can a non-unit
   pair still reach the reading by any path? Is k = 0 right when `x` is a
   stored point a rounding off the ellipse, and by how much is the bound off?
4. **The cap (E, the lane's call).** An undecided determinant now yields a
   reading min'd with a distance from above (`|p − x|`, or `|p − c| + |A| +
   |B|` from the centre) so its high end is finite. Is each cap a true upper
   bound on the distance to the ARC the cover is of (not only to the whole
   ellipse), at `f64` and at `Interval`? Can the min ever lower the LOW end
   of a decided reading, or raise a low end above the truth? Does any reader
   take a near reading's high end (the lane says a `Lever` can)? Name it and
   say what it does with one. `no_cap` and `no_standin` each red on
   `an_undecided_determinant_reads_zero_from_below_and_keeps_its_decoration`:
   re-run both.
5. **What newly clears is pinned where it is read (B).** The two topo rows are
   red under `no_centre`; under `sigma_max` five topo rows are red. Re-run
   both mutants over the topo reader rows and name the reds. Is there still a
   ball the cover alone clears on this head that no row asserts?
6. **`holds_points` (C).** The lane's trace: every non-plane face's surface
   cover is met with the boundary hull, each edge hulled with its stored
   ends, so at every stored vertex the hull reads 0 whatever an ellipse piece
   reads; "an ellipse arc can reach it, but cannot move it; no row". Break
   that: a vertex `holds_points` asks about that is not an end of the edge
   whose piece reads the gauge, or a face whose hull is built another way.
   The second sweep (20 production sites, each with its enclosing function):
   spot-check five, and run a sweep of your own shaped differently.
7. **The sentences (E).** The condition `|x||y|/|x × y|` is in both docs with
   why every in-tree pair is perpendicular: is that structural on the head
   after D1 and D2, or still a convention? "0.0049" and "0.0096" asserted
   from both sides. The corrected equivalence claim.
8. **The tests (F).** F1's static row red under `gram_low` on any seed; F2's
   near-curve row (16 ulps of the scale) red under a 10% over-read below
   1e-8 (`over_tiny`): is 16 the rounding it stands for, and would a 1%
   over-read at 1e-6 go red? F3's long-window bound (16 ulps of
   `max(|p − x|, |x|, 41)`): where does 41 come from, and is the row bent to
   the fixture? The deleted `extent` stays-under fuzz: is it subsumed by the
   cover-level fuzz on every population it read?
9. **The mutant table.** Fourteen names on `189742f252`. Re-run by definition
   the two new ones (`no_cap`, `over_tiny`), `derived_centre` (whose meaning
   changed), and two of your choosing. `plain` is reported equivalent
   (squared): confirm or kill it. Add mutants of your own against the new
   doors: `through`'s derived pair negated; the cap taken from the centre
   where the base is a point of the arc; `gauge_at` reading `semi_v` for
   `semi_u`. Each survivor is a finding with the row that should have caught
   it.
10. **Public surface (D3).** `EllipseGauge`, `semi_axes`, `gauge_at` are
    `pub(crate)`, `coords` gone, `sigma` `#[cfg(test)]`. For each item the
    unit leaves visible outside its module, its production reader on the
    head. The PR body's list of what `embed/near-run` adds back: does that
    branch (read only) need anything the list omits?
11. **Filings (G) and the PR body (H).** The two new rows (the cone covered
    as its solid frustum, P2 M; `monotone`'s least eigenvalue, P4 E): each
    says what was measured and no more, band right by `work/README.md`, the
    first step written in. The re-worded vertex-fraction row matches the
    head. The body's gates line names its head; the reader table has
    `holds_points`; the spec deviations each say what was done.
12. **Nothing moved unsaid.** The lane: tour walk byte-identical to its merge
    base, 82 of 85; topo's seven reds a subset of main's eight, filed. Yours:
    spot-check four tour bodies with elliptic edges on the head against the
    merge base, and say what you compared. The hosted gate on `189742f252` is
    green (`gate ok`); the orchestrator reads it.

## Emphasis for the style lane

- `gauge.rs` whole, again: after D there should be one constructor path, one
  Cramer step, one spelling of the top. Is there?
- `gauge_rows.rs` and `held_arc_sweep.rs`: rows ported from your probes that
  restate each other; a bound stated as "N ulps" with no reason at the site.
- Comments that argue for the fix rather than state the invariant.

## Runs

As before: unique signal only. One `CARGO_TARGET_DIR` outside the checkout;
gate-profile builds with `CARGO_BUILD_JOBS=3`, one heavy build at a time;
long jobs `setsid`-detached and polled in the foreground. Continue your probe
branch or start `-delta` beside it; say which.

## The report

To the orchestrator by `send_message` (`session_018u3gVFQSECnnYvnvggrF2a`),
at most 120 lines, then end your turn. Never name your model. A verdict on
the ladder (APPROVE · APPROVE-WITH-FIXES · NOT-MERGEABLE-AS-IS · REJECT);
MAJOR / MINOR / NOTE findings with each claim answered, each MAJOR marked
DEMONSTRATED or BY-INSPECTION with its defect class; claim 1 as a table; a
`## Style` section in the style lane's form; the rubric; what you executed
against what you only read; wall-clock time.
