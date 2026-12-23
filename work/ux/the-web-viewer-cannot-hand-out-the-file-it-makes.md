---
id: the-web-viewer-cannot-hand-out-the-file-it-makes
kind: issue
title: the web viewer cannot download or copy the document it makes, nor open one, so nothing made in the browser can leave it
status: closed
opened: 2026-12-18
priority: P1
cost: M
refs: [no-file-part-recourse-names-a-save-the-browser-build-lacks]
branch: ux/web-files
pr: 9804
closed: 2026-12-23
---


## Finding

Ev, in chat (2026-12-18), using the hosted browser build: "would it make
sense to add something to the web viewer where i can download or at
least copy the file it makes?", then "please file that and the download
button".

`crates/viewer/README.md` (about 412, "No file I/O") lists it as
absent by design: the browser build links no `rfd`, so Open…, Save
As… and Save are greyed with their reason, and "Document I/O in a
browser needs the download/upload or OPFS story GUI-5 owns". No live
row carries that story; the nearest is
`no-file-part-recourse-names-a-save-the-browser-build-lacks` (chrome,
deferred), which is about a recourse's wording, not the door. So work
done in the browser has no way out of the tab.

## What would close it

- **Download:** on wasm32, Save As… offers the document as a `.pncad`
  file through the browser's download (a Blob and an anchor's
  `download`), no chooser needed. The native save writes through a
  folder's store (`docio::save`, `Workspace::save_at`, with version
  history beside the head), so the row first settles what one
  downloaded file holds: the head alone, or the head with the history
  it pins, and say which on the button.
- **Copy:** a "copy document" entry puts the same text on the
  clipboard (egui's `copy_text` works in the browser), for a quick
  paste where a file is a step too many.
- **Open:** the pair to download is an upload (an `<input type=file>`
  read into the session), so a downloaded file can come back; parts
  that resolve beside a file stay unresolved there, and the refusal
  says so in the browser's own words (closing the chrome row's
  recourse too).

Both builds keep one door: the native build is unchanged, and the
greyed reason on wasm32 goes once the door exists. The README's
"known-absent by design" paragraph is the implementation record, not
ratified text, so no sign-off is owed for changing it.
