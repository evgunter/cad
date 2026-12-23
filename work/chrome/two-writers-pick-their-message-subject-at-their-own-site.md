---
id: two-writers-pick-their-message-subject-at-their-own-site
kind: issue
title: Two production writers build a frame::Message with Message::new at their own site, so the subject is chosen where no headless row can assert it
status: open
opened: 2026-12-04
priority: P3
cost: E
refs: [startup-notices-door-takes-text]
---

## Finding

Found by `vnews/startup-notices-typed`'s sweep. That unit pinned
`frame::startup_notices`, the last `frame` door that took text; the
second pass, shaped at what a `frame.rs` signature grep cannot see,
read every `Message::new(` under `crates/viewer/src` outside `frame.rs`.

`frame.rs`'s header for the subject-assigning doors says a writer that
chose its subject at its own site "would choose it inside an
`app`-gated draw path no headless row executes, where the choice is
unfalsifiable". Two production sites still do exactly that:

- `app::ViewerApp`'s batch loop (`crates/viewer/src/app.rs`, the
  `notices.push(frame::Message::new(frame::Subject::Document,
  OFFER_OUTRUN, frame::Retold::Never))` arm, ~:1590) — an offer
  outrun by a document change in the same batch. Subject and `Retold`
  are both chosen at the push.
- `Bring::apply` (`crates/viewer/src/pane/properties.rs`, the
  `None => notices.push(crate::frame::Message::new(
  crate::frame::Subject::Document, no_field_wording(said),
  crate::frame::Retold::Again))` arm, ~:2134) — a focus asked of a row
  with no field.

Not members: `idpass::cursor_notice` and `drafts::Dropped::notice`
call `Message::new` too, but each is the one construction for a typed
value (a `Say` news item, a `Dropped`), which is the door shape; the
remaining hits are `#[cfg(test)]` modules (`app.rs`'s toolbar rows,
`pane/viewport.rs`'s tests).

## What resolving it looks like

A `frame` door per sentence (or one over a small typed enum), taking
the value the site already holds, so the subject and `Retold` are a
`frame` decision a `frame_policy.rs` row can pin — the shape
`tool_news` and `startup_notices` now have.

## 2026-12-23: the sites today

`Message::new` is now called at its own site in production by
`app.rs` (`OFFER_OUTRUN`), `pane/properties.rs` (`Bring::apply`),
`pane/profile.rs` (no room for a new loop), `pane/create.rs` (a latched
face or datum) and `pane/viewport.rs` (a callout that cannot be placed),
all `Subject::Document`. `offer.rs`, `idpass.rs`, `app/page.rs` and
`app/keys.rs` each have one construction per typed value.
