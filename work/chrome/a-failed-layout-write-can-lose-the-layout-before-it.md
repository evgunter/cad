---
id: a-failed-layout-write-can-lose-the-layout-before-it
kind: issue
title: a layout or preferences write that fails partway loses the file it says it kept
status: closed
opened: 2026-12-25
priority: P3
cost: E
branch: embedsmooth/quick-layoutsave
closed: 2026-12-26
pr: 11470
---


Found by inspection; not reproduced by running.

**What is wrong.** `LayoutFault::Write`'s message
(`crates/viewer/src/layout.rs:240`) says "Any layout saved there before is
left as it was, and a reopen draws by it", and the `# Errors` doc of
`layout::write` (`crates/viewer/src/layout.rs:525`) promises the same. The
write itself is `FileStore::save` (`crates/viewer/src/prefs.rs:722`), which
calls `std::fs::write` (line 732). That truncates the file before it writes
the new bytes.

**The state that shows it.** A layout is already saved, and the next write
opens the file and then fails (a full disk, an I/O error). The file is left
empty or cut short, the message says the old layout is still there, and the
next open answers `LayoutFault::Unreadable`. A process killed mid-write
leaves the same file with no message. The promise holds only for a write
that fails before the truncation, such as one refused permission. The
preferences file is written by the same `save`.

**A fix.** Write a temporary file beside the target, sync it, then rename it
over the target. `DirBackend::write_whole`
(`crates/pncad/src/workspace/store.rs:383`) already does this for documents
and is private to that crate.

## Closed

`FileStore::save` writes a temporary file in the same folder, flushes it to
disk and renames it over the target, so a write that fails partway leaves
the file there before as it was. The layout and the preferences both go
through it. `a_save_never_writes_into_the_file_there_before`
(`crates/viewer/tests/prefs.rs`) pins it: a second name for the old file
still reads the old text after a save.
