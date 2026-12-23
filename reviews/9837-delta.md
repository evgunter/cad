(9837 reviewer) Delta read of 71e10f489e. **Verdict: merge after two named fixes (1 and 2). No MAJOR.** My earlier MAJOR is fixed.

My test branch is fast-forwarded to 22a705a6a5: one commit on your head, with one red test (finding 2). Line numbers are the head's, in `viewport.rs`.

## Findings

**1. should-fix, sure of the behaviour; which failures come first is your call. The third goes to callouts that point at nothing, and the ones that point at the model are dropped.** `:903`
- The callouts tried are the first in the failure list's order. In my scenes the docked ones come first there.
- 4 fillets on the plate and 6 docked extrudes, through `drive`. At 1280x700 all six callouts drawn are docked, with the same words six times. No fillet has a callout, a leader or a dot. At 460x700 and 900x500 two docked ones are drawn and no fillet.
- With 2+5 and 4+5 at 1280x700, main drew fillet callouts beside the docked ones. This head draws only the five docked. So with several failures a person loses the callouts that show where on the model the fault is.
- Suggested fix: try the failures whose site has an anchor first (`site.anchors` holds the node), then the rest. Whether a site has an anchor does not depend on the camera, so your rule stands. Whether that anchor is in view does, so do not sort on that.

**2. should-fix, sure. The hover runs off a narrow window.** `:811`
- The tooltip wraps at about 500 points, whatever the window's width.
- 460x700, ten failures with plain names: its text ends at x = 466, and the picture shows the last name on the row cut off. At 300x300 about half of each row is outside.
- The hover is the only place on the picture that names them all, so there the names left out are not always readable.
- Capping the tooltip's width to the window should do it. Red test: `the_overflow_lines_hover_is_inside_a_narrow_window`.
- Separately, in a window as short as 1000x160, thirty failures with long names also run off the bottom. That one is a nit.

**3. nit, sure. The line still comes and goes with the model in large windows.** See claim 2.

## What you asked me to break

1. **The line's place: held.** Four scenes (2+5, 4+5, 4+0, 3+2) at 460x700, 700x420, 900x500, 1280x700 and 1600x1000. Each was panned at five heights or sides, orbited two ways and zoomed, 1000 frames per scene and window. The line's rectangle changed in 0 frames. Main's changed in up to 45.

2. **Never depends on where the model is: half held.**
- Which callouts are *tried* never depends on it; `:903` reads sizes only.
- Which are *drawn* still does, because one that is tried can find no clear place. So the line can come and go too.
- At 1600x1000 the line came or went 4 to 25 times in 1000 frames, exactly as often as on main. At the four smaller windows it never did; main's did up to 26 times at 1280x700.
- Callouts at 1280x700 came or went 0 to 14 times, against 27 to 94 on main.
- So "a slow pan makes no callout come and go because of another one" is not true, but it is much better than main. I would not hold the PR for it. If you want it strictly true, a callout that is tried and has no place could keep the line's row standing.

3. **Better off than on main?**
- **1 failure:** yes. It is drawn at 460x700, where main draws none.
- **3 failures:** yes. All three are drawn at 1280x700, two at 900x500 and at 460x700.
- **10 and 100 failures:** the model is much easier to see, but finding 1 takes away the useful callouts. With that fixed, yes.
- **Always named?** In the hover's text, yes. On screen, not in narrow windows (finding 2).
- The share was at most 0.33 in every layout with more than one callout.

4. **Every failure drawn or named: held, down to the smallest window.** 1, 3, 10 and 30 failures, 14 window sizes, three views each: drawn plus named was always the whole, and the hover listed exactly those not drawn. Below a viewport about 52 points high nothing is drawn, which is the lane's stated floor. I found no case where nothing was drawn though a callout would fit, over 36,000 random layouts of the placement function.

5. **Docked callouts jump: no worse than main overall, so its own row is right.** Jumps over 100 points in 1000 frames, head against main, all callouts together:

| Failures | 1280x700 | 1600x1000 | 900x500 | 700x420 |
|---|---|---|---|---|
| 2+5 | 0 / 95 | 67 / 71 | 0 / 9 | 0 / 6 |
| 4+5 | 0 / 89 | 147 / 145 | 0 / 10 | 0 / 4 |
| 3+2 | 39 / 58 | 50 / 51 | 0 / 12 | 0 / 6 |
| 4+0 | 59 / 51 | 70 / 69 | 5 / 8 | 2 / 3 |

- At 460x700 main draws no callouts; head jumped 4 times with 4+0 and never otherwise.
- The one place it is slightly worse is four anchored callouts at 1280x700, with nothing docked.
- The zeros come from only docked callouts being drawn there. **Fixing finding 1 brings anchored ones back, so expect these counts to rise.** Measure again after it, against this table.

6. **The tests can go red: yes.** My two red rows are green because the line's rectangle is fixed and reserved from the start. I did not have the lane's list of five breaks, so I made eight of my own, and each was caught by at least one test:
- the clip removed
- the line leaving out its first failure
- callouts ignoring the line's rectangle
- no limit of a third (only a seeded test catches it)
- no fallback to the first that fits alone
- the caption back on the callouts' layer
- a hover that gives only the count
- shadows drawn with each callout

## Your two differences
- **The caption on a layer below: no harm seen.** That layer is also where egui puts floating windows by default, so a tool window can now meet the caption in either order. Before, the caption was always on top. I did not drive that case.
- **The first callout that fits alone: no harm.**

## Not checked
Release costs, the gate and the full suites, as you asked. The PR body is still the old one, so I did not review it. The comparison with main uses main's `viewport.rs` and `generation.rs` as of 87e0a5610d in this tree. I ran neither clippy nor the gate on my new test.
