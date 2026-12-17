# Draft notes for the next desktop release

Not published anywhere, and not the release page: the words on that page are his, and this
file is what they are written from when he asks for the release.

## Fixed

- **A file that had ever been shared could never be deleted for good.** Revoking a link left
  the share row in the database, and the row's reference to the file made the delete fail:
  the person saw "the server hit an error handling that request", the file stayed in the
  trash, and emptying the trash failed the same way for the whole trash. A revoked link now
  goes with the file. A link that is still live keeps the file, and the answer says why.
- **The trash says why it did not empty.** A file with a live link cannot be deleted behind
  someone's back, and the page now prints the server's own sentence under the header - "This
  file has a live link. Revoke the link first.", or "2 files have live links, so they stay in
  the trash, starting with notes.txt. Revoke the links, then empty the trash again." - with
  the list still there underneath it.
- **A dialog's body was sized from an estimate, so a wrapped sentence cut its own field off.**
  At 320 px wide the rename sheet's name field was half hidden behind the buttons with no
  scroll bar, because the panel worked its body height out from constants and the layout
  needed more. The body is now the larger of the two.

## A difference from the web client, on purpose

- **The web accepts a file dropped on the list; this client does not.** The desktop draws
  every pixel itself, and the window backend it builds on (i-slint-backend-winit 1.19.1)
  does not pass an operating-system drop to the app at all, though the toolkit underneath it
  can receive one. Carrying a patch against that backend is his call, not a thing to spend
  quietly; `docs/DESKTOP-DRAG-AND-DROP.md` has the four options and what each costs. Until
  then, dropping a file on the window does nothing, and this line is here so nobody has to
  find that out by trying it.

## How it was checked

- The layout audit runs at 320x400, 400x360, 400x400, 450x300, 640x430, 900x600 and
  1280x860 and reports 0 unexplained problems on data it builds itself through the API
  before the run and removes after it, so the numbers are about the client and not about
  how full the server happened to be.
- It refuses to run at all when more than one process is listening on the server's port,
  because that splits a run between two databases and produced a week of "0 here, 5 there".
- The desktop's checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, and the server's `bun test` (46 tests, including three that pin the purge
  behaviour above).
