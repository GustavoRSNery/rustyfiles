//! Whether this session is being watched through a remote screen viewer.
//!
//! WHY IT EXISTS: HyperGlass is drawn by the graphics card (D3D11 + DirectComposition) over a copy of the screen behind the window.
//! A remote viewer that takes its picture of the desktop another way (Chrome Remote Desktop on Windows 10 was the one that showed it)
//! never receives that window: the person sees an empty screen while the program runs and answers clicks. The plain "Solid" look is
//! an ordinary window and every viewer shows it. So when a viewer is there, HyperGlass is not started.
//!
//! WHICH WINDOWS. Only where the glass hides its windows from every capture: with Windows 10 (and Windows 11 before 24H2) the engine
//! keeps its own windows out of the picture it bends with `WDA_EXCLUDEFROMCAPTURE`, and a viewer cannot see them. From Windows 11 24H2
//! on the engine leaves them out through a capture session's own exclusion list, the windows stay in every capture, and the viewer
//! shows the glass as it is (seen on a Windows 11 24H2 PC through Chrome Remote Desktop). There the glass stays.
//!
//! LIVE. The answer is looked at again about every second, so the look follows the viewer: Solid when one connects, the chosen
//! material back when it leaves (`settings::watch_remote_viewer` acts on a change). `RUSTYFILES_FORCE_GLASS=1` says "no viewer" on
//! any PC, for someone whose viewer does show the glass.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// The first Windows 11 build whose glass leaves its windows in the capture (24H2).
pub const SESSION_CAPTURE_BUILD: u32 = 26100;

/// The engine ran with the windows hidden from capture on a Windows that normally does not need it (24H2 without the permission for a
/// capture without border): from then on this PC counts as one where a viewer cannot see the glass.
static HIDDEN_SEEN: AtomicBool = AtomicBool::new(false);

/// Whether a viewer of this Windows cannot see the glass windows. Pure. An unreadable build (0) counts as "cannot".
pub fn glass_hidden_from_viewers(build: u32, hidden_seen: bool) -> bool {
    hidden_seen || build < SESSION_CAPTURE_BUILD
}

/// Called with `true` when the engine hides its windows from capture (`rf_win::glass::capture_mode()` is `Affinity`).
pub fn note_glass_hidden(hidden: bool) {
    if hidden {
        HIDDEN_SEEN.store(true, Ordering::Relaxed);
    }
}

/// The programs that take the picture of the user's desktop for a remote viewer, lowercase and without ".exe".
/// Chrome Remote Desktop runs `remoting_desktop` inside the signed-in session (the `remoting_host` and the others stay in session 0).
const VIEWER_PROCESSES: &[&str] = &["remoting_desktop"];

/// Whether a remote viewer that cannot see the glass is capturing this session. Looked at again after a second (the scan of the
/// processes is a few milliseconds, and the look asks many times a second).
pub fn viewer_present() -> bool {
    static LAST: Mutex<Option<(Instant, bool)>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((at, answer)) = *last
        && at.elapsed() < Duration::from_secs(1)
    {
        return answer;
    }
    let answer = !force_glass()
        && glass_hidden_from_viewers(crate::osver::build(), HIDDEN_SEEN.load(Ordering::Relaxed))
        && (session_is_remote() || viewer_process_in_my_session());
    *last = Some((Instant::now(), answer));
    answer
}

/// The parts of the answer of [`viewer_present`], for the log (looked at fresh, not from the one-second memory).
pub fn explain() -> String {
    format!(
        "force_glass={} build={} hidden_seen={} rdp_session={} viewer_process_in_my_session={}",
        force_glass(),
        crate::osver::build(),
        HIDDEN_SEEN.load(Ordering::Relaxed),
        session_is_remote(),
        viewer_process_in_my_session()
    )
}

fn force_glass() -> bool {
    std::env::var_os("RUSTYFILES_FORCE_GLASS").is_some()
}

/// Whether an executable name (`remoting_desktop.exe`, any case) is one of the viewers' capture programs. Pure.
pub fn is_viewer_process(exe: &str) -> bool {
    let lower = exe.trim().to_ascii_lowercase();
    let name = lower.strip_suffix(".exe").unwrap_or(&lower);
    VIEWER_PROCESSES.contains(&name)
}

/// A Remote Desktop (RDP) session: Windows itself says so.
fn session_is_remote() -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_REMOTESESSION};
    // SAFETY: a plain query.
    unsafe { GetSystemMetrics(SM_REMOTESESSION) != 0 }
}

/// A viewer's capture program running in the same Windows session as this program.
fn viewer_process_in_my_session() -> bool {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS};
    use windows::Win32::System::RemoteDesktop::ProcessIdToSessionId;
    let mut mine = 0u32;
    // SAFETY: plain queries; the snapshot handle is closed before returning.
    unsafe {
        if ProcessIdToSessionId(std::process::id(), &mut mine).is_err() {
            return false;
        }
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return false };
        let mut e = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut found = false;
        if Process32FirstW(snap, &mut e).is_ok() {
            loop {
                let len = e.szExeFile.iter().position(|c| *c == 0).unwrap_or(e.szExeFile.len());
                if is_viewer_process(&String::from_utf16_lossy(&e.szExeFile[..len])) {
                    let mut theirs = u32::MAX;
                    if ProcessIdToSessionId(e.th32ProcessID, &mut theirs).is_ok() && theirs == mine {
                        found = true;
                        break;
                    }
                }
                if Process32NextW(snap, &mut e).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snap);
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrome_remote_desktop_capture_program_is_a_viewer() {
        for yes in ["remoting_desktop.exe", "REMOTING_DESKTOP.EXE", " remoting_desktop.exe ", "remoting_desktop"] {
            assert!(is_viewer_process(yes), "{yes}");
        }
    }

    #[test]
    fn its_session_zero_helpers_and_other_programs_are_not() {
        for no in ["remoting_host.exe", "remoting_network.exe", "remoting_crashpad_handler.exe", "explorer.exe", "", "desktop.exe"] {
            assert!(!is_viewer_process(no), "{no}");
        }
    }

    /// The real Windows path: a program of ours called `remoting_desktop.exe` runs in this session, and the scan finds it.
    #[test]
    fn a_running_capture_program_in_this_session_is_found() {
        let dir = std::env::temp_dir().join(format!("rf-viewer-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let fake = dir.join("remoting_desktop.exe");
        let ping = std::path::Path::new(&std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into())).join(r"System32\PING.EXE");
        std::fs::copy(&ping, &fake).unwrap();
        let mut child = std::process::Command::new(&fake).args(["-n", "30", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(500));
        let seen = viewer_process_in_my_session();
        let _ = child.kill();
        let _ = child.wait();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(seen, "the scan did not find the running remoting_desktop.exe");
    }

    #[test]
    fn only_windows_that_hide_the_glass_from_a_viewer_need_the_plain_look() {
        assert!(glass_hidden_from_viewers(19045, false), "Windows 10");
        assert!(glass_hidden_from_viewers(22631, false), "Windows 11 23H2");
        assert!(glass_hidden_from_viewers(0, false), "unreadable build");
        assert!(!glass_hidden_from_viewers(26100, false), "Windows 11 24H2 keeps the glass in the capture");
        assert!(!glass_hidden_from_viewers(26300, false));
        assert!(glass_hidden_from_viewers(26300, true), "24H2 whose engine hid the windows anyway");
    }

    #[test]
    fn asking_twice_gives_the_same_answer() {
        assert_eq!(viewer_present(), viewer_present());
    }
}
