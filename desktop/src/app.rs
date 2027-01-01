// The host half: it owns the session, fetches, and pushes results into the Slint
// state. Every network call happens on its own thread and lands back on the UI
// thread through invoke_from_event_loop, so the window never blocks on the server.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde_json::Value;
use slint::{ComponentHandle, Model, ModelRc, VecModel};

use crate::api::{Api, FolderRow, Listing, Me};
use crate::format::{absolute_time, format_bytes, relative_time};
use crate::{AppWindow, DesignItem, FileItem, Logic, State, Tone, View};

pub struct Options {
    pub server: String,
    #[cfg(probes)]
    pub screenshot: Option<PathBuf>,
    /// `--trash-notice-probe DIR`: make a file with a live link, try to delete it for good,
    /// and photograph what the trash page says about it.
    #[cfg(probes)]
    pub trash_notice_probe: Option<PathBuf>,
    /// `--card-clip-probe`: draw a control past a real card's edge, so the card check can be
    /// seen to catch one. Off by default, and the flag does not exist in a release build.
    #[cfg(probes)]
    pub card_clip_probe: bool,
    /// `--audit-fixture`: make the rows the layout audit measures, before the capture,
    /// and remove exactly those afterwards. Off by default: a review shot should not
    /// write anything to the server.
    #[cfg(probes)]
    pub audit_fixture: bool,
    /// Scroll the page this far before the shot, so a tall page can be photographed at
    /// its bottom and the controls down there can be checked.
    #[cfg(probes)]
    pub scroll: Option<f32>,
    /// The window size a screenshot is taken at. Most layout defects only show up
    /// when the window is narrow, so the audit runs at two sizes.
    pub size: Option<(f32, f32)>,
    /// Walk the keyboard focus and capture a frame at every stop. A review tool, not
    /// a feature: it exists so "there is a tab order" can be looked at instead of
    /// believed.
    #[cfg(probes)]
    pub tab_probe: Option<PathBuf>,
    #[cfg(probes)]
    pub dialog_probe: Option<PathBuf>,
    /// `--menu-probe DIR`: open the sort menu, photograph it, close it with Escape,
    /// photograph that. Behind a flag no normal launch reaches, like the other probes.
    #[cfg(probes)]
    pub menu_probe: Option<PathBuf>,
    /// `--search-probe DIR`: run a search that matches nothing and photograph what the
    /// page says, then photograph the cleared result.
    #[cfg(probes)]
    pub search_probe: Option<PathBuf>,
    /// `--select-probe DIR`: select one row and photograph the header checkbox, which
    /// has to read "some" rather than "none".
    #[cfg(probes)]
    pub select_probe: Option<PathBuf>,
    /// `--design-probe DIR`: switch to the other design, read the accent the window is
    /// actually drawing, and hold it against the value the server sent for that design.
    #[cfg(probes)]
    pub design_probe: Option<PathBuf>,
    /// `--expired-probe DIR`: make a share that is already expired, open Shares, and
    /// photograph the row that says so.
    #[cfg(probes)]
    pub expired_probe: Option<PathBuf>,
    /// `--gone-probe DIR`: upload a file, delete its stored bytes behind the server's back,
    /// press that row's Download, and photograph what the page says.
    #[cfg(probes)]
    pub gone_probe: Option<PathBuf>,
    /// `--error-probe DIR`: point the client at a server that is not there, photograph the
    /// load error, press Retry, and check the retry really went out again.
    #[cfg(probes)]
    pub error_probe: Option<PathBuf>,
    /// `--preview-probe DIR`: open the preview sheet on the first file and photograph it.
    #[cfg(probes)]
    pub preview_probe: Option<PathBuf>,
    /// `--login-probe DIR`: show the sign-in screen and photograph it. Without this the
    /// login page was only ever checked when a sandbox happened to have no saved
    /// session, which is how a 360 px card ran off a 320 px window unnoticed.
    #[cfg(probes)]
    pub login_probe: Option<PathBuf>,
    /// `--zip-shot DIR FOLDER`: photograph the window while a folder zip downloads, so
    /// the progress card is seen rather than described.
    #[cfg(probes)]
    pub zip_shot: Option<(PathBuf, String)>,
    /// `--nav-probe DIR`: open the destinations menu and photograph it, so the six
    /// destinations are seen rather than claimed.
    #[cfg(probes)]
    pub nav_probe: Option<PathBuf>,
    /// `--slow-walk DIR`: visit every screen and photograph each one twice - while its
    /// request is still out, and after the answer - so a screen that looks dead while it
    /// waits is seen rather than argued about. Meant to be run against a slow server.
    #[cfg(probes)]
    pub slow_walk: Option<PathBuf>,
    /// `--token-double-probe DIR`: press the token sheet's button twice and count what the
    /// server holds afterwards, so a second press cannot quietly make a second token.
    #[cfg(probes)]
    pub token_double_probe: Option<PathBuf>,
    /// `--press-double-probe DIR`: press the Files screen's download, zip and trash buttons
    /// twice and count the requests that actually went out.
    #[cfg(probes)]
    pub press_double_probe: Option<PathBuf>,
    /// `--zip-stop-probe DIR`: stop the zip worker on purpose and photograph the button
    /// before and after, so a stuck button cannot hide behind a passing test.
    #[cfg(probes)]
    pub zip_stop_probe: Option<PathBuf>,
    /// `--press-audit-probe DIR`: the double-press count on the actions that change
    /// something - rename, move, revoke a share, delete a webhook endpoint.
    #[cfg(probes)]
    pub press_audit_probe: Option<PathBuf>,
    /// `--hang-probe DIR`: against a server that never answers, report how long the window
    /// waits before it says something, and photograph what it says.
    #[cfg(probes)]
    pub hang_probe: Option<PathBuf>,
    /// `--webhooks-probe DIR`: create a token and an endpoint through the page's own
    /// callbacks, open both logs, send a test event, and read the server back after each
    /// step, so the rows the audit marks compile-only can be marked seen.
    #[cfg(probes)]
    pub webhooks_probe: Option<PathBuf>,
    /// `--keys-probe DIR`: open each menu, assert it is open, send Escape, assert it is
    /// closed, and send Escape again with nothing open to show the key is what closed it.
    #[cfg(probes)]
    pub keys_probe: Option<PathBuf>,
    /// `--confirm-probe DIR`: restore one item from the trash, empty the trash and delete a
    /// token, each through its confirmation sheet, checking the row it presses and the sheet
    /// that opens first. Debug builds only, because it empties a trash.
    #[cfg(probes)]
    pub confirm_probe: Option<PathBuf>,
    /// `--fixture-probe DIR`: delete a trashed folder for good, delete a webhook endpoint and
    /// revoke a device, each one made by the probe through the API and found by its own id.
    /// Debug builds only, because it destroys things.
    #[cfg(probes)]
    pub fixture_probe: Option<PathBuf>,
    /// `--save-probe DIR`: upload a file, download it through its own row twice, and read
    /// what lands in Downloads. Debug builds only, because it uploads and deletes.
    #[cfg(probes)]
    pub save_probe: Option<PathBuf>,
    /// `--drop-probe DIR`: hand the window a dropped file and a dropped folder, and read what
    /// it did with each. Debug builds only, because it uploads.
    #[cfg(probes)]
    pub drop_probe: Option<PathBuf>,
    /// `--open-probe DIR`: upload a PDF, press Preview on its row, and read what the desktop
    /// was handed. Debug builds only, because it uploads.
    #[cfg(probes)]
    pub open_probe: Option<PathBuf>,
    /// `--login-refused-probe DIR`: sign in with a password the server will refuse, and read
    /// what the page says. Debug builds only, because it signs in.
    #[cfg(probes)]
    pub login_refused_probe: Option<PathBuf>,
    /// `--pagination-probe DIR`: seed a folder with more files than one page, and read the
    /// row count and the notice that says how many there are. Debug builds only.
    #[cfg(probes)]
    pub pagination_probe: Option<PathBuf>,
    /// `--motion-probe DIR`: press the Motion switch and read the property the animations
    /// ask. Debug builds only, because it changes the saved setting.
    #[cfg(probes)]
    pub motion_probe: Option<PathBuf>,
    /// `--name-probe DIR`: a non-ASCII name through upload, list and download, read back
    /// from the Downloads directory. Debug builds only, because it uploads.
    #[cfg(probes)]
    pub name_probe: Option<PathBuf>,
    /// `--preview-gone-probe DIR`: open a preview, delete the file behind it, and press the
    /// sheet's own Download. Debug builds only, because it uploads and deletes.
    #[cfg(probes)]
    pub preview_gone_probe: Option<PathBuf>,
    /// `--account-probe DIR`: a new pairing code, copying it, refreshing the device list, and
    /// signing out and back in. Debug builds only, because it signs the window out.
    #[cfg(probes)]
    pub account_probe: Option<PathBuf>,
    /// `--settings-probe DIR`: Backup all files, checked by what lands and what is inside
    /// it, and the danger zone's Empty trash. Debug builds only, because it writes and
    /// deletes in Downloads and in the store.
    #[cfg(probes)]
    pub settings_probe: Option<PathBuf>,
    /// `--empty-probe DIR`: create a folder with nothing in it, open it, photograph the
    /// empty state, and remove it again. Debug builds only, because it deletes.
    #[cfg(probes)]
    pub empty_probe: Option<PathBuf>,
    /// `--options-probe DIR`: open the share sheet and its expiry list, and photograph
    /// the list, so the control is seen open and not only closed.
    #[cfg(probes)]
    pub options_probe: Option<PathBuf>,
    /// The same list, opened from the last field of a taller sheet, where there is no room
    /// below it and it has to go upward.
    #[cfg(probes)]
    pub options_flip_probe: Option<PathBuf>,
    /// `--install-probe DIR`: sign in from the login form and list a file, so a packaged
    /// build is proven by the same path a person takes rather than by a session file.
    #[cfg(probes)]
    pub install_probe: Option<PathBuf>,
    /// `--sheet-scroll-probe DIR`: open a sheet taller than its body, scroll the body to
    /// the bottom and photograph it, so a field below the fold is seen where a person can
    /// reach it rather than argued about.
    #[cfg(probes)]
    pub sheet_scroll_probe: Option<PathBuf>,
    /// The sort menu, photographed open, and checked against the button it hangs from.
    #[cfg(probes)]
    pub sort_probe: Option<PathBuf>,
    /// Copies a share link the way the row's button does, then reads the clipboard back.
    #[cfg(probes)]
    pub copy_probe: Option<PathBuf>,
    /// Presses Revoke on the first share and checks nothing happens until it is confirmed.
    #[cfg(probes)]
    pub revoke_probe: Option<PathBuf>,
    /// `--refuse-probe DIR`: open New folder, submit it with nothing typed, and
    /// photograph what the sheet says. The button is disabled, but Enter in the field
    /// reaches submit, so the refusal has to be visible rather than silent.
    #[cfg(probes)]
    pub refuse_probe: Option<PathBuf>,
    /// `--move-probe DIR`: type a folder that does not exist into the move sheet and
    /// photograph the refusal, then move the file into one that does and photograph
    /// that. The sheet used to submit whatever was typed.
    #[cfg(probes)]
    pub move_probe: Option<PathBuf>,
    /// Start a real upload and capture the window while it runs, so the progress the
    /// code computes can be seen rather than assumed.
    #[cfg(probes)]
    pub upload_probe: Option<(PathBuf, PathBuf)>,
    /// Upload a file this probe makes, then download it through the client's own path and
    /// capture the strip while the bytes are moving: a download used to grey out every
    /// button and say nothing at all until it was over.
    #[cfg(probes)]
    pub download_probe: Option<PathBuf>,
}

struct Ctx {
    api: Arc<Api>,
    /// Which load the screen is waiting for. A request that comes back after a newer one
    /// has started is stale, and its failure must not paint a banner over a screen the
    /// newer request already filled: that is how a packaged build showed "the server
    /// didn't accept this session" across ten files it had just listed.
    load_seq: std::sync::atomic::AtomicU64,
    list_seq: std::sync::atomic::AtomicU64,
    designs: Mutex<Value>,
    path: Mutex<String>,
    query: Mutex<String>,
    sort: Mutex<(String, bool)>,
    rows: Mutex<Vec<FileItem>>,
    files: Mutex<Vec<crate::api::FileRow>>,
    folders: Mutex<Vec<FolderRow>>,
    /// The ticked rows, each with whether it is a folder. The kind is kept beside the id
    /// because a ticked row the list is not showing has no row to ask: a search hides rows
    /// and a capped folder keeps them off the page, and both the sheets and the actions
    /// need to know what those rows are.
    sel: Mutex<HashMap<String, bool>>,
    /// Rows a batch could not act on, so the list can take them out on the same response
    /// that said so instead of leaving a file the server no longer has on screen.
    batch_skipped: Mutex<Vec<String>>,
    /// The folder the Files page is showing, so the toolbar's Zip can ask the server for
    /// it: the web's link is `/api/folders/{listing.folder.id}/zip`.
    preview_name: Mutex<String>,
    folder_id: Mutex<String>,
    folder_name: Mutex<String>,
    sheet_target: Mutex<String>,
    /// When the sheet on screen appeared. A press on the scrim within 220 ms of that is
    /// the second half of the click that opened the sheet, not a dismissal: closing there
    /// made the row the person clicked look dead.
    sheet_opened_at: Mutex<Instant>,
    confirm: Mutex<String>,
    picker_dir: Mutex<PathBuf>,
    picker_picks: Mutex<Vec<PathBuf>>,
    /// Previews by file id, so a rebuilt row model (a selection, a sort) does not ask
    /// the server again for a picture it already has.
    previews: Mutex<HashMap<String, Preview>>,
    /// When the pairing code on screen stops working, so the line under it can keep
    /// telling the truth as the minutes go by. Zero when no code has been made.
    pair_expires: Mutex<i64>,
    /// The files the new-link sheet offers, as (label, id). The sheet's dropdown carries
    /// the label, and this is how the label becomes the id the server needs.
    share_files: Mutex<Vec<(String, String)>>,
}

/// "1 file", "3 files": the count and the noun agree, the way the web client's
/// `${n} file${n === 1 ? "" : "s"}` does.
/// The noun alone, plural where the count asks for it, for a sentence that puts a word
/// between the number and the noun ("2 selected files").
fn plural_word(n: usize, noun: &str) -> String {
    format!("{noun}{}", if n == 1 { "" } else { "s" })
}

fn plural(n: usize, noun: &str) -> String {
    format!("{} {}{}", n, noun, if n == 1 { "" } else { "s" })
}

/// Which operation a batch ran, which decides whether an id the server skipped can be found
/// out at all: after a move the file's own download answers for it, and after a delete it
/// cannot.
enum Landed {
    Trash,
    Folder,
}

/// Which of the ids we sent the server did not act on.
///
/// A file deleted from another session between the listing and the press is still a row on
/// screen, so the press sends its id; the server skips it and answers 200 with a count one
/// short. A server new enough to name the ids is believed. An older one only gives the
/// count, and then the answer has to be proved rather than inferred: a listing is not
/// evidence of absence, because the trash answers with its newest 500 and a folder listing
/// is capped, so an id missing from one may simply not have been on the page. The check
/// that is about the id itself is the file's own download - after a move, a file the server
/// acted on is still in the account and answers 206 to a one-byte ranged read, and a file
/// it skipped answers 404. A delete has no such check: a trashed file and a missing one
/// both answer 404, so a short count on an older server names nobody there.
fn skipped_from(
    sent: &[String],
    done: usize,
    skipped: Option<&[String]>,
    absent: Option<&[String]>,
) -> Vec<String> {
    if done >= sent.len() {
        return Vec::new();
    }
    if let Some(skipped) = skipped {
        return sent
            .iter()
            .filter(|id| skipped.iter().any(|s| s == *id))
            .cloned()
            .collect();
    }
    let Some(absent) = absent else {
        return Vec::new();
    };
    // Per-id checks only name the rows when they agree with the server's count. Two answers
    // that disagree mean one of them is not telling the whole story, and a name taken from
    // the wrong one is worse than no name.
    if absent.len() != sent.len() - done {
        return Vec::new();
    }
    sent.iter()
        .filter(|id| absent.iter().any(|a| a == *id))
        .cloned()
        .collect()
}

/// The ids a batch could not act on, asking about each one only when the server did not say.
fn skipped_ids(
    api: &Api,
    answer: &crate::api::BatchAnswer,
    sent: &[String],
    landed: Landed,
    control: Option<&str>,
) -> Vec<String> {
    if answer.count >= sent.len() {
        return Vec::new();
    }
    if answer.skipped.is_some() {
        return skipped_from(sent, answer.count, answer.skipped.as_deref(), None);
    }
    if matches!(landed, Landed::Trash) {
        return Vec::new();
    }
    // A probe that cannot tell a file that is there from one that is not is worse than no
    // probe at all: a 404 can come from a route an older server does not have as easily as
    // from a file that is gone. So one row the batch did not touch is asked about first,
    // and if that comes back absent, nothing is named.
    if let Some(control) = control {
        if !matches!(api.exists(control), Ok(true)) {
            return Vec::new();
        }
    }
    let mut absent: Vec<String> = Vec::new();
    for id in sent {
        match api.exists(id) {
            Ok(true) => {}
            Ok(false) => absent.push(id.clone()),
            // A check that could not be made is not evidence of anything.
            Err(_) => return Vec::new(),
        }
    }
    skipped_from(sent, answer.count, None, Some(&absent))
}

/// The row the older-server fallback asks about first: a file the batch did not touch.
///
/// It has to be a file. The probe asks `/api/files/:id`, and a folder id is not a file
/// there - every server answers 404 for one - so a folder picked as the control would
/// read as absent and silence the name on a listing that has a folder in it, which is
/// most of them. Folders sort first, so the first untouched row is usually a folder.
fn control_row<'a>(rows: impl Iterator<Item = (&'a str, bool)>, sel: &[String]) -> Option<String> {
    rows.filter(|(id, is_folder)| !*is_folder && !sel.iter().any(|sent| sent == id))
        .map(|(id, _)| id.to_string())
        .next()
}

/// The names of the rows behind a set of ids, in the order the ids were sent. A row that is
/// not in the list has no name to give and is left out rather than guessed at.
fn names_of(rows: &[FileItem], ids: &[String]) -> Vec<String> {
    ids.iter()
        .filter_map(|id| {
            rows.iter()
                .find(|row| row.id.as_str() == id.as_str())
                .map(|row| row.name.to_string())
        })
        .collect()
}

/// The words for how many files a batch moved. A count that matches the selection says
/// nothing extra. A short one says how many of how many, and names the rows that did not
/// move, or says it does not know when it cannot name them.
fn batch_phrase(sent: usize, done: usize, stayed: &[String]) -> (String, Option<String>) {
    if done >= sent {
        return (plural(sent, "file"), None);
    }
    let phrase = format!("{done} of {}", plural(sent, "file"));
    let detail = if stayed.is_empty() {
        match sent - done {
            1 => "One of them was already gone.".to_string(),
            n => format!("{n} of them were already gone."),
        }
    } else {
        let names = match stayed.len() {
            1 => stayed[0].clone(),
            2 => format!("{} and {}", stayed[0], stayed[1]),
            n => format!("{} and {}", stayed[..n - 1].join(", "), stayed[n - 1]),
        };
        let was = if stayed.len() == 1 { "was" } else { "were" };
        format!("{names} {was} already gone.")
    };
    (phrase, Some(detail))
}

/// The whole sentence a move answers with. The count is over the files the batch was given,
/// and a folder ticked beside them gets its own clause in the selection bar's words: the
/// route acts on files, so counting the folder as a file would be wrong, and naming it as
/// one the account no longer has is worse - it is sitting in the list.
fn move_sentence(files: usize, done: usize, gone: &[String], folders: usize) -> String {
    if files == 0 {
        return format!(
            "{} stayed: a folder cannot be moved from here.",
            plural(folders, "folder")
        );
    }
    let (phrase, detail) = batch_phrase(files, done, gone);
    let mut said = format!("Moved {phrase}");
    if let Some(detail) = detail {
        said.push_str(". ");
        said.push_str(&detail);
    }
    if folders > 0 {
        // The count's own detail ends in a full stop of its own, so the clause only needs
        // the space when there is one - "already gone.. 1 folder stayed" is not a sentence.
        if !said.ends_with('.') {
            said.push('.');
        }
        said.push(' ');
        said.push_str(&format!(
            "{} stayed: a folder cannot be moved from here.",
            plural(folders, "folder")
        ));
    }
    said
}

/// Hands a file to the desktop's own application. The client has no PDF or video renderer
/// by decision (docs/ACCEPTANCE-DESKTOP.md), so Preview saves the file and asks the desktop
/// to open it. `KF_OPEN_WITH` names a program to use instead, which is how a headless run
/// proves the client handed over the right path rather than merely claiming to.
fn open_in_default_app(path: &std::path::Path) -> Result<(), String> {
    // A headless run has no desktop to open anything on. KF_OPEN_RECORD names a directory
    // the client writes the path and the bytes to instead of starting a program, so a
    // probe can read back exactly what would have been opened.
    if let Ok(record) = std::env::var("KF_OPEN_RECORD") {
        if !record.is_empty() {
            let record = std::path::PathBuf::from(record);
            let _ = std::fs::create_dir_all(&record);
            let _ = std::fs::write(record.join("opened.path"), path.display().to_string());
            let _ = std::fs::copy(path, record.join("opened.bin"));
            return Ok(());
        }
    }
    spawn_opener(path)
}

/// Hand one thing to the desktop's opener: a path to open in its default app, or a URL to
/// open in the browser. `KF_OPEN_WITH` names the program, which is how a headless run can
/// stand in for a browser.
fn spawn_opener(target: impl AsRef<std::ffi::OsStr>) -> Result<(), String> {
    let mut command = match std::env::var("KF_OPEN_WITH") {
        Ok(program) if !program.is_empty() => std::process::Command::new(program),
        _ if cfg!(target_os = "windows") => {
            let mut c = std::process::Command::new("cmd");
            c.arg("/C").arg("start").arg("");
            c
        }
        _ if cfg!(target_os = "macos") => std::process::Command::new("open"),
        _ => std::process::Command::new("xdg-open"),
    };
    match command.arg(target).spawn() {
        Ok(_) => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

/// Open a share link in the browser, the way the web's share row does (shares.ts:54).
///
/// Only http and https reach the opener. The URL comes from the server, but a client that
/// hands any string to `xdg-open` hands it a program launcher as well, and a share link is
/// the one place in this app where a URL is not typed by the person.
fn open_url(url: &str) -> Result<(), String> {
    let trimmed = url.trim();
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(format!("{trimmed} is not a web address."));
    }
    if let Ok(record) = std::env::var("KF_OPEN_RECORD") {
        if !record.is_empty() {
            let record = std::path::PathBuf::from(record);
            let _ = std::fs::create_dir_all(&record);
            let _ = std::fs::write(record.join("opened.path"), trimmed);
            return Ok(());
        }
    }
    spawn_opener(trimmed)
}

/// Where a previewed file is written before the desktop opens it: a directory of the
/// client's own under the temp directory, and only the file's own name inside it, so a
/// name from the server cannot walk out of it.
fn open_target_dir() -> std::path::PathBuf {
    std::env::temp_dir().join("kfiles-open")
}

fn session_path() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    PathBuf::from(home).join(".config/kfiles/session.json")
}

fn load_session() -> Option<(String, Option<String>, String)> {
    let text = std::fs::read_to_string(session_path()).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    Some((
        value.get("server")?.as_str()?.to_string(),
        value
            .get("cookie")
            .and_then(|v| v.as_str())
            .map(|s| s.to_string()),
        value
            .get("username")
            .and_then(|v| v.as_str())
            .unwrap_or("owner")
            .to_string(),
    ))
}

fn save_session(server: &str, cookie: Option<String>, username: &str) {
    let path = session_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Merged into whatever is already there, not written over it: the file also holds the
    // remembered view, and signing in again must not put the list back to rows.
    let mut value = read_session_value();
    if let Value::Object(map) = &mut value {
        map.insert("server".into(), Value::String(server.to_string()));
        map.insert(
            "cookie".into(),
            match cookie {
                Some(cookie) => Value::String(cookie),
                None => Value::Null,
            },
        );
        map.insert("username".into(), Value::String(username.to_string()));
    }
    let _ = std::fs::write(
        path,
        serde_json::to_string_pretty(&value).unwrap_or_default(),
    );
}

fn read_session_value() -> Value {
    std::fs::read_to_string(session_path())
        .ok()
        .and_then(|text| serde_json::from_str::<Value>(&text).ok())
        .unwrap_or_else(|| serde_json::json!({}))
}

/// The file list remembers whether it was left showing cards or rows, so a person who
/// works in grid view gets grid view back. It lives beside the session so it survives a
/// restart, and it is read and written by merging, so it costs the person nothing they
/// were signed in with.
fn load_view_grid() -> bool {
    read_session_value()
        .get("grid")
        .and_then(|value| value.as_bool())
        .unwrap_or(false)
}

fn save_view_grid(grid: bool) {
    let path = session_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut value = read_session_value();
    if let Value::Object(map) = &mut value {
        map.insert("grid".into(), Value::Bool(grid));
    }
    let _ = std::fs::write(
        path,
        serde_json::to_string_pretty(&value).unwrap_or_default(),
    );
}

/// The four columns the sort menu offers. A remembered field outside this list came from
/// a build this one does not know, and the list falls back to the name rather than
/// sorting by a column it cannot show.
const SORT_FIELDS: [&str; 4] = ["name", "size", "date", "type"];

/// The sort the file list was left in: which column and which way. Same file and same
/// merge as the view, so neither can cost the person their sign-in.
fn load_view_sort() -> (String, bool) {
    let value = read_session_value();
    let field = value
        .get("sort")
        .and_then(|v| v.as_str())
        .unwrap_or("name")
        .to_string();
    let desc = value
        .get("sort_desc")
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    (field, desc)
}

fn remembered_sort() -> (String, bool) {
    let (field, desc) = load_view_sort();
    if SORT_FIELDS.contains(&field.as_str()) {
        (field, desc)
    } else {
        ("name".to_string(), false)
    }
}

fn save_view_sort(field: &str, desc: bool) {
    let path = session_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let mut value = read_session_value();
    if let Value::Object(map) = &mut value {
        map.insert("sort".into(), Value::String(field.to_string()));
        map.insert("sort_desc".into(), Value::Bool(desc));
    }
    let _ = std::fs::write(
        path,
        serde_json::to_string_pretty(&value).unwrap_or_default(),
    );
}

fn spawn<T, W, D>(ui: &AppWindow, work: W, done: D)
where
    T: Send + 'static,
    W: FnOnce() -> T + Send + 'static,
    D: FnOnce(&AppWindow, T) + Send + 'static,
{
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let out = work();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                done(&ui, out);
            }
        });
    });
}

/// What to say when something fails, and the detail to keep behind it. The runtime's
/// own string ("io: Connection refused (os error 111)") is not a sentence to put in
/// front of a person; it is evidence, and it goes behind a deliberate step.
/// The detail line for a failure, in words rather than the HTTP library's settings.
/// Whether the failure happened on this machine rather than at the server. Status 0 is
/// used for both, and the two are different facts: a request that never left says check the
/// server, and a client that could not read an answer it was given, or could not write a
/// file, says nothing about the server at all. Reporting the second as the first is what the
/// row menu's Share link did for every file in the app - a sheet that had never sent
/// anything told the person the connection failed.
fn local_failure(code: &str) -> bool {
    matches!(
        code,
        "decode" | "write" | "read" | "no_folder_id" | "probe" | "worker" | "gone"
    )
}

/// The sentence a stopped transfer ends on. The row shows the same words the moment the
/// press lands, rather than the code word "cancelled" until the chunk on the wire comes
/// back, and it names Resume because the row carries that control: a promise and a button
/// that say the same thing are one thing to the person reading them.
pub const CANCELLED_ROW: &str =
    "Cancelled. Nothing already sent is lost: Resume carries on from where it stopped.";
pub const SILENT_ROW: &str = "The server stopped answering partway through. Nothing already sent is lost: Resume carries on from where it stopped.";

/// The clock time a row stopped at, in the clock the person reads. A failed row keeps its
/// sentence until the next upload, so without this two attempts an hour apart read as one
/// moment. An absolute time rather than "2 minutes ago", because a row can sit on screen
/// for hours and a relative time goes stale exactly when it starts to matter.
fn stopped_at() -> slint::SharedString {
    chrono::Local::now().format("%H:%M").to_string().into()
}

/// Whether a row can offer Resume. Both of these mean the server is holding chunks of
/// this file, so pressing it continues the transfer instead of starting it over. A
/// refusal (403, 507, a name the server will not take) sent nothing to continue from, and
/// a connection that never opened has no progress to keep, so neither gets the button.
pub fn resumable(err: &crate::api::ApiError) -> bool {
    matches!(err.code.as_str(), "cancelled" | "silent")
}

/// Which kind of transfer an error came from. Both raise `cancelled`, and the sentence that
/// belongs to it is not the same one: an upload can be carried on from the chunk it stopped
/// at, a download cannot be carried on at all. Keying the words on the kind, rather than on
/// the code, is what keeps a new caller from inheriting the wrong sentence.
#[derive(Clone, Copy, PartialEq)]
pub enum Transfer {
    Upload,
    Download,
}

/// What went wrong with this file, in words that hold for it.
///
/// A server built before this client refuses a file with no bytes, and it refuses it in its
/// own vocabulary - "Empty chunk." or "Empty body." - which says nothing a person can act on
/// and does not even name the file. The row is about a file they picked, so when the refusal
/// is that one and the file really has no bytes, the row says so. Everything else keeps the
/// server's reason.
fn upload_failure(path: &std::path::Path, err: &crate::api::ApiError) -> String {
    let empty = std::fs::metadata(path)
        .map(|meta| meta.len() == 0)
        .unwrap_or(false);
    let about_empty = err.message.trim().to_lowercase().starts_with("empty");
    if empty && about_empty {
        return "This file is empty, and this server will not store a file with no bytes."
            .to_string();
    }
    transfer_detail(err, Transfer::Upload)
}

/// The sentence for a transfer's error. Anything that is not a cancelled transfer reads the
/// same as it always did.
fn transfer_detail(err: &crate::api::ApiError, kind: Transfer) -> String {
    if err.status == 0 && err.code == "cancelled" {
        return match kind {
            Transfer::Upload => CANCELLED_ROW.to_string(),
            Transfer::Download => "Cancelled. Nothing was saved to Downloads.".to_string(),
        };
    }
    human_detail(err)
}

pub fn human_detail(err: &crate::api::ApiError) -> String {
    if err.status != 0 {
        return err.message.clone();
    }
    match err.code.as_str() {
        // The server answered and this client could not read the answer: the two are not
        // speaking the same shape, which is a version question, not a dead network.
        "decode" => "The server's answer was not in the form this client reads.".to_string(),
        // The machine's own disk, said as what to check. The operating system's words
        // ("Permission denied (os error 13)") are kept in the error's message for whoever
        // reads a log, not put in front of the person.
        "write" => {
            "The file could not be saved to this machine. Check that the folder still exists and that you can write to it."
                .to_string()
        }
        "read" => {
            // A download that stopped partway says where it stopped, and that sentence is
            // worth more than any general one.
            if err.message.starts_with("The download stopped") {
                err.message.clone()
            } else {
                "The file could not be read from this machine.".to_string()
            }
        }
        // The folder was made - the server said so - and its answer did not name it, so
        // there is nothing to select. The message behind this says which field was missing.
        "no_folder_id" => "The folder was made, but the server did not say which one. Reload to see it.".to_string(),
        // The Settings check that uploads a file and reads it back. Its own message names
        // the file it could not find, which is code talk; this says what the check did.
        "probe" => "The check did not finish: the file it uploaded was not in the folder afterwards.".to_string(),
        // Already a sentence: the archive's download stopped before it finished.
        "worker" => err.message.clone(),
        // Written where it was found, and already plain: "That file is not on the server
        // any more."
        "gone" => err.message.clone(),
        // The person gave up on it. The code alone does not say which kind of transfer
        // stopped, and the sentence differs: an upload can be picked up again, a download
        // cannot. So this returns what the error itself says, and every transfer path goes
        // through transfer_detail() with the kind it knows it has. A caller that does not
        // say which kind gets no invented sentence rather than the upload's.
        "cancelled" => err.message.clone(),
        // The server took the connection and then stopped answering. The network is fine
        // and the upload is not lost, so the sentence says both: what happened, and that
        // the row's Resume continues from the chunk it stopped on.
        "silent" => SILENT_ROW.to_string(),
        _ => {
            let message = err.message.to_lowercase();
            if message.contains("timeout") || message.contains("timed out") {
                "The server did not answer in time.".to_string()
            } else {
                "The connection failed.".to_string()
            }
        }
    }
}

pub fn explain(err: &crate::api::ApiError) -> (String, String) {
    // The runtime's own words are evidence, not a sentence. "timeout: global" is the name of
    // a setting inside the HTTP library; a person reading it learns nothing, and it sat
    // directly under a sentence that had already told them what happened.
    let detail = if err.status == 0 {
        human_detail(err)
    } else if err.message.is_empty() || err.message.starts_with("Request failed") {
        // The HTTP library's own text ("Request failed (403)") under a sentence that has
        // already said what happened told a person nothing, and said 403 twice. Without a
        // message from the server there is only the status, said plainly.
        format!("The server answered {}.", err.status)
    } else {
        // The server's own words are worth keeping: they name which thing it refused.
        format!("The server answered {}: {}", err.status, err.message)
    };
    let sentence = match err.status {
        0 => {
            // A failure of this machine's own has already been said in full by the detail,
            // so it is the sentence and there is no second line to put under it.
            if local_failure(&err.code) {
                return (detail, String::new());
            }
            // No guess about why. The app knows the request did not arrive; whether the
            // server is down, the network is cut or the address is wrong, it does not.
            "Couldn't reach the server."
        }
        401 | 403 => "The server didn't accept this session. Sign in again.",
        404 => "That isn't on the server any more.",
        409 => "Something else changed it first. Reload and try again.",
        // 410 is the server saying the thing itself is gone: the bytes behind a file, an
        // expired link, an expired pair code. Its own sentence names which, and the web
        // shows that sentence, so this does too instead of "the server refused that".
        410 => {
            if err.message.is_empty() {
                "That is gone from the server."
            } else {
                return (err.message.clone(), detail);
            }
        }
        413 => "The server won't take a file that size.",
        500..=599 => "The server ran into a problem handling that.",
        _ => "The server refused that.",
    };
    (sentence.to_string(), detail)
}

/// What the sheet was trying to do, said before the reason it could not. The web's failure
/// notice is `failureNotice(err, "Could not create the folder " + name)`, so the action
/// comes first and the server's sentence after it. The desktop put only the server's
/// sentence in the toast, so a refused create read "A folder called Photos 2025 already
/// exists here." - a fact about a folder with no word about what had failed.
fn sheet_action(kind: crate::SheetKind) -> &'static str {
    use crate::SheetKind as K;
    match kind {
        K::NewFolder => "Could not create the folder",
        K::Rename => "Could not rename that",
        K::Move => "Could not move that",
        K::Share | K::ShareNew => "Could not create the link",
        K::Preview => "Could not download that",
        K::Accent => "Could not save the accent",
        K::TokenNew => "Could not create the token",
        K::EndpointNew => "Could not create the endpoint",
        _ => "That did not work",
    }
}

/// The whole toast for a sheet the server refused: what was being done, then its reason.
fn sheet_failure(kind: crate::SheetKind, err: &crate::api::ApiError) -> String {
    // The reason goes through the toast's own mapping first, so a transport failure reads
    // "Couldn't reach the server." here and is not remapped after the action is added.
    let reason = explain_text(&human_detail(err));
    let reason = reason.trim().trim_end_matches('.');
    if reason.is_empty() {
        sheet_action(kind).to_string()
    } else {
        format!("{}. {reason}.", sheet_action(kind))
    }
}

/// Toasts are for one-line outcomes, so they get the sentence only; a transport
/// failure would otherwise put an OS error in a corner of the screen.
fn explain_text(message: &str) -> String {
    if message.contains("os error") || message.contains("io:") || message.contains("connection") {
        "Couldn't reach the server.".to_string()
    } else {
        message.to_string()
    }
}

fn toast(ui: &AppWindow, ctx: &Arc<Ctx>, message: &str, bad: bool) {
    let state = ui.global::<State>();
    state.set_toast_text(if bad {
        explain_text(message).into()
    } else {
        message.into()
    });
    state.set_toast_tone(if bad { Tone::Bad } else { Tone::Plain });
    state.set_toast_visible(true);
    let _ = ctx;
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::SingleShot,
        std::time::Duration::from_millis(2600),
        move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<State>().set_toast_visible(false);
            }
        },
    );
    // The timer has to outlive this call to fire. One toast at a time is the
    // behaviour the web client has (a new toast replaces the old one), so the
    // previous timer is dropped here rather than accumulating.
    std::mem::forget(timer);
}

fn apply_me(ui: &AppWindow, ctx: &Arc<Ctx>, me: &Me) {
    crate::theme::apply(ui, &ctx.designs.lock().expect("state"), &me.settings);
    let state = ui.global::<State>();
    // The web writes `${storage.files} files` (web/src/main.ts:40), so a server holding
    // one file read "1 files" in both clients. The count and the noun agree instead.
    state.set_storage_summary(
        format!(
            "{} · {}",
            plural(me.storage.files.max(0) as usize, "file"),
            format_bytes(me.storage.logical_bytes)
        )
        .into(),
    );
    state.set_dedup_saved(if me.storage.saved_bytes > 0.0 {
        format!("{} saved by dedup", format_bytes(me.storage.saved_bytes)).into()
    } else {
        "".into()
    });
    let pct = if me.storage.logical_bytes > 0.0 {
        ((me.storage.stored_bytes / me.storage.logical_bytes) * 100.0).round() as i32
    } else {
        0
    };
    state.set_stored_pct(pct.clamp(0, 100));
    state.set_storage_detail(
        format!(
            "{} on disk of {}",
            format_bytes(me.storage.stored_bytes),
            format_bytes(me.storage.logical_bytes)
        )
        .into(),
    );
    state.set_theme(me.settings.theme.clone().into());
    state.set_scale(me.settings.scale.clone().into());
    state.set_density(me.settings.density.clone().into());
    state.set_motion(me.settings.reduced_motion.clone().into());
    state.set_auto_clean_days(me.settings.auto_clean_days as i32);
    state.set_accent(me.settings.accent.clone().into());
    state.set_accent_label(if me.settings.accent.is_empty() {
        "design default".into()
    } else {
        me.settings.accent.to_uppercase().into()
    });
    let designs: Vec<DesignItem> = ctx
        .designs
        .lock()
        .expect("state")
        .get("designs")
        .and_then(|v| v.as_object())
        .map(|map| {
            map.values()
                .map(|design| DesignItem {
                    id: design
                        .get("id")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into(),
                    name: design
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into(),
                    blurb: design
                        .get("blurb")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .into(),
                })
                .collect()
        })
        .unwrap_or_default();
    state.set_designs(ModelRc::new(VecModel::from(designs)));
}

/// The two counts the Files page's selection bar needs: how many rows are ticked, and how
/// many of those are files. A share link points at a file, so Share and Move are disabled
/// when the selection is folders only, which is what the web client does.
fn sync_selection(state: &crate::State, ctx: &Ctx) {
    let (files, folders) = selection_counts(ctx);
    let all = files + folders;
    let off = selection_off_view(ctx);
    state.set_selected_count(all as i32);
    state.set_selected_files(files as i32);
    state.set_selected_folders(folders as i32);
    state.set_selected_hidden(off as i32);
    // The line under the bar: what a ticked folder will not do, and what the list is not
    // showing. Built here, in one place, so the count it names and the count the bar shows
    // cannot drift apart.
    let mut note = String::new();
    if off > 0 {
        // Written the way a person would say it: when every ticked row is off the page there
        // is no fraction to state, and that is the case that matters most, because the list
        // then shows nothing ticked while the bar says how many are.
        if off == all {
            if all == 1 {
                note.push_str("The ticked row is not in this view. ");
            } else if all == 2 {
                note.push_str("Both ticked rows are not in this view. ");
            } else {
                note.push_str(&format!("All {} ticked rows are not in this view. ", all));
            }
        } else {
            note.push_str(&format!(
                "{} of the {} ticked {} {} not in this view. ",
                off,
                all,
                plural_word(all, "row"),
                if off == 1 { "is" } else { "are" }
            ));
        }
    }
    if files > 0 {
        if folders > 0 {
            note.push_str(
                "A folder in this selection has no share link and cannot be moved from \
                 here, so Share and Move skip it. ",
            );
        }
        note.push_str("Zip archives the folder you are in, so it is off while rows are ticked.");
    } else if folders > 1 {
        note.push_str(
            "Folders have no share link and cannot be moved from here. Zip archives the \
             folder you are in, so it is off while rows are ticked. Trash still works on them.",
        );
    } else {
        note.push_str(
            "A folder has no share link and cannot be moved from here. Zip archives the \
             folder you are in, so it is off while rows are ticked. Trash still works on it.",
        );
    }
    state.set_selection_note(note.into());
}

/// What is selected, counted from the one place the selection lives: `ctx.sel`.
///
/// A row's own `selected` flag is the view's copy, kept so the box draws a tick, and the
/// row checkbox only ever writes to that copy. Counting ticks therefore saw nothing
/// ticked: the bar said "1 SELECTED" while Share and Move sat disabled, and the toolbar's
/// own Trash answered "Select a file first" over a row that was plainly selected.
fn selection_counts(ctx: &Ctx) -> (usize, usize) {
    let sel = ctx.sel.lock().expect("state");
    let mut files = 0;
    let mut folders = 0;
    for is_folder in sel.values() {
        if *is_folder {
            folders += 1;
        } else {
            files += 1;
        }
    }
    (files, folders)
}

/// How many ticked rows the list on screen is not showing.
///
/// The count is over the whole selection, so a search or a capped page can leave a ticked
/// row with no row to draw. That row is still going where the person pointed the action,
/// and it cannot be unticked from a page that does not show it, so the bar has to say it
/// is there: a selection that exists nowhere on screen is one nobody can clear.
fn selection_off_view(ctx: &Ctx) -> usize {
    let ids: Vec<String> = ctx.sel.lock().expect("state").keys().cloned().collect();
    let rows = ctx.rows.lock().expect("state");
    ids.iter()
        .filter(|id| !rows.iter().any(|row| row.id.as_str() == id.as_str()))
        .count()
}

fn build_rows(ctx: &Ctx, listing: &Listing) -> Vec<FileItem> {
    let sel = ctx.sel.lock().expect("state");
    let mut rows = Vec::with_capacity(listing.folders.len() + listing.files.len());
    for folder in &listing.folders {
        rows.push(FileItem {
            id: folder.id.clone().into(),
            name: folder.name.clone().into(),
            size: "folder".into(),
            modified: relative_time(folder.updated_at).into(),
            modified_abs: absolute_time(folder.updated_at).into(),
            created_abs: absolute_time(folder.created_at).into(),
            mime: "folder".into(),
            path: folder.path.clone().into(),
            sha256: "".into(),
            has_thumb: false,
            is_folder: true,
            selected: sel.contains_key(&folder.id),
        });
    }
    for file in &listing.files {
        rows.push(FileItem {
            id: file.id.clone().into(),
            name: file.name.clone().into(),
            size: format_bytes(file.size).into(),
            modified: relative_time(file.updated_at).into(),
            modified_abs: absolute_time(file.updated_at).into(),
            created_abs: absolute_time(file.created_at).into(),
            mime: file.mime.clone().into(),
            path: file.path.clone().into(),
            sha256: file.sha256.clone().into(),
            has_thumb: file.thumb,
            is_folder: false,
            selected: sel.contains_key(&file.id),
        });
    }
    rows
}

fn apply_listing(ui: &AppWindow, ctx: &Arc<Ctx>, listing: &Listing) {
    let state = ui.global::<State>();
    *ctx.files.lock().expect("state") = listing.files.clone();
    *ctx.folders.lock().expect("state") = listing.folders.clone();
    *ctx.path.lock().expect("state") = listing.path.clone();
    if let Some(folder) = &listing.folder {
        *ctx.folder_id.lock().expect("state") = folder.id.clone();
        *ctx.folder_name.lock().expect("state") = folder.name.clone();
    }

    state.set_path(listing.path.clone().into());
    state.set_title(
        listing
            .path
            .rsplit('/')
            .find(|segment| !segment.is_empty())
            .unwrap_or("Files")
            .to_string()
            .into(),
    );
    let crumbs: Vec<crate::Crumb> = listing
        .breadcrumbs
        .iter()
        .map(|c| crate::Crumb {
            name: c.name.clone().into(),
            path: c.path.clone().into(),
        })
        .collect();
    state.set_crumbs(ModelRc::new(VecModel::from(crumbs)));

    let shown = (listing.files.len() + listing.folders.len()) as i64;
    let total = listing.total_files.max(0) + listing.total_folders.max(0);
    state.set_cap_notice(if total > shown {
        format!(
            "Showing the first {} of {} items. Move some into folders to see the rest.",
            shown, total
        )
        .into()
    } else {
        "".into()
    });

    let rows = build_rows(ctx, listing);
    *ctx.rows.lock().expect("state") = rows.clone();
    set_rows_with_previews(ui, ctx, rows);
    sync_selection(&state, ctx);
}

/// Fetch a preview for every card that says it has one and does not have it yet.
///
/// The web client shows a picture in the card and the desktop client showed a 22 px
/// glyph in a 240 x 88 box, because nothing read the `thumb` flag the listing sends.
/// Each card asks for its own 320 px JPEG once, on its own thread, and the answer is
/// cached by file id for the session. A request that fails - 415 for a type with no
/// preview, 503 when the server could not make one - leaves the row without a picture,
/// which is the glyph, rather than an empty box.
/// Put the rows on screen with whatever previews are already known, and start a
/// fetch for the ones that are not. The fetch lands on the previews model itself.
fn set_rows_with_previews(ui: &AppWindow, ctx: &Arc<Ctx>, rows: Vec<FileItem>) {
    let state = ui.global::<State>();
    let cache = ctx.previews.lock().expect("state");
    let previews: Vec<slint::Image> = rows
        .iter()
        .map(|row| {
            cache
                .get(row.id.as_str())
                .map(preview_image)
                .unwrap_or_default()
        })
        .collect();
    let wanted: Vec<(usize, String)> = rows
        .iter()
        .enumerate()
        .filter(|(index, row)| row.has_thumb && previews[*index].size().width == 0)
        .map(|(index, row)| (index, row.id.to_string()))
        .collect();
    drop(cache);
    state.set_rows(ModelRc::new(VecModel::from(rows)));
    state.set_previews(ModelRc::new(VecModel::from(previews)));
    load_previews(ui, ctx, wanted);
}

fn load_previews(ui: &AppWindow, ctx: &Arc<Ctx>, wanted: Vec<(usize, String)>) {
    for (index, id) in wanted {
        let api = ctx.api.clone();
        let ctx = ctx.clone();
        let weak = ui.as_weak();
        std::thread::spawn(move || {
            let Some(pixels) = api.thumb(&id).ok().and_then(|bytes| decode_preview(&bytes)) else {
                return;
            };
            ctx.previews
                .lock()
                .expect("state")
                .insert(id, pixels.clone());
            let _ = weak.upgrade_in_event_loop(move |ui| {
                let previews = ui.global::<State>().get_previews();
                if index < previews.row_count() {
                    previews.set_row_data(index, preview_image(&pixels));
                }
            });
        });
    }
}

/// Decoded RGBA pixels and their size. `Send`, unlike a Slint image, so it can cross
/// the thread that fetched it.
type Preview = (Vec<u8>, u32, u32);

fn decode_preview(bytes: &[u8]) -> Option<Preview> {
    let picture = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = picture.dimensions();
    Some((picture.into_raw(), width, height))
}

fn preview_image(preview: &Preview) -> slint::Image {
    let (pixels, width, height) = preview;
    let mut buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::new(*width, *height);
    buffer.make_mut_bytes().copy_from_slice(pixels);
    slint::Image::from_rgba8(buffer)
}

/// How many listing requests the window has made. The search probe reads it either side of a
/// typed query: one request per keystroke and one request per search look the same on screen.
#[cfg(probes)]
static LIST_REQUESTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn refresh_files(ui: &AppWindow, ctx: &Arc<Ctx>) {
    #[cfg(probes)]
    LIST_REQUESTS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let api = ctx.api.clone();
    let path = ctx.path.lock().expect("state").clone();
    let query = ctx.query.lock().expect("state").clone();
    // Typing quickly starts several of these, and they can come back in any order. Without
    // this, the answer to "ph" landing after the answer to "photo" put the wrong rows under
    // the right query - the list and the box disagreeing, with nothing on screen to say so.
    let seq = ctx
        .list_seq
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        + 1;
    let current = {
        let ctx = ctx.clone();
        move || !is_stale(seq, ctx.list_seq.load(std::sync::atomic::Ordering::SeqCst))
    };
    // A query that is not empty is a search the window is waiting on; the rows on screen
    // belong to the previous one until it answers.
    ui.global::<State>().set_searching(!query.is_empty());
    let (sort, desc) = ctx.sort.lock().expect("state").clone();
    let dir = if desc { "desc" } else { "asc" };
    let ctx = ctx.clone();
    let asked = query.clone();
    spawn(
        ui,
        move || {
            let listing = api.list(&path, &query, &sort, dir)?;
            let me = api.me()?;
            Ok::<_, crate::api::ApiError>((listing, me))
        },
        move |ui, result| {
            if !current() {
                return;
            }
            ui.global::<State>().set_searching(false);
            // The rows about to be drawn answer this query, and only now is that true:
            // setting it when the request went out made the page claim rows belonged to a
            // query they were fetched before.
            ui.global::<State>().set_applied_query(asked.clone().into());
            match result {
                Ok((listing, me)) => listing_arrived(ui, &ctx, &listing, &me),
                // A failure that lands on the page does not also need a toast: the same
                // sentence twice on one screen is the same news twice. The page carries it,
                // and Try again is what the person reaches for.
                Err(err) => listing_failed(ui, &ctx, crate::View::Files, &err),
            }
        },
    );
}

pub fn run(opts: Options) -> Result<(), slint::PlatformError> {
    let (saved_server, saved_cookie, saved_user) = load_session().unwrap_or_default();
    // The address the box offers as a placeholder is the address the app talks to. It used
    // to be only a placeholder: on a first run the box held nothing, the app held nothing,
    // and pressing Sign in sent /api/auth/login with no scheme and answered a person with
    // "bad uri". A default that is a real value is a default the app can use.
    const DEFAULT_SERVER: &str = "http://127.0.0.1:8787";
    let server = if !opts.server.is_empty() {
        opts.server.clone()
    } else if saved_server.is_empty() {
        DEFAULT_SERVER.to_string()
    } else {
        saved_server
    };
    // A session on disk is not a session the server has confirmed, but it is enough to
    // open the app. The first request is in flight for as long as the server takes, and
    // a sign-in form on the screen while it runs tells a signed-in person they are not
    // signed in - for every slow answer, not only a broken one.
    let resume_from_disk = saved_cookie.is_some();
    let api = Arc::new(Api::new(&server, saved_cookie));
    let ctx = Arc::new(Ctx {
        api: api.clone(),
        load_seq: std::sync::atomic::AtomicU64::new(0),
        list_seq: std::sync::atomic::AtomicU64::new(0),
        designs: Mutex::new(Value::Null),
        path: Mutex::new("/".into()),
        query: Mutex::new(String::new()),
        sort: Mutex::new(remembered_sort()),
        rows: Mutex::new(Vec::new()),
        files: Mutex::new(Vec::new()),
        folders: Mutex::new(Vec::new()),
        sel: Mutex::new(HashMap::new()),
        batch_skipped: Mutex::new(Vec::new()),
        preview_name: Mutex::new(String::new()),
        folder_id: Mutex::new(String::new()),
        folder_name: Mutex::new(String::new()),
        sheet_target: Mutex::new(String::new()),
        sheet_opened_at: Mutex::new(Instant::now()),
        confirm: Mutex::new(String::new()),
        picker_dir: Mutex::new(PathBuf::from(
            std::env::var("HOME").unwrap_or_else(|_| "/".into()),
        )),
        picker_picks: Mutex::new(Vec::new()),
        previews: Mutex::new(HashMap::new()),
        pair_expires: Mutex::new(0),
        share_files: Mutex::new(Vec::new()),
    });

    let ui = AppWindow::new()?;
    // The list opens the way it was left: grid view stays grid view across a restart.
    ui.global::<State>().set_grid(load_view_grid());
    // The card check is only worth having if it can be seen to catch a control that a card
    // really cuts, so this flag draws one past a real card's edge. The flag is compiled out
    // of a release build, which refuses it rather than ignoring it.
    #[cfg(probes)]
    if opts.card_clip_probe {
        ui.global::<crate::Probe>().set_clip_probe(true);
    }
    {
        let state = ui.global::<State>();
        let (sort, desc) = remembered_sort();
        state.set_sort(sort.into());
        state.set_sort_desc(desc);
        state.set_server(server.clone().into());
        state.set_username(if saved_user.is_empty() {
            "owner".into()
        } else {
            saved_user.into()
        });
        state.set_server_host(
            server
                .trim_start_matches("http://")
                .trim_start_matches("https://")
                .trim_end_matches('/')
                .to_string()
                .into(),
        );
        // The build this window is, set where the window is made rather than on a profile
        // load: /api/me does not exist on every server this client talks to, and the label
        // has nothing to do with what the server says. 0.1.120 set it there and the rail
        // foot stayed blank on a server without that route.
        state.set_version_label(format!("KFiles {}", env!("CARGO_PKG_VERSION")).into());
    }
    #[cfg(probes)]
    let scroll = opts.scroll.unwrap_or(0.0);
    // The window opens at 800x600, or at the size a review run asks for. Slint would
    // otherwise open it at the layout's minimum, and with a minimum width now set that is
    // 640x480: a smaller first window than this client has ever opened with, which is what a
    // minimum size quietly changes.
    let opening = {
        #[cfg(probes)]
        {
            opts.size.unwrap_or((800.0, 600.0))
        }
        #[cfg(not(probes))]
        {
            // f32, not a bare float: without the probe's size to constrain the type, the
            // literals stay ambiguous and `max` cannot be resolved. That is a release-only
            // compile error, which is why CI's release build caught it and this box's debug
            // build did not.
            (800.0f32, 600.0f32)
        }
    };
    // Ask the window to be that size. This used to set Slint properties that the root's
    // width and height were bound to, which pinned the layout: a resize then left every page
    // at the size the app was started with and the window clipped it.
    ui.window().set_size(slint::PhysicalSize::new(
        opening.0.max(1.0) as u32,
        opening.1.max(1.0) as u32,
    ));
    #[cfg(probes)]
    if opts.screenshot.is_some() {
        ui.set_capture(true);
    }

    // Every control reports where it landed. The screenshot run checks those next to
    // each PNG, so an overprint fails the run instead of waiting for an eye.
    let rects: Rects = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let pages: Pages = Default::default();
    let flicks: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
    {
        let flicks = flicks.clone();
        ui.global::<crate::Probe>()
            .on_flick(move |line| flicks.borrow_mut().push(line.to_string()));
    }
    {
        let rects = rects.clone();
        ui.global::<crate::Probe>().on_node({
            let pages = pages.clone();
            move |line| {
                if let Some((name, rest)) = line.split_once('|') {
                    // The page itself: a control inside a hidden container has its own
                    // visible still true, so the page reports and the check drops what
                    // is inside a page that is not shown.
                    if name == "Page" {
                        let mut parts = rest.splitn(3, ':');
                        let tick = parts
                            .next()
                            .and_then(|v| v.trim().parse::<i32>().ok())
                            .unwrap_or(-1);
                        let shown = parts
                            .next()
                            .and_then(|v| v.trim().parse::<i32>().ok())
                            .unwrap_or(1)
                            == 1;
                        let n: Vec<f32> = parts
                            .next()
                            .unwrap_or("")
                            .split(',')
                            .filter_map(|v| v.trim().parse::<f32>().ok())
                            .collect();
                        if n.len() == 4 {
                            pages
                                .borrow_mut()
                                .push((tick, shown, n[0], n[1], n[2], n[3]));
                        }
                        return;
                    }
                    // "tick:x,y,w,h". The tick is kept: a report that arrives late,
                    // after the picture for the screen it belongs to, must not be
                    // counted against the screen that is now showing.
                    // "tick:visible:x,y,w,h". Visible is part of the report because a
                    // hidden control is still laid out and still publishes, which is
                    // how an invisible button showed up as an overlap.
                    let mut parts = rest.splitn(4, ':');
                    let tick = parts
                        .next()
                        .and_then(|v| v.trim().parse::<i32>().ok())
                        .unwrap_or(-1);
                    let visible = parts
                        .next()
                        .and_then(|v| v.trim().parse::<i32>().ok())
                        .unwrap_or(1)
                        == 1;
                    let view = parts.next().unwrap_or("").trim().to_string();
                    let body = parts.next().unwrap_or(rest);
                    let n: Vec<f32> = body
                        .split(',')
                        .filter_map(|v| v.trim().parse::<f32>().ok())
                        .collect();
                    if n.len() == 4 {
                        rects.borrow_mut().push((
                            tick,
                            visible,
                            view,
                            name.to_string(),
                            n[0],
                            n[1],
                            n[2],
                            n[3],
                        ));
                    }
                }
            }
        });
    }

    wire(&ui, &ctx);
    wire_more(&ui, &ctx);
    wire_actions(&ui, &ctx);
    wire_rest(&ui, &ctx);
    if resume_from_disk {
        // Open on the files page with its loading state, so the window shows the app
        // working rather than a form to fill in again.
        let state = ui.global::<State>();
        state.set_view(View::Files);
        state.set_list_loading(true);
    }
    initial_load(&ui, &ctx, resume_from_disk);

    #[cfg(probes)]
    if let Some(dir) = opts.screenshot.clone() {
        capture(
            &ui,
            &ctx,
            dir,
            rects.clone(),
            flicks.clone(),
            pages.clone(),
            scroll,
            opts.audit_fixture,
        );
    }
    #[cfg(probes)]
    if let Some(dir) = opts.tab_probe.clone() {
        tab_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.dialog_probe.clone() {
        dialog_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.menu_probe.clone() {
        menu_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.search_probe.clone() {
        search_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.select_probe.clone() {
        select_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.preview_probe.clone() {
        preview_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.login_probe.clone() {
        login_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some((dir, folder)) = opts.zip_shot.clone() {
        zip_shot(&ui, &ctx, dir, folder);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.nav_probe.clone() {
        nav_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.slow_walk.clone() {
        slow_walk(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.token_double_probe.clone() {
        token_double_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.press_double_probe.clone() {
        press_double_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.zip_stop_probe.clone() {
        zip_stop_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.press_audit_probe.clone() {
        press_audit_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.hang_probe.clone() {
        hang_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.keys_probe.clone() {
        // KF_KEYS_LISTEN=1 makes it listen instead of pressing: real input then comes from
        // xdotool, so a key that never arrives can be blamed on the right thing.
        match std::env::var("KF_KEYS_LISTEN") {
            Ok(v) if v == "1" => keys_listen(&ui, dir, 25),
            _ => keys_probe(&ui, dir),
        }
    }
    #[cfg(probes)]
    if let Some(dir) = opts.webhooks_probe.clone() {
        webhooks_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.confirm_probe.clone() {
        confirm_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.fixture_probe.clone() {
        fixture_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.trash_notice_probe.clone() {
        trash_notice_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.drop_probe.clone() {
        drop_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.open_probe.clone() {
        open_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.login_refused_probe.clone() {
        login_refused_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.pagination_probe.clone() {
        pagination_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.motion_probe.clone() {
        motion_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.name_probe.clone() {
        name_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.preview_gone_probe.clone() {
        preview_gone_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.save_probe.clone() {
        save_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.account_probe.clone() {
        account_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.settings_probe.clone() {
        settings_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.empty_probe.clone() {
        empty_folder_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.options_probe.clone() {
        options_probe(&ui, dir, rects.clone(), false);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.options_flip_probe.clone() {
        options_probe(&ui, dir, rects.clone(), true);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.sheet_scroll_probe.clone() {
        sheet_scroll_probe(&ui, dir, rects.clone());
    }
    #[cfg(probes)]
    if let Some(dir) = opts.install_probe.clone() {
        install_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.sort_probe.clone() {
        sort_menu_probe(&ui, dir, rects.clone());
    }
    #[cfg(probes)]
    if let Some(dir) = opts.copy_probe.clone() {
        copy_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.error_probe.clone() {
        error_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.gone_probe.clone() {
        gone_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.expired_probe.clone() {
        expired_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.design_probe.clone() {
        design_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.revoke_probe.clone() {
        revoke_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.move_probe.clone() {
        move_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.refuse_probe.clone() {
        refuse_probe(&ui, dir);
    }
    #[cfg(probes)]
    if let Some(dir) = opts.download_probe.clone() {
        download_probe(&ui, &ctx, dir);
    }
    #[cfg(probes)]
    if let Some((dir, file)) = opts.upload_probe.clone() {
        upload_probe(&ui, &ctx, dir, file);
    }

    ui.run()
}

fn wire(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let logic = ui.global::<Logic>();

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_sign_in(move || {
            let state = ui.global::<State>();
            let server = state.get_server().trim().to_string();
            let username = state.get_username().to_string();
            let password = state.get_password().to_string();
            // An address with nothing in it is not a request the server can answer, and the
            // library's own sentence for it ("bad uri: /api/auth/login is missing scheme")
            // is about a URL, not about the empty box the person is looking at.
            if server.is_empty() {
                state.set_error("Fill in the server address first.".into());
                return;
            }
            state.set_busy(true);
            state.set_loading_text("Signing in…".into());
            state.set_error("".into());
            let ctx2 = ctx.clone();
            // The sign-in runs on the window's own client. Building a second one and then
            // copying its address and cookie across was two objects pretending to be one,
            // and each field copied was a field that could be forgotten - which happened
            // twice: first the address, then the cookie. One client, pointed at the address
            // the person typed before it is asked anything.
            let api = ctx.api.clone();
            api.set_base(&server);
            spawn(
                &ui,
                move || {
                    api.login(&username, &password)?;
                    let designs = api.design_json()?;
                    let me = api.me()?;
                    let listing = api.list("/", "", "name", "asc")?;
                    Ok::<_, crate::api::ApiError>((designs, me, listing))
                },
                move |ui, result| {
                    let state = ui.global::<State>();
                    state.set_busy(false);
                    state.set_password("".into());
                    match result {
                        Ok((designs, me, listing)) => {
                            *ctx2.designs.lock().expect("state") = designs;
                            save_session(&ctx2.api.base(), ctx2.api.cookie(), &me.user.username);
                            state.set_view(View::Files);
                            state.set_error("".into());
                            // The same way every other listing arrives, so a sentence left
                            // over from a request made before the sign-in cannot outlive it.
                            listing_arrived(ui, &ctx2, &listing, &me);
                        }
                        Err(err) => {
                            state.set_error(err.message.into());
                        }
                    }
                },
            );
        });
    }

    {
        let ui = ui.clone_strong();
        logic.on_cancel_uploads(move || {
            if let Ok(slot) = upload_cancel_switch().lock() {
                if let Some(flag) = slot.as_ref() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            if let Ok(slot) = download_cancel_switch().lock() {
                if let Some(flag) = slot.as_ref() {
                    flag.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
            // The row says so at once instead of waiting for the chunk already on the wire
            // to come back: the press is the person's answer, not a request to the server.
            // It says it in the same sentence the transfer ends on, and it carries Resume,
            // so the row is not left showing the word "cancelled" until a chunk that may
            // have ten minutes of timeout left finally answers.
            let state = ui.global::<State>();
            let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
            for row in rows.iter_mut() {
                if cancellable(row) {
                    // A download has nothing to resume: the sentence an upload gets would
                    // promise the file back and then fail when the press was taken.
                    let is_upload = !row.path.is_empty();
                    row.state = "error".into();
                    row.detail = if is_upload {
                        CANCELLED_ROW.into()
                    } else {
                        "Cancelling...".into()
                    };
                    row.resume = is_upload;
                    row.when = stopped_at();
                }
            }
            put_uploads(&state, ModelRc::new(VecModel::from(rows)));
        });
    }

    {
        let ui = ui.clone_strong();
        logic.on_clear_uploads(move || {
            // Clear takes the stopped rows and leaves a transfer that is still running: the
            // press is about the reasons sitting on the strip, not about the work in it.
            let state = ui.global::<State>();
            let left: Vec<crate::UploadRow> =
                state.get_uploads().iter().filter(in_flight).collect();
            put_uploads(&state, ModelRc::new(VecModel::from(left)));
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_resume_upload(move |path| {
            // The row's Resume. The server hands back the open upload for the same name,
            // size and hash, so this continues from the first chunk it is missing instead
            // of sending the file again - the sentence on the row is the whole promise.
            let file = std::path::PathBuf::from(path.as_str());
            if !file.is_file() {
                // The file moved or went away since the row was made. Saying so is the
                // whole job: a transfer of a file that is not there reads its own error.
                toast(&ui, &ctx, "That file is not on this machine any more", true);
                return;
            }
            // A kept reason can sit on the strip under a transfer that is still running,
            // and its Resume used to start a new batch: the running transfer's rows went
            // away while its bytes kept going, which reads as it having finished. One
            // batch owns the strip at a time, so the press is answered instead.
            let state = ui.global::<State>();
            let rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
            if let Some(row) = running_row(&rows) {
                let said = format!(
                    "{} is still uploading. Cancel it or wait for it to finish, then Resume.",
                    row.name
                );
                toast(&ui, &ctx, &said, true);
                return;
            }
            start_uploads(&ui, &ctx, vec![file]);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_refresh(move || {
            // This is the page error's Retry, on every screen that has one. It used to
            // call the files list's refresh, which cannot clear a page error and, on
            // Shares, Trash or Webhooks, listed files instead of reloading the page.
            load_view(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_open_folder(move |path| {
            *ctx.path.lock().expect("state") = path.to_string();
            *ctx.sel.lock().expect("state") = HashMap::new();
            ui.global::<State>().set_query("".into());
            *ctx.query.lock().expect("state") = String::new();
            refresh_files(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        // The box calls this on every character. A request per keystroke means five
        // listings for the word "photo", each one a round trip, and on a slow link the list
        // flickers through every prefix. Wait for a pause, then ask once.
        let typing = std::rc::Rc::new(slint::Timer::default());
        {
            let ui = ui.clone_strong();
            let ctx = ctx.clone();
            typing.start(
                slint::TimerMode::SingleShot,
                std::time::Duration::from_millis(250),
                move || refresh_files(&ui, &ctx),
            );
        }
        logic.on_search(move |query| {
            *ctx.query.lock().expect("state") = query.to_string();
            typing.restart();
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_sort(move |sort| {
            let (field, desc) = {
                let mut current = ctx.sort.lock().expect("state");
                current.0 = sort.to_string();
                (current.0.clone(), current.1)
            };
            save_view_sort(&field, desc);
            refresh_files(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_sort_desc(move |desc| {
            let (field, desc) = {
                let mut current = ctx.sort.lock().expect("state");
                current.1 = desc;
                (current.0.clone(), current.1)
            };
            save_view_sort(&field, desc);
            refresh_files(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_toggle_sort_desc(move || {
            let (field, desc) = {
                let mut current = ctx.sort.lock().expect("state");
                current.1 = !current.1;
                (current.0.clone(), current.1)
            };
            save_view_sort(&field, desc);
            refresh_files(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        logic.on_set_grid(move |grid| {
            ui.global::<State>().set_grid(grid);
            save_view_grid(grid);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_toggle_row(move |index| {
            let rows = ctx.rows.lock().expect("state");
            let Some(row) = rows.get(index as usize) else {
                return;
            };
            let id = row.id.to_string();
            let is_folder = row.is_folder;
            {
                let mut sel = ctx.sel.lock().expect("state");
                if sel.remove(&id).is_none() {
                    sel.insert(id, is_folder);
                }
            }
            drop(rows);
            let state = ui.global::<State>();
            let mut rows = state.get_rows().iter().collect::<Vec<_>>();
            if let Some(row) = rows.get_mut(index as usize) {
                row.selected = !row.selected;
            }
            state.set_rows(ModelRc::new(VecModel::from(rows)));
            sync_selection(&state, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_select_all(move |on| {
            {
                let mut sel = ctx.sel.lock().expect("state");
                if on {
                    // Ticking the header adds the rows on screen and keeps the ones it is
                    // not showing: the bar counts those, and clearing them here would take
                    // a row off the list the person cannot see to put it back.
                    for row in ctx.rows.lock().expect("state").iter() {
                        sel.insert(row.id.to_string(), row.is_folder);
                    }
                } else {
                    sel.clear();
                }
            }
            let state = ui.global::<State>();
            let rows: Vec<FileItem> = state
                .get_rows()
                .iter()
                .map(|mut row| {
                    row.selected = on;
                    row
                })
                .collect();
            state.set_rows(ModelRc::new(VecModel::from(rows)));
            sync_selection(&state, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_design(move |design| {
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            spawn(
                &ui,
                move || api.save_settings(&serde_json::json!({ "design": design.to_string() })),
                move |ui, result| match result {
                    Ok(()) => refresh_files(ui, &ctx2),
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_navigate(move |view| {
            ui.global::<State>().set_view(view);
            load_view(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_files_root(move || {
            // The rail's Files is the way out of a folder that will not load: it goes to the
            // root, clears the search, and loads, so the screen cannot trap a person on a
            // folder that no longer exists.
            *ctx.path.lock().expect("state") = "/".to_string();
            *ctx.sel.lock().expect("state") = HashMap::new();
            *ctx.query.lock().expect("state") = String::new();
            {
                let state = ui.global::<State>();
                state.set_query("".into());
                state.set_view(crate::View::Files);
            }
            load_view(&ui, &ctx);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_sign_out(move || {
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            spawn(
                &ui,
                move || api.logout(),
                move |ui, _| {
                    let _ = std::fs::remove_file(session_path());
                    let state = ui.global::<State>();
                    state.set_view(View::Login);
                    toast(ui, &ctx2, "Signed out", false);
                },
            );
        });
    }
}

fn initial_load(ui: &AppWindow, ctx: &Arc<Ctx>, resume_from_disk: bool) {
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    spawn(
        ui,
        move || {
            // A design fetch that timed out means the server is not answering, and the two
            // requests behind it will each wait their own thirty seconds to learn the same
            // thing: the window said nothing for a minute because of that queue. When the
            // network itself failed, the answer is already known.
            let designs = match api.design_json() {
                Ok(value) => value,
                Err(err) if err.status == 0 => return (Value::Null, None, Some(err)),
                Err(_) => Value::Null,
            };
            match api.signed_in() {
                // The server answered: either there is a session to restore or there is not.
                Ok(true) => match api.me() {
                    Ok(me) => {
                        let listing = api.list("/", "", "name", "asc").ok();
                        (designs, Some((me, listing)), None)
                    }
                    Err(err) => (designs, None, Some(err)),
                },
                Ok(false) => (designs, None, None),
                // The question could not be asked. That is not the server rejecting a
                // session, so it must not be reported as one.
                Err(err) => (designs, None, Some(err)),
            }
        },
        move |ui, (designs, session, failure)| {
            *ctx.designs.lock().expect("state") = designs;
            match session {
                Some((me, listing)) => {
                    let state = ui.global::<State>();
                    state.set_view(View::Files);
                    // The window opened on the files page with its loading state, so the
                    // answer has to end it. Without this the skeleton stayed under the
                    // first listing until the person navigated somewhere and came back -
                    // a screen that never stops loading, from the fix that was meant to
                    // stop it saying the wrong thing while it waited.
                    state.set_list_loading(false);
                    apply_me(ui, &ctx, &me);
                    if let Some(listing) = listing {
                        apply_listing(ui, &ctx, &listing);
                    }
                }
                None => {
                    // Nothing is signed in, but the tokens are known, so the sign-in
                    // screen already wears the server's design.
                    let settings = crate::api::Settings::default();
                    crate::theme::apply(ui, &ctx.designs.lock().expect("state"), &settings);
                    let state = ui.global::<State>();
                    state.set_list_loading(false);
                    match failure {
                        // A saved session whose first request failed is not a sign-out.
                        // Keep the app open on the error it can name, with the reload
                        // that every failed load has, instead of asking for a password
                        // that was never the problem.
                        Some(err) if resume_from_disk => {
                            let (sentence, detail) = explain(&err);
                            state.set_view(View::Files);
                            state.set_load_error(sentence.into());
                            state.set_load_error_detail(detail.into());
                        }
                        _ => state.set_view(View::Login),
                    }
                }
            }
        },
    );
}

/// Upload one file through the same code the picker uses, capturing the window every
/// 400 ms while it runs. This is the proof for the upload strip: real bytes, real
/// progress, the window's own pixels.
#[cfg(probes)]
/// Uploads a file of its own, then downloads it through the client's own path and
/// photographs the strip while the bytes move, printing the row at every shot. Before
/// this the download path read the whole body into memory and said nothing until it was
/// over: every button greyed out and the window looked stuck.
#[cfg(probes)]
fn download_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let started = std::cell::Cell::new(false);
    let pressed = std::cell::Cell::new(false);
    let made: Arc<Mutex<(String, String)>> = Arc::new(Mutex::new((String::new(), String::new())));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name = format!("download-probe-{stamp}.bin");
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(400),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            if !started.get() {
                started.set(true);
                let api = ctx.api.clone();
                let made = made.clone();
                let local = shots.join(&name);
                let remote = name.clone();
                std::thread::spawn(move || {
                    // 6 MiB with a shape, so the transfer lasts long enough to be seen and
                    // a truncated download cannot pass by matching a short file.
                    let bytes: Vec<u8> =
                        (0..6 * 1024 * 1024usize).map(|i| (i % 241) as u8).collect();
                    if std::fs::write(&local, &bytes).is_err() {
                        return;
                    }
                    let mut tick = |_f: f64| {};
                    if let Ok(report) = api.upload_file(&local, "/", &mut tick) {
                        let mut m = made.lock().expect("state");
                        m.0 = report.id.clone();
                        m.1 = remote;
                    }
                });
            }
            let (id, remote) = {
                let m = made.lock().expect("state");
                (m.0.clone(), m.1.clone())
            };
            if !id.is_empty() && !pressed.get() {
                pressed.set(true);
                save_download(&ui, &ctx, &id, &remote);
            }
            if let Ok(buffer) = ui.window().take_snapshot() {
                if let Some(image) = image::RgbaImage::from_raw(
                    buffer.width(),
                    buffer.height(),
                    buffer.as_bytes().to_vec(),
                ) {
                    let _ = image.save(dir.join(format!("{:02}.png", n)));
                }
            }
            let rows = ui.global::<State>().get_uploads();
            if let Some(row) = rows.row_data(rows.row_count().saturating_sub(1)) {
                eprintln!(
                    "download probe: {:>5.1}s {} / {} / {}%",
                    (n as f64) * 0.4,
                    row.name,
                    row.detail,
                    row.pct
                );
            }
            step.set(n + 1);
            // Forty seconds, not sixteen: the probe uploads its file first, and through
            // the three-second proxy that upload alone takes a dozen seconds, so a shorter
            // window photographs the wait before the download has started moving.
            if n + 1 >= 100 {
                stopper.stop();
                slint::quit_event_loop().ok();
            }
        },
    );
}

#[cfg(probes)]
fn upload_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf, file: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let index = std::cell::Cell::new(0usize);
    let started = std::cell::Cell::new(false);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(400),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            if !started.get() {
                started.set(true);
                start_uploads(&ui, &ctx, vec![file.clone()]);
            }
            let n = index.get();
            if let Ok(buffer) = ui.window().take_snapshot() {
                if let Some(image) = image::RgbaImage::from_raw(
                    buffer.width(),
                    buffer.height(),
                    buffer.as_bytes().to_vec(),
                ) {
                    let _ = image.save(dir.join(format!("{:02}.png", n)));
                }
            }
            if let Some(row) = ui.global::<State>().get_uploads().row_data(0) {
                eprintln!(
                    "upload probe: {:>5.1}s {} / {} / {}%",
                    (n as f64) * 0.4,
                    row.name,
                    row.detail,
                    row.pct
                );
            }
            index.set(n + 1);
            // Forty seconds: long enough for the quick timeout to fire and the strip to say
            // what happened, not only long enough to see it waiting.
            if n + 1 >= 100 {
                stopper.stop();
                slint::quit_event_loop().ok();
            }
        },
    );
}

/// Walk the focus chain and capture a frame at every stop, then press Enter and
/// Escape on the last two so the capture shows what those keys do. Every frame is
/// the window's own pixels (`take_snapshot`), the same path `--screenshot` uses, so
/// the proof does not depend on anything outside the app.
#[cfg(probes)]
fn refuse_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => ui.global::<Logic>().invoke_new_folder(),
                1 => {
                    ui.global::<State>()
                        .set_fields(ModelRc::new(VecModel::from(vec![crate::FormField {
                            key: "name".into(),
                            label: "FOLDER NAME".into(),
                            value: "".into(),
                            placeholder: "Folder name".into(),
                            kind: "text".into(),
                            options: ModelRc::new(
                                VecModel::from(Vec::<slint::SharedString>::new()),
                            ),
                            error: "".into(),
                        }])));
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                _ => {
                    // The frame is the evidence of what was drawn; this line is the evidence
                    // that the refusal happened at all. A probe that only photographs cannot
                    // tell a refusal from a sheet that never opened.
                    let state = ui.global::<State>();
                    let title = state.get_sheet_title().to_string();
                    let error = state
                        .get_fields()
                        .iter()
                        .find(|f| f.key.as_str() == "name")
                        .map(|f| f.error.to_string())
                        .unwrap_or_default();
                    let refused = !title.is_empty() && !error.is_empty();
                    println!(
                        "{} the new-folder sheet refused an empty name: sheet {:?} still open, the field says {:?}",
                        if refused { "ok" } else { "FAIL" },
                        title,
                        error
                    );
                    // Every control publishes once for this picture, whether or not it
                    // moved since the last one.
                    let probe = ui.global::<crate::Probe>();
                    probe.set_tick(probe.get_tick() + 1);
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(dir.join("sheet-refused.png"));
                        }
                    }
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Type a folder that does not exist into the move sheet and photograph the refusal,
/// then move the file into a folder that does exist and photograph that. The sheet used
/// to submit whatever was typed, so this is the check and its other half.
#[cfg(probes)]
fn move_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    // The probe moves a file it uploaded itself into a folder it made, and deletes both at the
    // end. It used to move whatever the first row happened to be into a folder called "photos"
    // and assume the machine it ran on had one.
    const DEST: &str = "move-probe-dest";
    // Sorts before the fixture's cap*.bin files, and that is load bearing: the window shows
    // the first 2003 items, so a file whose name sorted after them would never appear in the
    // listing the probe reads, however long it waited.
    const SRC: &str = "0-move-probe-src.bin";
    // Every wait is bounded and ends in a verdict: a probe killed by the job timeout has told
    // nobody anything and leaves its mess behind.
    const TICKS: u32 = 10;
    let made: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let waited = std::cell::Cell::new(0u32);
    let ctx = ctx.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    // Fn, not FnOnce: the probe can end here in two places (the bounded wait giving up, and
    // the end of the run), and both must leave the account as they found it.
    let cleanup = {
        let api = ctx.api.clone();
        let made = made.clone();
        std::rc::Rc::new(move || {
            let api = api.clone();
            let id = made.lock().expect("state").clone();
            std::thread::spawn(move || {
                if let Some(id) = id {
                    let _ = api.trash_folder(&id);
                    let _ = api.purge(&id);
                }
                let _ = slint::invoke_from_event_loop(|| {
                    slint::quit_event_loop().ok();
                });
            });
        })
    };
    let end_cleanup = cleanup.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        if let Ok(id) = api.new_folder("/", DEST) {
                            *made.lock().expect("state") = Some(id);
                        }
                        let local = std::env::temp_dir().join(SRC);
                        let _ = std::fs::write(&local, b"kfiles move probe\n");
                        let mut tick = |_done: f64| {};
                        let _ = api.upload_file(&local, "/", &mut tick);
                        let _ = std::fs::remove_file(&local);
                    });
                }
                1 => refresh_files(&ui, &ctx),
                2 => {
                    let rows = ui.global::<State>().get_rows();
                    match rows.iter().position(|r| r.name == SRC) {
                        Some(index) => ui.global::<Logic>().invoke_toggle_row(index as i32),
                        None => {
                            waited.set(waited.get() + 1);
                            if waited.get() >= TICKS {
                                let names: Vec<String> =
                                    rows.iter().take(8).map(|r| r.name.to_string()).collect();
                                println!(
                                    "FAIL the file the probe uploaded never appeared in the listing after {} s: {} row(s), first {:?}",
                                    TICKS * 800 / 1000,
                                    rows.row_count(),
                                    names
                                );
                                stopper.stop();
                                cleanup();
                                return;
                            }
                            refresh_files(&ui, &ctx);
                            return;
                        }
                    }
                }
                3 => ui.global::<Logic>().invoke_move_selection(),
                4 => {
                    move_probe_path(&ui, "photos/2026");
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                5 => shot(&ui, &dir, "sheet-move-checking"),
                6 => {
                    shot(&ui, &dir, "sheet-move-refused");
                    let state = ui.global::<State>();
                    let title = state.get_sheet_title().to_string();
                    let error = state
                        .get_fields()
                        .iter()
                        .find(|f| f.key.as_str() == "path")
                        .map(|f| f.error.to_string())
                        .unwrap_or_default();
                    let refused = !title.is_empty() && !error.is_empty();
                    println!(
                        "{} the move sheet refused a folder that does not exist: sheet {:?} still open, the field says {:?}",
                        if refused { "ok" } else { "FAIL" },
                        title,
                        error
                    );
                }
                7 => {
                    move_probe_path(&ui, "coast.jpg");
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                8 => shot(&ui, &dir, "sheet-move-into-file"),
                9 => {
                    move_probe_path(&ui, DEST);
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                10 => {
                    shot(&ui, &dir, "sheet-move-done");
                    let state = ui.global::<State>();
                    let kind = state.get_sheet();
                    let error = state
                        .get_fields()
                        .iter()
                        .find(|f| f.key.as_str() == "path")
                        .map(|f| f.error.to_string())
                        .unwrap_or_default();
                    let closed = kind == crate::SheetKind::None;
                    println!(
                        "{} the move into a folder that exists closed the sheet: sheet {:?}, field error {:?}",
                        if closed { "ok" } else { "FAIL" },
                        kind,
                        error
                    );
                }
                11 => {
                    stopper.stop();
                    end_cleanup();
                    return;
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

#[cfg(probes)]
fn move_probe_path(ui: &AppWindow, value: &str) {
    ui.global::<State>()
        .set_fields(ModelRc::new(VecModel::from(vec![crate::FormField {
            key: "path".into(),
            label: "DESTINATION FOLDER".into(),
            value: value.into(),
            placeholder: "/photos/2026".into(),
            kind: "text".into(),
            options: ModelRc::new(VecModel::from(Vec::<slint::SharedString>::new())),
            error: "".into(),
        }])));
}

#[cfg(probes)]
fn shot(ui: &AppWindow, dir: &std::path::Path, name: &str) {
    if let Ok(buffer) = ui.window().take_snapshot() {
        if let Some(image) =
            image::RgbaImage::from_raw(buffer.width(), buffer.height(), buffer.as_bytes().to_vec())
        {
            let _ = image.save(dir.join(format!("{}.png", name)));
        }
    }
}

/// Select one row and photograph the header, which used to draw the same unchecked box
/// for "nothing selected" and for "some of it selected".
/// Show the sign-in screen and photograph it. It does not sign anything out: the view is
/// set directly, so a probe run leaves the saved session alone and the other screens keep
/// their session.
#[cfg(probes)]
fn login_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(900),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            if n == 0 {
                ui.global::<Logic>().invoke_navigate(crate::View::Login);
            } else if n == 2 {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join("login.png"));
                    }
                }
                // The card scrolls when the window is too short for it, so the second
                // picture is taken at the bottom of it: that is where the sentence under
                // the button is, and a picture of the top cannot show it is whole.
                ui.global::<State>().set_login_bottom(true);
            } else if n >= 4 {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join("login-scrolled.png"));
                    }
                }
                let state = ui.global::<State>();
                let view = format!("{:?}", state.get_view());
                let error = state.get_error().to_string();
                println!(
                    "{} the login page is the page on screen: view {:?}, form error {:?}",
                    if view == "Login" && error.is_empty() {
                        "ok"
                    } else {
                        "FAIL"
                    },
                    view,
                    error
                );
                stopper.stop();
                slint::quit_event_loop().ok();
            }
            step.set(n + 1);
        },
    );
}

/// Opens the share sheet and the expiry list inside it, and photographs the list.
/// The list a select opens belongs to a field inside a dialog. It has to sit inside that
/// dialog and clear its own field: below the field when there is room, above it when
/// there is not. Clamping to the window let it spill onto the page behind the sheet at
/// 400 tall and cover the rest of the form, which reads as a broken sheet.
#[cfg(probes)]
fn list_placement_problem(rects: &[Rect], want: &str) -> Option<String> {
    // The last thing each control said about itself, whatever tick it said it on. Reading
    // only the newest tick made a control that had not moved read as absent, and an absent
    // control made the whole check return "fine": it passed on a frame where the list was
    // over the sheet's title.
    let find = |name: &str| rects.iter().filter(|r| r.3 == name).max_by_key(|r| r.0);
    let Some(panel) = find("SheetPanel") else {
        return Some("the sheet never reported its panel".into());
    };
    let Some(menu) = find("SelectMenu") else {
        return Some("the open list never reported where it landed".into());
    };
    let Some(field) = find("SelectField") else {
        return Some("the field never reported where it landed".into());
    };
    let (mx, my, mw, mh) = (menu.4, menu.5, menu.6, menu.7);
    let (px, py, pw, ph) = (panel.4, panel.5, panel.6, panel.7);
    let (fx, fy, _fw, fh) = (field.4, field.5, field.6, field.7);
    if mx < px - 1.0 || my < py - 1.0 || mx + mw > px + pw + 1.0 || my + mh > py + ph + 1.0 {
        return Some(format!(
            "the list ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) left its sheet ({px:.0},{py:.0} {pw:.0}x{ph:.0})"
        ));
    }
    // Covering the field below is what a dropdown does. Covering the buttons that end the
    // dialog is not: the list hides the one thing the person still has to press, and at
    // 900x600 it left "ncel" showing under its own edge.
    if let Some(footer) = find("SheetFooter") {
        let (ffx, ffy, ffw, ffh) = (footer.4, footer.5, footer.6, footer.7);
        let overlap_x = mx < ffx + ffw - 1.0 && mx + mw > ffx + 1.0;
        let overlap_y = my < ffy + ffh - 1.0 && my + mh > ffy + 1.0;
        if overlap_x && overlap_y {
            return Some(format!(
                "the list ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) covers the sheet's buttons ({ffx:.0},{ffy:.0} {ffw:.0}x{ffh:.0})"
            ));
        }
    }
    // The title and the sentence above the fields say what the dialog is for, and a list
    // over them leaves the person reading a menu with no idea what it belongs to. The
    // assertion names those words' own rects, not the container they sit in: reading the
    // body's top passed a frame whose list covered the sentence, because the body starts
    // with the sentence.
    for (name, what) in [
        ("SheetDescription", "the sentence"),
        ("SheetTitle", "the title"),
    ] {
        if let Some(words) = find(name) {
            if my < words.5 + words.7 - 1.0 && my + mh > words.5 + 1.0 {
                return Some(format!(
                    "the list ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) covers {what} ({:.0},{:.0} {:.0}x{:.0})",
                    words.4, words.5, words.6, words.7
                ));
            }
        }
    }
    let below = my >= fy + fh - 1.0;
    let above = my + mh <= fy + 1.0;
    if want == "above" && !above {
        return Some(format!(
            "the list ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) was expected above its field ({fx:.0},{fy:.0} {fh:.0} tall) and is not; sheet ({px:.0},{py:.0} {pw:.0}x{ph:.0})"
        ));
    }
    // Overlapping the field is allowed only when neither side of it has room for the
    // list: then there is nowhere else inside the sheet to put it.
    let room_below = py + ph - (fy + fh) - 8.0;
    let room_above = fy - py - 8.0;
    let nowhere = room_below < mh - 1.0 && room_above < mh - 1.0;
    if !below && !above && !nowhere {
        return Some(format!(
            "the list ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) sits on top of its field ({fx:.0},{fy:.0} {fh:.0} tall) though {room_above:.0} above and {room_below:.0} below were free"
        ));
    }
    None
}

/// Open a share sheet with its expiry list, photograph it, and check where the list
/// landed. Two cases: the select is the first field, where the list has to drop below it,
/// and the select is the last of four, where there is no room below and it has to open
/// upward. A branch that has never rendered is a branch that does not work yet.
/// Signs in from the login form, the way a person does, then lists the root folder and
/// photographs it. A packaged build that can only be started with a session file already
/// in place has not been installed by anyone, so the probe types into the same two fields
/// and presses the same button.
#[cfg(probes)]
fn install_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1200),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let logic = ui.global::<Logic>();
            match step.get() {
                0 => logic.invoke_navigate(crate::View::Login),
                1 => {
                    shoot_list(&ui, &out, "install-login.png");
                    // The server address comes from --server, and the password from the
                    // environment so it never appears in a process listing.
                    let password = std::env::var("KFILES_PROBE_PASSWORD").unwrap_or_default();
                    state.set_username("owner".into());
                    state.set_password(password.into());
                }
                2 => {
                    logic.invoke_sign_in();
                }
                3 | 4 => {}
                5 => {
                    shoot_list(&ui, &out, "install-files.png");
                    let rows = state.get_rows().row_count();
                    let view = state.get_view();
                    eprintln!("install probe: signed in, view {view:?}, {rows} row(s) listed");
                    if rows == 0 {
                        eprintln!("install probe: no rows listed, so the listing was not proven");
                        std::process::exit(1);
                    }
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(step.get() + 1);
        },
    );
}

/// Photographs a sheet whose body is taller than its viewport, at both ends of its scroll,
/// and asserts what the pictures should show. Three things, each of which would have caught
/// the frame that passed while it was plainly wrong: the last field ends inside the
/// viewport, the content moves up when the body is scrolled down, and asking for more than
/// there is leaves the content at its own top rather than a screen of blank.
#[cfg(probes)]
fn sheet_scroll_probe(ui: &AppWindow, dir: PathBuf, rects: Rects) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    // Where the two ends of the content sat, so direction is a number and not an eyeball.
    let first_before = std::cell::Cell::new(f32::NAN);
    let last_before = std::cell::Cell::new(f32::NAN);
    let last_after = std::cell::Cell::new(f32::NAN);
    let last_bottom = std::cell::Cell::new(f32::NAN);
    let viewport_bottom = std::cell::Cell::new(f32::NAN);
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(600),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let at = |n: &str| {
                rects
                    .borrow()
                    .iter()
                    .filter(|r| r.3 == n)
                    .max_by_key(|r| r.0)
                    .cloned()
            };
            // The top of the body's content. A field does not report a rect of its own, so
            // the sentence at the top is the one that says where the content starts: asking
            // for a field left the clamp assertion passing on a NaN it never checked.
            let top_of_content = |rs: &[Rect]| {
                rs.iter()
                    .filter(|r| r.1 && r.3 == "SheetDescription")
                    .max_by_key(|r| r.0)
                    .cloned()
            };
            let line = |n: &str| match at(n) {
                Some(r) => format!("{},{},{},{}", r.4, r.5, r.6, r.7),
                None => "never reported".into(),
            };
            let dump = |name: &str| {
                let text = format!(
                    "{name}\npanel: {}\nviewport: {}\nfirst field: {}\nlast field: {}\nbar: {}\nbuttons: {}\n",
                    line("SheetPanel"),
                    line("SheetViewport"),
                    line("Field"),
                    line("SelectField"),
                    line("SheetScroll"),
                    line("SheetFooter"),
                );
                let _ = std::fs::write(out.join(format!("{name}.txt")), text);
            };
            match step.get() {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Files);
                }
                1 => {
                    // Twelve fields, not four. The four the probe first opened fitted inside the
                    // 274 px body at 640x480, so there was nothing to scroll and the probe read
                    // "the content did not move up" about a sheet with no overflow: a red that
                    // named the instrument's own premise. A sheet has to be taller than its body
                    // before a scroll check means anything. The select stays last, because it is
                    // the row the probe measures as the end of the content.
                    let mut fields = Vec::new();
                    for i in 0..11 {
                        fields.push(form_field(
                            &format!("field{}", i + 1),
                            &format!("FIELD {}", i + 1),
                            "",
                            "Optional",
                            "text",
                            &[],
                        ));
                    }
                    fields.push(form_field("note", "NOTE", "", "Optional note", "text", &[]));
                    fields.push(form_field(
                        "expires",
                        "EXPIRES",
                        "No expiry",
                        "",
                        "options",
                        &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                    ));
                    open_form(
                        &ui,
                        crate::SheetKind::Share,
                        "Share 1 file",
                        "Anyone with the link can open it.",
                        "Create link",
                        false,
                        fields,
                    );
                }
                2 => {
                    // The body as it opens: nothing scrolled.
                    shoot_list(&ui, &out, "sheet-top.png");
                    dump("sheet-top");
                    if let Some(f) = top_of_content(&rects.borrow()) {
                        first_before.set(f.5);
                    }
                    if let Some(f) = at("SelectField") {
                        last_before.set(f.5);
                    }
                }
                3 => {
                    // Far past the end on purpose: the body has to stop at its last row.
                    ui.global::<State>().set_sheet_scroll(-5000.0);
                }
                4 => {
                    shoot_list(&ui, &out, "sheet-bottom.png");
                    dump("sheet-bottom");
                    if let Some(f) = at("SelectField") {
                        last_after.set(f.5);
                        last_bottom.set(f.5 + f.7);
                    }
                    if let Some(v) = at("SheetViewport") {
                        viewport_bottom.set(v.5 + v.7);
                    }
                }
                5 => {
                    // And far past the top: the content must not be dragged into blank.
                    ui.global::<State>().set_sheet_scroll(5000.0);
                }
                6 => {
                    shoot_list(&ui, &out, "sheet-top-clamped.png");
                    dump("sheet-top-clamped");
                    let mut bad: Vec<String> = Vec::new();
                    if last_bottom.get() > viewport_bottom.get() + 1.0 {
                        bad.push(format!(
                            "the last field ends at {:.0} in a viewport that ends at {:.0}",
                            last_bottom.get(),
                            viewport_bottom.get()
                        ));
                    }
                    if last_after.get() >= last_before.get() - 1.0 {
                        bad.push(format!(
                            "the content did not move up: the last field was at {:.0} and is at {:.0}",
                            last_before.get(),
                            last_after.get()
                        ));
                    }
                    let first_clamped = top_of_content(&rects.borrow())
                        .map(|f| f.5)
                        .unwrap_or(f32::NAN);
                    if first_clamped.is_nan() || first_before.get().is_nan() {
                        bad.push("the top of the content never reported, so the clamp is unmeasured".into());
                    } else if (first_clamped - first_before.get()).abs() > 1.0 {
                        bad.push(format!(
                            "asked to scroll past the top the content sat at {:.0}, not {:.0}: the offset is not clamped",
                            first_clamped,
                            first_before.get()
                        ));
                    }
                    let before = std::fs::read(out.join("sheet-bottom.png")).ok();
                    let after = std::fs::read(out.join("sheet-top-clamped.png")).ok();
                    if before.is_some() && before == after {
                        bad.push("the body did not move at all: the two frames are identical".into());
                    }
                    if bad.is_empty() {
                        eprintln!("sheet scroll probe: ok, the last field is inside the viewport, the content moved up and the offset is clamped");
                    } else {
                        for b in bad {
                            eprintln!("sheet scroll probe: {b}");
                        }
                        std::process::exit(1);
                    }
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(step.get() + 1);
        },
    );
}

#[cfg(probes)]
fn options_probe(ui: &AppWindow, dir: PathBuf, rects: Rects, flip: bool) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let open_list = |ui: &AppWindow| {
        let state = ui.global::<State>();
        state.set_select_key("expires".into());
        state.set_select_value("No expiry".into());
        state.set_select_options(ModelRc::new(VecModel::from(vec![
            "No expiry".into(),
            "1 hour".into(),
            "1 day".into(),
            "7 days".into(),
            "30 days".into(),
        ])));
        state.set_select_open(true);
    };
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Files);
                }
                1 => {
                    // Two shapes of the same sheet. The first puts the select at the top,
                    // where the list has room to drop. The second puts it last of four, so
                    // there is no room below and the list has to open upward: the branch
                    // that had never rendered until this probe existed.
                    let fields = if flip {
                        vec![
                            form_field("path", "FOLDER", "", "Team", "text", &[]),
                            form_field(
                                "password",
                                "PASSWORD",
                                "",
                                "Optional password",
                                "password",
                                &[],
                            ),
                            form_field("note", "NOTE", "", "Optional note", "text", &[]),
                            form_field(
                                "expires",
                                "EXPIRES",
                                "No expiry",
                                "",
                                "options",
                                &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                            ),
                        ]
                    } else {
                        vec![
                            form_field(
                                "expires",
                                "EXPIRES",
                                "No expiry",
                                "",
                                "options",
                                &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                            ),
                            form_field(
                                "password",
                                "PASSWORD",
                                "",
                                "Optional password",
                                "password",
                                &[],
                            ),
                        ]
                    };
                    open_form(
                        &ui,
                        crate::SheetKind::Share,
                        "Share 1 file",
                        "Anyone with the link can open it.",
                        "Create link",
                        false,
                        fields,
                    );
                }
                2 => {
                    // The sheet before its list opens: the numbers the growth has to be
                    // measured against, rather than subtracted from the open frame.
                    shoot_list(&ui, &dir, if flip { "sheet-closed-flip.png" } else { "sheet-closed.png" });
                    let rects_now = rects.borrow().clone();
                    let latest = |name: &str| {
                        rects_now
                            .iter()
                            .filter(|r| r.3 == name)
                            .max_by_key(|r| r.0)
                            .map(|r| format!("{},{},{},{}", r.4, r.5, r.6, r.7))
                            .unwrap_or_else(|| "never reported".into())
                    };
                    let numbers = format!(
                        "closed sheet\npanel: {}\ntitle: {}\nsentence: {}\nfield: {}\nbuttons: {}\n",
                        latest("SheetPanel"),
                        latest("SheetTitle"),
                        latest("SheetDescription"),
                        latest("SelectField"),
                        latest("SheetFooter"),
                    );
                    let _ = std::fs::write(
                        dir.join(if flip { "sheet-closed-flip.txt" } else { "sheet-closed.txt" }),
                        numbers,
                    );
                }
                3 => open_list(&ui),
                4 => {
                    // Ask every control where it is; the next step photographs and checks
                    // the same frame, so the numbers cannot describe a different moment
                    // from the picture.
                    let probe = ui.global::<crate::Probe>();
                    probe.set_tick(probe.get_tick() + 1);
                }
                5 => {
                    // The sheet grows to take the list, so a tall window always has room
                    // below the first field. In a short window there is not, and the rule
                    // left is that the list stays inside and off the buttons.
                    let tall = ui.window().size().height >= 560;
                    let want = if flip {
                        "above"
                    } else if tall {
                        "below"
                    } else {
                        "any"
                    };
                    let where_ = if flip { "last field" } else { "first field" };
                    shoot_list(&ui, &dir, if flip { "options-flip.png" } else { "options.png" });
                    let rects_now = rects.borrow().clone();
                    let latest = |name: &str| {
                        rects_now
                            .iter()
                            .filter(|r| r.3 == name)
                            .max_by_key(|r| r.0)
                            .map(|r| format!("{},{},{},{}", r.4, r.5, r.6, r.7))
                            .unwrap_or_else(|| "never reported".into())
                    };
                    let numbers = format!(
                        "case: {where_}\nsheet panel: {}\ntitle: {}\nsentence: {}\nfield: {}\nlist: {}\nbuttons: {}\n",
                        latest("SheetPanel"),
                        latest("SheetTitle"),
                        latest("SheetDescription"),
                        latest("SelectField"),
                        latest("SelectMenu"),
                        latest("SheetFooter"),
                    );
                    let _ = std::fs::write(
                        dir.join(if flip { "options-flip.txt" } else { "options.txt" }),
                        numbers,
                    );
                    if let Some(problem) = list_placement_problem(&rects_now, want) {
                        eprintln!("options probe ({where_}): {problem}");
                        std::process::exit(1);
                    }
                    eprintln!("options probe ({where_}): ok, list {want}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// Ask every control where it is, then take the picture; the check runs on a later tick so
/// it reads the laid-out truth rather than the previous frame's.
#[cfg(probes)]
fn shoot_list(ui: &AppWindow, dir: &std::path::Path, name: &str) {
    let probe = ui.global::<crate::Probe>();
    probe.set_tick(probe.get_tick() + 1);
    if let Ok(buffer) = ui.window().take_snapshot() {
        if let Some(image) =
            image::RgbaImage::from_raw(buffer.width(), buffer.height(), buffer.as_bytes().to_vec())
        {
            let _ = image.save(dir.join(name));
        }
    }
}

/// Presses Revoke on the first share, then checks two things a destructive button has to
/// get right: nothing is revoked before the confirmation, and the confirmation is the
/// thing that revokes.
#[cfg(probes)]
fn revoke_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let log = std::rc::Rc::new(std::cell::RefCell::new(String::from("revoke probe\n")));
    let log2 = log.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let revoked = |ui: &AppWindow| {
                ui.global::<State>()
                    .get_shares()
                    .row_data(0)
                    .map(|s| s.revoked)
                    .unwrap_or(false)
            };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>().invoke_navigate(crate::View::Shares);
                    step.set(1);
                }
                1..=3 => {
                    if state.get_shares().row_count() > 0 {
                        if revoked(&ui) {
                            // A prerequisite, named. This probe revokes a share, so it needs a
                            // live one; the documented fixture has three, all revoked, and the
                            // bare line it used to print read as a failure of the app.
                            // stderr, not stdout: the process exits on the next line, and a
                            // buffered line is lost when stdout is a pipe. That is how the
                            // first version of this said nothing at all.
                            eprintln!(
                                "FAIL the revoke probe needs a live share: the first row on the Shares page is already revoked, and this account has none live. Make one on the Shares page first; the server has no way to remove a share row, so a share this probe made would stay behind as another revoked row."
                            );
                            std::process::exit(1);
                        }
                        ui.global::<Logic>().invoke_revoke_share(0);
                        step.set(4);
                    } else {
                        step.set(n + 1);
                    }
                }
                4 => {
                    let sheet = state.get_sheet();
                    let asking = sheet == crate::SheetKind::Confirm;
                    log2.borrow_mut().push_str(&format!(
                        "after pressing Revoke: sheet={:?}, title={:?}, revoked={}\n",
                        sheet,
                        state.get_sheet_title(),
                        revoked(&ui)
                    ));
                    shoot_list(&ui, &dir, "revoke-confirm.png");
                    if !asking {
                        let _ = std::fs::write(dir.join("revoke.txt"), log2.borrow().clone());
                        eprintln!("revoke probe: pressing Revoke did not ask first");
                        std::process::exit(1);
                    }
                    if revoked(&ui) {
                        let _ = std::fs::write(dir.join("revoke.txt"), log2.borrow().clone());
                        eprintln!("revoke probe: the share was revoked before it was confirmed");
                        std::process::exit(1);
                    }
                    ui.global::<Logic>().invoke_sheet_submit();
                    step.set(5);
                }
                5..=8 => {
                    if revoked(&ui) {
                        log2.borrow_mut()
                            .push_str("after confirming: revoked=true\n");
                        let _ = std::fs::write(dir.join("revoke.txt"), log2.borrow().clone());
                        eprintln!("revoke probe: ok, nothing happened until it was confirmed");
                        stopper.stop();
                        slint::quit_event_loop().ok();
                    } else {
                        step.set(n + 1);
                    }
                }
                _ => {
                    let _ = std::fs::write(dir.join("revoke.txt"), log2.borrow().clone());
                    eprintln!("revoke probe: confirming did not revoke the link");
                    std::process::exit(1);
                }
            }
        },
    );
}

/// Copies the first share's link the way its row button does, then reads the clipboard
/// back. The API hands back a path, so what lands on the clipboard is the thing to check:
/// "/s/abc" pastes into a message as nothing a person can open.
#[cfg(probes)]
/// `--error-probe DIR`: the load error, and whether Retry actually asks again.
///
/// Run against a live server with a valid session: the probe opens a folder that cannot
/// exist, so the load fails the way a real one does. The page has to say so, and pressing
/// Retry has to start another attempt - which is only worth asserting if something is seen
/// to change, so the probe watches for the loading flag or for the error clearing between
/// the press and the next failure.
#[cfg(probes)]
fn error_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    // The closure outlives this call, so it holds its own handle on the client.
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let saw_attempt = std::cell::Cell::new(false);
    let opened = std::cell::Cell::new(false);
    let before = std::cell::Cell::new(0u64);
    let folder_name = format!("no-such-folder-{}", std::process::id());
    let made_folder: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let first_error = std::cell::RefCell::new(String::new());
    let lines: Vec<String> = Vec::new();
    let lines = std::rc::Rc::new(std::cell::RefCell::new(lines));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let shot_dir = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(300),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    // A dead port puts the client on the sign-in page, not on a failed
                    // load: the session check fails first. A missing folder reached through
                    // `open_folder` only raises a toast, because that path refreshes the
                    // list rather than loading the view. The page's own error is a view
                    // load, so the probe points the view at a folder that cannot exist and
                    // then loads the view again.
                    if !opened.get() {
                        opened.set(true);
                        ui.global::<Logic>()
                            .invoke_open_folder(format!("/{folder_name}").into());
                    }
                    step.set(3);
                }
                3 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Trash);
                    step.set(4);
                }
                4 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Files);
                    step.set(5);
                }
                5 => {
                    let err = state.get_load_error().to_string();
                    if !err.is_empty() {
                        *first_error.borrow_mut() = err.clone();
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("load-error.png"));
                            }
                        }
                        lines.borrow_mut().push(format!(
                            "ok the page says the load failed: {:?}",
                            err
                        ));
                        // A count beside "that folder is not there" reads as that folder's,
                        // and 0 files is what an empty folder says. The footer has to say it
                        // does not know rather than show a number.
                        let summary = state.get_storage_summary().to_string();
                        lines.borrow_mut().push(format!(
                            "{} the footer does not put a count beside the error: {} ({:?})",
                            if summary.is_empty() { "ok" } else { "FAIL" },
                            summary.is_empty(),
                            summary
                        ));
                        // Before the retry: the rail has to be a way out of this screen.
                        // With the toolbar and the header's actions gone, Files in the rail
                        // is the only other thing to press, and a folder that is really
                        // deleted would make a retry fail forever.
                        ui.global::<Logic>().invoke_files_root();
                        step.set(10);
                        ticks.set(0);
                    } else if ticks.get() > 40 {
                        lines.borrow_mut().push(format!(
                            "FAIL no load error appeared against a server that is not there ({} ticks)",
                            ticks.get()
                        ));
                        step.set(9);
                    }
                    ticks.set(ticks.get() + 1);
                }
                10 => {
                    ticks.set(ticks.get() + 1);
                    let err = state.get_load_error().to_string();
                    let path = state.get_path().to_string();
                    if (err.is_empty() && path == "/") || ticks.get() > 20 {
                        lines.borrow_mut().push(format!(
                            "{} Files in the rail leaves the failed folder for the root: error {:?}, path {:?}",
                            if err.is_empty() && path == "/" { "ok" } else { "FAIL" },
                            err,
                            path
                        ));
                        // Back to the failed folder, so the retry steps below still test
                        // what they were written for.
                        ui.global::<Logic>()
                            .invoke_open_folder(format!("/{folder_name}").into());
                        step.set(11);
                        ticks.set(0);
                    }
                }
                11 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Trash);
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Files);
                    ticks.set(0);
                    step.set(12);
                }
                12 => {
                    ticks.set(ticks.get() + 1);
                    if !state.get_load_error().to_string().is_empty() || ticks.get() > 20 {
                        before.set(LOAD_VIEW_CALLS.load(std::sync::atomic::Ordering::Relaxed));
                        ui.global::<Logic>().invoke_refresh();
                        step.set(1);
                    }
                }
                1 => {
                    // A 404 comes back faster than this timer, so the loading flag can rise
                    // and fall between two ticks. The loader's own count is the fact: it was
                    // recorded before the press and is read again here.
                    if LOAD_VIEW_CALLS.load(std::sync::atomic::Ordering::Relaxed) > before.get() {
                        saw_attempt.set(true);
                    }
                    ticks.set(ticks.get() + 1);
                    if ticks.get() > 25 {
                        step.set(2);
                    }
                }
                2 => {
                    let err = state.get_load_error().to_string();
                    lines.borrow_mut().push(format!(
                        "{} pressing Retry asked the page to load again: the loader ran again {}, and the page is still in the error state {}",
                        if saw_attempt.get() && !err.is_empty() { "ok" } else { "FAIL" },
                        saw_attempt.get(),
                        !err.is_empty()
                    ));
                    // Now make the folder exist, so the next Retry has something to find:
                    // the page coming back is what "the retry reloaded the page" looks like.
                    let api = ctx.api.clone();
                    let made = api.new_folder("/", &folder_name);
                    *made_folder.lock().expect("state") = made.clone().unwrap_or_default();
                    lines.borrow_mut().push(format!(
                        "{} the folder the page was missing now exists: {}",
                        if made.is_ok() { "ok" } else { "FAIL" },
                        match &made {
                            Ok(id) => format!("created {id}"),
                            Err(err) => format!("could not create it: {}", err.message),
                        }
                    ));
                    step.set(6);
                }
                6 => {
                    before.set(LOAD_VIEW_CALLS.load(std::sync::atomic::Ordering::Relaxed));
                    ui.global::<Logic>().invoke_refresh();
                    step.set(7);
                    ticks.set(0);
                }
                7 => {
                    let err = state.get_load_error().to_string();
                    let rows = state.get_rows().row_count();
                    ticks.set(ticks.get() + 1);
                    if err.is_empty() || ticks.get() > 20 {
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("recovered.png"));
                            }
                        }
                        // The folder is empty by design, so the row count is 0 and the
                        // page shows its empty state: what matters is that the error is
                        // gone and the page drew.
                        lines.borrow_mut().push(format!(
                            "{} pressing Retry on a page that can load now left the error state {} ({} row(s), an empty folder)",
                            if err.is_empty() { "ok" } else { "FAIL" },
                            err.is_empty(),
                            rows
                        ));
                        let summary = state.get_storage_summary().to_string();
                        lines.borrow_mut().push(format!(
                            "{} the footer's count comes back with the page: {} ({:?})",
                            if !summary.is_empty() { "ok" } else { "FAIL" },
                            !summary.is_empty(),
                            summary
                        ));
                        step.set(9);
                    }
                }
                _ => {
                    // Delete exactly the folder this probe made, by its id.
                    let made = made_folder.lock().expect("state").clone();
                    if !made.is_empty() {
                        let gone = ctx.api.trash_folder(&made).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the folder the probe made is gone from the listing: {}",
                            if gone { "ok" } else { "FAIL" },
                            gone
                        ));
                    }
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("error-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("error probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--gone-probe DIR`: a file whose stored bytes are gone.
///
/// The server answers 410 with its own sentence for this - "The stored bytes for this file
/// are missing" - and the point of the row is that the client shows that sentence rather than
/// "the server refused that". The probe uploads its own file, removes the blob from the data
/// directory named by `KFILES_DATA_DIR` (the same variable the server is started with), then
/// presses the row's Download from inside the process, because a synthetic click on a row is
/// not something a headless run can land.
#[cfg(probes)]
fn gone_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let name = format!("gone-probe-{}.txt", std::process::id());
    let made: Arc<Mutex<(String, String)>> = Arc::new(Mutex::new((String::new(), String::new())));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let shot_dir = dir.clone();
    let name2 = name.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    // A file of our own, so the probe can only ever remove its own bytes.
                    let path = std::env::temp_dir().join(&name2);
                    let bytes = format!("gone probe {} bytes\n", name2);
                    let _ = std::fs::write(&path, bytes.as_bytes());
                    let mut progress = |_f: f64| {};
                    match ctx.api.upload_file(&path, "/", &mut progress) {
                        Ok(report) => {
                            let sha = {
                                use sha2::Digest;
                                let mut h = sha2::Sha256::new();
                                h.update(bytes.as_bytes());
                                format!("{:x}", h.finalize())
                            };
                            *made.lock().expect("state") = (report.id.clone(), sha);
                            lines.borrow_mut().push(format!(
                                "ok the probe's own file is on the server: {} ({} bytes)",
                                report.id, bytes.len()
                            ));
                            ui.global::<Logic>().invoke_refresh();
                            step.set(1);
                            ticks.set(0);
                        }
                        Err(err) => {
                            lines.borrow_mut().push(format!(
                                "FAIL could not upload the probe's file: {}",
                                err.message
                            ));
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    if state.get_rows().row_count() > 0 || ticks.get() > 20 {
                        let (id, sha) = made.lock().expect("state").clone();
                        let root = std::env::var("KFILES_DATA_DIR").unwrap_or_default();
                        if root.is_empty() {
                            lines.borrow_mut().push(
                                "FAIL KFILES_DATA_DIR is not set, so the probe cannot reach the bytes"
                                    .to_string(),
                            );
                            step.set(9);
                            return;
                        }
                        let blob = std::path::Path::new(&root)
                            .join("files")
                            .join(&sha[0..2])
                            .join(&sha[2..4])
                            .join(&sha);
                        let gone = std::fs::remove_file(&blob).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} the file's stored bytes were removed from the data directory: {}",
                            if gone { "ok" } else { "FAIL" },
                            blob.display()
                        ));
                        let _ = id;
                        step.set(2);
                        ticks.set(0);
                    }
                }
                2 => {
                    // The row for the probe's file, by id.
                    let (id, _) = made.lock().expect("state").clone();
                    let rows = state.get_rows();
                    let mut index = None;
                    for i in 0..rows.row_count() {
                        if let Some(row) = rows.row_data(i) {
                            if row.id == id.as_str() {
                                index = Some(i);
                            }
                        }
                    }
                    match index {
                        Some(i) => {
                            ui.global::<Logic>().invoke_download_row(i as i32);
                            step.set(3);
                            ticks.set(0);
                        }
                        None => {
                            lines.borrow_mut().push(
                                "FAIL the probe's file is not in the list, so nothing could be pressed"
                                    .to_string(),
                            );
                            step.set(9);
                        }
                    }
                }
                3 => {
                    ticks.set(ticks.get() + 1);
                    let said = state.get_toast_text().to_string();
                    let shown = state.get_toast_visible();
                    if (shown && said.contains("stored bytes")) || ticks.get() > 15 {
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("gone.png"));
                            }
                        }
                        lines.borrow_mut().push(format!(
                            "{} pressing Download on a file whose bytes are gone says the server's own sentence: {} ({:?})",
                            if said.contains("stored bytes") { "ok" } else { "FAIL" },
                            said.contains("stored bytes"),
                            said
                        ));
                        step.set(4);
                    }
                }
                4 => {
                    // Clean up the row this probe made, by its id.
                    let (id, _) = made.lock().expect("state").clone();
                    if !id.is_empty() {
                        let trashed = ctx.api.trash_file(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the probe's file is out of the listing: {}",
                            if trashed { "ok" } else { "FAIL" },
                            trashed
                        ));
                    }
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("gone-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("gone probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--open-probe DIR`: Preview on a PDF or a video hands the file to the desktop's own
/// application, because this client has no renderer for either - the decision is recorded
/// in docs/ACCEPTANCE-DESKTOP.md. The probe uploads a PDF of its own, presses Preview on
/// that row through the same callback the row presses, and reads back what the opener was
/// given: the bytes have to be the bytes it uploaded. KF_OPEN_RECORD makes the client write
/// the path down instead of starting a program, so the check is about what the client handed
/// over rather than about xdg-open.
#[cfg(probes)]
fn open_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let name = format!("open-probe-{}.pdf", std::process::id());
    let made: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let shot_dir = dir.clone();
    let record_dir = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    std::env::set_var("KF_OPEN_RECORD", &record_dir);
                    let path = std::env::temp_dir().join(&name);
                    let bytes = b"%PDF-1.4\nopen probe\n".to_vec();
                    let _ = std::fs::write(&path, &bytes);
                    let mut progress = |_f: f64| {};
                    match ctx.api.upload_file(&path, "/", &mut progress) {
                        Ok(report) => {
                            *made.lock().expect("state") = report.id.clone();
                            lines.borrow_mut().push(format!(
                                "ok the probe's own PDF is on the server: {} ({} bytes)",
                                report.id,
                                bytes.len()
                            ));
                            ui.global::<Logic>().invoke_refresh();
                            step.set(1);
                            ticks.set(0);
                        }
                        Err(err) => {
                            lines.borrow_mut().push(format!(
                                "FAIL could not upload the probe's PDF: {}",
                                err.message
                            ));
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let id = made.lock().expect("state").clone();
                    let rows = state.get_rows();
                    let mut index = None;
                    for i in 0..rows.row_count() {
                        if let Some(row) = rows.row_data(i) {
                            if row.id == id.as_str() {
                                index = Some(i);
                            }
                        }
                    }
                    match index {
                        Some(i) => {
                            ui.global::<Logic>().invoke_open_preview(i as i32);
                            step.set(2);
                            ticks.set(0);
                        }
                        None if ticks.get() < 20 => {}
                        None => {
                            lines.borrow_mut().push(
                                "FAIL the probe's PDF is not in the list, so nothing could be pressed"
                                    .to_string(),
                            );
                            step.set(9);
                        }
                    }
                }
                2 => {
                    ticks.set(ticks.get() + 1);
                    let opened = record_dir.join("opened.bin");
                    if opened.exists() || ticks.get() > 15 {
                        let given = std::fs::read(&opened).unwrap_or_default();
                        let same = given == b"%PDF-1.4\nopen probe\n";
                        lines.borrow_mut().push(format!(
                            "{} Preview on a PDF hands the desktop the bytes it downloaded: {} ({} bytes)",
                            if same { "ok" } else { "FAIL" },
                            same,
                            given.len()
                        ));
                        let said = state.get_preview_text().to_string();
                        let told = said.starts_with("Opened in your default app");
                        lines.borrow_mut().push(format!(
                            "{} the sheet says what happened: {} ({:?})",
                            if told { "ok" } else { "FAIL" },
                            told,
                            said
                        ));
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("open-sheet.png"));
                            }
                        }
                        step.set(3);
                    }
                }
                3 => {
                    let id = made.lock().expect("state").clone();
                    if !id.is_empty() {
                        let trashed = ctx.api.trash_file(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the probe's PDF is out of the listing: {}",
                            if trashed { "ok" } else { "FAIL" },
                            trashed
                        ));
                    }
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("open-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("open probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--preview-gone-probe DIR`: a file deleted while its preview sheet is open, and what the
/// sheet's own Download does when it is pressed after that. The row's Download on a file whose
/// bytes are gone is proved by `--gone-probe`; this is the other surface - a sheet that was
/// opened before the file went, whose Download button still looks like it will save something.
/// It has to say what the server said and write nothing.
#[cfg(probes)]
fn preview_gone_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let name = format!("preview-gone-{}.txt", std::process::id());
    let made: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let shot_dir = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    let path = std::env::temp_dir().join(&name);
                    let _ = std::fs::write(&path, b"this file is about to go\n");
                    let mut progress = |_f: f64| {};
                    match ctx.api.upload_file(&path, "/", &mut progress) {
                        Ok(report) => {
                            *made.lock().expect("state") = report.id.clone();
                            lines.borrow_mut().push(format!(
                                "ok the probe's own file is on the server: {}",
                                report.id
                            ));
                            ui.global::<Logic>().invoke_refresh();
                            step.set(1);
                            ticks.set(0);
                        }
                        Err(err) => {
                            lines.borrow_mut().push(format!(
                                "FAIL could not upload the probe's file: {}",
                                err.message
                            ));
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let id = made.lock().expect("state").clone();
                    let rows = state.get_rows();
                    let mut index = None;
                    for i in 0..rows.row_count() {
                        if let Some(row) = rows.row_data(i) {
                            if row.id == id.as_str() {
                                index = Some(i);
                            }
                        }
                    }
                    match index {
                        Some(i) => {
                            ui.global::<Logic>().invoke_open_preview(i as i32);
                            step.set(2);
                            ticks.set(0);
                        }
                        None if ticks.get() < 20 => {}
                        None => {
                            lines.borrow_mut().push(
                                "FAIL the probe's file is not in the list, so no sheet opened"
                                    .to_string(),
                            );
                            step.set(9);
                        }
                    }
                }
                2 => {
                    ticks.set(ticks.get() + 1);
                    let open = state.get_sheet() == crate::SheetKind::Preview;
                    if open || ticks.get() > 20 {
                        lines.borrow_mut().push(format!(
                            "{} the preview sheet is open on it: {}",
                            if open { "ok" } else { "FAIL" },
                            open
                        ));
                        // Deleted the way a person would delete it: from the file list, in
                        // another window, while this one still holds the sheet.
                        let id = made.lock().expect("state").clone();
                        let gone = ctx.api.trash_file(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} the file is deleted while the sheet is open: {}",
                            if gone { "ok" } else { "FAIL" },
                            gone
                        ));
                        ui.global::<Logic>().invoke_sheet_submit();
                        step.set(3);
                        ticks.set(0);
                    }
                }
                3 => {
                    ticks.set(ticks.get() + 1);
                    let said = state.get_toast_text().to_string();
                    let shown = state.get_toast_visible();
                    let closed = state.get_sheet() == crate::SheetKind::None;
                    if (shown && !said.is_empty()) || ticks.get() > 25 {
                        lines.borrow_mut().push(format!(
                            "{} pressing the sheet's Download says what happened: {} ({:?})",
                            if shown && !said.is_empty() {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            shown && !said.is_empty(),
                            said
                        ));
                        lines.borrow_mut().push(format!(
                            "{} the sheet closes rather than pretending it saved: {}",
                            if closed { "ok" } else { "FAIL" },
                            closed
                        ));
                        let home = std::env::var("HOME").unwrap_or_default();
                        let landed = std::path::Path::new(&home).join("Downloads").join(&name);
                        lines.borrow_mut().push(format!(
                            "{} nothing was written to Downloads: {}",
                            if landed.exists() { "FAIL" } else { "ok" },
                            !landed.exists()
                        ));
                        // The list has just been told the file is gone, so the row that
                        // opened the sheet must not still be sitting there offering it.
                        let gone_id = made.lock().expect("state").clone();
                        let shown_rows = state.get_rows();
                        let mut still_shown = false;
                        for i in 0..shown_rows.row_count() {
                            if let Some(row) = shown_rows.row_data(i) {
                                if row.id == gone_id.as_str() {
                                    still_shown = true;
                                }
                            }
                        }
                        lines.borrow_mut().push(format!(
                            "{} the row that opened the sheet is gone from the list: {}",
                            if still_shown { "FAIL" } else { "ok" },
                            !still_shown
                        ));
                        let still_kept = ctx
                            .rows
                            .lock()
                            .expect("state")
                            .iter()
                            .any(|row| row.id.as_str() == gone_id.as_str());
                        lines.borrow_mut().push(format!(
                            "{} and it is gone from the list the app keeps: {}",
                            if still_kept { "FAIL" } else { "ok" },
                            !still_kept
                        ));
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("preview-gone.png"));
                            }
                        }
                        step.set(9);
                    }
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("preview-gone.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("preview gone probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--name-probe DIR`: a file name that is not ASCII, through the whole path a person takes -
/// the server stores it, the list shows it, and the row's Download writes it to disk. The
/// question is not whether the list can draw an emoji; it is what the file is called in
/// Downloads when it lands, so the probe reads the directory rather than the row.
#[cfg(probes)]
fn name_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    // An emoji with a skin-tone modifier and a zero-width joiner, a combining acute, and
    // spaces - the three ways a name stops being a byte string and starts being text.
    let name = "café 👩🏽‍💻 e\u{0301}cole 2026.txt".to_string();
    let made: Arc<Mutex<(String, String)>> = Arc::new(Mutex::new((String::new(), String::new())));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    let path = std::env::temp_dir().join(&name);
                    let bytes = b"a name is data\n".to_vec();
                    let _ = std::fs::write(&path, &bytes);
                    let mut progress = |_f: f64| {};
                    match ctx.api.upload_file(&path, "/", &mut progress) {
                        Ok(report) => {
                            *made.lock().expect("state") = (report.id.clone(), name.clone());
                            lines.borrow_mut().push(format!(
                                "ok the upload was accepted for {:?} ({})",
                                name, report.id
                            ));
                            ui.global::<Logic>().invoke_refresh();
                            step.set(1);
                            ticks.set(0);
                        }
                        Err(err) => {
                            lines.borrow_mut().push(format!(
                                "FAIL the upload was refused: {}",
                                err.message
                            ));
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let (id, _) = made.lock().expect("state").clone();
                    let rows = state.get_rows();
                    let mut index = None;
                    for i in 0..rows.row_count() {
                        if let Some(row) = rows.row_data(i) {
                            if row.id == id.as_str() {
                                index = Some((i, row.name.to_string()));
                            }
                        }
                    }
                    match index {
                        Some((i, shown)) => {
                            lines.borrow_mut().push(format!(
                                "{} the list shows it: {:?}",
                                if shown == name { "ok" } else { "FAIL" },
                                shown
                            ));
                            ui.global::<Logic>().invoke_download_row(i as i32);
                            step.set(2);
                            ticks.set(0);
                        }
                        None if ticks.get() < 20 => {}
                        None => {
                            lines.borrow_mut().push(
                                "FAIL the file is not in the list, so nothing could be pressed"
                                    .to_string(),
                            );
                            step.set(9);
                        }
                    }
                }
                2 => {
                    ticks.set(ticks.get() + 1);
                    let home = std::env::var("HOME").unwrap_or_default();
                    let downloads = std::path::Path::new(&home).join("Downloads");
                    let landed: Vec<std::ffi::OsString> = std::fs::read_dir(&downloads)
                        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.file_name()).collect())
                        .unwrap_or_default();
                    let found = landed.iter().find(|n| n.to_string_lossy() == name);
                    if found.is_some() || ticks.get() > 25 {
                        match found {
                            Some(n) => {
                                let path = downloads.join(n);
                                let bytes = std::fs::read(&path).unwrap_or_default();
                                lines.borrow_mut().push(format!(
                                    "{} it lands in Downloads under the same name, bytes intact: {} ({} bytes)",
                                    if bytes == b"a name is data\n" { "ok" } else { "FAIL" },
                                    path.display(),
                                    bytes.len()
                                ));
                            }
                            None => lines.borrow_mut().push(format!(
                                "FAIL nothing with that name landed in Downloads; the directory holds {:?}",
                                landed
                                    .iter()
                                    .map(|n| n.to_string_lossy().to_string())
                                    .collect::<Vec<_>>()
                            )),
                        }
                        step.set(3);
                    }
                }
                3 => {
                    let (id, _) = made.lock().expect("state").clone();
                    if !id.is_empty() {
                        let trashed = ctx.api.trash_file(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the probe's file is out of the listing: {}",
                            if trashed { "ok" } else { "FAIL" },
                            trashed
                        ));
                    }
                    let home = std::env::var("HOME").unwrap_or_default();
                    let _ = std::fs::remove_file(std::path::Path::new(&home).join("Downloads").join(&name));
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("name-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("name probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--motion-probe DIR`: the Motion switch, and the property every animation in the window
/// asks. `theme.slint`'s `fast()` and `normal()` return 0 ms when `Theme.reduce-motion` is on,
/// so the switch only means anything if it sets that property - a saved setting that moves a
/// segmented control and no frames is the kind of label that lies. The probe presses the same
/// callback the control presses, reads the property while it is set, and sets it back.
#[cfg(probes)]
fn motion_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let before = std::cell::Cell::new(false);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let shot_dir = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let theme = ui.global::<crate::Theme>();
            match step.get() {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Settings);
                    before.set(theme.get_reduce_motion());
                    lines.borrow_mut().push(format!(
                        "the window starts with reduce-motion {} (saved setting {:?})",
                        before.get(),
                        state.get_motion()
                    ));
                    ui.global::<Logic>().invoke_set_motion("reduce".into());
                    step.set(1);
                    ticks.set(0);
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let on = theme.get_reduce_motion();
                    let said = state.get_motion().to_string();
                    if on || ticks.get() > 25 {
                        lines.borrow_mut().push(format!(
                            "{} the switch reaches the window: the setting reads {:?}",
                            if said == "reduce" { "ok" } else { "FAIL" },
                            said
                        ));
                        lines.borrow_mut().push(format!(
                            "{} Theme.reduce-motion follows the switch, which is what fast() and normal() read: {}",
                            if on { "ok" } else { "FAIL" },
                            on
                        ));
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("motion-reduce.png"));
                            }
                        }
                        ui.global::<Logic>().invoke_set_motion("auto".into());
                        step.set(2);
                        ticks.set(0);
                    }
                }
                2 => {
                    ticks.set(ticks.get() + 1);
                    let off = !theme.get_reduce_motion();
                    if off || ticks.get() > 25 {
                        lines.borrow_mut().push(format!(
                            "{} turning it back to auto clears the property again: {}",
                            if off { "ok" } else { "FAIL" },
                            !theme.get_reduce_motion()
                        ));
                        step.set(9);
                    }
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("motion-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("motion probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--pagination-probe DIR`: a folder with more files than one page of the listing, and the
/// sentence that says so. Both clients ask for 2000 rows and the server reports the folder's
/// real totals; a client that shows the page and not the totals makes two thousand rows look
/// like a whole folder, which is how a file gets lost. The probe seeds its own folder (2001 files),
/// opens it through the app's own callback, and reads the row count and the notice - then
/// trashes the folder by the id the server returned.
#[cfg(probes)]
fn pagination_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let seeded: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let name = format!("many-{}", std::process::id());
    let made: Arc<Mutex<(String, String)>> = Arc::new(Mutex::new((String::new(), String::new())));
    let shot_dir = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    match ctx.api.new_folder("/", &name) {
                        Ok(id) => {
                            *made.lock().expect("state") = (id, format!("/{name}"));
                            lines.borrow_mut().push(format!(
                                "ok the probe's folder is on the server: {}",
                                name
                            ));
                            // 2001 files. The page cap is 2000 in both clients - the web asks
                            // for the same limit - so the folder has to be one bigger than that
                            // for the notice to have two different numbers in it.
                            let api = ctx.api.clone();
                            let remote = format!("/{name}");
                            let seeded2 = seeded.clone();
                            spawn(
                                &ui,
                                move || {
                                    let path = std::env::temp_dir().join("kfiles-pagination-probe.txt");
                                    let _ = std::fs::write(&path, b"page cap probe\n");
                                    let mut failed = 0usize;
                                    for n in 0..2001 {
                                        let named = std::env::temp_dir().join(format!(
                                            "kfiles-pagination-{n}.txt"
                                        ));
                                        let _ = std::fs::copy(&path, &named);
                                        let mut progress = |_f: f64| {};
                                        if api.upload_file(&named, &remote, &mut progress).is_err() {
                                            failed += 1;
                                        }
                                        let _ = std::fs::remove_file(&named);
                                    }
                                    failed
                                },
                                move |_ui, failed| {
                                    *seeded2.lock().expect("state") = failed == 0;
                                },
                            );
                            step.set(1);
                            ticks.set(0);
                        }
                        Err(err) => {
                            lines.borrow_mut().push(format!(
                                "FAIL could not make the probe's folder: {}",
                                err.message
                            ));
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    if *seeded.lock().expect("state") {
                        let path = made.lock().expect("state").1.clone();
                        ui.global::<Logic>().invoke_open_folder(path.into());
                        step.set(2);
                        ticks.set(0);
                    } else if ticks.get() > 260 {
                        lines.borrow_mut().push(
                            "FAIL the probe's 2001 files did not finish uploading".to_string(),
                        );
                        step.set(9);
                    }
                }
                2 => {
                    ticks.set(ticks.get() + 1);
                    let rows = state.get_rows().row_count();
                    let notice = state.get_cap_notice().to_string();
                    if rows >= 2000 || ticks.get() > 60 {
                        lines.borrow_mut().push(format!(
                            "{} the page holds one page of rows and no more: {} rows",
                            if rows == 2000 { "ok" } else { "FAIL" },
                            rows
                        ));
                        let expected =
                            "Showing the first 2000 of 2001 items. Move some into folders to see the rest.";
                        lines.borrow_mut().push(format!(
                            "{} the page says how many there are: {} ({:?})",
                            if notice == expected { "ok" } else { "FAIL" },
                            notice == expected,
                            notice
                        ));
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("pagination.png"));
                            }
                        }
                        step.set(3);
                    }
                }
                3 => {
                    let (id, _) = made.lock().expect("state").clone();
                    if !id.is_empty() {
                        let trashed = ctx.api.trash_folder(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the probe's folder is out of the listing: {}",
                            if trashed { "ok" } else { "FAIL" },
                            trashed
                        ));
                    }
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("pagination-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("pagination probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--login-refused-probe DIR`: the sign-in the server refuses. The window has to say what
/// the server said, stay on the sign-in page, and write no session file - a refused password
/// that quietly leaves a session behind is the failure this exists for. Run it with a HOME
/// that has no session in it; the probe signs in with a password that is not the server's.
#[cfg(probes)]
fn login_refused_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let shot_dir = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    let on_login = state.get_view() == crate::View::Login;
                    lines.borrow_mut().push(format!(
                        "{} the window starts on the sign-in page with no session: {}",
                        if on_login { "ok" } else { "FAIL" },
                        on_login
                    ));
                    state.set_username("owner".into());
                    state.set_password("not-the-password".into());
                    ui.global::<Logic>().invoke_sign_in();
                    step.set(1);
                    ticks.set(0);
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let said = state.get_error().to_string();
                    let busy = state.get_busy();
                    if (!said.is_empty() && !busy) || ticks.get() > 30 {
                        lines.borrow_mut().push(format!(
                            "{} the server's refusal is on the page: {} ({:?})",
                            if !said.is_empty() { "ok" } else { "FAIL" },
                            !said.is_empty(),
                            said
                        ));
                        let still = state.get_view() == crate::View::Login;
                        lines.borrow_mut().push(format!(
                            "{} a refused password leaves the window on the sign-in page: {}",
                            if still { "ok" } else { "FAIL" },
                            still
                        ));
                        let written =
                            std::path::Path::new(&std::env::var("HOME").unwrap_or_default())
                                .join(".config/kfiles/session.json")
                                .exists();
                        lines.borrow_mut().push(format!(
                            "{} a refused password writes no session file: {}",
                            if written { "FAIL" } else { "ok" },
                            !written
                        ));
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("login-refused.png"));
                            }
                        }
                        step.set(2);
                    }
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("login-refused.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("login refused probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--expired-probe DIR`: a share that is already past its expiry, and the row that says so.
///
/// The client's own words for a share whose time is up are the row's `expires` text, which
/// is the same string the badge draws, so the probe checks the string and photographs the
/// page it is drawn on.
#[cfg(probes)]
fn expired_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let made: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let shot_dir = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            match step.get() {
                0 => {
                    // A file of the fixture's, by the id the row carries.
                    let rows = state.get_rows();
                    let file = (0..rows.row_count()).find_map(|i| {
                        rows.row_data(i).filter(|r| !r.is_folder).map(|r| r.id.to_string())
                    });
                    match file {
                        Some(id) => match ctx.api.create_expired_share(&id) {
                            Ok(share) => {
                                *made.lock().expect("state") = share.id.clone();
                                lines.borrow_mut().push(format!(
                                    "ok the server took a share that is already expired: {} (expires_at {:?})",
                                    share.id, share.expires_at
                                ));
                                ui.global::<Logic>()
                                    .invoke_navigate(crate::View::Shares);
                                step.set(1);
                                ticks.set(0);
                            }
                            Err(err) => {
                                lines.borrow_mut().push(format!(
                                    "FAIL the server would not take an expired share: {}",
                                    err.message
                                ));
                                step.set(9);
                            }
                        },
                        None => {
                            ticks.set(ticks.get() + 1);
                            if ticks.get() > 20 {
                                lines.borrow_mut().push(
                                    "FAIL no file to share, so no expired link could be made"
                                        .to_string(),
                                );
                                step.set(9);
                            }
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let id = made.lock().expect("state").clone();
                    let shares = state.get_shares();
                    let ours = (0..shares.row_count())
                        .filter_map(|i| shares.row_data(i))
                        .find(|row| row.id == id.as_str());
                    match ours {
                        Some(row) => {
                            let said = row.expires.to_string();
                            if let Ok(buffer) = ui.window().take_snapshot() {
                                if let Some(image) = image::RgbaImage::from_raw(
                                    buffer.width(),
                                    buffer.height(),
                                    buffer.as_bytes().to_vec(),
                                ) {
                                    let _ = image.save(shot_dir.join("expired.png"));
                                }
                            }
                            lines.borrow_mut().push(format!(
                                "{} the row for a share past its expiry says {:?}",
                                if said == "expired" { "ok" } else { "FAIL" },
                                said
                            ));
                            step.set(2);
                        }
                        None => {
                            if ticks.get() > 20 {
                                lines.borrow_mut().push(
                                    "FAIL the expired share never appeared in the list".to_string(),
                                );
                                step.set(2);
                            }
                        }
                    }
                }
                2 => {
                    let id = made.lock().expect("state").clone();
                    if !id.is_empty() {
                        let gone = ctx.api.revoke_share(&id).is_ok();
                        lines.borrow_mut().push(format!(
                            "{} cleanup: the share the probe made is revoked: {}",
                            if gone { "ok" } else { "FAIL" },
                            gone
                        ));
                    }
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("expired-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("expired probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

/// `--design-probe DIR`: the other design, and the accent the window really draws.
///
/// The expected value comes from the design payload the server sends - the same payload the
/// web client draws from - not from a constant in this client. The check is between what the
/// window says its accent is and what the server said that design's accent is, so a
/// screenshot that merely looks different would not pass it.
#[cfg(probes)]
fn design_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let ticks = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let plan: Arc<Mutex<(String, String, String)>> =
        Arc::new(Mutex::new((String::new(), String::new(), String::new())));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let shot_dir = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let theme = ui.global::<crate::Theme>();
            match step.get() {
                0 => {
                    // The design list, and which one we are on now.
                    let payload = ctx.designs.lock().expect("state").clone();
                    let map = payload
                        .get("designs")
                        .and_then(|v| v.as_object())
                        .or_else(|| payload.as_object())
                        .cloned()
                        .unwrap_or_default();
                    let current = theme.get_design_id().to_string();
                    let other = map
                        .keys()
                        .find(|id| id.as_str() != current.as_str())
                        .cloned();
                    match other {
                        Some(id) => {
                            let expected = map
                                .get(&id)
                                .and_then(|d| d.get("colors"))
                                .and_then(|c| c.get("light"))
                                .and_then(|l| l.get("accent"))
                                .and_then(|a| a.as_str())
                                .unwrap_or_default()
                                .to_string();
                            lines.borrow_mut().push(format!(
                                "ok there is a second design to switch to: {:?} while the window is on {:?}, and the server says its light accent is {:?}",
                                id, current, expected
                            ));
                            *plan.lock().expect("state") = (current, id.clone(), expected);
                            ui.global::<Logic>()
                                .invoke_navigate(crate::View::Settings);
                            ui.global::<Logic>().invoke_set_design(id.into());
                            step.set(1);
                            ticks.set(0);
                        }
                        None => {
                            lines.borrow_mut().push(
                                "FAIL the server offers no second design, so there is nothing to switch to"
                                    .to_string(),
                            );
                            step.set(9);
                        }
                    }
                }
                1 => {
                    ticks.set(ticks.get() + 1);
                    let (_, want_id, expected) = plan.lock().expect("state").clone();
                    let now = theme.get_design_id().to_string();
                    if now == want_id || ticks.get() > 15 {
                        let drawn = theme.get_accent().color();
                        let drawn_hex =
                            format!("#{:02X}{:02X}{:02X}", drawn.red(), drawn.green(), drawn.blue());
                        if let Ok(buffer) = ui.window().take_snapshot() {
                            if let Some(image) = image::RgbaImage::from_raw(
                                buffer.width(),
                                buffer.height(),
                                buffer.as_bytes().to_vec(),
                            ) {
                                let _ = image.save(shot_dir.join("design.png"));
                            }
                        }
                        lines.borrow_mut().push(format!(
                            "{} the window switched to {:?} and draws accent {} against the server's {} for that design",
                            if now == want_id
                                && drawn_hex.eq_ignore_ascii_case(&expected)
                            {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            now,
                            drawn_hex,
                            expected
                        ));
                        step.set(2);
                    }
                }
                2 => {
                    // Back to the design the window started on, so a run leaves no trace.
                    let (was, _, _) = plan.lock().expect("state").clone();
                    if !was.is_empty() {
                        ui.global::<Logic>().invoke_set_design(was.clone().into());
                        lines.borrow_mut().push(format!(
                            "ok the window is back on the design it started with: {:?}",
                            was
                        ));
                    }
                    step.set(9);
                }
                _ => {
                    let all = lines.borrow().join("\n");
                    let failed = all.contains("FAIL");
                    let _ = std::fs::write(dir.join("design-probe.txt"), format!("{all}\n"));
                    for line in lines.borrow().iter() {
                        eprintln!("design probe: {line}");
                    }
                    stopper.stop();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
        },
    );
}

#[cfg(probes)]
fn copy_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let wanted = std::cell::RefCell::new(String::new());
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Shares);
                    step.set(1);
                }
                1..=3 => {
                    // The list arrives from the server, so give it a few ticks.
                    let shares = ui.global::<State>().get_shares();
                    if shares.row_count() > 0 {
                        let path = shares
                            .row_data(0)
                            .map(|s| s.url.to_string())
                            .unwrap_or_default();
                        *wanted.borrow_mut() = path.clone();
                        ui.global::<Logic>().invoke_copy_link(path.into());
                        step.set(10);
                    } else {
                        step.set(n + 1);
                    }
                }
                // The write goes through the platform, so read it back on a later tick.
                10 => step.set(11),
                11 => {
                    let server = ui.global::<State>().get_server().to_string();
                    let path = wanted.borrow().clone();
                    let expected = crate::format::absolute_url(&server, &path);
                    let got = arboard::Clipboard::new()
                        .and_then(|mut clipboard| clipboard.get_text())
                        .unwrap_or_else(|err| format!("could not read the clipboard: {err}"));
                    let _ = std::fs::write(
                        dir.join("copy.txt"),
                        format!(
                            "server: {server}\nshare path: {path}\nexpected: {expected}\nclipboard: {got}\n"
                        ),
                    );
                    if got != expected {
                        eprintln!("copy probe: the clipboard has {got:?}, expected {expected:?}");
                        std::process::exit(1);
                    }
                    eprintln!("copy probe: ok, the clipboard has {got}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
        },
    );
}

/// The sort menu belongs to the sort button and lives on the page, so the same two rules
/// apply as in a dialog: it stays on the page, and it sits under its button or, when the
/// page has no room below, above it.
#[cfg(probes)]
fn sort_menu_probe(ui: &AppWindow, dir: PathBuf, rects: Rects) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Files);
                }
                1 => ui.global::<State>().set_sort_menu_open(true),
                2 => {
                    let probe = ui.global::<crate::Probe>();
                    probe.set_tick(probe.get_tick() + 1);
                }
                3 => {
                    shoot_list(&ui, &dir, "sort-menu.png");
                    let rects_now = rects.borrow().clone();
                    let latest = |name: &str| {
                        rects_now
                            .iter()
                            .filter(|r| r.3 == name)
                            .max_by_key(|r| r.0)
                            .cloned()
                    };
                    let mut numbers = String::from("sort menu\n");
                    for name in ["Page", "SortAnchor", "SortMenu"] {
                        match latest(name) {
                            Some(r) => numbers.push_str(&format!(
                                "{name}: {},{},{},{}\n",
                                r.4, r.5, r.6, r.7
                            )),
                            None => numbers.push_str(&format!("{name}: never reported\n")),
                        }
                    }
                    let _ = std::fs::write(dir.join("sort-menu.txt"), &numbers);
                    let (Some(anchor), Some(menu)) = (latest("SortAnchor"), latest("SortMenu"))
                    else {
                        eprintln!("sort probe: the button or the menu did not report");
                        std::process::exit(1);
                    };
                    // The window is the page here: the page node only exists while a sheet
                    // is open, so on the Files view the window itself is the bound.
                    let size = ui.window().size();
                    let page = (0.0, 0.0, size.width as f32, size.height as f32);
                    let (mx, my, mw, mh) = (menu.4, menu.5, menu.6, menu.7);
                    let (ax, ay) = (anchor.4, anchor.5);
                    if mx < page.0 - 1.0
                        || my < page.1 - 1.0
                        || mx + mw > page.0 + page.2 + 1.0
                        || my + mh > page.1 + page.3 + 1.0
                    {
                        eprintln!(
                            "sort probe: the menu ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) left the window ({:.0}x{:.0})",
                            page.2, page.3
                        );
                        std::process::exit(1);
                    }
                    let below = my >= ay - 1.0;
                    let above = my + mh <= ay + 1.0;
                    if !below && !above {
                        eprintln!(
                            "sort probe: the menu ({mx:.0},{my:.0} {mw:.0}x{mh:.0}) covers the button it hangs from ({ax:.0},{ay:.0})"
                        );
                        std::process::exit(1);
                    }
                    eprintln!(
                        "sort probe: ok, menu {} its button, inside the page",
                        if below { "below" } else { "above" }
                    );
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// The probe's folder: a name nothing else can be using, so the folder it finds is the
/// folder it made. It is not a fixed name, because a fixed name is how a cleanup ends up
/// deleting a folder it did not create.
#[cfg(probes)]
/// How many sockets are listening on a port, read from the kernel's own table.
///
/// Two listeners on one port is not a slow server: the kernel hands each new connection to
/// a different process, so a capture run's requests land on different databases, and the
/// session cookie that works for one is a 401 for the other. That is what made the audit
/// report 0 problems in one minute and 5 in the next against "the same data". The audit
/// refuses to measure when it sees it.
#[cfg(probes)]
fn listeners_on_port(port: u16) -> Result<usize, String> {
    let mut count = 0usize;
    let mut read_any = false;
    for path in ["/proc/net/tcp", "/proc/net/tcp6"] {
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        read_any = true;
        for line in text.lines().skip(1) {
            // sl local_address rem_address st ...
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 4 || fields[3] != "0A" {
                continue; // 0A is LISTEN; everything else is an open connection
            }
            let Some((_, port_hex)) = fields[1].split_once(':') else {
                continue;
            };
            if u16::from_str_radix(port_hex, 16).ok() == Some(port) {
                count += 1;
            }
        }
    }
    if !read_any {
        return Err("/proc/net/tcp is not readable".to_string());
    }
    Ok(count)
}

/// Refuse to measure when more than one process is listening on the server's port.
#[cfg(probes)]
fn audit_port_guard(api: &crate::api::Api) {
    let base = api.base();
    let Some(rest) = base.split("://").nth(1) else {
        return;
    };
    let Some((host, port)) = rest.split_once(':') else {
        return;
    };
    let Ok(port) = port.trim_end_matches('/').parse::<u16>() else {
        return;
    };
    match listeners_on_port(port) {
        Ok(n) if n > 1 => {
            eprintln!(
                "AUDIT REFUSED: {n} processes are listening on {host}:{port}. The kernel splits each connection between them, so one run would measure more than one database - a 401 on one and a session on the other. Stop all but one and run again."
            );
            std::process::exit(1);
        }
        Ok(_) => {}
        Err(err) => eprintln!(
            "audit: could not count the listeners on {host}:{port} ({err}); measuring anyway"
        ),
    }
}

/// The audit's own data.
///
/// The audit measures how many controls each screen reports and fails when a screen
/// reports fewer than its floor. Those floors assume rows, and a database with no shares
/// and an empty trash reports three controls where the floor says nine - which reads as a
/// broken client and is really an empty server. This makes the rows the audit needs, with
/// the same API the client uses, keeps the ids the server returned, and removes exactly
/// those afterwards.
///
/// Every delete takes an id this run was given. Nothing is looked up by name, so a
/// teardown cannot remove somebody else's file. The teardown returns the ids it could not
/// remove, and the run exits non-zero and says so: a broken run must not leave rows behind
/// for the next one to measure.
#[cfg(probes)]
struct AuditFixture {
    folder_id: String,
    /// Files this run made at the root that are still there.
    live: Vec<String>,
    /// Files inside the folder. They go when the folder does: asking the server to trash
    /// one file inside a folder answers 500, and the folder's own purge takes them.
    inner: Vec<String>,
    /// Files this run made and then trashed, so the trash has rows in it.
    trashed: Vec<String>,
    shares: Vec<String>,
    temp: std::path::PathBuf,
}

#[cfg(probes)]
/// Remove what an earlier run left behind. A run that is killed before its teardown keeps
/// its folder and its files, and every later run then measures a different number of rows
/// on the files page - which is how the audit's own control count drifted between 94 and
/// 100 across runs that changed nothing. Only names this file made are removed.
#[cfg(probes)]
fn audit_fixture_clear_stale(api: &crate::api::Api) -> Result<usize, String> {
    const PREFIX: &str = "audit-fixture-";
    // A killed run also leaves its links live, and a file with a live link cannot be
    // deleted for good: the server answers has_live_share. So the links go first, or the
    // sweep clears what it can and leaves the rest behind as the same debris.
    if let Ok(shares) = api.shares() {
        for share in shares.iter().filter(|s| s.name.starts_with(PREFIX)) {
            let _ = api.revoke_share(&share.id);
        }
    }
    let listing = api
        .list("/", "", "name", "asc")
        .map_err(|err| format!("listing the root: {}", err.message))?;
    let mut removed = 0usize;
    for folder in listing
        .folders
        .iter()
        .filter(|f| f.name.starts_with(PREFIX))
    {
        let _ = api.trash_folder(&folder.id);
        if api.purge(&folder.id).is_ok() {
            removed += 1;
        }
    }
    for file in listing.files.iter().filter(|f| f.name.starts_with(PREFIX)) {
        let _ = api.trash_file(&file.id);
        if api.purge(&file.id).is_ok() {
            removed += 1;
        }
    }
    // The same debris in the other place it collects. A killed run leaves its files in the
    // trash, where they are still rows - on the trash page rather than the files page - and
    // the next run's screenshots show them as though a person had put them there.
    if let Ok(trash) = api.trash() {
        for entry in trash
            .files
            .iter()
            .chain(trash.folders.iter())
            .filter(|e| e.name.starts_with(PREFIX))
        {
            if api.purge(&entry.id).is_ok() {
                removed += 1;
            }
        }
    }
    Ok(removed)
}

#[cfg(probes)]
fn audit_fixture_make(api: &crate::api::Api) -> Result<AuditFixture, String> {
    let cleared = audit_fixture_clear_stale(api).unwrap_or(0);
    if cleared > 0 {
        eprintln!("audit fixture: cleared {cleared} row(s) left by an earlier run");
    }
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    // A name that cannot collide with a person's file, so a run never measures or deletes
    // something that was already there.
    let base = format!("audit-fixture-{}-{}", std::process::id(), millis);
    let temp = std::env::temp_dir().join(&base);
    std::fs::create_dir_all(&temp).map_err(|err| format!("local scratch dir: {err}"))?;
    let folder_id = api
        .new_folder("/", &base)
        .map_err(|err| format!("the folder: {}", err.message))?;
    let mut fixture = AuditFixture {
        folder_id,
        live: Vec::new(),
        inner: Vec::new(),
        trashed: Vec::new(),
        shares: Vec::new(),
        temp: temp.clone(),
    };
    let upload = |dir: &str, name: &str| -> Result<String, String> {
        let local = temp.join(name);
        std::fs::write(&local, format!("audit fixture: {name}\n")).map_err(|e| e.to_string())?;
        let report = api
            .upload_file(&local, dir, &mut |_| {})
            .map_err(|err| format!("{name}: {}", err.message))?;
        Ok(report.id)
    };
    // Seven at the root so the grid has more cards than one row even after two go to the
    // trash, and three inside the folder so opening it is not the empty state.
    for i in 1..=7 {
        let id = upload("/", &format!("{base}-root-{i}.txt"))?;
        fixture.live.push(id);
    }
    for i in 1..=3 {
        let id = upload(&format!("/{base}"), &format!("{base}-inner-{i}.txt"))?;
        fixture.inner.push(id);
    }
    // Three links: the shares page lists a row each, and its floor was written for a page
    // that has them.
    for id in fixture.live.iter().take(3) {
        let share = api
            .create_share(id, None, "")
            .map_err(|err| format!("share on {id}: {}", err.message))?;
        fixture.shares.push(share.id);
    }
    // Two in the trash, taken from the end of the root files.
    for _ in 0..2 {
        let id = fixture.live.remove(5);
        api.trash_file(&id)
            .map_err(|err| format!("trash {id}: {}", err.message))?;
        fixture.trashed.push(id);
    }
    Ok(fixture)
}

/// Remove what `audit_fixture_make` made, by the ids it was given. Answers how many items
/// went, or every failure in one string.
#[cfg(probes)]
fn audit_fixture_drop(api: &crate::api::Api, fixture: AuditFixture) -> Result<usize, String> {
    let mut errors: Vec<String> = Vec::new();
    let mut removed = 0usize;
    for id in &fixture.shares {
        match api.revoke_share(id) {
            Ok(()) => removed += 1,
            Err(err) => errors.push(format!("share {id}: {}", err.message)),
        }
    }
    for id in &fixture.trashed {
        match api.purge(id) {
            Ok(()) => removed += 1,
            Err(err) => errors.push(format!("trashed file {id}: {}", err.message)),
        }
    }
    // The folder before the files inside it: its purge takes the contents, and asking the
    // server to trash a single file inside a folder answers 500 - which is how the first
    // version of this teardown reported three failures for three files that the folder's
    // own purge had already removed.
    match api.trash_folder(&fixture.folder_id) {
        Ok(()) => match api.purge(&fixture.folder_id) {
            Ok(()) => removed += 1 + fixture.inner.len(),
            Err(err) => errors.push(format!("folder {}: {}", fixture.folder_id, err.message)),
        },
        Err(err) => errors.push(format!("folder {}: {}", fixture.folder_id, err.message)),
    }
    for id in &fixture.live {
        if let Err(err) = api.trash_file(id) {
            errors.push(format!("file {id}: {}", err.message));
            continue;
        }
        match api.purge(id) {
            Ok(()) => removed += 1,
            Err(err) => errors.push(format!("file {id}: {}", err.message)),
        }
    }
    let _ = std::fs::remove_dir_all(&fixture.temp);
    if errors.is_empty() {
        Ok(removed)
    } else {
        Err(errors.join("; "))
    }
}

#[cfg(probes)]
fn probe_folder_name() -> String {
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("empty-folder-probe-{}-{}", std::process::id(), millis)
}

/// Makes an empty folder through the API the client itself uses, opens it, photographs the
/// empty state, and removes that folder again - by the id the server returned when it made
/// it, never by name.
///
/// Debug builds only: a shipping binary must not carry code that deletes folders, whatever
/// flag it is behind.
#[cfg(probes)]
fn empty_folder_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    // The id crosses a thread boundary twice, so it is a Mutex rather than a RefCell.
    let created: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(300),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            if n == 0 {
                ui.global::<Logic>().invoke_navigate(crate::View::Files);
            } else if n == 1 {
                let api = ctx.api.clone();
                let ui2 = ui.as_weak();
                let created = created.clone();
                std::thread::spawn(move || {
                    let name = probe_folder_name();
                    let id = api.new_folder("/", &name).ok();
                    if let Some(id) = id {
                        *created.lock().expect("state") = Some(id);
                    }
                    let _ = slint::invoke_from_event_loop(move || {
                        if let Some(ui) = ui2.upgrade() {
                            ui.global::<Logic>()
                                .invoke_open_folder(format!("/{name}").into());
                        }
                    });
                });
            } else if n >= 4 {
                // What the page says it is showing, read from the state the page draws from,
                // so the frame and the line cannot disagree without one of them being wrong.
                let state = ui.global::<State>();
                let path = state.get_path().to_string();
                let rows = state.get_rows().row_count();
                let error = state.get_load_error().to_string();
                let empty = path != "/" && rows == 0 && error.is_empty();
                println!(
                    "{} the empty folder is drawn as empty: path {:?}, {} row(s), load error {:?}",
                    if empty { "ok" } else { "FAIL" },
                    path,
                    rows,
                    error
                );
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join("empty-folder.png"));
                    }
                }
                stopper.stop();
                // Off the UI thread: two round trips, and the window has nothing left to
                // draw. The process exits when the cleanup is done, not before it.
                let api = ctx.api.clone();
                let id = created.lock().expect("state").clone();
                std::thread::spawn(move || {
                    if let Some(id) = id {
                        let _ = api.trash_folder(&id);
                        let _ = api.purge(&id);
                    }
                    let _ = slint::invoke_from_event_loop(|| {
                        slint::quit_event_loop().ok();
                    });
                });
            }
            step.set(n + 1);
        },
    );
}

/// Walks the webhooks page the way a person would - create a token, open its log, create an
/// endpoint, open its log, send a test event - and after every step asks the server what it
/// has. A row is only worth marking seen if the server agrees with the window.
/// What the frame shows where the log sheet belongs, measured from the pixels rather than
/// from the state that asked for the sheet.
///
/// The defect this replaces went unseen because the probe read `logs-open` and the row
/// count, and the handler sets both whether or not anything is drawn. The card is the only
/// solid white block in this window (the toast is a sixth of its width), and the title is
/// drawn above the scrim, so it is the darkest ink in the frame.
#[cfg(probes)]
struct DrawnSheet {
    area: u64,
    x: u32,
    y: u32,
    width: u32,
    height: u32,
    title_ink: usize,
}

#[cfg(probes)]
impl DrawnSheet {
    fn nothing() -> Self {
        DrawnSheet {
            area: 0,
            x: 0,
            y: 0,
            width: 0,
            height: 0,
            title_ink: 0,
        }
    }

    fn measured(frame: &image::RgbaImage) -> Self {
        let (w, h) = frame.dimensions();
        let lum = |x: u32, y: u32| -> u32 {
            let p = frame.get_pixel(x, y);
            (u32::from(p[0]) + u32::from(p[1]) + u32::from(p[2])) / 3
        };
        let white = |x: u32, y: u32| lum(x, y) >= 254;
        // The widest run of solid white on any row, then how tall that white column is: a
        // card is the only solid white block here, the toast is far narrower.
        let mut best = (0u32, 0u32, 0u32); // run width, row, x of the run's first pixel
        for y in 0..h {
            let mut start = 0u32;
            let mut run = 0u32;
            for x in 0..w {
                if white(x, y) {
                    if run == 0 {
                        start = x;
                    }
                    run += 1;
                    if run > best.0 {
                        best = (run, y, start);
                    }
                } else {
                    run = 0;
                }
            }
        }
        let (width, row, x) = best;
        if width == 0 {
            return DrawnSheet::nothing();
        }
        let probe_x = (x + 2).min(w - 1);
        let mut top = row;
        while top > 0 && white(probe_x, top - 1) {
            top -= 1;
        }
        let mut bottom = row;
        while bottom + 1 < h && white(probe_x, bottom + 1) {
            bottom += 1;
        }
        let height = bottom - top + 1;
        // Ink in the card's top-left band. The title is drawn above the scrim, so page ink
        // cannot be this dark while the sheet is open.
        let mut title_ink = 0usize;
        let band_right = (x + width * 2 / 5).min(w);
        let band_bottom = (top + 56).min(top + height);
        for y in (top + 6)..band_bottom {
            for x in (x + 6)..band_right {
                if lum(x, y) < 120 {
                    title_ink += 1;
                }
            }
        }
        DrawnSheet {
            area: u64::from(width) * u64::from(height),
            x,
            y: top,
            width,
            height,
            title_ink,
        }
    }

    fn is_log_sheet(&self) -> bool {
        self.area >= 100_000 && self.title_ink >= 30
    }

    fn describe(&self) -> String {
        format!(
            "card {}x{} at {},{} = {} px, {} px of title ink",
            self.width, self.height, self.x, self.y, self.area, self.title_ink
        )
    }
}

#[cfg(probes)]
fn webhooks_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let before: Arc<Mutex<(usize, usize)>> = Arc::new(Mutex::new((0, 0)));
    // What the server says the log holds, so the window can be held to it rather than to
    // "something happened".
    let hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let endpoint_hits: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    // The ids the server returned, so the cleanup deletes exactly what this probe made and
    // nothing else that happens to share its name.
    let made_token: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    // What the sheet's Copy button was asked to put on the clipboard, so the next tick can
    // read it back. This proves the client wrote the right string, not that a person's
    // desktop pastes it: no probe can press paste in another application.
    let copied: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let made_endpoint: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    // The directory is cloned into each capture: a closure that borrows it cannot outlive
    // the timer that owns it.
    let shot = |ui: &AppWindow, dir: &std::path::Path, name: &str| -> Option<image::RgbaImage> {
        let buffer = ui.window().take_snapshot().ok()?;
        let image = image::RgbaImage::from_raw(
            buffer.width(),
            buffer.height(),
            buffer.as_bytes().to_vec(),
        )?;
        let _ = image.save(dir.join(name));
        Some(image)
    };
    let shot_dir = dir.clone();
    let token_name = "probe-token";
    let endpoint_name = "probe-endpoint";
    timer.start(
        slint::TimerMode::Repeated,
        // Long enough for a log sheet to open: it fetches its rows first, and a capture
        // 450 ms after the click caught the page instead of the sheet.
        std::time::Duration::from_millis(1000),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>()
                        .invoke_navigate(crate::View::Webhooks);
                }
                1 => {
                    let api = ctx.api.clone();
                    let before = before.clone();
                    std::thread::spawn(move || {
                        let t = api.tokens().map(|v| v.len()).unwrap_or(0);
                        let e = api.endpoints().map(|v| v.len()).unwrap_or(0);
                        *before.lock().expect("state") = (t, e);
                    });
                    ui.global::<Logic>().invoke_new_token();
                }
                2 => {
                    ui.global::<State>()
                        .set_fields(ModelRc::new(VecModel::from(vec![
                            crate::FormField {
                                key: "name".into(),
                                label: "NAME".into(),
                                value: token_name.into(),
                                placeholder: "Camera".into(),
                                kind: "text".into(),
                                options: ModelRc::new(VecModel::from(
                                    Vec::<slint::SharedString>::new(),
                                )),
                                error: "".into(),
                            },
                            crate::FormField {
                                key: "path".into(),
                                label: "FOLDER".into(),
                                value: "/".into(),
                                placeholder: "/backups".into(),
                                kind: "text".into(),
                                options: ModelRc::new(VecModel::from(
                                    Vec::<slint::SharedString>::new(),
                                )),
                                error: "".into(),
                            },
                        ])));
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                3 => {
                    // The secret is sent once and never again, so what this presses next
                    // depends on the sheet that carries it having opened: a client that
                    // drops it has made a token no bot can use.
                    // The sheet, and then whether the curl in it carries the secret the
                    // server actually stored. A check that only asks "is there a string
                    // after /hook/" passes when the secret was dropped and the template's
                    // own tail is all that is left, which is what the first version of
                    // this check did.
                    let state = ui.global::<State>();
                    let sheet_open = state.get_sheet() == crate::SheetKind::TokenMade;
                    let sheet_title = state.get_sheet_title().to_string();
                    let curl_shown = state.get_token_curl().to_string();
                    if sheet_open {
                        // The frame is taken before the sheet closes, because the sheet is
                        // the only place this curl exists.
                        let _ = shot(&ui, &shot_dir, "token-created.png");
                        // The button a person presses, with the string the sheet shows.
                        *copied.lock().expect("state") = curl_shown.clone();
                        ui.global::<Logic>()
                            .invoke_copy_text(curl_shown.clone().into());
                        ui.global::<Logic>().invoke_sheet_close();
                    }
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let before = before.clone();
                    let made_token = made_token.clone();
                    let hits = hits.clone();
                    let ui2 = ui.as_weak();
                    std::thread::spawn(move || {
                        let tokens = api.tokens().unwrap_or_default();
                        let mine = tokens.iter().find(|t| t.name == token_name);
                        let found = mine.is_some();
                        let count = tokens.len();
                        // The server keeps the first ten characters of the secret as the
                        // token's prefix and hands the whole secret over once. The curl
                        // shown must contain that prefix: anything less and the secret was
                        // dropped between the response and the sheet.
                        let prefix = mine.map(|t| t.prefix.clone()).unwrap_or_default();
                        let carries_secret = !prefix.is_empty()
                            && curl_shown.contains(&prefix)
                            && curl_shown.contains("whk_")
                            && !curl_shown.contains("<token>");
                        lines.lock().expect("state").push(format!(
                            "{} the token sheet opened with the curl in it, carrying the secret the server stored: open {}, title {:?}, prefix {:?} in the curl {}, no placeholder left {}",
                            if sheet_open && carries_secret { "ok" } else { "FAIL" },
                            sheet_open,
                            sheet_title,
                            prefix,
                            curl_shown.contains(&prefix),
                            !curl_shown.contains("<token>")
                        ));
                        let base = before.lock().expect("state").0;
                        lines.lock().expect("state").push(format!(
                            "{} token created through the page: server has {} (was {}){}",
                            if found && count == base + 1 {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            count,
                            base,
                            if found {
                                ""
                            } else {
                                ", the new one is not there"
                            }
                        ));
                        if let Some(token) = tokens.iter().find(|t| t.name == token_name) {
                            let n = api.token_log(&token.id).map(|v| v.len()).unwrap_or(0);
                            *hits.lock().expect("state") = n;
                            *made_token.lock().expect("state") = token.id.clone();
                        }
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui2.upgrade() {
                                ui.global::<Logic>().invoke_token_log(0);
                            }
                        });
                    });
                }
                4 => {
                    // The assertion the frame caught by accident: after the click the window
                    // has to have changed, and its row count has to be the server's. A
                    // handler wired to nothing passes any check that only asks whether the
                    // request went out, so this one measures the card in the frame.
                    let open = ui.global::<State>().get_logs_open();
                    let shown = ui.global::<State>().get_logs().row_count();
                    let expected = *hits.lock().expect("state");
                    let drawn = shot(&ui, &shot_dir, "webhooks-token-log.png")
                        .map(|frame| DrawnSheet::measured(&frame))
                        .unwrap_or_else(DrawnSheet::nothing);
                    lines.lock().expect("state").push(format!(
                        "{} token log sheet drawn after the click: state {}, {} row(s) against the server's {}, {}",
                        if open && shown == expected && drawn.is_log_sheet() {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        shown,
                        expected,
                        drawn.describe()
                    ));
                    ui.global::<Logic>().invoke_close_log();
                    // The Copy button's own string, read back one tick after it was asked
                    // to write it.
                    let wanted = copied.lock().expect("state").clone();
                    let got = arboard::Clipboard::new()
                        .and_then(|mut clipboard| clipboard.get_text())
                        .unwrap_or_else(|err| format!("could not read the clipboard: {err}"));
                    lines.lock().expect("state").push(format!(
                        "{} the token sheet's Copy put its curl on the clipboard: {} character(s), {}",
                        if !wanted.is_empty() && got == wanted {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        got.chars().count(),
                        if got == wanted {
                            "identical to what the sheet showed".to_string()
                        } else {
                            format!("clipboard holds {got:?}, the sheet showed {wanted:?}")
                        }
                    ));
                }
                5 => {
                    // The audit row for this page covers enable, disable and delete as well
                    // as create, so the probe walks the toggle. It reads the list's first row
                    // first: pressing a button on a row the probe did not create would test
                    // the button and change someone else's token.
                    let first = ui.global::<State>().get_tokens().row_data(0);
                    let ours = first.map(|t| t.name == token_name).unwrap_or(false);
                    lines.lock().expect("state").push(format!(
                        "{} the list's first row is the probe's token before anything is pressed: {}",
                        if ours { "ok" } else { "FAIL" },
                        ours
                    ));
                    ui.global::<Logic>().invoke_toggle_token(0);
                }
                6 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    std::thread::spawn(move || {
                        let tokens = api.tokens().unwrap_or_default();
                        let enabled = tokens
                            .iter()
                            .find(|t| t.name == token_name)
                            .map(|t| t.enabled);
                        lines.lock().expect("state").push(format!(
                            "{} token paused through the page: server says enabled is {}",
                            if enabled == Some(false) { "ok" } else { "FAIL" },
                            enabled.map(|e| e.to_string()).unwrap_or("gone".into())
                        ));
                    });
                }
                7 => {
                    ui.global::<Logic>().invoke_toggle_token(0);
                }
                8 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    std::thread::spawn(move || {
                        let tokens = api.tokens().unwrap_or_default();
                        let enabled = tokens
                            .iter()
                            .find(|t| t.name == token_name)
                            .map(|t| t.enabled);
                        lines.lock().expect("state").push(format!(
                            "{} token enabled again through the page: server says enabled is {}",
                            if enabled == Some(true) { "ok" } else { "FAIL" },
                            enabled.map(|e| e.to_string()).unwrap_or("gone".into())
                        ));
                    });
                }
                9 => {
                    ui.global::<Logic>().invoke_new_endpoint();
                }
                10 => {
                    ui.global::<State>()
                        .set_fields(ModelRc::new(VecModel::from(vec![
                            crate::FormField {
                                key: "name".into(),
                                label: "NAME".into(),
                                value: endpoint_name.into(),
                                placeholder: "Laptop".into(),
                                kind: "text".into(),
                                options: ModelRc::new(VecModel::from(
                                    Vec::<slint::SharedString>::new(),
                                )),
                                error: "".into(),
                            },
                            crate::FormField {
                                key: "url".into(),
                                label: "URL".into(),
                                value: "https://example.com/hook-probe".into(),
                                placeholder: "https://example.com/hook".into(),
                                kind: "text".into(),
                                options: ModelRc::new(VecModel::from(
                                    Vec::<slint::SharedString>::new(),
                                )),
                                error: "".into(),
                            },
                        ])));
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                11 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let before = before.clone();
                    let made_endpoint = made_endpoint.clone();
                    std::thread::spawn(move || {
                        let endpoints = api.endpoints().unwrap_or_default();
                        let found = endpoints.iter().any(|e| e.name == endpoint_name);
                        if let Some(mine) = endpoints.iter().find(|e| e.name == endpoint_name) {
                            *made_endpoint.lock().expect("state") = mine.id.clone();
                        }
                        let count = endpoints.len();
                        let base = before.lock().expect("state").1;
                        lines.lock().expect("state").push(format!(
                            "{} endpoint created through the page: server has {} (was {}){}",
                            if found && count == base + 1 {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            count,
                            base,
                            if found {
                                ""
                            } else {
                                ", the new one is not there"
                            }
                        ));
                    });
                }
                12 => {
                    // A test event first, so the endpoint's log has a row in it: a sheet held
                    // to a count of zero is held to nothing. The server records the delivery
                    // before it answers, so the row is there by the time this step returns.
                    // The press is held to the probe's own endpoint first: a test event sent
                    // to a stranger's endpoint is a request made in the owner's name.
                    let first = ui.global::<State>().get_endpoints().row_data(0);
                    let mine = made_endpoint.lock().expect("state").clone();
                    let ours = first.map(|e| e.id == mine).unwrap_or(false);
                    lines.lock().expect("state").push(format!(
                        "{} the endpoint about to be sent a test event is this probe's: {}",
                        if ours { "ok" } else { "FAIL" },
                        ours
                    ));
                    if ours {
                        ui.global::<Logic>().invoke_test_endpoint(0);
                    }
                }
                13 => {
                    let api = ctx.api.clone();
                    let endpoint_hits = endpoint_hits.clone();
                    let ui2 = ui.as_weak();
                    std::thread::spawn(move || {
                        let endpoints = api.endpoints().unwrap_or_default();
                        if let Some(endpoint) = endpoints.iter().find(|e| e.name == endpoint_name)
                        {
                            let n = api.endpoint_log(&endpoint.id).map(|v| v.len()).unwrap_or(0);
                            *endpoint_hits.lock().expect("state") = n;
                        }
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = ui2.upgrade() {
                                ui.global::<Logic>().invoke_endpoint_log(0);
                            }
                        });
                    });
                }
                14 => {
                    let open = ui.global::<State>().get_logs_open();
                    let shown = ui.global::<State>().get_logs().row_count();
                    let expected = *endpoint_hits.lock().expect("state");
                    let drawn = shot(&ui, &shot_dir, "webhooks-endpoint-log.png")
                        .map(|frame| DrawnSheet::measured(&frame))
                        .unwrap_or_else(DrawnSheet::nothing);
                    lines.lock().expect("state").push(format!(
                        "{} endpoint log sheet drawn after the click: state {}, {} row(s) against the server's {}, {}",
                        if open && shown == expected && expected > 0 && drawn.is_log_sheet() {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        shown,
                        expected,
                        drawn.describe()
                    ));
                    ui.global::<Logic>().invoke_close_log();
                }
                15 => {
                    let _ = shot(&ui, &shot_dir, "webhooks-test-event.png");
                }
                16 => {
                    // Cleanup, and the last read-back: both rows gone again, so the probe
                    // leaves the page as it found it.
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let before = before.clone();
                    let made_token = made_token.clone();
                    let made_endpoint = made_endpoint.clone();
                    std::thread::spawn(move || {
                        let token = made_token.lock().expect("state").clone();
                        if !token.is_empty() {
                            let _ = api.delete_token(&token);
                        }
                        let endpoint = made_endpoint.lock().expect("state").clone();
                        if !endpoint.is_empty() {
                            let _ = api.delete_endpoint(&endpoint);
                        }
                        let t = api.tokens().map(|v| v.len()).unwrap_or(99);
                        let e = api.endpoints().map(|v| v.len()).unwrap_or(99);
                        let (bt, be) = *before.lock().expect("state");
                        lines.lock().expect("state").push(format!(
                            "{} cleanup: tokens {} back to {}, endpoints {} back to {}",
                            if t == bt && e == be { "ok" } else { "FAIL" },
                            t,
                            bt,
                            e,
                            be
                        ));
                    });
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("webhooks.txt"), format!("{text}\n"));
                    println!("webhooks probe\n{text}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Walks the three actions that go through the confirm sheet: restoring one item from the
/// trash, emptying the trash, and deleting a webhook token from the page.
///
/// Each press is preceded by a check that the row it is about to press is this probe's own
/// fixture and that the sheet which opens is the confirm it expects, because a press that
/// lands on someone else's row, or on a confirm for a different action, is the failure this
/// class of probe has. The fixtures are made through the API with names that cannot
/// collide, and everything is removed again by the id the server returned.
#[cfg(probes)]
/// `--trash-notice-probe DIR`: the server's reason, drawn on the trash page.
///
/// A file with a live link cannot be deleted for good, and the server says so in a
/// sentence. The sentence is worth nothing if the client turns it into "something went
/// wrong", so this makes one file with a live link and one without, tries both paths - a
/// single delete and emptying the trash - and photographs the page after each.
#[cfg(probes)]
fn trash_notice_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let live_name = format!("trash-notice-live-{stamp}.txt");
    let free_name = format!("trash-notice-free-{stamp}.txt");
    // (live file id, free file id, share id)
    let made: Arc<Mutex<(String, String, String)>> =
        Arc::new(Mutex::new((String::new(), String::new(), String::new())));
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(900),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let made = made.clone();
                    let lines = lines.clone();
                    let live_name = live_name.clone();
                    let free_name = free_name.clone();
                    let weak2 = weak.clone();
                    std::thread::spawn(move || {
                        let temp = std::env::temp_dir().join(format!("trash-notice-{stamp}"));
                        let _ = std::fs::create_dir_all(&temp);
                        let upload = |name: &str| -> String {
                            let local = temp.join(name);
                            let _ = std::fs::write(&local, format!("{name}\n"));
                            api.upload_file(&local, "/", &mut |_| {})
                                .map(|r| r.id)
                                .unwrap_or_default()
                        };
                        let live = upload(&live_name);
                        let free = upload(&free_name);
                        let share = if live.is_empty() {
                            String::new()
                        } else {
                            api.create_share(&live, None, "")
                                .map(|s| s.id)
                                .unwrap_or_default()
                        };
                        if !live.is_empty() {
                            let _ = api.trash_file(&live);
                        }
                        if !free.is_empty() {
                            let _ = api.trash_file(&free);
                        }
                        *made.lock().expect("state") = (live.clone(), free.clone(), share.clone());
                        lines.lock().expect("state").push(format!(
                            "{} fixtures: two trashed files, one with a live link ({})",
                            if !live.is_empty() && !free.is_empty() && !share.is_empty() {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            live_name
                        ));
                        let _ = slint::invoke_from_event_loop(move || {
                            if let Some(ui) = weak2.upgrade() {
                                ui.global::<Logic>().invoke_navigate(crate::View::Trash);
                                ui.global::<Logic>().invoke_refresh();
                            }
                        });
                    });
                }
                2 => {
                    let live = made.lock().expect("state").0.clone();
                    let items: Vec<crate::TrashItem> = state.get_trash().iter().collect();
                    let found = items.iter().position(|i| i.id.as_str() == live.as_str());
                    match found {
                        Some(index) => logic.invoke_purge_item(index as i32),
                        None => {
                            lines.lock().expect("state").push(format!(
                                "FAIL the file this probe made is not in the trash list ({} rows)",
                                items.len()
                            ));
                            step.set(90);
                        }
                    }
                }
                3 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    lines.lock().expect("state").push(format!(
                        "{} the delete-forever confirm is open: {}",
                        if open { "ok" } else { "FAIL" },
                        open
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("trash-notice-purge-confirm.png"));
                        }
                    }
                    logic.invoke_sheet_submit();
                }
                5 => {
                    let notice = state.get_trash_notice().to_string();
                    lines.lock().expect("state").push(format!(
                        "{} a refused delete says why on the trash page: \"{}\"",
                        if notice.contains("live link") {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        notice
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("trash-notice-purge.png"));
                        }
                    }
                    logic.invoke_empty_trash();
                }
                6 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    lines.lock().expect("state").push(format!(
                        "{} the empty-trash confirm is open: {}",
                        if open { "ok" } else { "FAIL" },
                        open
                    ));
                    logic.invoke_sheet_submit();
                }
                8 => {
                    let notice = state.get_trash_notice().to_string();
                    // The server names this file, or counts the blocked ones and names the
                    // first - which may be somebody else's file on a server that has one.
                    // What has to be true is that the page says why, in those words.
                    let says_why = notice.contains("live link") && notice.contains("Revoke");
                    let names_it = notice.contains(&live_name) || notice.contains("files have");
                    lines.lock().expect("state").push(format!(
                        "{} emptying the trash says what it kept: \"{}\"",
                        if says_why && names_it { "ok" } else { "FAIL" },
                        notice
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("trash-notice-empty.png"));
                        }
                    }
                }
                10 => {
                    // Cleanup by the ids this run was given: revoke the link, then the file
                    // goes out of the trash for good.
                    let api = ctx.api.clone();
                    let made = made.clone();
                    let lines = lines.clone();
                    std::thread::spawn(move || {
                        let (live, free, share) = made.lock().expect("state").clone();
                        if !share.is_empty() {
                            let _ = api.revoke_share(&share);
                        }
                        for id in [live, free] {
                            if id.is_empty() {
                                continue;
                            }
                            let _ = api.trash_file(&id);
                            if let Err(err) = api.purge(&id) {
                                // "Nothing in the trash with that id" means the empty
                                // trash already took it, which is the cleanup working, not
                                // failing.
                                if err.status != 404 {
                                    lines.lock().expect("state").push(format!(
                                        "FAIL cleanup left {id} behind: {}",
                                        err.message
                                    ));
                                }
                            }
                        }
                        let left = api
                            .trash()
                            .map(|t| t.files.len() + t.folders.len())
                            .unwrap_or(0);
                        lines.lock().expect("state").push(format!(
                            "trash-notice probe: {} row(s) left in the trash",
                            left
                        ));
                        // Printed here, from the thread that has them, and the process
                        // leaves with the verdict: a probe that prints nothing passes by
                        // silence, which is how this one passed its first run.
                        let failed = {
                            let all = lines.lock().expect("state");
                            for line in all.iter() {
                                eprintln!("{line}");
                            }
                            all.iter().any(|l| l.starts_with("FAIL"))
                        };
                        let _ = slint::invoke_from_event_loop(move || {
                            if failed {
                                std::process::exit(1);
                            }
                            slint::quit_event_loop().ok();
                        });
                    });
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
    std::mem::forget(timer);
}

#[cfg(probes)]
fn confirm_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    // Two folders and a token, each named so that no other run and no other person's file
    // can be mistaken for it.
    let keep = format!("confirm-probe-keep-{stamp}");
    let gone = format!("confirm-probe-gone-{stamp}");
    let token_name = format!("confirm-probe-token-{stamp}");
    // Set when a precondition is not exactly what this probe made. The probe then prints
    // what it saw and presses nothing: a warning that carries on pressing is how a probe
    // destroys a stranger's row and reports a FAIL nobody reads.
    let refused: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));

    let made: Arc<Mutex<(String, String, String, String)>> = Arc::new(Mutex::new((
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    )));
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1000),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            // A refused precondition jumps straight to the report: nothing is pressed.
            if *refused.lock().expect("state") && n < 90 {
                step.set(90);
                return;
            }
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    let refused = refused.clone();
                    let keep = keep.clone();
                    let gone = gone.clone();
                    let token_name = token_name.clone();
                    std::thread::spawn(move || {
                        let a = api.new_folder("/", &keep).unwrap_or_default();
                        let b = api.new_folder("/", &gone).unwrap_or_default();
                        let token = api
                            .create_token(&token_name, "/", 0, 0)
                            .map(|(t, _)| t.id)
                            .unwrap_or_default();
                        let made_all = !a.is_empty() && !b.is_empty() && !token.is_empty();
                        {
                            let mut m = made.lock().expect("state");
                            m.0 = a.clone();
                            m.1 = b.clone();
                            m.2 = token.clone();
                            m.3 = keep.clone();
                        }
                        lines.lock().expect("state").push(format!(
                            "{} fixtures made through the API: two folders and a token{}",
                            if made_all { "ok" } else { "FAIL" },
                            if made_all {
                                String::new()
                            } else {
                                format!(" (folder ids {:?} {:?}, token {:?})", a, b, token)
                            }
                        ));
                        // Trash both folders, so the trash holds exactly two things this
                        // probe made and emptying it cannot take anything else.
                        let _ = api.trash_folder(&a);
                        let _ = api.trash_folder(&b);
                        let t = api.trash().unwrap_or_default();
                        let held: Vec<String> = t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .map(|e| e.id.clone())
                            .collect();
                        let exact = held.len() == 2 && held.contains(&a) && held.contains(&b);
                        lines.lock().expect("state").push(format!(
                            "{} the trash holds both fixtures and nothing else before anything is pressed: {} item(s), both there {}{}",
                            if exact { "ok" } else { "FAIL" },
                            held.len(),
                            held.contains(&a) && held.contains(&b),
                            if exact {
                                ""
                            } else {
                                " - refusing to press anything: emptying a trash that holds something this probe did not make would destroy it"
                            }
                        ));
                        if !exact {
                            *refused.lock().expect("state") = true;
                        }
                    });
                }
                1 => {
                    logic.invoke_navigate(crate::View::Trash);
                }
                2 => {
                    // The retention is the server's own number, not a constant in the
                    // client, and it now reaches the page in the summary line under the
                    // card rather than a sentence under the title: the page is compared
                    // with what /api/trash says today.
                    {
                        let shown = state.get_trash_note().to_string();
                        let api = ctx.api.clone();
                        let lines = lines.clone();
                        std::thread::spawn(move || {
                            let days = api.trash().map(|t| t.retention_days).unwrap_or(-1);
                            let want = format!("{days} days after deletion");
                            lines.lock().expect("state").push(format!(
                                "{} the summary line carries the server's own retention number: page {:?}, server {} day(s)",
                                if shown.contains(&want) { "ok" } else { "FAIL" },
                                shown,
                                days
                            ));
                        });
                    }
                    let rows: Vec<crate::TrashItem> = state.get_trash().iter().collect();
                    let keep_id = made.lock().expect("state").0.clone();
                    let index = rows.iter().position(|r| r.id == keep_id);
                    lines.lock().expect("state").push(format!(
                        "{} the row about to be restored is this probe's folder: {} of {} row(s), index {:?}",
                        if index.is_some() { "ok" } else { "FAIL" },
                        rows.iter().filter(|r| r.id == keep_id).count(),
                        rows.len(),
                        index
                    ));
                    if let Some(index) = index {
                        logic.invoke_restore_item(index as i32);
                    }
                }
                3 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        let (keep_id, gone_id, _, keep_name) = made.lock().expect("state").clone();
                        let t = api.trash().unwrap_or_default();
                        let still_trashed = t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .any(|e| e.id == keep_id);
                        let listing = api.list("/", "", "name", "asc").ok();
                        let back = listing
                            .as_ref()
                            .map(|l| {
                                l.folders
                                    .iter()
                                    .any(|f| f.id == keep_id && f.name == keep_name)
                            })
                            .unwrap_or(false);
                        let other_still = t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .any(|e| e.id == gone_id);
                        lines.lock().expect("state").push(format!(
                            "{} restore through the page: gone from the trash {}, back in the root listing {}, the other fixture left in the trash {}",
                            if !still_trashed && back && other_still {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            !still_trashed,
                            back,
                            other_still
                        ));
                    });
                }
                4 => {
                    logic.invoke_empty_trash();
                }
                5 => {
                    // The confirm has to be open, and it has to be this one: pressing Submit
                    // on a confirm for something else is the way this kind of probe lies.
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title();
                    lines.lock().expect("state").push(format!(
                        "{} the empty-trash confirm is open with its own title: {}, \"{}\"",
                        if open && title == "Empty trash" { "ok" } else { "FAIL" },
                        open,
                        title
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("confirm-empty-trash.png"));
                        }
                    }
                    logic.invoke_sheet_submit();
                }
                6 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        let (_, gone_id, _, _) = made.lock().expect("state").clone();
                        let t = api.trash().unwrap_or_default();
                        let left = t.folders.len() + t.files.len();
                        let gone = !t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .any(|e| e.id == gone_id);
                        lines.lock().expect("state").push(format!(
                            "{} empty the trash through the page: {} item(s) left, the second fixture gone {}",
                            if left == 0 && gone { "ok" } else { "FAIL" },
                            left,
                            gone
                        ));
                    });
                }
                7 => {
                    logic.invoke_navigate(crate::View::Webhooks);
                }
                8 => {
                    let first = state.get_tokens().row_data(0);
                    let token_id = made.lock().expect("state").2.clone();
                    let ours = first.as_ref().map(|t| t.id == token_id).unwrap_or(false);
                    lines.lock().expect("state").push(format!(
                        "{} the token row about to be deleted is this probe's: {}",
                        if ours { "ok" } else { "FAIL" },
                        ours
                    ));
                    if ours {
                        logic.invoke_delete_token(0);
                    }
                }
                9 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title();
                    lines.lock().expect("state").push(format!(
                        "{} the delete-token confirm is open with its own title: {}, \"{}\"",
                        if open && title == "Delete token" { "ok" } else { "FAIL" },
                        open,
                        title
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("confirm-delete-token.png"));
                        }
                    }
                    logic.invoke_sheet_submit();
                }
                10 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        let (_, _, token_id, _) = made.lock().expect("state").clone();
                        let tokens = api.tokens().unwrap_or_default();
                        let gone = !tokens.iter().any(|t| t.id == token_id);
                        lines.lock().expect("state").push(format!(
                            "{} delete a token through the page: the server has {} token(s) and this one is gone {}",
                            if gone { "ok" } else { "FAIL" },
                            tokens.len(),
                            gone
                        ));
                    });
                }
                11 => {
                    // Cleanup: the restored folder goes back to the trash and then out of it
                    // by its id, so the probe leaves nothing behind.
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    let shots = shots.clone();
                    std::thread::spawn(move || {
                        let (keep_id, _, _, _) = made.lock().expect("state").clone();
                        if !keep_id.is_empty() {
                            let _ = api.trash_folder(&keep_id);
                            let _ = api.purge(&keep_id);
                        }
                        let t = api.trash().unwrap_or_default();
                        let left = t.folders.len() + t.files.len();
                        // The probe's own token, not the server's token count: on a server
                        // that holds someone else's token, "no tokens at all" is a false
                        // failure, and a false failure teaches people to ignore the line.
                        let mine = made.lock().expect("state").2.clone();
                        let token_gone = !api.tokens().unwrap_or_default().iter().any(|t| t.id == mine);
                        let root = api.list("/", "", "name", "asc").ok();
                        let stray = root
                            .as_ref()
                            .map(|l| l.folders.iter().any(|f| f.id == keep_id))
                            .unwrap_or(true);
                        let text = format!(
                            "{} cleanup: {} item(s) in the trash, this probe's token gone {}, the restored folder gone from the root {}",
                            if left == 0 && token_gone && !stray {
                                "ok"
                            } else {
                                "FAIL"
                            },
                            left,
                            token_gone,
                            !stray
                        );
                        lines.lock().expect("state").push(text);
                        let _ = shots;
                    });
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("confirm.txt"), format!("{text}\n"));
                    println!("confirm probe\n{text}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Deletes for good, deletes an endpoint and revokes a device, each one a row this probe
/// made itself and found by the id the server gave it.
///
/// The three rows this covers used to rest on `--destroy-probe`, which pressed the first
/// row of whatever list it found; that is why it was deleted rather than gated. Here the
/// fixture is made through the API first (a folder, then trashed; an endpoint; a device
/// paired by claiming a code of its own), the row about to be pressed is checked to be
/// that fixture, the sheet that opens is checked to be the one for that action by its
/// title, and the read-back is the server's list, not the window's.
#[cfg(probes)]
fn fixture_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    // Named so that nothing another run or another person made can be mistaken for it.
    let folder_name = format!("fixture-probe-folder-{stamp}");
    let endpoint_name = format!("fixture-probe-endpoint-{stamp}");
    let device_name = format!("fixture-probe-device-{stamp}");
    // Set when a precondition is not exactly what this probe made: it then presses nothing.
    let refused: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    // folder id, endpoint id, device id, device name
    let made: Arc<Mutex<(String, String, String, String)>> = Arc::new(Mutex::new((
        String::new(),
        String::new(),
        String::new(),
        String::new(),
    )));
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1000),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            if *refused.lock().expect("state") && n < 90 {
                step.set(90);
                return;
            }
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    let refused = refused.clone();
                    let folder_name = folder_name.clone();
                    let endpoint_name = endpoint_name.clone();
                    let device_name = device_name.clone();
                    std::thread::spawn(move || {
                        let folder = api.new_folder("/", &folder_name).unwrap_or_default();
                        let endpoint = api
                            .create_endpoint(
                                &endpoint_name,
                                "https://example.invalid/fixture-probe",
                                &["*".to_string()],
                            )
                            .map(|(e, _secret)| e.id)
                            .unwrap_or_default();
                        // A device is paired the way a phone pairs: ask for a code, then
                        // claim that code with a name of this run's own.
                        let device = api
                            .pair_qr()
                            .and_then(|qr| api.claim_pair(&qr.code, &device_name, "linux"))
                            .unwrap_or_default();
                        let all = !folder.is_empty() && !endpoint.is_empty() && !device.is_empty();
                        {
                            let mut m = made.lock().expect("state");
                            m.0 = folder.clone();
                            m.1 = endpoint.clone();
                            m.2 = device.clone();
                            m.3 = device_name.clone();
                        }
                        let trashed = if folder.is_empty() {
                            false
                        } else {
                            api.trash_folder(&folder).is_ok()
                        };
                        let t = api.trash().unwrap_or_default();
                        let held: Vec<String> = t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .map(|e| e.id.clone())
                            .collect();
                        // The folder has to be the only thing this probe put in the trash,
                        // and it has to be there: a purge row that is not there would pass a
                        // check that only asks "is it gone".
                        // Exactly this probe's folder, once. Not "the trash is empty":
                        // another run that stopped before it pressed leaves its own fixture
                        // behind, and refusing forever because of a stranger's row would
                        // make the probe fail for a reason that is not a defect.
                        let exact = held.iter().filter(|id| **id == folder).count() == 1;
                        lines.lock().expect("state").push(format!(
                            "{} fixtures made through the API: a folder {}, an endpoint {}, a paired device {}{}",
                            if all && exact { "ok" } else { "FAIL" },
                            trashed,
                            !endpoint.is_empty(),
                            !device.is_empty(),
                            if all && exact {
                                String::new()
                            } else {
                                format!(
                                    " (ids {:?} {:?} {:?}, trash holds {:?} - refusing to press anything)",
                                    folder, endpoint, device, held
                                )
                            }
                        ));
                        if !all || !exact {
                            *refused.lock().expect("state") = true;
                        }
                    });
                }
                1 => {
                    logic.invoke_navigate(crate::View::Trash);
                }
                2 => {
                    let rows: Vec<crate::TrashItem> = state.get_trash().iter().collect();
                    let folder = made.lock().expect("state").0.clone();
                    let index = rows.iter().position(|r| r.id == folder);
                    lines.lock().expect("state").push(format!(
                        "{} the row about to be deleted for good is this probe's folder: {} of {} row(s), index {:?}",
                        if index.is_some() { "ok" } else { "FAIL" },
                        rows.iter().filter(|r| r.id == folder).count(),
                        rows.len(),
                        index
                    ));
                    if let Some(index) = index {
                        logic.invoke_purge_item(index as i32);
                    }
                }
                3 => {
                    // Open, and this confirm rather than another one: pressing Submit on a
                    // sheet for something else is how a probe lies about what it did.
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title();
                    let still_there = {
                        let rows: Vec<crate::TrashItem> = state.get_trash().iter().collect();
                        let folder = made.lock().expect("state").0.clone();
                        rows.iter().any(|r| r.id == folder)
                    };
                    lines.lock().expect("state").push(format!(
                        "{} the delete-forever confirm is open with its own title, and nothing is gone yet: {}, \"{}\", still listed {}",
                        if open && title == "Delete forever" && still_there {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        title,
                        still_there
                    ));
                    shoot_list(&ui, &shots, "fixture-purge-confirm.png");
                    if !open || title != "Delete forever" {
                        *refused.lock().expect("state") = true;
                    } else {
                        logic.invoke_sheet_submit();
                    }
                }
                4 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        let folder = made.lock().expect("state").0.clone();
                        let t = api.trash().unwrap_or_default();
                        let gone = !t
                            .folders
                            .iter()
                            .chain(t.files.iter())
                            .any(|e| e.id == folder);
                        lines.lock().expect("state").push(format!(
                            "{} delete for good through the page: the server's trash no longer holds it {}",
                            if gone { "ok" } else { "FAIL" },
                            gone
                        ));
                    });
                }
                5 => {
                    logic.invoke_navigate(crate::View::Webhooks);
                }
                6 => {
                    let rows: Vec<crate::EndpointItem> = state.get_endpoints().iter().collect();
                    let endpoint = made.lock().expect("state").1.clone();
                    let index = rows.iter().position(|r| r.id == endpoint);
                    lines.lock().expect("state").push(format!(
                        "{} the endpoint row about to be deleted is this probe's: {} of {} row(s), index {:?}",
                        if index.is_some() { "ok" } else { "FAIL" },
                        rows.iter().filter(|r| r.id == endpoint).count(),
                        rows.len(),
                        index
                    ));
                    if let Some(index) = index {
                        logic.invoke_delete_endpoint(index as i32);
                    }
                }
                7 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title();
                    let there = {
                        let rows: Vec<crate::EndpointItem> = state.get_endpoints().iter().collect();
                        let endpoint = made.lock().expect("state").1.clone();
                        rows.iter().any(|r| r.id == endpoint)
                    };
                    lines.lock().expect("state").push(format!(
                        "{} the delete-endpoint confirm is open with its own title, and nothing is gone yet: {}, \"{}\", still listed {}",
                        if open && title == "Delete endpoint" && there {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        title,
                        there
                    ));
                    shoot_list(&ui, &shots, "fixture-endpoint-confirm.png");
                    if !open || title != "Delete endpoint" {
                        *refused.lock().expect("state") = true;
                    } else {
                        logic.invoke_sheet_submit();
                    }
                }
                8 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        let endpoint = made.lock().expect("state").1.clone();
                        let gone = !api
                            .endpoints()
                            .unwrap_or_default()
                            .iter()
                            .any(|e| e.id == endpoint);
                        lines.lock().expect("state").push(format!(
                            "{} delete endpoint through the page: the server no longer lists it {}",
                            if gone { "ok" } else { "FAIL" },
                            gone
                        ));
                    });
                }
                9 => {
                    logic.invoke_navigate(crate::View::Connect);
                }
                10 => {
                    let rows: Vec<crate::DeviceItem> = state.get_devices().iter().collect();
                    let device = made.lock().expect("state").2.clone();
                    let index = rows.iter().position(|r| r.id == device);
                    lines.lock().expect("state").push(format!(
                        "{} the device row about to be revoked is this probe's: {} of {} row(s), index {:?}",
                        if index.is_some() { "ok" } else { "FAIL" },
                        rows.iter().filter(|r| r.id == device).count(),
                        rows.len(),
                        index
                    ));
                    if let Some(index) = index {
                        logic.invoke_revoke_device(index as i32);
                    }
                }
                11 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title();
                    let detail = state.get_sheet_message();
                    let name = made.lock().expect("state").3.clone();
                    // The confirm has to say which device loses access, by name.
                    let names_it = detail.contains(&name);
                    lines.lock().expect("state").push(format!(
                        "{} the revoke-device confirm is open, with its own title and the device's name: {}, \"{}\", names it {}",
                        if open && title == "Revoke device" && names_it {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        title,
                        names_it
                    ));
                    shoot_list(&ui, &shots, "fixture-device-confirm.png");
                    if !open || title != "Revoke device" || !names_it {
                        *refused.lock().expect("state") = true;
                    } else {
                        logic.invoke_sheet_submit();
                    }
                }
                12 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.lock().expect("state").clone();
                    std::thread::spawn(move || {
                        let (_, _, device, _) = made;
                        let devices = api.devices().map(|(d, _)| d).unwrap_or_default();
                        // The server keeps the row and marks it revoked, so the read-back is
                        // that mark, not the row's absence.
                        let revoked = devices
                            .iter()
                            .find(|d| d.id == device)
                            .map(|d| d.revoked_at.is_some())
                            .unwrap_or(false);
                        lines.lock().expect("state").push(format!(
                            "{} revoke device through the page: the server has it marked revoked {}",
                            if revoked { "ok" } else { "FAIL" },
                            revoked
                        ));
                    });
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("fixtures.txt"), format!("{text}\n"));
                    println!("fixture probe\n{text}");
                    let failed = text.contains("FAIL");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
            step.set(n + 1);
        },
    );
}

/// Downloads one file of its own through its row's download button, twice, and reads what
/// lands on the disk rather than what the window says.
///
/// Hands the window a drop carrying one file, then one carrying a folder, and reads what
/// the window did with each. The OS drag gesture itself cannot be made by a headless run;
/// everything behind it can, and this is that part.
#[cfg(probes)]
fn drop_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let _ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name = format!("drop-probe-{stamp}.txt");
    let file = dir.join(&name);
    let _ = std::fs::write(&file, b"dropped by the probe\n");
    let folder = dir.join(format!("drop-probe-{stamp}-folder"));
    let _ = std::fs::create_dir_all(&folder);
    let before = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            match n {
                0 => {
                    before.set(state.get_uploads().row_count());
                    let mut transfer = slint::DataTransfer::default();
                    transfer.set_file_paths([file.clone()]);
                    let accepted = logic.invoke_can_drop(transfer.clone());
                    lines.lock().expect("state").push(format!(
                        "{} a dropped file is accepted: {}",
                        if accepted { "ok" } else { "FAIL" },
                        accepted
                    ));
                    logic.invoke_dropped_files(transfer);
                }
                1 => {
                    let rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                    let grew = rows.len() > before.get();
                    let named = rows.iter().any(|r| r.name.contains("drop-probe"));
                    lines.lock().expect("state").push(format!(
                        "{} the drop started an upload: rows {} -> {}, one of them named for the file: {}",
                        if grew && named { "ok" } else { "FAIL" },
                        before.get(),
                        rows.len(),
                        named
                    ));
                    let mut transfer = slint::DataTransfer::default();
                    transfer.set_file_paths([folder.clone()]);
                    let accepted = logic.invoke_can_drop(transfer.clone());
                    logic.invoke_dropped_files(transfer);
                    let after: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                    lines.lock().expect("state").push(format!(
                        "{} a dropped folder is not uploaded: it was accepted {} and the strip is {} rows",
                        if after.len() == rows.len() { "ok" } else { "FAIL" },
                        accepted,
                        after.len()
                    ));
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("drop.txt"), format!("{text}\n"));
                    println!("drop probe\n{text}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// The row this covers said "never exercised" for a long time, and the reason it gave named
/// a probe that downloads the export and backup archives, not a file. This one uploads a
/// file it made, presses that exact row (found by the id the server returned), checks the
/// bytes in Downloads against the bytes it uploaded, presses again, and checks that the
/// second download did not replace the first.
#[cfg(probes)]
fn save_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let name = format!("save-probe-{stamp}.txt");
    // Set when a precondition is not exactly what this probe made: it then presses nothing.
    let refused: Arc<Mutex<bool>> = Arc::new(Mutex::new(false));
    // The id the server gave the file, and the name it was uploaded under.
    let made: Arc<Mutex<(String, String)>> = Arc::new(Mutex::new((String::new(), String::new())));
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            if *refused.lock().expect("state") && n < 90 {
                step.set(90);
                return;
            }
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    let refused = refused.clone();
                    let name = name.clone();
                    let local = shots.join(&name);
                    std::thread::spawn(move || {
                        // 64 KiB of bytes with a shape, so a truncated or empty download
                        // cannot pass by matching a short file.
                        let bytes: Vec<u8> =
                            (0..64 * 1024usize).map(|i| (i % 241) as u8).collect();
                        let wrote = std::fs::write(&local, &bytes).is_ok();
                        let mut tick = |_f: f64| {};
                        match api.upload_file(&local, "/", &mut tick) {
                            Ok(report) => {
                                {
                                    let mut m = made.lock().expect("state");
                                    m.0 = report.id.clone();
                                    m.1 = name.clone();
                                }
                                let good = wrote && !report.id.is_empty();
                                lines.lock().expect("state").push(format!(
                                    "{} uploaded {} bytes as {}, {} sent and {} skipped, server id {}",
                                    if good { "ok" } else { "FAIL" },
                                    bytes.len(),
                                    name,
                                    report.sent,
                                    report.skipped,
                                    report.id
                                ));
                                if !good {
                                    *refused.lock().expect("state") = true;
                                }
                            }
                            Err(err) => {
                                lines.lock().expect("state").push(format!(
                                    "FAIL the upload did not go through: {} - refusing to press anything",
                                    err.message
                                ));
                                *refused.lock().expect("state") = true;
                            }
                        }
                    });
                }
                1 => {
                    logic.invoke_navigate(crate::View::Files);
                }
                2 => {
                    let rows: Vec<crate::FileItem> = state.get_rows().iter().collect();
                    let id = made.lock().expect("state").0.clone();
                    let index = rows.iter().position(|r| r.id == id);
                    lines.lock().expect("state").push(format!(
                        "{} the row about to be downloaded is this probe's file: {} of {} row(s), index {:?}",
                        if index.is_some() { "ok" } else { "FAIL" },
                        rows.iter().filter(|r| r.id == id).count(),
                        rows.len(),
                        index
                    ));
                    match index {
                        Some(index) => logic.invoke_download_row(index as i32),
                        None => *refused.lock().expect("state") = true,
                    }
                }
                3..=10 => {
                    let downloads = downloads_dir();
                    let first_name = made.lock().expect("state").1.clone();
                    let target = downloads.join(&first_name);
                    if target.exists() {
                        let local = shots.join(&first_name);
                        let same = match (std::fs::read(&target), std::fs::read(&local)) {
                            (Ok(a), Ok(b)) => a == b && !a.is_empty(),
                            _ => false,
                        };
                        lines.lock().expect("state").push(format!(
                            "{} the download landed in Downloads with the uploaded bytes: {}, same bytes {}",
                            if same { "ok" } else { "FAIL" },
                            target.display(),
                            same
                        ));
                        // A frame while the toast is up: the row it was pressed from, and
                        // the path the file went to, in the client's own pixels.
                        shoot_list(&ui, &shots, "save-downloaded.png");
                        // Press again: that name is now taken, so a save that overwrites
                        // would replace the file the first press wrote.
                        let rows: Vec<crate::FileItem> = state.get_rows().iter().collect();
                        let id = made.lock().expect("state").0.clone();
                        if let Some(index) = rows.iter().position(|r| r.id == id) {
                            logic.invoke_download_row(index as i32);
                        }
                        step.set(11);
                        return;
                    }
                    if n == 10 {
                        lines.lock().expect("state").push(format!(
                            "FAIL nothing landed in Downloads within seven seconds: {}",
                            target.display()
                        ));
                        *refused.lock().expect("state") = true;
                    }
                }
                11..=18 => {
                    let downloads = downloads_dir();
                    let first_name = made.lock().expect("state").1.clone();
                    let stem = first_name
                        .rsplit_once('.')
                        .map(|(s, _)| s.to_string())
                        .unwrap_or(first_name.clone());
                    let second = downloads.join(format!("{stem} (2).txt"));
                    if second.exists() {
                        let local = shots.join(&first_name);
                        let want = std::fs::read(&local).unwrap_or_default();
                        let first_kept = std::fs::read(downloads.join(&first_name))
                            .map(|b| b == want && !want.is_empty())
                            .unwrap_or(false);
                        let second_same = std::fs::read(&second)
                            .map(|b| b == want && !want.is_empty())
                            .unwrap_or(false);
                        lines.lock().expect("state").push(format!(
                            "{} the second download did not replace the first: first kept {}, second written as \"{}\" with the same bytes {}",
                            if first_kept && second_same { "ok" } else { "FAIL" },
                            first_kept,
                            second
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_default(),
                            second_same
                        ));
                        let api = ctx.api.clone();
                        let lines = lines.clone();
                        let (id, uploaded_name) = made.lock().expect("state").clone();
                        let downloads = downloads.clone();
                        std::thread::spawn(move || {
                            let trashed = api.trash_file(&id).is_ok();
                            let stem = uploaded_name
                                .rsplit_once('.')
                                .map(|(s, _)| s.to_string())
                                .unwrap_or(uploaded_name.clone());
                            let removed_first =
                                std::fs::remove_file(downloads.join(&uploaded_name)).is_ok();
                            let removed_second =
                                std::fs::remove_file(downloads.join(format!("{stem} (2).txt"))).is_ok();
                            lines.lock().expect("state").push(format!(
                                "{} cleanup: the uploaded file trashed {}, the two downloads removed {} and {}",
                                if trashed && removed_first && removed_second {
                                    "ok"
                                } else {
                                    "FAIL"
                                },
                                trashed,
                                removed_first,
                                removed_second
                            ));
                        });
                        step.set(90);
                        return;
                    }
                    if n == 18 {
                        lines.lock().expect("state").push(format!(
                            "FAIL the second download wrote nothing: no \"{}\" in Downloads",
                            second.display()
                        ));
                        *refused.lock().expect("state") = true;
                    }
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("save.txt"), format!("{text}\n"));
                    println!("save probe\n{text}");
                    let failed = text.contains("FAIL");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                    if failed {
                        std::process::exit(1);
                    }
                }
            }
            step.set(n + 1);
        },
    );
}

/// Walks the Connect phone page and the one Settings row that leaves the app: a new pairing
/// code, copying that code, refreshing the device list, and signing out and back in.
///
/// The pairing code is the interesting one, because the server makes a new code every time
/// it is asked for one, so there is nothing to read back and compare. What can be held to
/// account is that the page showed a code before the press, that the press replaced it with
/// a different one in the shape the server mints (ten upper-case hex characters), and that
/// the clipboard then holds that exact string.
#[cfg(probes)]
fn account_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let before: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let devices_on_server: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let signed_in: Arc<Mutex<Option<bool>>> = Arc::new(Mutex::new(None));
    let shots = dir.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1000),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            match n {
                0 => {
                    logic.invoke_navigate(crate::View::Connect);
                }
                1 => {
                    // What the page shows before anything is pressed, so "it changed" has
                    // something to be measured against.
                    let code = state.get_pair_code().to_string();
                    *before.lock().expect("state") = code.clone();
                    lines.lock().expect("state").push(format!(
                        "{} the page shows a pairing code before anything is pressed: {}, {} character(s)",
                        if !code.is_empty() { "ok" } else { "FAIL" },
                        !code.is_empty(),
                        code.len()
                    ));
                }
                2 => {
                    logic.invoke_new_pair_code();
                }
                3 => {
                    let code = state.get_pair_code().to_string();
                    let was = before.lock().expect("state").clone();
                    let shaped = code.len() == 10
                        && code.chars().all(|c| c.is_ascii_hexdigit())
                        && code.chars().all(|c| !c.is_ascii_lowercase());
                    lines.lock().expect("state").push(format!(
                        "{} a new code after the press: different from the old one {}, ten upper-case hex {}, has-code {}",
                        if !code.is_empty() && code != was && shaped && state.get_pair_has_code() {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        code != was,
                        shaped,
                        state.get_pair_has_code()
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("account-new-code.png"));
                        }
                    }
                    logic.invoke_copy_text(code.into());
                }
                4 => {
                    let code = state.get_pair_code().to_string();
                    let got = arboard::Clipboard::new()
                        .and_then(|mut clipboard| clipboard.get_text())
                        .unwrap_or_else(|err| format!("could not read the clipboard: {err}"));
                    lines.lock().expect("state").push(format!(
                        "{} copy the code: the clipboard holds what the page shows {}",
                        if got == code { "ok" } else { "FAIL" },
                        got == code
                    ));
                }
                5 => {
                    let api = ctx.api.clone();
                    let devices_on_server = devices_on_server.clone();
                    std::thread::spawn(move || {
                        let (devices, _) = api.devices().unwrap_or_default();
                        *devices_on_server.lock().expect("state") = devices.len();
                    });
                    logic.invoke_refresh_devices();
                }
                6 => {
                    let shown = state.get_devices().row_count();
                    let server = *devices_on_server.lock().expect("state");
                    // With no paired device a matching count only proves the list invented
                    // nothing, so the line says which of the two it was.
                    lines.lock().expect("state").push(format!(
                        "{} refresh the device list: {} row(s) against the server's {}{}",
                        if shown == server { "ok" } else { "FAIL" },
                        shown,
                        server,
                        if server == 0 {
                            " (the server has none paired, so this proves the list invents none)"
                        } else {
                            ""
                        }
                    ));
                }
                7 => {
                    logic.invoke_navigate(crate::View::Settings);
                }
                8 => {
                    logic.invoke_sign_out();
                }
                9 => {
                    let api = ctx.api.clone();
                    let signed_in = signed_in.clone();
                    let view = state.get_view();
                    lines.lock().expect("state").push(format!(
                        "{} sign out: the window is on the login page {}",
                        if view == crate::View::Login {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        view == crate::View::Login
                    ));
                    std::thread::spawn(move || {
                        *signed_in.lock().expect("state") = api.signed_in().ok();
                    });
                }
                10 => {
                    let server = *signed_in.lock().expect("state");
                    lines.lock().expect("state").push(format!(
                        "{} sign out reached the server: it says signed in is {:?}",
                        if server == Some(false) { "ok" } else { "FAIL" },
                        server
                    ));
                    // Signing back in is part of the check: a probe that left the app
                    // signed out would hand the next run a broken session. Without the
                    // password it cannot be attempted at all, and saying FAIL for a step
                    // that was never tried is a check reporting a fault that is not there.
                    // It says INCOMPLETE instead, which the wrapper refuses: a run that
                    // proves half of what it claims is not a green run either.
                    let password = std::env::var("KFILES_PROBE_PASSWORD").unwrap_or_default();
                    if password.is_empty() {
                        lines.lock().expect("state").push(
                            "INCOMPLETE sign back in: KFILES_PROBE_PASSWORD is not set, so the \
                             sign-in step was not attempted"
                                .to_string(),
                        );
                        step.set(20);
                        return;
                    }
                    state.set_username("owner".into());
                    state.set_password(password.into());
                    logic.invoke_sign_in();
                }
                11 => {
                    // Signing in is a request like any other: read the server a couple of
                    // beats later, or the read races the login and calls a good sign-in bad.
                }
                12 => {
                    let api = ctx.api.clone();
                    let signed_in = signed_in.clone();
                    std::thread::spawn(move || {
                        *signed_in.lock().expect("state") = api.signed_in().ok();
                    });
                }
                13 => {
                    let view = state.get_view();
                    let server = *signed_in.lock().expect("state");
                    lines.lock().expect("state").push(format!(
                        "{} sign back in: the window is off the login page {}, the server says signed in is {:?}",
                        if view != crate::View::Login
                            && server == Some(true)
                        {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        view != crate::View::Login,
                        server
                    ));
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("account.txt"), format!("{text}\n"));
                    println!("account probe\n{text}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// What a finished backup file turned out to be: how many bytes landed, and the entries
/// inside it with their uncompressed sizes.
#[cfg(probes)]
type BackupFile = (u64, Vec<(String, u64)>);

/// Reads the entry names and uncompressed sizes out of a zip's central directory. The
/// backup is a zip, and "a file appeared" says nothing about what is inside it.
#[cfg(probes)]
fn zip_entries(bytes: &[u8]) -> Vec<(String, u64)> {
    let mut out = Vec::new();
    if bytes.len() < 22 {
        return out;
    }
    // End of central directory: walk back over any comment to the signature.
    let mut eocd = None;
    let floor = bytes.len().saturating_sub(65_557);
    for i in (floor..bytes.len() - 4).rev() {
        if bytes[i..i + 4] == [0x50, 0x4b, 0x05, 0x06] {
            eocd = Some(i);
            break;
        }
    }
    let Some(eocd) = eocd else { return out };
    let count = u16::from_le_bytes([bytes[eocd + 10], bytes[eocd + 11]]) as usize;
    let mut at = u32::from_le_bytes([
        bytes[eocd + 16],
        bytes[eocd + 17],
        bytes[eocd + 18],
        bytes[eocd + 19],
    ]) as usize;
    for _ in 0..count {
        if at + 46 > bytes.len() || bytes[at..at + 4] != [0x50, 0x4b, 0x01, 0x02] {
            break;
        }
        let size = u32::from_le_bytes([
            bytes[at + 24],
            bytes[at + 25],
            bytes[at + 26],
            bytes[at + 27],
        ]) as u64;
        let name_len = u16::from_le_bytes([bytes[at + 28], bytes[at + 29]]) as usize;
        let extra_len = u16::from_le_bytes([bytes[at + 30], bytes[at + 31]]) as usize;
        let comment_len = u16::from_le_bytes([bytes[at + 32], bytes[at + 33]]) as usize;
        if at + 46 + name_len > bytes.len() {
            break;
        }
        let name = String::from_utf8_lossy(&bytes[at + 46..at + 46 + name_len]).to_string();
        out.push((name, size));
        at += 46 + name_len + extra_len + comment_len;
    }
    out
}

/// Walks the two Settings rows that leave the app with a file: Backup all files, which the
/// web asks about with a size and a count before it downloads anything, and the danger
/// zone's Empty trash, which is the same confirm as the Trash page's own button.
///
/// The backup is proved by what lands and what is inside it: one file, the name the page
/// promised, and entries that match the files the server holds by name and count. A file
/// appearing is not a backup.
#[cfg(probes)]
fn settings_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let lines: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let names: Vec<String> = (1..=3)
        .map(|i| format!("settings-probe-{stamp}-{i}.txt"))
        .collect();
    let made: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let estimate: Arc<Mutex<(f64, i64)>> = Arc::new(Mutex::new((0.0, 0)));
    let landed: Arc<Mutex<Option<BackupFile>>> = Arc::new(Mutex::new(None));
    let exported: Arc<Mutex<Option<BackupFile>>> = Arc::new(Mutex::new(None));
    let design_before: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let shots = dir.clone();
    let fixture_dir = dir.join("fixtures");
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let downloads = downloads_dir();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(1200),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let logic = ui.global::<Logic>();
            let state = ui.global::<State>();
            let n = step.get();
            match n {
                0 => {
                    // Three small files, so the backup this writes is small enough to open
                    // and read back here rather than a two-gigabyte surprise.
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.clone();
                    let estimate = estimate.clone();
                    let names = names.clone();
                    let fixture_dir = fixture_dir.clone();
                    std::thread::spawn(move || {
                        let _ = std::fs::create_dir_all(&fixture_dir);
                        let mut uploaded = Vec::new();
                        for name in &names {
                            let path = fixture_dir.join(name);
                            let body = format!("{name}\n").repeat(64);
                            let _ = std::fs::write(&path, body.as_bytes());
                            if api.upload_file(&path, "/", &mut |_| {}).is_ok() {
                                uploaded.push(name.clone());
                            }
                        }
                        let est = api.backup_estimate().unwrap_or((0.0, 0));
                        *estimate.lock().expect("state") = est;
                        lines.lock().expect("state").push(format!(
                            "{} {} small files uploaded, the server says a backup is {} across {} file(s)",
                            if uploaded.len() == names.len() { "ok" } else { "FAIL" },
                            uploaded.len(),
                            crate::format::format_bytes(est.0),
                            est.1
                        ));
                        *made.lock().expect("state") = uploaded;
                    });
                }
                1 => {
                    logic.invoke_navigate(crate::View::Settings);
                }
                2 => {
                    logic.invoke_backup_all();
                }
                3 => {
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title().to_string();
                    let body = state.get_sheet_message().to_string();
                    let est = *estimate.lock().expect("state");
                    let says_size = body.contains(&crate::format::format_bytes(est.0));
                    let says_count = body.contains(&format!("{} file(s)", est.1));
                    let already = downloads.join("kfiles-backup.zip").exists();
                    lines.lock().expect("state").push(format!(
                        "{} the backup confirm is open with its own title: {}, \"{}\", and it says the server's {} across {} file(s) {}",
                        if open && title == "Backup all files" && says_size && says_count {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        open,
                        title,
                        crate::format::format_bytes(est.0),
                        est.1,
                        says_size && says_count
                    ));
                    lines.lock().expect("state").push(format!(
                        "{} nothing is written to Downloads before the confirm is answered: {}",
                        if !already { "ok" } else { "FAIL" },
                        !already
                    ));
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(shots.join("settings-backup-confirm.png"));
                        }
                    }
                    logic.invoke_sheet_submit();
                }
                4 => {
                    let lines = lines.clone();
                    let landed = landed.clone();
                    let path = downloads.join("kfiles-backup.zip");
                    std::thread::spawn(move || {
                        // The archive is streamed, so give it a moment to finish.
                        for _ in 0..40 {
                            if path.exists() {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(250));
                        }
                        let got = std::fs::read(&path).ok().map(|bytes| {
                            (bytes.len() as u64, zip_entries(&bytes))
                        });
                        *landed.lock().expect("state") = got;
                        let _ = &lines;
                    });
                }
                5 => {
                    let est = *estimate.lock().expect("state");
                    let names = names.clone();
                    let made = made.lock().expect("state").clone();
                    let got = landed.lock().expect("state").clone();
                    let (size, entries) = got.unwrap_or_default();
                    let have: Vec<String> = entries
                        .iter()
                        .map(|(n, _)| n.rsplit('/').next().unwrap_or(n).to_string())
                        .collect();
                    let all_there = made.iter().all(|m| have.iter().any(|h| h == m));
                    lines.lock().expect("state").push(format!(
                        "{} one file landed, named as promised: {}, {} entry(s) inside, all {} fixture(s) by name {}",
                        if size > 0 && have.len() >= made.len() && all_there {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        size > 0,
                        have.len(),
                        made.len(),
                        all_there
                    ));
                    // Not "the same number": a zip compresses, so the size has to be in the
                    // same world as the estimate, and both numbers are printed to be judged.
                    // The estimate is content only; an archive also carries a header per entry, so
                    // an account of tiny files lands well above it. 2015 fixtures of 8.5 KB of
                    // content made a 231 KB archive, which a flat 4 KB of slack called a failure.
                    let overhead = 256.0 * have.len() as f64;
                    let close = size as f64 <= est.0 + overhead && size as f64 >= est.0 / 50.0;
                    lines.lock().expect("state").push(format!(
                        "{} the file's real size is {} against the page's estimate of {} for {} entry(s), with {} of archive headers allowed: {}",
                        if close { "ok" } else { "FAIL" },
                        crate::format::format_bytes(size as f64),
                        crate::format::format_bytes(est.0),
                        have.len(),
                        crate::format::format_bytes(overhead),
                        close
                    ));
                    let _ = names;
                }
                6 => {
                    // Clean up what the press wrote, by the path it went to, and read the
                    // folder back rather than trusting the delete call.
                    let path = downloads.join("kfiles-backup.zip");
                    let removed = std::fs::remove_file(&path).is_ok();
                    let left = path.exists();
                    lines.lock().expect("state").push(format!(
                        "{} the backup is gone from Downloads: removed {}, still there {}",
                        if removed && !left { "ok" } else { "FAIL" },
                        removed,
                        left
                    ));
                }
                7 => {
                    logic.invoke_navigate(crate::View::Settings);
                }
                8 => {
                    logic.invoke_empty_trash();
                }
                9 => {
                    // The second entry point to the same sheet: what has to match is the
                    // confirm itself, not the trash being empty afterwards.
                    let open = state.get_sheet() == crate::SheetKind::Confirm;
                    let title = state.get_sheet_title().to_string();
                    lines.lock().expect("state").push(format!(
                        "{} the danger zone's Empty trash opens the same confirm: {}, \"{}\"",
                        if open && title == "Empty trash" { "ok" } else { "FAIL" },
                        open,
                        title
                    ));
                    logic.invoke_sheet_close();
                }
                10 => {
                    // Remove the fixtures by the ids the server gave them, and read the
                    // listing back.
                    // Search for this run's own prefix instead of reading the default listing. The
                    // listing stops at 2000 rows and the fixture holds 2012, and a name beginning
                    // "settings-probe" sorts after every one of them: the old cleanup looked in a
                    // page that never held the fixtures, removed nothing, and reported ok because
                    // it counted zero leftovers in it. Three files stayed in the account each run.
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let made = made.lock().expect("state").clone();
                    let prefix = format!("settings-probe-{stamp}-");
                    std::thread::spawn(move || {
                        let found = api
                            .list("/", &prefix, "name", "asc")
                            .map(|l| l.files)
                            .unwrap_or_default();
                        let mut gone = 0;
                        for row in &found {
                            if api.trash_file(&row.id).is_ok() && api.purge(&row.id).is_ok() {
                                gone += 1;
                            }
                        }
                        let left = api
                            .list("/", &prefix, "name", "asc")
                            .map(|l| l.files.len())
                            .unwrap_or(99);
                        lines.lock().expect("state").push(format!(
                            "{} cleanup: {} of {} fixture(s) found by name and removed, {} left in the search",
                            if left == 0 && gone == made.len() { "ok" } else { "FAIL" },
                            gone,
                            made.len(),
                            left
                        ));
                    });
                }
                11 => {
                    // Export all has no estimate and no confirm on the web either: it is a
                    // plain link with a download attribute (settings.ts:204), so the press is
                    // supposed to start the file, and what is checked is what comes out.
                    logic.invoke_export_all();
                }
                12 => {
                    let exported = exported.clone();
                    let path = downloads.join("kfiles-export.zip");
                    std::thread::spawn(move || {
                        for _ in 0..40 {
                            if path.exists() {
                                break;
                            }
                            std::thread::sleep(std::time::Duration::from_millis(250));
                        }
                        let got = std::fs::read(&path)
                            .ok()
                            .map(|bytes| (bytes.len() as u64, zip_entries(&bytes)));
                        *exported.lock().expect("state") = got;
                    });
                }
                13 => {
                    let got = exported.lock().expect("state").clone().unwrap_or_default();
                    let (size, entries) = got;
                    let names: Vec<String> = entries.iter().map(|(n, _)| n.clone()).collect();
                    let has_json = names.iter().any(|n| n.ends_with(".json"));
                    let has_csv = names.iter().any(|n| n.ends_with(".csv"));
                    lines.lock().expect("state").push(format!(
                        "{} the export landed with {} entry(s), a .json {} and a .csv {}: {}",
                        if size > 0 && has_json && has_csv {
                            "ok"
                        } else {
                            "FAIL"
                        },
                        names.len(),
                        has_json,
                        has_csv,
                        names.join(", ")
                    ));
                    let path = downloads.join("kfiles-export.zip");
                    let removed = std::fs::remove_file(&path).is_ok();
                    let left = path.exists();
                    lines.lock().expect("state").push(format!(
                        "{} the export is gone from Downloads: removed {}, still there {}",
                        if removed && !left { "ok" } else { "FAIL" },
                        removed,
                        left
                    ));
                }
                14 => {
                    // The design switch is the one Settings row whose save was still
                    // unwatched: the frame showed the choice, nothing showed it reached the
                    // server. Press it, read the server back, put it back.
                    let api = ctx.api.clone();
                    let design_before = design_before.clone();
                    std::thread::spawn(move || {
                        let before = api.me().map(|m| m.settings.design).unwrap_or_default();
                        *design_before.lock().expect("state") = before;
                    });
                }
                15 => {
                    let before = design_before.lock().expect("state").clone();
                    let next = if before == "trove" { "ink" } else { "trove" };
                    lines.lock().expect("state").push(format!(
                        "{} the server's design before the press is \"{}\"",
                        if !before.is_empty() { "ok" } else { "FAIL" },
                        before
                    ));
                    logic.invoke_set_design(next.into());
                }
                16 => {
                    let api = ctx.api.clone();
                    let lines = lines.clone();
                    let design_before = design_before.clone();
                    std::thread::spawn(move || {
                        let before = design_before.lock().expect("state").clone();
                        let next = if before == "trove" { "ink" } else { "trove" };
                        let after = api.me().map(|m| m.settings.design).unwrap_or_default();
                        lines.lock().expect("state").push(format!(
                            "{} the design switch reached the server: it says \"{}\" after pressing \"{}\"",
                            if after == next { "ok" } else { "FAIL" },
                            after,
                            next
                        ));
                        // Put it back, and read that back too: a probe that leaves the
                        // owner's design changed has moved something it was only reading.
                        let _ = api.save_settings(&serde_json::json!({ "design": before }));
                        let restored = api.me().map(|m| m.settings.design).unwrap_or_default();
                        lines.lock().expect("state").push(format!(
                            "{} the design is back where it was: server says \"{}\"",
                            if restored == before { "ok" } else { "FAIL" },
                            restored
                        ));
                    });
                }
                _ => {
                    let text = lines.lock().expect("state").join("\n");
                    let _ = std::fs::write(dir.join("settings.txt"), format!("{text}\n"));
                    println!("settings probe\n{text}");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Presses Escape at the menus and says whether each one closed.
///
/// The two things that make this a check rather than a picture: it asserts the menu is open
/// before it presses, so "it is gone afterwards" cannot pass on a menu that never opened;
/// and it sends the same key with nothing open, so the key press is shown to be the cause
/// rather than something else that happened between the two reads.
#[cfg(probes)]
/// Listen-only mode: reports every key and focus change the controls publish, and presses
/// nothing itself. Real input comes from outside (xdotool), which is the only way to tell a
/// broken app from a probe whose own dispatch never reaches the focused item.
#[cfg(probes)]
fn keys_listen(ui: &AppWindow, dir: PathBuf, seconds: u64) {
    let _ = std::fs::create_dir_all(&dir);
    let start = ui.global::<State>().get_grid();
    {
        let seen = std::rc::Rc::new(std::cell::RefCell::new(Vec::<String>::new()));
        let events = seen.clone();
        ui.global::<crate::Probe>().on_focus(move |name| {
            let line = format!("focus {}", name);
            println!("{line}");
            events.borrow_mut().push(line);
        });
        ui.global::<crate::Probe>().on_key(move |text| {
            let line = format!("key {:?}", text);
            println!("{line}");
            seen.borrow_mut().push(line);
        });
    }
    let weak = ui.as_weak();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let shot = std::rc::Rc::new(std::cell::Cell::new(false));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(seconds);
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(400),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let now = ui.global::<State>().get_grid();
            // A picture the moment the view changes. The log line says a key arrived; this
            // says what it did, which is the part a key log cannot show.
            if now != start && !shot.replace(true) {
                shoot_list(&ui, &dir, "keys-grid.png");
                println!("grid changed to: {}", now);
            }
            if std::time::Instant::now() >= deadline {
                println!("grid at the end: {}", now);
                stopper.stop();
                slint::quit_event_loop().ok();
            }
        },
    );
}

#[cfg(probes)]
fn keys_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    // Every control that takes focus says its name; this is the order a keyboard user
    // would meet them in.
    let focused: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    {
        let events = focused.clone();
        ui.global::<crate::Probe>()
            .on_focus(move |name| events.borrow_mut().push(name.to_string()));
        let keys = focused.clone();
        ui.global::<crate::Probe>()
            .on_key(move |text| keys.borrow_mut().push(format!("key:{text}")));
    }
    let step = std::cell::Cell::new(0usize);
    let lines: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let failures = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let escape = |ui: &AppWindow| {
        ui.window()
            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                text: "\u{001b}".into(),
            });
    };
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(350),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let record = |ok: bool, line: String| {
                if !ok {
                    failures.set(failures.get() + 1);
                }
                lines
                    .borrow_mut()
                    .push(format!("{} {}", if ok { "ok" } else { "FAIL" }, line));
            };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<Logic>().invoke_navigate(crate::View::Files);
                }
                1 => {
                    state.set_sort_menu_open(true);
                }
                2 => {
                    // Asserted open first: a check that only looks afterwards passes when
                    // the menu never opened.
                    record(
                        state.get_sort_menu_open(),
                        format!(
                            "sort menu open before Escape: {}",
                            state.get_sort_menu_open()
                        ),
                    );
                    escape(&ui);
                }
                3 => {
                    record(
                        !state.get_sort_menu_open(),
                        format!(
                            "sort menu closed by Escape: {}",
                            !state.get_sort_menu_open()
                        ),
                    );
                }
                4 => {
                    state.set_nav_menu_open(true);
                }
                5 => {
                    record(
                        state.get_nav_menu_open(),
                        format!("nav menu open before Escape: {}", state.get_nav_menu_open()),
                    );
                    escape(&ui);
                }
                6 => {
                    record(
                        !state.get_nav_menu_open(),
                        format!("nav menu closed by Escape: {}", !state.get_nav_menu_open()),
                    );
                }
                7 => {
                    // The control: the same key, nothing open. Nothing may change, and the
                    // page stays where it was.
                    let view_before = state.get_view();
                    escape(&ui);
                    record(
                        !state.get_sort_menu_open() && !state.get_nav_menu_open(),
                        "Escape with no menu open changed nothing".to_string(),
                    );
                    record(
                        state.get_view() == view_before,
                        "Escape with no menu open left the view alone".to_string(),
                    );
                }
                8 => {
                    focused.borrow_mut().clear();
                    for _ in 0..16 {
                        ui.window()
                            .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                                text: "\t".into(),
                            });
                    }
                }
                9 => {
                    // The lines are "focus:<name>" and "blur:<name>". The name is what
                    // matters and a blur is not a control reached - the first run of this
                    // probe counted empty *lines* and so passed a control with no name.
                    let all = focused.borrow().clone();
                    let order: Vec<String> = all
                        .iter()
                        .filter_map(|line| line.strip_prefix("focus:").map(|n| n.to_string()))
                        .collect();
                    record(
                        order.len() >= 5,
                        format!(
                            "tab reached controls: {} of {} events were a control taking focus",
                            order.len(),
                            all.len()
                        ),
                    );
                    let unnamed = order.iter().filter(|n| n.trim().is_empty()).count();
                    record(
                        unnamed == 0,
                        format!("every control reached has a name: {} unnamed", unnamed),
                    );
                    let mut seen: Vec<String> = Vec::new();
                    let mut twice: Vec<String> = Vec::new();
                    for name in &order {
                        if seen.contains(name) {
                            twice.push(name.clone());
                        } else {
                            seen.push(name.clone());
                        }
                    }
                    record(
                        twice.is_empty(),
                        format!("no control reached twice: {:?}", twice),
                    );
                    // The rail is a block: once the order has left it for the page, it must
                    // not come back to it.
                    let rail = [
                        "Files",
                        "Shares",
                        "Webhooks",
                        "Connect phone",
                        "Trash",
                        "Settings",
                    ];
                    let mut left_rail = false;
                    let mut jumped_back = false;
                    for name in &order {
                        if rail.contains(&name.as_str()) {
                            if left_rail {
                                jumped_back = true;
                            }
                        } else {
                            left_rail = true;
                        }
                    }
                    record(
                        !jumped_back,
                        "the order leaves the rail and does not return to it".to_string(),
                    );
                    lines
                        .borrow_mut()
                        .push(format!("order: {}", order.join(" -> ")));
                }
                10 => {
                    // Activation is not tested here, and cannot be: a synthetic key
                    // dispatched into the window does not reach the focused item - only
                    // Tab does, because the window handles Tab itself. This probe covers
                    // the tree: order, names, repeats, the rail block, Escape. Enter and
                    // Space are tested with real input by `scripts/keys-real.sh`.
                    record(
                        true,
                        "activation is tested by scripts/keys-real.sh, not here".to_string(),
                    );
                }
                _ => {
                    let mut text = lines.borrow().join("\n");
                    if !text.is_empty() {
                        text.push('\n');
                    }
                    let _ = std::fs::write(dir.join("keys.txt"), &text);
                    println!(
                        "keys probe: {} failure(s)\n{}",
                        failures.get(),
                        lines.borrow().join("\n")
                    );
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Opens the destinations menu, photographs it, and measures where it drew. Behind
/// --nav-probe. The menu only exists below 700, so the caller runs this at a narrow size.
///
/// The verdict is a rectangle, not a frame. Comparing whole frames, or the largest card in
/// one, reported a change at 800x600 where the menu does not exist at all, which is a pass
/// that proves nothing. Two frames taken either side of the press, differenced pixel by
/// pixel, give the box the menu actually drew in, and that box is what the verdict prints.
#[cfg(probes)]
fn nav_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let closed: Arc<Mutex<Option<image::RgbaImage>>> = Arc::new(Mutex::new(None));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(600),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            let grab = |ui: &AppWindow, name: &str| -> Option<image::RgbaImage> {
                let buffer = ui.window().take_snapshot().ok()?;
                let image = image::RgbaImage::from_raw(
                    buffer.width(),
                    buffer.height(),
                    buffer.as_bytes().to_vec(),
                )?;
                let _ = image.save(dir.join(name));
                Some(image)
            };
            if n == 0 {
                // Which page the menu is opened on. Every page draws the button that opens
                // it at a narrow width now, so the frame that matters is one per page: the
                // page, its button, and the menu that button opens.
                use crate::View;
                let page = std::env::var("KF_NAV_PAGE").unwrap_or_default();
                let view = match page.as_str() {
                    "shares" => View::Shares,
                    "trash" => View::Trash,
                    "webhooks" => View::Webhooks,
                    "connect" => View::Connect,
                    "settings" => View::Settings,
                    _ => View::Files,
                };
                ui.global::<Logic>().invoke_navigate(view);
            } else if n == 1 {
                *closed.lock().expect("state") = grab(&ui, "nav-page.png");
            } else if n == 2 {
                // KF_NAV_SKIP_PRESS leaves the menu shut, so the check can be seen to fail:
                // two identical frames are exactly what a menu that never drew would give.
                if std::env::var("KF_NAV_SKIP_PRESS").is_err() {
                    ui.global::<State>().set_nav_menu_open(true);
                }
            } else if n >= 3 {
                let open = ui.global::<State>().get_nav_menu_open();
                let after = grab(&ui, "nav-menu.png");
                let before = closed.lock().expect("state").take();
                let verdict = match (before, after) {
                    (Some(before), Some(after))
                        if before.dimensions() == after.dimensions() => {
                        let (w, h) = before.dimensions();
                        let (mut x0, mut y0, mut x1, mut y1, mut changed) =
                            (w as i64, h as i64, -1i64, -1i64, 0u64);
                        for y in 0..h {
                            for x in 0..w {
                                if before.get_pixel(x, y) != after.get_pixel(x, y) {
                                    changed += 1;
                                    x0 = x0.min(x as i64);
                                    y0 = y0.min(y as i64);
                                    x1 = x1.max(x as i64);
                                    y1 = y1.max(y as i64);
                                }
                            }
                        }
                        if changed == 0 {
                            format!(
                                "FAIL the menu is open ({}) and the frame is identical: nothing was drawn between the press and the capture",
                                open
                            )
                        } else {
                            let box_w = x1 - x0 + 1;
                            let box_h = y1 - y0 + 1;
                            let big_enough = box_w >= 100 && box_h >= 60;
                            format!(
                                "{} the menu is open ({}) and it changed {} pixel(s) inside a {}x{} box at ({}, {}) in a {}x{} frame",
                                // A FAIL line has to start with FAIL: the wrapper reads that
                                // word at the start of a line to set the run's exit status, and a
                                // verdict hidden behind a prefix left the run green.
                                if open && big_enough { "nav probe: ok" } else { "FAIL nav probe:" },
                                open,
                                changed,
                                box_w,
                                box_h,
                                x0,
                                y0,
                                w,
                                h
                            )
                        }
                    }
                    (Some(before), Some(after)) => format!(
                        "FAIL the two frames are different sizes, {}x{} before and {}x{} after",
                        before.width(),
                        before.height(),
                        after.width(),
                        after.height()
                    ),
                    _ => "FAIL a frame could not be captured".to_string(),
                };
                eprintln!("{verdict}");
                stopper.stop();
                slint::quit_event_loop().ok();
            }
            step.set(n + 1);
        },
    );
}

/// Photographs the download card while a folder zip is running. Behind --zip-shot; no
/// normal launch reaches it. A 400 MB folder crosses localhost in about a second, so the
/// window is photographed every 150 ms and every frame is kept: the one that matters is
/// the frame where the card is on screen with bytes counted and the transfer still going.
#[cfg(probes)]
fn zip_shot(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf, folder: String) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(150),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            if n == 0 {
                ui.global::<Logic>().invoke_navigate(crate::View::Files);
            } else if n == 2 {
                // The id is not known until the folder is listed, and that call is a
                // round trip, so it happens off the UI thread.
                let api = ctx.api.clone();
                let folder = folder.clone();
                let ui2 = ui.as_weak();
                let ctx2 = ctx.clone();
                std::thread::spawn(move || {
                    if let Ok(listing) = api.list(&folder, "", "name", "asc") {
                        if let Some(found) = listing.folder {
                            let _ = slint::invoke_from_event_loop(move || {
                                if let Some(ui) = ui2.upgrade() {
                                    zip_download(&ui, &ctx2, found.id.clone(), found.name.clone());
                                }
                            });
                        }
                    }
                });
            } else if n >= 3 {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join(format!("shot-{:02}.png", n)));
                    }
                }
                if n >= 24 {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Open the preview sheet on the first file and photograph it. Behind a flag no normal
/// launch reaches, like the other probes: the sheet has to be looked at, not described.
#[cfg(probes)]
fn preview_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    // The probe brings the file it previews. The fixture is 2012 cap*.bin files, none of them
    // an image and none text, so the probe used to open preview on whatever row index 0 happened
    // to be and report "kind none" about a file with nothing to preview: a red that named the
    // fixture, not the app. Its own folder also keeps it inside the listing, which stops at 2000.
    const DEST: &str = "0-preview-probe";
    const FILE: &str = "0-preview-probe.txt";
    const PICTURE: &str = "0-preview-probe.png";
    const LINE: &str = "the preview probe wrote this line";
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let waited = std::cell::Cell::new(0u32);
    const TICKS: u32 = 12;
    let made: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));
    let ctx = ctx.clone();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let cleanup = {
        let api = ctx.api.clone();
        let made = made.clone();
        std::rc::Rc::new(move || {
            let api = api.clone();
            let id = made.lock().expect("state").clone();
            std::thread::spawn(move || {
                if let Some(id) = id {
                    let _ = api.trash_folder(&id);
                    let _ = api.purge(&id);
                }
                let _ = slint::invoke_from_event_loop(|| {
                    slint::quit_event_loop().ok();
                });
            });
        })
    };
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    let api = ctx.api.clone();
                    let made = made.clone();
                    std::thread::spawn(move || {
                        if let Ok(id) = api.new_folder("/", DEST) {
                            *made.lock().expect("state") = Some(id);
                        }
                        let local = std::env::temp_dir().join(FILE);
                        let body = format!("{LINE}\nsecond line, written by the probe\n");
                        let _ = std::fs::write(&local, body.as_bytes());
                        let mut tick = |_done: f64| {};
                        let _ = api.upload_file(&local, &format!("/{DEST}"), &mut tick);
                        let _ = std::fs::remove_file(&local);
                        // A picture too, at a size the probe can name: four by three, every
                        // pixel a different colour, so a decoder that drops a row shows up.
                        let shot = std::env::temp_dir().join(PICTURE);
                        let mut pixels = image::RgbaImage::new(4, 3);
                        for (x, y, pixel) in pixels.enumerate_pixels_mut() {
                            *pixel = image::Rgba([(x * 60) as u8, (y * 80) as u8, 40, 255]);
                        }
                        if pixels.save(&shot).is_ok() {
                            let _ = api.upload_file(&shot, &format!("/{DEST}"), &mut tick);
                            let _ = std::fs::remove_file(&shot);
                        }
                    });
                }
                1 => {
                    ui.global::<Logic>()
                        .invoke_open_folder(format!("/{DEST}").into());
                }
                2 => {
                    let rows = ui.global::<State>().get_rows();
                    match rows.iter().position(|r| r.name == FILE) {
                        Some(index) => ui.global::<Logic>().invoke_open_preview(index as i32),
                        None => {
                            waited.set(waited.get() + 1);
                            if waited.get() >= TICKS {
                                println!(
                                    "FAIL the file the probe uploaded never appeared in its own folder after {} s: {} row(s) there",
                                    TICKS * 800 / 1000,
                                    rows.row_count()
                                );
                                stopper.stop();
                                cleanup();
                                return;
                            }
                            ui.global::<Logic>()
                                .invoke_open_folder(format!("/{DEST}").into());
                            return;
                        }
                    }
                }
                3 => {
                    let state = ui.global::<State>();
                    let kind = state.get_preview_kind().to_string();
                    let text = state.get_preview_text().to_string();
                    let open = state.get_sheet() == crate::SheetKind::Preview;
                    let first = text.lines().next().unwrap_or("").to_string();
                    let holds = kind == "text" && !text.is_empty() && text != "Loading…";
                    println!(
                        "{} the preview sheet is open with the file's text in it: kind \"{}\", {} character(s), first line {:?}, and it is the line the probe wrote: {}",
                        if open && holds && first == LINE { "ok" } else { "FAIL" },
                        kind,
                        text.chars().count(),
                        first,
                        first == LINE
                    );
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(dir.join("preview-probe.png"));
                        }
                    }
                    ui.global::<Logic>().invoke_sheet_close();
                }
                4 => {}
                5 => {
                    let rows = ui.global::<State>().get_rows();
                    match rows.iter().position(|r| r.name == PICTURE) {
                        Some(index) => ui.global::<Logic>().invoke_open_preview(index as i32),
                        None => {
                            waited.set(waited.get() + 1);
                            if waited.get() >= TICKS {
                                println!(
                                    "FAIL the picture the probe uploaded never appeared in its own folder after {} s: {} row(s) there",
                                    TICKS * 800 / 1000,
                                    rows.row_count()
                                );
                                stopper.stop();
                                cleanup();
                                return;
                            }
                            ui.global::<Logic>()
                                .invoke_open_folder(format!("/{DEST}").into());
                            return;
                        }
                    }
                }
                6 => {}
                _ => {
                    let state = ui.global::<State>();
                    let kind = state.get_preview_kind().to_string();
                    let picture = state.get_preview_image().size();
                    let open = state.get_sheet() == crate::SheetKind::Preview;
                    let right_size = picture.width == 4 && picture.height == 3;
                    println!(
                        "{} the preview sheet is open with a picture in it: kind \"{}\", {}x{} for the {}x{} the probe uploaded",
                        if open && kind == "image" && right_size { "ok" } else { "FAIL" },
                        kind,
                        picture.width,
                        picture.height,
                        4,
                        3
                    );
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(dir.join("preview-probe-picture.png"));
                        }
                    }
                    stopper.stop();
                    cleanup();
                }
            }
            step.set(n + 1);
        },
    );
}

#[cfg(probes)]
fn select_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(800),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            if n == 0 {
                ui.global::<Logic>().invoke_toggle_row(0);
            } else {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join("select-mixed.png"));
                    }
                }
                    let state = ui.global::<State>();
                    let selected = state.get_selected_count();
                    let files = state.get_selected_files();
                    let folders = state.get_selected_folders();
                    println!(
                        "{} the ticked rows are counted: {} selected ({} file(s), {} folder(s)) of {} row(s)",
                        if selected > 0 && files + folders == selected { "ok" } else { "FAIL" },
                        selected,
                        files,
                        folders,
                        state.get_rows().row_count()
                    );
                stopper.stop();
                slint::quit_event_loop().ok();
            }
            step.set(n + 1);
        },
    );
}

/// Run a search that matches nothing and photograph the answer, then clear it and
/// photograph the cleared field. `State.query` is set the way the field sets it.
#[cfg(probes)]
fn search_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let before = std::cell::Cell::new(0u64);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(900),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            let shot = |name: &str| {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(dir.join(name));
                    }
                }
            };
            match n {
                0 => {
                    // Typed one character at a time, the way a person types it.
                    before.set(LIST_REQUESTS.load(std::sync::atomic::Ordering::Relaxed));
                    for (i, ch) in "zebra".char_indices() {
                        let typed = &"zebra"[..=i];
                        ui.global::<State>().set_query(typed.into());
                        ui.global::<Logic>().invoke_search(typed.into());
                        let _ = ch;
                    }
                }
                1 => {
                    let made =
                        LIST_REQUESTS.load(std::sync::atomic::Ordering::Relaxed) - before.get();
                    eprintln!(
                        "search probe: typing 5 characters made {} listing request(s)",
                        made
                    );
                    shot("search-no-results.png");
                }
                _ => {
                    shot("search-cleared.png");
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

/// Visit every screen and photograph it twice: once while its request is still out, and
/// once after the answer has actually landed. The second shot waits for the loading state
/// to change rather than for a fixed number of seconds: a shot taken on a timer measures
/// the timer, not the screen, and a frame that claims to show the loaded state has to be
/// one where the client says it is loaded. Run it against `scripts/slow-server.py`.
#[cfg(probes)]
fn slow_walk(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let views: [(View, &str); 5] = [
        (View::Shares, "shares"),
        (View::Webhooks, "webhooks"),
        (View::Connect, "connect"),
        (View::Trash, "trash"),
        (View::Settings, "settings"),
    ];
    // 0 = navigate, 1 = photograph while the request is out, 2 = wait for the answer.
    let index = std::cell::Cell::new(0usize);
    let phase = std::cell::Cell::new(0usize);
    let waited = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let i = index.get();
            if i >= views.len() {
                stopper.stop();
                slint::quit_event_loop().ok();
                return;
            }
            let (view, name) = views[i];
            let shot = |file: &str| {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(out.join(file));
                    }
                }
            };
            let state = ui.global::<State>();
            match phase.get() {
                0 => {
                    ui.global::<Logic>().invoke_navigate(view);
                    phase.set(1);
                }
                1 => {
                    eprintln!(
                        "slow walk: {} while its request is out: loading={} error={:?}",
                        name,
                        state.get_list_loading(),
                        state.get_load_error().to_string()
                    );
                    shot(&format!("{name}-waiting.png"));
                    phase.set(2);
                    waited.set(0);
                }
                _ => {
                    let ticks = waited.get() + 1;
                    waited.set(ticks);
                    let loading = state.get_list_loading();
                    // 40 ticks is 20 s: long enough for any answer, short enough that a
                    // screen that never stops loading is named instead of waited on.
                    if !loading || ticks >= 40 {
                        eprintln!(
                            "slow walk: {} after the answer: loading={} error={:?}{}",
                            name,
                            loading,
                            state.get_load_error().to_string(),
                            if loading {
                                " (never stopped loading)"
                            } else {
                                ""
                            }
                        );
                        shot(&format!("{name}-loaded.png"));
                        index.set(i + 1);
                        phase.set(0);
                    }
                }
            }
        },
    );
}

/// Press the token sheet's button twice, the way a person does when nothing seems to
/// happen, and count what the server holds afterwards. The point is the count: a second
/// press that creates a second token leaves a person with a device they cannot pair.
/// Only the ids this probe made are deleted, and they are the ids the server returned.
#[cfg(probes)]
fn token_double_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let before: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            let shot = |file: &str| {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(out.join(file));
                    }
                }
            };
            match n {
                0 => {
                    let ids: Vec<String> = ctx
                        .api
                        .tokens()
                        .map(|list| list.iter().map(|t| t.id.clone()).collect())
                        .unwrap_or_default();
                    *before.lock().expect("state") = ids;
                    ui.global::<Logic>().invoke_new_token();
                }
                1 => {
                    ui.global::<Logic>().invoke_sheet_submit();
                    let working = ui.global::<State>().get_sheet_checking();
                    ui.global::<Logic>().invoke_sheet_submit();
                    eprintln!(
                        "token probe: after the first press the sheet was {}",
                        if working {
                            "working, so the second press has nothing to do"
                        } else {
                            "idle, so the second press went out as a second request"
                        }
                    );
                    shot("token-pressed.png");
                }
                14 => {
                    let after = ctx.api.tokens().unwrap_or_default();
                    let baseline = before.lock().expect("state").clone();
                    let made: Vec<String> = after
                        .iter()
                        .filter(|t| !baseline.contains(&t.id))
                        .map(|t| t.id.clone())
                        .collect();
                    eprintln!(
                        "token probe: two presses made {} token(s) ({} before, {} after)",
                        made.len(),
                        baseline.len(),
                        after.len()
                    );
                    for id in &made {
                        let _ = ctx.api.delete_token(id);
                    }
                    eprintln!(
                        "token probe: deleted the {} token(s) this probe made, by id",
                        made.len()
                    );
                    shot("token-after.png");
                }
                15 => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// Press the Files screen's buttons twice, half a second apart, and count the requests that
/// actually went out. Those buttons close their sheet before the request, which looks like a
/// guard; a closed sheet only means there is nothing left to press a second time, and this
/// probe says whether that is true of each one. Run it against `scripts/slow-server.py`, where
/// the two presses are 3 seconds inside the same answer.
#[cfg(probes)]
fn press_double_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let mark = std::cell::Cell::new(0u64);
    let mark_at = std::cell::Cell::new(0usize);
    let before: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let n = step.get();
            let shot = |file: &str| {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(out.join(file));
                    }
                }
            };
            let sent = || crate::api::REQUESTS.load(std::sync::atomic::Ordering::Relaxed);
            // What those requests were, so a count can be read rather than guessed at.
            let since = |from: usize| -> String {
                let log = crate::api::SENT
                    .lock()
                    .map(|l| l.clone())
                    .unwrap_or_default();
                log.iter()
                    .skip(from)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            let seen = || crate::api::SENT.lock().map(|l| l.len()).unwrap_or(0);
            match n {
                0 => {
                    // Wait for a listing before pressing anything: a press on an empty list
                    // measures nothing.
                    if state.get_list_loading() {
                        return;
                    }
                    let ids = ctx
                        .api
                        .list("/", "", "name", "asc")
                        .map(|l| l.files.iter().map(|f| f.id.clone()).collect())
                        .unwrap_or_default();
                    *before.lock().expect("state") = ids;
                    mark.set(sent());
                    mark_at.set(seen());
                    ui.global::<Logic>().invoke_download_row(0);
                    ui.global::<Logic>().invoke_download_row(0);
                    shot("press-download.png");
                }
                10 => {
                    eprintln!(
                        "press probe: download pressed twice sent {} request(s): {}",
                        sent() - mark.get(),
                        since(mark_at.get())
                    );
                    mark.set(sent());
                    mark_at.set(seen());
                    ui.global::<Logic>().invoke_zip_folder();
                    ui.global::<Logic>().invoke_zip_folder();
                }
                20 => {
                    eprintln!(
                        "press probe: zip pressed twice sent {} request(s): {}",
                        sent() - mark.get(),
                        since(mark_at.get())
                    );
                    mark.set(sent());
                    mark_at.set(seen());
                    // The trash button opens a sheet, so the second press is of the sheet's
                    // own button: that is where a double press would double-send.
                    ui.global::<Logic>().invoke_trash_row(0);
                }
                21 => {
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                    shot("press-trash.png");
                }
                30 => {
                    eprintln!(
                        "press probe: the trash confirm pressed twice sent {} request(s): {}",
                        sent() - mark.get(),
                        since(mark_at.get())
                    );
                    // Only the files this probe made are deleted, and only by the ids the
                    // server returned.
                    let baseline = before.lock().expect("state").clone();
                    let after = match ctx.api.list("/", "", "name", "asc") {
                        Ok(listing) => listing.files,
                        Err(_) => Vec::new(),
                    };
                    let made: Vec<String> = after
                        .iter()
                        .filter(|f| !baseline.contains(&f.id))
                        .map(|f| f.id.clone())
                        .collect();
                    for id in &made {
                        let _ = ctx.api.purge(id);
                    }
                    eprintln!(
                        "press probe: deleted the {} file(s) this probe made, by id",
                        made.len()
                    );
                }
                31 => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// Stop the zip worker on purpose and watch the button come back. A button that stays
/// disabled after a worker dies is a screen a person cannot get out of, and the fix for it
/// is only worth having if it can be seen working.
#[cfg(probes)]
fn zip_stop_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let n = step.get();
            let shot = |file: &str| {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(out.join(file));
                    }
                }
            };
            match n {
                0 => {
                    if state.get_list_loading() {
                        return;
                    }
                    ZIP_STOP_ON_PURPOSE.store(true, std::sync::atomic::Ordering::SeqCst);
                    ui.global::<Logic>().invoke_zip_folder();
                }
                1 => {
                    eprintln!(
                        "zip stop probe: while the worker is alive, the button is {}",
                        if state.get_file_busy() {
                            "disabled"
                        } else {
                            "enabled, so it never claimed the work"
                        }
                    );
                    shot("zip-stop-working.png");
                }
                14 => {
                    ZIP_STOP_ON_PURPOSE.store(false, std::sync::atomic::Ordering::SeqCst);
                    let rows = state.get_uploads();
                    let strip = rows
                        .row_data(0)
                        .map(|r| format!("{} / {}", r.detail, r.state))
                        .unwrap_or_else(|| "nothing".to_string());
                    eprintln!(
                        "zip stop probe: after the worker died, the button is {} and the strip says {}",
                        if state.get_file_busy() {
                            "still disabled (stuck)"
                        } else {
                            "enabled again"
                        },
                        strip
                    );
                    shot("zip-stop-after.png");
                }
                15 => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// The same double-press count as `--press-double-probe`, on the actions that change
/// something: rename, move, revoke a share, delete a webhook endpoint. Disposable server only:
/// every one of these changes what the server holds.
///
/// It refuses rather than reporting a number when the sheet it is about to press is not open.
/// A probe that measures nothing and prints zero is indistinguishable from a button that sends
/// nothing, which is how two of these read the first time: the server had no shares and no
/// endpoints, the confirm sheets never opened, and the count was reported anyway. Now a missing
/// sheet is a failure with a non-zero exit.
#[cfg(probes)]
fn press_audit_probe(ui: &AppWindow, ctx: &Arc<Ctx>, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let step = std::cell::Cell::new(0usize);
    let mark: Arc<Mutex<usize>> = Arc::new(Mutex::new(0));
    let made_share: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let made_endpoint: Arc<Mutex<String>> = Arc::new(Mutex::new(String::new()));
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let n = step.get();
            let since = |from: usize| -> String {
                let log = crate::api::SENT.lock().map(|l| l.clone()).unwrap_or_default();
                log.iter().skip(from).cloned().collect::<Vec<_>>().join(", ")
            };
            let seen = || crate::api::SENT.lock().map(|l| l.len()).unwrap_or(0);
            // The sheet has to be there before a press means anything.
            let require = |want: crate::SheetKind, what: &str| {
                if state.get_sheet() != want {
                    eprintln!(
                        "press audit: FAIL the {} sheet never opened, so nothing was pressed - no count is reported",
                        what
                    );
                    std::process::exit(1);
                }
            };
            match n {
                0 => {
                    if state.get_list_loading() {
                        return;
                    }
                    // Seed what the two confirm sheets need to exist, so their buttons have
                    // something to act on.
                    if let Ok(listing) = ctx.api.list("/", "", "name", "asc") {
                        if let Some(file) = listing.files.first() {
                            if let Ok(share) = ctx.api.create_share(&file.id, None, "") {
                                *made_share.lock().expect("state") = share.id.clone();
                            }
                        }
                    }
                    if let Ok((endpoint, _secret)) = ctx.api.create_endpoint(
                        "probe endpoint",
                        "https://example.com/probe",
                        &["*".to_string()],
                    ) {
                        *made_endpoint.lock().expect("state") = endpoint.id.clone();
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_rename_row(0);
                }
                1 => {
                    require(crate::SheetKind::Rename, "rename");
                    ui.global::<Logic>()
                        .invoke_field_typed("name".into(), "renamed-by-probe".into());
                }
                2 => {
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                10 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: rename pressed twice sent: {}", since(from));
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_toggle_row(0);
                    ui.global::<Logic>().invoke_move_selection();
                }
                11 => {
                    require(crate::SheetKind::Move, "move");
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                20 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: move pressed twice sent: {}", since(from));
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_navigate(View::Shares);
                }
                26 => {
                    // The shares list is a request of its own; pressing a row before it
                    // arrives would measure nothing, which is what happened the first time.
                    if state.get_shares().row_count() == 0 {
                        if n < 34 {
                            return;
                        }
                        eprintln!(
                            "press audit: FAIL the shares list never filled, so there was no row to revoke"
                        );
                        std::process::exit(1);
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_revoke_share(0);
                }
                27 => {
                    require(crate::SheetKind::Confirm, "revoke share");
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                35 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: revoke share pressed twice sent: {}", since(from));
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_navigate(View::Webhooks);
                }
                41 => {
                    if state.get_endpoints().row_count() == 0 {
                        if n < 49 {
                            return;
                        }
                        eprintln!(
                            "press audit: FAIL the endpoint list never filled, so there was nothing to delete"
                        );
                        std::process::exit(1);
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_delete_endpoint(0);
                }
                42 => {
                    require(crate::SheetKind::Confirm, "delete endpoint");
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                50 => {
                    let from = *mark.lock().expect("state");
                    eprintln!(
                        "press audit: delete endpoint pressed twice sent: {}",
                        since(from)
                    );
                    // Upload: the picker's picks are what the button uploads, so the probe
                    // puts a real file in front of it and presses twice.
                    let probe_file = std::path::PathBuf::from("/tmp/kfiles-press-audit.txt");
                    let _ = std::fs::write(&probe_file, b"press audit\n");
                    // One file, not two: two picks in one press is two uploads by design,
                    // and that is not what a double press is.
                    ctx.picker_picks
                        .lock()
                        .expect("state")
                        .push(probe_file);
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_upload_paths();
                    ui.global::<Logic>().invoke_upload_paths();
                    // Anything the probe seeded and the actions did not consume goes now, by
                    // the ids the server returned.
                    let share = made_share.lock().expect("state").clone();
                    if !share.is_empty() {
                        let _ = ctx.api.revoke_share(&share);
                    }
                    let endpoint = made_endpoint.lock().expect("state").clone();
                    if !endpoint.is_empty() {
                        let _ = ctx.api.delete_endpoint(&endpoint);
                    }
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(out.join("press-audit.png"));
                        }
                    }
                }
                60 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: upload pressed twice sent: {}", since(from));
                    // Give the trash a row to restore, then press restore twice.
                    if let Ok(listing) = ctx.api.list("/", "", "name", "asc") {
                        if let Some(file) = listing.files.first() {
                            let _ = ctx.api.trash_file(&file.id);
                        }
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_navigate(View::Trash);
                }
                68 => {
                    if state.get_trash().row_count() == 0 {
                        if n < 76 {
                            return;
                        }
                        eprintln!(
                            "press audit: FAIL the trash list never filled, so there was nothing to restore"
                        );
                        std::process::exit(1);
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_restore_item(0);
                    ui.global::<Logic>().invoke_restore_item(0);
                }
                78 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: restore pressed twice sent: {}", since(from));
                    // One more in the trash, then the empty-trash confirm, pressed twice.
                    if let Ok(listing) = ctx.api.list("/", "", "name", "asc") {
                        if let Some(file) = listing.files.first() {
                            let _ = ctx.api.trash_file(&file.id);
                        }
                    }
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_navigate(View::Trash);
                }
                86 => {
                    if state.get_trash().row_count() == 0 {
                        if n < 94 {
                            return;
                        }
                        eprintln!(
                            "press audit: FAIL the trash was empty, so empty-trash had nothing to empty"
                        );
                        std::process::exit(1);
                    }
                    ui.global::<Logic>().invoke_empty_trash();
                }
                87 => {
                    require(crate::SheetKind::Confirm, "empty trash");
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_sheet_submit();
                    ui.global::<Logic>().invoke_sheet_submit();
                }
                96 => {
                    let from = *mark.lock().expect("state");
                    eprintln!("press audit: empty trash pressed twice sent: {}", since(from));
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_navigate(View::Connect);
                }
                104 => {
                    *mark.lock().expect("state") = seen();
                    ui.global::<Logic>().invoke_new_pair_code();
                    ui.global::<Logic>().invoke_new_pair_code();
                }
                112 => {
                    let from = *mark.lock().expect("state");
                    eprintln!(
                        "press audit: pair a device pressed twice sent: {}",
                        since(from)
                    );
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(out.join("press-audit.png"));
                        }
                    }
                }
                113 => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
                _ => {}
            }
            step.set(n + 1);
        },
    );
}

/// How long the window waits on a server that accepts the connection and never answers.
/// The point is the sentence and the wait: a person should not be left on a skeleton for
/// two minutes, and an archive that is arriving slowly should not be cut off early.
#[cfg(probes)]
fn hang_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let start = std::time::Instant::now();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    let out = dir.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(500),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let state = ui.global::<State>();
            let elapsed = start.elapsed().as_secs_f64();
            let error = state.get_load_error().to_string();
            let shoot = || {
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let _ = image.save(out.join("hang.png"));
                    }
                }
            };
            if !error.is_empty() {
                eprintln!(
                    "hang probe: the window said {:?} after {:.1} seconds",
                    error, elapsed
                );
                shoot();
                stopper.stop();
                slint::quit_event_loop().ok();
            } else if elapsed > 70.0 {
                eprintln!(
                    "hang probe: still waiting after {:.0} seconds, no error",
                    elapsed
                );
                shoot();
                stopper.stop();
                slint::quit_event_loop().ok();
            }
        },
    );
}

/// Open the sort menu, photograph it, then press Escape and photograph the result.
/// The menu is drawn over the page, so a screenshot of it has to come from the app
/// that drew it: a copy of the source would not prove the position or the check mark.
#[cfg(probes)]
fn menu_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let step = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = step.get();
            match n {
                0 => {
                    ui.global::<State>().set_sort_menu_open(true);
                }
                1 => {
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(dir.join("sort-menu.png"));
                        }
                    }
                    ui.window()
                        .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                            text: "\u{001b}".into(),
                        });
                }
                _ => {
                    if let Ok(buffer) = ui.window().take_snapshot() {
                        if let Some(image) = image::RgbaImage::from_raw(
                            buffer.width(),
                            buffer.height(),
                            buffer.as_bytes().to_vec(),
                        ) {
                            let _ = image.save(dir.join("sort-menu-escaped.png"));
                        }
                    }
                    // The frame says the menu is gone; the state says the Escape reached the
                    // handler rather than the menu being redrawn by something else.
                    let open = ui.global::<State>().get_sort_menu_open();
                    println!(
                        "{} the sort menu closed on Escape: sort-menu-open {:?} after the key",
                        if open { "FAIL" } else { "ok" },
                        open
                    );
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
            step.set(n + 1);
        },
    );
}

#[cfg(probes)]
fn tab_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let index = std::cell::Cell::new(0usize);
    // The frame before this one, so the verdict can say the focus moved rather than that
    // the probe sent 23 Tab keys. A Tab that reaches nothing draws the frame before it.
    // Focus is not readable from the host, so every control says when it takes or loses it.
    // Printed rather than collected: the question this probe has to answer is whether the
    // sheet's own scope ever holds the key.
    ui.global::<crate::Probe>().on_focus(move |name| {
        println!("focus {}", name);
    });
    let previous: std::rc::Rc<std::cell::RefCell<Vec<u8>>> =
        std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let repeats = std::rc::Rc::new(std::cell::Cell::new(0usize));
    // Tab stops, then a sheet opened by the app itself, then Escape on it.
    const STOPS: usize = 23;
    // Rc so the closure can stop the timer it runs on; a plain move would take the
    // timer out of the scope that started it.
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(700),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = index.get();
            if let Ok(buffer) = ui.window().take_snapshot() {
                let bytes = buffer.as_bytes().to_vec();
                if !previous.borrow().is_empty() && *previous.borrow() == bytes {
                    repeats.set(repeats.get() + 1);
                }
                *previous.borrow_mut() = bytes.clone();
                if let Some(image) =
                    image::RgbaImage::from_raw(buffer.width(), buffer.height(), bytes)
                {
                    let _ = image.save(dir.join(format!("{:02}-{}.png", n, stop_name(n))));
                }
            }
            index.set(n + 1);
            if n + 1 >= STOPS {
                // The last Tab stop opens a sheet and the step after it sends Escape, so the
                // question at the end is whether the sheet is shut, read from the state the
                // sheet is drawn from. The frames are reported beside it because on this rig a
                // state change with no repaint draws the same frame twice, and the frame alone
                // cannot tell that from an Escape that did nothing.
                let same = repeats.get();
                // The sheet's own kind, not its title: closing a sheet leaves the last
                // title behind, so a title test would report a closed sheet as open.
                let kind = ui.global::<State>().get_sheet();
                let shut = kind == crate::SheetKind::None;
                let title = ui.global::<State>().get_sheet_title().to_string();
                println!(
                    "{} the focus walked {} stops and Escape shut the sheet: sheet {:?}, {} of {} stops drew a new frame",
                    if shut { "ok" } else { "FAIL" },
                    STOPS,
                    title,
                    STOPS - same,
                    STOPS
                );
                stopper.stop();
                slint::quit_event_loop().ok();
                return;
            }
            // Two proofs at the end, both through the app's own paths: a sheet is
            // opened by calling the same callback the New link button calls, and then
            // Escape is dispatched at it.
            if n + 1 == STOPS - 2 {
                ui.global::<Logic>().invoke_new_share();
                return;
            }
            if n + 1 == STOPS - 1 {
                ui.window()
                    .dispatch_event(slint::platform::WindowEvent::KeyPressed {
                        text: "\u{001b}".into(),
                    });
                return;
            }
            ui.window()
                .dispatch_event(slint::platform::WindowEvent::KeyPressed { text: "\t".into() });
        },
    );
}

/// Opens one sheet, then asks for a second while the first is open, and records what
/// the app did about it. "One dialog at a time" is a rule about state, and the only
/// honest way to check it is to break it on purpose: two sheets requested in a row.
#[cfg(probes)]
fn dialog_probe(ui: &AppWindow, dir: PathBuf) {
    let _ = std::fs::create_dir_all(&dir);
    let weak = ui.as_weak();
    let index = std::cell::Cell::new(0usize);
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(900),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = index.get();
            let kind = format!("{:?}", ui.global::<State>().get_sheet());
            if let Ok(buffer) = ui.window().take_snapshot() {
                if let Some(image) = image::RgbaImage::from_raw(
                    buffer.width(),
                    buffer.height(),
                    buffer.as_bytes().to_vec(),
                ) {
                    let _ = image.save(dir.join(format!("{:02}-{}.png", n, kind.to_lowercase())));
                }
            }
            eprintln!("dialog {}: sheet = {}", n, kind);
            index.set(n + 1);
            match n {
                0 => {
                    // The first sheet, through the same callback the button calls.
                    ui.global::<Logic>().invoke_new_share();
                }
                1 => {
                    // A second request while the first is open. If sheets could stack,
                    // this is where it would show.
                    ui.global::<Logic>().invoke_new_folder();
                }
                _ => {
                    stopper.stop();
                    slint::quit_event_loop().ok();
                }
            }
        },
    );
}

#[cfg(probes)]
fn stop_name(n: usize) -> &'static str {
    match n {
        0 => "no-focus",
        // The last two frames are the sheet, not tab stops: the probe opens it on the
        // frame after the last stop and presses Escape on the frame after that. They
        // used to be numbered one early, which named a row's button "sheet-open".
        21 => "sheet-open",
        22 => "after-escape",
        _ => "tab",
    }
}

/// Render every screen to a PNG. `--screenshot` is how this client is checked on a
/// machine with nobody in front of it: it walks the six destinations, waits for each
/// one to load, and writes what the window actually drew.
/// Render every screen and every sheet to a PNG at the window size it was given.
///
/// `--screenshot` is how this client is reviewed on a machine with nobody in front of
/// it, and how the layout audit runs at a second, narrower window size: a panel that
/// looks right at 1280 wide can wrap, clip or lose its rhythm at 900.
/// Problems the check knows about and does not fail on, each with the reason it is
/// still there. Printed on every run so the list cannot grow quietly: a line that is
/// not on this list fails the run.
/// Each entry is the screen it applies to, the words a problem must contain to be
/// covered, and the reason it is still there. The words matter: an entry keyed on the
/// screen name alone silenced every problem on that screen, so the Files entry written
/// for one checkbox overlap was also hiding fourteen real "runs past the window"
/// problems at 320. A known entry has to describe the problem it covers.
#[cfg(probes)]
const KNOWN_LAYOUT: &[(&str, &str, &str)] = &[];

/// How many controls each screen must report at the narrow window. A screen that
/// reports fewer than its floor is a screen the check is not really looking at, and a
/// reporting regression has to fail here rather than read as a clean page. The numbers
/// are today's counts with a small margin, so they can only be raised deliberately.
#[cfg(probes)]
const COVERAGE_FLOOR: &[(&str, usize)] = &[
    // 23 at the narrow widths: the per-row Download button is folded into the row menu
    // there, as the web folds its row actions, so each row reports one control fewer.
    ("files", 22),
    ("files-grid", 26),
    // The same screen with a failed load: a plain block, two buttons and no rows, so it
    // reports 12 where the page reports 22. The floor stays at 22 for the page itself;
    // this is the error state's own number, and the run picks it when the load error is up.
    ("files-error", 10),
    ("files-grid-error", 10),
    // 9, not 11: the rail is hidden at these widths now, and the two controls it used
    // to add to this screen went with it. Measured at 699x600, 400x400 and 320x400, all
    // reporting 9.
    ("shares", 9),
    // 9, not 10: with no token and no endpoint the page draws two empty states where it
    // used to draw two empty cards, and one control fewer reports. The populated page still
    // reports 10, so this floor no longer tells the two apart: that is the cost of a single
    // number for both states, and it is written down rather than hidden.
    ("webhooks", 9),
    ("connect", 12),
    // Empty, the trash draws its empty state and reports 5; with rows it reports 10.
    // Both numbers are here so neither state can hide a reporting regression.
    ("trash-empty", 5),
    ("trash", 8),
    ("settings", 18),
    // Each sheet reports only its own controls now that the page underneath it is not
    // counted: a title, a close button, the fields, and the two buttons at the bottom.
    ("sheet-newfolder", 4),
    ("sheet-rename", 4),
    ("sheet-move", 4),
    // 7, not 9: the five expiry buttons became one select-shaped row, which reports
    // once. Measured at 360x600.
    ("sheet-share", 7),
    ("sheet-details", 4),
    ("sheet-picker", 7),
];

/// Where a control says it landed: component name, x, y, width, height.
/// tick, visible, the view the control belongs to, component name, x, y, w, h.
type Rect = (i32, bool, String, String, f32, f32, f32, f32);
type Rects = std::rc::Rc<std::cell::RefCell<Vec<Rect>>>;
/// tick, shown, x, y, w, h for a page or overlay that reports itself.
type PageRect = (i32, bool, f32, f32, f32, f32);
type Pages = std::rc::Rc<std::cell::RefCell<Vec<PageRect>>>;

/// Two interactive controls drawn on top of each other, or a control outside the
/// window. Both are defects that a picture catches and a rightmost-column count does
/// not, so the capture reports them and says which two.
/// A control cut off by the inside of the container that clips it. The window check sees a
/// control outside the window; it cannot see one inside the window but outside its own
/// dialog, which is how the share sheet's password field was cut off by the panel's bottom
/// edge while the run printed 0 problems on all nine screens.
/// The body's box is only an excuse while the body actually scrolls. Content taller than the
/// viewport is reachable by scrolling; content that already fits is not excused at all, or a
/// row past the edge of a body with nothing to scroll would be excused and really be cut off.
#[cfg(probes)]
fn scrollable_body(
    body: Option<(f32, f32, f32, f32)>,
    viewport: Option<(f32, f32, f32, f32)>,
) -> Option<(f32, f32, f32, f32)> {
    match (body, viewport) {
        (Some(b), Some(v)) if b.3 > v.3 + 1.0 => Some(b),
        _ => None,
    }
}

#[cfg(probes)]
fn clipped_problems(
    rects: &[Rect],
    container: (f32, f32, f32, f32),
    scrollable: Option<(f32, f32, f32, f32)>,
) -> Vec<String> {
    // Popups and the containers themselves are placed by their own rules and checked by
    // their own probes; what this looks for is ordinary content that does not fit.
    const EXEMPT: [&str; 8] = [
        "Page",
        "SheetPanel",
        "SheetBody",
        "SheetTitle",
        "SheetDescription",
        "SheetFooter",
        "SelectMenu",
        "SortMenu",
    ];
    let (cx, cy, cw, ch) = container;
    let mut out = Vec::new();
    for r in rects {
        if !r.1 || r.6 <= 0.0 || r.7 <= 0.0 {
            continue;
        }
        if EXEMPT.iter().any(|name| r.3 == *name) {
            continue;
        }
        let (x, y, w, h) = (r.4, r.5, r.6, r.7);
        // Content inside a scrolling body is reachable by scrolling, not cut off, so it is
        // not clipped by the panel. The body's chrome is not content: the buttons and the
        // scroll bar are drawn in the panel and are still checked against it.
        if let Some((bx, by, bw, bh)) = scrollable {
            let is_chrome = r.3 == "SheetScroll" || r.3 == "IconButton" || r.3.starts_with("Btn[");
            let inside =
                x >= bx - 1.0 && y >= by - 1.0 && x + w <= bx + bw + 1.0 && y + h <= by + bh + 1.0;
            if inside && !is_chrome {
                continue;
            }
        }
        if x < cx - 1.0 || y < cy - 1.0 || x + w > cx + cw + 1.0 || y + h > cy + ch + 1.0 {
            out.push(format!(
                "{} at {:.0},{:.0} {:.0}x{:.0} is outside the container that clips it ({:.0},{:.0} {:.0}x{:.0})",
                r.3, x, y, w, h, cx, cy, cw, ch
            ));
        }
    }
    out
}

/// A control cut off by the card it sits in.
///
/// `Card` clips, and the audit used to check only the sheet's panel: a control past a card's
/// edge was invisible to it, which is the one class of defect the list of known issues still
/// had in it. A control that is inside a scroll area inside that card is reachable by
/// scrolling and is not cut off, so a card with a scroll area in it excuses the content that
/// scroll area holds - the same rule the sheet's body gets.
#[cfg(probes)]
fn card_clip_problems(rects: &[Rect], flicks: &[String], screen: &str) -> Vec<String> {
    // The sheets have their own rule, which knows that the body scrolls; judging their rects
    // again here would report a row the sheet's list can scroll to. Their rects carry the
    // view underneath them, not the sheet's name, so the caller names the screen.
    if screen.starts_with("sheet-") {
        return Vec::new();
    }
    // The things that clip, so their own rects are judged by their contents rather than by
    // whatever contains them.
    const CLIPPERS: [&str; 2] = ["Card", "FileCell"];
    const EXEMPT: [&str; 7] = [
        "Card",
        "FileCell",
        "Page",
        "SheetPanel",
        "SheetBody",
        "SelectMenu",
        "SortMenu",
    ];
    // (x, y, width, viewport height, content height): a control inside the content is
    // reachable even when it starts below the viewport, which is what scrolling is for.
    let boxes: Vec<(f32, f32, f32, f32, f32)> = flicks
        .iter()
        .filter_map(|line| {
            let (_, rest) = line.split_once('|')?;
            let n = flick_numbers(rest);
            if n.len() < 7 {
                return None;
            }
            Some((n[3], n[4], n[5], n[6], n[1]))
        })
        .collect();
    let inside = |r: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
        r.0 >= b.0 - 1.0
            && r.1 >= b.1 - 1.0
            && r.0 + r.2 <= b.0 + b.2 + 1.0
            && r.1 + r.3 <= b.1 + b.3 + 1.0
    };
    let overlaps = |r: (f32, f32, f32, f32), b: (f32, f32, f32, f32)| {
        r.0 < b.0 + b.2 && b.0 < r.0 + r.2 && r.1 < b.1 + b.3 && b.1 < r.1 + r.3
    };
    let cards: Vec<(&str, f32, f32, f32, f32)> = rects
        .iter()
        .filter(|r| r.1 && CLIPPERS.contains(&r.3.as_str()) && r.6 > 0.0 && r.7 > 0.0)
        .map(|r| (r.3.as_str(), r.4, r.5, r.6, r.7))
        .collect();
    let mut out = Vec::new();
    for r in rects {
        if !r.1 || r.6 <= 0.0 || r.7 <= 0.0 || EXEMPT.iter().any(|n| r.3 == *n) {
            continue;
        }
        let rect = (r.4, r.5, r.6, r.7);
        // The card this control is in: the smallest one that touches it, so a card inside a
        // card is judged by the inner one.
        let card = cards
            .iter()
            .filter(|c| overlaps(rect, (c.1, c.2, c.3, c.4)))
            .min_by(|a, b| {
                (a.3 * a.4)
                    .partial_cmp(&(b.3 * b.4))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
        let Some((clipper, cx, cy, cw, ch)) = card.copied() else {
            continue;
        };
        let card = (cx, cy, cw, ch);
        // Wholly inside the card is the normal case. A rect that contains the card is the
        // card's parent, not something the card could cut.
        if inside(rect, card) || inside(card, rect) {
            continue;
        }
        // Reachable by scrolling inside this card is not cut off.
        let reachable = boxes.iter().any(|b| {
            let viewport = (b.0, b.1, b.2, b.3);
            inside(viewport, card)
                && rect.0 >= b.0 - 1.0
                && rect.0 + rect.2 <= b.0 + b.2 + 1.0
                && rect.1 >= b.1 - 1.0
                && rect.1 + rect.3 <= b.1 + b.4 + 1.0
        });
        if reachable {
            continue;
        }
        out.push(format!(
            "{} at {:.0},{:.0} {:.0}x{:.0} is cut by the {} it sits in ({:.0},{:.0} {:.0}x{:.0})",
            r.3, r.4, r.5, r.6, r.7, clipper, card.0, card.1, card.2, card.3
        ));
    }
    out
}

/// A body taller than its viewport has to say so. Without a visible affordance the
/// overflow is cut off by the clip and nothing on screen suggests there is more, which is
/// how a form's password field sat below the fold of a sheet that looked complete.
/// The numbers in a flick line. The line is "tick:height,content-height,preferred,x,y,w,h":
/// the tick is glued to the first number by a colon, and reading the list from the start
/// without dropping it shifted every measurement by one, so the overflow check compared the
/// content with the layout's own preference and never with the viewport it sits in.
#[cfg(probes)]
fn flick_numbers(rest: &str) -> Vec<f32> {
    let body = match rest.split_once(':') {
        Some((_, after)) => after,
        None => rest,
    };
    body.split(',')
        .filter_map(|v| v.trim().parse::<f32>().ok())
        .collect()
}

/// A check that reads a number it did not find must fail and name what was missing. Three
/// times today a rule passed because its input never arrived: a parse that dropped a field,
/// a test that compared two NaNs, and a probe that asked for a rect no control reports.
/// Silence from the app is not a pass, so the sheet has to say where it is before its
/// heights are believed.
#[cfg(probes)]
fn missing_report_problems(rects: &[Rect], flicks: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let sheet_is_up = rects.iter().any(|r| r.1 && r.3 == "SheetPanel");
    if !sheet_is_up {
        return out;
    }
    for name in ["SheetViewport", "SheetBodySize"] {
        if !rects.iter().any(|r| r.1 && r.3 == name) {
            out.push(format!(
                "the sheet is on screen but never reported {name}, so what the check compares is missing"
            ));
        }
    }
    let line = flicks.iter().find_map(|l| {
        let (name, rest) = l.split_once('|')?;
        if name == "sheet" {
            Some(rest.to_string())
        } else {
            None
        }
    });
    match line {
        None => out.push(
            "the sheet is on screen but its body never reported a height, so the overflow rule has nothing to read"
                .into(),
        ),
        Some(rest) => {
            let n = flick_numbers(&rest);
            if n.len() < 2 {
                out.push(format!(
                    "the sheet's body reported a line with {} number(s) in it, so the overflow rule read nothing",
                    n.len()
                ));
            }
        }
    }
    out
}

#[cfg(probes)]
fn overflow_problems(flicks: &[String], rects: &[Rect]) -> Vec<String> {
    let mut out = Vec::new();
    for line in flicks {
        let Some((name, rest)) = line.split_once('|') else {
            continue;
        };
        if name != "sheet" {
            continue;
        }
        let n = flick_numbers(rest);
        if n.len() < 2 {
            continue;
        }
        let (viewport, content) = (n[0], n[1]);
        if content <= viewport + 1.0 {
            continue;
        }
        if rects.iter().any(|r| r.1 && r.3 == "SheetScroll") {
            continue;
        }
        out.push(format!(
            "the sheet's body holds {content:.0} px of content in a {viewport:.0} px viewport and shows nothing to say it scrolls"
        ));
    }
    out
}

// The sheet works out its own body height from constants, and the form it holds is drawn
// by a layout. The two can differ: the arithmetic was 2 px short of the share sheet, which
// is exactly how the scrollbar learned to appear over an overflow that was not there. A
// control that cries wolf is one people learn to ignore, so the sheet's own number is held
// against what was drawn and a gap is a problem. The arithmetic gets fixed; it is never
// padded at runtime.
/// Controls that name themselves by what they do must keep the same x in every row.
///
/// A table's columns are fixed positions, so the same button in two rows is a problem
/// when its x differs, whatever the rows contain. 0.1.54 shipped a share row whose copy
/// button sat at 1076 px on every row until a short name pulled it to 545: one row's
/// content moved another row's column, and nothing in the audit objected because every
/// check it had was about a single control.
///
/// Only labelled buttons are compared. A bare `IconButton` names itself by its role, not
/// its purpose, so two of them in different columns are not a contradiction.
#[cfg(probes)]
fn column_problems(rects: &[Rect]) -> Vec<String> {
    use std::collections::BTreeMap;
    // A name alone is not a column. The rail's RowIcon and a card's RowIcon are both
    // called RowIcon, so comparing them said the column had moved from 26 to 264 on four
    // pages, when the rail and a card row were never in the same table. Rows belong to
    // the card that holds them, and a page is its own render: the same button on the
    // trash page says nothing about the webhooks page.
    //
    // The holder is the smallest drawn Card that encloses the control, and "" when there
    // is none - so rows drawn without cards are still compared with each other rather
    // than being silently exempt.
    let cards: Vec<&Rect> = rects.iter().filter(|r| r.1 && r.3 == "Card").collect();
    // A row belongs to the card that holds its width. It does not have to fit inside
    // the card's height: the rows below the fold are drawn past the card's bottom edge,
    // and asking for the whole rectangle put those rows in the same bucket as the rail,
    // which is how "RowIcon at 144 on one row and 24 on another" was reported - the 24
    // was the navigation rail, which is not a row of any table.
    let holder = |r: &Rect| -> String {
        cards
            .iter()
            .filter(|c| {
                c.0 == r.0
                    && c.4 <= r.4
                    && c.4 + c.6 >= r.4 + r.6
                    && c.5 < r.5 + r.7
                    && c.5 + c.7 > r.5
            })
            .min_by(|a, b| (a.6 * a.7).total_cmp(&(b.6 * b.7)))
            .map(|c| format!("{:.0},{:.0} {:.0}x{:.0}", c.4, c.5, c.6, c.7))
            .unwrap_or_default()
    };
    let mut by_column: BTreeMap<(i32, String, &str), Vec<f32>> = BTreeMap::new();
    for r in rects.iter().filter(|r| r.1) {
        if !r.3.starts_with("Btn[") && r.3 != "RowIcon" {
            continue;
        }
        by_column
            .entry((r.0, holder(r), r.3.as_str()))
            .or_default()
            .push(r.4);
    }
    let mut out = Vec::new();
    for ((_, card, name), xs) in by_column {
        if xs.len() < 2 {
            continue;
        }
        let first = xs[0];
        if let Some(other) = xs.iter().copied().find(|x| (x - first).abs() > 0.5) {
            let where_ = if card.is_empty() {
                String::new()
            } else {
                format!(" in the card at {card}")
            };
            out.push(format!(
                "column {name}{where_}: x {first:.0} on one row and {other:.0} on another"
            ));
        }
    }
    out
}

#[cfg(probes)]
fn sheet_size_problems(rects: &[Rect], flicks: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let drawn = flicks.iter().find_map(|line| {
        let (name, rest) = line.split_once('|')?;
        if name != "sheet" {
            return None;
        }
        let n = flick_numbers(rest);
        if n.len() < 2 {
            return None;
        }
        Some((n[0], n[1]))
    });
    let Some((viewport, content)) = drawn else {
        return out;
    };
    for r in rects.iter().filter(|r| r.1 && r.3 == "SheetBodySize") {
        let (said_content, said_viewport) = (r.4, r.5);
        if (said_content - content).abs() > 1.0 {
            out.push(format!(
                "the sheet worked out {said_content:.0} px of content and {content:.0} px was drawn"
            ));
        }
        if (said_viewport - viewport).abs() > 1.0 {
            out.push(format!(
                "the sheet worked out a {said_viewport:.0} px viewport and drew {viewport:.0} px"
            ));
        }
    }
    out
}

#[cfg(probes)]
fn rect_problems(
    rects: &[Rect],
    win_w: f32,
    win_h: f32,
    scrolls: bool,
    viewports: &[(f32, f32, f32, f32)],
) -> Vec<String> {
    let controls = ["Btn", "ScrollBtn", "RowAction", "IconButton", "Check"];
    // Text that leaves the bottom of a window cannot be read, and a builtin Text cannot
    // report where it landed, so the app's own text components publish. Until they did,
    // the sign-in page's hint was cut mid-sentence at 320x400 and the run said 0.
    let texts = ["TEXT-"];
    let mut out = Vec::new();
    // A hidden control is laid out and publishes, but nothing draws it, so it can
    // never overlap anything a person sees.
    let live: Vec<Rect> = rects
        .iter()
        // A button reports its label too, as Btn[Upload], so the match is on the
        // component name before the bracket.
        .filter(|r| r.1 && controls.iter().any(|c| r.3.starts_with(c)) && r.6 > 0.0 && r.7 > 0.0)
        .cloned()
        .collect();
    let mut seen: Vec<Rect> = Vec::new();
    let live: Vec<Rect> = live
        .into_iter()
        .filter(|r| {
            if seen.contains(r) {
                false
            } else {
                seen.push(r.clone());
                true
            }
        })
        .collect();
    // A control inside a scroll area is only drawn inside that area's viewport, but its
    // rect reports the whole of it. So an option scrolled out of the share sheet's body
    // read as sitting on top of the buttons pinned below the viewport, and the only way
    // to clear it was a known entry that silenced the whole screen. Clip each control to
    // the viewport its centre falls in, and drop it when nothing of it is visible: a
    // control nobody can see cannot overprint anything.
    let live: Vec<Rect> = live
        .into_iter()
        .filter_map(|mut r| {
            // Only a control that declared itself inside a scroll area is clipped: it is
            // drawn where it meets the viewport and nowhere else, and one that is scrolled
            // right out is drawn nowhere at all, so it cannot overprint the buttons pinned
            // under the viewport. Everything else is drawn where it says it is.
            if !r.3.starts_with("ScrollBtn") || viewports.is_empty() {
                return Some(r);
            }
            let found = viewports.iter().find(|(x, y, w, h)| {
                r.4 < x + w - 0.5
                    && r.4 + r.6 > *x + 0.5
                    && r.5 < y + h - 0.5
                    && r.5 + r.7 > *y + 0.5
            });
            let (x, y, w, h) = match found {
                Some(v) => *v,
                None => return None,
            };
            let x0 = r.4.max(x);
            let y0 = r.5.max(y);
            let x1 = (r.4 + r.6).min(x + w);
            let y1 = (r.5 + r.7).min(y + h);
            if x1 - x0 <= 0.5 || y1 - y0 <= 0.5 {
                return None;
            }
            r.4 = x0;
            r.5 = y0;
            r.6 = x1 - x0;
            r.7 = y1 - y0;
            Some(r)
        })
        .collect();
    // Text is asked one question and no other: does it leave the bottom of a window that
    // cannot scroll? It is not part of the overlap test, because a text inside a sheet
    // body reports its whole rect and would collide with the buttons pinned below the
    // viewport - the same false positive the scroll areas' own controls had.
    // A text inside a box that clips is drawn only where it meets the box. A row scrolled
    // past the bottom of a list reports its whole rect, so without the intersection it was
    // paired with the count line under the list and reported as drawn over it, at a window
    // size where it is clipped away and invisible. The visible rect is what the overlap
    // rule pairs, and what a failure prints.
    let text_rects: Vec<Rect> = rects
        .iter()
        .filter(|r| r.1 && texts.iter().any(|t| r.3.starts_with(t)) && r.6 > 0.0 && r.7 > 0.0)
        .filter_map(|r| {
            let mut r = r.clone();
            // Every box that holds it, not the first one found: a picker row sits inside
            // the sheet body and inside the list, and the body is wider than the list. Taking
            // the first match clipped the row to the body and left it overhanging the list,
            // which is exactly the overlap that failed the packaged run.
            for (x, y, w, h) in viewports.iter() {
                let centre = (r.4 + r.6 / 2.0, r.5 + r.7 / 2.0);
                if !(centre.0 > *x && centre.0 < x + w && centre.1 > *y && centre.1 < y + h) {
                    continue;
                }
                let x0 = r.4.max(*x);
                let y0 = r.5.max(*y);
                let x1 = (r.4 + r.6).min(x + w);
                let y1 = (r.5 + r.7).min(y + h);
                if x1 - x0 <= 0.5 || y1 - y0 <= 0.5 {
                    return None;
                }
                r.4 = x0;
                r.5 = y0;
                r.6 = x1 - x0;
                r.7 = y1 - y0;
            }
            Some(r)
        })
        .collect();
    if !scrolls {
        for r in text_rects.iter() {
            if r.5 < win_h - 1.0 && r.5 + r.7 > win_h + 0.5 {
                out.push(format!(
                    "text {} at y {:.0} h {:.0} leaves the bottom of the window ({} tall)",
                    r.3.trim_start_matches("TEXT-"),
                    r.5,
                    r.7,
                    win_h
                ));
            }
        }
    }
    // The sides are the same defect as the bottom and were only ever checked for
    // controls: a sentence that runs off the right edge is as unreadable as one that runs
    // off the bottom, and no scroll brings it back.
    for r in text_rects.iter() {
        if r.4 + r.6 > win_w + 0.5 {
            out.push(format!(
                "text {} at x {:.0} w {:.0} runs past the right of the window ({} wide)",
                r.3.trim_start_matches("TEXT-"),
                r.4,
                r.6,
                win_w
            ));
        }
        if r.4 < -0.5 {
            out.push(format!(
                "text {} at x {:.0} starts left of the window",
                r.3.trim_start_matches("TEXT-"),
                r.4
            ));
        }
    }
    // The other way a number is crowded out of a row: it stays inside its card and inside
    // the window, and another text is drawn on top of it. Nothing here could see that - the
    // edge checks are happy, and text is deliberately not part of the control overlap test -
    // so two texts that cover each other by more than a pixel are reported by name.
    let inside_window = |r: &Rect| r.5 >= -0.5 && r.5 + r.7 <= win_h + 0.5;
    let mut pairs: Vec<(Rect, Rect)> = Vec::new();
    for (i, a) in text_rects.iter().enumerate() {
        if !inside_window(a) {
            continue;
        }
        for b in text_rects.iter().skip(i + 1) {
            if !inside_window(b) || a.4 == b.4 && a.5 == b.5 {
                continue;
            }
            let ox = (a.4 + a.6).min(b.4 + b.6) - a.4.max(b.4);
            let oy = (a.5 + a.7).min(b.5 + b.7) - a.5.max(b.5);
            if ox > 1.0 && oy > 1.0 {
                pairs.push((a.clone(), b.clone()));
            }
        }
    }
    for (a, b) in pairs {
        out.push(format!(
            "text {} at {:.0},{:.0} {:.0}x{:.0} is drawn over text {} at {:.0},{:.0}",
            a.3.trim_start_matches("TEXT-"),
            a.4,
            a.5,
            a.6,
            a.7,
            b.3.trim_start_matches("TEXT-"),
            b.4,
            b.5
        ));
    }
    // A row that puts a label and a number on one line has to keep the number. A label
    // that grows until the number is outside the card is the defect the eye found in the
    // download card and nothing here could see: the number stays inside the window, so
    // both edge checks are happy while it is off the row.
    let cards: Vec<Rect> = rects
        .iter()
        .filter(|r| r.1 && r.3.starts_with("Card") && r.6 > 0.0 && r.7 > 0.0)
        .cloned()
        .collect();
    for r in text_rects.iter() {
        for card in cards.iter() {
            // It has to start inside the card as well as sit in its rows: two cards side
            // by side share a band, and a text in the second one is not overflowing the
            // first. Measured on the Connect page at 900, which reported exactly that.
            let starts_inside = r.4 >= card.4 - 0.5 && r.4 < card.4 + card.6;
            let inside_rows = r.5 >= card.5 - 0.5 && r.5 + r.7 <= card.5 + card.7 + 0.5;
            if starts_inside && inside_rows && r.4 + r.6 > card.4 + card.6 + 0.5 {
                out.push(format!(
                    "text {} runs past the card it is in ({} at x {:.0} w {:.0})",
                    r.3.trim_start_matches("TEXT-"),
                    card.3,
                    card.4,
                    card.6
                ));
                break;
            }
        }
    }

    for (i, a) in live.iter().enumerate() {
        if a.4 + a.6 > win_w + 0.5 {
            out.push(format!(
                "{} at x {:.0} w {:.0} runs past the window ({} wide)",
                a.3, a.4, a.6, win_w
            ));
        }
        // The window has a bottom edge too, and a control below it is as unreachable as
        // one off the right. Only the horizontal edge was checked, so the share sheet's
        // Create link at y 412 in a 400 px window read as clean while nobody could press
        // it. Only on a screen that cannot scroll: on one that can, a control below the
        // fold is where it belongs and a scroll brings it up.
        if !scrolls && a.5 + a.7 > win_h + 0.5 {
            out.push(format!(
                "{} at y {:.0} h {:.0} runs past the bottom of the window ({} tall)",
                a.3, a.5, a.7, win_h
            ));
        }
        if !scrolls && a.5 < -0.5 {
            out.push(format!("{} at y {:.0} starts above the window", a.3, a.5));
        }
        for b in live.iter().skip(i + 1) {
            let overlap_x = (a.4 + a.6).min(b.4 + b.6) - a.4.max(b.4);
            let overlap_y = (a.5 + a.7).min(b.5 + b.7) - a.5.max(b.5);
            // One control drawn inside another is composition, not a collision: an
            // icon button wraps its own button, a row wraps its actions. Only a
            // partial overlap, where neither rect contains the other, is an overprint.
            // A clickable row is a button that wraps the row's other controls, and its
            // children sit a few px inside it, so containment is tested with a margin
            // rather than exactly. Without the margin every nested control reads as a
            // collision, which is the noise that makes a check ignorable.
            const SLACK: f32 = 8.0;
            let a_in_b = a.4 >= b.4 - SLACK
                && a.5 >= b.5 - SLACK
                && a.4 + a.6 <= b.4 + b.6 + SLACK
                && a.5 + a.7 <= b.5 + b.7 + SLACK;
            let b_in_a = b.4 >= a.4 - SLACK
                && b.5 >= a.5 - SLACK
                && b.4 + b.6 <= a.4 + a.6 + SLACK
                && b.5 + b.7 <= a.5 + a.7 + SLACK;
            if overlap_x > 1.0 && overlap_y > 1.0 && !a_in_b && !b_in_a {
                out.push(format!(
                    "{} at {:.0},{:.0} and {} at {:.0},{:.0} overlap by {:.0}x{:.0}",
                    a.3, a.4, a.5, b.3, b.4, b.5, overlap_x, overlap_y
                ));
            }
        }
    }
    out
}

#[cfg(probes)]
// Eight parameters: the three channels the app reports through (rects, flicks, pages),
// the two capture settings, the window, the context and the fixture switch. Bundling them
// into a struct would rename every use inside a 550-line function for no gain.
#[allow(clippy::too_many_arguments)]
fn capture(
    ui: &AppWindow,
    ctx: &Arc<Ctx>,
    dir: PathBuf,
    rects: Rects,
    flicks: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    pages: Pages,
    scroll: f32,
    audit_fixture: bool,
) {
    let _ = std::fs::create_dir_all(&dir);
    // Controls reported themselves while the window was still at its first size, and
    // those rects are stale the moment the window is resized. Start from empty: a
    // control that never reports again shows up as a low count on the screen's line.
    rects.borrow_mut().clear();
    // Before anything is measured: one port, one server, or the numbers are about the
    // machine rather than the client.
    audit_port_guard(&ctx.api);
    // The rows the audit measures, made before the first screen is drawn and removed after
    // the last one, so the floors are measured against the same data on every machine.
    let fixture: std::rc::Rc<std::cell::RefCell<Option<AuditFixture>>> =
        std::rc::Rc::new(std::cell::RefCell::new(None));
    if audit_fixture {
        match audit_fixture_make(&ctx.api) {
            Ok(made) => {
                eprintln!(
                    "audit fixture: made {} files, {} links and {} in the trash",
                    made.live.len(),
                    made.shares.len(),
                    made.trashed.len()
                );
                *fixture.borrow_mut() = Some(made);
            }
            Err(err) => {
                eprintln!("AUDIT FIXTURE FAILED to build: {err}");
                std::process::exit(1);
            }
        }
    }
    let fixture_end = fixture.clone();
    // Said once, not once per screen.
    let floors_noted = std::cell::Cell::new(false);
    let views = [
        crate::View::Files,
        crate::View::Shares,
        crate::View::Webhooks,
        crate::View::Connect,
        crate::View::Trash,
        crate::View::Settings,
    ];
    let weak = ui.as_weak();
    let ctx = ctx.clone();
    let index = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let unknown = std::rc::Rc::new(std::cell::Cell::new(0usize));
    let timer = slint::Timer::default();
    let counter = unknown.clone();
    timer.start(
        slint::TimerMode::Repeated,
        std::time::Duration::from_millis(900),
        move || {
            let Some(ui) = weak.upgrade() else { return };
            let n = index.get();
            // The sign-in screen is only on screen before the first view loads, so it
            // is captured at tick zero; every other screen is captured after it loads.
            if n > 0 || ui.global::<State>().get_view() == crate::View::Login {
                let state = ui.global::<State>();
                let name = if state.get_sheet() != crate::SheetKind::None {
                    format!("sheet-{:?}", state.get_sheet()).to_lowercase()
                } else if state.get_view() == crate::View::Files
                    && state.get_grid()
                {
                    "files-grid".to_string()
                } else {
                    format!("{:?}", state.get_view()).to_lowercase()
                };
                // Every control publishes once for this picture, whether or not it
                // moved since the last one, and the page is scrolled first when a
                // bottom shot was asked for: an offset set before there is anything to
                // scroll is clamped back to zero.
                // Reports that arrive after the previous picture's drain belong to the
                // screen we have already left, so they are dropped here rather than
                // counted against this one. Without this a page inherited the toolbar
                // buttons of the page before it and read as overlapping itself.
                rects.borrow_mut().clear();
                flicks.borrow_mut().clear();
                let probe = ui.global::<crate::Probe>();
                // Two bumps: the first makes the controls that are still alive from the
                // page before this one publish, and those reports are thrown away; the
                // second is the one this picture is measured from.
                //
                // The view tag is set between the two, not before both. Slint evaluates a
                // binding when it redraws, and some controls publish only on the bump that
                // first shows them: with the tag set early they published on the first
                // bump and were cleared a moment later, which is how Settings at 1280 came
                // to report 15 of its 20 controls, losing the last option of every
                // segmented control, while the coverage floor was the only thing that said
                // anything. Set here, everything recorded after the clear belongs to the
                // page being photographed and nothing is thrown away for being early.
                probe.set_tick(probe.get_tick() + 1);
                rects.borrow_mut().clear();
                flicks.borrow_mut().clear();
                state.set_view_tag(format!("{:?}", state.get_view()).to_lowercase().into());
                probe.set_tick(probe.get_tick() + 1);
                if scroll > 0.0 {
                    state.set_probe_scroll(scroll);
                }
                if let Ok(buffer) = ui.window().take_snapshot() {
                    if let Some(image) = image::RgbaImage::from_raw(
                        buffer.width(),
                        buffer.height(),
                        buffer.as_bytes().to_vec(),
                    ) {
                        let path = dir.join(format!("{}.png", name));
                        // A review run writes into the directory it was given, and the same
                        // name twice would quietly replace the frame someone kept as
                        // evidence. It refuses instead, and says which file it left alone.
                        if path.exists() {
                            eprintln!(
                                "kfiles-desktop: {} is already there, not writing over it",
                                path.display()
                            );
                        } else {
                            let _ = image.save(&path);
                            eprintln!("wrote {}", path.display());
                        }
                        // A sheet is photographed over the page it was opened from,
                        // because that is what the window draws. It is measured with the
                        // page gone: a modal is the only thing a person can reach, and
                        // the page's own rows and buttons underneath it are dimmed and
                        // covered. Counting them against the sheet's reported overlaps
                        // nobody can see or press, and the sheet's own defects were lost
                        // in them.
                        let measured_view = state.get_view();
                        let sheet_open = state.get_sheet() != crate::SheetKind::None;
                        if sheet_open {
                            state.set_view(crate::View::Blank);
                            state.set_view_tag("blank".into());
                            rects.borrow_mut().clear();
                            flicks.borrow_mut().clear();
                            probe.set_tick(probe.get_tick() + 1);
                            // A control publishes its rect when the window draws, not
                            // when the property changes, so this render is what makes the
                            // sheet report itself a second time. Its pixels are thrown
                            // away: the picture above is the one kept.
                            let _ = ui.window().take_snapshot();
                        }
                        let now = ui
                            .global::<crate::Probe>()
                            .get_tick();
                        // Only this view's reports: a page that is still laid out
                        // behind the one being photographed is not this screen.
                        let view = format!("{:?}", state.get_view()).to_lowercase();
                        // A page that reports itself hidden takes its controls with it:
                        // a child's own visible stays true under a hidden parent, which
                        // is how the sheet's Cancel and Done became phantoms.
                        let hidden: Vec<(f32, f32, f32, f32)> = std::mem::take(
                            &mut *pages.borrow_mut(),
                        )
                        .into_iter()
                        .filter(|p| p.0 == now && !p.1)
                        // A hidden container the size of the window would take every
                        // control with it, which says nothing useful; the coverage floor
                        // is what catches that case.
                        .filter(|p| p.4 * p.5 < 0.8 * state.get_win_w() * state.get_win_h())
                        .map(|p| (p.2, p.3, p.4, p.5))
                        .collect();
                        // Reports from this tick or the one before it. Slint evaluates a
                        // binding when it redraws, so on a large window some controls
                        // publish on the first bump and are not redrawn on the second;
                        // requiring the newest tick dropped them and the coverage floor
                        // was the only thing that noticed (Settings at 1280 reported 15
                        // of its 20 controls, and the four it lost were the last option
                        // of each segmented control). The view filter and the clear
                        // before the first bump still keep the previous page out.
                        let all: Vec<Rect> = std::mem::take(&mut *rects.borrow_mut());
                        if std::env::var("KFILES_RECTS_RAW").is_ok() {
                            eprintln!("raw: {} reports, now={}", all.len(), now);
                            // Every field, not just the name: a check about where two
                            // controls sit needs their x and width, and a run that printed
                            // only names could not answer the question it was started for.
                            for r in &all {
                                eprintln!(
                                    "raw tick={} shown={} view={} {} x={} y={} w={} h={}",
                                    r.0, r.1, r.2, r.3, r.4, r.5, r.6, r.7
                                );
                            }
                        }
                        let collected: Vec<Rect> = all
                            .into_iter()
                            .filter(|r| r.2 == view)
                            .filter(|r| {
                                let cx = r.4 + r.6 / 2.0;
                                let cy = r.5 + r.7 / 2.0;
                                !hidden.iter().any(|(x, y, w, h)| {
                                    cx >= *x && cx <= x + w && cy >= *y && cy <= y + h
                                })
                            })
                            .collect();
                        // Whether this screen can bring a control below the fold into
                        // view. Every scroll area reports itself, and the report is keyed
                        // on the screen's own name: a sheet is captured while the Files
                        // page is still laid out underneath it, and that page's table kept
                        // reporting, which made the share sheet look scrollable.
                        let scrolls = flicks
                            .borrow()
                            .iter()
                            .any(|line| {
                                let who = line.split('|').next().unwrap_or("");
                                // The sheet's body reports under "sheet" because the
                                // overlay does not know which sheet it is; every sheet
                                // screen shares it.
                                who == name.as_str()
                                    || (name.starts_with("sheet-") && who == "sheet")
                            });
                        // Where each scroll area's viewport is, from the rect every
                        // scroll area now reports with its heights. Keyed the same way as
                        // `scrolls`, so a sheet is not handed the page's viewports.
                        let viewports: Vec<(f32, f32, f32, f32)> = flicks
                            .borrow()
                            .iter()
                            .filter(|line| {
                                let who = line.split('|').next().unwrap_or("");
                                who == name.as_str()
                                    || (name.starts_with("sheet-") && who == "sheet")
                            })
                            .filter_map(|line| {
                                let rest = line.split_once('|').map(|(_, r)| r)?;
                                let body = rest.split_once(':').map(|(_, b)| b)?;
                                let n: Vec<f32> = body
                                    .split(',')
                                    .filter_map(|v| v.trim().parse::<f32>().ok())
                                    .collect();
                                if n.len() >= 7 {
                                    Some((n[3], n[4], n[5], n[6]))
                                } else {
                                    None
                                }
                            })
                            .collect();
                        // The boxes that clip, not only the scrolling pages: the picker's
                        // row list is a clipped box inside the sheet body, and a row past its
                        // edge is not drawn at all.
                        let viewports: Vec<(f32, f32, f32, f32)> = viewports
                            .into_iter()
                            .chain(
                                collected
                                    .iter()
                                    .filter(|r| r.1 && r.3 == "PickerList")
                                    .map(|r| (r.4, r.5, r.6, r.7)),
                            )
                            .collect();
                        let mut problems = rect_problems(
                            &collected,
                            state.get_win_w(),
                            state.get_win_h(),
                            scrolls,
                            &viewports,
                        );
                        // Inside a dialog the window is not the container that clips: the
                        // panel is, and a control can be inside the window and outside the
                        // panel at the same time. The body's content is the exception: it is
                        // meant to be taller than the viewport it scrolls in, so a row below
                        // the viewport is reachable rather than cut off. The body's content
                        // box cannot stand in as the container - it contains the footer's
                        // rows too, and using it flagged the title and the buttons instead -
                        // so content inside the body is excused by name, and the scroll
                        // check below is what says whether it can be reached.
                        if let Some(panel) = collected.iter().find(|r| r.3 == "SheetPanel") {
                            let body = collected
                                .iter()
                                .find(|r| r.3 == "SheetBody")
                                .map(|r| (r.4, r.5, r.6, r.7));
                            let viewport = collected
                                .iter()
                                .find(|r| r.3 == "SheetViewport")
                                .map(|r| (r.4, r.5, r.6, r.7));
                            let body = scrollable_body(body, viewport);
                            problems.extend(clipped_problems(
                                &collected,
                                (panel.4, panel.5, panel.6, panel.7),
                                body,
                            ));
                        }
                        problems.extend(card_clip_problems(&collected, &flicks.borrow(), &name));
                        problems.extend(column_problems(&collected));
                        problems.extend(overflow_problems(&flicks.borrow(), &collected));
                        problems.extend(sheet_size_problems(&collected, &flicks.borrow()));
                        problems.extend(missing_report_problems(&collected, &flicks.borrow()));
                        // A screen that reports fewer controls than its floor is not
                        // being checked, whatever its problem count says.
                        // The longest matching key wins, so files-grid is not held to
                        // the files floor.
                        // The floors are counts measured at the narrow widths, where every
                        // control on a screen is inside the window and therefore laid out.
                        // At 1280 the same screens report fewer - Settings 15 of 20,
                        // Files-grid 11 of 26 - because a control outside the viewport is
                        // never evaluated and so never reports, and a floor measured there
                        // would encode that blindness as the expected number. So they are
                        // applied where they were measured and the run says where they were
                        // not, rather than being quietly absent.
                        let floors_apply = state.get_win_w() <= 700.0;
                        if !floors_apply && !floors_noted.get() {
                            floors_noted.set(true);
                            eprintln!(
                                "  note: coverage floors are measured at the narrow widths; not applied at {:.0} px",
                                state.get_win_w()
                            );
                        }
                        // A screen showing a failed load is a different screen: it has no
                        // rows, so it reports far fewer controls, and holding it to the
                        // page's floor would either fail every error capture or force the
                        // page's floor down for everyone.
                        // A screen with nothing on it is a different screen from the same
                        // screen with rows, and it can report fewer controls: an empty trash
                        // draws its empty state and reports 5 where a trash with rows reports
                        // 8. One number for both had a cost beyond the message - it was the
                        // reason the window's minimum width was set to 720, so a coverage
                        // floor was deciding the shape of the app.
                        let empty = name == "trash" && state.get_trash().row_count() == 0;
                        let floor_key = if !state.get_load_error().is_empty() {
                            format!("{name}-error")
                        } else if empty {
                            format!("{name}-empty")
                        } else {
                            name.clone()
                        };
                        if let Some((screen, floor)) = COVERAGE_FLOOR
                            .iter()
                            .filter(|_| floors_apply)
                            .filter(|(screen, _)| floor_key.starts_with(*screen))
                            .max_by_key(|(screen, _)| screen.len())
                        {
                            if collected.len() < *floor {
                                // The screen's own error, when it has one: a screen in its
                                // error state reports the error's controls, and whether that
                                // is the capture arriving early or the client failing to load
                                // is the difference between a slow server and a defect he
                                // will meet. The line says which.
                                let why = state.get_load_error().to_string();
                                problems.push(format!(
                                    "coverage: {} reported {} controls, floor is {}{}",
                                    screen,
                                    collected.len(),
                                    floor,
                                    if why.is_empty() {
                                        String::new()
                                    } else {
                                        format!(" (the screen's error: {why})")
                                    }
                                ));
                            }
                        }
                        // A scroll area whose content is taller than the viewport but
                        // whose content height does not cover it cannot scroll, so
                        // everything below the fold is unreachable rather than
                        // off-screen. This is the assertion that stops the next scroll
                        // area from shipping with that omission.
                        for line in std::mem::take(&mut *flicks.borrow_mut()) {
                            if let Some((who, rest)) = line.split_once('|') {
                                let mut parts = rest.splitn(2, ':');
                                let _tick = parts.next();
                                let body = parts.next().unwrap_or(rest);
                                let n: Vec<f32> = body
                                    .split(',')
                                    .filter_map(|v| v.trim().parse::<f32>().ok())
                                    .collect();
                                if n.len() >= 3 && n[2] > n[0] + 0.5 && n[1] + 0.5 < n[2] {
                                    problems.push(format!(
                                        "scroll area {}: viewport {:.0}, content {:.0}, content wants {:.0}, so it cannot scroll",
                                        who, n[0], n[1], n[2]
                                    ));
                                }
                            }
                        }
                        eprintln!(
                            "rects {}: {} controls reported, {} problem(s)",
                            name,
                            collected.len(),
                            problems.len()
                        );
                        // Every control's own rectangle, on request. The audit already
                        // collects them; this prints them so a width question ("why is
                        // this badge 270 px here and 62 there") can be answered by
                        // reading the numbers for both places in one run instead of
                        // guessing at properties. KFILES_DUMP_RECTS=1.
                        if std::env::var_os("KFILES_DUMP_RECTS").is_some() {
                            for r in &collected {
                                eprintln!(
                                    "  rect {} {} {:.0},{:.0} {:.0}x{:.0}",
                                    name, r.3, r.4, r.5, r.6, r.7
                                );
                            }
                        }
                        for problem in &problems {
                            match KNOWN_LAYOUT
                                .iter()
                                .find(|(screen, words, _)| {
                                    name.starts_with(screen) && problem.contains(words)
                                })
                            {
                                Some((_, _, reason)) => {
                                    eprintln!("  KNOWN {}: {} ({})", name, problem, reason)
                                }
                                None => {
                                    eprintln!("  LAYOUT {}: {}", name, problem);
                                    unknown.set(unknown.get() + 1);
                                }
                            }
                        }
                        if sheet_open {
                            state.set_view(measured_view);
                            state.set_view_tag(
                                format!("{:?}", measured_view).to_lowercase().into(),
                            );
                            probe.set_tick(probe.get_tick() + 1);
                        }
                        if !problems.is_empty() || std::env::var("KFILES_RECTS_DUMP").is_ok() {
                            // The offender is only useful with its neighbours in view.
                            for r in &collected {
                                eprintln!(
                                    "  rect {}: {} at {:.0},{:.0} {:.0}x{:.0}",
                                    name, r.3, r.4, r.5, r.6, r.7
                                );
                            }
                        }
                    }
                }
            }

            let state = ui.global::<State>();
            let first_file = state
                .get_rows()
                .iter()
                .find(|row| !row.is_folder)
                .map(|row| row.name.to_string())
                .unwrap_or_else(|| "notes.md".into());

            match n {
                _ if n < views.len() => {
                    state.set_view(views[n]);
                    load_view(&ui, &ctx);
                }
                n if n == views.len() => {
                    state.set_view(crate::View::Files);
                    state.set_grid(true);
                    load_view(&ui, &ctx);
                }
                n if n == views.len() + 1 => {
                    state.set_grid(false);
                    load_view(&ui, &ctx);
                    open_form(
                        &ui,
                        crate::SheetKind::NewFolder,
                        "New folder",
                        "It is created in the folder you are looking at.",
                        "Create",
                        false,
                        vec![form_field("name", "FOLDER NAME", "", "Folder name", "text", &[])],
                    );
                }
                n if n == views.len() + 2 => {
                    open_form(
                        &ui,
                        crate::SheetKind::Rename,
                        "Rename",
                        "",
                        "Save name",
                        false,
                        vec![form_field("name", "NAME", &first_file, "Name", "text", &[])],
                    );
                }
                n if n == views.len() + 3 => {
                    open_form(
                        &ui,
                        crate::SheetKind::Move,
                        "Move files",
                        "The folder has to exist.",
                        "Move",
                        false,
                        vec![form_field(
                            "path",
                            "DESTINATION FOLDER",
                            "/",
                            "/photos/2026",
                            "text",
                            &[],
                        )],
                    );
                }
                n if n == views.len() + 4 => {
                    open_form(
                        &ui,
                        crate::SheetKind::Share,
                        "Share 1 file",
                        "Anyone with the link can open it.",
                        "Create link",
                        false,
                        vec![
                            form_field(
                                "expires",
                                "EXPIRES",
                                "No expiry",
                                "",
                                "options",
                                &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                            ),
                            form_field("password", "PASSWORD", "", "Optional password", "password", &[]),
                        ],
                    );
                }
                n if n == views.len() + 5 => {
                    clear_fields(&ui);
                    let row = ui.global::<State>().get_rows().iter().next();
                    // Uppercase in the data for the reason the row handler below gives:
                    // Slint cannot uppercase at draw time.
                    let details = vec![
                        crate::DetailRow {
                            label: "SIZE".into(),
                            value: row
                                .as_ref()
                                .map(|r| r.size.to_string())
                                .unwrap_or_default()
                                .into(),
                        },
                        crate::DetailRow {
                            label: "TYPE".into(),
                            value: row
                                .as_ref()
                                .map(|r| r.mime.to_string())
                                .unwrap_or_default()
                                .into(),
                        },
                        crate::DetailRow {
                            label: "PATH".into(),
                            value: row
                                .as_ref()
                                .map(|r| r.path.to_string())
                                .unwrap_or_default()
                                .into(),
                        },
                        crate::DetailRow {
                            label: "CREATED".into(),
                            value: row
                                .as_ref()
                                .map(|r| r.created_abs.to_string())
                                .unwrap_or_default()
                                .into(),
                        },
                        crate::DetailRow {
                            label: "MODIFIED".into(),
                            value: row
                                .as_ref()
                                .map(|r| r.modified_abs.to_string())
                                .unwrap_or_default()
                                .into(),
                        },
                        crate::DetailRow {
                            label: "SHA256".into(),
                            value: row
                                .as_ref()
                                .map(|r| crate::format::split_hash(&r.sha256))
                                .unwrap_or_default()
                                .into(),
                        },
                    ];
                    state.set_sheet(crate::SheetKind::Details);
                    // The web's details sheet is titled "Details" and shows the file's
                    // path in its own row (files.ts:474); the name in the header was the
                    // desktop's own idea and made the same sheet read differently in the
                    // two clients.
                    state.set_sheet_title("Details".into());
                    state.set_sheet_message("".into());
                    state.set_sheet_primary("Done".into());
                    state.set_sheet_danger(false);
                    state.set_details_hash(
                        row.as_ref()
                            .map(|r| r.sha256.to_string())
                            .unwrap_or_default()
                            .into(),
                    );
                    state.set_details(ModelRc::new(VecModel::from(details)));
                }
                n if n == views.len() + 6 => {
                    clear_fields(&ui);
                    clear_details(&ui);
                    state.set_sheet(crate::SheetKind::Picker);
                    state.set_sheet_title("Choose files to upload".into());
                    state.set_sheet_message(
                        "Pick one or more files. They upload in 4 MiB chunks, and picking the same file again continues where a dropped transfer stopped."
                            .into(),
                    );
                    state.set_sheet_primary("Upload".into());
                    state.set_sheet_danger(false);
                    // A folder the audit fills itself, so the picker always has more rows
                    // than fit. The overlap it once showed was invisible on a machine whose
                    // home was empty, and a reproduction that depends on the machine's files
                    // is not a reproduction.
                    let fixture = std::env::temp_dir().join("kfiles-picker-fixture");
                    let _ = std::fs::create_dir_all(&fixture);
                    for i in 0..19 {
                        let _ = std::fs::write(fixture.join(format!("row-{i:02}.txt")), b"x");
                    }
                    picker_list(&ui, &ctx, &fixture);
                }
                _ => {
                    // KFILES_FLICK_DUMP writes the lines the app wrote about its own scroll
                    // areas, so a test can read a real line rather than one typed into the
                    // test: a hand-written fixture hid a parse bug for a whole commit.
                    if let Ok(path) = std::env::var("KFILES_FLICK_DUMP") {
                        let _ = std::fs::write(path, flicks.borrow().join("\n"));
                    }
                    // What this run made goes before the verdict: a run that could not
                    // clean up must not read as a clean run, whatever the audit said.
                    let mut teardown_failed = false;
                    if let Some(made) = fixture_end.borrow_mut().take() {
                        match audit_fixture_drop(&ctx.api, made) {
                            Ok(n) => eprintln!("audit fixture: removed {n} of the items it made"),
                            Err(err) => {
                                eprintln!("AUDIT FIXTURE TEARDOWN FAILED: {err}");
                                teardown_failed = true;
                            }
                        }
                    }
                    // A layout problem that is not on the known list fails the run.
                    eprintln!(
                        "layout check: {} unexplained problem(s); {} known entr(ies) listed above",
                        counter.get(),
                        KNOWN_LAYOUT.len()
                    );
                    if counter.get() > 0 || teardown_failed {
                        std::process::exit(1);
                    }
                    let _ = slint::quit_event_loop();
                }
            }
            index.set(n + 1);
        },
    );
    std::mem::forget(timer);
}

// ---- the other five screens ----

use crate::api::{Device, Endpoint, Share, Stats, Token, Trash};

fn apply_shares(ui: &AppWindow, shares: &[Share]) {
    let rows: Vec<crate::ShareItem> = shares
        .iter()
        .map(|share| crate::ShareItem {
            id: share.id.clone().into(),
            name: share.name.clone().into(),
            url: format!("{}/s/{}", ui.global::<State>().get_server(), share.slug).into(),
            // The column this lands in is headed EXPIRES, so it answers with a time:
            // a revoked link says so on the row, where its name is, not in a column
            // asking when the link ends. Same change as the web client's.
            expires: match share.expires_at {
                Some(at) => crate::format::time_until(at).into(),
                None => "no expiry".into(),
            },
            downloads: share.downloads as i32,
            password: share.password,
            revoked: share.revoked,
        })
        .collect();
    ui.global::<State>()
        .set_shares(ModelRc::new(VecModel::from(rows)));
}

/// What a token row says under its name. The web client writes the prefix, the folder,
/// `max` only when the token has a cap, and the expiry when it has one
/// (web/src/views/webhooks.ts:55). This row appended `format_bytes(max_bytes)`
/// unconditionally, so a token with no cap at all read "enabled · 0 B": a limit of
/// nothing, which the server does not have. A row that says a bot may upload nothing
/// sends its owner looking for a setting that is not there.
fn token_detail(token: &Token) -> (String, bool) {
    let now = crate::format::now();
    let expired = token.expires_at.map(|at| at <= now).unwrap_or(false);
    let status = if expired {
        "expired"
    } else if token.enabled {
        "enabled"
    } else {
        "paused"
    };
    let mut parts: Vec<String> = vec![status.to_string()];
    // The folder the token writes into belongs on this line, next to the prefix it belongs
    // to: the web draws "whk_… → /bot-uploads" (webhooks.ts:55) and this client drew the
    // path in a column of its own, so a token scoped to the root showed a bare "/" at the
    // right edge of the row with nothing to say what it was.
    if !token.prefix.is_empty() {
        parts.push(format!("{}… → {}", token.prefix, token.path));
    }
    if let Some(at) = token.last_used_at {
        parts.push(format!("last used {}", crate::format::relative_time(at)));
    }
    if token.max_bytes > 0 {
        parts.push(format!(
            "max {}",
            crate::format::format_bytes(token.max_bytes as f64)
        ));
    }
    match token.expires_at {
        Some(at) if expired => parts.push(format!("expired {}", crate::format::relative_time(at))),
        Some(at) => parts.push(format!("expires {}", crate::format::time_until(at))),
        None => {}
    }
    // The server refuses an expired token with 403, so a row that colours one as live is
    // the panel disagreeing with the door.
    (parts.join(" · "), token.enabled && !expired)
}

#[cfg(test)]
mod token_detail_tests {
    use super::token_detail;
    use crate::api::Token;

    fn token(max_bytes: i64, expires_at: Option<i64>, enabled: bool) -> Token {
        Token {
            id: "01".into(),
            name: "Phone drop".into(),
            prefix: "whk_4zlECt".into(),
            path: "/".into(),
            max_bytes,
            expires_at,
            enabled,
            created_at: 0,
            last_used_at: None,
            curl: String::new(),
        }
    }

    #[test]
    fn a_token_with_no_cap_does_not_claim_one_of_zero_bytes() {
        // The row read "enabled · 0 B" for a token the server lets upload anything, which
        // sent a person looking for a limit that does not exist.
        let (detail, live) = token_detail(&token(0, None, true));
        assert!(!detail.contains("0 B"), "{detail}");
        assert!(detail.starts_with("enabled"), "{detail}");
        assert!(detail.contains("whk_4zlECt…"), "{detail}");
        assert!(live);
    }

    #[test]
    fn a_cap_is_named_when_there_is_one() {
        let (detail, _) = token_detail(&token(5 * 1024 * 1024, None, true));
        assert!(detail.contains("max 5.0 MB"), "{detail}");
    }

    #[test]
    fn an_expired_token_reads_expired_and_is_not_drawn_as_live() {
        // The door already refuses it; the row must not say it is open.
        let past = crate::format::now() - 3600;
        let (detail, live) = token_detail(&token(0, Some(past), true));
        assert!(detail.starts_with("expired"), "{detail}");
        assert!(!live);
    }

    #[test]
    fn a_live_expiry_says_how_long_it_has_left() {
        let soon = crate::format::now() + 180;
        let (detail, live) = token_detail(&token(0, Some(soon), true));
        assert!(detail.contains("expires in"), "{detail}");
        assert!(live);
    }
}

/// The endpoint form's line about which events exist, built from the list the server
/// publishes. An empty list means the line says less rather than guessing at names.
fn events_hint(ui: &AppWindow) -> String {
    let text = ui.global::<State>().get_webhook_events_text().to_string();
    if text.is_empty() {
        "Signed events are POSTed to this URL.".to_string()
    } else {
        format!("Signed events are POSTed to this URL. Events: {text}.")
    }
}

/// The events named in a sentence rather than a list: "a, b, c and d". Built from the
/// server's own list, so the sentence cannot name a different set from the form.
fn events_sentence(events: &[String]) -> String {
    match events {
        [] => String::new(),
        [one] => format!("Point one at your bot and it will get {one}."),
        _ => {
            let (last, rest) = events.split_last().expect("not empty");
            format!(
                "Point one at your bot and it will get {} and {last}.",
                rest.join(", ")
            )
        }
    }
}

fn apply_webhooks(ui: &AppWindow, tokens: &[Token], endpoints: &[Endpoint], events: &[String]) {
    let token_rows: Vec<crate::TokenItem> = tokens
        .iter()
        .map(|token| {
            let (detail, live) = token_detail(token);
            crate::TokenItem {
                id: token.id.clone().into(),
                name: token.name.clone().into(),
                path: token.path.clone().into(),
                detail: detail.into(),
                curl: token.curl.clone().into(),
                enabled: token.enabled,
                live,
            }
        })
        .collect();
    let endpoint_rows: Vec<crate::EndpointItem> = endpoints
        .iter()
        .map(|endpoint| crate::EndpointItem {
            id: endpoint.id.clone().into(),
            name: endpoint.name.clone().into(),
            url: endpoint.url.clone().into(),
            events: endpoint.events.join(", ").into(),
            enabled: endpoint.enabled,
        })
        .collect();
    let state = ui.global::<State>();
    state.set_tokens(ModelRc::new(VecModel::from(token_rows)));
    state.set_endpoints(ModelRc::new(VecModel::from(endpoint_rows)));
    // The event list comes from the server, not from a copy here: the form's hint and the
    // empty state's sentence are both built from it, so they cannot name different sets.
    state.set_webhook_events_text(events.join(", ").into());
    state.set_webhook_events_line(events_sentence(events).into());
}

/// The line under a pairing code. The web client counts it down every second
/// (web/src/views/connect.ts:45-56).
fn pair_expiry_line(expires_at: i64) -> String {
    let left = crate::format::time_until(expires_at);
    if left == "expired" {
        "expired, make a new code".to_string()
    } else {
        format!("expires {left}")
    }
}

fn apply_connect(
    ui: &AppWindow,
    ctx: &Arc<Ctx>,
    qr: &crate::api::PairQr,
    devices: &[Device],
    fingerprint: &str,
) {
    let state = ui.global::<State>();
    state.set_pair_code(qr.code.clone().into());
    state.set_pair_url(qr.url.clone().into());
    // The server sends the code as SVG. Slint decodes SVG at runtime, so the page draws
    // the same image the web draws from the same bytes; a code the decoder refuses leaves
    // the page with the typed code and no picture rather than a broken frame.
    match slint::Image::load_from_svg_data(qr.svg.as_bytes()) {
        Ok(image) => {
            state.set_pair_qr(image);
            state.set_pair_qr_ready(true);
        }
        Err(err) => {
            eprintln!("pairing code: the server's QR did not decode: {err}");
            state.set_pair_qr_ready(false);
        }
    }
    // The web's line is "expires in 5 min", and "expired, make a new code" once it has:
    // a bare "in 5 min" in mono reads as another code fragment rather than a sentence
    // about the code above it.
    state.set_pair_expiry(pair_expiry_line(qr.expires_at).into());
    // Written once, this sentence stayed at the minute the code was made: a code with a
    // minute left still said five, and a dead one said five too. The ticker in wire_rest
    // reads this every second so the line follows the clock.
    *ctx.pair_expires.lock().expect("state") = qr.expires_at;
    state.set_pair_has_code(!qr.code.is_empty());
    state.set_fingerprint(fingerprint.into());
    state.set_fingerprint_display(crate::format::grouped_fingerprint(fingerprint).into());
    let rows: Vec<crate::DeviceItem> = devices
        .iter()
        .map(|device| crate::DeviceItem {
            id: device.id.clone().into(),
            name: device.name.clone().into(),
            detail: format!(
                "{} · paired {}{}{}",
                crate::format::platform_name(&device.platform),
                crate::format::relative_time(device.created_at),
                device
                    .last_seen_at
                    .map(|at| format!(" · seen {}", crate::format::relative_time(at)))
                    .unwrap_or_default(),
                if device.revoked_at.is_some() {
                    " · revoked"
                } else {
                    ""
                }
            )
            .into(),
            revoked: device.revoked_at.is_some(),
        })
        .collect();
    state.set_devices(ModelRc::new(VecModel::from(rows)));
}

fn apply_trash(ui: &AppWindow, trash: &Trash) {
    let state = ui.global::<State>();
    let mut rows: Vec<crate::TrashItem> = Vec::new();
    for folder in &trash.folders {
        rows.push(crate::TrashItem {
            id: folder.id.clone().into(),
            name: folder.path.clone().into(),
            detail: "folder".into(),
            deleted: crate::format::relative_time(folder.deleted_at).into(),
            deleted_abs: crate::format::absolute_time(folder.deleted_at).into(),
            is_folder: true,
        });
    }
    for file in &trash.files {
        rows.push(crate::TrashItem {
            id: file.id.clone().into(),
            name: file.name.clone().into(),
            detail: crate::format::format_bytes(file.size).into(),
            deleted: crate::format::relative_time(file.deleted_at).into(),
            deleted_abs: crate::format::absolute_time(file.deleted_at).into(),
            is_folder: false,
        });
    }
    // The web client joins only the parts that exist (trash.ts:73), so a trash holding one
    // folder says "1 folder in the trash" rather than "0 files and 1 folder": a count of
    // zero is noise in a sentence whose job is to say what is there. The empty trash has
    // its own sentence there, and this is the same one.
    let parts: Vec<String> = [(trash.files.len(), "file"), (trash.folders.len(), "folder")]
        .iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, word)| plural(*n, word))
        .collect();
    // A folder past the clearing day that is still here says so, and says why: a sentence
    // that hedges every time is a sentence people stop reading, so the clause is added only
    // when the server names a held folder in the trash being shown.
    // A sentence of its own, not a clause on the promise: a folder that is not going to
    // clear must not be under a sentence that says it will. Nothing held means the line is
    // exactly what it was.
    let held = match trash.held_folders.len() {
        0 => String::new(),
        1 => {
            let one = &trash.held_folders[0];
            let why = if one.files > 0 {
                "a file in it was restored"
            } else {
                "a folder in it is still there"
            };
            // The path, because that is the string the row above prints: the trash row
            // reads "/restored" and a sentence reading "restored" looks like two folders.
            // The web's heldSentence uses path for the same reason (trash.ts:15-17).
            format!(
                " The folder \"{}\" stays until it is empty, because {}.",
                one.path, why
            )
        }
        n => format!(" {} stay until they are empty.", plural(n, "folder")),
    };
    state.set_trash_note(
        if parts.is_empty() {
            // An empty trash says where deleted files go in its own empty state and stops
            // there: the retention belongs beside the count of what Empty trash removes,
            // not on a page with nothing to remove. Same change as the web client's.
            String::new()
        } else if held.is_empty() {
            format!(
                "{} in the trash · cleared {} days after deletion",
                parts.join(" and "),
                trash.retention_days
            )
        } else {
            format!("{} in the trash.{}", parts.join(" and "), held)
        }
        .into(),
    );
    state.set_trash(ModelRc::new(VecModel::from(rows)));
}

fn apply_settings(ui: &AppWindow, stats: &Stats, me: &Me) {
    let state = ui.global::<State>();
    state.set_storage_failed(false);
    let storage_rows = vec![
        crate::StatItem {
            label: "Files".into(),
            value: me.storage.files.to_string().into(),
        },
        crate::StatItem {
            label: "Stored".into(),
            value: crate::format::format_bytes(me.storage.logical_bytes).into(),
        },
        crate::StatItem {
            label: "On disk".into(),
            value: crate::format::format_bytes(me.storage.stored_bytes + me.storage.trash_bytes)
                .into(),
        },
        crate::StatItem {
            label: "Saved by dedup".into(),
            value: crate::format::format_bytes(me.storage.saved_bytes).into(),
        },
    ];
    state.set_storage_stats(ModelRc::new(VecModel::from(storage_rows)));
    // The On disk figure above is stored_bytes + trash_bytes, so it is larger than the
    // filesystem until the trash is emptied. The web says which part the trash holds and
    // when it comes back (settings.ts:191); without that line the desktop shows a number
    // nobody can reconcile. Nothing in the trash means nothing to explain, and the line
    // goes away rather than reading "0 bytes held by 0 items".
    //
    // The line carries the bytes and no count. `trash_files` is not the number of items in
    // the trash: the server counts the trashed files whose content nothing else holds - the
    // set whose bytes the disk would not otherwise need - while `trash_bytes` sums each piece
    // of content once (authroutes.ts:87). On this account it read 8 against the Trash page's
    // 13, because five of those files had a live copy of the same content in a folder. Two
    // pages of one app disagreeing about how many things are in the trash is worse than one
    // page saying less, so the sentence says the bytes and lets the Trash page own the count.
    let trash_note = if me.storage.trash_bytes > 0.0 {
        format!(
            "On disk includes {} that only the trash still holds, freed when the retention runs out or you empty it.",
            crate::format::format_bytes(me.storage.trash_bytes),
        )
    } else {
        String::new()
    };
    state.set_storage_trash_note(trash_note.into());
    let type_rows: Vec<crate::StatItem> = stats
        .by_type
        .iter()
        .take(12)
        .map(|row| crate::StatItem {
            label: row.mime.clone().into(),
            value: format!("{} · {}", row.files, crate::format::format_bytes(row.bytes)).into(),
        })
        .collect();
    state.set_type_stats(ModelRc::new(VecModel::from(type_rows)));
}

enum Loaded {
    Files(Listing, Me),
    Shares(Vec<Share>, Me),
    Webhooks(Vec<Token>, Vec<Endpoint>, Vec<String>, Me),
    Connect(crate::api::PairQr, Vec<Device>, String, Me),
    Trash(Trash, Me),
    Settings(Stats, Me),
}

fn fetch_view(
    api: &Api,
    view: crate::View,
    path: &str,
    query: &str,
    sort: &str,
    dir: &str,
) -> Result<Loaded, crate::api::ApiError> {
    use crate::View as V;
    Ok(match view {
        V::Files => Loaded::Files(api.list(path, query, sort, dir)?, api.me()?),
        V::Shares => Loaded::Shares(api.shares()?, api.me()?),
        V::Webhooks => Loaded::Webhooks(
            api.tokens()?,
            api.endpoints()?,
            api.webhook_events()?,
            api.me()?,
        ),
        V::Connect => {
            let (devices, fingerprint) = api.devices()?;
            Loaded::Connect(api.pair_qr()?, devices, fingerprint, api.me()?)
        }
        V::Trash => Loaded::Trash(api.trash()?, api.me()?),
        V::Settings => Loaded::Settings(api.stats()?, api.me()?),
        // Blank draws nothing and is only ever set by the screenshot run while it
        // measures a sheet, so it never asks the server for anything.
        V::Login | V::Blank => Loaded::Files(Listing::default(), api.me()?),
    })
}

/// A failed fetch takes its figures with it. The footer already says the numbers are not
/// known, so nothing that was counted by the request that failed may stay on screen under
/// it: "36 B saved by dedup" under "Storage unavailable" is a figure from a request that
/// failed, and it survived here because every failing path had to remember it separately.
fn clear_storage_figures(state: &State) {
    state.set_storage_summary("".into());
    state.set_storage_detail("".into());
    state.set_dedup_saved("".into());
    state.set_stored_pct(0);
}

fn apply_loaded(ui: &AppWindow, ctx: &Arc<Ctx>, loaded: Loaded) {
    // The load worked, so the screen stops saying it failed, and stops saying it is
    // still working.
    let state = ui.global::<State>();
    state.set_load_error("".into());
    state.set_load_error_detail("".into());
    state.set_list_loading(false);
    match loaded {
        Loaded::Files(listing, me) => listing_arrived(ui, ctx, &listing, &me),
        Loaded::Shares(shares, me) => {
            apply_me(ui, ctx, &me);
            apply_shares(ui, &shares);
        }
        Loaded::Webhooks(tokens, endpoints, events, me) => {
            apply_me(ui, ctx, &me);
            apply_webhooks(ui, &tokens, &endpoints, &events);
        }
        Loaded::Connect(qr, devices, fingerprint, me) => {
            apply_me(ui, ctx, &me);
            apply_connect(ui, ctx, &qr, &devices, &fingerprint);
        }
        Loaded::Trash(trash, me) => {
            apply_me(ui, ctx, &me);
            apply_trash(ui, &trash);
        }
        Loaded::Settings(stats, me) => {
            apply_me(ui, ctx, &me);
            apply_settings(ui, &stats, &me);
        }
    }
}

/// A load that comes back after a newer one has started is stale: its answer belongs to a
/// screen the person has already left, and a failure among them must not paint a banner
/// over a screen the newer load has already filled.
fn is_stale(seq: u64, current: u64) -> bool {
    seq != current
}

/// How many times the view loader has run. The error probe reads it either side of a Retry:
/// a 404 comes back faster than the probe's own tick, so watching for the loading flag to
/// rise catches nothing, and a check that cannot see the attempt would pass a Retry wired to
/// nothing.
#[cfg(probes)]
static LOAD_VIEW_CALLS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn load_view(ui: &AppWindow, ctx: &Arc<Ctx>) {
    #[cfg(probes)]
    LOAD_VIEW_CALLS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let seq = ctx
        .load_seq
        .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
        + 1;
    let current = {
        let ctx = ctx.clone();
        move || !is_stale(seq, ctx.load_seq.load(std::sync::atomic::Ordering::SeqCst))
    };
    let view = ui.global::<State>().get_view();
    let path = ctx.path.lock().expect("state").clone();
    let query = ctx.query.lock().expect("state").clone();
    let (sort, desc) = ctx.sort.lock().expect("state").clone();
    let dir = if desc { "desc" } else { "asc" };
    ui.global::<State>().set_list_loading(true);
    // The query these rows will answer, kept for the sentence above them. This path used to
    // leave applied-query alone, so a reload that cleared the search - the rail's Files, a
    // sign-in, a reload after a delete - drew the unfiltered list under the old sentence:
    // "Showing 2003 matches for cap9", with an empty search box.
    let asked = query.clone();
    spawn(
        ui,
        move || fetch_view(&api, view, &path, &query, &sort, dir),
        move |ui, result| {
            if !current() {
                return;
            }
            match result {
                Ok(loaded) => {
                    ui.global::<State>().set_applied_query(asked.clone().into());
                    apply_loaded(ui, &ctx, loaded)
                }
                Err(err) => listing_failed(ui, &ctx, view, &err),
            }
        },
    );
}

/// A listing arrived. Every path that draws rows - the view load, a search, a sign-in -
/// comes through here, so a sentence about an earlier failure cannot outlive the answer
/// that replaced it. The sign-in used to draw its rows its own way, and the error a
/// request made before signing in left behind stayed on the screen over them.
fn listing_arrived(ui: &AppWindow, ctx: &Arc<Ctx>, listing: &Listing, me: &Me) {
    let state = ui.global::<State>();
    state.set_load_error("".into());
    state.set_load_error_detail("".into());
    state.set_list_loading(false);
    state.set_searching(false);
    apply_me(ui, ctx, me);
    apply_listing(ui, ctx, listing);
}

/// A listing failed. This is the only place that writes a listing error, so the paths
/// that can fail cannot disagree about what the screen says or what is under it: the
/// sentence names the operation, and the rows it could not fetch come off the screen
/// along with the copies the row actions would act on.
fn listing_failed(ui: &AppWindow, ctx: &Arc<Ctx>, view: crate::View, err: &crate::api::ApiError) {
    use crate::View;
    let state = ui.global::<State>();
    state.set_list_loading(false);
    // A 401 while the sign-in screen is up is not a rejection of a session: there is no
    // session yet, so there is nothing for the server to reject.
    if matches!(err.status, 401 | 403) && state.get_view() == View::Login {
        clear_list(&state, view);
        return;
    }
    let (sentence, detail) = if view == View::Files {
        if err.status == 404 {
            (
                "That folder is not there".to_string(),
                "It may have been moved or deleted.".to_string(),
            )
        } else {
            let (sentence, detail) = explain(err);
            // Name the operation. "Couldn't reach the server" over a folder page leaves a
            // person guessing what it was reaching for, and the one thing this page does
            // with the server is list the folder.
            (format!("Couldn't list this folder. {}", sentence), detail)
        }
    } else {
        explain(err)
    };
    state.set_load_error(sentence.into());
    state.set_load_error_detail(detail.into());
    if view == View::Settings {
        state.set_storage_failed(true);
    }
    // The figures come from the same fetch, so a failure here is why they are missing.
    clear_storage_figures(&state);
    clear_list(&state, view);
    if view == View::Files {
        // The rows on screen answered a request that is not this one; so did the copies the
        // row actions work from. Both go.
        ctx.files.lock().expect("state").clear();
        ctx.folders.lock().expect("state").clear();
        ctx.sel.lock().expect("state").clear();
    }
}

/// Empty the model the failing view draws, so nothing stale sits under the error.
fn clear_list(state: &State, view: crate::View) {
    use crate::View;
    match view {
        View::Files => state.set_rows(ModelRc::new(VecModel::from(Vec::<crate::FileItem>::new()))),
        View::Shares => {
            state.set_shares(ModelRc::new(VecModel::from(Vec::<crate::ShareItem>::new())))
        }
        View::Trash => {
            state.set_trash(ModelRc::new(VecModel::from(Vec::<crate::TrashItem>::new())))
        }
        View::Webhooks => {
            state.set_tokens(ModelRc::new(VecModel::from(Vec::<crate::TokenItem>::new())));
            state.set_endpoints(ModelRc::new(VecModel::from(
                Vec::<crate::EndpointItem>::new(),
            )));
        }
        View::Connect => state.set_devices(ModelRc::new(VecModel::from(
            Vec::<crate::DeviceItem>::new(),
        ))),
        _ => {}
    }
}

// ---- sheets, picker, uploads ----

fn form_field(
    key: &str,
    label: &str,
    value: &str,
    placeholder: &str,
    kind: &str,
    options: &[&str],
) -> crate::FormField {
    crate::FormField {
        key: key.into(),
        label: label.into(),
        value: value.into(),
        placeholder: placeholder.into(),
        kind: kind.into(),
        options: ModelRc::new(VecModel::from(
            options
                .iter()
                .map(|o| slint::SharedString::from(*o))
                .collect::<Vec<_>>(),
        )),
        error: "".into(),
    }
}

/// Put a sentence under a field rather than letting the sheet fail silently.
/// The folder a typed path names, or a sentence saying why it does not name one.
///
/// The picker validates by navigating, so it can only ever hand back a folder that
/// exists. A typed path went to the server unchecked, which meant a typo moved the
/// selection into nothing and the sheet closed as if it had worked. This walks the
/// path one folder at a time through the same listing the picker uses, so a typed path
/// and a picked path end up in the same place. A relative path is resolved from the
/// folder the person is looking at.
fn resolve_folder(api: &Api, from: &str, typed: &str) -> Result<String, String> {
    let typed = typed.trim();
    if typed.is_empty() || typed == "/" {
        return Ok("/".to_string());
    }
    let mut current = if typed.starts_with('/') {
        String::new()
    } else {
        from.trim_end_matches('/').to_string()
    };
    for segment in typed.split('/').filter(|part| !part.is_empty()) {
        let here = if current.is_empty() {
            "/".to_string()
        } else {
            current.clone()
        };
        let listing = api
            .list(&here, "", "name", "asc")
            .map_err(|err| format!("Could not look in {}: {}", here, err))?;
        if listing.folders.iter().any(|folder| folder.name == segment) {
            current = format!("{}/{}", current, segment);
            continue;
        }
        if listing.files.iter().any(|file| file.name == segment) {
            return Err(format!("{} is a file, not a folder.", segment));
        }
        return Err(format!(
            "There is no folder called {} in {}.",
            segment, here
        ));
    }
    Ok(if current.is_empty() {
        "/".to_string()
    } else {
        current
    })
}

// #rrggbb, the only shape the settings endpoint keeps. Anything else it stores as an empty
// accent, which is how a typo used to erase the colour that was set.
fn is_hex_colour(value: &str) -> bool {
    let v = value.trim();
    v.len() == 7 && v.starts_with('#') && v[1..].chars().all(|c| c.is_ascii_hexdigit())
}

fn refuse(ui: &AppWindow, key: &str, why: &str) {
    let state = ui.global::<State>();
    let mut fields: Vec<crate::FormField> = state.get_fields().iter().collect();
    for field in fields.iter_mut() {
        if field.key == key {
            field.error = why.into();
        }
    }
    state.set_fields(ModelRc::new(VecModel::from(fields)));
}

fn open_form(
    ui: &AppWindow,
    kind: crate::SheetKind,
    title: &str,
    message: &str,
    primary: &str,
    danger: bool,
    fields: Vec<crate::FormField>,
) {
    let state = ui.global::<State>();
    state.set_sheet(kind);
    state.set_sheet_title(title.into());
    state.set_sheet_message(message.into());
    state.set_sheet_primary(primary.into());
    state.set_sheet_danger(danger);
    clear_details(ui);
    state.set_fields(ModelRc::new(VecModel::from(fields)));
}

/// One detail-row list serves every sheet, so opening a sheet that has none of its own
/// has to empty it: the picker was drawing the last file's details above its listing.
fn clear_details(ui: &AppWindow) {
    let state = ui.global::<State>();
    state.set_details(ModelRc::new(VecModel::from(Vec::<crate::DetailRow>::new())));
    state.set_details_hash("".into());
}

/// Forms share one field list, so opening a sheet that has no fields of its own has
/// to empty it: the picker was drawing the share form's fields above its listing.
/// The sentence under the field when the server refuses a name. The field is already
/// labelled with what is being named, so the action would be repetition; the reason is the
/// thing the person needs to change the name for.
fn sheet_refusal_reason(err: &crate::api::ApiError) -> String {
    explain_text(&human_detail(err))
}

/// A refused name comes back to the form it was typed in, with the server's reason under
/// the field. Closing the sheet and leaving a toast made the person open it again and retype
/// the name: the answer arrived somewhere other than where the press was made.
fn reopen_name_sheet(ui: &AppWindow, kind: crate::SheetKind, name: &str, why: &str) {
    if kind == crate::SheetKind::NewFolder {
        open_form(
            ui,
            kind,
            "New folder",
            "It is created in the folder you are looking at.",
            "Create",
            false,
            vec![form_field(
                "name",
                "FOLDER NAME",
                name,
                "Folder name",
                "text",
                &[],
            )],
        );
    } else {
        open_form(
            ui,
            kind,
            "Rename",
            "",
            "Save name",
            false,
            vec![form_field("name", "NAME", name, "Name", "text", &[])],
        );
    }
    refuse(ui, "name", why);
}

fn clear_fields(ui: &AppWindow) {
    ui.global::<State>()
        .set_fields(ModelRc::new(VecModel::from(Vec::<crate::FormField>::new())));
}

fn field_value(ui: &AppWindow, key: &str) -> String {
    ui.global::<State>()
        .get_fields()
        .iter()
        .find(|field| field.key == key)
        .map(|field| field.value.to_string())
        .unwrap_or_default()
}

fn picker_list(ui: &AppWindow, ctx: &Arc<Ctx>, dir: &std::path::Path) {
    let mut items: Vec<crate::PickItem> = Vec::new();
    if let Some(parent) = dir.parent() {
        items.push(crate::PickItem {
            name: "..".into(),
            path: parent.to_string_lossy().to_string().into(),
            is_folder: true,
            size: "".into(),
            picked: false,
        });
    }
    let picks = ctx.picker_picks.lock().expect("state").clone();
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map(|rd| rd.filter_map(|e| e.ok()).collect::<Vec<_>>())
        .unwrap_or_default();
    if !ui.global::<State>().get_picker_show_hidden() {
        // A dot-entry is a configuration directory far more often than a file someone
        // means to upload, and the listing had no way to leave it out.
        entries.retain(|entry| !entry.file_name().to_string_lossy().starts_with('.'));
    }
    // A directory read hands entries back in whatever order the filesystem keeps them,
    // so the picker listed a home folder as .bun, .mozilla, .rustup, .local, .config,
    // Downloads, .vault, .cache - a list nobody can scan. Folders first, the way the
    // Files table sorts, then names in the order they are read.
    entries.sort_by(|a, b| {
        let (a_dir, b_dir) = (a.path().is_dir(), b.path().is_dir());
        b_dir.cmp(&a_dir).then_with(|| {
            a.file_name()
                .to_string_lossy()
                .to_lowercase()
                .cmp(&b.file_name().to_string_lossy().to_lowercase())
        })
    });
    for entry in entries.into_iter().take(500) {
        let path = entry.path();
        let is_dir = path.is_dir();
        let size = if is_dir {
            String::new()
        } else {
            crate::format::format_bytes(entry.metadata().map(|m| m.len() as f64).unwrap_or(0.0))
        };
        items.push(crate::PickItem {
            name: entry.file_name().to_string_lossy().to_string().into(),
            path: path.to_string_lossy().to_string().into(),
            is_folder: is_dir,
            size: size.into(),
            picked: picks.contains(&path),
        });
    }
    let state = ui.global::<State>();
    state.set_picker_path(dir.to_string_lossy().to_string().into());
    state.set_picker_count(picks.len() as i32);
    state.set_picker(ModelRc::new(VecModel::from(items)));
    *ctx.picker_dir.lock().expect("state") = dir.to_path_buf();
}

/// Send the files the picker has ticked. The picker's own Upload button reaches this
/// through `submit_sheet`, which is where every sheet's primary button lands; before that
/// the picker had no arm there and fell through the catch-all, so the sheet closed and
/// nothing was sent - the only route left was dropping a file on the window.
fn start_picked_uploads(ui: &AppWindow, ctx: &Arc<Ctx>) {
    // Counted through a slow server, pressing upload twice started two sessions for
    // the same file (two POST /api/upload/init), which is two copies. The strip is
    // the state: while a row is still sending, another press has nothing to add.
    // A queued row is already work in hand: the strip is filled before the upload
    // starts, and the second press of a double press arrives while the first file is
    // still queued.
    let rows: Vec<crate::UploadRow> = ui.global::<State>().get_uploads().iter().collect();
    if let Some(row) = running_row(&rows) {
        // The press is answered rather than dropped. A person who presses Upload and sees
        // nothing happen cannot tell a busy strip from a press that never landed, and the
        // strip is already showing the file that is in the way - so it is named here.
        let said = format!(
            "{} is still uploading. Cancel it or wait for it to finish.",
            row.name
        );
        ui.global::<State>().set_picker_note(said.into());
        return;
    }
    let files = ctx.picker_picks.lock().expect("state").clone();
    // Nothing ticked is an answer, not an outcome: the sheet stays where it is with the
    // folder the person walked to, and says so under the rows. It used to close and toast
    // it, so a mistaken press cost the whole walk back down the tree.
    if files.is_empty() {
        ui.global::<State>()
            .set_picker_note("Pick at least one file first.".into());
        return;
    }
    ui.global::<State>().set_picker_note("".into());
    ctx.picker_picks.lock().expect("state").clear();
    ui.global::<State>().set_sheet(crate::SheetKind::None);
    start_uploads(ui, ctx, files);
}

/// The switch the strip's Cancel flips. One batch runs at a time - the strip refuses a
/// second press while a row is sending - so one switch is enough, replaced at the start of
/// every batch.
static UPLOAD_CANCEL: std::sync::OnceLock<
    std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicBool>>>,
> = std::sync::OnceLock::new();

fn upload_cancel_switch() -> &'static std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicBool>>> {
    UPLOAD_CANCEL.get_or_init(|| std::sync::Mutex::new(None))
}

/// The same switch for a download. The strip's Cancel has to reach both kinds of transfer:
/// an upload stops between chunks, a download stops between blocks, and before this a
/// download had no switch at all - the row counted bytes and nothing could stop it.
static DOWNLOAD_CANCEL: std::sync::OnceLock<
    std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicBool>>>,
> = std::sync::OnceLock::new();

fn download_cancel_switch() -> &'static std::sync::Mutex<Option<Arc<std::sync::atomic::AtomicBool>>>
{
    DOWNLOAD_CANCEL.get_or_init(|| std::sync::Mutex::new(None))
}

/// Which batch of transfers the strip is showing. A worker that finishes after the strip
/// has moved on - the person pressed Resume, or started another file - must not write its
/// result into the row that replaced it: an old "Cancelled" landing on a running transfer
/// reads as the new one having failed, and an old silence count lands on a fresh bar.
static UPLOAD_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// How many stopped rows the strip keeps. One failure is worth reading after the next
/// upload has started; a growing pile of them is not, so the oldest goes.
const KEEP_STOPPED: usize = 3;

/// The rows a new batch inherits: the stopped ones, newest last, at most `KEEP_STOPPED` of
/// them. A done row is not kept - it has nothing left to say.
fn kept_stopped(rows: Vec<crate::UploadRow>, batch: &[PathBuf]) -> Vec<crate::UploadRow> {
    let mut stopped: Vec<crate::UploadRow> = rows
        .into_iter()
        // A kept reason whose file is in this batch no longer holds: the file is going up
        // again. Left in, the strip showed one file twice - a row saying it stopped and
        // could be resumed, beside the row of the transfer that had just resumed it.
        .filter(|row| !batch.iter().any(|path| row.path == path.to_string_lossy()))
        .filter(|row| row.state.as_str() == "error")
        .collect();
    if stopped.len() > KEEP_STOPPED {
        let cut = stopped.len() - KEEP_STOPPED;
        stopped.drain(0..cut);
    }
    stopped
}

/// What a finished upload says. A resume that skipped chunks says so: the client was told
/// which chunks the server already held and did not send them, so this is a count it can
/// back - and a transfer that says only "uploaded" after skipping half the file is claiming
/// less than it knows, which reads the same as claiming more.
fn upload_done_sentence(name: &str, sent: usize, skipped: usize) -> String {
    if skipped == 0 {
        format!("{} uploaded", name)
    } else {
        format!(
            "{} uploaded - the server already had {} of {} chunks",
            name,
            skipped,
            sent + skipped
        )
    }
}

/// Whether this batch stopped. The rows the strip kept belong to earlier batches, so a
/// reason kept from one of those must not hold this batch's finished rows on the strip:
/// that is how a done row came to sit there until Clear. Only the rows this batch wrote
/// are asked, which is why the count of kept rows is passed in beside the batch size.
fn batch_stopped(rows: &[crate::UploadRow], kept: usize, batch: usize) -> bool {
    rows.iter()
        .skip(kept)
        .take(batch)
        .any(|row| row.state.as_str() == "error")
}

/// Put the strip's rows on screen, and with them the count the Clear button is drawn from.
/// Every write to the strip goes through here, because a count kept by hand at fifteen call
/// sites is a count that will be wrong at one of them: the button would then sit there with
/// nothing to put away, or stay away with a reason on the strip.
fn put_uploads(state: &State, rows: ModelRc<crate::UploadRow>) {
    state.set_stopped_uploads(stopped_count(&rows.iter().collect::<Vec<_>>()));
    state.set_uploads(rows);
}

/// How many rows on the strip stopped rather than finished. A row that is still sending, or
/// one that is done, is not something Clear can put away.
fn stopped_count(rows: &[crate::UploadRow]) -> i32 {
    rows.iter()
        .filter(|row| row.state.as_str() == "error")
        .count() as i32
}

/// The row of a transfer that is still in flight, if there is one. Resume asks this before
/// it starts: a second batch would take the running transfer's rows away from under it.
fn running_row(rows: &[crate::UploadRow]) -> Option<&crate::UploadRow> {
    rows.iter().find(|row| in_flight(row))
}

/// Whether this row is work the client still owes the person: starting, queued or sending.
/// One predicate, because three places ask it - what Cancel may be pressed on, what Clear
/// leaves alone, and what is in the way of another press. A row that is in flight in one of
/// them and not the others is how a held transfer ends up with no way out but the timeout.
fn in_flight(row: &crate::UploadRow) -> bool {
    matches!(row.state.as_str(), "starting" | "queued" | "sending")
}

/// Whether Cancel can do anything for this row. Only an upload runs through the switch the
/// strip's Cancel flips: a download the server is streaming does not, so drawing the button
/// there offered a stop that never came, and pressing it relabelled the row as cancelled
/// while the bytes kept landing.
fn cancellable(row: &crate::UploadRow) -> bool {
    row.cancellable && in_flight(row)
}

/// What a row says while the server is not answering: the percentage it reached, or
/// "waiting" for a row that never got its first chunk back. Nothing for a row that is not
/// in flight - a stopped or finished row is not waiting on anybody.
fn silence_detail(state: &str, pct: i32, quiet: u64) -> Option<String> {
    match state {
        "sending" => Some(format!("{pct}% - no answer for {quiet} s")),
        "queued" | "starting" => Some(format!("waiting - no answer for {quiet} s")),
        _ => None,
    }
}

/// Says how long a transfer has been silent, on every row the client still owes work on.
/// Uploads have had this since 0.1.101 and downloads did not, so a download the server went
/// quiet on showed a frozen percentage and no words at all - which reads the same as a slow
/// one, and left the person no way to tell which of the two they were looking at. One
/// watcher for both kinds, so they cannot drift apart again.
fn watch_silence(
    ui: &AppWindow,
    generation: u64,
    last_move: Arc<std::sync::Mutex<std::time::Instant>>,
    watching: Arc<std::sync::atomic::AtomicBool>,
) {
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        while watching.load(std::sync::atomic::Ordering::Relaxed) {
            std::thread::sleep(std::time::Duration::from_secs(1));
            let quiet = last_move.lock().map(|t| t.elapsed().as_secs()).unwrap_or(0);
            let weak2 = weak.clone();
            let watching2 = watching.clone();
            let _ = slint::invoke_from_event_loop(move || {
                let Some(ui) = weak2.upgrade() else {
                    watching2.store(false, std::sync::atomic::Ordering::Relaxed);
                    return;
                };
                // A later batch is on the strip now: this watcher's clock belongs to a
                // transfer nobody is watching any more, so it stops counting.
                if UPLOAD_GEN.load(std::sync::atomic::Ordering::Relaxed) != generation {
                    watching2.store(false, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
                let state = ui.global::<State>();
                let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                // Any row the client still owes work on keeps the clock running. It used
                // to stop unless a row had reached "sending", so a transfer the server
                // never answered once - the row says "waiting" and nothing else - sat
                // there in silence for the whole ten-minute timeout.
                if !rows.iter().any(in_flight) {
                    watching2.store(false, std::sync::atomic::Ordering::Relaxed);
                    return;
                }
                if quiet < 5 {
                    return;
                }
                let mut changed = false;
                for row in rows.iter_mut() {
                    if let Some(said) = silence_detail(row.state.as_str(), row.pct, quiet) {
                        if row.detail.as_str() != said {
                            row.detail = said.into();
                            changed = true;
                        }
                    }
                }
                if changed {
                    put_uploads(&state, ModelRc::new(VecModel::from(rows)));
                }
            });
        }
    });
}

fn start_uploads(ui: &AppWindow, ctx: &Arc<Ctx>, files: Vec<PathBuf>) {
    if files.is_empty() {
        toast(ui, ctx, "Pick at least one file", true);
        return;
    }
    // A toast from the last transfer does not belong over this one. "big-slow.bin uploaded"
    // was still on screen under a different file stuck at 70%, which reads as that file
    // having gone through. The strip is the state of what is running; a toast is a moment,
    // and it ends when the next transfer starts.
    ui.global::<State>().set_toast_visible(false);
    let remote = ctx.path.lock().expect("state").clone();
    // A stopped row outlives the transfer that replaced it: its reason and its time are
    // worth reading after the next upload has started, which is the one moment they used to
    // disappear. Done rows are not kept - the strip is what is running, plus the reasons it
    // stopped.
    let mut rows: Vec<crate::UploadRow> =
        kept_stopped(ui.global::<State>().get_uploads().iter().collect(), &files);
    let kept = rows.len();
    // How many rows this batch writes. The rows before them are the ones the strip kept,
    // and they are not this batch's outcome.
    let batch = files.len();
    rows.extend(files.iter().map(|path| {
        crate::UploadRow {
            name: path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
                .into(),
            detail: "waiting".into(),
            pct: 0,
            state: "queued".into(),
            cancellable: true,
            // The row keeps its own file, so a transfer that stops can be picked up
            // again from the row instead of through the picker.
            path: path.to_string_lossy().to_string().into(),
            resume: false,
            // When this row stopped, in the clock the person reads. Empty until it stops.
            when: "".into(),
        }
    }));
    put_uploads(&ui.global::<State>(), ModelRc::new(VecModel::from(rows)));
    // This batch owns the strip from here on. Every writer below reads this number first,
    // so a transfer from an earlier batch cannot land on these rows.
    let generation = UPLOAD_GEN.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1;
    // When the server goes quiet mid-transfer, the strip used to sit on a percentage that
    // had stopped moving and say nothing at all, for as long as the transfer timeout (ten
    // minutes). A number that keeps counting is the difference between slow and gone, so
    // this watches the clock since the last byte that moved and says how long the silence
    // has lasted.
    let last_move = Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
    let watching = Arc::new(std::sync::atomic::AtomicBool::new(true));
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    if let Ok(mut slot) = upload_cancel_switch().lock() {
        *slot = Some(cancel.clone());
    }
    watch_silence(ui, generation, last_move.clone(), watching.clone());
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        for (index, path) in files.into_iter().enumerate() {
            // The strip starts with the stopped rows it kept, so this batch's rows begin
            // after them. Every write below goes through `slot`, not the batch index.
            let slot = kept + index;
            let weak_progress = weak.clone();
            let last_move = last_move.clone();
            let mut progress = move |pct: f64| {
                if let Ok(mut moved) = last_move.lock() {
                    *moved = std::time::Instant::now();
                }
                let _ = slint::invoke_from_event_loop({
                    let weak = weak_progress.clone();
                    move || {
                        if UPLOAD_GEN.load(std::sync::atomic::Ordering::Relaxed) != generation {
                            return;
                        }
                        if let Some(ui) = weak.upgrade() {
                            let state = ui.global::<State>();
                            let mut rows: Vec<crate::UploadRow> =
                                state.get_uploads().iter().collect();
                            if let Some(row) = rows.get_mut(slot) {
                                row.pct = pct.round() as i32;
                                row.detail = format!("{}%", pct.round()).into();
                                row.state = "sending".into();
                            }
                            put_uploads(&state, ModelRc::new(VecModel::from(rows)));
                        }
                    }
                });
            };
            let result = api.upload_file_cancellable(&path, &remote, &mut progress, Some(&cancel));
            // Read before the result is handed to the event loop, which takes it by value.
            let cancelled = matches!(&result, Err(err) if err.code == "cancelled");
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let _ = slint::invoke_from_event_loop({
                let weak = weak.clone();
                move || {
                    // The strip has moved on to a later batch, so this result is about a
                    // transfer whose row is no longer here.
                    if UPLOAD_GEN.load(std::sync::atomic::Ordering::Relaxed) != generation {
                        return;
                    }
                    if let Some(ui) = weak.upgrade() {
                        let state = ui.global::<State>();
                        let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                        if let Some(row) = rows.get_mut(slot) {
                            match &result {
                                Ok(_) => {
                                    row.state = "done".into();
                                    row.detail = "done".into();
                                    row.pct = 100;
                                }
                                Err(err) => {
                                    row.state = "error".into();
                                    row.detail = upload_failure(&path, err).into();
                                    // Only a transfer that stopped with chunks on the
                                    // server can be carried on; a refusal gets no button.
                                    row.resume = resumable(err);
                                    row.when = stopped_at();
                                }
                            }
                        }
                        put_uploads(&state, ModelRc::new(VecModel::from(rows)));
                        if let Ok(report) = &result {
                            state.set_toast_text(
                                upload_done_sentence(&name, report.sent, report.skipped).into(),
                            );
                            state.set_toast_visible(true);
                        }
                    }
                }
            });
            // A cancelled batch stops here: the next file in it is not started, because the
            // press was about the transfer, and starting another one is the opposite of what
            // it asked for.
            if cancelled {
                break;
            }
        }
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                load_view(&ui, &ctx);
                // A later batch owns the strip now. The listing is still refreshed - the
                // file that just finished belongs in it - but the rows are not touched.
                if UPLOAD_GEN.load(std::sync::atomic::Ordering::Relaxed) != generation {
                    return;
                }
                // The strip is for work in flight. Once every file in this batch is done
                // its rows go, rather than leaving a row of full bars under a finished
                // upload; a stopped row stays, because its reason and its time are still
                // worth reading, and Clear is how it is put away. The question is about
                // this batch's rows only: a reason kept from an earlier batch used to
                // answer it, and left this batch's done rows on the strip until Clear.
                let state = ui.global::<State>();
                let rows_now: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                if !batch_stopped(&rows_now, kept, batch) {
                    let weak = ui.as_weak();
                    let timer = std::rc::Rc::new(slint::Timer::default());
                    let stopper = timer.clone();
                    timer.start(
                        slint::TimerMode::SingleShot,
                        std::time::Duration::from_millis(1200),
                        move || {
                            if let Some(ui) = weak.upgrade() {
                                let state = ui.global::<State>();
                                let left = kept_stopped(state.get_uploads().iter().collect(), &[]);
                                put_uploads(&state, ModelRc::new(VecModel::from(left)));
                            }
                            stopper.stop();
                        },
                    );
                }
            }
        });
    });
}

/// A folder's zip, with the same one-line progress card an upload gets. The web offers
/// this twice - the toolbar's Zip (files.ts:110) and the folder row's download
/// (files.ts:273) - and both land here. A download that shows nothing until it finishes
/// is the version of this that looks broken on a slow link.
/// Debug-only: makes the zip thread stop on purpose, so the probe can show the button
/// coming back after a worker dies instead of staying disabled until the window restarts.
#[cfg(probes)]
static ZIP_STOP_ON_PURPOSE: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);

/// Holds the files page's in-flight state for as long as the worker lives. A guard rather
/// than a line at the end of the thread, because the line at the end does not run when the
/// thread unwinds: the button then stayed disabled until the window was restarted, which is
/// a worse thing to hand a person than the double send it was meant to stop.
struct FileBusy(slint::Weak<AppWindow>);

impl Drop for FileBusy {
    fn drop(&mut self) {
        let weak = self.0.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                ui.global::<State>().set_file_busy(false);
                ui.global::<State>().set_zip_busy(false);
            }
        });
    }
}

fn zip_download(ui: &AppWindow, ctx: &Arc<Ctx>, id: String, name: String) {
    // One download at a time. The button says it is working and refuses, and this is the
    // guard behind it: a second press on a slow link used to start a second archive.
    if ui.global::<State>().get_file_busy() {
        return;
    }
    ui.global::<State>().set_file_busy(true);
    ui.global::<State>().set_zip_busy(true);
    let file = if name.is_empty() {
        "files.zip".to_string()
    } else {
        format!("{name}.zip")
    };
    // The archive keeps a name already in Downloads, so the row and the sentence both say
    // the name that landed rather than the one the server sent.
    let target = free_path(&downloads_dir(), &file);
    let saved = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| file.clone());
    let row = |detail: String, pct: i32, state: &str| {
        ModelRc::new(VecModel::from(vec![crate::UploadRow {
            name: saved.clone().into(),
            detail: detail.into(),
            pct,
            state: state.into(),
            // Not a file on this machine: the server is streaming an archive, so there
            // is nothing here to pick up again.
            path: "".into(),
            resume: false,
            // When this row stopped, in the clock the person reads. Empty until it stops.
            when: "".into(),
            cancellable: false,
        }]))
    };
    put_uploads(&ui.global::<State>(), row("starting".into(), 0, "sending"));
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let _busy = FileBusy(weak.clone());
        let weak_progress = weak.clone();
        let file_for_progress = saved.clone();
        // A zip arrives in chunks with no length, so the line counts bytes up instead of
        // pretending to know a percentage. Either way it changes while the download runs,
        // which is the point: a bar that only ever says "starting" is a lie.
        let mut shown = 0u64;
        let mut progress = move |bytes: u64, total: Option<u64>| {
            let step = match total {
                Some(total) => (total / 100).max(1),
                None => 256 * 1024,
            };
            if bytes < shown + step {
                return;
            }
            shown = bytes;
            let (detail, pct) = match total {
                Some(total) if total > 0 => (
                    format!("{:.0}%", bytes as f64 / total as f64 * 100.0),
                    (bytes as f64 / total as f64 * 100.0).round() as i32,
                ),
                // No length to divide by: -1 tells the card to leave the bar out
                // rather than draw one sitting at zero for the whole download.
                _ => (crate::format::format_bytes(bytes as f64), -1),
            };
            let _ = slint::invoke_from_event_loop({
                let weak = weak_progress.clone();
                let name = file_for_progress.clone();
                move || {
                    if let Some(ui) = weak.upgrade() {
                        put_uploads(
                            &ui.global::<State>(),
                            ModelRc::new(VecModel::from(vec![crate::UploadRow {
                                name: name.clone().into(),
                                detail: detail.clone().into(),
                                pct,
                                state: "sending".into(),
                                path: "".into(),
                                resume: false,
                                // When this row stopped, in the clock the person reads. Empty until it stops.
                                when: "".into(),
                                cancellable: false,
                            }])),
                        );
                    }
                }
            });
        };
        // A panic in here used to take the whole thread down before it could say anything.
        // Caught, it becomes the answer the person needed: the archive failed.
        let attempt = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            #[cfg(probes)]
            if ZIP_STOP_ON_PURPOSE.load(std::sync::atomic::Ordering::SeqCst) {
                // Long enough that the probe can photograph the button while the worker is
                // alive: a check that only sees the recovered state would pass even if the
                // state had never been claimed at all.
                std::thread::sleep(std::time::Duration::from_millis(1500));
                panic!("the zip thread stopped on purpose");
            }
            api.download_path_to_file(
                &format!("/api/folders/{id}/zip"),
                &target,
                &mut progress,
                None,
            )
        }));
        let result = match attempt {
            Ok(result) => result,
            Err(_) => Err(crate::api::ApiError {
                status: 0,
                code: "worker".into(),
                message: "The archive failed: the download stopped before it finished.".to_string(),
            }),
        };
        let _ = slint::invoke_from_event_loop({
            let weak = weak.clone();
            move || {
                let Some(ui) = weak.upgrade() else { return };
                let state = ui.global::<State>();
                let done = |detail: String, pct: i32, state_name: &str| {
                    ModelRc::new(VecModel::from(vec![crate::UploadRow {
                        name: saved.clone().into(),
                        detail: detail.into(),
                        pct,
                        state: state_name.into(),
                        path: "".into(),
                        resume: false,
                        // When this row stopped, in the clock the person reads. Empty until it stops.
                        when: "".into(),
                        cancellable: false,
                    }]))
                };
                state.set_file_busy(false);
                match result {
                    Ok(bytes) => {
                        put_uploads(
                            &state,
                            done(crate::format::format_bytes(bytes as f64), 100, "done"),
                        );
                        // The verb first: at 320 the name is what elides, and a
                        // sentence that loses "saved to Downloads" to the ellipsis has
                        // lost the half that says anything happened.
                        toast(&ui, &ctx, &format!("Saved to Downloads: {}", saved), false);
                    }
                    Err(err) => {
                        put_uploads(&state, done(err.message.clone(), -1, "error"));
                        toast(&ui, &ctx, &human_detail(&err), true);
                    }
                }
            }
        });
    });
}

/// Takes a finished row out of the transfer strip a moment after it is done, the way a
/// finished upload goes: the strip is for work in flight, and a row that stays at "done"
/// for the rest of the session is clutter. A row that failed stays, so its sentence can
/// be read.
fn clear_strip_later(ui: &AppWindow, index: usize) {
    let weak = ui.as_weak();
    let timer = std::rc::Rc::new(slint::Timer::default());
    let stopper = timer.clone();
    timer.start(
        slint::TimerMode::SingleShot,
        std::time::Duration::from_millis(1200),
        move || {
            stopper.stop();
            if let Some(ui) = weak.upgrade() {
                let state = ui.global::<State>();
                let rows: Vec<crate::UploadRow> = state
                    .get_uploads()
                    .iter()
                    .enumerate()
                    .filter(|(i, row)| *i != index || row.state.as_str() != "done")
                    .map(|(_, row)| row)
                    .collect();
                put_uploads(&state, ModelRc::new(VecModel::from(rows)));
            }
        },
    );
    std::mem::forget(timer);
}

fn save_download(ui: &AppWindow, ctx: &Arc<Ctx>, id: &str, name: &str) {
    if ui.global::<State>().get_file_busy() {
        return;
    }
    let state = ui.global::<State>();
    state.set_file_busy(true);
    // A download is bytes on the wire, the same as an upload, so it gets a line in the
    // same strip: a greyed button and a silent window is the client knowing something
    // and not saying it. The row is appended rather than replacing the strip, so a
    // download started under a finished upload does not wipe that upload's line.
    let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
    let index = rows.len();
    // The name the row wears is the name the file is written under, worked out here so
    // the row, the sentence and the disk cannot say three things: a second copy of
    // "big9.bin" is a row saying "big9 (2).bin" from its first moment.
    let target = free_path(&downloads_dir(), &safe_file_name(name));
    let shown = target
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| name.to_string());
    rows.push(crate::UploadRow {
        name: shown.into(),
        detail: "waiting".into(),
        pct: 0,
        state: "sending".into(),
        path: "".into(),
        resume: false,
        // When this row stopped, in the clock the person reads. Empty until it stops.
        when: "".into(),
        cancellable: true,
    });
    put_uploads(&state, ModelRc::new(VecModel::from(rows)));
    // A switch of its own, so the strip's Cancel reaches the download the same way it
    // reaches an upload.
    let cancel = Arc::new(std::sync::atomic::AtomicBool::new(false));
    if let Ok(mut slot) = download_cancel_switch().lock() {
        *slot = Some(cancel.clone());
    }
    // The same clock and the same watcher the upload strip has: a download the server goes
    // quiet on says how long the quiet has lasted instead of holding a frozen percentage.
    let last_move = Arc::new(std::sync::Mutex::new(std::time::Instant::now()));
    let watching = Arc::new(std::sync::atomic::AtomicBool::new(true));
    watch_silence(
        ui,
        UPLOAD_GEN.load(std::sync::atomic::Ordering::Relaxed),
        last_move.clone(),
        watching.clone(),
    );

    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let id = id.to_string();
    let weak = ui.as_weak();
    std::thread::spawn(move || {
        let weak_progress = weak.clone();
        let last_move = last_move.clone();
        let mut progress = move |done: u64, total: Option<u64>| {
            if let Ok(mut moved) = last_move.lock() {
                *moved = std::time::Instant::now();
            }
            let _ = slint::invoke_from_event_loop({
                let weak = weak_progress.clone();
                move || {
                    if let Some(ui) = weak.upgrade() {
                        let state = ui.global::<State>();
                        let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                        if let Some(row) = rows.get_mut(index) {
                            row.state = "sending".into();
                            match total {
                                Some(total) if total > 0 => {
                                    let pct = (done as f64 / total as f64 * 100.0).min(100.0);
                                    row.pct = pct.round() as i32;
                                    row.detail = format!(
                                        "{}% of {}",
                                        pct.round() as i64,
                                        format_bytes(total as f64)
                                    )
                                    .into();
                                }
                                // No length from the server: say how much has landed
                                // rather than draw a bar stuck at zero.
                                _ => {
                                    row.pct = -1;
                                    row.detail =
                                        format!("{} so far", format_bytes(done as f64)).into();
                                }
                            }
                        }
                        put_uploads(&state, ModelRc::new(VecModel::from(rows)));
                    }
                }
            });
        };
        let result = api.download_file_to_file(&id, &target, &mut progress, Some(&cancel));
        let _ = slint::invoke_from_event_loop({
            let weak = weak.clone();
            let ctx = ctx.clone();
            move || {
                if let Some(ui) = weak.upgrade() {
                    let state = ui.global::<State>();
                    state.set_file_busy(false);
                    let mut rows: Vec<crate::UploadRow> = state.get_uploads().iter().collect();
                    if let Some(row) = rows.get_mut(index) {
                        match &result {
                            Ok(_) => {
                                row.state = "done".into();
                                row.detail = "done".into();
                                row.pct = 100;
                            }
                            Err(err) => {
                                row.state = "error".into();
                                row.pct = -1;
                                row.detail = transfer_detail(err, Transfer::Download).into();
                            }
                        }
                    }
                    put_uploads(&state, ModelRc::new(VecModel::from(rows)));
                    match result {
                        Ok(_) => {
                            // The folder's arrow already says "Saved to Downloads: name"; a
                            // file's arrow said the whole path, which reads as a machine
                            // talking. One shape for both.
                            let saved = target
                                .file_name()
                                .map(|n| n.to_string_lossy().to_string())
                                .unwrap_or_else(|| target.display().to_string());
                            toast(&ui, &ctx, &format!("Saved to Downloads: {saved}"), false);
                            clear_strip_later(&ui, index);
                        }
                        // The toast says the same thing the row does, from the same place:
                        // one kind, one sentence, both of them.
                        Err(err) => {
                            toast(&ui, &ctx, &transfer_detail(&err, Transfer::Download), true)
                        }
                    }
                }
            }
        });
    });
}

fn row_at(ui: &AppWindow, index: i32) -> Option<crate::FileItem> {
    ui.global::<State>()
        .get_rows()
        .iter()
        .nth(index.max(0) as usize)
}

fn confirm_sheet(
    ui: &AppWindow,
    ctx: &Arc<Ctx>,
    action: &str,
    title: &str,
    message: &str,
    primary: &str,
) {
    *ctx.confirm.lock().expect("state") = action.to_string();
    open_form(
        ui,
        crate::SheetKind::Confirm,
        title,
        message,
        primary,
        true,
        Vec::new(),
    );
}

fn save_setting(ui: &AppWindow, ctx: &Arc<Ctx>, key: &str, value: String) {
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let key = key.to_string();
    let state = ui.global::<State>();
    match key.as_str() {
        "theme" => state.set_theme(value.clone().into()),
        "scale" => state.set_scale(value.clone().into()),
        "density" => state.set_density(value.clone().into()),
        "reduced_motion" => state.set_motion(value.clone().into()),
        "accent" => {
            state.set_accent(value.clone().into());
            state.set_accent_label(if value.is_empty() {
                "design default".into()
            } else {
                value.to_uppercase().into()
            });
        }
        _ => {}
    }
    spawn(
        ui,
        move || api.save_settings(&serde_json::json!({ key: value })),
        move |ui, result| match result {
            Ok(()) => load_view(ui, &ctx),
            Err(err) => toast(ui, &ctx, &human_detail(&err), true),
        },
    );
}

/// The trash retention is a number in the API, so it cannot go through save_setting: that
/// path sends `{key: value}` with the value as a string, and the server only accepts a
/// number here. A string would come back 200 with the old value still stored.
fn save_auto_clean_days(ui: &AppWindow, ctx: &Arc<Ctx>, days: i32) {
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let state = ui.global::<State>();
    state.set_auto_clean_days(days);
    spawn(
        ui,
        move || api.save_settings(&serde_json::json!({ "auto_clean_days": days })),
        move |ui, result| match result {
            Ok(()) => load_view(ui, &ctx),
            Err(err) => toast(ui, &ctx, &human_detail(&err), true),
        },
    );
}

fn hours_for(label: &str) -> Option<i64> {
    match label {
        "1 hour" => Some(1),
        "1 day" => Some(24),
        "7 days" => Some(168),
        "30 days" => Some(720),
        _ => None,
    }
}

/// Every file the new-link sheet can offer, labelled by its path so two files with the
/// same name in different folders cannot be mistaken for each other. The root and one
/// folder down, which is the list the web's sheet builds (web/src/views/shares.ts:66-71).
fn shareable_files(api: &Api) -> Result<Vec<(String, String)>, crate::api::ApiError> {
    let mut out: Vec<(String, String)> = Vec::new();
    let root = api.list("/", "", "name", "asc")?;
    for file in &root.files {
        out.push((
            share_label(&root.path, &file.name, file.size),
            file.id.clone(),
        ));
    }
    for folder in &root.folders {
        // A folder that will not list is not a reason to refuse the whole sheet: the
        // files that did list are still shareable.
        if let Ok(inner) = api.list(&folder.path, "", "name", "asc") {
            for file in &inner.files {
                out.push((
                    share_label(&inner.path, &file.name, file.size),
                    file.id.clone(),
                ));
            }
        }
    }
    Ok(out)
}

fn share_label(folder: &str, name: &str, size: f64) -> String {
    let full = if folder.is_empty() || folder == "/" {
        name.to_string()
    } else {
        format!("{}/{}", folder.trim_end_matches('/'), name)
    };
    format!("{} · {}", full, crate::format::format_bytes(size))
}

fn submit_sheet(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let state = ui.global::<State>();
    // A sheet closes as soon as its request starts, so a second press arrives with no
    // sheet open. There is nothing to submit, and running the rest of this anyway sent a
    // pointless reload - and, before the trash arm closed the sheet, would have sent a
    // second delete.
    if state.get_sheet() == crate::SheetKind::None {
        return;
    }
    // The trash-selection arm needs the rows; its own handle keeps the Arc out of the
    // other arms' closures.
    let rows_ctx = ctx.clone();
    let preview_name = ctx.preview_name.lock().expect("state").clone();
    let kind = state.get_sheet();
    let target = ctx.sheet_target.lock().expect("state").clone();
    // The rename sheet opens from a row and from a folder's menu, and the two live behind
    // different routes. The row the sheet is about is in the listing in front of the
    // person, so its kind is read from there rather than kept as a second flag.
    let target_is_folder = ctx
        .rows
        .lock()
        .expect("state")
        .iter()
        .any(|row| row.is_folder && row.id.as_str() == target.as_str());
    // A sheet that ends by learning its file is gone takes the row with it, and the
    // completion below is where that news arrives.
    let sheet_target = target.clone();
    let confirm = ctx.confirm.lock().expect("state").clone();
    // The completion below reports in a different place depending on which confirm this
    // was, so the action is kept next to the closure that runs it.
    let action = confirm.clone();
    let api = ctx.api.clone();
    let ctx = ctx.clone();
    let path = ctx.path.lock().expect("state").clone();
    let sel: Vec<(String, bool)> = ctx
        .sel
        .lock()
        .expect("state")
        .iter()
        .map(|(id, is_folder)| (id.clone(), *is_folder))
        .collect();
    // A share link points at a file, and a folder id is not one: the server answers 404
    // "No such file." for it. The share action walked the raw selection, so one folder
    // ticked beside a file stopped the loop at the folder and the file got no link, with
    // an error that named neither. The web filters its selection to file ids before it
    // offers to share (files.ts:592) and this is the same filter; the trash confirm below
    // still takes folders, so it keeps the unfiltered list.
    //
    // The kind comes from the selection rather than from the rows, so a ticked file the
    // list is not showing still gets its link.
    let share_ids: Vec<String> = sel
        .iter()
        .filter(|(_, is_folder)| !*is_folder)
        .map(|(id, _)| id.clone())
        .collect();
    let name = field_value(ui, "name");
    // Kept for the refusal path: a name the server turned down comes back to the sheet it
    // was typed in, so the press can be answered without the person typing it again.
    let typed_name = name.clone();
    // The file the new-link sheet is about, by the label the dropdown shows. It carries the
    // path, so it names exactly one row.
    let share_file = field_value(ui, "file");
    let share_files = ctx.share_files.lock().expect("state").clone();
    // Enter in the field goes straight to submit, so a disabled button is not the only
    // guard: a sheet that is about a name does nothing at all without one, rather than
    // quietly choosing a default of its own.
    if matches!(kind, crate::SheetKind::NewFolder | crate::SheetKind::Rename)
        && name.trim().is_empty()
    {
        refuse(ui, "name", "Give it a name.");
        return;
    }
    if kind == crate::SheetKind::NewFolder && name.contains('/') {
        refuse(ui, "name", "A folder name cannot contain a slash.");
        return;
    }
    // A colour is only saved when it is one. The server stores an empty accent for anything
    // that is not #rrggbb, so typing "zzz" used to clear the accent a person had and answer
    // "Accent saved": a value they never chose, gone without a word. The sheet stays open
    // and the sentence lands under the field, the way the name sheets answer.
    if kind == crate::SheetKind::Accent {
        let typed = name.trim();
        if typed.is_empty() {
            refuse(ui, "name", "Fill this in first.");
            return;
        }
        if !is_hex_colour(typed) {
            refuse(ui, "name", "A hex value looks like #18181b.");
            return;
        }
    }
    // The first field is what the sheet is about (the same rule the panel used to apply by
    // disabling its button). It is checked here so the press is answered: the sheet stays
    // open, keeps what was typed, and the sentence lands under the field that is empty.
    {
        let fields: Vec<crate::FormField> = ui.global::<State>().get_fields().iter().collect();
        if let Some(first) = fields.first() {
            if first.kind != "options" && first.value.trim().is_empty() {
                let key = first.key.to_string();
                refuse(ui, &key, "Fill this in first.");
                return;
            }
        }
    }
    // A link to nothing is never sent. Both doors into the share sheet are checked here,
    // before anything leaves the machine: the Shares page's own sheet fills a FILE field,
    // and the row menu's Share link opens the same sheet about the row it was clicked on,
    // with that row's id as the target and no field at all. Until this existed the row
    // menu's door read the empty field, missed, and reported the miss as "Couldn't reach
    // the server" - the network blamed for a value the client had never put in its own
    // sheet. Now the sheet stays open and says what it is missing instead.
    let share_target_id: String = if kind == crate::SheetKind::ShareNew {
        let found = if share_file.is_empty() {
            let from_row = sheet_target.clone();
            if from_row.is_empty() {
                None
            } else {
                Some(from_row)
            }
        } else {
            share_files
                .iter()
                .find(|(label, _)| label == &share_file)
                .map(|(_, id)| id.clone())
        };
        match found {
            Some(id) => id,
            None => {
                refuse(ui, "file", "Pick a file to share.");
                return;
            }
        }
    } else {
        String::new()
    };
    // A typed destination is checked before anything moves. The sheet used to hand the
    // server whatever had been typed, so a typo closed the sheet as if the move had
    // worked and the files went nowhere. An empty field still means the root, which is
    // what the placeholder says.
    //
    // The walk costs one round trip per folder, so it runs off the UI thread and the
    // sheet's button says "Checking" while it does; the sheet stays open either way,
    // because the refusal belongs under the field it is about.
    // A token's secret is shown once and never again, so creating one opens the sheet
    // that carries it. The web does the same (webhooks.ts:227-238): "Token created", the
    // sentence about it being stored as a hash, and the curl with the secret in it.
    if kind == crate::SheetKind::TokenNew {
        // This arm keeps its sheet open while the request is out - the secret has to be
        // shown where the form was - so the button has to say something is happening and
        // refuse a second press. Without that, a slow link turns one press into two
        // tokens, and only the last secret is ever shown.
        if state.get_sheet_checking() {
            return;
        }
        state.set_sheet_checking(true);
        let maker = api.clone();
        let after = ctx.clone();
        // The curl's placeholder is replaced with the server this window is signed in to,
        // not with whatever the Connect page last showed.
        let base = api.base();
        let token_name = if name.trim().is_empty() {
            "bot".to_string()
        } else {
            name.clone()
        };
        let typed_folder = field_value(ui, "path");
        let folder = if typed_folder.is_empty() {
            "/".to_string()
        } else {
            typed_folder.clone()
        };
        // An empty or unreadable field is no limit, the way the web reads it: a number
        // that is not a number must not become a cap of zero bytes, which would refuse
        // every upload.
        let max_mb: i64 = field_value(ui, "max_mb").trim().parse().unwrap_or(0);
        let expires_hours: i64 = field_value(ui, "expires_hours").trim().parse().unwrap_or(0);
        let max_bytes = max_mb.max(0) * 1024 * 1024;
        let expires_hours = expires_hours.max(0);
        spawn(
            ui,
            move || maker.create_token(&token_name, &folder, max_bytes, expires_hours),
            move |ui, result| {
                ui.global::<State>().set_sheet_checking(false);
                match result {
                    Ok((token, secret)) => {
                        let curl = token
                            .curl
                            .replace("$KFILES_URL", &base)
                            .replace("<token>", &secret);
                        ui.global::<State>().set_token_curl(curl.into());
                        open_form(
                            ui,
                            crate::SheetKind::TokenMade,
                            "Token created",
                            "This is the only time the token is shown. It is stored as a hash.",
                            "Done",
                            false,
                            Vec::new(),
                        );
                        load_view(ui, &after);
                    }
                    Err(err) => refuse(ui, "name", &err.message),
                }
            },
        );
        return;
    }

    // An endpoint's signing secret is sent once and never again: GET
    // /api/webhooks/endpoints does not return it, so an endpoint created here with the
    // sheet closed is one nobody can verify a delivery from. This arm keeps the sheet open
    // while the request is out and then shows the secret where the form was, the way a new
    // token does and the way the web does (webhooks.ts:272-282).
    if kind == crate::SheetKind::EndpointNew {
        if state.get_sheet_checking() {
            return;
        }
        state.set_sheet_checking(true);
        let maker = api.clone();
        let after = ctx.clone();
        let endpoint_name = if name.trim().is_empty() {
            "endpoint".to_string()
        } else {
            name.clone()
        };
        let endpoint_url = field_value(ui, "url");
        // The events this endpoint is subscribed to. The web's sheet asks, defaulting to
        // "*" (webhooks.ts:257); this one asked nothing and sent three, so the other three
        // the server knows about could not be chosen from here at all.
        let events: Vec<String> = {
            let typed = field_value(ui, "events");
            let picked: Vec<String> = typed
                .split(',')
                .map(|one| one.trim().to_string())
                .filter(|one| !one.is_empty())
                .collect();
            if picked.is_empty() {
                vec!["*".to_string()]
            } else {
                picked
            }
        };
        spawn(
            ui,
            move || maker.create_endpoint(&endpoint_name, &endpoint_url, &events),
            move |ui, result| {
                ui.global::<State>().set_sheet_checking(false);
                match result {
                    Ok((_endpoint, secret)) => {
                        // The secret, and the web's own snippet for checking a delivery
                        // against it, so the two clients say the same thing.
                        let body = format!(
                            "{secret}\n\n// node\nimport {{ createHmac, timingSafeEqual }} from \"node:crypto\";\nconst expected = \"v1,\" + createHmac(\"sha256\", Buffer.from(secret.slice(6), \"base64\"))\n  .update(id + \".\" + ts + \".\" + rawBody).digest(\"base64\");\ntimingSafeEqual(Buffer.from(expected), Buffer.from(signature));"
                        );
                        ui.global::<State>().set_token_curl(body.into());
                        open_form(
                            ui,
                            crate::SheetKind::EndpointMade,
                            "Endpoint added",
                            "Verify deliveries with this secret. It cannot be shown again.",
                            "Done",
                            false,
                            Vec::new(),
                        );
                        load_view(ui, &after);
                    }
                    // The URL is what the server refuses (a private address, a scheme it
                    // will not deliver to), so the refusal belongs under that field with
                    // the server's own words, not in a toast over a closed sheet.
                    Err(err) => refuse(ui, "url", &human_detail(&err)),
                }
            },
        );
        return;
    }

    if kind == crate::SheetKind::Move {
        // The move sheet stays open while the destination is checked, so a second press
        // arrived while the first was still out and moved the selection twice - counted
        // through a slow server: two batch requests for one press pair.
        if state.get_sheet_checking() {
            return;
        }
        let typed = field_value(ui, "path");
        let from = path.clone();
        let checker = api.clone();
        let after = ctx.clone();
        state.set_sheet_checking(true);
        spawn(
            ui,
            move || resolve_folder(&checker, &from, &typed),
            move |ui, found| {
                ui.global::<State>().set_sheet_checking(false);
                match found {
                    Ok(dest) => finish_move(ui, &after, dest),
                    Err(why) => refuse(ui, "path", &why),
                }
            },
        );
        return;
    }
    // The picker is a sheet whose button is the upload itself, so it has no form to
    // submit. It used to reach the catch-all at the end of this function, which closed
    // the sheet and sent nothing.
    if kind == crate::SheetKind::Picker {
        start_picked_uploads(ui, &ctx);
        return;
    }
    let password = field_value(ui, "password");
    let expires = field_value(ui, "expires");

    let work: Box<dyn FnOnce() -> Result<String, crate::api::ApiError> + Send> = match kind {
        crate::SheetKind::NewFolder => Box::new(move || {
            api.new_folder(&path, &name)?;
            Ok("Folder created".to_string())
        }),
        crate::SheetKind::Rename => Box::new(move || {
            if target_is_folder {
                api.rename_folder(&target, &name)?;
            } else {
                api.rename_file(&target, &name)?;
            }
            Ok("Renamed".to_string())
        }),
        // Moves come through `finish_move`, after the path has been checked.
        crate::SheetKind::Move => Box::new(|| Ok(String::new())),
        // The preview sheet's Download, which is the web's `location.href =
        // api.downloadUrl(id)` (files.ts:476) through the desktop's download path.
        crate::SheetKind::Preview => Box::new(move || {
            let name = preview_name.clone();
            let bytes = api.download(&target)?;
            // The sentence comes from the path that was written, not from the name that was
            // asked for: a second download of the same preview is saved as "name (2).ext",
            // and a sentence built from the request would name the file it did not write.
            match write_download(&name, &bytes) {
                Ok(path) => Ok(saved_in_downloads(&path)),
                Err(why) => Ok(why),
            }
        }),
        crate::SheetKind::Share => Box::new(move || {
            let hours = hours_for(&expires);
            for id in &share_ids {
                api.create_share(id, hours, &password)?;
            }
            Ok(format!("{} created", plural(share_ids.len(), "link")))
        }),
        crate::SheetKind::ShareNew => Box::new(move || {
            let hours = hours_for(&expires);
            // The file this sheet is about, resolved before the closure ran: the sheet
            // will not submit without one, so nothing here can reach the server with an
            // empty id and no failure has to be invented for that case.
            let id = share_target_id.clone();
            let share = api.create_share(&id, hours, &password)?;
            Ok(format!("Link created: /s/{}", share.slug))
        }),
        // Tokens never come through here: the secret is sent once and never again, so the
        // create path opens its own sheet with the curl in it. See the TokenNew arm above.
        crate::SheetKind::Accent => Box::new(move || {
            api.save_settings(&serde_json::json!({ "accent": name }))?;
            Ok("Accent saved".to_string())
        }),
        crate::SheetKind::Confirm => Box::new(move || {
            // Every confirm says what it did. Everything here used to fall through to one
            // word, "Done", so a person who moved six rows to the trash, revoked a link and
            // emptied the trash read the same word for all three and could not tell which
            // had happened. The words are the ones the web client uses for the same actions
            // (files.ts:564, files.ts:586, shares.ts:60, connect.ts:99).
            let done: String = match confirm.as_str() {
                "trash-file" => {
                    api.trash_file(&target)?;
                    "Moved to trash".to_string()
                }
                "trash-selection" => {
                    let rows = rows_ctx.rows.lock().expect("state").clone();
                    let mut files: Vec<String> = Vec::new();
                    let mut folders = 0usize;
                    // Every ticked row goes, including the ones a search or a capped page
                    // is not showing: the sheet counted the whole selection, so the action
                    // has to be the same set. The kind is kept with the tick for exactly
                    // this - a row that is not on screen cannot say whether it is a folder.
                    for (id, is_folder) in &sel {
                        if *is_folder {
                            api.trash_folder(id)?;
                            folders += 1;
                        } else {
                            files.push(id.clone());
                        }
                    }
                    // "2 files and 1 folder", not "3 files": a mixed selection counted as
                    // files would name rows that are not files. The file part is the one
                    // that can come back short - the server skips an id whose file is no
                    // longer there and answers with the count it acted on - so the sentence
                    // is built from that count and names the rows that did not move.
                    let mut what = Vec::new();
                    let mut detail = None;
                    if !files.is_empty() {
                        let answer = api.batch(&files, "delete", None)?;
                        let skipped = skipped_ids(&api, &answer, &files, Landed::Trash, None);
                        rows_ctx
                            .batch_skipped
                            .lock()
                            .expect("state")
                            .extend(skipped.clone());
                        let (phrase, more) =
                            batch_phrase(files.len(), answer.count, &names_of(&rows, &skipped));
                        what.push(phrase);
                        detail = more;
                    }
                    if folders > 0 {
                        what.push(plural(folders, "folder"));
                    }
                    let mut said = format!("Moved {} to the trash", what.join(" and "));
                    if let Some(more) = detail {
                        said.push_str(". ");
                        said.push_str(&more);
                    }
                    said
                }
                "trash-folder" => {
                    api.trash_folder(&target)?;
                    "Folder moved to trash".to_string()
                }
                "revoke-share" => {
                    api.revoke_share(&target)?;
                    "Link revoked".to_string()
                }
                "delete-token" => {
                    api.delete_token(&target)?;
                    "Token deleted".to_string()
                }
                "delete-endpoint" => {
                    api.delete_endpoint(&target)?;
                    "Endpoint deleted".to_string()
                }
                "revoke-device" => {
                    api.revoke_device(&target)?;
                    "Device revoked".to_string()
                }
                // A plain success says nothing here: the trash page's box is for the
                // server's reason when it kept something back, and the caller names the
                // outcome in a toast (see `finish_sheet`).
                "purge" => {
                    api.purge(&target)?;
                    String::new()
                }
                "backup-all" => {
                    let bytes = api.download_path("/api/backup/all")?;
                    let note = match write_download("kfiles-backup.zip", &bytes) {
                        Ok(path) => saved_in_downloads(&path),
                        Err(why) => why,
                    };
                    return Ok(note);
                }
                "empty-trash" => {
                    // The server's sentence, when it kept something back, is the answer the
                    // person needs: it becomes this action's message.
                    if let Some(note) = api.empty_trash()? {
                        return Ok(note);
                    }
                    String::new()
                }
                _ => "Done".to_string(),
            };
            Ok(done)
        }),
        _ => Box::new(|| Ok(String::new())),
    };

    state.set_sheet(crate::SheetKind::None);
    clear_fields(ui);
    spawn(ui, work, move |ui, result| match result {
        Ok(message) => {
            // A trash action answers in the trash page's own line, not in a toast that is
            // gone in three seconds: the sentence names the file that stayed and what to
            // do about it.
            if action == "empty-trash" || action == "purge" {
                // The red box belongs to the reason it did not empty, in the server's words.
                // A plain success has no reason to give, so the box comes down and the
                // outcome is named in a toast, the way the web's trash page does it
                // (trash.ts:34 for the empty, trash.ts:68 for one item deleted for good).
                // It used to stay up and read "Done", in the colour of a failure.
                if message.is_empty() {
                    ui.global::<State>().set_trash_notice("".into());
                    let done = if action == "empty-trash" {
                        "Trash emptied"
                    } else {
                        "Deleted"
                    };
                    toast(ui, &ctx, done, false);
                } else {
                    ui.global::<State>()
                        .set_trash_notice(message.clone().into());
                }
            } else if !message.is_empty() {
                toast(ui, &ctx, &message, false);
            }
            drop_skipped(ui, &ctx);
            *ctx.sel.lock().expect("state") = HashMap::new();
            load_view(ui, &ctx);
        }
        Err(err) => {
            let on_trash = ui.global::<State>().get_view() == crate::View::Trash;
            if on_trash && (action == "purge" || action == "empty-trash") {
                ui.global::<State>()
                    .set_trash_notice(err.message.clone().into());
            } else if matches!(kind, crate::SheetKind::NewFolder | crate::SheetKind::Rename) {
                // The press was about a name, so the refusal comes back to that name: the
                // sheet reopens holding what was typed and the server's reason under the
                // field. The toast stays out of it - one answer, where the press was made.
                reopen_name_sheet(ui, kind, &typed_name, &sheet_refusal_reason(&err));
            } else {
                toast(ui, &ctx, &sheet_failure(kind, &err), true);
            }
            // The preview sheet's Download asked for the file the sheet is about, and the
            // server said it is not there. The list is still offering that row, so the app
            // would go on showing a file it has just been told is gone. It leaves now,
            // while the sentence about it is still on the screen.
            if kind == crate::SheetKind::Preview && err.status == 404 {
                drop_row(ui, &ctx, &sheet_target);
            }
        }
    });
}

/// Take one row out of the list without reloading it: the file is gone, the rest of the
/// listing is not. Selection and scroll stay where they were.
/// Take the rows a batch could not act on out of the list, on the same response that said
/// so. They are not in the folder any more, and a row that stayed would offer a file the
/// server does not have.
fn drop_skipped(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let skipped: Vec<String> = {
        let mut guard = ctx.batch_skipped.lock().expect("state");
        std::mem::take(&mut *guard)
    };
    for id in &skipped {
        drop_row(ui, ctx, id);
    }
}

fn drop_row(ui: &AppWindow, ctx: &Arc<Ctx>, id: &str) {
    ctx.rows
        .lock()
        .expect("state")
        .retain(|row| row.id.as_str() != id);
    ctx.sel.lock().expect("state").remove(id);
    let state = ui.global::<State>();
    let rows: Vec<FileItem> = state
        .get_rows()
        .iter()
        .filter(|row| row.id.as_str() != id)
        .collect();
    state.set_rows(ModelRc::new(VecModel::from(rows)));
    sync_selection(&state, ctx);
}

/// Close the move sheet and move the selection into a folder that has been checked.
fn finish_move(ui: &AppWindow, ctx: &Arc<Ctx>, dest: String) {
    ui.global::<State>().set_sheet(crate::SheetKind::None);
    clear_fields(ui);
    let api = ctx.api.clone();
    let after = ctx.clone();
    let during = ctx.clone();
    let rows = ctx.rows.lock().expect("state").clone();
    let sel: Vec<(String, bool)> = ctx
        .sel
        .lock()
        .expect("state")
        .iter()
        .map(|(id, is_folder)| (id.clone(), *is_folder))
        .collect();
    // The batch route acts on files. A folder ticked beside them is not something the move
    // can carry - the selection bar says so while it is ticked - and sending its id would
    // come back skipped and read as a folder that was already gone, while the folder sits
    // in the list untouched. So only the files are sent, and the sentence counts those.
    // The kind comes from the selection, so a file the list is not showing is still sent.
    let sent: Vec<String> = sel
        .iter()
        .filter(|(_, is_folder)| !*is_folder)
        .map(|(id, _)| id.clone())
        .collect();
    let folders = sel.len() - sent.len();
    if sent.is_empty() {
        toast(ui, ctx, "A folder cannot be moved from here.", true);
        return;
    }
    spawn(
        ui,
        move || {
            let answer = api.batch(&sent, "move", Some(&dest))?;
            // Which rows did not arrive where they were sent: the server names them when
            // it can, and when it cannot the destination is read back.
            // A row the move did not touch, as the control for the per-id checks. It is
            // taken from the files in the listing: the check asks the file route, and a
            // folder answers 404 there on every server.
            let control = control_row(
                rows.iter().map(|row| (row.id.as_str(), row.is_folder)),
                &sent,
            );
            let skipped = skipped_ids(&api, &answer, &sent, Landed::Folder, control.as_deref());
            let gone = names_of(&rows, &skipped);
            during.batch_skipped.lock().expect("state").extend(skipped);
            Ok::<String, crate::api::ApiError>(move_sentence(
                sent.len(),
                answer.count,
                &gone,
                folders,
            ))
        },
        move |ui, result| match result {
            Ok(message) => {
                toast(ui, &after, &message, false);
                drop_skipped(ui, &after);
                *after.sel.lock().expect("state") = HashMap::new();
                load_view(ui, &after);
            }
            Err(err) => toast(ui, &after, &human_detail(&err), true),
        },
    );
}

fn wire_more(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let logic = ui.global::<Logic>();

    {
        let ui = ui.clone_strong();
        logic.on_new_folder(move || {
            open_form(
                &ui,
                crate::SheetKind::NewFolder,
                "New folder",
                "It is created in the folder you are looking at.",
                "Create",
                false,
                vec![form_field(
                    "name",
                    "FOLDER NAME",
                    "",
                    "Folder name",
                    "text",
                    &[],
                )],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_rename_row(move |index| {
            let Some(row) = row_at(&ui, index) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = row.id.to_string();
            open_form(
                &ui,
                crate::SheetKind::Rename,
                "Rename",
                "",
                "Save name",
                false,
                vec![form_field("name", "NAME", &row.name, "Name", "text", &[])],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_trash_selection(move || {
            let (files, folders) = selection_counts(&ctx);
            if files + folders == 0 {
                toast(&ui, &ctx, "Select a file first", true);
                return;
            }
            // The web's words: "Move 6 files and 2 folders and everything in them to the
            // trash?" (files.ts:196-201), with what the trash can still undo.
            //
            // The counts here are of what is ticked, and nothing has been asked of the
            // server yet, so the sentence says so: a row that was deleted from another
            // session a second ago is still ticked, and "Move 2 files" would then be a
            // count of files that are not there to move. "Selected" is the one word that
            // makes the count true at the moment it is drawn; the toast afterwards reports
            // what the server did.
            let mut what = Vec::new();
            if files > 0 {
                what.push(format!("{} selected {}", files, plural_word(files, "file")));
            }
            if folders > 0 {
                what.push(format!(
                    "{} selected {} and everything in {}",
                    folders,
                    plural_word(folders, "folder"),
                    if folders == 1 { "it" } else { "them" }
                ));
            }
            let message = format!(
                "Move {} to the trash? Restorable from the trash until the retention runs out.",
                what.join(" and ")
            );
            confirm_sheet(
                &ui,
                &ctx,
                "trash-selection",
                "Move to trash",
                &message,
                "Move to trash",
            );
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_trash_row(move |index| {
            let Some(row) = row_at(&ui, index) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = row.id.to_string();
            let action = if row.is_folder {
                "trash-folder"
            } else {
                "trash-file"
            };
            // The web names what is going (files.ts:521, 543). A sheet that says only
            // "Move to trash" leaves the person guessing which row they pressed, and for a
            // folder it never said that everything inside goes with it.
            let message = if row.is_folder {
                format!(
                    "Move \u{201c}{}\u{201d} and everything in it to the trash? Restorable from the trash until the retention runs out.",
                    row.name
                )
            } else {
                format!(
                    "Move \u{201c}{}\u{201d} to the trash? Restorable from the trash until the retention runs out.",
                    row.name
                )
            };
            confirm_sheet(&ui, &ctx, action, "Move to trash", &message, "Move to trash");
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_download_row(move |index| {
            let Some(row) = row_at(&ui, index) else {
                return;
            };
            if row.is_folder {
                // The web's folder row downloads the folder as a zip (files.ts:273) and
                // the desktop said "from the web client" instead, which is a sentence
                // that admits a gap rather than a feature.
                zip_download(&ui, &ctx, row.id.to_string(), row.name.to_string());
                return;
            }
            save_download(&ui, &ctx, &row.id, &row.name);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_open_row(move |index| {
            let Some(row) = row_at(&ui, index) else {
                return;
            };
            if row.is_folder {
                *ctx.path.lock().expect("state") = row.path.to_string();
                *ctx.sel.lock().expect("state") = HashMap::new();
                load_view(&ui, &ctx);
                return;
            }
            *ctx.sheet_target.lock().expect("state") = row.id.to_string();
            // The labels are uppercase in the data, not styled here: Slint has no
            // text-transform, so the web's uppercase field labels can only arrive as
            // uppercase words. Write them that way - a mixed-case label in this list
            // looks right in the code and draws the wrong thing.
            let details = vec![
                crate::DetailRow {
                    label: "SIZE".into(),
                    value: row.size.clone(),
                },
                crate::DetailRow {
                    label: "TYPE".into(),
                    value: row.mime.clone(),
                },
                crate::DetailRow {
                    label: "PATH".into(),
                    value: row.path.clone(),
                },
                crate::DetailRow {
                    label: "CREATED".into(),
                    value: row.created_abs.clone(),
                },
                crate::DetailRow {
                    label: "MODIFIED".into(),
                    value: row.modified_abs.clone(),
                },
                crate::DetailRow {
                    label: "SHA256".into(),
                    value: crate::format::split_hash(&row.sha256).into(),
                },
            ];
            let state = ui.global::<State>();
            state.set_sheet(crate::SheetKind::Details);
            state.set_sheet_title("Details".into());
            state.set_sheet_message("".into());
            state.set_sheet_primary("Done".into());
            state.set_sheet_danger(false);
            state.set_details_hash(row.sha256.clone());
            state.set_details(ModelRc::new(VecModel::from(details)));
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        {
            let ui = ui.clone_strong();
            let ctx = ctx.clone();
            // The row menu's Share link, which is the web's: one file, the same sheet the
            // selection's Share opens (files.ts:516 opens openShare(file)).
            logic.on_share_row(move |index| {
                let Some(row) = row_at(&ui, index) else {
                    return;
                };
                *ctx.sheet_target.lock().expect("state") = row.id.to_string();
                // The file's name, because this sheet has no file field: without it the
                // sheet was about an unnamed file and the person could not tell which of
                // two rows with the same size it would hand out a link to.
                let about = format!("Share “{}”. Anyone with the link can open it.", row.name);
                open_form(
                    &ui,
                    crate::SheetKind::ShareNew,
                    "Share link",
                    &about,
                    "Create link",
                    false,
                    vec![
                        form_field(
                            "expires",
                            "EXPIRES",
                            "No expiry",
                            "",
                            "options",
                            &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                        ),
                        form_field(
                            "password",
                            "PASSWORD",
                            "",
                            "Optional password",
                            "password",
                            &[],
                        ),
                    ],
                );
            });
        }
        logic.on_share_selection(move || {
            // The bar disables Share for a folder-only selection, but a mixed one reached
            // this handler and the sheet counted folders as links it could make. The count
            // here is files only, and with none of them the sheet does not open: the web
            // says why in one sentence (files.ts:588-591).
            let count = selection_counts(&ctx).0;
            if count == 0 {
                toast(&ui, &ctx, "A share link points at one file.", true);
                return;
            }
            open_form(
                &ui,
                crate::SheetKind::Share,
                &format!("Share {}", plural(count, "file")),
                "Anyone with the link can open it.",
                "Create link",
                false,
                vec![
                    form_field(
                        "expires",
                        "EXPIRES",
                        "No expiry",
                        "",
                        "options",
                        &["No expiry", "1 hour", "1 day", "7 days", "30 days"],
                    ),
                    form_field(
                        "password",
                        "PASSWORD",
                        "",
                        "Optional password",
                        "password",
                        &[],
                    ),
                ],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_move_selection(move || {
            if ctx.sel.lock().expect("state").is_empty() {
                toast(&ui, &ctx, "Select a file first", true);
                return;
            }
            open_form(
                &ui,
                crate::SheetKind::Move,
                "Move files",
                "The folder has to exist.",
                "Move",
                false,
                vec![form_field(
                    "path",
                    "DESTINATION FOLDER",
                    "/",
                    "/photos/2026",
                    "text",
                    &[],
                )],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_upload(move || {
            let state = ui.global::<State>();
            state.set_sheet(crate::SheetKind::Picker);
            state.set_sheet_title("Choose files to upload".into());
            state.set_sheet_message("Pick one or more files. They upload in 4 MiB chunks, and picking the same file again continues where a dropped transfer stopped.".into());
            state.set_sheet_primary("Upload".into());
            state.set_sheet_danger(false);
            state.set_picker_note("".into());
            clear_fields(&ui);
            clear_details(&ui);
            let dir = ctx.picker_dir.lock().expect("state").clone();
            picker_list(&ui, &ctx, &dir);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_picker_open(move |path| {
            let dir = PathBuf::from(path.to_string());
            picker_list(&ui, &ctx, &dir);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_picker_toggle(move |index| {
            // A tick or a step into another folder is the person answering, so the
            // sentence about an empty press stops being true.
            ui.global::<State>().set_picker_note("".into());
            let items: Vec<crate::PickItem> = ui.global::<State>().get_picker().iter().collect();
            let Some(item) = items.get(index.max(0) as usize) else {
                return;
            };
            if item.is_folder {
                let dir = PathBuf::from(item.path.to_string());
                picker_list(&ui, &ctx, &dir);
                return;
            }
            let path = PathBuf::from(item.path.to_string());
            {
                let mut picks = ctx.picker_picks.lock().expect("state");
                if let Some(pos) = picks.iter().position(|p| p == &path) {
                    picks.remove(pos);
                } else {
                    picks.push(path);
                }
            }
            let dir = ctx.picker_dir.lock().expect("state").clone();
            picker_list(&ui, &ctx, &dir);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_picker_up(move || {
            let dir = ctx.picker_dir.lock().expect("state").clone();
            if let Some(parent) = dir.parent() {
                let parent = parent.to_path_buf();
                picker_list(&ui, &ctx, &parent);
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_picker_hidden(move || {
            let show = !ui.global::<State>().get_picker_show_hidden();
            ui.global::<State>().set_picker_show_hidden(show);
            let dir = ctx.picker_dir.lock().expect("state").clone();
            picker_list(&ui, &ctx, &dir);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_upload_paths(move || {
            start_picked_uploads(&ui, &ctx);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_can_drop(|data| data.has_file_paths());
        logic.on_dropped_files(move |data| {
            let paths: Vec<PathBuf> = match data.file_paths() {
                Ok(paths) => paths.map(|p| p.to_path_buf()).collect(),
                Err(_) => Vec::new(),
            };
            // Files only. A folder dropped on the window is not a folder upload - the web
            // does not do one either - and saying so is better than uploading nothing.
            let files: Vec<PathBuf> = paths.into_iter().filter(|p| p.is_file()).collect();
            if files.is_empty() {
                toast(
                    &ui,
                    &ctx,
                    "Drop files to upload them. A folder is not uploaded this way.",
                    true,
                );
                return;
            }
            let busy = ui.global::<State>().get_uploads().iter().any(|row| {
                let state = row.state.as_str();
                state == "queued" || state == "sending" || state == "starting"
            });
            if busy {
                toast(&ui, &ctx, "An upload is already running.", true);
                return;
            }
            start_uploads(&ui, &ctx, files);
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        // A share path opens for anyone, so it is a link and says so. An API path is an
        // address that answers 401 without this session; calling that a link promises the
        // person a URL they can hand on when they cannot.
        logic.on_copy_address(move |path| {
            let base = ui.global::<State>().get_server().to_string();
            let full = crate::format::absolute_url(&base, &path);
            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(full)) {
                Ok(()) => toast(&ui, &ctx, "Address copied", false),
                Err(err) => toast(&ui, &ctx, &format!("Could not copy: {}", err), true),
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_copy_link(move |path| {
            let base = ui.global::<State>().get_server().to_string();
            let full = crate::format::absolute_url(&base, &path);
            match arboard::Clipboard::new().and_then(|mut clipboard| clipboard.set_text(full)) {
                Ok(()) => toast(&ui, &ctx, "Link copied", false),
                Err(err) => toast(&ui, &ctx, &format!("Could not copy: {}", err), true),
            }
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_toggle_log_row(move |index| {
            let state = ui.global::<State>();
            let mut rows: Vec<crate::LogItem> = state.get_logs().iter().collect();
            if let Some(row) = rows.get_mut(index.max(0) as usize) {
                row.open = !row.open;
                state.set_logs(ModelRc::new(VecModel::from(rows)));
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_open_link(move |url| {
            let base = ui.global::<State>().get_server().to_string();
            let full = crate::format::absolute_url(&base, &url);
            match open_url(&full) {
                Ok(()) => {}
                Err(err) => toast(&ui, &ctx, &format!("Could not open the link: {err}"), true),
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_copy_text(move |text| {
            match arboard::Clipboard::new()
                .and_then(|mut clipboard| clipboard.set_text(text.to_string()))
            {
                Ok(()) => toast(&ui, &ctx, "Copied", false),
                Err(err) => toast(&ui, &ctx, &format!("Could not copy: {}", err), true),
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_revoke_share(move |index| {
            let shares: Vec<crate::ShareItem> = ui.global::<State>().get_shares().iter().collect();
            let Some(share) = shares.get(index.max(0) as usize) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = share.id.to_string();
            // Twelve links can point at the same file, so the sheet names which one: the
            // file, and the /s/ path that tells this link from its neighbours. Same
            // sentence the web uses (web/src/views/shares.ts).
            let slug = share.url.rsplit("/s/").next().unwrap_or("");
            confirm_sheet(
                &ui,
                &ctx,
                "revoke-share",
                "Revoke this link",
                &format!(
                    "The link /s/{} to {} stops working immediately for anyone holding it.",
                    slug, share.name
                ),
                "Revoke",
            );
        });
    }
}

fn wire_actions(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let logic = ui.global::<Logic>();

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_sheet_submit(move || submit_sheet(&ui, &ctx));
    }
    {
        let ui = ui.clone_strong();
        logic.on_sheet_close(move || {
            ui.global::<State>().set_sheet(crate::SheetKind::None);
        });
    }
    {
        let ctx = ctx.clone();
        logic.on_sheet_shown(move || {
            *ctx.sheet_opened_at.lock().expect("state") = Instant::now();
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_sheet_scrim_clicked(move || {
            // 220 ms: long enough for the second click of a double click, far too short
            // to be somebody deciding to dismiss the sheet. Do not lengthen it.
            let opened = *ctx.sheet_opened_at.lock().expect("state");
            if opened.elapsed().as_millis() < 220 {
                return;
            }
            ui.global::<State>().set_sheet(crate::SheetKind::None);
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_field_typed(move |key, value| {
            let fields = ui.global::<State>().get_fields();
            // Change the one row, in place. Handing the sheet a brand new model on every
            // keystroke rebuilt its field components, and the field being typed into went
            // with them: the name lost everything after its first character, and the next
            // click put the caret back at the start. The value still has to reach the model,
            // because that is where the sheet's submit reads it from.
            for i in 0..fields.row_count() {
                if let Some(mut field) = fields.row_data(i) {
                    if field.key == key {
                        field.value = value.clone();
                        fields.set_row_data(i, field);
                        break;
                    }
                }
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_new_share(move || {
            // The web's sheet asks which file (web/src/views/shares.ts:66-78): every file in
            // the root and one folder down, with the first one as a default the person can
            // see and change. This sheet had no file field at all and shared whatever the
            // listing behind the page held first, so "New link" on the Shares page could
            // hand out a link to a file nobody chose, and on a window that had not listed
            // anything yet it said "Upload a file first" with files on the server.
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            spawn(
                &ui,
                move || shareable_files(&api),
                move |ui, result| match result {
                    Ok(files) if files.is_empty() => {
                        toast(ui, &ctx2, "Upload a file first", true);
                    }
                    Ok(files) => {
                        let labels: Vec<String> = files.iter().map(|(l, _)| l.clone()).collect();
                        let refs: Vec<&str> = labels.iter().map(|l| l.as_str()).collect();
                        let first = labels[0].clone();
                        *ctx2.share_files.lock().expect("state") = files;
                        *ctx2.sheet_target.lock().expect("state") = first.clone();
                        open_form(
                            ui,
                            crate::SheetKind::ShareNew,
                            "New share link",
                            "Anyone with the link can open it.",
                            "Create",
                            false,
                            vec![
                                form_field("file", "FILE", &first, "", "options", &refs),
                                form_field(
                                    "expires",
                                    "EXPIRES",
                                    "No expiry",
                                    "",
                                    "options",
                                    &["No expiry", "1 day", "7 days", "30 days"],
                                ),
                                form_field(
                                    "password",
                                    "PASSWORD",
                                    "",
                                    "Optional password",
                                    "password",
                                    &[],
                                ),
                            ],
                        );
                    }
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_new_token(move || {
            open_form(
                &ui,
                crate::SheetKind::TokenNew,
                "New inbound token",
                "Bots upload with POST /hook/<token>.",
                "Create",
                false,
                // The web's form asks four things (webhooks.ts:205-207): a name, the
                // folder the bot uploads into, a size cap and an expiry. This form asked
                // two, so a token made from the desktop could not be capped or given an
                // expiry at all - two limits the server accepts and the page beside it
                // offers. Both are optional: an empty field sends 0, which is no limit.
                vec![
                    form_field("name", "NAME", "", "Camera", "text", &[]),
                    form_field("path", "FOLDER", "/", "/backups", "text", &[]),
                    form_field("max_mb", "MAX SIZE (MB)", "", "No cap", "text", &[]),
                    form_field("expires_hours", "EXPIRES (HOURS)", "", "Never", "text", &[]),
                ],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_toggle_token(move |index| {
            let tokens: Vec<crate::TokenItem> = ui.global::<State>().get_tokens().iter().collect();
            let Some(token) = tokens.get(index.max(0) as usize) else {
                return;
            };
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            let id = token.id.to_string();
            let enabled = !token.enabled;
            spawn(
                &ui,
                move || api.set_token_enabled(&id, enabled),
                move |ui, result| match result {
                    Ok(()) => load_view(ui, &ctx2),
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_delete_token(move |index| {
            let tokens: Vec<crate::TokenItem> = ui.global::<State>().get_tokens().iter().collect();
            let Some(token) = tokens.get(index.max(0) as usize) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = token.id.to_string();
            confirm_sheet(
                &ui,
                &ctx,
                "delete-token",
                "Delete token",
                // The web client says "Any bot still using <prefix>… will get 404." and names
                // the token itself. This said "the endpoint", which is the other list: the
                // thing being deleted here is an inbound token, and a bot uploads with it.
                "Any bot still using this token will get 404.",
                "Delete",
            );
        });
    }
    {
        // The web's Show curl sheet, for a token that already exists: the secret is gone,
        // so the curl says "…the token you saved…" where the secret goes, exactly as the
        // web does (webhooks.ts:114-122). This is the token's own curl, not a guess at it:
        // the model carried it and nothing drew it.
        let ui = ui.clone_strong();
        logic.on_token_curl(move |index| {
            let tokens: Vec<crate::TokenItem> = ui.global::<State>().get_tokens().iter().collect();
            let Some(token) = tokens.get(index.max(0) as usize) else {
                return;
            };
            let base = ui.global::<State>().get_server().to_string();
            let curl = token
                .curl
                .to_string()
                .replace("$KFILES_URL", &base)
                // Shell-shaped, because this block is meant to be copied and run: a
                // placeholder like "_the token you saved_" is a literal string in a shell,
                // so a person who pastes it without reading gets a 401 that explains
                // nothing. $KFILES_TOKEN is a hole to fill, and running it unset fails
                // where the token belongs rather than in the middle of the command.
                .replace("<token>", "$KFILES_TOKEN");
            let title = format!("{} \u{00b7} curl", token.name);
            ui.global::<State>().set_token_curl(curl.into());
            open_form(
                &ui,
                crate::SheetKind::TokenMade,
                &title,
                "The token is shown once, when you create it. If you did not save it, make a new one.",
                "Done",
                false,
                Vec::new(),
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_token_log(move |index| {
            let tokens: Vec<crate::TokenItem> = ui.global::<State>().get_tokens().iter().collect();
            let Some(token) = tokens.get(index.max(0) as usize) else {
                return;
            };
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            let id = token.id.to_string();
            let name = token.name.to_string();
            spawn(
                &ui,
                move || api.token_log(&id),
                move |ui, result| match result {
                    Ok(hits) => {
                        let rows: Vec<crate::LogItem> = hits
                            .iter()
                            .map(|hit| crate::LogItem {
                                title: format!(
                                    "{} {} · {} · {}",
                                    hit.result,
                                    hit.status,
                                    hit.ip,
                                    crate::format::relative_time(hit.ts)
                                )
                                .into(),
                                detail: format!(
                                    "{} · {}",
                                    crate::format::format_bytes(hit.bytes as f64),
                                    hit.filename.clone().unwrap_or_default()
                                )
                                .into(),
                                ok: hit.status < 400,
                                // An inbound hit is one request: there is no delivery
                                // error behind it, so the row has nothing to disclose.
                                error: "".into(),
                                open: false,
                            })
                            .collect();
                        let state = ui.global::<State>();
                        state.set_log_title(name.into());
                        state.set_logs(ModelRc::new(VecModel::from(rows)));
                        state.set_logs_open(true);
                    }
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_new_endpoint(move || {
            open_form(
                &ui,
                crate::SheetKind::EndpointNew,
                "New outbound endpoint",
                // Named from the list the server publishes, not typed here: a copy is a
                // second list, and the two drift. Empty when the list could not be read, in
                // which case the hint says less rather than guessing.
                &events_hint(&ui),
                "Create",
                false,
                vec![
                    form_field("name", "NAME", "", "Laptop", "text", &[]),
                    form_field(
                        "url",
                        "URL",
                        "https://",
                        "https://example.com/hook",
                        "text",
                        &[],
                    ),
                    // The web's field, defaulting to every event the way its "*" does
                    // (webhooks.ts:257). Empty means all of them, not none.
                    form_field(
                        "events",
                        "EVENTS (* OR COMMA SEPARATED)",
                        "*",
                        "*",
                        "text",
                        &[],
                    ),
                ],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_test_endpoint(move |index| {
            let endpoints: Vec<crate::EndpointItem> =
                ui.global::<State>().get_endpoints().iter().collect();
            let Some(endpoint) = endpoints.get(index.max(0) as usize) else {
                return;
            };
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            let id = endpoint.id.to_string();
            spawn(
                &ui,
                move || api.test_endpoint(&id),
                move |ui, result| match result {
                    // Same two sentences the web uses. "Test event sent" was a claim the
                    // client could not keep: the route reports the endpoint's answer, and
                    // example.com refusing the ping still counted as sent.
                    Ok(ping) if ping.ok => toast(
                        ui,
                        &ctx2,
                        &format!("Ping delivered ({})", ping.status),
                        false,
                    ),
                    Ok(ping) => toast(
                        ui,
                        &ctx2,
                        &format!(
                            "Ping failed ({}). The endpoint did not accept it.",
                            ping.status
                        ),
                        true,
                    ),
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_delete_endpoint(move |index| {
            let endpoints: Vec<crate::EndpointItem> =
                ui.global::<State>().get_endpoints().iter().collect();
            let Some(endpoint) = endpoints.get(index.max(0) as usize) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = endpoint.id.to_string();
            confirm_sheet(
                &ui,
                &ctx,
                "delete-endpoint",
                "Delete endpoint",
                "No more events are delivered to it.",
                "Delete",
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_endpoint_log(move |index| {
            let endpoints: Vec<crate::EndpointItem> =
                ui.global::<State>().get_endpoints().iter().collect();
            let Some(endpoint) = endpoints.get(index.max(0) as usize) else {
                return;
            };
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            let id = endpoint.id.to_string();
            let name = endpoint.name.to_string();
            spawn(
                &ui,
                move || api.endpoint_log(&id),
                move |ui, result| match result {
                    Ok(deliveries) => {
                        let rows: Vec<crate::LogItem> = deliveries
                            .iter()
                            .map(|d| crate::LogItem {
                                title: format!(
                                    "{} · {} · {}",
                                    d.kind,
                                    d.state,
                                    plural(d.attempts as usize, "attempt")
                                )
                                .into(),
                                // The web puts a sentence here and keeps the raw error
                                // behind a "Raw error" disclosure (webhooks.ts:171-179).
                                // This row had the raw text in the sentence's place, cut
                                // to one line, so a dead delivery explained nothing.
                                detail: format!(
                                    "{} · {}",
                                    crate::format::relative_time(d.created_at),
                                    crate::format::delivery_reason(
                                        &d.state,
                                        d.last_status,
                                        d.last_error.as_deref()
                                    )
                                )
                                .into(),
                                ok: d.last_status.map(|s| s < 400).unwrap_or(false),
                                // The web offers the raw text only on a delivery that did
                                // not arrive (webhooks.ts:171-179); the same rule here, and
                                // the disclosure is closed until a person asks for it.
                                error: if d.state == "delivered" {
                                    "".into()
                                } else {
                                    d.last_error.clone().unwrap_or_default().into()
                                },
                                open: false,
                            })
                            .collect();
                        let state = ui.global::<State>();
                        state.set_log_title(name.into());
                        state.set_logs(ModelRc::new(VecModel::from(rows)));
                        state.set_logs_open(true);
                    }
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_close_log(move || {
            ui.global::<State>().set_logs_open(false);
        });
    }
}

fn wire_rest(ui: &AppWindow, ctx: &Arc<Ctx>) {
    let logic = ui.global::<Logic>();

    {
        // The pairing code lives five minutes and the card says how much of that is left.
        // The web counts down every second (web/src/views/connect.ts:56); this client wrote
        // the sentence once, so at the fourth minute it still claimed five, and after the
        // fifth it claimed five with a code the server had already thrown away. One tick a
        // second, and it only writes when a code exists.
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            std::time::Duration::from_millis(1000),
            move || {
                let at = *ctx.pair_expires.lock().expect("state");
                if at > 0 {
                    // A tick that writes the same sentence again marks the card dirty once a
                    // second for nothing. The minute only changes sixty times an hour.
                    let line = pair_expiry_line(at);
                    let state = ui.global::<State>();
                    if state.get_pair_expiry().as_str() != line {
                        state.set_pair_expiry(line.into());
                    }
                }
            },
        );
        std::mem::forget(timer);
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_new_pair_code(move || {
            // Counted through a slow server: two presses made two pairing codes, and the
            // second is the one on screen, so the first was a code nobody ever saw. One at
            // a time, with the same in-flight flag the files page uses.
            if ui.global::<State>().get_file_busy() {
                return;
            }
            ui.global::<State>().set_file_busy(true);
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            spawn(
                &ui,
                move || api.pair_qr(),
                move |ui, result| {
                    ui.global::<State>().set_file_busy(false);
                    match result {
                        Ok(qr) => {
                            let fingerprint = ui.global::<State>().get_fingerprint().to_string();
                            let devices: Vec<Device> = Vec::new();
                            apply_connect(ui, &ctx2, &qr, &devices, &fingerprint);
                            load_view(ui, &ctx2);
                        }
                        Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                    }
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_refresh_devices(move || load_view(&ui, &ctx));
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_revoke_device(move |index| {
            let devices: Vec<crate::DeviceItem> =
                ui.global::<State>().get_devices().iter().collect();
            let Some(device) = devices.get(index.max(0) as usize) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = device.id.to_string();
            confirm_sheet(
                &ui,
                &ctx,
                "revoke-device",
                "Revoke device",
                // The web names the device here, and a person reading a confirmation wants
                // to know which one loses access.
                &format!("{} loses access immediately.", device.name),
                "Revoke",
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_restore_item(move |index| {
            // Counted through a slow server, a double press restored the same item twice:
            // the trash list does not change until the answer lands, so the row was still
            // there for the second press.
            if ui.global::<State>().get_file_busy() {
                return;
            }
            let items: Vec<crate::TrashItem> = ui.global::<State>().get_trash().iter().collect();
            let Some(item) = items.get(index.max(0) as usize) else {
                return;
            };
            ui.global::<State>().set_file_busy(true);
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            let id = item.id.to_string();
            spawn(
                &ui,
                move || api.restore(&id),
                move |ui, result| {
                    ui.global::<State>().set_file_busy(false);
                    match result {
                        Ok(()) => {
                            toast(ui, &ctx2, "Restored", false);
                            load_view(ui, &ctx2);
                        }
                        Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                    }
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_purge_item(move |index| {
            let items: Vec<crate::TrashItem> = ui.global::<State>().get_trash().iter().collect();
            let Some(item) = items.get(index.max(0) as usize) else {
                return;
            };
            *ctx.sheet_target.lock().expect("state") = item.id.to_string();
            // The web names the row that is going, and for a folder it says the contents go
            // with it (trash.ts:51, 71). This sheet said only "It cannot be recovered.", so
            // a person who pressed Delete on a folder was never told that the files inside
            // it were part of the same press - and the Files page already says exactly that
            // when it moves a folder to the trash.
            let message = if item.is_folder {
                format!(
                    "\u{201c}{}\u{201d} and everything in it cannot be recovered.",
                    item.name
                )
            } else {
                format!("\u{201c}{}\u{201d} cannot be recovered.", item.name)
            };
            confirm_sheet(&ui, &ctx, "purge", "Delete forever", &message, "Delete");
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_empty_trash(move || {
            confirm_sheet(
                &ui,
                &ctx,
                "empty-trash",
                "Empty trash",
                "Every item in the trash is deleted for good.",
                "Delete forever",
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_theme(move |value| save_setting(&ui, &ctx, "theme", value.to_string()));
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_scale(move |value| save_setting(&ui, &ctx, "scale", value.to_string()));
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_density(move |value| save_setting(&ui, &ctx, "density", value.to_string()));
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_auto_clean_days(move |value| {
            // A string from the segmented control; anything that is not a number is not a
            // choice this row can produce, so it is ignored rather than sent as zero.
            if let Ok(days) = value.to_string().parse::<i32>() {
                if days > 0 {
                    save_auto_clean_days(&ui, &ctx, days);
                }
            }
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_set_motion(move |value| {
            save_setting(&ui, &ctx, "reduced_motion", value.to_string())
        });
    }
    {
        let ui = ui.clone_strong();
        logic.on_set_accent(move || {
            let current = ui.global::<State>().get_accent().to_string();
            // The field starts empty when no accent is set. It used to start at #18181b, so
            // opening the sheet to look and pressing Save gave a person an accent they had
            // never chosen: looking turned into committing. The placeholder carries the
            // colour actually in effect (the design's own accent) instead, so an empty field
            // still says what the page is drawing.
            let in_effect = {
                let drawn = ui.global::<crate::Theme>().get_accent().color();
                format!(
                    "#{:02x}{:02x}{:02x}",
                    drawn.red(),
                    drawn.green(),
                    drawn.blue()
                )
            };
            open_form(
                &ui,
                crate::SheetKind::Accent,
                "Accent colour",
                "A hex value, used only for selection, focus and active indicators.",
                "Save",
                false,
                vec![form_field("name", "HEX", &current, &in_effect, "text", &[])],
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_clear_accent(move || save_setting(&ui, &ctx, "accent", String::new()));
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_open_preview(move |index| {
            let Some(row) = row_at(&ui, index) else {
                return;
            };
            if row.is_folder {
                return;
            }
            *ctx.sheet_target.lock().expect("state") = row.id.to_string();
            *ctx.preview_name.lock().expect("state") = row.name.to_string();
            {
                let state = ui.global::<State>();
                state.set_preview_kind("none".into());
                state.set_preview_image(slint::Image::default());
                state.set_preview_link(format!("/api/files/{}", row.id).into());
            }
            open_form(
                &ui,
                crate::SheetKind::Preview,
                &row.name,
                "",
                "Download",
                false,
                Vec::new(),
            );
            // The web previews text in the sheet (files.ts:455-467): a mono block of the
            // first 200,000 characters, "Loading..." until it arrives, and a sentence with
            // the server's reason when it cannot be read. The desktop used to leave every
            // text file on the "no preview for this type" line.
            let is_text = row.mime.starts_with("text/") || row.mime == "application/json";
            let opens_elsewhere = row.mime == "application/pdf" || row.mime.starts_with("video/");
            if opens_elsewhere {
                // The web shows a PDF or a video in a modal. This client has no renderer for
                // either, so the row's Preview saves the file and hands it to the desktop,
                // and the sheet says which of the two happened.
                {
                    let state = ui.global::<State>();
                    state.set_preview_kind("opens".into());
                    state.set_preview_text("Opening in your default app…".into());
                }
                let api = ctx.api.clone();
                let id = row.id.to_string();
                let name = row.name.to_string();
                spawn(
                    &ui,
                    move || api.download(&id).map(|bytes| (bytes, name)),
                    move |ui, result| {
                        let state = ui.global::<State>();
                        match result {
                            Ok((bytes, name)) => {
                                let dir = open_target_dir();
                                let _ = std::fs::create_dir_all(&dir);
                                let path = dir.join(safe_file_name(&name));
                                match std::fs::write(&path, &bytes) {
                                    Ok(()) => match open_in_default_app(&path) {
                                        Ok(()) => state.set_preview_text(
                                            format!("Opened in your default app: {}", name).into(),
                                        ),
                                        Err(err) => state.set_preview_text(
                                            format!("This file could not be opened. {}", err)
                                                .into(),
                                        ),
                                    },
                                    Err(err) => state.set_preview_text(
                                        format!("This file could not be saved. {}", err).into(),
                                    ),
                                }
                            }
                            Err(err) => state.set_preview_text(
                                format!("This file could not be read. {}", err.message).into(),
                            ),
                        }
                    },
                );
            } else if is_text {
                {
                    let state = ui.global::<State>();
                    state.set_preview_kind("text".into());
                    state.set_preview_text("Loading…".into());
                }
                let api = ctx.api.clone();
                let id = row.id.to_string();
                spawn(
                    &ui,
                    move || api.download(&id),
                    move |ui, result| {
                        let state = ui.global::<State>();
                        match result {
                            Ok(bytes) => {
                                let text = String::from_utf8_lossy(&bytes);
                                let shown: String = text.chars().take(200_000).collect();
                                state.set_preview_text(shown.into());
                            }
                            Err(err) => state.set_preview_text(
                                format!("This file could not be read. {}", err.message).into(),
                            ),
                        }
                    },
                );
            } else {
                // The picture is the same 320 px thumbnail the grid already asks for, so a
                // type the server cannot make a preview of simply keeps the sentence.
                let api = ctx.api.clone();
                let id = row.id.to_string();
                spawn(
                    &ui,
                    move || api.thumb(&id).ok().and_then(|bytes| decode_preview(&bytes)),
                    move |ui, result| {
                        if let Some(pixels) = result {
                            let state = ui.global::<State>();
                            state.set_preview_kind("image".into());
                            state.set_preview_image(preview_image(&pixels));
                        }
                    },
                );
            }
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_zip_folder(move || {
            let ctx2 = ctx.clone();
            let id = ctx.folder_id.lock().expect("state").clone();
            let name = ctx.folder_name.lock().expect("state").clone();
            if id.is_empty() {
                toast(&ui, &ctx, "Nothing to zip yet", true);
                return;
            }
            // The web's toolbar Zip is a plain link to this endpoint; here the bytes come
            // back through the same progress path the folder row uses.
            zip_download(&ui, &ctx2, id, name);
        });
    }

    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_export_all(move || {
            let api = ctx.api.clone();
            let ctx2 = ctx.clone();
            spawn(
                &ui,
                move || api.download_path("/api/settings/export-all"),
                move |ui, result| match result {
                    Ok(bytes) => match write_download("kfiles-export.zip", &bytes) {
                        Ok(path) => toast(ui, &ctx2, &saved_in_downloads(&path), false),
                        Err(err) => toast(ui, &ctx2, &err, true),
                    },
                    Err(err) => toast(ui, &ctx2, &human_detail(&err), true),
                },
            );
        });
    }
    {
        let ui = ui.clone_strong();
        let ctx = ctx.clone();
        logic.on_backup_all(move || {
            // The web client asks the server what a backup would be and puts that number in
            // a confirm before anything downloads (settings.ts:103). Pressing the button
            // here used to start the whole archive straight away, with no size and no
            // question, which on a real store is a two-gigabyte surprise in Downloads.
            let api = ctx.api.clone();
            let ui2 = ui.as_weak();
            let ctx2 = ctx.clone();
            std::thread::spawn(move || {
                let (bytes, files) = api.backup_estimate().unwrap_or((0.0, 0));
                let _ = slint::invoke_from_event_loop(move || {
                    let Some(ui) = ui2.upgrade() else { return };
                    confirm_sheet(
                        &ui,
                        &ctx2,
                        "backup-all",
                        "Backup all files",
                        &format!(
                            "This downloads every stored file as one zip: {} across {} file(s).",
                            crate::format::format_bytes(bytes),
                            files
                        ),
                        "Download backup",
                    );
                });
            });
        });
    }
}

/// Write a downloaded archive into the user's Downloads folder, the same place a
/// browser would put it.
/// Where a download lands: the same Downloads folder the app has always used, so a zip
/// is beside the files it was saved from rather than somewhere new.
/// Where downloads go: the folder the web's browser would put them in.
pub fn downloads_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join("Downloads")
}

/// The name a download is saved under. The server's name is data, and a file called
/// `../../.ssh/authorized_keys` would be written three folders above the one it was meant
/// for. Only the last path part survives, and a name with nothing left in it becomes
/// "download".
///
/// A leading dot is part of the name. It was trimmed away, so downloading `.env` wrote a
/// file called `env` - a name that means nothing to the program that reads it, and the
/// one place the two clients disagreed: the web's row link carries `download={file.name}`
/// and the server's `content-disposition` carries the name as stored, so a browser saves
/// `.env` as `.env`. Only a name that is nothing but dots is refused, because `.` and
/// `..` are the folders themselves.
pub fn safe_file_name(name: &str) -> String {
    let last = name.rsplit(['/', '\\']).next().unwrap_or("").trim();
    if last.is_empty() || last.chars().all(|c| c == '.') {
        "download".to_string()
    } else {
        last.to_string()
    }
}

/// A path that is not taken yet. Saving a second file with the same name used to replace
/// the first without a word; it becomes "name (2).ext" instead.
pub fn free_path(dir: &std::path::Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => (stem.to_string(), format!(".{ext}")),
        _ => (name.to_string(), String::new()),
    };
    for n in 2..1000 {
        let candidate = dir.join(format!("{stem} ({n}){ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem} (1000){ext}"))
}

/// The sentence for a file that was written to the person's Downloads folder: the file's
/// name and the folder named plainly, never the absolute path. A path's length depends on
/// where the person's home directory is, so a toast carrying one runs out of window on a
/// narrow screen for reasons nothing in the code shows. Backup and Export used to be the
/// only two places that printed `path.display()`, so they were the only two that could.
fn saved_in_downloads(path: &Path) -> String {
    match path.file_name() {
        Some(name) => format!("Saved to Downloads: {}", name.to_string_lossy()),
        None => "Saved to Downloads".to_string(),
    }
}

fn write_download(name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    write_download_to(&downloads_dir(), name, bytes)
}

/// The write itself, against a folder the caller names so the rule can be tested without
/// touching the person's own Downloads. A name already in the folder is kept: the second
/// save becomes "name (2).ext", the same rule the listing's download follows. A backup
/// taken twice in a day used to leave one file, and nothing said so.
fn write_download_to(dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, String> {
    std::fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let path = free_path(dir, &safe_file_name(name));
    std::fs::write(&path, bytes).map_err(|err| err.to_string())?;
    Ok(path)
}

/// Upload one file with the same code the window uses, and print the chunk progress.
/// `--upload` exists so the transfer can be proved without a person clicking.
/// Proof that a continued upload skips the chunks the server already holds. Behind
/// --resume-probe; no normal launch reaches it. The log it returns is meant to be
/// read: counts and hashes, not a pass mark.
/// Prints what Export all and Backup all actually return. Behind --downloads-probe.
#[cfg(probes)]
pub fn downloads_probe(server: &str, dir: &std::path::Path) -> Result<String, String> {
    // The probe writes into the directory it was given, so it makes it: without this a
    // run against a directory that did not exist failed with a bare "No such file or
    // directory" that named no path.
    std::fs::create_dir_all(dir).map_err(|err| format!("cannot make {}: {err}", dir.display()))?;
    let (saved_server, cookie, _) =
        load_session().ok_or("no saved session; sign in once with the window first")?;
    let server = if server.is_empty() {
        saved_server
    } else {
        server.to_string()
    };
    let api = Api::new(&server, cookie);
    crate::api::downloads_probe(&api, dir).map_err(|err| err.message)
}

/// Proof that a folder's zip is a real archive of a real folder and that the download
/// reports progress while it runs, printed as counts rather than a pass mark. Behind
/// --zip-probe; no normal launch reaches it.
/// This process's peak resident memory so far, from the kernel's own high-water mark.
/// A download that streams has to leave it flat; reading /proc is the only way to see
/// that from inside, and a platform without /proc reports 0 and gets no check.
#[cfg(probes)]
fn peak_rss_kb() -> u64 {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|status| {
            status
                .lines()
                .find(|line| line.starts_with("VmHWM:"))
                .and_then(|line| line.split_whitespace().nth(1))
                .and_then(|value| value.parse::<u64>().ok())
        })
        .unwrap_or(0)
}

#[cfg(probes)]
pub fn zip_probe(server: &str, out_dir: &std::path::Path, folder: &str) -> Result<String, String> {
    let (saved_server, cookie, _) =
        load_session().ok_or("no saved session; sign in once with the window first")?;
    let server = if server.is_empty() {
        saved_server
    } else {
        server.to_string()
    };
    let api = Api::new(&server, cookie);
    let listing = api
        .list(folder, "", "name", "asc")
        .map_err(|err| err.message)?;
    let (id, name) = match listing.folder.as_ref() {
        Some(folder) if !folder.id.is_empty() => (folder.id.clone(), folder.name.clone()),
        _ => return Err(format!("no folder at {}", folder)),
    };
    let listed = listing.files.len();
    // A count, not a float: an empty folder summed as a float printed "-0 bytes", and a total
    // that reads as negative is a wrong sentence in a log whose other half says fine.
    let listed_bytes: u64 = listing.files.iter().map(|f| f.size as u64).sum();
    let mut last = 0u64;
    let mut reports = 0usize;
    let mut progress = |bytes: u64, total: Option<u64>| {
        let step = total.map(|t| (t / 10).max(1)).unwrap_or(1024 * 1024);
        // One report per new byte count: the total clause fired again on the repeat call with
        // the same bytes, so a 22 byte archive printed "22 bytes of 22 (100%)" twice.
        if bytes > last && (bytes >= last + step || total.map(|t| bytes >= t).unwrap_or(false)) {
            last = bytes;
            reports += 1;
            match total {
                Some(total) => eprintln!(
                    "{} bytes of {} ({}%)",
                    bytes,
                    total,
                    bytes * 100 / total.max(1)
                ),
                None => eprintln!("{} bytes, no length", bytes),
            }
        }
    };
    std::fs::create_dir_all(out_dir).map_err(|err| err.to_string())?;
    let path = out_dir.join(format!("{name}.zip"));
    let before = peak_rss_kb();
    let bytes = api
        .download_path_to_file(
            &format!("/api/folders/{id}/zip"),
            &path,
            &mut progress,
            None,
        )
        .map_err(|err| err.message)?;
    // Four bytes, not the whole file: reading the archive back to check its header put
    // the entire zip in memory and made a 400 MB folder show a 341 MB peak.
    let header = {
        use std::io::Read;
        let mut head = [0u8; 4];
        std::fs::File::open(&path)
            .and_then(|mut file| file.read_exact(&mut head))
            .map(|_| head)
            .unwrap_or([0u8; 4])
    };
    // An empty folder's archive is a bare end-of-central-directory record, so it starts with
    // PK\x05\x06 rather than the local file header PK\x03\x04. Reading only the second
    // signature as a pass printed "zip header false" inside a green run. Anything else is a
    // real failure and comes back as one, so no run can be green while its header line says no.
    let header_ok = if listed == 0 {
        header == *b"PK\x05\x06"
    } else {
        header == *b"PK\x03\x04"
    };
    // Hex, because the two empty-archive bytes are control characters and a log that shows
    // "PK" for both signatures tells a reader nothing about which one it read.
    let header_text = header
        .iter()
        .map(|byte| format!("{:02x}", byte))
        .collect::<String>();
    if !header_ok {
        return Err(format!(
            "the archive at {} starts with \"{}\", which is not a zip header for {} listed file(s)",
            path.display(),
            header_text,
            listed
        ));
    }
    // The check the peak deserved: a download whose memory grows with the transfer is
    // the defect, and it is invisible unless something reads the high-water mark.
    let after = peak_rss_kb();
    let growth = after.saturating_sub(before);
    if growth > 48 * 1024 {
        return Err(format!(
            "peak memory grew by {} kB during a {} byte download ({} kB before, {} kB after); a download has to run in flat memory",
            growth, bytes, before, after
        ));
    }
    Ok(format!(
        "folder {} id {}: {} files listed totalling {} bytes; wrote {} bytes to {}; zip header ok ({}); {} progress reports; peak RSS {} kB -> {} kB",
        name,
        id,
        listed,
        listed_bytes,
        bytes,
        path.display(),
        header_text,
        reports,
        before,
        after
    ))
}

#[cfg(probes)]
pub fn resume_probe(server: &str, dir: &std::path::Path) -> Result<String, String> {
    // The probe writes into the directory it was given, so it makes it: without this a
    // run against a directory that did not exist failed with a bare "No such file or
    // directory" that named no path.
    std::fs::create_dir_all(dir).map_err(|err| format!("cannot make {}: {err}", dir.display()))?;
    let (saved_server, cookie, _) =
        load_session().ok_or("no saved session; sign in once with the window first")?;
    let server = if server.is_empty() {
        saved_server
    } else {
        server.to_string()
    };
    let api = Api::new(&server, cookie);
    api.resume_probe(dir).map_err(|err| err.message)
}

#[cfg(probes)]
pub fn upload_once(server: &str, local: &std::path::Path, remote: &str) -> Result<(), String> {
    let (saved_server, cookie, _) =
        load_session().ok_or("no saved session; sign in once with the window first")?;
    let server = if server.is_empty() {
        saved_server
    } else {
        server.to_string()
    };
    let api = Api::new(&server, cookie);
    let mut last = -1.0;
    let mut progress = |pct: f64| {
        if (pct - last).abs() >= 10.0 || pct >= 100.0 {
            last = pct;
            eprintln!("{}%", pct.round());
        }
    };
    api.upload_file(local, remote, &mut progress)
        .map_err(|err| err.message)?;
    println!("uploaded {} to {}", local.display(), remote);
    Ok(())
}

#[cfg(test)]
mod layout_tests {
    use super::{column_problems, open_url, rect_problems, Rect};

    /// tick, visible, view, name, x, y, w, h.
    fn r(name: &str, x: f32, y: f32, w: f32, h: f32) -> Rect {
        (1, true, "files".into(), name.into(), x, y, w, h)
    }

    /// A column that moves between rows is a problem, and one that holds is not. The
    /// first case is 0.1.54's share table, where a short name pulled the copy button from
    /// 1076 px to 545 on its own row.
    /// A share URL reaches the opener only if it is a web address. The URL comes from the
    /// server, and `xdg-open` will happily run what it is given, so the scheme is checked
    /// here rather than trusted. The accepted path is proved by a live run with
    /// KF_OPEN_RECORD, which writes the URL that would have been opened.
    #[test]
    fn only_a_web_address_reaches_the_opener() {
        assert!(open_url("javascript:alert(1)").is_err());
        assert!(open_url("/etc/passwd").is_err());
        assert!(open_url("file:///etc/passwd").is_err());
        assert!(open_url("  ").is_err());
        let err = open_url("javascript:alert(1)").unwrap_err();
        assert!(err.contains("is not a web address"), "{err}");
    }

    #[test]
    fn a_column_that_moves_between_rows_is_a_problem() {
        let moved = vec![
            r("Btn[Copy link]", 1076.0, 100.0, 34.0, 34.0),
            r("Btn[Copy link]", 545.0, 160.0, 34.0, 34.0),
        ];
        let problems = column_problems(&moved);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("Btn[Copy link]"), "{problems:?}");

        let held = vec![
            r("Btn[Copy link]", 1076.0, 100.0, 34.0, 34.0),
            r("Btn[Copy link]", 1076.0, 160.0, 34.0, 34.0),
        ];
        assert!(column_problems(&held).is_empty());
    }

    /// A transfer timeout is the server going quiet, not the network failing, and the work
    /// already sent is not lost. The sentence has to say both, because the person's next
    /// move depends on it: pick the same file again and it continues. Before this, a
    /// stalled upload ended on "Couldn't reach the server.", which blamed the wrong end.
    #[test]
    fn a_timeout_names_the_silence_and_keeps_the_progress() {
        let silent = crate::api::ApiError {
            status: 0,
            code: "silent".into(),
            message: "timeout: global".into(),
        };
        let said = super::human_detail(&silent);
        assert!(said.contains("stopped answering"), "{said}");
        assert!(said.contains("carries on from where it stopped"), "{said}");

        // A connection that never opened is still the old sentence: there is no progress
        // to reassure anyone about.
        let cut = crate::api::ApiError {
            status: 0,
            code: "network".into(),
            message: "connection refused".into(),
        };
        assert_eq!(super::human_detail(&cut), "The connection failed.");
    }

    /// A transfer the person gave up on is not a failure of the server, and the row has to
    /// say the progress is still there - otherwise cancelling looks like losing the upload.
    /// The strip keeps the reasons it stopped, and only the last few: a failure is worth
    /// reading after the next upload has started, a pile of them is not, and a finished row
    /// has nothing left to say.
    #[test]
    fn the_strip_keeps_the_last_stopped_rows() {
        let row = |state: &str| crate::UploadRow {
            name: "probe.bin".into(),
            detail: "".into(),
            pct: 0,
            state: state.into(),
            path: "".into(),
            resume: false,
            when: "".into(),
            cancellable: false,
        };
        let kept = super::kept_stopped(
            vec![
                row("error"),
                row("done"),
                row("error"),
                row("sending"),
                row("error"),
                row("error"),
            ],
            &[],
        );
        assert_eq!(kept.len(), super::KEEP_STOPPED, "the cap holds");
        assert!(
            kept.iter().all(|r| r.state.as_str() == "error"),
            "only stopped rows are kept"
        );
        assert_eq!(
            super::kept_stopped(vec![row("error"), row("error")], &[]).len(),
            2,
            "under the cap, every stopped row stays"
        );
        assert!(super::kept_stopped(vec![row("done")], &[]).is_empty());
    }

    /// A resumed upload says how much of it the server already had. The count comes from
    /// the init reply and from what was not sent, so it is knowledge, not a guess; a
    /// transfer that sent everything says only that it finished.
    #[test]
    fn a_finished_upload_says_when_the_server_already_had_part_of_it() {
        assert_eq!(
            super::upload_done_sentence("probe.bin", 3, 0),
            "probe.bin uploaded"
        );
        assert_eq!(
            super::upload_done_sentence("probe.bin", 1, 2),
            "probe.bin uploaded - the server already had 2 of 3 chunks"
        );
        assert_eq!(
            super::upload_done_sentence("probe.bin", 0, 3),
            "probe.bin uploaded - the server already had 3 of 3 chunks"
        );
    }

    /// A reason does not outlive the file going up again. The row's own Resume starts the
    /// same file as a new batch, and the strip used to show that file twice: the cancelled
    /// row promising a resume, and the transfer that had just resumed it.
    #[test]
    fn a_stopped_row_goes_when_its_file_is_sent_again() {
        let mut row = crate::UploadRow {
            name: "probe.bin".into(),
            detail: "Cancelled.".into(),
            pct: 0,
            state: "error".into(),
            path: "/home/someone/probe.bin".into(),
            resume: true,
            when: "01:00".into(),
            cancellable: false,
        };
        let again = vec![std::path::PathBuf::from("/home/someone/probe.bin")];
        assert!(
            super::kept_stopped(vec![row.clone()], &again).is_empty(),
            "the file is on its way up again, so its reason is gone"
        );
        let elsewhere = vec![std::path::PathBuf::from("/home/someone/other.bin")];
        assert_eq!(
            super::kept_stopped(vec![row.clone()], &elsewhere).len(),
            1,
            "a reason for another file stays"
        );
        // A download's row carries no file of its own, and a batch never names an empty
        // path, so its reason stays where it is.
        row.path = "".into();
        let real = vec![std::path::PathBuf::from("/home/someone/probe.bin")];
        assert_eq!(
            super::kept_stopped(vec![row], &real).len(),
            1,
            "a row with no file of its own stays"
        );
    }

    /// A transfer the server never answers once says so. It used to keep the sentence for
    /// rows that had already reached "sending", so the one case where nothing moves - the
    /// first chunk never answered - was the case that stayed silent.
    #[test]
    fn a_row_that_never_started_still_says_the_server_is_quiet() {
        assert_eq!(
            super::silence_detail("sending", 42, 7).as_deref(),
            Some("42% - no answer for 7 s")
        );
        assert_eq!(
            super::silence_detail("queued", 0, 9).as_deref(),
            Some("waiting - no answer for 9 s")
        );
        assert_eq!(
            super::silence_detail("starting", 0, 9).as_deref(),
            Some("waiting - no answer for 9 s")
        );
        assert!(super::silence_detail("error", 0, 9).is_none());
        assert!(super::silence_detail("done", 100, 9).is_none());
    }

    /// The cancelled code is raised by both kinds of transfer, and the sentence is not the
    /// same one. A caller that does not say which kind gets no invented sentence, so a new
    /// caller cannot inherit the upload's promise by accident.
    #[test]
    fn a_cancelled_transfer_is_worded_by_its_kind() {
        let cancelled = crate::api::ApiError {
            status: 0,
            code: "cancelled".into(),
            message: "Cancelled. Nothing was saved to Downloads.".into(),
        };
        assert_eq!(
            super::transfer_detail(&cancelled, super::Transfer::Upload),
            super::CANCELLED_ROW
        );
        assert_eq!(
            super::transfer_detail(&cancelled, super::Transfer::Download),
            "Cancelled. Nothing was saved to Downloads."
        );
        assert_eq!(
            super::human_detail(&cancelled),
            "Cancelled. Nothing was saved to Downloads.",
            "with no kind, the error's own words stand rather than the upload's"
        );
        let refused = crate::api::ApiError {
            status: 507,
            code: "disk_full".into(),
            message: "The disk this server writes to is full.".into(),
        };
        assert_eq!(
            super::transfer_detail(&refused, super::Transfer::Upload),
            super::transfer_detail(&refused, super::Transfer::Download),
            "a code that is not about a stop reads the same for both kinds"
        );
    }

    /// Cancel is for uploads. A download row is in flight too, but the switch behind the
    /// button cannot stop it, so the button must not be offered there.
    #[test]
    fn cancel_is_offered_only_for_an_upload() {
        let row = |state: &str, cancellable: bool| crate::UploadRow {
            name: "probe.bin".into(),
            detail: "".into(),
            pct: 0,
            state: state.into(),
            path: "".into(),
            resume: false,
            when: "".into(),
            cancellable,
        };
        assert!(super::cancellable(&row("sending", true)));
        assert!(super::cancellable(&row("queued", true)));
        assert!(
            !super::cancellable(&row("sending", false)),
            "a download's row is in flight but not cancellable"
        );
        assert!(!super::cancellable(&row("done", true)));
        assert!(!super::cancellable(&row("error", true)));
    }

    /// Resume belongs to a stopped row, and it must not take the strip from a transfer
    /// that is still running: that transfer's bytes keep going while its rows disappear.
    #[test]
    fn resume_sees_the_transfer_that_is_still_running() {
        let row = |state: &str, name: &str| crate::UploadRow {
            name: name.into(),
            detail: "".into(),
            pct: 0,
            state: state.into(),
            path: "".into(),
            resume: false,
            when: "".into(),
            cancellable: false,
        };
        let rows = vec![row("error", "old.bin"), row("queued", "files.zip")];
        assert_eq!(
            super::running_row(&rows).map(|r| r.name.to_string()),
            Some("files.zip".to_string())
        );
        let quiet = vec![row("error", "old.bin"), row("done", "files.zip")];
        assert!(super::running_row(&quiet).is_none());
        assert!(super::running_row(&[]).is_none());
        let starting = vec![row("starting", "big-slow.bin")];
        assert!(
            super::running_row(&starting).is_some(),
            "a row that is still starting is work in hand"
        );
        // The three places that ask "is this work in hand" have to agree: a row Cancel
        // cannot be pressed on is a row with no way out but the transfer timeout.
        assert!(super::in_flight(&row("queued", "held.bin")));
        assert!(super::in_flight(&row("sending", "held.bin")));
        assert!(super::in_flight(&row("starting", "held.bin")));
        assert!(!super::in_flight(&row("error", "held.bin")));
        assert!(!super::in_flight(&row("done", "held.bin")));
    }

    /// Clear is only worth drawing when there is a reason on the strip to put away. A row
    /// that is still sending, or one that finished, is not something it can clear.
    #[test]
    fn clear_is_drawn_only_when_a_row_stopped() {
        let row = |state: &str| crate::UploadRow {
            name: "probe.bin".into(),
            detail: "".into(),
            pct: 0,
            state: state.into(),
            path: "".into(),
            resume: false,
            when: "".into(),
            cancellable: false,
        };
        assert_eq!(super::stopped_count(&[row("sending"), row("queued")]), 0);
        assert_eq!(super::stopped_count(&[row("done")]), 0);
        assert_eq!(super::stopped_count(&[]), 0);
        assert_eq!(super::stopped_count(&[row("error")]), 1);
        assert_eq!(
            super::stopped_count(&[row("error"), row("done"), row("error")]),
            2
        );
    }

    /// A kept reason is not this batch's outcome. A batch that finished cleanly takes its
    /// own done rows off the strip when it ends, even while a reason from the batch before
    /// it is still sitting there; the kept row used to answer the question instead, and the
    /// done row stayed until Clear.
    #[test]
    fn a_kept_reason_does_not_hold_this_batchs_done_rows() {
        let row = |state: &str| crate::UploadRow {
            name: "probe.bin".into(),
            detail: "".into(),
            pct: 0,
            state: state.into(),
            path: "".into(),
            resume: false,
            when: "".into(),
            cancellable: false,
        };
        let kept_one_done = vec![row("error"), row("done")];
        assert!(
            !super::batch_stopped(&kept_one_done, 1, 1),
            "the kept row belongs to the batch before this one"
        );
        let kept_one_stopped = vec![row("error"), row("done"), row("error")];
        assert!(
            super::batch_stopped(&kept_one_stopped, 1, 2),
            "a stop inside this batch still holds its rows"
        );
        assert!(!super::batch_stopped(&[row("done")], 0, 1));
        assert!(super::batch_stopped(&[row("error")], 0, 1));
        assert!(
            !super::batch_stopped(&kept_one_done, 1, 0),
            "a batch that wrote nothing has not stopped"
        );
    }

    /// A refused name belongs under the field it was typed in, not in a toast after the
    /// sheet has closed: the reason is what the person needs in order to change the name.
    #[test]
    fn a_refused_name_carries_the_reason_alone() {
        let exists = crate::api::ApiError {
            status: 409,
            code: "exists".into(),
            message: "A folder called Photos 2025 already exists here.".into(),
        };
        assert_eq!(
            super::sheet_refusal_reason(&exists),
            "A folder called Photos 2025 already exists here."
        );
        let cut = crate::api::ApiError {
            status: 0,
            code: "network".into(),
            message: "io: Connection refused".into(),
        };
        assert_eq!(
            super::sheet_refusal_reason(&cut),
            "Couldn't reach the server."
        );
    }

    /// A refusal has to say what failed before it says why. The toast used to carry only
    /// the server's sentence - "A folder called Photos 2025 already exists here." names no
    /// action at all, so the press that failed read as a remark about a folder.
    #[test]
    fn a_refused_sheet_names_the_action_first() {
        let exists = crate::api::ApiError {
            status: 409,
            code: "exists".into(),
            message: "A folder called Photos 2025 already exists here.".into(),
        };
        assert_eq!(
            super::sheet_failure(crate::SheetKind::NewFolder, &exists),
            "Could not create the folder. A folder called Photos 2025 already exists here."
        );
        // A transport failure keeps the action and says the one thing a person can act on.
        let cut = crate::api::ApiError {
            status: 0,
            code: "network".into(),
            message: "io: Connection refused".into(),
        };
        let said = super::sheet_failure(crate::SheetKind::Rename, &cut);
        assert!(said.starts_with("Could not rename that."), "{said}");
        assert!(said.contains("Couldn't reach the server"), "{said}");
    }

    #[test]
    fn a_cancelled_transfer_says_it_can_be_picked_up_again() {
        let stopped = crate::api::ApiError {
            status: 0,
            code: "cancelled".into(),
            message: "Cancelled.".into(),
        };
        // The sentence comes from the kind of transfer now, not from the code: the same
        // code is raised by a download, whose sentence is a different one.
        let said = super::transfer_detail(&stopped, super::Transfer::Upload);
        assert!(said.starts_with("Cancelled."), "{said}");
        // The sentence names the control the row carries, so the promise and the button
        // are one thing instead of a sentence that sends the person hunting for a file.
        assert!(said.contains("Resume"), "{said}");
        assert!(said.contains("carries on from where it stopped"), "{said}");
        assert!(
            super::resumable(&stopped),
            "a cancelled row is one the person can pick up again"
        );
    }

    /// A failed row has to say when it failed. It keeps its sentence until the next
    /// upload, so without a time two attempts an hour apart read as one moment.
    #[test]
    fn a_stopped_row_carries_the_time_it_stopped() {
        let at = super::stopped_at();
        let text = at.as_str();
        assert_eq!(text.len(), 5, "clock time as HH:MM: {text}");
        assert_eq!(
            text.as_bytes()[2],
            b':',
            "a colon between hours and minutes: {text}"
        );
        assert_eq!(
            text.chars().filter(|c| c.is_ascii_digit()).count(),
            4,
            "four digits: {text}"
        );
    }

    /// Only a transfer that stopped with chunks on the server can be carried on. A
    /// refusal sent nothing to continue from and a connection that never opened has no
    /// progress to keep, so neither row gets a Resume that would send the same request
    /// into the same wall.
    #[test]
    fn a_refusal_is_not_offered_a_resume() {
        let refused = |status: u16, code: &str| crate::api::ApiError {
            status,
            code: code.into(),
            message: "refused".into(),
        };
        assert!(!super::resumable(&refused(403, "forbidden")));
        assert!(!super::resumable(&refused(507, "too_large")));
        assert!(!super::resumable(&refused(0, "network")));
        assert!(super::resumable(&refused(0, "silent")));
    }

    /// The rail and a card both draw a RowIcon, and the audit said the column moved
    /// between them on four pages: 26 in the rail, 264 in the card. They are not one
    /// table. Two RowIcons inside one card still have to agree, and two cards on one page
    /// are two tables, so a row that holds inside its card is not a problem.
    #[test]
    fn a_column_is_scoped_to_the_card_that_holds_it() {
        let card = |x: f32, y: f32, w: f32, h: f32| r("Card", x, y, w, h);
        let mut rects = vec![
            card(252.0, 466.0, 996.0, 88.0),
            r("RowIcon", 26.0, 68.0, 16.0, 34.0),
            r("RowIcon", 26.0, 104.0, 16.0, 34.0),
            r("RowIcon", 264.0, 466.0, 16.0, 44.0),
            r("RowIcon", 264.0, 510.0, 16.0, 44.0),
        ];
        assert!(
            column_problems(&rects).is_empty(),
            "{:?}",
            column_problems(&rects)
        );

        // Two rows in one card whose icons really did move are still a problem.
        rects.push(card(252.0, 554.0, 996.0, 88.0));
        rects.push(r("RowIcon", 300.0, 554.0, 16.0, 44.0));
        rects.push(r("RowIcon", 320.0, 598.0, 16.0, 44.0));
        let problems = column_problems(&rects);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("in the card at 252,554"),
            "{problems:?}"
        );
        assert!(
            problems[0].contains("x 300 on one row and 320"),
            "{problems:?}"
        );

        // Two cards, each holding its own row: one table per card.
        let two_cards = vec![
            card(252.0, 100.0, 400.0, 44.0),
            r("RowIcon", 264.0, 100.0, 16.0, 44.0),
            card(700.0, 100.0, 400.0, 44.0),
            r("RowIcon", 712.0, 100.0, 16.0, 44.0),
        ];
        assert!(
            column_problems(&two_cards).is_empty(),
            "{:?}",
            column_problems(&two_cards)
        );
    }

    /// A page is its own render, so the same button at a different x on another page is
    /// not a column that moved.
    #[test]
    fn a_column_does_not_reach_across_pages() {
        let mut a = r("Btn[Delete]", 1100.0, 100.0, 60.0, 34.0);
        a.0 = 1;
        let mut b = r("Btn[Delete]", 300.0, 100.0, 60.0, 34.0);
        b.0 = 2;
        assert!(column_problems(&[a, b]).is_empty());
    }

    #[test]
    fn a_control_below_the_window_is_reported() {
        // The share sheet's Create link at 320x400: y 412, 34 tall, window 400.
        let problems = rect_problems(
            &[r("Btn[Create link]", 189.0, 412.0, 95.0, 34.0)],
            320.0,
            400.0,
            false,
            &[],
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("past the bottom"), "{problems:?}");
    }

    #[test]
    fn a_scrolling_screen_is_not_asked_to_fit_the_window() {
        // A row of a list that scrolls is below the fold on purpose.
        let problems = rect_problems(
            &[r("Btn[Create link]", 189.0, 412.0, 95.0, 34.0)],
            320.0,
            400.0,
            true,
            &[],
        );
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn text_past_the_right_edge_is_reported() {
        let problems = rect_problems(
            &[r("TEXT-Label", 300.0, 40.0, 80.0, 16.0)],
            320.0,
            400.0,
            false,
            &[],
        );
        assert!(
            problems.iter().any(|p| p.contains("past the right")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_number_crowded_out_of_its_card_is_reported() {
        let problems = rect_problems(
            &[
                r("Card", 0.0, 0.0, 280.0, 60.0),
                r("TEXT-MonoText", 240.0, 20.0, 80.0, 14.0),
            ],
            320.0,
            400.0,
            false,
            &[],
        );
        assert!(
            problems.iter().any(|p| p.contains("past the card")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_text_in_the_next_card_is_not_overflowing_the_first() {
        let problems = rect_problems(
            &[
                r("Card", 0.0, 0.0, 280.0, 60.0),
                r("Card", 300.0, 0.0, 280.0, 60.0),
                r("TEXT-BodyText", 310.0, 20.0, 100.0, 14.0),
            ],
            700.0,
            400.0,
            false,
            &[],
        );
        assert!(
            !problems.iter().any(|p| p.contains("past the card")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_control_above_the_window_is_reported() {
        let problems = rect_problems(
            &[r("Btn[Cancel]", 112.0, -20.0, 69.0, 34.0)],
            320.0,
            400.0,
            false,
            &[],
        );
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("above the window"), "{problems:?}");
    }

    #[test]
    fn controls_inside_the_window_are_clean() {
        let problems = rect_problems(
            &[
                r("Btn[Cancel]", 112.0, 366.0, 69.0, 34.0),
                r("Btn[Create link]", 189.0, 366.0, 95.0, 34.0),
            ],
            320.0,
            400.0,
            false,
            &[],
        );
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn a_control_scrolled_out_of_its_viewport_is_not_an_overprint() {
        // The share sheet at 450x300: the body's viewport ends at y 240 and the two
        // buttons are pinned under it, while the fifth expiry option reports a rect
        // from y 236 to 270. Clipped to the viewport it is four pixels of option and
        // nothing on top of the buttons.
        let problems = rect_problems(
            &[
                r("ScrollBtn[Option, never]", 24.0, 236.0, 180.0, 34.0),
                r("Btn[Cancel]", 24.0, 250.0, 95.0, 34.0),
            ],
            450.0,
            300.0,
            true,
            &[(24.0, 100.0, 402.0, 140.0)],
        );
        assert!(problems.is_empty(), "{problems:?}");
    }

    #[test]
    fn a_button_inside_another_is_composition_not_a_collision() {
        // An icon button wraps its own button; the label sits a few px inside.
        let problems = rect_problems(
            &[
                r("IconButton", 250.0, 52.0, 34.0, 44.0),
                r("Btn[Close]", 250.0, 57.0, 34.0, 34.0),
            ],
            320.0,
            400.0,
            false,
            &[],
        );
        assert!(problems.is_empty(), "{problems:?}");
    }
}

#[cfg(test)]
mod upload_tests {
    use super::upload_failure;

    fn err(message: &str) -> crate::api::ApiError {
        crate::api::ApiError {
            status: 400,
            code: "bad_chunk".to_string(),
            message: message.to_string(),
        }
    }

    #[test]
    fn a_file_with_no_bytes_refused_by_an_older_server_says_the_file_is_empty() {
        let dir = std::env::temp_dir().join(format!("kfiles-empty-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let empty = dir.join("aa-empty.bin");
        std::fs::write(&empty, b"").expect("empty file");
        // What a server built before this client answers, and what the row used to repeat
        // to the person: a word about the request, and not even the name of the file.
        assert_eq!(
            upload_failure(&empty, &err("Empty chunk.")),
            "This file is empty, and this server will not store a file with no bytes."
        );
        assert_eq!(
            upload_failure(&empty, &err("Empty body.")),
            "This file is empty, and this server will not store a file with no bytes."
        );

        // A file with bytes keeps the server's reason: it is about the transfer, not the file.
        let full = dir.join("full.bin");
        std::fs::write(&full, b"x").expect("file with a byte");
        assert_eq!(upload_failure(&full, &err("Empty chunk.")), "Empty chunk.");

        // And a file with no bytes failing for some other reason keeps that reason too.
        assert_eq!(
            upload_failure(&empty, &err("That upload is over the 10 byte limit.")),
            "That upload is over the 10 byte limit."
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod batch_tests {
    use super::{batch_phrase, control_row, move_sentence, skipped_from};

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn the_control_row_is_a_file_the_batch_did_not_touch() {
        // A listing as the client builds it: folders first, then files.
        let rows = [("01ARCH", true), ("01A", false), ("01B", false)];
        // The first untouched row is a folder, and a folder answers 404 on the file route,
        // so the control has to come from further down the listing.
        assert_eq!(
            control_row(rows.iter().copied(), &ids(&["01A"])),
            Some("01B".to_string())
        );
        // Nothing but folders untouched: no control to offer rather than a folder one.
        assert_eq!(
            control_row(rows.iter().copied(), &ids(&["01A", "01B"])),
            None
        );
        // A listing of folders alone has no file to ask about.
        assert_eq!(control_row([("01ARCH", true)].iter().copied(), &[]), None);
    }

    #[test]
    fn a_full_count_says_nothing_extra() {
        assert_eq!(batch_phrase(2, 2, &[]), ("2 files".to_string(), None));
        assert_eq!(batch_phrase(1, 1, &[]), ("1 file".to_string(), None));
    }

    #[test]
    fn a_short_count_names_the_file_when_the_server_says_which_one() {
        let sent = ids(&["a", "b"]);
        let skipped = ids(&["b"]);
        assert_eq!(skipped_from(&sent, 1, Some(&skipped), None), ids(&["b"]));
        assert_eq!(
            batch_phrase(sent.len(), 1, &["mvB.bin".to_string()]),
            (
                "1 of 2 files".to_string(),
                Some("mvB.bin was already gone.".to_string())
            )
        );
    }

    #[test]
    fn a_short_count_names_the_file_when_an_older_server_only_counts() {
        // The server this client is pointed at may be older than the client - updating one
        // and not the other is a state he lives in - so the answer without `skipped` is
        // walked too: each id is asked about on its own, and the one the account no longer
        // has is the one that did not move.
        let sent = ids(&["a", "b"]);
        let absent = ids(&["b"]);
        assert_eq!(skipped_from(&sent, 1, None, Some(&absent)), ids(&["b"]));
        assert_eq!(
            batch_phrase(sent.len(), 1, &["mvB.bin".to_string()]),
            (
                "1 of 2 files".to_string(),
                Some("mvB.bin was already gone.".to_string())
            )
        );
    }

    #[test]
    fn a_short_count_with_no_way_to_name_the_row_says_so() {
        let sent = ids(&["a", "b"]);
        assert_eq!(skipped_from(&sent, 1, None, None), Vec::<String>::new());
        // Per-id checks that disagree with the count name nobody: one of the two answers is
        // not telling the whole story.
        let two_absent = ids(&["a", "b"]);
        assert_eq!(
            skipped_from(&sent, 1, None, Some(&two_absent)),
            Vec::<String>::new()
        );
        assert_eq!(
            batch_phrase(sent.len(), 1, &[]),
            (
                "1 of 2 files".to_string(),
                Some("One of them was already gone.".to_string())
            )
        );
    }

    #[test]
    fn the_sheet_puts_the_word_selected_between_the_count_and_the_noun() {
        // The first cut built "2 files selected" and the sheet read "Move 2 files selected
        // to the trash?" - the frame said so. The adjective belongs before the noun.
        assert_eq!(super::plural_word(1, "file"), "file");
        assert_eq!(super::plural_word(2, "file"), "files");
        assert_eq!(super::plural_word(1, "folder"), "folder");
    }

    #[test]
    fn a_folder_ticked_beside_the_files_gets_its_own_clause() {
        // The press that found this: `archive` (a folder) and `keep.txt` ticked, the move
        // sent both ids, the batch acted on the file only, and the folder was named as
        // already gone while it sat in the list. The folder is not sent now, and the
        // sentence counts the one file it was given.
        assert_eq!(
            move_sentence(1, 1, &[], 1),
            "Moved 1 file. 1 folder stayed: a folder cannot be moved from here."
        );
        // A file that really did go in between is still named, beside the folder clause.
        assert_eq!(
            move_sentence(2, 1, &["notes.txt".to_string()], 1),
            "Moved 1 of 2 files. notes.txt was already gone. 1 folder stayed: a folder cannot be moved from here."
        );
        assert_eq!(
            move_sentence(2, 2, &[], 2),
            "Moved 2 files. 2 folders stayed: a folder cannot be moved from here."
        );
        // No folder ticked: the sentence is the plain one.
        assert_eq!(move_sentence(2, 2, &[], 0), "Moved 2 files");
        // Nothing the route can act on, which the bar prevents but the sentence still has
        // to be true if it ever gets there.
        assert_eq!(
            move_sentence(0, 0, &[], 1),
            "1 folder stayed: a folder cannot be moved from here."
        );
    }

    #[test]
    fn two_missing_rows_are_counted_not_named() {
        assert_eq!(
            batch_phrase(3, 1, &[]),
            (
                "1 of 3 files".to_string(),
                Some("2 of them were already gone.".to_string())
            )
        );
    }
}

#[cfg(test)]
mod download_tests {
    use super::{
        free_path, open_target_dir, safe_file_name, saved_in_downloads, write_download_to,
    };

    #[test]
    fn a_name_from_the_server_cannot_climb_out_of_the_downloads_folder() {
        // Only the last part survives, so the write lands in the downloads folder rather
        // than three folders above it.
        assert_eq!(
            safe_file_name("../../.ssh/authorized_keys"),
            "authorized_keys"
        );
        assert_eq!(safe_file_name("notes/today.txt"), "today.txt");
        assert_eq!(safe_file_name("plain.pdf"), "plain.pdf");
        assert_eq!(safe_file_name(""), "download");
        assert_eq!(safe_file_name(".."), "download");
        assert_eq!(safe_file_name("."), "download");
    }

    #[test]
    fn a_dotfile_keeps_its_leading_dot() {
        // `.env` saved as `env` is a different file to whatever reads it, and the web
        // client saves the name as stored, so the two clients disagreed on one download.
        assert_eq!(safe_file_name(".env"), ".env");
        assert_eq!(safe_file_name(".hidden-note.txt"), ".hidden-note.txt");
        assert_eq!(safe_file_name("../../.env"), ".env");
    }

    #[test]
    fn a_previewed_file_lands_in_the_clients_own_folder() {
        // The file a PDF preview hands to the desktop is written by the client, under its
        // own directory, with only the file's own name - the same guard the download uses.
        let dir = open_target_dir();
        let path = dir.join(safe_file_name("../../.ssh/authorized_keys"));
        assert_eq!(path.parent(), Some(dir.as_path()));
        assert_eq!(path.file_name().unwrap(), "authorized_keys");
    }

    #[test]
    fn a_second_save_of_the_same_name_does_not_replace_the_first() {
        // Backup, Export and the preview's Download write through this, and all three used
        // to replace a file already in Downloads without a word: two backups in a day left
        // one file. The write keeps the first and takes the next free name, and it says
        // which name it took, so the sentence and the disk agree.
        let dir = std::env::temp_dir().join(format!("kfiles-write-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = write_download_to(&dir, "kfiles-backup.zip", b"one").expect("first");
        assert_eq!(first.file_name().unwrap(), "kfiles-backup.zip");
        let second = write_download_to(&dir, "kfiles-backup.zip", b"two").expect("second");
        assert_eq!(second.file_name().unwrap(), "kfiles-backup (2).zip");
        assert_eq!(std::fs::read(&first).expect("read first"), b"one");
        assert_eq!(std::fs::read(&second).expect("read second"), b"two");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_sentence_names_the_file_that_was_written() {
        // The preview sheet's Download used to build its sentence from the name it asked
        // for, so a second download of the same preview said "Saved to Downloads: big9.bin"
        // while the disk held "big9 (2).bin". The sentence is built from the path now.
        let dir = std::env::temp_dir().join(format!("kfiles-saved-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let first = write_download_to(&dir, "big9.bin", b"one").expect("first");
        assert_eq!(saved_in_downloads(&first), "Saved to Downloads: big9.bin");
        let second = write_download_to(&dir, "big9.bin", b"two").expect("second");
        assert_eq!(
            saved_in_downloads(&second),
            "Saved to Downloads: big9 (2).bin"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_second_file_with_the_same_name_does_not_replace_the_first() {
        let dir = std::env::temp_dir().join(format!("kfiles-free-path-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        let first = free_path(&dir, "report.pdf");
        assert_eq!(first.file_name().unwrap(), "report.pdf");
        std::fs::write(&first, b"one").expect("write");
        let second = free_path(&dir, "report.pdf");
        assert_eq!(second.file_name().unwrap(), "report (2).pdf");
        std::fs::write(&second, b"two").expect("write");
        assert_eq!(std::fs::read(&first).expect("read"), b"one");
        let third = free_path(&dir, "report.pdf");
        assert_eq!(third.file_name().unwrap(), "report (3).pdf");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod clip_tests {
    use super::{clipped_problems, scrollable_body, Rect};

    fn rect(name: &str, x: f32, y: f32, w: f32, h: f32) -> Rect {
        (
            0,
            true,
            "sheet-share".to_string(),
            name.to_string(),
            x,
            y,
            w,
            h,
        )
    }

    /// The file picker at 400x360: its rows sit below the viewport of a body that scrolls,
    /// so they are reachable rather than clipped. The body's chrome - the buttons and the
    /// scroll bar - is still held to the panel, or the excuse would cover the one thing a
    /// person presses.
    #[test]
    fn a_body_that_does_not_scroll_excuses_nothing() {
        // The same row at the same place, in a body whose content already fits its
        // viewport: there is nothing to scroll to, so the row is cut off and must be
        // reported. Without this the excuse would be a false negative rather than a fix.
        let panel = (16.0, 16.0, 368.0, 328.0);
        let body = (36.0, 90.0, 328.0, 190.0);
        let viewport = (36.0, 90.0, 328.0, 190.0);
        assert_eq!(scrollable_body(Some(body), Some(viewport)), None);
        let rect = |name: &str, x: f32, y: f32, w: f32, h: f32| {
            (1, true, "files".to_string(), name.to_string(), x, y, w, h)
        };
        let rects = vec![
            rect("SheetPanel", 16.0, 16.0, 368.0, 328.0),
            rect("SheetBody", 36.0, 90.0, 328.0, 190.0),
            rect("Check", 44.0, 463.0, 24.0, 30.0),
        ];
        let problems = clipped_problems(&rects, panel, scrollable_body(Some(body), Some(viewport)));
        assert!(
            problems.iter().any(|p| p.contains("Check at 44,463")),
            "a row outside a body that cannot scroll was excused: {problems:?}"
        );
    }

    #[test]
    fn content_in_a_scrolling_body_is_not_clipped_but_its_chrome_is() {
        let rect = |name: &str, x: f32, y: f32, w: f32, h: f32| {
            (1, true, "files".to_string(), name.to_string(), x, y, w, h)
        };
        let panel = (16.0, 16.0, 368.0, 328.0);
        let body = Some((36.0, 90.0, 328.0, 415.0));
        let rects = vec![
            rect("SheetPanel", 16.0, 16.0, 368.0, 328.0),
            rect("SheetBody", 36.0, 90.0, 328.0, 415.0),
            // A row scrolled below the viewport, inside the body's content.
            rect("Check", 44.0, 463.0, 24.0, 30.0),
            // The footer's button, inside the body's rect by geometry but drawn in the
            // panel: it is chrome and must still be checked.
            rect("Btn[Upload]", 294.0, 500.0, 70.0, 34.0),
        ];
        let problems = clipped_problems(&rects, panel, body);
        let text = problems.join("\n");
        assert!(
            !text.contains("Check at 44,463"),
            "a row scrolled out of the viewport was reported as clipped: {text}"
        );
        assert!(
            text.contains("Btn[Upload] at 294,500"),
            "a button drawn past the panel was excused because it sat inside the body's rect: {text}"
        );
    }

    #[test]
    fn a_control_cut_off_by_its_panel_is_reported_with_both_rects() {
        // The share sheet's password field, cut off by the panel's bottom edge: inside the
        // window, outside the panel, which is what the old check could not see.
        let rects = vec![
            rect("SheetPanel", 220.0, 172.0, 460.0, 256.0),
            // Its bottom edge at 438 is past the panel's at 428: cut off by the dialog.
            rect("Field[password]", 240.0, 400.0, 420.0, 38.0),
        ];
        let problems = clipped_problems(&rects, (220.0, 172.0, 460.0, 256.0), None);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("Field[password]"), "{problems:?}");
        assert!(problems[0].contains("460x256"), "{problems:?}");
    }

    #[test]
    fn a_control_inside_its_panel_is_not_reported() {
        let rects = vec![
            rect("SheetPanel", 220.0, 172.0, 460.0, 256.0),
            rect("Field[password]", 240.0, 240.0, 420.0, 38.0),
        ];
        assert!(clipped_problems(&rects, (220.0, 172.0, 460.0, 256.0), None).is_empty());
    }

    #[test]
    fn the_panel_itself_and_popups_are_not_held_against_the_panel() {
        let rects = vec![
            rect("SheetPanel", 220.0, 172.0, 460.0, 256.0),
            rect("SelectMenu", 240.0, 300.0, 280.0, 180.0),
            rect("SheetFooter", 240.0, 380.0, 420.0, 34.0),
        ];
        assert!(clipped_problems(&rects, (220.0, 172.0, 460.0, 256.0), None).is_empty());
    }
}

#[cfg(test)]
mod sheet_size_tests {
    use super::{overflow_problems, sheet_size_problems, Rect};

    fn size(said_content: f32, said_viewport: f32) -> Rect {
        (
            0,
            true,
            "sheet-share".to_string(),
            "SheetBodySize".to_string(),
            said_content,
            said_viewport,
            0.0,
            0.0,
        )
    }

    fn bar() -> Rect {
        (
            0,
            true,
            "sheet-share".to_string(),
            "SheetScroll".to_string(),
            674.0,
            240.0,
            4.0,
            40.0,
        )
    }

    // The real line is "sheet|tick:height,content-height,preferred,x,y,w,h" - the tick is
    // separated by a colon, which is why the number after it is not read as a measurement.
    fn flick(viewport: f32, content: f32) -> String {
        format!("sheet|9:{viewport},{content},{content},240,240,420,{viewport}")
    }

    #[test]
    fn a_sheet_whose_arithmetic_matches_the_drawing_is_not_reported() {
        let rects = vec![size(148.0, 148.0)];
        assert!(sheet_size_problems(&rects, &[flick(148.0, 148.0)]).is_empty());
    }

    #[test]
    fn a_sheet_two_pixels_short_of_its_content_is_reported() {
        // The share sheet said 146 and 148 was drawn, which is what made the scrollbar
        // appear over nothing. The gap is a defect in the arithmetic, not a caught case.
        let rects = vec![size(146.0, 146.0)];
        let problems = sheet_size_problems(&rects, &[flick(146.0, 148.0)]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("146"), "{problems:?}");
        assert!(problems[0].contains("148"), "{problems:?}");
    }

    // The old reading dropped the number glued to the tick, which shifted everything by
    // one: the overflow check compared the content with the layout's preference, so a body
    // taller than its viewport went unreported whenever the two agreed.
    #[test]
    fn the_viewport_is_read_from_the_number_after_the_tick() {
        let n = super::flick_numbers("9:230,274,274,240,240,420,230");
        assert_eq!(n[0], 230.0, "{n:?}");
        assert_eq!(n[1], 274.0, "{n:?}");
    }

    #[test]
    fn a_sheet_that_works_out_the_wrong_viewport_is_reported() {
        let rects = vec![size(148.0, 140.0)];
        let problems = sheet_size_problems(&rects, &[flick(148.0, 148.0)]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("viewport"), "{problems:?}");
    }

    #[test]
    fn content_taller_than_the_viewport_without_a_bar_is_reported() {
        let problems = overflow_problems(&[flick(200.0, 320.0)], &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("320"), "{problems:?}");
        assert!(problems[0].contains("200"), "{problems:?}");
    }

    #[test]
    fn the_same_overflow_with_a_bar_is_not_reported() {
        assert!(overflow_problems(&[flick(200.0, 320.0)], &[bar()]).is_empty());
    }
}

#[cfg(test)]
mod missing_report_tests {
    use super::{missing_report_problems, Rect};

    fn rect(name: &str) -> Rect {
        (
            0,
            true,
            "sheet-share".to_string(),
            name.to_string(),
            36.0,
            90.0,
            288.0,
            230.0,
        )
    }

    #[test]
    fn a_sheet_that_reports_everything_is_not_reported() {
        let rects = vec![
            rect("SheetPanel"),
            rect("SheetViewport"),
            rect("SheetBodySize"),
        ];
        let flicks = vec!["sheet|9:230,274,274,240,240,420,230".to_string()];
        assert!(missing_report_problems(&rects, &flicks).is_empty());
    }

    #[test]
    fn a_sheet_with_no_viewport_is_reported_by_name() {
        let rects = vec![rect("SheetPanel"), rect("SheetBodySize")];
        let flicks = vec!["sheet|9:230,274,274,240,240,420,230".to_string()];
        let problems = missing_report_problems(&rects, &flicks);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("SheetViewport"), "{problems:?}");
    }

    #[test]
    fn a_sheet_whose_body_never_reported_a_height_is_reported() {
        let rects = vec![
            rect("SheetPanel"),
            rect("SheetViewport"),
            rect("SheetBodySize"),
        ];
        let problems = missing_report_problems(&rects, &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(
            problems[0].contains("never reported a height"),
            "{problems:?}"
        );
    }

    #[test]
    fn a_line_with_no_numbers_in_it_is_reported_rather_than_skipped() {
        let rects = vec![
            rect("SheetPanel"),
            rect("SheetViewport"),
            rect("SheetBodySize"),
        ];
        let problems = missing_report_problems(&rects, &["sheet|9:".to_string()]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("0 number"), "{problems:?}");
    }

    #[test]
    fn no_sheet_on_screen_asks_for_nothing() {
        assert!(missing_report_problems(&[], &[]).is_empty());
    }
}

#[cfg(test)]
mod text_overlap_tests {
    use super::{rect_problems, Rect};

    fn text(name: &str, x: f32, y: f32, w: f32, h: f32) -> Rect {
        (
            0,
            true,
            "files".to_string(),
            format!("TEXT-{name}"),
            x,
            y,
            w,
            h,
        )
    }

    // A row with a label on the left and a number on the right, both inside the window:
    // nothing to report.
    #[test]
    fn a_label_and_a_number_side_by_side_are_not_reported() {
        let rects = vec![
            text("name", 20.0, 40.0, 300.0, 16.0),
            text("22 MB", 340.0, 40.0, 60.0, 16.0),
        ];
        assert!(rect_problems(&rects, 900.0, 600.0, false, &[]).is_empty());
    }

    // The same row where the label grew until it covered the number. Both are inside the
    // window and inside the card, so every edge check passes; only this one sees it.
    #[test]
    fn a_number_drawn_under_a_label_is_reported() {
        let rects = vec![
            text("name", 20.0, 40.0, 380.0, 16.0),
            text("22 MB", 340.0, 40.0, 60.0, 16.0),
        ];
        let problems = rect_problems(&rects, 900.0, 600.0, false, &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("22 MB"), "{problems:?}");
        assert!(problems[0].contains("drawn over"), "{problems:?}");
    }

    // A text below the fold of a scrolled sheet reports a rect outside the window, and
    // must not be paired with anything: it is clipped, not drawn over.
    #[test]
    fn a_text_outside_the_window_is_not_paired_with_one_inside_it() {
        let rects = vec![
            text("hint", 20.0, 40.0, 200.0, 16.0),
            text("below", 20.0, 610.0, 200.0, 16.0),
        ];
        let problems = rect_problems(&rects, 900.0, 600.0, false, &[]);
        assert!(
            problems.iter().all(|p| !p.contains("drawn over")),
            "{problems:?}"
        );
    }
}

#[cfg(test)]
mod stale_load_tests {
    use super::is_stale;

    #[test]
    fn the_newest_load_is_the_one_that_paints() {
        assert!(!is_stale(7, 7));
    }

    #[test]
    fn an_older_load_that_finishes_late_is_ignored() {
        // The sign-in screen's first load failed with 401 after the list had loaded, which
        // is the banner that sat over ten listed files in the packaged build.
        assert!(is_stale(6, 7));
    }
}

#[cfg(test)]
mod clipped_text_tests {
    use super::{card_clip_problems, rect_problems, Rect};

    fn text(name: &str, x: f32, y: f32, w: f32, h: f32) -> Rect {
        (
            0,
            true,
            "sheet-picker".to_string(),
            format!("TEXT-{name}"),
            x,
            y,
            w,
            h,
        )
    }

    // A row scrolled past the bottom of the list reports its whole rect, and the count line
    // sits under the list. Only the visible part of the row is drawn, and it stops at the
    // list's edge, so the two cannot cover each other.
    #[test]
    fn a_row_clipped_by_its_list_is_not_paired_with_the_line_below_it() {
        let rects = vec![
            text("size", 835.0, 594.0, 7.0, 30.0),
            text("count", 430.0, 620.0, 420.0, 15.0),
        ];
        // The list box ends at 615, so the row's visible part is 594 to 615.
        let list = (430.0, 235.0, 420.0, 380.0);
        let problems = rect_problems(&rects, 1280.0, 860.0, false, &[list]);
        assert!(
            problems.iter().all(|p| !p.contains("drawn over")),
            "{problems:?}"
        );
    }

    // The same two texts with no clip between them are still a defect.
    #[test]
    fn the_same_two_texts_without_a_clip_are_reported() {
        let rects = vec![
            text("size", 835.0, 594.0, 7.0, 30.0),
            text("count", 430.0, 620.0, 420.0, 15.0),
        ];
        let problems = rect_problems(&rects, 1280.0, 860.0, false, &[]);
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("drawn over"), "{problems:?}");
    }

    // A control cut off by the card it sits in: the class of defect the audit could not see,
    // because it only knew about the sheet's panel.
    #[test]
    fn a_control_inside_its_card_is_not_reported() {
        let rects = vec![
            (
                1,
                true,
                "files".to_string(),
                "Card".to_string(),
                100.0,
                100.0,
                400.0,
                200.0,
            ),
            (
                1,
                true,
                "files".to_string(),
                "TEXT-Label".to_string(),
                120.0,
                120.0,
                80.0,
                17.0,
            ),
        ];
        assert!(card_clip_problems(&rects, &[], "files").is_empty());
    }

    #[test]
    fn a_control_cut_by_its_card_is_reported_by_name() {
        let rects = vec![
            (
                1,
                true,
                "files".to_string(),
                "Card".to_string(),
                100.0,
                100.0,
                400.0,
                200.0,
            ),
            // Half of it is past the card's right edge.
            (
                1,
                true,
                "files".to_string(),
                "Btn[Share]".to_string(),
                450.0,
                150.0,
                80.0,
                34.0,
            ),
        ];
        let problems = card_clip_problems(&rects, &[], "files");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("Btn[Share]"), "{problems:?}");
        assert!(problems[0].contains("cut by the Card"), "{problems:?}");
    }

    #[test]
    fn a_sheet_row_is_left_to_the_sheets_own_rule() {
        // The picker's list sits in a card and scrolls; the sheet rule owns those rects, so
        // this check must not report the same row for the same reason it cannot see.
        let rects = vec![
            (
                1,
                true,
                "sheet-picker".to_string(),
                "Card".to_string(),
                240.0,
                164.0,
                420.0,
                321.0,
            ),
            (
                1,
                true,
                "sheet-picker".to_string(),
                "Check".to_string(),
                248.0,
                464.0,
                24.0,
                30.0,
            ),
        ];
        assert!(card_clip_problems(&rects, &[], "sheet-picker").is_empty());
        // The same rects on a page are reported, so the skip is the screen's name and not
        // the rects themselves.
        assert_eq!(card_clip_problems(&rects, &[], "files").len(), 1);
    }

    #[test]
    fn a_tile_control_cut_by_its_grid_cell_is_reported() {
        let rects = vec![
            (
                1,
                true,
                "files".to_string(),
                "FileCell".to_string(),
                100.0,
                100.0,
                200.0,
                190.0,
            ),
            // The name under the picture, running past the cell's bottom edge.
            (
                1,
                true,
                "files".to_string(),
                "TEXT-name".to_string(),
                108.0,
                285.0,
                180.0,
                17.0,
            ),
        ];
        let problems = card_clip_problems(&rects, &[], "files");
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("TEXT-name"), "{problems:?}");
        assert!(problems[0].contains("FileCell"), "{problems:?}");
        // Inside the cell, nothing to say.
        let inside = vec![
            (
                1,
                true,
                "files".to_string(),
                "FileCell".to_string(),
                100.0,
                100.0,
                200.0,
                190.0,
            ),
            (
                1,
                true,
                "files".to_string(),
                "TEXT-name".to_string(),
                108.0,
                250.0,
                180.0,
                17.0,
            ),
        ];
        assert!(card_clip_problems(&inside, &[], "files").is_empty());
    }

    #[test]
    fn a_container_around_the_card_is_not_cut_by_it() {
        let rects = vec![
            (
                1,
                true,
                "files".to_string(),
                "Card".to_string(),
                240.0,
                164.0,
                420.0,
                321.0,
            ),
            (
                1,
                true,
                "files".to_string(),
                "SheetViewport".to_string(),
                240.0,
                104.0,
                420.0,
                401.0,
            ),
        ];
        assert!(card_clip_problems(&rects, &[], "files").is_empty());
    }

    #[test]
    fn a_control_reachable_by_scrolling_inside_the_card_is_not_reported() {
        let rects = vec![
            (
                1,
                true,
                "files".to_string(),
                "Card".to_string(),
                100.0,
                100.0,
                400.0,
                200.0,
            ),
            (
                1,
                true,
                "files".to_string(),
                "Btn[Last row]".to_string(),
                120.0,
                280.0,
                80.0,
                34.0,
            ),
        ];
        // A scroll area inside the card that holds the row and can reveal it.
        let flicks = vec!["files|1:200,400,400,110,110,380,190".to_string()];
        assert!(card_clip_problems(&rects, &flicks, "files").is_empty());
        // The same control with nothing to scroll: reported.
        assert_eq!(card_clip_problems(&rects, &[], "files").len(), 1);
    }
}
