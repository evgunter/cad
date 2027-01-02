# Review of PR 11952 at 4c15adccde

## Verdict: NOT-MERGEABLE-AS-IS

Two MAJOR, three MINOR, five NOTE. The saving is real (21 s to 0.5 s on a leaf of mine), and on everything
the kernel's suites ask for the two searches agree. But on smooth curves, with no box at all, the new
search can hand back **another foot**, or none, where the old one answered. Both come from one cause: the
start is an estimate, and the search neither goes below a start that fails nor past the first gap.

`file:line` is at the frozen head. Line numbers in `one_foot.rs` are `crates/geom/src/curves/one_foot.rs`.

## MAJOR

**M1. Another foot than before, with no sign of it.** `one_foot.rs:550-563`. DEMONSTRATED
(`p7_pinned_smooth`, `p7_population`).
One-span cubic, domain `[0, 0.10421207796803905]`, control `(0,0) (1.0032276071656778,1)
(-0.003227607165677914,1) (1,0)`, weights 1; point `(-0.2418702652818167, 0.912919850893769)`, no box;
seed 0.0307192456092423.

| search | `settle_foot` | reach |
|---|---|---|
| `f64` | 0.030712262950 | 1.6e-4 |
| `Interval`, before | 0.030712262950 | 1.5e-10 |
| `Interval`, now | **0.052476780560** | 7.2e-14 |

The iterate stands beside a foot near the centre of curvature, where the residual's slope is small, so
the start is the 38th width of 48. That bracket holds three roots and is proved; the next narrower one is
not, so the walk down stops. The bisection then falls to another root, and the second bracket about *that*
one is narrow. So the reach says nothing of the foot that was left. `seek_foot` and `Curve3::foot` hand on
the same new place. Both runs answer "found", so the record does not part (by reading, `FootRead::Found`).
The body says of a gap that "it is a proved bracket all the same, with a longer reach", and that none of
the three "can give a foot that is not one". The first is false here. The second is true and hides this:
it is a foot, and not the one asked for. In long waves (`wave(1000.0, ..)`, `wave(100.0, ..)`) it happens
more: 4 of 400 points at a centre of curvature, domain from 1000; of 12 cases that
`p7_callers` drew where the searches part, `settle_foot` admits another foot in 4 at ε 1e-6, 3 at 1e-9 and
none at 1.37e-12. In three that I read, `Curve3::foot` gave its seed back where it had given a nearer foot
before (gap 0.055 before, 0.075 now, in one).

**M2. No foot where there was one, and not only at the widest widths.** `one_foot.rs:551-555`. DEMONSTRATED
(`p7_population`, `p7_lanes`, `p7_callers`).
Where the first width fails, only wider ones are tried. Where the start overshoots, a narrower bracket that
is proved is never asked for. In 126,000 searches, 46,316 of which the old one ended on a root, 43 refuse
now; 16 of them have no box in the point or the curve. The starts of the 43 run from the 28th width to
the last, and 30 of them are below the last. One, an ellipse, no box, no hold, `q = (0.019809314986008353,
-175.11688529811914)`: before, a foot at 0.85189514707 with reach 5.0e-8; now `Unproved`, from a start of
index 31, half a microradian wide.
The body has no such case. Its first item says that a gap costs a wider bracket, and its second names only
"the widest brackets". The refusal reaches the callers: `settle_foot` and `seek_foot` go from `Ok` to
`Err(Unproved)`.
How often: my points are drawn about centres of curvature on purpose. Aimed there, with no box, 60 of
21,167 draws lose an admitted foot; `f64` finds the old foot in 7 of the 60, so there the lanes part.
On generic points, and points on or near the curve, I saw it once in some 54,000.

## MINOR

**m1. At a corner the new search does some 40 times the old one's work.** `one_foot.rs:557`. DEMONSTRATED
(`p7_corners`, `p7_pinned_corner`). A cubic with a knot of multiplicity 3, the point outside the corner, no
box: 7 reads of the carrier before, 291 now. The residual jumps there, so the narrowest width is proved and
the estimate starts at the widest. Over 300 such points, boxes included, 22,123 reads became 50,767. The
body speaks only of fewer tries. On smooth curves the worst I found is 14 reads more.

**m2. No row can see M1 or M2.** `rows.rs:636-642`, `rows.rs:664`. DEMONSTRATED for the mutant. Each row's
carrier has one foot within reach of its widest bracket. In `a_moving_points_bracket_..` a search that
refuses is passed over by a condition on the case's name or the box's width, without asking whether a
width was proved, so a lost foot at "a near-tangent foot" is green at every box. And a mutant that gives up
at *any* held end whose first width fails, its sign not asked (mutant 6), is green on all 283 `curves::`
rows of `geom`: the half of `end_open` that keeps a foot has no row.

**m3. Three texts say what the code no longer does.** BY-INSPECTION.
- `one_foot.rs:162`: "A foot that spends them has no proved bracket". One can now refuse after one try.
- `one_foot.rs:498`: the `reason` still says "a widening window: each window that does not prove it is
  superseded by the next". A proved window is now superseded by a narrower one.
- `one_foot.rs:596-603`: "The first widening about `t` that can hold the root of every member". It is an
  estimate by the slope at one place, and can be far past the first. The next sentences half say so.

## NOTE

- **n1.** At a corner of a long zigzag (60 and 200 bends) the new search refuses or takes another corner in
  30 of 600 points. No caller loses an answer: the admission refused that foot already, its residual being
  nowhere zero. Only the refusal's kind moves (`Off` to `Unproved`, or `Off` at another candidate).
  DEMONSTRATED.
- **n2.** 28 more of the 126,000 go from `Farthest` to `Unproved`, 1 from `Farthest` to a root, and 4 get a
  wider bracket (4 times, all with a reach under 1e-9). DEMONSTRATED.
- **n3.** `falls` (`:534`) is proved outside the detached frame for every bracket on the way down, not
  once. At a symbolic scalar an open one would be left live by a bracket that is then superseded, and a
  search that ends on `Farthest` hands its escalations on. I built no such input; 0 escalations differed
  in 126,240 searches. BY-INSPECTION.
- **n4.** The body's third way (a product proved and the end's own sign not) cannot happen at `Interval`,
  where a negative product needs both signs. I found none at `Sym<Interval>`. By reading, it refuses, and
  each caller that I read takes that as a refusal or as its other place.
- **n5.** The estimate is the residual's ends over the slope's *middle*. Over a wide box whose slope's
  enclosure straddles zero the middle says little, and both MAJORs need only that it is small.

## The claims

1. **The same bracket: broken**, by M1, M2 and n2. Held on lines and on circles but for one wider bracket,
   on every generic point, and at `Sym<Interval>` (240 searches, six kinds of carrier, 0 differ; few of
   them stand where M1 and M2 live). ε does not enter the search (read), and only the admission
   reads it: of the 12 cases above, `settle_foot` admitted 9, 7 and 3 before at ε 1e-6, 1e-9 and 1.37e-12,
   and 4, 3 and 0 now, each of these another foot (run). In the suites
   nothing parts: table below.
2. **The three ways are all, and cost what the body says: broken.** A gap costs another foot (M1) or a
   refusal (M2). I built inputs for the first two, and none for the third (n4). No caller that I read or
   ran turns the refusal into a wrong answer. M1 is an answer about another branch.
3. **`first_widening` only chooses the start: broken** in what matters, since the answer depends on the
   start. Its edges, by reading: a zero residual starts at the first width; a zero slope or an infinite
   residual at the last; NaN at the first. An infinite residual then has one try. I ran parameters at 0
   and about 1000, and not 1e6.
4. **`end_open`: held.** No difference in the population came from it. Its proof is superseded and off the
   log. Its other half has no row (m2).
5. **The record: held** where the answer is the same: of the callers' readings none had one answer and two
   logs. Where M2 strikes the log parts with the answer. I did not run a guided replay of a document.
   The K stream: `proved` is called 0 times at `Probe` (run, `--features probe`).
6. **`f64`, `Dual64`, `Probe`: held.** 0 calls at each, 1 at `Interval` (`p7_f64_and_duals_do_not_run_it`).
7. **Work: more than the old in some.** m1 is the worst found. In all, 10.9 M reads became 2.4 M.
8. **The tests can go red: mostly.** Of 12 mutants, 8 are red: start at the first, start at the last, start
   3 wider, start at half the index, every width tried at an open end, no way up, no way down, one step
   down. Four are green: 6 (m2), 10 (the superseded record spliced: off the log, so nothing could see it),
   11 (the slope's sign kept) and 12 (the residual's nearer end), the last two a matter of work alone.
9. **The body's table: held.** My half ellipse on upright walls, the sketch alone, one leaf over ±1e-3,
   unoptimised, on a busy box. All certified, before and after.

| what moves | before | now | the body |
|---|---|---|---|
| the floor | 21.3 s | 0.53 s | 10.6 to 0.5 s |
| its height | 21.4 s | 0.65 s | 18.8 to 0.7 s |

Both searches side by side at every bracket that existing rows ask for:

| rows | ε | brackets | differ |
|---|---|---|---|
| `geom`, lib | default | 836 | 0 |
| `profile`, lib | 1e-6 and 1.37e-12 | 4,132 and 4,318 | 0 |
| `geom-brep`, lib, `curve_pair::` | 1e-6 and 1.37e-12 | 28,800 and 29,021 | 0 |

## Spec deviations

- The row's "Done when" asks for "the brackets of today". Not met, by M1 and M2. The row states the
  condition (every width past a proved one is proved) and, like the body, limits the exception to the widest.
- "A foot that moves over its box takes a handful of tries, and a row counts them": met.
- Disclosed: the held end whose sign is decided still tries every width. It stays in the row as "Left",
  and the row will close with the PR, so it then has no home.

## Rubric

- Idiom and structure: 4. `bracket_at` and the two ways are easy to follow.
- Test quality: 3. They pin the narrowest width and the count, and nothing with two feet in reach.
- Honesty of docs and comments: 3. The body says that the order is unproved and compares instead, which is
  right; what it then says a gap costs was not tried, and is wrong.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 over `one_foot.rs` and its rows only. **The first two matter most.**

- **A sentence does the work of a check** (sure, Q2). `:550-563` rests on "if a width is proved, so is every
  wider one up to the start". The PR body says that it is not proved; the code's comments do not say that
  it is assumed, nor what happens where it fails. A reader of the file alone would not learn it.
- **The ladder of widths is spelled three times** (sure, Q1). `half_width` (`:590`) is new, and `posed` still
  has its own `unit`, `half` and `half *= 2.0` (`:767-776`) and again in `outward` (`:812`). They share
  `BRACKET_TRIES` and would drift apart if the ladder changed.
- **The start is explained in four places** (likely, Q2): the module header, `BRACKET_TRIES`, the comment on
  `bracket_about` and `first_widening`. Two of the four are already off (m3).
- **An index stands for a width** (likely, Q7). `first`, `narrower`, `w` and `widening` are exponents, and
  "the first widening" reads as the first one tried. A small type, or the widths as an iterator, would say it.
- **`end_open` asks after a try that could not hold** (unsure, Q7). Every bracket there ends at `t`, so the
  question could come first and the first try be saved.
- **The test helper repeats the search** (likely, Q1/Q3). `first_proved` (`rows.rs:608`) is the old loop by
  another hand. It is the right oracle; it asks about the candidate *found*, so it cannot see that the
  candidate is another foot.
- **A test's exemption is keyed on a case's name** (sure, Q3): `rows.rs:638`. See m2.
- **A filed row's prose is a log** (unsure, Q4). The tracker row says what "today" costs, then "As built",
  then "Before it". Its tables mix times from before and after.

## What was run, and what was not

An outage (a usage limit) stopped this review on 27 December; it went on on 2 January at the same head. It
cut nothing short: what was running was run again.

On the branch: `p7_probe.rs` (the probes), `p7_old.rs` (the old `proved`, a switch `P7=old|both`, the mutants
`P7_M=1..12`), hooks in `one_foot.rs`, and `editor-core`'s `tests/p7_drive.rs`. Run as
`cargo test -p geom --lib p7_ -- --nocapture`, with `P7_N` the draws and `P7_SHOW` the cases printed
(the population above is `P7_N=3000`). The old search is a copy of the base's, in the same build.

Not run: slow rows as such; the suites of `sweep`, `topo` and `editor-core`; `geom-brep` beyond `curve_pair::`;
the integration tests of any crate; clippy, `fmt` and the gates; a guided replay of a document; a parameter
of 1e6. Of the body's four sketches I timed two. With both searches on, two of the PR's own rows go red,
since they count reads; with the switch off `one_foot`'s rows are green.
