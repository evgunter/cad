---
id: two-windows-not-shown-apart-are-read-as-leaving-no-stretch-between
kind: issue
title: two junction windows not shown apart are read as leaving no stretch between them
status: open
opened: 2026-12-24
priority: P2
cost: E
---


## The finding

`boolean::reduce`, where both ends of an edge lie on a curved carrier and a
junction's rim gives each a window, reads the stretch between the two windows
for a crossing. It skips that reading where `prove(JunctionWindowsApart,
length)` is anything but Positive, with the comment "two windows that meet or
overlap leave no stretch between", and answers `SpanVerdict::NoInterior`.

"Not shown positive" is not "not positive". Over a box whose length encloses
zero, some members have a stretch and some have none. The answer is then
"nothing crosses between the windows" for all of them, though nothing was read
there.

## What it can cost

No wrong certificate was found, and none is expected: `prove` logs the
undecided length, so the leaf holds an escalation and bisects. What is wrong
is the build over that leaf, and any reader that drops the record. At `f64` a
length is undecided only where it is no number.

By reading, on PR 10731's review and lane. No fixture reaches it.

## The fix

Skip where the length is decided not positive, and hand an undecided one up as
the refusal it is (`JunctionEndUnread`, as an unread window is).
