---
id: launch-dir-notice-is-filed-under-preferences
kind: issue
title: The unreadable launch directory is startup news under Subject::Preferences, so preferences news retires it
status: closed
closed: 2026-12-23
opened: 2026-12-04
priority: P4
cost: E
---


## Finding

Found in review of `vnews/startup-notices-typed` (PR 8202).
`frame::startup_notices` (`crates/viewer/src/frame.rs`) gives every
`frame::StartupNotice` arm `Subject::Preferences`, including
`StartupNotice::LaunchDirUnreadable`, which `app::ViewerApp`'s
`assemble_with` pushes when `platform::launch_dir` fails. The launch
directory is not a preference: it is where file dialogs fall back to
(`frame::dialog_dir`). Nothing issues `StatusUpdate::Expire` for
`Subject::Preferences` yet (`frame.rs`'s `Subject` doc: the subject is
a claim about its future issuer, "the next write of that file" per
`frame::store_refusal`). So the misfiling is latent today. Once that
issuer exists, a preferences write would retire a sentence about the
launch directory that is still true, and nothing about the launch
directory or the file dialogs could retire it.

## What resolving it looks like

Decide the launch directory's subject: a subject of its own, or the
one the file dialogs' news wears. Then either give the startup line
one subject per notice, which `Message::joined`'s single subject does
not allow today, or say at the door why `Preferences` stands for the
whole startup line.

## Closed (2026-12-23)

Decided at the door: `frame::startup_notices` says why the whole startup
line wears `Subject::Preferences`, and that whoever makes a preferences
write expire that subject splits the launch directory out first.
