// The KFiles API, as docs/API.md describes it. One place knows about URLs, the
// session cookie and what an error looks like, which is the same job
// web/src/api.ts does for the browser.

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::Mutex;
use std::time::Duration;

use crate::format::encode;

/// `status` and `code` are kept even where only the message is shown: a caller that
/// wants to branch on 401 or on `chunk_hash` should not have to parse the text.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ApiError {
    pub status: u16,
    pub code: String,
    pub message: String,
}

/// Runs one blocking call on a thread of its own and answers the switch while it waits.
///
/// A blocking call cannot be interrupted from outside - the reason the download's request
/// and body moved to a worker thread in 0.1.106 and 0.1.107 - so the side that answers the
/// person waits a fifth of a second at a time and looks at the switch on every turn. The
/// call is left where it is if the switch fires: a chunk already on the wire is not cut off,
/// and the server keeps an open upload that the same file can resume from.
fn with_cancel<T: Send + 'static>(
    cancel: Option<&std::sync::atomic::AtomicBool>,
    work: impl FnOnce() -> Result<T> + Send + 'static,
) -> Result<T> {
    let (done_in, done) = std::sync::mpsc::sync_channel::<Result<T>>(1);
    let handle = std::thread::Builder::new()
        .name("kfiles-call".into())
        .spawn(move || {
            let _ = done_in.send(work());
        });
    if let Err(err) = handle {
        return Err(ApiError {
            status: 0,
            code: "read".into(),
            message: format!("The request could not start: {}", err),
        });
    }
    loop {
        match done.recv_timeout(Duration::from_millis(200)) {
            Ok(result) => return result,
            Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                let pressed = cancel
                    .map(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
                    .unwrap_or(false);
                if pressed {
                    return Err(ApiError {
                        status: 0,
                        code: "cancelled".into(),
                        message: "Cancelled.".into(),
                    });
                }
            }
            // The call went away without an answer, which is a panic rather than a reply.
            Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                return Err(ApiError {
                    status: 0,
                    code: "read".into(),
                    message: "The request stopped before it answered.".into(),
                });
            }
        }
    }
}

/// One thing the download's worker thread has to say: the length the server declared, bytes,
/// the end of the body, or why it stopped. A separate `End` rather than a closed channel,
/// because a worker that panics also closes the channel and the two must not look the same.
/// `Failed` carries the server's own words - a refusal or a transport error is already a
/// finished sentence - while `ReadFailed` is a body that stopped and needs the count that
/// only the writing side has.
enum DownloadBlock {
    Head { total: Option<u64> },
    Data(Vec<u8>),
    End,
    Failed(ApiError),
    ReadFailed(std::io::Error),
}

impl std::fmt::Display for ApiError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl From<ureq::Error> for ApiError {
    fn from(err: ureq::Error) -> Self {
        // A timeout is not the network failing. The server was reached and then stopped
        // answering, which is a different thing to tell a person: one says the connection
        // is gone, the other says the other end went quiet and the work in hand is still
        // there. Both used to arrive here as "network".
        let silent = matches!(&err, ureq::Error::Timeout(_));
        ApiError {
            status: 0,
            code: if silent {
                "silent".into()
            } else {
                "network".into()
            },
            message: err.to_string(),
        }
    }
}

pub type Result<T> = std::result::Result<T, ApiError>;

/// Debug-only: every request this client sends, so a probe can say what a press actually
/// sent rather than what the code appears to do. A button that looks guarded because its
/// sheet closed can still put two requests on the wire.
#[cfg(probes)]
pub static REQUESTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Debug-only: what each request was, in order, so a probe can say which requests a press
/// sent rather than only how many.
#[cfg(probes)]
pub static SENT: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[cfg(probes)]
fn record(method: &str, path: &str) {
    if let Ok(mut log) = SENT.lock() {
        log.push(format!(
            "{} {}",
            method,
            path.split('?').next().unwrap_or(path)
        ));
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_design")]
    pub design: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_scale")]
    pub scale: String,
    #[serde(default)]
    pub accent: String,
    #[serde(default = "default_density")]
    pub density: String,
    #[serde(default = "default_motion")]
    pub reduced_motion: String,
    #[serde(default = "default_clean")]
    pub auto_clean_days: i64,
}

fn default_design() -> String {
    "ink".into()
}
fn default_theme() -> String {
    "system".into()
}
fn default_scale() -> String {
    "stone".into()
}
fn default_density() -> String {
    "comfortable".into()
}
fn default_motion() -> String {
    "auto".into()
}
fn default_clean() -> i64 {
    30
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            design: default_design(),
            theme: default_theme(),
            scale: default_scale(),
            accent: String::new(),
            density: default_density(),
            reduced_motion: default_motion(),
            auto_clean_days: default_clean(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Storage {
    #[serde(default)]
    pub files: i64,
    #[serde(default)]
    pub logical_bytes: f64,
    #[serde(default)]
    pub stored_bytes: f64,
    #[serde(default)]
    pub saved_bytes: f64,
    #[serde(default)]
    pub blobs: i64,
    #[serde(default)]
    pub trash_files: i64,
    #[serde(default)]
    pub trash_bytes: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Me {
    pub user: User,
    pub settings: Settings,
    pub storage: Storage,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FileRow {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub size: f64,
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub thumb: bool,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FolderRow {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub updated_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Crumb {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FolderRef {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub name: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Listing {
    /// The folder this listing is of. The web client's Zip link is
    /// `/api/folders/{listing.folder.id}/zip`, so the desktop needs the id too.
    #[serde(default)]
    pub folder: Option<FolderRef>,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub breadcrumbs: Vec<Crumb>,
    #[serde(default)]
    pub folders: Vec<FolderRow>,
    #[serde(default)]
    pub files: Vec<FileRow>,
    #[serde(default)]
    pub total_files: i64,
    #[serde(default)]
    pub total_folders: i64,
}

#[derive(Debug)]
pub struct Api {
    // The address is behind a lock because sign-in can change it: the window's client is
    // built before anyone has typed a server, so the session a sign-in makes has to carry
    // its address as well as its cookie or the window keeps talking to nothing.
    base: std::sync::Mutex<String>,
    cookie: Mutex<Option<String>>,
    /// The requests that should give up quickly: listings, saves, small reads.
    agent: ureq::Agent,
    /// The requests that carry bytes: a download, a zip, a whole-file read.
    stream_agent: ureq::Agent,
}

/// How much of a JSON answer to read. A listing of 2000 files and a token log are the
/// biggest documents the client asks for; neither is close to this.
const JSON_BODY_LIMIT: u64 = 64 * 1024 * 1024;

/// What an upload actually did on the wire. "It arrived" is not enough to tell a
/// continued transfer from one that started over, so the counts come back too.
// Its two fields are read by the upload probe, which is compiled out of release builds,
// so the struct is allowed to look unused there rather than being split in two.
#[cfg_attr(not(probes), allow(dead_code))]
#[derive(Debug, Clone)]
pub struct UploadReport {
    pub sent: usize,
    pub skipped: usize,
    /// The id the server gave the file. A probe that uploaded it can then find that exact
    /// row instead of looking for it by name, which is the difference between acting on
    /// something it made and acting on something that happens to share a name.
    pub id: String,
}

impl Api {
    pub fn new(base: &str, cookie: Option<String>) -> Self {
        // Two timeouts, because two kinds of request. A listing or a settings save that has
        // not answered in thirty seconds is a server that is not answering, and the window
        // should say so while the person is still looking at it. A download or a zip is
        // bytes on the wire: a large one over a slow link legitimately takes minutes, and
        // cutting it off at the same thirty seconds would fail an archive that was arriving
        // perfectly well.
        let quick = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(30)))
            .build();
        let stream = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(600)))
            .build();
        Api {
            base: std::sync::Mutex::new(base.trim_end_matches('/').to_string()),
            cookie: Mutex::new(cookie),
            agent: ureq::Agent::new_with_config(quick),
            stream_agent: ureq::Agent::new_with_config(stream),
        }
    }

    pub fn base(&self) -> String {
        self.base.lock().expect("base lock").clone()
    }

    /// Adopts the address a sign-in used. Without this a first sign-in, made from an app
    /// that had no server saved, signs in and then lists against an empty address.
    pub fn set_base(&self, base: &str) {
        *self.base.lock().expect("base lock") = base.trim_end_matches('/').to_string();
    }

    /// The full address of a path on the server this client is talking to.
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base.lock().expect("base lock"), path)
    }

    pub fn cookie(&self) -> Option<String> {
        self.cookie.lock().expect("cookie lock").clone()
    }

    fn finish(&self, mut res: ureq::http::Response<ureq::Body>) -> Result<(u16, Vec<u8>)> {
        let status = res.status().as_u16();
        if let Some(raw) = res
            .headers()
            .get("set-cookie")
            .and_then(|v| v.to_str().ok())
        {
            if let Some(pair) = raw.split(';').next() {
                if let Some((name, value)) = pair.split_once('=') {
                    if name.trim() == "kf_session" {
                        let value = value.trim().to_string();
                        *self.cookie.lock().expect("cookie lock") = if value.is_empty() {
                            None
                        } else {
                            Some(format!("kf_session={}", value))
                        };
                    }
                }
            }
        }
        // Every JSON answer goes through here, and a folder with 2000 files is a big
        // document. ureq stops at 10 MiB by default, which would surface as the same
        // opaque "response body is larger than request limit" a large download gave.
        let body = res
            .body_mut()
            .with_config()
            .limit(JSON_BODY_LIMIT)
            .read_to_vec()
            .map_err(ApiError::from)?;
        Ok((status, body))
    }

    fn error(status: u16, body: &[u8]) -> ApiError {
        let value: Value = serde_json::from_slice(body).unwrap_or(Value::Null);
        ApiError {
            status,
            code: value
                .get("error")
                .and_then(|v| v.as_str())
                .unwrap_or("error")
                .to_string(),
            message: value
                .get("message")
                .and_then(|v| v.as_str())
                .map(|s| s.to_string())
                .unwrap_or_else(|| format!("Request failed ({}).", status)),
        }
    }

    fn get(&self, path: &str) -> Result<Vec<u8>> {
        #[cfg(probes)]
        record("GET", path);
        #[cfg(probes)]
        REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut req = self.agent.get(&self.url(path));
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req.call().map_err(ApiError::from)?;
        let (status, body) = self.finish(res)?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(Self::error(status, &body))
        }
    }

    fn send_json(&self, method: &str, path: &str, body: &Value) -> Result<Vec<u8>> {
        #[cfg(probes)]
        record(method, path);
        #[cfg(probes)]
        REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let url = self.url(path);
        let mut req = match method {
            "POST" => self.agent.post(&url),
            "PATCH" => self.agent.patch(&url),
            _ => self.agent.put(&url),
        };
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req.send_json(body).map_err(ApiError::from)?;
        let (status, body) = self.finish(res)?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(Self::error(status, &body))
        }
    }

    fn post_empty(&self, path: &str) -> Result<Vec<u8>> {
        #[cfg(probes)]
        record("POST", path);
        #[cfg(probes)]
        REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut req = self.agent.post(&self.url(path));
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req.send_empty().map_err(ApiError::from)?;
        let (status, body) = self.finish(res)?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(Self::error(status, &body))
        }
    }

    fn delete(&self, path: &str) -> Result<Vec<u8>> {
        #[cfg(probes)]
        record("DELETE", path);
        #[cfg(probes)]
        REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut req = self.agent.delete(&self.url(path));
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req.call().map_err(ApiError::from)?;
        let (status, body) = self.finish(res)?;
        if (200..300).contains(&status) {
            Ok(body)
        } else {
            Err(Self::error(status, &body))
        }
    }

    fn json<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let body = self.get(path)?;
        serde_json::from_slice(&body).map_err(|err| ApiError {
            status: 0,
            code: "decode".into(),
            message: err.to_string(),
        })
    }

    // ---- endpoints ----

    pub fn design_json(&self) -> Result<Value> {
        let body = self.get("/api/design.json")?;
        serde_json::from_slice(&body).map_err(|err| ApiError {
            status: 0,
            code: "decode".into(),
            message: err.to_string(),
        })
    }

    pub fn signed_in(&self) -> Result<bool> {
        let body = self.get("/api/auth/state")?;
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        Ok(value
            .get("signed_in")
            .and_then(|v| v.as_bool())
            .unwrap_or(false))
    }

    pub fn me(&self) -> Result<Me> {
        self.json("/api/auth/me")
    }

    pub fn login(&self, username: &str, password: &str) -> Result<()> {
        let body = serde_json::json!({ "username": username, "password": password });
        self.send_json("POST", "/api/auth/login", &body)?;
        Ok(())
    }

    pub fn logout(&self) -> Result<()> {
        self.post_empty("/api/auth/logout")?;
        Ok(())
    }

    pub fn list(&self, path: &str, query: &str, sort: &str, dir: &str) -> Result<Listing> {
        let mut url = format!(
            "/api/files?path={}&limit=2000&sort={}&dir={}",
            encode(path),
            encode(sort),
            encode(dir)
        );
        if !query.is_empty() {
            url.push_str(&format!("&q={}", encode(query)));
        }
        self.json(&url)
    }

    pub fn save_settings(&self, body: &Value) -> Result<()> {
        self.send_json("PATCH", "/api/settings", body)?;
        Ok(())
    }
}

// ---- shares, webhooks, devices, trash, settings ----

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Share {
    pub id: String,
    #[serde(default)]
    pub slug: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub file_id: String,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub password: bool,
    #[serde(default)]
    pub downloads: i64,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub revoked: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Token {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub prefix: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub max_bytes: i64,
    #[serde(default)]
    pub expires_at: Option<i64>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub last_used_at: Option<i64>,
    #[serde(default)]
    pub curl: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Hit {
    #[serde(default)]
    pub id: String,
    #[serde(default)]
    pub ts: i64,
    #[serde(default)]
    pub ip: String,
    #[serde(default)]
    pub bytes: i64,
    #[serde(default)]
    pub filename: Option<String>,
    #[serde(default)]
    pub result: String,
    #[serde(default)]
    pub status: i64,
    #[serde(default)]
    pub dedup: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Endpoint {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub events: Vec<String>,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub created_at: i64,
}

/// What an endpoint said to a test ping: the HTTP status it answered with, and whether
/// that status was a success. Zero status means the request never got an answer.
pub struct PingOutcome {
    pub ok: bool,
    pub status: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Delivery {
    #[serde(default)]
    pub id: String,
    #[serde(rename = "type", default)]
    pub kind: String,
    #[serde(default)]
    pub state: String,
    #[serde(default)]
    pub attempts: i64,
    #[serde(default)]
    pub last_status: Option<i64>,
    #[serde(default)]
    pub last_error: Option<String>,
    #[serde(default)]
    pub created_at: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Device {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub platform: String,
    #[serde(default)]
    pub created_at: i64,
    #[serde(default)]
    pub last_seen_at: Option<i64>,
    #[serde(default)]
    pub revoked_at: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct PairQr {
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub payload: String,
    #[serde(default)]
    pub svg: String,
    #[serde(default)]
    pub expires_at: i64,
    #[serde(default)]
    pub fingerprint: String,
    #[serde(default)]
    pub url: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TrashEntry {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub size: f64,
    #[serde(default)]
    pub deleted_at: i64,
    #[serde(default)]
    pub mime: String,
}

/// What a batch did, in the terms a sentence has to be built from: how many ids the server
/// acted on, and which ids it could not find when it says so.
#[derive(Debug, Clone, Default)]
pub struct BatchAnswer {
    pub count: usize,
    pub skipped: Option<Vec<String>>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Trash {
    #[serde(default)]
    pub files: Vec<TrashEntry>,
    #[serde(default)]
    pub folders: Vec<TrashEntry>,
    #[serde(default)]
    pub retention_days: i64,
    /// Folders past the retention the sweep will not take because something in them is live.
    /// The sentence names these, and only these, instead of hedging for everyone.
    #[serde(default)]
    pub held_folders: Vec<HeldFolder>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct HeldFolder {
    #[serde(default)]
    pub name: String,
    /// What the trash row prints, so the sentence names the folder with the same string.
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub files: i64,
    #[serde(default)]
    pub folders: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct TypeRow {
    #[serde(default)]
    pub mime: String,
    #[serde(default)]
    pub bytes: f64,
    #[serde(default)]
    pub files: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Stats {
    #[serde(default)]
    pub storage: Storage,
    #[serde(default)]
    pub by_type: Vec<TypeRow>,
}

impl Api {
    fn json_post<T: DeserializeOwned>(&self, path: &str, body: &Value) -> Result<T> {
        let raw = self.send_json("POST", path, body)?;
        serde_json::from_slice(&raw).map_err(|err| ApiError {
            status: 0,
            code: "decode".into(),
            message: err.to_string(),
        })
    }

    pub fn shares(&self) -> Result<Vec<Share>> {
        #[derive(Deserialize)]
        struct Resp {
            shares: Vec<Share>,
        }
        Ok(self.json::<Resp>("/api/shares")?.shares)
    }

    pub fn create_share(
        &self,
        file_id: &str,
        expires_hours: Option<i64>,
        password: &str,
    ) -> Result<Share> {
        let mut body = serde_json::json!({ "file_id": file_id });
        if let Some(hours) = expires_hours.filter(|h| *h > 0) {
            body["expires_hours"] = serde_json::json!(hours);
        }
        if !password.is_empty() {
            body["password"] = serde_json::json!(password);
        }
        #[derive(Deserialize)]
        struct Resp {
            share: Share,
        }
        Ok(self.json_post::<Resp>("/api/shares", &body)?.share)
    }

    /// A share that is already expired, for the parity row about the expired badge.
    ///
    /// The server takes `expires_hours` as a number and multiplies it by 3600; a tiny
    /// positive value rounds to zero, so the share is past its expiry the moment it exists.
    /// The typed `create_share` only takes whole hours, which cannot produce that.
    #[cfg(probes)]
    pub fn create_expired_share(&self, file_id: &str) -> Result<Share> {
        let body = serde_json::json!({ "file_id": file_id, "expires_hours": 0.0001 });
        #[derive(Deserialize)]
        struct Resp {
            share: Share,
        }
        Ok(self.json_post::<Resp>("/api/shares", &body)?.share)
    }

    pub fn revoke_share(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/shares/{}", encode(id)))?;
        Ok(())
    }

    pub fn tokens(&self) -> Result<Vec<Token>> {
        #[derive(Deserialize)]
        struct Resp {
            tokens: Vec<Token>,
        }
        Ok(self.json::<Resp>("/api/webhooks/tokens")?.tokens)
    }

    /// The token and its secret. The secret is only ever sent once, by this call: the
    /// server stores a hash, so a client that drops it has made a token nobody can use.
    /// Create an inbound token. `max_bytes` and `expires_hours` are the two limits the
    /// web's form offers (webhooks.ts:205-207) and the server accepts; 0 means no limit,
    /// which is what the web sends for an empty field.
    pub fn create_token(
        &self,
        name: &str,
        path: &str,
        max_bytes: i64,
        expires_hours: i64,
    ) -> Result<(Token, String)> {
        #[derive(Deserialize)]
        struct Resp {
            token: Token,
            secret: String,
        }
        let resp: Resp = self.json_post(
            "/api/webhooks/tokens",
            &serde_json::json!({
                "name": name,
                "path": path,
                "max_bytes": max_bytes,
                "expires_hours": expires_hours,
            }),
        )?;
        Ok((resp.token, resp.secret))
    }

    /// The events the server can emit, published by the server so a client does not keep
    /// its own copy. A form and a sentence that each carry a list are two lists, and two
    /// lists drift: one offered an event nothing emits while the other left out one that
    /// fires.
    pub fn webhook_events(&self) -> Result<Vec<String>> {
        #[derive(Deserialize)]
        struct Resp {
            events: Vec<String>,
        }
        Ok(self.json::<Resp>("/api/webhooks/events")?.events)
    }

    pub fn set_token_enabled(&self, id: &str, enabled: bool) -> Result<()> {
        self.send_json(
            "PATCH",
            &format!("/api/webhooks/tokens/{}", encode(id)),
            &serde_json::json!({ "enabled": enabled }),
        )?;
        Ok(())
    }

    pub fn delete_token(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/webhooks/tokens/{}", encode(id)))?;
        Ok(())
    }

    pub fn token_log(&self, id: &str) -> Result<Vec<Hit>> {
        #[derive(Deserialize)]
        struct Resp {
            hits: Vec<Hit>,
        }
        Ok(self
            .json::<Resp>(&format!("/api/webhooks/tokens/{}/log", encode(id)))?
            .hits)
    }

    pub fn endpoints(&self) -> Result<Vec<Endpoint>> {
        #[derive(Deserialize)]
        struct Resp {
            endpoints: Vec<Endpoint>,
        }
        Ok(self.json::<Resp>("/api/webhooks/endpoints")?.endpoints)
    }

    /// The endpoint and its signing secret. Like a token's secret this is the only time the
    /// server sends it - GET /api/webhooks/endpoints never returns it (webhooks.ts:274) - so a
    /// client that drops it has made an endpoint nobody can verify a delivery from.
    pub fn create_endpoint(
        &self,
        name: &str,
        url: &str,
        events: &[String],
    ) -> Result<(Endpoint, String)> {
        #[derive(Deserialize)]
        struct Resp {
            endpoint: Endpoint,
            secret: String,
        }
        let resp: Resp = self.json_post(
            "/api/webhooks/endpoints",
            &serde_json::json!({ "name": name, "url": url, "events": events }),
        )?;
        Ok((resp.endpoint, resp.secret))
    }

    pub fn delete_endpoint(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/webhooks/endpoints/{}", encode(id)))?;
        Ok(())
    }

    pub fn test_endpoint(&self, id: &str) -> Result<PingOutcome> {
        // The route answers 200 with { ok, status, error } whatever the endpoint did, so
        // the outcome is in the body, not in the status code. The web reads it the same way
        // and says "Ping delivered (204)" or "Ping failed (404)".
        #[derive(Deserialize)]
        struct Resp {
            #[serde(default)]
            ok: bool,
            #[serde(default)]
            status: i64,
        }
        let body = self.post_empty(&format!("/api/webhooks/endpoints/{}/test", encode(id)))?;
        let resp: Resp = serde_json::from_slice(&body).map_err(|err| ApiError {
            status: 0,
            code: "decode".into(),
            message: err.to_string(),
        })?;
        Ok(PingOutcome {
            ok: resp.ok,
            status: resp.status,
        })
    }

    pub fn endpoint_log(&self, id: &str) -> Result<Vec<Delivery>> {
        #[derive(Deserialize)]
        struct Resp {
            deliveries: Vec<Delivery>,
        }
        Ok(self
            .json::<Resp>(&format!("/api/webhooks/endpoints/{}/log", encode(id)))?
            .deliveries)
    }

    pub fn pair_qr(&self) -> Result<PairQr> {
        self.json_post::<PairQr>("/api/pair/qr", &serde_json::json!({}))
    }

    /// Pairs a device the way a phone does: a code from the server, then a claim carrying
    /// a name this run made up. Returns the id of the device it created, so a probe has
    /// something it owns to revoke.
    pub fn claim_pair(&self, code: &str, name: &str, platform: &str) -> Result<String> {
        #[derive(Deserialize)]
        struct Resp {
            device_id: String,
        }
        let resp: Resp = self.json_post(
            "/api/pair/claim",
            &serde_json::json!({ "code": code, "name": name, "platform": platform }),
        )?;
        Ok(resp.device_id)
    }

    pub fn devices(&self) -> Result<(Vec<Device>, String)> {
        #[derive(Deserialize)]
        struct Resp {
            devices: Vec<Device>,
            #[serde(default)]
            fingerprint: String,
        }
        let resp: Resp = self.json("/api/devices")?;
        Ok((resp.devices, resp.fingerprint))
    }

    pub fn revoke_device(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/devices/{}", encode(id)))?;
        Ok(())
    }

    pub fn trash(&self) -> Result<Trash> {
        self.json("/api/trash")
    }

    pub fn restore(&self, id: &str) -> Result<()> {
        self.post_empty(&format!("/api/trash/{}/restore", encode(id)))?;
        Ok(())
    }

    pub fn purge(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/trash/{}", encode(id)))?;
        Ok(())
    }

    /// Empty the trash. The answer carries a sentence when the server kept something back
    /// (a file whose link is still live cannot be deleted for good), and that sentence is
    /// the whole point: the person has to know why the trash is not empty.
    pub fn empty_trash(&self) -> Result<Option<String>> {
        let body = self.post_empty("/api/trash/empty")?;
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        Ok(value
            .get("message")
            .and_then(|m| m.as_str())
            .filter(|m| !m.is_empty())
            .map(|m| m.to_string()))
    }

    pub fn stats(&self) -> Result<Stats> {
        self.json("/api/settings/stats")
    }

    /// The server answers 201 with the folder it made, so its id comes back here: a caller
    /// that has to remove what it created needs the id, and looking a folder up by name
    /// afterwards is how a cleanup deletes somebody else's folder.
    pub fn new_folder(&self, path: &str, name: &str) -> Result<String> {
        let body = self.send_json(
            "POST",
            "/api/folders",
            &serde_json::json!({ "path": path, "name": name }),
        )?;
        let value: Value = serde_json::from_slice(&body).map_err(|err| ApiError {
            status: 0,
            code: "decode".into(),
            message: err.to_string(),
        })?;
        value
            .get("folder")
            .and_then(|f| f.get("id"))
            .and_then(|id| id.as_str())
            .map(|id| id.to_string())
            .ok_or_else(|| ApiError {
                status: 0,
                code: "no_folder_id".into(),
                message: "the server did not say which folder it made".into(),
            })
    }

    pub fn rename_file(&self, id: &str, name: &str) -> Result<()> {
        self.send_json(
            "PATCH",
            &format!("/api/files/{}", encode(id)),
            &serde_json::json!({ "name": name }),
        )?;
        Ok(())
    }

    /// A folder renames through its own route. PATCH /api/files/:id is for files and
    /// answers "No such file." for a folder id, which is what the folder menu's Rename did.
    pub fn rename_folder(&self, id: &str, name: &str) -> Result<()> {
        self.send_json(
            "PATCH",
            &format!("/api/folders/{}", encode(id)),
            &serde_json::json!({ "name": name }),
        )?;
        Ok(())
    }

    pub fn trash_file(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/files/{}", encode(id)))?;
        Ok(())
    }

    pub fn trash_folder(&self, id: &str) -> Result<()> {
        self.delete(&format!("/api/folders/{}", encode(id)))?;
        Ok(())
    }

    /// Runs one operation over many ids. The answer says how many the server found and
    /// acted on, which can be fewer than the ids sent: an id whose file was deleted from
    /// another session between the listing and the press is skipped, and the answer is
    /// still 200. `skipped` names those ids when the server is new enough to say so; a
    /// server older than this client answers without it, and then the caller has to find
    /// out another way rather than guess.
    pub fn batch(&self, ids: &[String], op: &str, path: Option<&str>) -> Result<BatchAnswer> {
        let mut body = serde_json::json!({ "ids": ids, "op": op });
        if let Some(path) = path {
            body["path"] = serde_json::json!(path);
        }
        let answer: Value =
            serde_json::from_slice(&self.send_json("POST", "/api/files/batch", &body)?)
                .unwrap_or(Value::Null);
        // A server that does not count is taken to have done everything it was asked: the
        // count is only ever short when something was skipped, and a server that skipped
        // something answers with the count of what it did do.
        let count = answer
            .get("count")
            .and_then(|n| n.as_u64())
            .map(|n| n as usize)
            .unwrap_or(ids.len());
        let skipped = answer
            .get("skipped")
            .and_then(|s| s.as_array())
            .map(|list| {
                list.iter()
                    .filter_map(|id| id.as_str().map(|id| id.to_string()))
                    .collect::<Vec<String>>()
            });
        Ok(BatchAnswer { count, skipped })
    }

    /// Whether a file is still in the account, asked about that id alone.
    ///
    /// HEAD is the question itself - is this file here - and it has no length to trip over,
    /// so a zero-byte file answers it like any other. A server that does not route HEAD
    /// answers 404 or 405 for a file that is there, which would read as absence, so the
    /// answer is only believed when it is a 200 or a 404 and the caller has a control: see
    /// `skipped_ids`. When HEAD is not routed at all, one byte of the file is asked for
    /// instead: 206 or 416 says the file is there, 404 says it is not.
    pub fn exists(&self, id: &str) -> Result<bool> {
        let path = format!("/api/files/{}", encode(id));
        #[cfg(probes)]
        record("HEAD", &path);
        let url = self.url(&path);
        let mut req = self.stream_agent.head(&url);
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req.call().map_err(ApiError::from)?;
        let status = res.status().as_u16();
        match status {
            200 | 206 => Ok(true),
            404 | 410 => Ok(false),
            // 405 or 501 is the method being unknown rather than the file: ask again with a
            // range, which every version of the endpoint has answered.
            405 | 501 => self.exists_by_range(&path),
            _ => Err(ApiError {
                status,
                code: "exists".to_string(),
                message: format!("the server answered {status}"),
            }),
        }
    }

    fn exists_by_range(&self, path: &str) -> Result<bool> {
        #[cfg(probes)]
        record("GET", path);
        let url = self.url(path);
        let mut req = self.stream_agent.get(&url);
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let res = req
            .header("range", "bytes=0-0")
            .call()
            .map_err(ApiError::from)?;
        let status = res.status().as_u16();
        match status {
            200 | 206 => Ok(true),
            // A zero-byte file cannot answer a range, so it says 416 rather than 206. The
            // file is there, which is the question being asked: a .gitkeep or a fresh touch
            // must not read as one that is gone.
            416 => Ok(true),
            404 | 410 => Ok(false),
            _ => Err(ApiError {
                status,
                code: "exists".to_string(),
                message: format!("the server answered {status}"),
            }),
        }
    }

    pub fn download(&self, id: &str) -> Result<Vec<u8>> {
        self.get_whole_file(&format!("/api/files/{}", encode(id)))
    }

    /// One file's bytes written straight to disk, reporting how much has landed. The
    /// whole-file `download` above reads the body into memory and says nothing until it
    /// is done, which for a large file over a slow link is a greyed button and a window
    /// that looks stuck; this is the same stream the zip download already uses.
    pub fn download_file_to_file(
        &self,
        id: &str,
        target: &std::path::Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<u64> {
        self.download_path_to_file(
            &format!("/api/files/{}", encode(id)),
            target,
            progress,
            cancel,
        )
    }

    /// A download whose address is the endpoint itself, not a file id. Export all and
    /// Backup all used `download()`, which builds `/api/files/{id}`, so they were
    /// asking for `/api/files/%2Fapi%2Fsettings%2Fexport-all` and getting a 404.
    pub fn download_path(&self, path: &str) -> Result<Vec<u8>> {
        self.get_whole_file(path)
    }

    /// What a backup would contain, before anyone downloads it: the web client asks for
    /// this and says the number in its confirm, so the desktop asks for it too rather than
    /// starting a two-gigabyte download on a press with no question in front of it.
    pub fn backup_estimate(&self) -> Result<(f64, i64)> {
        let body = self.get("/api/backup/all/estimate")?;
        let value: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        Ok((
            value.get("bytes").and_then(|v| v.as_f64()).unwrap_or(0.0),
            value.get("files").and_then(|v| v.as_i64()).unwrap_or(0),
        ))
    }

    /// Writes a download to a file and reports how much has landed. The bytes go to
    /// `<target>.part` and the file is renamed only after the last one arrives, so a
    /// download that dies half way leaves nothing called .zip behind: a truncated
    /// archive that looks complete is worse than no archive. A full disk is the case
    /// that matters here - the write fails at whatever byte the disk reached, the part
    /// file is removed, and the error says how much had been written before it stopped.
    ///
    /// Measured flat: a 400 MB folder moves this process's peak resident memory from
    /// 19,076 kB to 21,000 kB, and a 5.9 MB one from 18,948 kB to 21,128 kB. The earlier
    /// 341 MB peak was the probe reading the finished archive back to check its header,
    /// not the download, which is why --zip-probe now reads four bytes and fails the run
    /// if the peak grows by more than 48 MB.
    pub fn download_path_to_file(
        &self,
        path: &str,
        target: &std::path::Path,
        progress: &mut dyn FnMut(u64, Option<u64>),
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<u64> {
        let part = {
            let mut name = target.as_os_str().to_os_string();
            name.push(".part");
            std::path::PathBuf::from(name)
        };
        if let Some(dir) = part.parent() {
            std::fs::create_dir_all(dir).map_err(|err| ApiError {
                status: 0,
                code: "write".into(),
                message: err.to_string(),
            })?;
        }
        let mut file = std::fs::File::create(&part).map_err(|err| ApiError {
            status: 0,
            code: "write".into(),
            message: err.to_string(),
        })?;
        let mut written: u64 = 0;
        let mut total: Option<u64> = None;
        // The request and the bytes are both done on a thread of their own and handed over
        // a channel, so this loop is never the thing stuck. Doing either here made the
        // switch useless in the cases that needed it: a server that has not answered yet
        // holds `call`, a server that has stopped mid-body holds `read`, and a switch can
        // only be looked at between two of those. The press then sat on "Cancelling..."
        // until the transfer timeout, which is the row telling the person it did nothing.
        //
        // The channel holds two blocks, so the reader stays at most 128 KiB ahead of the
        // disk. A press drops the receiving end; the worker notices on its next send and
        // drops the connection. If it is inside a call or a read at that moment it stays
        // there until the server answers or the transfer timeout ends it - one sleeping
        // thread holding one socket, with nothing on screen waiting for it.
        let (blocks_in, blocks) = std::sync::mpsc::sync_channel::<DownloadBlock>(2);
        let url = self.url(path);
        let cookie = self.cookie();
        let agent = self.stream_agent.clone();
        let asked = path.to_string();
        let reader_thread = std::thread::Builder::new()
            .name("kfiles-download".into())
            .spawn(move || {
                #[cfg(probes)]
                record("GET", &asked);
                #[cfg(probes)]
                REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let mut req = agent.get(&url);
                if let Some(cookie) = cookie {
                    req = req.header("cookie", &cookie);
                }
                let mut res = match req.call() {
                    Ok(res) => res,
                    // No answer at all, or a connection that never came up: the row says
                    // what the transport said, the same sentence it had before.
                    Err(err) => {
                        let _ = blocks_in.send(DownloadBlock::Failed(ApiError::from(err)));
                        return;
                    }
                };
                let status = res.status().as_u16();
                if !(200..300).contains(&status) {
                    let body = res.body_mut().read_to_vec().unwrap_or_default();
                    let _ = blocks_in.send(DownloadBlock::Failed(Self::error(status, &body)));
                    return;
                }
                let total = res
                    .headers()
                    .get("content-length")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok());
                // The length goes first, so the bar can say "of 4.8 MB" from the first
                // block rather than learning it halfway through.
                if blocks_in.send(DownloadBlock::Head { total }).is_err() {
                    return;
                }
                let mut reader = res.into_body().into_with_config().limit(u64::MAX).reader();
                let mut buf = vec![0u8; 64 * 1024];
                loop {
                    match std::io::Read::read(&mut reader, &mut buf) {
                        Ok(0) => {
                            let _ = blocks_in.send(DownloadBlock::End);
                            break;
                        }
                        Ok(read) => {
                            if blocks_in
                                .send(DownloadBlock::Data(buf[..read].to_vec()))
                                .is_err()
                            {
                                break;
                            }
                        }
                        Err(err) => {
                            let _ = blocks_in.send(DownloadBlock::ReadFailed(err));
                            break;
                        }
                    }
                }
            });
        let reader_thread = match reader_thread {
            Ok(handle) => handle,
            Err(err) => {
                drop(file);
                let _ = std::fs::remove_file(&part);
                return Err(ApiError {
                    status: 0,
                    code: "read".into(),
                    message: format!("The download could not start: {}", err),
                });
            }
        };
        let stopped = || {
            cancel
                .map(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
                .unwrap_or(false)
        };
        let give_up = |file: std::fs::File, part: &std::path::Path| {
            drop(file);
            let _ = std::fs::remove_file(part);
        };
        loop {
            let block = match blocks.recv_timeout(Duration::from_millis(200)) {
                Ok(block) => block,
                // Nothing has arrived for a fifth of a second. That is not a failure - a
                // slow link is allowed to be slow - but it is the only moment this loop
                // gets to look at the switch while the worker is inside a call or a read.
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
                    if stopped() {
                        give_up(file, &part);
                        return Err(Self::cancelled_download());
                    }
                    continue;
                }
                // The worker went away without saying how it ended, which is a panic
                // rather than an end of file. Treated as a stop, not as a short file.
                Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => {
                    give_up(file, &part);
                    return Err(ApiError {
                        status: 0,
                        code: "read".into(),
                        message: format!(
                            "The download stopped after {}: the reader stopped before the end",
                            crate::format::format_bytes(written as f64)
                        ),
                    });
                }
            };
            match block {
                DownloadBlock::Head { total: length } => total = length,
                DownloadBlock::End => break,
                // The request was refused or never answered. The server's own words, and
                // nothing left in the folder under the file's name.
                DownloadBlock::Failed(err) => {
                    give_up(file, &part);
                    return Err(err);
                }
                DownloadBlock::ReadFailed(err) => {
                    let _ = std::fs::remove_file(&part);
                    return Err(ApiError {
                        status: 0,
                        code: "read".into(),
                        message: format!(
                            "The download stopped after {}: {}",
                            crate::format::format_bytes(written as f64),
                            err
                        ),
                    });
                }
                DownloadBlock::Data(block) => {
                    // A download can be given up on between two blocks. The half-written
                    // file is removed rather than left in Downloads under the file's own
                    // name, and the row says nothing was saved - which is true, and is not
                    // the same sentence an upload's stop gets.
                    if stopped() {
                        give_up(file, &part);
                        return Err(Self::cancelled_download());
                    }
                    if let Err(err) = std::io::Write::write_all(&mut file, &block) {
                        let _ = std::fs::remove_file(&part);
                        return Err(ApiError {
                            status: 0,
                            code: "write".into(),
                            message: format!(
                                "The download stopped after {}: {}",
                                crate::format::format_bytes(written as f64),
                                err
                            ),
                        });
                    }
                    written += block.len() as u64;
                    progress(written, total);
                }
            }
        }
        let _ = reader_thread.join();
        if let Err(err) = std::fs::rename(&part, target) {
            let _ = std::fs::remove_file(&part);
            return Err(ApiError {
                status: 0,
                code: "write".into(),
                message: err.to_string(),
            });
        }
        progress(written, total);
        Ok(written)
    }

    /// What a download the person stopped says. The `.part` file is removed before this is
    /// returned, so nothing half-written is left in Downloads under the file's own name.
    fn cancelled_download() -> ApiError {
        ApiError {
            status: 0,
            code: "cancelled".into(),
            message: "Cancelled. Nothing was saved to Downloads.".into(),
        }
    }

    /// A file can be any size and `read_to_vec` stops at 10 MiB, so saving a 20 MiB
    /// file failed with "the response body is larger than request limit" and nothing
    /// on screen said why. This reads the body to its end instead.
    fn get_whole_file(&self, path: &str) -> Result<Vec<u8>> {
        #[cfg(probes)]
        record("GET", path);
        #[cfg(probes)]
        REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut req = self.stream_agent.get(&self.url(path));
        if let Some(cookie) = self.cookie() {
            req = req.header("cookie", &cookie);
        }
        let mut res = req.call().map_err(ApiError::from)?;
        let status = res.status().as_u16();
        if !(200..300).contains(&status) {
            let body = res.body_mut().read_to_vec().unwrap_or_default();
            return Err(Self::error(status, &body));
        }
        let mut out = Vec::new();
        std::io::Read::read_to_end(
            &mut res.body_mut().with_config().limit(u64::MAX).reader(),
            &mut out,
        )
        .map_err(|err| ApiError {
            status: 0,
            code: "read".into(),
            message: err.to_string(),
        })?;
        Ok(out)
    }

    /// The server's 320 px JPEG preview, made on demand by ffmpeg. A type that has no
    /// thumbnail answers 415 and a preview that could not be made answers 503; both
    /// mean the caller draws the type's glyph instead of a picture.
    pub fn thumb(&self, id: &str) -> Result<Vec<u8>> {
        self.get(&format!("/api/files/{}/thumb", encode(id)))
    }

    /// Resumable upload: init, chunks with their own hashes, finish. The same
    /// protocol the web client uses (web/src/upload.ts), so a transfer started in
    /// one client can be finished in the other.
    pub fn upload_file(
        &self,
        local: &std::path::Path,
        remote_path: &str,
        progress: &mut dyn FnMut(f64),
    ) -> Result<UploadReport> {
        self.upload_file_cancellable(local, remote_path, progress, None)
    }

    /// The same transfer with a switch the window can flip. Between chunks the switch is
    /// read, so a press stops the next chunk from going out; while a chunk is on the wire it
    /// is read too, so a chunk the server never answers no longer holds the row until the
    /// ten-minute timeout. The chunk itself is not cut off - the server would be left holding
    /// part of one whose hash it cannot check - and what it keeps is an open upload the same
    /// file can resume from, which is the line the picker already gives.
    pub fn upload_file_cancellable(
        &self,
        local: &std::path::Path,
        remote_path: &str,
        progress: &mut dyn FnMut(f64),
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<UploadReport> {
        use sha2::{Digest, Sha256};
        let data = std::fs::read(local).map_err(|err| ApiError {
            status: 0,
            code: "read".into(),
            message: err.to_string(),
        })?;
        let name = local
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| "file".into());
        let mut hasher = Sha256::new();
        hasher.update(&data);
        let sha256 = hasher
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();
        #[derive(Deserialize)]
        struct Init {
            id: String,
            chunk_size: i64,
            chunk_count: i64,
            // The chunks the server already holds. The server hands back the open upload
            // for the same name, size and hash, so a transfer that stopped can continue
            // from the first missing chunk instead of sending the whole file again.
            #[serde(default)]
            received: Vec<i64>,
        }
        let init: Init = self.json_post(
            "/api/upload/init",
            &serde_json::json!({ "path": remote_path, "name": name, "size": data.len(), "sha256": sha256 }),
        )?;
        let chunk = init.chunk_size.max(1) as usize;
        let already: std::collections::HashSet<i64> = init.received.iter().copied().collect();
        let mut sent = 0usize;
        let mut skipped = 0usize;
        for n in 0..init.chunk_count.max(1) {
            let start = n as usize * chunk;
            let end = (start + chunk).min(data.len());
            // A chunk the server already has is not sent again. This is what makes the
            // line in the picker true: picking the same file again continues the
            // transfer instead of starting it over.
            if already.contains(&n) {
                skipped += 1;
                progress((end as f64 / data.len().max(1) as f64) * 100.0);
                continue;
            }
            // The switch, read once per chunk, and again by `put_chunk` while a chunk is
            // on the wire: the press stops the next chunk, and now also answers a chunk
            // whose answer never comes.
            if cancel
                .map(|flag| flag.load(std::sync::atomic::Ordering::Relaxed))
                .unwrap_or(false)
            {
                return Err(ApiError {
                    status: 0,
                    code: "cancelled".into(),
                    message: "Cancelled.".into(),
                });
            }
            self.put_chunk(&init.id, n, &data[start.min(data.len())..end], cancel)?;
            sent += 1;
            progress((end as f64 / data.len().max(1) as f64) * 100.0);
        }
        // The finish call is what names the file row: the upload's own id is not the file's,
        // and a probe that pressed the row by the upload id found nothing.
        #[derive(Deserialize)]
        struct FinishFile {
            #[serde(default)]
            id: String,
        }
        #[derive(Deserialize)]
        struct Finish {
            #[serde(default)]
            file: Option<FinishFile>,
            #[serde(default)]
            file_id: String,
        }
        let done: Finish = self.json_post(
            &format!("/api/upload/{}/finish", encode(&init.id)),
            &serde_json::json!({}),
        )?;
        progress(100.0);
        Ok(UploadReport {
            sent,
            skipped,
            // A fresh finish names the row under "file"; a deduplicated one hands back
            // "file_id" for the row that was already there.
            id: done
                .file
                .map(|f| f.id)
                .filter(|id| !id.is_empty())
                .unwrap_or(done.file_id),
        })
    }

    /// One chunk of an upload, with the hash the server checks it against.
    fn put_chunk(
        &self,
        id: &str,
        n: i64,
        slice: &[u8],
        cancel: Option<&std::sync::atomic::AtomicBool>,
    ) -> Result<()> {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(slice);
        let hash = h
            .finalize()
            .iter()
            .map(|b| format!("{:02x}", b))
            .collect::<String>();
        // A chunk is bytes on the wire, like a download: a large one over a slow link can
        // take longer than the thirty seconds the quick requests allow, and cutting it off
        // would fail an upload that was arriving fine.
        //
        // The send itself happens on a thread of its own, because a chunk the server never
        // acknowledges is a call this thread cannot come back from - and a switch is only
        // read by a thread that is running. Everything the send needs is copied into the
        // closure; the answer comes back here, where `finish` can still record a new cookie.
        let agent = self.stream_agent.clone();
        let url = self.url(&format!("/api/upload/{}/{}", encode(id), n));
        let cookie = self.cookie();
        let body = slice.to_vec();
        let res = with_cancel(cancel, move || {
            let mut req = agent.put(&url);
            if let Some(cookie) = cookie {
                req = req.header("cookie", &cookie);
            }
            req.header("x-chunk-sha256", &hash)
                .send(&body)
                .map_err(ApiError::from)
        })?;
        let (status, body) = self.finish(res)?;
        if !(200..300).contains(&status) {
            return Err(Self::error(status, &body));
        }
        Ok(())
    }

    /// Proof rather than reasoning that a continued upload does not re-send the chunks
    /// the server holds. It uploads part of a file, stops the way a dropped connection
    /// stops, asks the server for the same upload again, then runs the client's own
    /// path and prints how many chunks that second run actually sent, followed by the
    /// server's stored bytes hashed against the local file. Reached only by
    /// --resume-probe, which no normal launch passes.
    #[cfg(probes)]
    pub fn resume_probe(&self, dir: &std::path::Path) -> Result<String> {
        let mut log = String::new();
        // Sorts before the fixture's cap*.bin files. The window shows the first 2003 items, so
        // a file called resume-probe.bin was never in the listing the probe then searched, and
        // the run failed saying it was not there after the upload.
        let name = "0-resume-probe.bin";
        let path = dir.join(name);
        // Several chunks whatever the server's chunk size is: 20 MiB is five chunks at
        // the 4 MiB default and eighty at the 256 KiB floor. A one-chunk file proves
        // nothing about skipping, which is how this probe first came back empty.
        let data: Vec<u8> = (0..20 * 1024 * 1024usize)
            .map(|i| (i % 251) as u8)
            .collect();
        std::fs::write(&path, &data).map_err(|err| ApiError {
            status: 0,
            code: "write".into(),
            message: err.to_string(),
        })?;
        let sha256 = sha_of(&data);
        #[derive(Deserialize)]
        struct Init {
            id: String,
            chunk_size: i64,
            chunk_count: i64,
            #[serde(default)]
            received: Vec<i64>,
            #[serde(default)]
            resumed: bool,
        }
        let body = serde_json::json!({
            "path": "/",
            "name": name,
            "size": data.len(),
            "sha256": sha256,
        });
        let first: Init = self.json_post("/api/upload/init", &body)?;
        log.push_str(&format!(
            "file: {} bytes, local sha256 {}
",
            data.len(),
            sha256
        ));
        log.push_str(&format!(
            "first init: chunk_size {}, chunk_count {}, held {:?}
",
            first.chunk_size, first.chunk_count, first.received
        ));
        let chunk = first.chunk_size.max(1) as usize;
        let count = first.chunk_count.max(1) as usize;
        // Half the chunks, so the server holds some and is missing some.
        let cut = count / 2;
        for n in 0..cut {
            let start = n * chunk;
            let end = (start + chunk).min(data.len());
            self.put_chunk(&first.id, n as i64, &data[start..end], None)?;
        }
        log.push_str(&format!(
            "cut after {} of {} chunks
",
            cut, count
        ));
        let second: Init = self.json_post("/api/upload/init", &body)?;
        log.push_str(&format!(
            "second init: resumed {}, held {} chunks {:?}
",
            second.resumed,
            second.received.len(),
            second.received
        ));
        let report = self.upload_file(&path, "/", &mut |_| {})?;
        log.push_str(&format!(
            "second run: sent {} chunks, skipped {} chunks
",
            report.sent, report.skipped
        ));
        let listing = self.list("/", "", "name", "asc")?;
        let row = listing
            .files
            .iter()
            .find(|f| f.name == name)
            .ok_or_else(|| ApiError {
                status: 0,
                code: "probe".into(),
                message: format!("{} is not in the listing after the upload", name),
            })?;
        let stored = self.download(&row.id)?;
        let stored_sha = sha_of(&stored);
        log.push_str(&format!(
            "server: file {}, {} bytes, sha256 {}
",
            row.id,
            stored.len(),
            stored_sha
        ));
        log.push_str(&format!(
            "hashes match: {} (local {})
",
            stored_sha == sha256,
            sha256
        ));
        // Leave the folder as it was found, so a second run starts from zero: trashing alone
        // left the file in the trash, which is not where it was found.
        let _ = self.trash_file(&row.id);
        let _ = self.purge(&row.id);
        Ok(log)
    }
}

/// The two downloads that are a whole server in a zip. They went through
/// `download()`, which expects a file id, so they were 404s with a message about a
/// missing file. This prints what each one actually returns now.
#[cfg(probes)]
pub fn downloads_probe(api: &Api, dir: &std::path::Path) -> Result<String> {
    let mut log = String::new();
    for (path, name) in [
        ("/api/settings/export-all", "kfiles-export.zip"),
        ("/api/backup/all", "kfiles-backup.zip"),
    ] {
        let bytes = api.download_path(path)?;
        let zip = bytes.starts_with(b"PK\x03\x04");
        let written = dir.join(name);
        std::fs::write(&written, &bytes).map_err(|err| ApiError {
            status: 0,
            code: "write".into(),
            message: err.to_string(),
        })?;
        log.push_str(&format!(
            "{}: {} bytes, zip header {}, saved {}\n",
            path,
            bytes.len(),
            zip,
            written.display()
        ));
    }
    Ok(log)
}

#[cfg(probes)]
fn sha_of(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(bytes);
    h.finalize()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>()
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Write};
    use std::time::Duration;

    /// A cancelled download says what is true of it: nothing was saved. The upload's
    /// sentence promises the file can be picked up again, which a download cannot.
    #[test]
    fn a_cancelled_download_says_nothing_was_saved() {
        let err = super::Api::cancelled_download();
        assert_eq!(err.code, "cancelled");
        assert_eq!(err.message, "Cancelled. Nothing was saved to Downloads.");
    }

    /// A transfer the server has stopped answering can be interrupted. The check is the
    /// clock: while the bytes were read on the transfer's own thread, this call sat inside
    /// `read` until the server answered or the ten-minute transfer timeout ended it, so a
    /// press changed nothing on screen. It has to come back in well under the timeout now,
    /// and it has to come back as a cancel rather than as a broken connection.
    #[test]
    fn a_stalled_download_can_be_cancelled() {
        let port = stalled_server();
        let api = super::Api::new(&format!("http://127.0.0.1:{}", port), None);
        let dir = temp_dir("stalled");
        let target = dir.join("file.bin");
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = cancel.clone();
        let press = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let started = std::time::Instant::now();
        let result =
            api.download_path_to_file("/api/files/x", &target, &mut |_, _| {}, Some(&cancel));
        let took = started.elapsed();
        press.join().ok();
        let err = result.expect_err("a stopped download is an error, not a short file");
        assert_eq!(err.code, "cancelled");
        assert!(
            took < Duration::from_secs(2),
            "the press took {:?}, which is the stall answering rather than the switch",
            took
        );
        assert!(
            !target.exists(),
            "nothing may be left under the file's own name"
        );
        assert!(
            !dir.join("file.bin.part").exists(),
            "the part file has to go too"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A chunk the server never acknowledges can be given up on. The press used to be
    /// answered only between chunks, so a chunk on the wire held the row until the ten-minute
    /// timeout - the last of the three stalls, after the download's body and its request.
    #[test]
    fn a_chunk_the_server_never_answers_can_be_cancelled() {
        let port = stalled_upload_server();
        let api = super::Api::new(&format!("http://127.0.0.1:{}", port), None);
        let dir = temp_dir("upload-stall");
        let file = dir.join("file.bin");
        std::fs::write(&file, vec![3u8; 300_000]).expect("a file to send");
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = cancel.clone();
        let press = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let started = std::time::Instant::now();
        let result = api.upload_file_cancellable(&file, "/", &mut |_| {}, Some(&cancel));
        let took = started.elapsed();
        press.join().ok();
        let err = result.expect_err("a stopped upload is an error, not a finished one");
        assert_eq!(err.code, "cancelled");
        assert!(
            took < Duration::from_secs(2),
            "the press took {:?}, which is the timeout answering rather than the switch",
            took
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The control for the test above: the same three chunks, every one answered.
    #[test]
    fn a_chunk_the_server_answers_still_uploads() {
        let port = answered_upload_server();
        let api = super::Api::new(&format!("http://127.0.0.1:{}", port), None);
        let dir = temp_dir("upload-ok");
        let file = dir.join("file.bin");
        std::fs::write(&file, vec![5u8; 300_000]).expect("a file to send");
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let report = api
            .upload_file_cancellable(&file, "/", &mut |_| {}, Some(&cancel))
            .expect("an upload nobody stops arrives");
        assert_eq!(report.sent, 3);
        assert_eq!(report.id, "file-1");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The other half of the same stall: the server takes the request and never answers it
    /// at all. There is no response head, so the blocking call is the request itself rather
    /// than a read, and a press has to reach that too - the row used to sit on "Cancelling..."
    /// for the whole transfer timeout whenever the server never said anything.
    #[test]
    fn a_request_the_server_never_answers_can_be_cancelled() {
        let port = silent_server();
        let api = super::Api::new(&format!("http://127.0.0.1:{}", port), None);
        let dir = temp_dir("silent");
        let target = dir.join("file.bin");
        let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = cancel.clone();
        let press = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(300));
            flag.store(true, std::sync::atomic::Ordering::Relaxed);
        });
        let started = std::time::Instant::now();
        let result =
            api.download_path_to_file("/api/files/x", &target, &mut |_, _| {}, Some(&cancel));
        let took = started.elapsed();
        press.join().ok();
        let err = result.expect_err("a stopped download is an error, not a short file");
        assert_eq!(err.code, "cancelled");
        assert!(
            took < Duration::from_secs(2),
            "the press took {:?}, which is the timeout answering rather than the switch",
            took
        );
        assert!(
            !target.exists(),
            "nothing may be left under the file's own name"
        );
        assert!(
            !dir.join("file.bin.part").exists(),
            "the part file has to go too"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The control for the test above: the same reader thread, nobody pressing, the whole
    /// body arrives. If moving the read to its own thread broke the ordinary download, this
    /// is what would say so.
    #[test]
    fn a_download_nobody_stops_still_arrives() {
        let port = whole_server(300_000);
        let api = super::Api::new(&format!("http://127.0.0.1:{}", port), None);
        let dir = temp_dir("whole");
        let target = dir.join("file.bin");
        let mut seen: u64 = 0;
        let written = api
            .download_path_to_file("/api/files/x", &target, &mut |done, _| seen = done, None)
            .expect("a download nobody stops arrives");
        assert_eq!(written, 300_000);
        assert_eq!(seen, 300_000);
        assert_eq!(std::fs::read(&target).expect("saved file").len(), 300_000);
        assert!(!dir.join("file.bin.part").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Answers the upload init with three chunks, then takes the first chunk and never
    /// answers it: a chunk on the wire whose reply never comes.
    fn stalled_upload_server() -> u16 {
        serve(|path, stream| {
            if path == "/api/upload/init" {
                reply(
                    stream,
                    br#"{"id":"up-1","chunk_size":100000,"chunk_count":3,"received":[]}"#,
                );
                return;
            }
            std::thread::sleep(Duration::from_secs(60));
        })
    }

    /// The same server with every request answered, which is the control: a chunk that is
    /// answered still uploads.
    fn answered_upload_server() -> u16 {
        serve(|path, stream| {
            let body: &[u8] = if path == "/api/upload/init" {
                br#"{"id":"up-1","chunk_size":100000,"chunk_count":3,"received":[]}"#
            } else if path.ends_with("/finish") {
                br#"{"file":{"id":"file-1"}}"#
            } else {
                br#"{"ok":true}"#
            };
            reply(stream, body);
        })
    }

    fn reply(stream: &mut std::net::TcpStream, body: &[u8]) {
        let _ = stream.write_all(
            format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n",
                body.len()
            )
            .as_bytes(),
        );
        let _ = stream.write_all(body);
        let _ = stream.flush();
    }

    fn temp_dir(what: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "kfiles-download-{}-{}-{}",
            what,
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    /// The request is taken and nothing is ever said back, which is a server that has
    /// stopped answering rather than a body that stopped.
    fn silent_server() -> u16 {
        serve(move |_path, _stream| {
            std::thread::sleep(Duration::from_secs(60));
        })
    }

    /// Headers and some bytes, then silence with the connection held open: a transfer that
    /// has stalled. Held for a minute, which outlasts every assertion here.
    fn stalled_server() -> u16 {
        serve(move |_path, stream| {
            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 4000000\r\n\r\n");
            let _ = stream.write_all(&[7u8; 200_000]);
            let _ = stream.flush();
            std::thread::sleep(Duration::from_secs(60));
        })
    }

    /// The same server with nothing held back.
    fn whole_server(len: usize) -> u16 {
        serve(move |_path, stream| {
            let _ = stream.write_all(
                format!("HTTP/1.1 200 OK\r\ncontent-length: {}\r\n\r\n", len).as_bytes(),
            );
            let _ = stream.write_all(&vec![9u8; len]);
            let _ = stream.flush();
        })
    }

    fn serve(answer: impl Fn(&str, &mut std::net::TcpStream) + Send + Sync + 'static) -> u16 {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("bind a free port");
        let port = listener.local_addr().expect("the bound address").port();
        let answer = std::sync::Arc::new(answer);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let mut stream = match stream {
                    Ok(stream) => stream,
                    Err(_) => continue,
                };
                let answer = answer.clone();
                std::thread::spawn(move || {
                    // The request line and headers, up to the blank line; the path comes
                    // from the request line so one stand-in can answer a whole transfer.
                    let mut reader =
                        BufReader::new(stream.try_clone().expect("a copy of the socket"));
                    let mut path = String::new();
                    let mut length = 0usize;
                    loop {
                        let mut line = String::new();
                        match reader.read_line(&mut line) {
                            Ok(0) | Err(_) => return,
                            Ok(_) => {}
                        }
                        if path.is_empty() {
                            path = line.split_whitespace().nth(1).unwrap_or("").to_string();
                        }
                        if let Some((name, value)) = line.split_once(':') {
                            if name.eq_ignore_ascii_case("content-length") {
                                length = value.trim().parse().unwrap_or(0);
                            }
                        }
                        if line == "\r\n" || line == "\n" {
                            break;
                        }
                    }
                    // Take the body the client is still sending before answering: a reply
                    // written into a half-written request is a disconnect, not an answer.
                    if length > 0 {
                        let mut body = vec![0u8; length];
                        if std::io::Read::read_exact(&mut reader, &mut body).is_err() {
                            return;
                        }
                    }
                    answer(&path, &mut stream);
                });
            }
        });
        port
    }
}
