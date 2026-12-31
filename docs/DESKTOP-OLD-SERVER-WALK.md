# Walking the desktop client against an older server

Updating the app and the server on different days is a state people live in, so the desktop
has to answer honestly when it is pointed at a server that says less than it does. Three
defects in a row came out of that path - an unnamed file (0.1.114), a folder used as the
fallback's control row (0.1.116), a search row carrying the path that was searched from
rather than the one the file is in (0.1.116) - so on 2026-12-31 the path was walked end to
end on the released 0.1.116 binary rather than waiting for the next frame about something
else to surface a fourth.

The rig: the released `.deb` unpacked (`usr/bin/kfiles-desktop`, sha256
`76397410330fac594b645171f1da28417d0125b7ee6469e9d31c841829e24d29`, prints
`kfiles-desktop 0.1.116`), the server at the commit it was built with, and a stand-in in
front of it that drops `skipped` from batch answers and answers 405 to HEAD, so the
older-server fallback is the code that runs. Every claim below was checked against the
server's own listings afterwards, not against the picture alone.

| Path walked | What the client said | Server state afterwards | True? |
| --- | --- | --- | --- |
| Folder-first Move, one file purged elsewhere first | "Moved 1 of 2 files. notes.txt was already gone." | notes.txt gone from the tree, the other file moved | yes |
| Folder-first Trash, one file purged elsewhere first | "Moved 1 of 2 files to the trash. One of them was already gone." | trashed file in the trash, purged file nowhere | yes, and the unnamed form is the limit 0.1.114's notes state: a trashed and a purged file both answer 404 |
| Trash page Restore | "Restored", row leaves the list | file back in its folder, trash count 15 to 14 | yes |
| A folder row's ZIP button | "Saved to Downloads: archive (2).zip" | 150 B on disk, matching a folder that holds one 0-byte file | yes |
| Move with a folder and a file ticked | "Moved 1 of 2 files. archive was already gone." | `archive` still in the folder, untouched; only the file moved | **no** - fixed in 0.1.117 |

The last row is the family again: the sentence was built from what was sent rather than from
what the route did with it. The batch route acts on files, so the folder's id came back
skipped and was named as gone while the folder sat in the list. 0.1.117 sends only the file
ids, counts the sentence over them, and gives a ticked folder its own clause in the selection
bar's words ("1 folder stayed: a folder cannot be moved from here"). Folder move itself is
still missing from the desktop; the bar states that limit, and the clause repeats it rather
than counting the folder as a file.

The lesson worth keeping: a frame is only half the check. Read the picture, then read the
server, then compare the sentence with both.
