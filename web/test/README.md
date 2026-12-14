# Web client tests

`bun test web/test` (or `bun run test:web`). No DOM, no browser, no server: the modules
under test are imported directly and their network, worker, clipboard and storage
dependencies are replaced with the smallest fakes that behave like the real thing.

The client is hand-rolled DOM, so most of it is rendering, and rendering is what the
harness photographs. These tests cover the logic that fails *silently* instead, where a
screenshot would still look right:

- **`api.test.ts`** — the request layer. The session cookie goes on every call; a JSON body
  is labelled; a refusal keeps the server's code and sentence; an error with no body still
  names the status; a body that is not JSON does not replace the real message with a parse
  error; a 401 tells the app to sign in and still fails the call; an unreachable server is
  an offline message and a slow one a timeout with the budget in it; and the share calls
  post and delete the right paths.
- **`upload.test.ts`** — the upload state machine. A fresh upload goes queued, hashing,
  uploading, done and forgets its pending id; the same file queued twice is one transfer;
  an interrupted upload resumes at the chunk after the last one the server has and reports
  how much it already sent; when the progress cannot be read the transfer starts again
  *and says so* rather than quietly beginning at the first chunk; a failed chunk lands in
  error with the server's sentence and never claims to be done.
- **`copy.test.ts`** — the copy path. True when the clipboard took the text, the
  selection-and-execCommand fallback when it did not, and false when both fail, so the
  message can say the copy did not go through instead of "Link copied".
