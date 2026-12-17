# Drag and drop: why the desktop does not accept a dropped file

The web client accepts a drop anywhere over the file list and uploads what was dropped
into the folder on screen (`web/src/views/files.ts`, the `dragover`/`drop` handlers on the
outlet). The desktop client does not, and this file is here so that nobody has to work out
again why not.

## The short version

The windowing backend this client runs on does not deliver OS drag-and-drop events to the
application at all. Slint's core has the receiving side of drag and drop, and Slint's
language has a `DropArea` for it, but the winit backend never forwards a drop, so a
`DropArea` in our `.slint` files would compile, look right in a screenshot, and do nothing
when a person drags a file from their file manager onto the window.

## What was checked, on Slint 1.19.1

- `i-slint-core` has the receiving side: `MouseEvent::Drop` and `MouseEvent::DragMove` in
  `input.rs`, and `WindowInner::process_drag_event` as the entry point a backend is meant
  to call.
- `i-slint-backend-winit-1.19.1` never calls it. Searching that crate's source for
  `DroppedFile`, `HoveredFile`, `DropEvent` or `process_drag_event` finds nothing: winit's
  own `WindowEvent::DroppedFile` is not handled, so the event stops at the backend.
- `slint-1.19.1/tests/native_drag.rs` exercises `DropArea` and `DragArea` through the
  testing backend's `set_simulate_native_drag`, which is a simulation, not the winit path.
  A green test there says nothing about this client's window.

## The options, and what each costs

**A. Do nothing and say so.** The person uploads with the button, which works and is
checked (`--upload-probe`, `--resume-probe`). Cost: none. This is what the client does
today, and the release notes say it.

**B. Draw a drop target and wire a `DropArea` anyway.** It compiles, and it cannot fire.
That is the defect class this project has spent its time removing: a control that looks
like it works. Do not do this.

**C. Own the window: a platform adapter of our own.** Replacing Slint's winit backend means
writing the event loop and the window adapter ourselves so that `DroppedFile` reaches
`process_drag_event`. It works, and it puts the whole window on us rather than on Slint, so
every Slint upgrade becomes our problem. Days of work for one feature.

**D. Carry a patch to the winit backend.** Handle `WindowEvent::DroppedFile` and
`WindowEvent::HoveredFile` in the backend and pass them to `process_drag_event`. Small, and
real. The cost is that we own that patch across every Slint upgrade, and that the drop
itself cannot be checked here: nothing headless can perform an OS drop. The check would be
the patch in the tree, the `DropArea` wired to the same upload path the button uses, a unit
test for turning dropped paths into uploads, and the drop itself a manual step on a machine
with a file manager.

## Where this stands

A, for now. D is written down rather than lost, and it is the user's decision to make,
because carrying a patch against a dependency is a commitment about who maintains what.

If D is taken on, the work is: the patch, the `DropArea` over the file list with the
client's own drop state drawn (not the OS's), the paths handed to `start_uploads`, a unit
test for the path handling, and a line in the notes saying the drop itself was performed by
hand, on which machine, and what happened.
