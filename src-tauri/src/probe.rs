//! Reads what the engine needs from Windows: idle time and "don't interrupt" state.
//! Every failure degrades to "not idle / not suppressed" — never a panic.

pub trait SystemProbe: Send + Sync {
    /// Seconds since the last keyboard/mouse input.
    fn idle_secs(&self) -> u64;
    fn fullscreen(&self) -> bool;
    fn microphone(&self) -> bool;
}

pub struct WindowsProbe;

#[cfg(windows)]
mod imp {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_QWORD, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
    };
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    use windows::Win32::UI::Shell::{
        QUNS_BUSY, QUNS_PRESENTATION_MODE, QUNS_RUNNING_D3D_FULL_SCREEN, SHQueryUserNotificationState,
    };
    use windows::core::{HSTRING, PWSTR, w};

    pub fn idle_secs() -> u64 {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        unsafe {
            if !GetLastInputInfo(&mut info).as_bool() {
                return 0;
            }
            // Both are 32-bit millisecond tick counts; wrapping_sub handles the 49-day wrap.
            (GetTickCount().wrapping_sub(info.dwTime) / 1000) as u64
        }
    }

    pub fn fullscreen() -> bool {
        use windows::Win32::Foundation::RECT;
        use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
        use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowRect, GetDesktopWindow, GetShellWindow};
        if let Ok(s) = unsafe { SHQueryUserNotificationState() } {
            if s == QUNS_BUSY || s == QUNS_RUNNING_D3D_FULL_SCREEN || s == QUNS_PRESENTATION_MODE {
                return true;
            }
        }
        // Some borderless players do not set the shell's presentation state.
        unsafe {
            let w = GetForegroundWindow();
            if w.is_invalid() || w == GetDesktopWindow() || w == GetShellWindow() { return false; }
            let mut rect = RECT::default();
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let monitor = MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST);
            if GetWindowRect(w, &mut rect).is_err() || !GetMonitorInfoW(monitor, &mut info).as_bool() {
                return false;
            }
            let screen = info.rcMonitor;
            rect.left <= screen.left && rect.right >= screen.right &&
                rect.top <= screen.top && rect.bottom >= screen.bottom
        }
    }

    const MIC: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore\microphone";

    pub fn mic_in_use() -> bool {
        any_app_using(MIC) || any_app_using(&format!(r"{MIC}\NonPackaged"))
    }

    fn read_qword(key: HKEY, sub: &HSTRING, name: windows::core::PCWSTR) -> Option<u64> {
        let mut v: u64 = 0;
        let mut size = size_of::<u64>() as u32;
        let rc = unsafe {
            RegGetValueW(key, sub, name, RRF_RT_QWORD, None, Some(&mut v as *mut u64 as *mut _), Some(&mut size))
        };
        (rc == ERROR_SUCCESS).then_some(v)
    }

    /// An app is using the mic when its LastUsedTimeStart is set and LastUsedTimeStop is 0.
    fn any_app_using(path: &str) -> bool {
        let mut key = HKEY::default();
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path), Some(0), KEY_READ, &mut key) }
            != ERROR_SUCCESS
        {
            return false;
        }
        let mut found = false;
        let mut i = 0u32;
        loop {
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            let rc = unsafe {
                RegEnumKeyExW(key, i, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None)
            };
            if rc != ERROR_SUCCESS {
                break;
            }
            let sub = HSTRING::from_wide(&buf[..len as usize]);
            let start = read_qword(key, &sub, w!("LastUsedTimeStart")).unwrap_or(0);
            let stop = read_qword(key, &sub, w!("LastUsedTimeStop"));
            if start != 0 && stop == Some(0) {
                found = true;
                break;
            }
            i += 1;
        }
        unsafe {
            let _ = RegCloseKey(key);
        }
        found
    }
}

#[cfg(windows)]
impl SystemProbe for WindowsProbe {
    fn idle_secs(&self) -> u64 {
        imp::idle_secs()
    }
    fn fullscreen(&self) -> bool { imp::fullscreen() }
    fn microphone(&self) -> bool { imp::mic_in_use() }
}

#[cfg(not(windows))]
impl SystemProbe for WindowsProbe {
    fn idle_secs(&self) -> u64 {
        0
    }
    fn fullscreen(&self) -> bool { false }
    fn microphone(&self) -> bool { false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn probe_reads_without_panicking() {
        let p = WindowsProbe;
        let idle = p.idle_secs();
        let _ = (p.fullscreen(), p.microphone());
        assert!(idle < 60 * 60 * 24 * 365);
    }
}
