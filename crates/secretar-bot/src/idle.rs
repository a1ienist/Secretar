use std::time::Duration;

/// Abstraction for detecting user inactivity and blocking apps (e.g. games).
pub trait IdleDetector: Send + Sync {
    /// How long since the last keyboard or mouse input on this PC.
    fn idle_duration(&self) -> Duration;

    /// Returns the name of the first matching process from `excluded` if currently running.
    fn blocking_process_running(&self, excluded: &[String]) -> Option<String>;
}

/// Windows implementation using Win32 `GetLastInputInfo` and `tasklist`.
pub struct WindowsIdleDetector;

#[cfg(windows)]
impl IdleDetector for WindowsIdleDetector {
    fn idle_duration(&self) -> Duration {
        use windows_sys::Win32::System::SystemInformation::GetTickCount;
        use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};

        let mut info = LASTINPUTINFO {
            cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32,
            dwTime: 0,
        };
        let ok = unsafe { GetLastInputInfo(&mut info) };
        if ok == 0 {
            return Duration::ZERO;
        }
        let now = unsafe { GetTickCount() };
        let elapsed_ms = now.wrapping_sub(info.dwTime) as u64;
        Duration::from_millis(elapsed_ms)
    }

    fn blocking_process_running(&self, excluded: &[String]) -> Option<String> {
        if excluded.is_empty() {
            return None;
        }
        let output = std::process::Command::new("tasklist")
            .args(["/FO", "CSV", "/NH"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        let stdout = String::from_utf8_lossy(&output.stdout).to_lowercase();
        let running: Vec<&str> = stdout
            .lines()
            .filter_map(|line| {
                let first = line.split(',').next()?;
                Some(first.trim().trim_matches('"'))
            })
            .collect();

        for proc_name in excluded {
            let target = proc_name.trim().to_lowercase();
            if !target.is_empty() && running.iter().any(|name| *name == target) {
                return Some(proc_name.clone());
            }
        }
        None
    }
}

#[cfg(not(windows))]
impl IdleDetector for WindowsIdleDetector {
    fn idle_duration(&self) -> Duration {
        Duration::ZERO
    }

    fn blocking_process_running(&self, _excluded: &[String]) -> Option<String> {
        None
    }
}
