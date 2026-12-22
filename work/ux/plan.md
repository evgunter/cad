# UX — plan

Live state is the log's tail and the item files.

## How the rows were found, and how to re-find them

Every row cites the `drive` script steps that show it. The example
(`crates/viewer/examples/drive.rs`) runs in about two seconds per
script in a debug build; `dump` and `picture` are the evidence. A
lane fixing a row replays its steps before and after, and a reviewer
does the same; where a row says what a person sees, the reviewer looks
at the picture, not only the dump.

## Order

The P1 slate is Ev's report and what a first-time author hits on the
way to a first part. Take the cheap, design-free rows first
(`the-viewer-opens-on-a-sample-part`,
`creation-defaults-the-author-would-not-keep` (Ev ruled: minimal
sensible defaults, a viewer-only no-op path row),
`the-work-in-progress-reads-as-an-error` (Ev ruled: checks quiet,
visible at a glance),
`the-viewport-moves-under-the-pointer`,
`node-names-carry-their-digest`), then the defects with a clear fix
(`adding-a-path-step-breaks-the-profile`,
`a-profile-on-a-face-is-hard-to-start`,
`clicking-a-profile-segment-does-not-open-its-step`).

The `design: true` rows go to designers first
(`memories/orchestration-model.md`), and their forks to Ev:
`the-properties-pane-buries-the-selection` and
`the-profile-editor-reads-as-code` (layout), and
`a-failure-reads-in-kernel-vocabulary` and
`a-body-inside-another-cannot-be-seen-or-picked` (P2, to keep the
slate within budget; bringing information
into the viewport, which is the longer-term half of Ev's report).

## Exploratory drives

After batch 1 lands and again at the end of the slate, a subagent
makes parts freely and reports what it trips over. Its findings are
filed here at P1 when they are of similar severity to the rows already
on the P1 slate (Ev, in chat, 2026-12-10), lower only when clearly
milder, and are fixed in this sitting or sent to designers.

## Exit criteria

- Every P1 row closed or re-homed, and a fresh drive of the same parts
  (plate with hole, fillet, revolve, subtract, a variable, a profile on
  a face) reads clean of the findings above.
