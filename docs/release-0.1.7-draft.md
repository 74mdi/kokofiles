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

## The layout audit is clean, and repeatable

Seven window sizes, one run each: 320x400, 400x360, 400x400, 450x300, 640x430, 900x600 and
1280x860. Every run reported 0 unexplained problems and 0 known ones, and every run removed
the 14 items it made. That is the first time this audit can be called clean without a
caveat, and what makes it repeatable is the fixture: the audit builds its own data through
the API before the first screen is drawn - files at the root, a folder with files in it,
three links, two items in the trash - keeps the ids the server returns, and removes exactly
those afterwards. The same sizes on a server with no shares and an empty trash used to
report floors that assumed rows, which read as a broken client and was really an empty
database.
- It refuses to run at all when more than one process is listening on the server's port,
  because that splits a run between two databases and produced a week of "0 here, 5 there".
- The desktop's checks: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`, and the server's `bun test` (including three tests that pin the purge
  behaviour above). CI is the authority for these: the Linux job on the release commit runs
  all three.
