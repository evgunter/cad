---
id: a-menu-in-a-menu-has-an-empty-tab-stop
kind: issue
title: A menu inside a menu still has a tab stop that is nothing, which egui leaves no way to remove
status: open
opened: 2026-12-23
priority: P3
cost: E
refs: [a-toolbar-menu-by-keyboard-has-an-empty-stop-and-stays-open]
---

## Finding

`widgets::menu` (`crates/viewer/src/widgets.rs`) gives a menu's background
a sense that takes no keyboard, so `Tab` goes from the button to the
menu's first entry. A menu inside a menu is drawn by egui's own submenu
(`egui` 0.36.1, `containers/menu.rs`, `SubMenu::show`), which builds its
popup itself and passes no sense on. Its background keeps egui's default,
which takes the keyboard, so the first `Tab` into it stops on nothing.

The one such menu today is the unit door in a value field's `…` menu
(`widgets::doors_list`).

## Ways on

- egui's `SubMenu` or `MenuConfig` taking a sense: a change upstream.
- The unit's options listed in the `…` menu itself, under a heading, with
  no menu in it. That changes what a person sees.
- A submenu of our own from `Popup`. It would copy egui's rules for hover
  and for which menu is open, so it is not worth one stop.

## Priority

The keyboard's rules in `crates/viewer/README.md` mark this *Not yet*. P3
and not the default P1: the effect is one more `Tab` on the way to a
unit, and every entry is reached and works.
