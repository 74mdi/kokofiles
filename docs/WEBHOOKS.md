# Webhooks

Two directions, both useful for bots:

- **Inbound**: a bot uploads a file with one `curl`, using a token scoped to one folder.
- **Outbound**: KFiles tells your bot when something happened, with a signature your bot can verify.

## Inbound: a bot uploads a file

The response carries the record under `.token` and the secret itself under `.secret`
(`{ "token": { "id": …, "prefix": … }, "secret": "whk_…" }`), and that is the only time the
secret is shown: the server stores its hash, not the token.

Create a token in **Webhooks → New token**. Choose a folder, an optional size cap and an optional expiry. The token is shown once; KFiles stores only its hash.

```sh
curl -X POST "https://files.example.com/hook/whk_yourtokenhere?path=/bot-uploads" \
  -H "X-Filename: report.pdf" \
  -H "Content-Type: application/octet-stream" \
  --data-binary @report.pdf
```

`201` and the created file:

```json
{"ok":true,"file":{"id":"01J...","name":"report.pdf","size":18422,"mime":"application/pdf","sha256":"9f2c..."},"deduped":false,"saved_bytes":0}
```

Options:

- `?path=/sub/folder` inside the token's folder; anything outside is `403 out_of_scope`.
- `?name=other.pdf` or the `X-Filename` header sets the stored name. Without either, the name is `upload-<timestamp>.bin`.
- `multipart/form-data` works too: `curl -F "file=@report.pdf" "https://host/hook/TOKEN"`. The filename comes from the form part unless `?name=` or `X-Filename` says otherwise.
- A body over the token's `max_bytes` is `413`; over the global limit is also `413`. The size is checked from `Content-Length` before the body is read, and enforced again while streaming.
- An expired token is `403 expired`, a disabled one `403 disabled`, an unknown one `404 unknown_token`.

Every hit is logged: time, IP, bytes, filename, result, dedup flag. Open it from the token's log button.

Sending the same bytes twice stores them once: the second response has `"deduped": true` and `saved_bytes`.

## Outbound: your bot hears about events

Create an endpoint in **Webhooks → New endpoint** with a URL and a list of events (`*` for all). You get a `whsec_...` secret; store it.

Events: `file.uploaded`, `file.downloaded`, `file.deleted`, `share.created`, `upload.failed`, `backup.completed`.

Headers, per the Standard Webhooks spec:

```
webhook-id: 01J8Z...
webhook-timestamp: 1797000000
webhook-signature: v1,<base64 hmac>
```

The signature is HMAC-SHA256 over `"{id}.{timestamp}.{raw body}"`, keyed with the secret **after** the `whsec_` prefix, base64 encoded. Verify the raw body before parsing it: reserialising JSON changes the bytes and breaks the signature.

Body:

```json
{"type":"file.uploaded","timestamp":"2026-12-11T14:00:00.000Z","data":{"ownerId":"...","fileId":"...","name":"report.pdf","size":18422,"sha256":"9f2c...","path":"/bot-uploads/report.pdf","deduped":false,"source":"webhook"}}
```

Delivery rules:

- 15 second timeout. Answer 2xx quickly, then do the work.
- Retried only on transient failures: connection errors, timeouts, 5xx, 429. Never on 4xx.
- Five attempts with exponential backoff and jitter, then dead-lettered in the log.
- `webhook-id` is stable across attempts; dedupe on it.
- Outbound URLs that resolve to private or link-local addresses are refused unless `[webhooks] allow_private_targets = true`.

### Verify in Node

```js
import { createHmac, timingSafeEqual } from "node:crypto";

function verify({ id, timestamp, signature, body, secret, toleranceSeconds = 300 }) {
  if (Math.abs(Math.floor(Date.now() / 1000) - Number(timestamp)) > toleranceSeconds) return false;
  const expected = "v1," + createHmac("sha256", Buffer.from(secret.replace(/^whsec_/, ""), "base64"))
    .update(`${id}.${timestamp}.${body}`)
    .digest("base64");
  const a = Buffer.from(expected);
  const b = Buffer.from(signature);
  return a.length === b.length && timingSafeEqual(a, b);
}

// express
app.post("/kfiles", express.raw({ type: "application/json" }), (req, res) => {
  const body = req.body.toString("utf8");
  const ok = verify({
    id: req.get("webhook-id"),
    timestamp: req.get("webhook-timestamp"),
    signature: req.get("webhook-signature"),
    body,
    secret: process.env.KFILES_WEBHOOK_SECRET,
  });
  if (!ok) return res.status(400).send("bad signature");
  res.status(200).send("ok");
  handle(JSON.parse(body));
});
```

### Verify in Python

```python
import base64, hashlib, hmac, time

def verify(secret: str, headers: dict, raw: bytes, tolerance=300) -> bool:
    msg_id = headers["webhook-id"]
    ts = headers["webhook-timestamp"]
    if abs(int(time.time()) - int(ts)) > tolerance:
        return False
    key = base64.b64decode(secret.removeprefix("whsec_"))
    expected = "v1," + base64.b64encode(
        hmac.new(key, f"{msg_id}.{ts}.".encode() + raw, hashlib.sha256).digest()
    ).decode()
    return hmac.compare_digest(expected, headers["webhook-signature"])

# flask
@app.post("/kfiles")
def kfiles():
    raw = request.get_data()
    if not verify(SECRET, request.headers, raw):
        return "", 400
    event = request.get_json()
    ...
    return "", 200
```

### Verify in shell

```sh
#!/bin/sh
# verify.sh <secret> <webhook-id> <webhook-timestamp> <signature> <body-file>
secret=$1; id=$2; ts=$3; sig=$4; body=$5
key=$(printf '%s' "${secret#whsec_}" | base64 -d | xxd -p -c 256)
expected="v1,$(printf '%s' "$id.$ts." | cat - "$body" | openssl dgst -sha256 -mac HMAC -macopt hexkey:$key -binary | base64)"
if [ "$expected" = "$sig" ]; then echo ok; else echo "bad signature" >&2; exit 1; fi
```

## Testing it

- **Test** on an endpoint sends a signed `ping` immediately and records the result in the delivery log.
- A local bot needs `[webhooks] allow_private_targets = true` in `kfiles.config.toml`, because `127.0.0.1` is refused by default.
- The delivery log shows state (`delivered`, `pending`, `dead`), attempts and the last status code.
