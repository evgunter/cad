---
id: the-accept-offer-and-the-part-chooser-read-one-read-of-the-heads
kind: unit
title: The session holds one read of its folder's heads, and the Accept offer and the part chooser read it
status: closed
closed: 2026-12-04
pr: 8173
opened: 2026-12-03
priority: P0
cost: M
parent: the-store-keeps-every-version-and-history-undoes-without-destroying
branch: versions/the-offer-reads-the-heads
---


Unit 1 of the build cut from the X row (`the-store-keeps-every-version-and-history-undoes-without-destroying`, its "weighed" section and `[ev]` PR 8166). It is the first unit because it holds under every design weighed: the Accept offer moves off a failure onto a fact the session reads, and on today's store that changes no meaning.

**Letter M; review tier SINGLE, FULL** (claims to falsify plus the style lane): the unit changes what session state an offer is read from and when that state is refreshed, which is believable by reading only if the refresh points are all found.

## What to build

1. **One read of the heads, held by the session as a value.** For the document ids the open document references (transitively, through nested assemblies), the head pin of each in the mounted folder (today `pncad::Workspace::current_pin`). Taken at open, after the session's own saves, and at `SessionOp::Reevaluate` (which still re-mounts in this unit). Hash heads only for referenced ids, never every file in the folder.
2. **A reference's standing** is read off it: *current* (pin = head) or *behind* (pin ≠ head). A missing file or a refused read is reported as today.
3. **The Accept offer** (`viewer::recourse::offers`, the `NodeErrorClass::PartPinMismatch` arm, `SessionOp::AcceptPartVersion`) is offered on an instance whose reference is behind, read from the standing, not from the `PinMismatch` failure. So an instance drawn green from the memo after its part was re-saved now carries the offer in session, which is the visibility half of `document-seam-no-in-session-change-detection`. The badge says the part has a newer version.
4. **The Add part chooser** lists from the same read, and is re-taken when the document is replaced (`ViewerApp::document_replaced`), which closes `the-part-chooser-keeps-its-snapshot-across-a-document-swap`.
5. **Doc fixes on this code** (the parked row lists them): `SessionOp::Save`'s doc cites "issue #1387" (cite the row); `parts.rs`'s `PartFiles` doc claims the scan follows its resolver's own read, false on a memo hit.

## Not in this unit

The memo, `same_resolver`, the re-mount, `resolve`, `PinMismatch`, the store format and Save's behaviour are untouched: they move in later units, after the store keeps versions. Nested references' standings beyond the open document's own references: surface them read-only if it is cheap, else file a row here.

## Done when

Viewer tests show: a part re-saved through a second handle on the folder, then `Reevaluate`, gives the instance the offer while it stays drawn; accepting moves the pin as an undoable edit; the chooser after New and after Open lists the new document's folder and refuses nothing stale. Hosted CI green.

## Closed

2026-12-04, PR 8173. The session holds one read of its folder (`viewer::parts::StoreRead`), taken at open, the saves, chooser open and Rescan (`SessionOp::ReadFolder`), `Reevaluate`, the add-instance and accept doors, and a landing that contradicts it. The standing, the badge, the Accept offer, the part names and the chooser all read it. Review (single FULL) raised one MAJOR (a resolve later than the read lost the offer on main's pin-mismatch path), fixed in two passes and confirmed on `d1a023a2eb`.

