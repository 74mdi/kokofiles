# Draft notes for the next desktop release

Not published. The release page is his.

## KFiles desktop 0.1.18

How long the window waits before it admits a server is not answering.

## Fixed

- **A wedged server is named in half a minute, not two.** The client had a single two minute
  timeout for every request, so a server that accepted the connection and never answered left
  the window on a skeleton for two minutes before it said anything. Listings and saves now give
  up after thirty seconds, and the requests that carry bytes - downloads, zips, whole-file reads
  - get ten minutes, because a large archive over a slow link legitimately takes that long and
  cutting it off would fail a transfer that was arriving fine.
- **Startup no longer queues three doomed requests.** With the shorter timeout the window still
  said nothing for 62 seconds, because the design fetch waited thirty and the sign-in check
  behind it waited thirty more to learn the same thing. A design fetch that fails on the network
  now ends the attempt there.

- **The line under the message is a sentence now.** A failure caused by the network used to
  print the HTTP library's own setting name - "timeout: global" - directly under a sentence that
  had already said what happened. It now says "The server did not answer in time." or "The
  connection failed."

## How this was checked

- With a server that accepts the connection and never answers (`scripts/slow-server.py -1`), and
  a probe that reports how long the window waits before it says something: 62.0 seconds on the
  build with the split timeouts and the queue, 30.5 seconds after the queue was removed, both
  with the same sentence - "Couldn't reach the server. It may be down, or this machine can't see
  it." The frame is that state.
- The published AppImage's checksum matches the shipped SHA256SUMS, it prints
  `kfiles-desktop 0.1.18`, and it refuses the probe flags as unknown arguments.

## What was not tested

- A large archive over a genuinely slow link: the ten minute ceiling is a constant, not a
  measurement. What was measured is that a never-answering server no longer holds the window.
- The three that are his call: dropping a file on the list, PDF and video preview, and the
  Windows window.
- Windows: the same source builds and its tests run on `windows-latest`. Nobody has opened the
  window there.
