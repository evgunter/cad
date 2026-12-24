---
id: a-part-served-from-its-kept-version-is-silent-that-its-file-is-gone
kind: issue
title: A part served from its kept version says nothing when its own file is gone or damaged
status: closed
opened: 2026-12-22
priority: P2
cost: M
branch: ux/part-version
closed: 2026-12-24
pr: 10107
---


## Finding

Found by the delta review of PR 9272 round 2 (F3). The reviewer checked
both cases.

An assembly's instance pins a version of its part. The store keeps
every pinned version in its versions area, so the instance resolves
from the kept version whatever happens to the part's own file
(`pncad::workspace::Workspace::resolve`). When that file is deleted, or
damaged so that its header does not read (which the Add part chooser
now lists as its own greyed row, `crates/viewer/src/parts.rs`
`UnreadFile`), the instance keeps drawing and says nothing:

- its row in the tree shows no badge; with the file gone, the row's
  part name reads `PartFiles::NO_FILE`, which is all there is to
  notice;
- no **Accept updated version** is offered, because the read holds no
  head for the part (`StoreRead::standing` answers `None`);
- the chooser no longer lists the part, or lists its file greyed.

This is consistent with the pin: the version is held, so nothing is
wrong with the instance. But the person is never told that the part
they would open to change has no file any more, or a broken one.

## Recourse

Say it where the instance is read: a quiet standing on the instance's
row ("its file is gone; the version it pins is kept"), or the file's
store refusal where the file is damaged, with the act (restore the
file, or open the kept version and save it as the part's file).

## Closed (2026-12-24)

PR 10107. The same line says that the file is gone or cannot be read.
