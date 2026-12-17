# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.12

A bug a person hits without being able to name it: the search box asked the server once per
character, and the answers could arrive in any order.

## Fixed

- **Typing in the search box no longer sends a request per keystroke.** Five characters meant
  five full listings, each a round trip, and on a slow link the list flickered through every
  prefix of the word. The box now waits 250 ms after the last keystroke and asks once.
  Measured with the search probe, typing "zebra" one character at a time: 5 listing requests
  before, 1 after.
- **A late answer can no longer land under the wrong query.** The list refresh had no
  staleness guard - the page loader has had one for a while - so the reply to "ph" arriving
  after the reply to "photo" put the wrong rows under the right search box, with nothing on
  screen to say so. Every listing now carries a sequence number and an older answer is
  dropped instead of applied.

## What was not tested

- How the window behaves while a request hangs. The debounce means fewer requests, not faster
  ones, and a stalled server is a different question from a slow typist; that is the next
  probe, not something this build claims.
- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
- A real wheel or trackpad: the scroll offsets in the screenshots were set by the client's own
  review property, not by fingers.
- The probe flags are not in this build: they are compiled out of a release build and refused
  as unknown arguments, which is checked on the published binary before this page goes up.
