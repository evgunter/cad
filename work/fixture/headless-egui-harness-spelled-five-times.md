---
id: headless-egui-harness-spelled-five-times
kind: issue
title: Five modules hand-roll the same headless egui drive, each with its own texture-delta discharge
status: open
opened: 2026-09-21
priority: P4
cost: E
---

## What

Driving a widget against a real `egui::Context` with no window is
spelled separately in each module that does it:
`crates/viewer/src/pane/view.rs` (twice), `widgets.rs` (three times),
`pane/viewport.rs`, `pane/profile.rs`, and — as of AUTH-3 —
`crates/viewer/src/pane.rs`'s `headless`, which the create and
features pane suites share.

Every one of them is the same four lines: a `Context::default()`, a
`run_ui` with a `RawInput`, and a `textures_delta.clear()` to stop
`TexturesDelta`'s drop panic. The last of those is the tell — it is a
detail of epaint, not of any pane, and nine sites each remember it
separately.

## Why it is filed and not fixed

Found by AUTH-3, which added the ninth and routed only its own two
suites through one home; sweeping the other seven is a change in five
modules for no behaviour, which is a sitting of its own rather than a
drive-by inside a unit about frames.

Note what a merge would and would not buy. `pane::headless` reads back
the TEXT a frame painted, which the seven existing sites do not need —
they drive a widget and then assert over the state it left behind. So
the shared thing is the drive, not the read: the home wants a
`painted`/`drive` pair rather than one function, and deciding that
shape is most of the work.

`pane::headless` is `#[cfg(test)]` in a `pane` submodule, which is the
wrong home for a harness `widgets.rs` would also use.

## Evidence: the fixture half of the same class (2026-09-22)

A sibling shape, recorded here rather than as its own row because a
taker of this one is already in these files. `TreeRow` is hand-rolled
as a test fixture three times in the crate, each with its own field
defaults: `pane/features.rs`'s `frame_row` helper, a second inline one
in the same test module, and — as of `chrome/rowstatus-exhaustive` —
`tests/tree_badges.rs`'s `row` closure. `grep -rn 'TreeRow {'
crates/viewer` re-takes it; the only other hit is `tree::rows`, which
is the real builder.

What differs from the drive above: these sites share no panic hazard,
so the cost of the duplication is only that the struct's invariants
(`Poisoned::through` names a row THIS TREE badges `Failed`) get
re-decided per fixture — which is what went wrong in the third one and
was caught in review. A builder taking a status and defaulting the
rest would have made that a decision at one site.

**A fourth (2026-09-23, `chrome/placer-link`, PR 3100):**
`pane/features.rs`'s `placer_refused_row`, a `Failed` mate row with a
`repair_at`. The same PR added the `repair_at` field, which every one of
the four fixtures (and `tree_badges.rs`'s `row` closure) had to learn
separately, which is the cost this half names, paid once per site.

## A second READ, and the wrong home showing (2026-09-22)

The layout half of `error-and-check-text-overflows-its-region` needed
to read WHERE a frame painted its text, not only what it said, so
`pane::headless` grew `landed` beside `painted` — the galley's rows,
each rect translated into the caller's own coordinates.

**The first version of that change minted a fresh instance of this
row's own defect, inside the PR that closes a duplication.** It added
`collect_landed` — a THIRD verbatim copy of the `Shape::Text` /
`Shape::Vec` recursive walker already spelled twice in this module, as
`hit` and as `collect` — and a second driver `landed`, byte-identical
to `painted` apart from which collector it called, `textures_delta`
discharge and all. `landed` also strictly subsumed `painted`:
`painted(d) == landed(d).into_iter().map(|l| l.text).collect()`, with
`hit` being `landed`'s galley rect centred. The PR's own fresh-instance
check looked only at `pane/profile.rs`'s deleted helpers, and its
amendment to this row argued in advance that *"`landed` is a second
READ, not a seventh drive"* — which is a textual justification standing
where a grep would have done.

**Folded in the fix pass.** The module now has ONE walker
(`landed_in`), ONE drive (`landed`), and `painted` and `hit` derived
from them; `painted_after_clicking` walks once per frame instead of
twice. The two coordinate conventions that were incidental before are
now fields with names and a reason: `Landed::allocated` is `pos` plus
`Galley::size` — leading space INCLUDED, which is the box a click has
to land in, and why `hit` centres on it — and `Landed::rows` is one
rect per row with the leading space EXCLUDED, which is where a
reader's eye finds the first glyph and what a layout row measures.

So the count above is unchanged, and `landed_in` is now also callable
on shapes a caller drove itself: `app::tests::toolbar_with` uses it to
read the status line out of the REAL toolbar, which needs two frames
and a `screen_rect` and so cannot go through `landed`.

What this does not fix is the home. `widgets::message_tests` — in
`widgets.rs`, which this row already names as a module the harness's
home is wrong for — says `crate::pane::headless::landed` to measure a
widget that has nothing to do with any pane, and `app::tests` now says
`crate::pane::headless::landed_in`. A `painted`/`drive` pair is still
the shape; `landed_in`, `landed`, `painted` and `hit` are what
whichever home takes them inherits.

**One constant goes with the harness (`chrome/message-floor`,
2026-09-22).** Measuring against `landed` needs a tolerance for rows
placed at whole pixels. It is spelled `const SLACK: f32 = 1.0` in
`widgets::message_tests`, which now exports it as `pub(crate)` for
`pane::features::tests` so that module does not spell a third, and again
in `app::tests`. That makes two spellings. Whichever home takes the
harness should take `SLACK` beside `landed` and `landed_in`.

## Evidence: `app::tests` drives the real toolbar twice (`chrome/status-line`, 2026-09-29)

`crates/viewer/src/app.rs`'s tests hold two headless drives of the same
`ViewerApp::toolbar_ui`. `toolbar_driven` (behind `toolbar_drawn`,
`toolbar_with` and `canceled_line`) runs at a caller-given window width,
takes per-frame events, and reads back a `Row` (panel, occupied width,
a sentence's rows and clip, the status separator, the floor). `Toolbar`
(the disabled-hover rows) runs at a fixed 1600-point width with a time
base and `tooltip_delay` zeroed, and reads back `painted_text`. Each
repeats the `Panel::top` + `run_ui` + `textures_delta.clear()`. Merging
them is not a drive-by: the width, the clock and the style tweak are
three knobs one of them would have to grow. The shape walker is shared:
`pane::headless::landed_in` now answers each run's clip rect too.

Moved from HELPER to FIXTURE on 2026-11-20, by `git mv`, when HELPER merged into FIXTURE: HELPER held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one FIXTURE carries.

§6 note (PR 8538): `crates/viewer/src/pane/features.rs` is deleted; its tests moved to `pane/status.rs` (the readout and verdict rows, `placer_refused_row`) and `pane/graph.rs`, both of which use `crate::pane::headless`. Its `frame_row` helper is gone.
