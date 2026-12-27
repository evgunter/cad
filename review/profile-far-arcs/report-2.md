# Review of PR 11879, second pass: the fix pass

Head `1eed3b49928d0a006b0839e9efd31dc904383bc0`. The first pass is `report.md`
beside this file.

**The range.** `git diff 948732855ff 1eed3b49928` holds only test text, comments
and the gate's allowlist entry. The fixes are in `948732855ff` itself, so what
I read is `git diff 655f67823e9 1eed3b49928`: every fix after the merge of
main, and nothing of main's.

## Verdict: APPROVE

Both MAJORs are cured. The new reading costs no profile, clears no crossing,
and leaves no way to hold an unasked arc. What is left is four notes and some
wording. None of them has to hold the merge.

## The five questions

| asked | answer |
|---|---|
| 1. MAJOR 1 cured, at no loss | **Yes (executed).** 441,000 whole profiles read as on main, bar 120 more that validate. 17.7 million pairs built: no crossing of any depth read clear |
| 2. MAJOR 2 cured, no door left | **Yes (executed and read).** `seg.rs` makes a `SegKind::Arc` in two places and a `SegKind::Ellipse` in two; each asks first |
| 3. an ellipse arc past the bound that builds on main | **None found (executed).** 315 of them, by up to six doors each on main: nothing built |
| 4. `session_box.rs`'s second read | **As claimed (read; the gate run, green).** It reaches `admitted_from` alone |
| 5. what the fix pass broke; a second copy of a rule | One refusal of a path is worse (NOTE 1). No second copy of a rule |

### 1. The miss as a length along the arc

**Is it that length?** Yes, for all three carriers. `heading_at` is square to the
end's own radius, so against a line, dotted with the line's normal, and against a
centre, dotted with the unit between the centres, it is the sine of the turn from
the nearest point. The centres' distance is in it nowhere but in the direction,
so inside, outside and nearly concentric are one case.

**Near-concentric is sound for a reason that the comment leaves out** (NOTE 3).
As the centres close on one another their direction is good only to `rounding/d`,
and may point anywhere. But the distance to the other centre varies by at most
`2d` round the whole circle, so a wrong direction costs `2d` at worst, and
`d·u²/2` for an error `u` in it: with `u = rounding/d`, that is no more than the
rounding.

**Whole profiles**, main at `16df1621417` against the head, shape by shape.
Nothing that validates on main is refused here.

| drawn | shapes | main | head |
|---|---|---|---|
| slotted discs, 30 mm, ε 1e-9, points to 1e-8, 3e-8, 1e-7, 2.54e-7, 1e-6 m | 3,000 each | 514, 1,551, 2,645, 2,893, 2,965 | the same |
| gears, the same | 3,000 each | 25, 720, 2,354, 2,851, 2,985 | the same |
| eleven drawings (slotted, gear, rounded rectangle, cam, lobes, crescent, slot, ring, D, slots on arcs, and all mixed) at eleven settings of ε (1e-9, 1e-6, 1.37e-12), rounding, size and offset | 363,000 | | the same, and 120 more |
| circles drawn as 2 to 12 arcs in rounded points, some with a second ring inside, eight settings | 48,000 | | the same |

The 120 are at ε = 1.37e-12, drawn up to 500 m off the origin and rounded to
1e-10 m, and were undecided on main (`CarrierCirclesInternal`).

**Pairs**, eight orders each, against a quad-precision reading of the stored
circles; 17,684,708 built, 5.1 million of them crossing.

| drawn | built | crossing read clear, any depth | changed from main |
|---|---|---|---|
| two arcs of nearly one circle through nearly one place, centres 0.01 to 10⁶ε apart | 4,049,660 | 0 | |
| the same, an end set 0.1 to 10⁶ε beside the nearest or farthest point, the other circle ±40ε off touching | 3,927,007 | 0 | |
| nearly concentric at random, centres 0.3ε to a radius apart | 3,964,398 | 0 | |
| *these three together* | 11,941,065 | 0 | 13,465: 13,464 undecided to clear, 1 meeting to clear |
| through one place; an end beside the nearest point of a line, and of an arc; about a half turn; general | 5,743,643 | 0 | 5,258, all toward clear |

(Each at the three ε, the first three rows as constructors build an arc and as a
table's is checked, the last as a table's.) No pair is split between orders. No
answer went from clear to anything else. Of the newly clear pairs, the nearest
that I listed stands 9.897ε off the other arc, which is the band's edge within a
coordinate's rounding.

So the body's "one answer changed in 120,000" is a matter of its draws. Mine
change about one in 900, every one the right way.

### 2. Each way that an arc is made

`classify` (a circle's and an ellipse's), `full_turn` and `full_turn_ellipse`
each call `length_within_reach`; `build_seg`, `build_constructed_seg`,
`round_leg::as_circle`, the path's re-read of a fillet and `legs_in_form` all go
through those. A round ellipse arc is asked twice, as an ellipse and then as the
circle that stands for it, which is harmless.

- The first pass's falsifier (a lens with a round `ellipse_to` side, 3 to 3,000
  times the bound, a notch 12 to 312ε into it): none validates now at any of the
  three ε, and at 0.9 times the bound every one of the crossings is refused.
- 6,309 boxes with one side on an ellipse past the bound, up to 10 times it, at the
  three ε (its flat side, its tip, nearly round, between): none validates and
  still holds an arc. The 1,577 that validate hold a line in its place.
- Tables with a radius or semi-axis that is infinite or no number, partial and
  full, and `ellipse_to` with a stretch from 1e-308 to 1e308, infinite and no
  number: each is refused, except an arc whose sweep makes it a line.
- A path's own arc legs are asked by the body and not by the profile. That is
  as before, and the comment at the fillet says so.

### 3. An ellipse arc past the bound, on main

Main gives an ellipse arc's wall no type to live in (`EllipseArm` for
`Infallible`, `crates/sweep/src/swept.rs`), but for the spheroid of a revolve, so
only that one and the round one could have built. I drew boxes with one ellipse
side, 1.05 to 21 times the bound, some centred on their own axis of revolution,
and gave each to extrude, a full and a part revolve, loft and `path_sweep`, and a
seventh of them to a screw:

| ε | arcs past the bound that main validates | built |
|---|---|---|
| 1e-9 | 95 | 0 |
| 1.37e-12 | 174 | 0 |
| 1e-6 (to 10 times) | 46 | 0 |

A long ellipse is refused as `EllipseUnbuilt`, or at the spheroid's join; a round
one for the centre that its edge stores, `PastRoundingReach`. The probe can build:
at 0.58 and 0.68 times the bound a round side gives bodies. A square swept along
an arc of 0.5 to 5 times the bound does not build on main either.

### 4. The gate's second call

`kept_past_reach` returns `Some` or `None` on `against(…)` alone. In
`length_within_reach` both arms of the `match` give `Err(PastRoundingReach)`, and
the one difference between them is `admitted_from`. That field is read by the
sentence and the recourse and by no decision. The names it gives hold up: each
of six profiles read at the ε that its own refusal named validates there, and a
1 m chord bowed by 5 nm, at ε = 1.37e-12, is offered none: its bow is gone at the
ε that would read its radius.

## Findings

No MAJOR and no MINOR.

**NOTE 1. A round ellipse leg of a path, past the bound, is now refused for
being an ellipse, and told to become a circular arc.** `PlanarChain::legs_in_form`
(`crates/profile/src/path/open.rs`) builds each leg with `.ok()`, so the new
refusal reads as "no segment", the leg keeps its ellipse, and `path_legs` in
`crates/editor-core/src/eval/wire.rs` refuses it as `EllipseLeg`: "draw the leg as
a line or a circular arc". That circular arc is then refused for its length. Main
swept the leg as a circle, and the body named the length. No body is lost: on
main, a square swept along an arc of 0.5 to 5 times the bound is refused for its
edges' centres. DEMONSTRATED for the form, read for the sentence:

```
main  x1.1 round:  Turn { angle: 1.24e-6, centre_left: 804422.785 }
head  x1.1 round:  Ellipse
head  x1.1 circle: Turn { angle: 1.24e-6, centre_left: 804422.785 }
```

**NOTE 2. Two sentences say more of ellipse arcs than main does.** The work row
says that past the bound all were refused, "each because the kernel builds no
wall from an ellipse arc of that kind yet", and the PR body says "below the bound
too". A nearly round one is stored as a circle's arc, and does have walls. Past
the bound it is refused for its stored lengths. Below it, it builds:
at ε = 1.37e-12, a box with a side
on an ellipse of semi-axes 681.16 m (0.68 of the bound) extrudes, revolves, lofts
and sweeps on main. The conclusion, that no body is lost, stands.

**NOTE 3. `misses_nearest`'s paragraph on a wrong side assumes a heading good to
a rounding.** Against a centre the direction is good only to a rounding over the
centres' distance, so its `u` can be anything up to one. The bound that holds
there is the one under question 1, and the two sentences beside "Where it is a
centre's" could say it. The code is right.

**NOTE 4. An ellipse arc past the bound is not always refused for it.**
`crates/profile/README.md` says that a circle past the bound is refused by name
"before anything reads its circle", and that an ellipse arc "is asked the same".
But `check_ellipse` runs first. Of the boxes under question 2 that no line stands
in for, about one in forty at ε = 1e-9 and 1.37e-12 is refused as undecided on
whether its ends lie on the ellipse. At 1e-6 more are refused by another name
than by this one: 518 as `InconsistentEllipse`, "not one: its sweep is not
between zero and a full turn", though they are sound, against 46 as
`ArcPastRoundingReach`. All are refused, and main gives the same words. Asking
the length ahead of `check_ellipse` would name the cause; saying less in the
README would do too.

Outside the change, and the same on main: a table's full turn with a negative
radius reaches `debug_assert_turn` (`crates/geom-core/src/arc.rs:553`) and panics
where debug assertions are on, where a partial one is refused by name.

## Style

1. `bound_radius_fuzz.rs`, the doc of
   `no_crossing_at_the_longest_radius_is_read_clear`: one line runs past the
   width and the next is four words.
2. `open.rs`, `legs_in_form`: "beside a leg that is no segment at this band" now
   covers a leg past the bound as well, and the leg itself.
3. The PR body's "Rows re-cut" still has a blank line that ends the table three
   rows early.
4. "No everyday profile changes … each and every one": 120 of mine do, all to
   valid.

## What I ran, and did not

My own probes only, over the public doors and one `pub mod` added in my clones:
no suite of the author's, no mutant. Read and not run: the gate's reasoning, the
Python and viewer doors, `Interval` past the first pass's boxes, the new rows'
power to fail.

Time: 16:09 to 17:28 UTC, a good part of it waiting for build slots.
Tokens: not visible to me.
