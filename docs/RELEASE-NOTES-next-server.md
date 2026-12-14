# Server and web client, for the next release

Written as the changes landed, one line each: what was wrong, what it does now.
The phone notes live in the release body; these belong beside them.

## Fixed

- Saving a setting with a body the server could not read answered 200 and changed
  nothing, so a failed save looked saved. It now answers 400 and says the body was
  not valid JSON.
- One corrupt row in the database took a whole screen with it: the activity list,
  the webhook endpoint list and the delivery log all answered 500 for every row
  because one of them would not parse. The bad row is reported in the log and
  skipped, and the rest of the list renders.
- A thumbnail the server could not make was reported as "no thumbnail for this
  file", which blames the file for a broken ffmpeg. It now answers 503 and says
  the thumbnail could not be made.
- "Link copied" could appear when the browser had blocked the copy and the
  clipboard was empty. It now says the copy did not go through and asks you to
  select the link instead.
- Opening a text file whose preview failed left "Loading..." on the screen
  forever. It now says what went wrong.
- An upload whose saved progress could not be read started again from the first
  chunk without a word. The transfer row now says the progress could not be read
  and that it is sending from the start.
- An FTP client that tried to create a folder that was already there, or used a
  name the server cannot store, got the same "550 Could not create directory" for
  both. It now gets "already exists" or the actual reason.
- A webhook that could not be queued left the event stored with no delivery and a
  log line that did not say which event it was. The line now names the event.
- The reason for a server error was only logged when a debug flag was set, while
  the failure itself was always logged: the one line that explained a 500 was the
  one missing. It is always logged now.
- A host that never resolved held webhook delivery open indefinitely. Resolution
  now gives up after five seconds and the delivery is retried.
- The pairing code's countdown kept running after you left the screen. It stops.
- A request the server never answered left the screen waiting with no end. Every call
  now gives up after thirty seconds, five minutes for an upload chunk and for the
  step that assembles a finished upload, and says the server did not answer in time
  so you can try again.

## Changed

- An empty or unreadable request body on the endpoints that need one now answers
  `400 bad_json` instead of `400 bad_request`.
- The thumbnail route answers `503 thumb_failed` where it used to answer
  `415 no_thumb` for a file it could not process. A type with no thumbnail still
  answers `415`.
