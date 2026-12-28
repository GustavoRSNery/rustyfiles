//! Whether this session is being watched through a remote screen viewer.
//!
//! WHY IT EXISTS: HyperGlass is drawn by the graphics card (D3D11 + DirectComposition) over a copy of the screen behind the window.
//! A remote viewer that takes its picture of the desktop another way (Chrome Remote Desktop on Windows 10 was the one that showed it)
//! never receives that window: the person sees an empty screen while the program runs and answers clicks. The plain "Solid" look is
//! an ordinary window and every viewer shows it. So when a viewer is there, HyperGlass is not started.
//!
//! Read once, when the program starts: connecting later needs the program to be opened again. `RUSTYFILES_FORCE_GLASS=1` says "no
//! viewer" on any PC, for someone whose viewer does show the glass.

use std::sync::OnceLock;

/// The programs that take the picture of the user's desktop for a remote viewer, lowercase and without ".exe".
/// Chrome Remote Desktop runs `remoting_desktop` inside the signed-in session (the `remoting_host` and the others stay in session 0).
const VIEWER_PROCESSES: &[&str] = &["remoting_desktop"];

/// Whether a remote viewer is capturing this session. Read once.
pub fn viewer_present() -> bool {
    static V: OnceLock<bool> = OnceLock::new();
    *V.get_or_init(|| !force_glass() && (session_is_remote() || viewer_process_in_my_session()))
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
    fn asking_twice_gives_the_same_answer() {
        assert_eq!(viewer_present(), viewer_present());
    }
}
