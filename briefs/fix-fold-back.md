# EMBEDCHART — fix pass: fold-back (PR 8073)

You are the **fix-pass implementer** for PR evgunter/cad 8073, branch
`embedchart/fold-back`, reviewed at head `7d874f5564`. Both reviewers
returned **APPROVE-WITH-FIXES**, with no false certificate at that head.

Read first:
- `briefs/trace-then-fix-common.md` (same branch): mechanics, local-run
  limits (dev profile at opt-level 1; release builds run out of memory)
  and PR conventions;
- the PR body and its diff.

Reviewer probes, take what you need:
- `origin/embedchart/fold-back-review-A` (`c7fc422cb0` rows,
  `ad41aafed9` `review-A/muts.py`);
- `origin/embedchart/fold-back-review-B` (`5704fe4d58`).

Land probes as proper rows with names that say what they pin. Do not
land `probe_`/`review_` names or mutant switches.

## Fixes (all required)

1. **Merge `origin/main`** with a merge commit, never a rebase.
2. **The unclipped fall-through (both reviewers; A MINOR, B MINOR-3 and
   Siblings, demonstrated on a local merge with 8052).** `graph_read`'s
   final `Some(Ok(Graph { …, Alone }))` is unreachable for a stops row
   only because every arm above it returns. Two things reach it:
   - dropping `through_of`'s `if stops && conic { Structural }` (A's M11,
     B's M15: survives every row). It carries soundness weight;
   - PR 8052 (node-corner, in its fix pass): a curved `O` decided onto the
     face side returns `run = None` and falls through. On B's local merge,
     `probe_b_curved_other_advancing` goes red: `R` holds the face point
     `(1.002, −0.02)` past the column.

   Add a `th.stops` guard on the fall-through (refuse, or clip `R` at `V`'s
   column where the clipped reading is argued), so the invariant does not
   rest on every arm returning. Pin `through_of`'s `stops && conic` refusal
   with a row that goes red without it, and pin the guard with B's curved-
   `O` fixture (written so it reaches the fall-through at this head, e.g.
   with the guard's mutant). Restate `through_of`'s doc sentence (B S10)
   so it says plainly that this refusal is load-bearing and why.
3. **The band between `O`'s column and `V`'s (B MINOR-1, demonstrated).**
   `R` is clipped at `vc.hi()`, but `on_vertex` decides `O`'s near end only
   to within the band of `V`. With `O` vertical at `u = 1 + 1e-11` the
   fold-back leaves out the face point `(1 + 5e-12, −0.01)`
   (`probe_b_o_a_band_past_the_column`). Clip at the hull of `vc` and `O`'s
   near column (or another sound bound), and land B's probe as a row.
4. **Unit rows for the guards that only the slow body rows pin (A, B
   MINOR-2).** Per-PR CI runs the slow set only when a diff edits its file,
   so these must be unit rows:
   - the zero-step branch of `stays_behind` (A's M4, B's M1), on `u` and on
     `v`, in a fixture where the corner cannot fall back to one run over the
     other axis;
   - an undecided step (sub-band advance) refused (A's M5, B's M3): land the
     sub-band probes;
   - a non-point `vc`, so an interval clip is told from a float clip (B's
     M10), and the zero test told from "straddles zero" (B's M4);
   - the vertex at the edge's finish (A's M2): land A's two finish rows.

   Re-run every reviewer mutant (A M1–M7, M11; B M1–M15) and the PR's own,
   and list each result in the PR body. Where one survives as a stated
   defence (`at_end` with the "held" check, `no_other_copy`,
   `!th.corner.run`), say so in its doc with the argument; where it is
   load-bearing, pin it.
5. **The "no wall beside" check (A MINOR, B S4 and S7).** The reviewers
   disagree on why it cannot go red: A says `graph_beside` refuses every
   wall on a non-harmonic chart and every stops row is non-harmonic; B says
   a wall over `E`'s columns cannot reach past `V`'s column. Read both,
   state the true reason in `graph_read`'s doc and the PR body, and either
   make `a_fold_back_refuses_where_a_wall_stands_past_the_vertexs_column`
   a row that can fail for its guard or rename it to what it pins.
6. **Docs that rotted under `stop` (A Q4, B S5, S11).** `monotone_run`'s
   closing comment, `alone`'s doc and `BesideRun`/`graph_beside`'s "the run
   passes both column ends", the "held" comment ("not load-bearing"), and
   `curve_onward`'s "on the charts read today". Make each say what is true
   now. Shorten `graph_read`'s soundness paragraph to the load-bearing legs
   (A Q2, B S4), naming the `through_of` refusal and the new guard.
7. **One spelling.**
   - `stays_behind` and `line_onward` both compute `O`'s advance and decide
     it at `SELF_INTERSECTION_COLUMN` (A Q1, B S1): one home, with the sign
     as a parameter. 8052 adds a curved third (`leaves_curve`); leave that
     to its merge but make yours the one it can call.
   - `monotone_run`'s `at_end` against `curve_onward`'s `at_vertex` (B S2):
     one predicate, with the `offset == 0` check stated.
   - `present_wall`'s literal `false` stands in for
     `!chart.extends_past_span()` (B S3): pass the real value or assert
     the tie.
   - The fold-back's `t` pick and `Graph` literal repeat the one-run return
     (B S8): share them.
8. **Scope, said truly (B NOTE-5).** `extends_past_span` is false for
   `IsoArc`, `Fitted`, `General` and `Projected`, so the fold-back reads
   more than "a projected row". Say so in the PR body and the row, and run
   one fixture of a non-projected stops row (an `IsoArc` or a fitted row)
   through the fold-back.
9. **Disclose what is not done (A Q6, B S12).** A turn-shifted copy of `E`
   reaching `V` is never folded back (`at_end` requires `offset == 0`):
   a missed certificate. File it as a row (P3) unless it is a one-line fix.
   Say in the PR body that the body rows are in the slow set and that the
   new unit rows are what per-PR CI sees.

## Coupling

PR 8052 (node-corner) is in its own fix pass. Fix 2's guard is what makes
the two compose; say so in the PR body, and name `graph_read`'s
fall-through and `stays_behind`/`leaves_curve` as the conflict sites.

## Done

- Fixes 1–9 in, pushed to `embedchart/fold-back`; the PR body updated with
  each fix, the mutant table, and the census before and after (no
  Embedded→Refused, no Crosses→Embedded).
- CI red only where main is red: list those failures by name.
- Report back with the head and anything you could not do.
