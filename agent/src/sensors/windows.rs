use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Result;
use jiff::{SignedDuration, Timestamp};
use serde::{Deserialize, Serialize};
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as MediaSession,
    GlobalSystemMediaTransportControlsSessionManager as MediaSessions,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::Win32::System::SystemInformation::GetTickCount;
use windows::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
};
use windows::core::{BOOL, HSTRING, PWSTR};

use super::{FocusedApp, Music};
use crate::config;

/// Store apps run inside a window of this program.
const APP_FRAME: &str = "applicationframehost";

/// Parts of Windows itself that take the focus, such as the lock screen and Start.
const SYSTEM_PROGRAMS: [&str; 6] = [
    "lockapp",
    "logonui",
    "searchapp",
    "searchhost",
    "shellexperiencehost",
    "startmenuexperiencehost",
];

/// Explorer's windows that are not a folder: the desktop and the taskbar.
const DESKTOP_WINDOWS: [&str; 4] = ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"];

/// Longer than the agent waits between two checks.
const FOCUS_EXPIRES_AFTER: SignedDuration = SignedDuration::from_secs(20);

pub fn music() -> Option<Music> {
    let sessions = MediaSessions::RequestAsync().ok()?.join().ok()?.GetSessions().ok()?;

    (0..sessions.Size().ok()?).find_map(|index| playing(&sessions.GetAt(index).ok()?))
}

fn playing(session: &MediaSession) -> Option<Music> {
    if session.GetPlaybackInfo().ok()?.PlaybackStatus().ok()? != PlaybackStatus::Playing {
        return None;
    }

    let song = session.TryGetMediaPropertiesAsync().ok()?.join().ok()?;
    let music = Music::new(
        &song.Title().ok()?.to_string_lossy(),
        &song.Artist().ok()?.to_string_lossy(),
    )?;

    Some(match progress(session) {
        Some((position, length, measured_at)) => music.with_progress(position, length, measured_at),
        None => music,
    })
}

/// The position, the length, and when Windows measured that position.
fn progress(session: &MediaSession) -> Option<(Duration, Duration, Timestamp)> {
    let timeline = session.GetTimelineProperties().ok()?;
    let ticks = |ticks: i64| Duration::from_nanos(u64::try_from(ticks).unwrap_or(0).saturating_mul(100));

    Some((
        ticks(timeline.Position().ok()?.duration),
        ticks(timeline.EndTime().ok()?.duration),
        timestamp(timeline.LastUpdatedTime().ok()?.universal_time)?,
    ))
}

/// Windows counts in steps of 100 nanoseconds since 1601.
fn timestamp(ticks: i64) -> Option<Timestamp> {
    const UNIX_EPOCH: i64 = 116_444_736_000_000_000;
    let since_epoch = ticks.checked_sub(UNIX_EPOCH).filter(|ticks| *ticks > 0)?;

    Timestamp::from_nanosecond(i128::from(since_epoch) * 100).ok()
}

/// How long the keyboard and mouse have been untouched, or zero when that is unknown.
pub fn idle_time() -> Duration {
    let mut last_input = LASTINPUTINFO {
        cbSize: size_of::<LASTINPUTINFO>() as u32,
        dwTime: 0,
    };

    // SAFETY: `last_input` is a valid structure that carries its own size.
    unsafe {
        if !GetLastInputInfo(&mut last_input).as_bool() {
            return Duration::ZERO;
        }

        // Both counters start over after 49 days...
        Duration::from_millis(GetTickCount().wrapping_sub(last_input.dwTime).into())
    }
}

/// The app in front, or `None` for the desktop, the lock screen, and the like.
pub fn focused_app() -> Result<Option<FocusedApp>> {
    let Some(program) = foreground_program() else {
        return Ok(None);
    };
    let Some(stem) = program.file_stem().map(|stem| stem.to_string_lossy().into_owned()) else {
        return Ok(None);
    };
    let id = stem.to_lowercase();
    if SYSTEM_PROGRAMS.contains(&id.as_str()) {
        return Ok(None);
    }

    let name = description(&program).unwrap_or(stem);
    let path = config::directory()?.join("focused-app.json");
    let earlier = fs::read(&path)
        .ok()
        .and_then(|contents| serde_json::from_slice(&contents).ok());
    let focus = Focus::next(earlier, id, name, Timestamp::now());
    // Without the file, only how long the app has been in front is lost...
    let _ = serde_json::to_vec(&focus).map(|contents| config::write_private(&path, &contents));

    Ok(Some(focus.app))
}

/// Windows doesn't tell since when a window is in front, so every check leaves that for the next one.
#[derive(Serialize, Deserialize)]
struct Focus {
    app: FocusedApp,
    seen_at: Timestamp,
}

impl Focus {
    fn next(earlier: Option<Self>, id: String, name: String, now: Timestamp) -> Self {
        let since = earlier
            .filter(|earlier| earlier.app.id == id && now.duration_since(earlier.seen_at) < FOCUS_EXPIRES_AFTER)
            .map_or(now, |earlier| earlier.app.since);

        Self {
            app: FocusedApp { id, name, since },
            seen_at: now,
        }
    }
}

fn foreground_program() -> Option<PathBuf> {
    // SAFETY: only reads which window is in front. A window that closes meanwhile makes the calls below fail.
    let window = unsafe { GetForegroundWindow() };
    if window.is_invalid() || DESKTOP_WINDOWS.contains(&class_name(window).as_str()) {
        return None;
    }

    let owner = process_id(window);
    let program = program(owner)?;
    let is_frame = program
        .file_stem()
        .is_some_and(|stem| stem.eq_ignore_ascii_case(APP_FRAME));

    if is_frame {
        return self::program(guest_process(window, owner)?);
    }
    Some(program)
}

fn class_name(window: HWND) -> String {
    let mut name = [0; 256];
    // SAFETY: the buffer outlives the call, which gets its length.
    let length = unsafe { GetClassNameW(window, &mut name) };

    String::from_utf16_lossy(&name[..usize::try_from(length).unwrap_or(0)])
}

fn process_id(window: HWND) -> u32 {
    let mut id = 0;
    // SAFETY: `id` outlives the call.
    unsafe { GetWindowThreadProcessId(window, Some(&mut id)) };

    id
}

/// The process of the store app inside a frame.
fn guest_process(frame: HWND, owner: u32) -> Option<u32> {
    struct Search {
        owner: u32,
        found: Option<u32>,
    }

    unsafe extern "system" fn visit(window: HWND, search: LPARAM) -> BOOL {
        // SAFETY: the pointer comes from the call below, which waits for every visit.
        let search = unsafe { &mut *(search.0 as *mut Search) };
        let id = process_id(window);
        if id != 0 && id != search.owner {
            search.found = Some(id);
        }

        search.found.is_none().into()
    }

    let mut search = Search { owner, found: None };
    // SAFETY: `search` outlives the call, and only `visit` uses it meanwhile.
    let _ = unsafe { EnumChildWindows(Some(frame), Some(visit), LPARAM(&raw mut search as isize)) };

    search.found
}

fn program(process: u32) -> Option<PathBuf> {
    let mut path = [0; 1024];
    let mut length = path.len() as u32;

    // SAFETY: the handle is closed on every path, and `length` is the size of the buffer.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?;
        let result = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(path.as_mut_ptr()), &mut length);
        let _ = CloseHandle(process);
        result.ok()?;
    }

    Some(String::from_utf16_lossy(&path[..length as usize]).into())
}

/// The name a program gives itself, such as "Google Chrome" for `chrome.exe`.
fn description(program: &Path) -> Option<String> {
    let program = HSTRING::from(program.as_os_str());

    // SAFETY: the buffer has the size Windows asked for.
    let version = unsafe {
        let size = GetFileVersionInfoSizeW(&program, None);
        let mut version = vec![0u8; size as usize];
        GetFileVersionInfoW(&program, None, size, version.as_mut_ptr().cast()).ok()?;
        version
    };

    let translation = version_value(&version, r"\VarFileInfo\Translation")?;
    let (language, code_page) = match translation {
        [language, code_page, ..] => (language, code_page),
        _ => return None,
    };
    let text = version_value(
        &version,
        &format!(r"\StringFileInfo\{language:04x}{code_page:04x}\FileDescription"),
    )?;
    let text = String::from_utf16_lossy(text);
    let text = text.trim_end_matches('\0').trim();

    (!text.is_empty()).then(|| text.into())
}

/// One value of a version resource, which consists of 16-bit numbers or characters.
fn version_value<'a>(version: &'a [u8], name: &str) -> Option<&'a [u16]> {
    let mut value: *mut c_void = std::ptr::null_mut();
    let mut length = 0;
    // SAFETY: `version` was filled by Windows, and the value points into it.
    let is_found =
        unsafe { VerQueryValueW(version.as_ptr().cast(), &HSTRING::from(name), &mut value, &mut length) }.as_bool();
    if !is_found || value.is_null() || length == 0 {
        return None;
    }

    // Texts are measured in characters, and the translation in bytes...
    let count = if name.ends_with("Translation") {
        length / 2
    } else {
        length
    };
    // SAFETY: Windows aligns values to 32 bits, and `count` stays within what it reported.
    Some(unsafe { std::slice::from_raw_parts(value.cast(), count as usize) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_keeps_its_start_while_it_stays_in_front() {
        let at = |second| Timestamp::from_second(second).unwrap();
        let focus = |earlier, id: &str, second| Focus::next(earlier, id.into(), id.into(), at(second));

        let first = focus(None, "code", 100);
        let second = focus(Some(first), "code", 103);
        assert_eq!(second.app.since, at(100));

        let other = focus(Some(second), "chrome", 106);
        assert_eq!(other.app.since, at(106));

        let much_later = focus(Some(other), "chrome", 1000);
        assert_eq!(much_later.app.since, at(1000));
    }

    #[test]
    fn times_are_converted_from_1601() {
        assert_eq!(
            timestamp(116_444_736_000_000_000 + 10_000_000),
            Timestamp::from_second(1).ok()
        );
        assert_eq!(timestamp(0), None);
    }

    #[test]
    fn programs_are_known_by_their_own_name() {
        let system = Path::new(r"C:\windows\system32\kernel32.dll");

        assert!(description(system).is_some_and(|name| !name.is_empty()));
        assert_eq!(description(Path::new(r"C:\missing.exe")), None);
    }
}
