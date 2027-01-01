// The events this server can emit, and the only ones a subscriber may ask for.
//
// One list, owned here because here is where the emits live. The clients used to
// carry their own copies - a form offering one set and a sentence naming another -
// and they drifted: upload.failed was offered for months with nothing behind it,
// and file.downloaded fired without appearing in either sentence.
//
// test/webhook-events.test.ts reads this list against every app.emit in the source,
// so an emit that is not here, or a name here that nothing emits, fails the suite.
export const WEBHOOK_EVENTS = [
  "file.uploaded",
  "file.downloaded",
  "file.deleted",
  "share.created",
  "backup.completed",
  "upload.failed",
] as const;

export type WebhookEvent = (typeof WEBHOOK_EVENTS)[number];
