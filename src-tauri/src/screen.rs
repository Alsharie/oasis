//! Evening screen warmth and dimming via the display gamma ramp.
//! The maths is pure and tested; `apply` talks to Windows.

use chrono::{NaiveTime, Timelike};

pub type Ramp = [[u16; 256]; 3];

const DAY_K: u32 = 6500;
const TRANSITION_MIN: f32 = 30.0;

/// Colour temperature and brightness for a time of day: day = (6500 K, 1.0),
/// evening = (evening_kelvin, evening_brightness %), with 30-minute fades
/// starting at `evening_hour:00` and `morning_hour:00`.
pub fn target_at(now: NaiveTime, evening_hour: u32, morning_hour: u32, evening_kelvin: u32, evening_brightness: u32) -> (u32, f32) {
    let mins = (now.hour() * 60 + now.minute()) as f32 + now.second() as f32 / 60.0;
    let (ev, mo) = ((evening_hour * 60) as f32, (morning_hour * 60) as f32);
    let f = if mins >= ev && mins < ev + TRANSITION_MIN {
        (mins - ev) / TRANSITION_MIN
    } else if mins >= mo && mins < mo + TRANSITION_MIN {
        1.0 - (mins - mo) / TRANSITION_MIN
    } else if mins >= ev + TRANSITION_MIN || mins < mo {
        1.0
    } else {
        0.0
    };
    let k = DAY_K as f32 - f * (DAY_K as f32 - evening_kelvin as f32);
    let b = 1.0 - f * (1.0 - evening_brightness as f32 / 100.0);
    (k.round() as u32, b)
}

/// Tanner Helland's blackbody approximation, as 0–255 per channel.
fn raw_rgb(k: u32) -> (f32, f32, f32) {
    let t = k as f32 / 100.0;
    let r = if t <= 66.0 { 255.0 } else { 329.698_73 * (t - 60.0).powf(-0.133_204_76) };
    let g = if t <= 66.0 { 99.470_8 * t.ln() - 161.119_57 } else { 288.122_16 * (t - 60.0).powf(-0.075_514_85) };
    let b = if t >= 66.0 {
        255.0
    } else if t <= 19.0 {
        0.0
    } else {
        138.517_73 * (t - 10.0).ln() - 305.044_8
    };
    (r.clamp(0.0, 255.0), g.clamp(0.0, 255.0), b.clamp(0.0, 255.0))
}

/// Channel multipliers 0..1, normalised so 6500 K is exactly neutral.
pub fn kelvin_to_rgb(k: u32) -> (f32, f32, f32) {
    let (r, g, b) = raw_rgb(k.min(DAY_K));
    let (r0, g0, b0) = raw_rgb(DAY_K);
    ((r / r0).min(1.0), (g / g0).min(1.0), (b / b0).min(1.0))
}

pub fn identity_ramp() -> Ramp {
    let mut r = [[0u16; 256]; 3];
    for c in r.iter_mut() {
        for (i, v) in c.iter_mut().enumerate() {
            *v = (i * 257) as u16;
        }
    }
    r
}

pub fn ramp(k: u32, brightness: f32) -> Ramp {
    let (mr, mg, mb) = kelvin_to_rgb(k);
    let mut out = identity_ramp();
    for (c, m) in [mr, mg, mb].into_iter().enumerate() {
        for v in out[c].iter_mut() {
            *v = (*v as f32 * m * brightness).round().clamp(0.0, 65535.0) as u16;
        }
    }
    out
}

/// `t` = 0 → identity, 1 → `r`. Used to back off when Windows rejects a strong ramp.
pub fn blend(r: &Ramp, t: f32) -> Ramp {
    let id = identity_ramp();
    let mut out = id;
    for c in 0..3 {
        for i in 0..256 {
            out[c][i] = (id[c][i] as f32 + (r[c][i] as f32 - id[c][i] as f32) * t).round() as u16;
        }
    }
    out
}

/// Apply the strongest version of `r` Windows accepts (full, 75 %, 50 %, 25 %).
/// Returns the strength applied.
pub fn apply_best(r: &Ramp) -> anyhow::Result<f32> {
    for t in [1.0, 0.75, 0.5, 0.25] {
        if apply(&blend(r, t)).is_ok() {
            return Ok(t);
        }
    }
    anyhow::bail!("display rejected the gamma ramp")
}

/// Back to normal colours.
pub fn reset() {
    let _ = apply(&identity_ramp());
}

#[cfg(windows)]
pub fn apply(r: &Ramp) -> anyhow::Result<()> {
    use windows::Win32::Graphics::Gdi::{
        CreateDCW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISPLAY_DEVICEW, DeleteDC, EnumDisplayDevicesW,
    };
    use windows::Win32::UI::ColorSystem::SetDeviceGammaRamp;
    use windows::core::{PCWSTR, w};

    let mut accepted = Vec::new();
    let mut i = 0u32;
    loop {
        let mut dev = DISPLAY_DEVICEW { cb: size_of::<DISPLAY_DEVICEW>() as u32, ..Default::default() };
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut dev, 0) }.as_bool() {
            break;
        }
        i += 1;
        if !dev.StateFlags.contains(DISPLAY_DEVICE_ATTACHED_TO_DESKTOP) {
            continue;
        }
        let hdc = unsafe { CreateDCW(w!("DISPLAY"), PCWSTR(dev.DeviceName.as_ptr()), PCWSTR::null(), None) };
        if hdc.is_invalid() {
            continue;
        }
        let ok = unsafe { SetDeviceGammaRamp(hdc, r.as_ptr() as *const _) }.as_bool();
        unsafe {
            let _ = DeleteDC(hdc);
        }
        accepted.push(ok);
    }
    display_outcome(&accepted)
}

#[cfg(not(windows))]
pub fn apply(_r: &Ramp) -> anyhow::Result<()> {
    anyhow::bail!("not supported")
}

/// Is Windows Night Light on? Reads its settings blob; false on any failure.
#[cfg(windows)]
pub fn night_light_on() -> bool {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_BINARY, RegGetValueW};
    use windows::core::{HSTRING, w};
    let key = HSTRING::from(
        r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate",
    );
    let mut buf = [0u8; 64];
    let mut size = buf.len() as u32;
    let rc = unsafe {
        RegGetValueW(HKEY_CURRENT_USER, &key, w!("Data"), RRF_RT_REG_BINARY, None, Some(buf.as_mut_ptr() as *mut _), Some(&mut size))
    };
    // Byte 18 is 0x15 when Night Light is on, 0x13 when off.
    rc == ERROR_SUCCESS && size > 18 && buf[18] == 0x15
}

#[cfg(not(windows))]
pub fn night_light_on() -> bool {
    false
}

/// Set when the display refused every ramp strength; cleared when settings change.
pub static UNSUPPORTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Re-apply a steady target this often: Windows drops the ramp on sleep/resume,
/// display changes and hot-plug, and a new monitor needs it too.
const REFRESH_SECS: u64 = 60;

/// Drives the gamma ramp from the runtime loop: applies when the target moves and
/// refreshes it every minute; backs off on failure until settings change.
#[derive(Default)]
pub struct ScreenCtl {
    last: Option<((u32, f32), u64)>,
    failed_for: Option<(bool, u32, u32, u32, u32)>,
}

impl ScreenCtl {
    pub fn needs_apply(&self, target: (u32, f32), now: u64) -> bool {
        match self.last {
            None => true,
            Some(((k, b), at)) => {
                k.abs_diff(target.0) >= 25 || (b - target.1).abs() >= 0.005 || now.saturating_sub(at) >= REFRESH_SECS
            }
        }
    }

    pub fn applied(&mut self, target: (u32, f32), now: u64) {
        self.last = Some((target, now));
    }

    pub fn update(&mut self, on: bool, evening_hour: u32, morning_hour: u32, kelvin: u32, brightness: u32, now: u64) {
        use std::sync::atomic::Ordering;
        let sig = (on, evening_hour, morning_hour, kelvin, brightness);
        if self.failed_for == Some(sig) {
            return;
        }
        let target = if on {
            target_at(chrono::Local::now().time(), evening_hour, morning_hour, kelvin, brightness)
        } else {
            (DAY_K, 1.0)
        };
        // When off, restore normal colours once and then leave the display alone
        // (no periodic writes over calibration or other tools).
        let off_and_restored = !on && matches!(self.last, Some((t, _)) if t == (DAY_K, 1.0));
        if off_and_restored || !self.needs_apply(target, now) {
            return;
        }
        match apply_best(&ramp(target.0, target.1)) {
            Ok(_) => {
                self.applied(target, now);
                self.failed_for = None;
                UNSUPPORTED.store(false, Ordering::SeqCst);
            }
            Err(e) => {
                eprintln!("screen: {e}");
                self.failed_for = Some(sig);
                UNSUPPORTED.store(true, Ordering::SeqCst);
            }
        }
    }
}

/// Success if at least one display took the ramp: docks and virtual displays
/// that don't support gamma must not turn warmth off for the rest.
pub fn display_outcome(accepted: &[bool]) -> anyhow::Result<()> {
    if accepted.iter().any(|&ok| ok) {
        Ok(())
    } else {
        anyhow::bail!("no display accepted the gamma ramp")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reapplies_every_minute_and_when_target_moves() {
        let mut c = ScreenCtl::default();
        assert!(c.needs_apply((4500, 0.9), 1_000));
        c.applied((4500, 0.9), 1_000);
        assert!(!c.needs_apply((4500, 0.9), 1_059));
        assert!(c.needs_apply((4500, 0.9), 1_060));
        assert!(c.needs_apply((4400, 0.9), 1_001));
    }

    #[test]
    fn any_display_accepting_is_success() {
        assert!(display_outcome(&[true, false]).is_ok());
        assert!(display_outcome(&[false, true]).is_ok());
        assert!(display_outcome(&[false, false]).is_err());
        assert!(display_outcome(&[]).is_err());
    }
    use chrono::NaiveTime;

    fn at(h: u32, m: u32) -> NaiveTime {
        NaiveTime::from_hms_opt(h, m, 0).unwrap()
    }

    fn tgt(h: u32, m: u32) -> (u32, f32) {
        target_at(at(h, m), 20, 7, 4500, 90)
    }

    #[test]
    fn day_and_evening_targets() {
        assert_eq!(tgt(12, 0), (6500, 1.0));
        assert_eq!(tgt(19, 59), (6500, 1.0));
        assert_eq!(tgt(23, 0), (4500, 0.9));
        assert_eq!(tgt(3, 0), (4500, 0.9));
        assert_eq!(tgt(6, 59), (4500, 0.9));
        assert_eq!(tgt(7, 30), (6500, 1.0));
    }

    #[test]
    fn transition_is_linear_over_30_min() {
        let (k, b) = tgt(20, 15);
        assert_eq!(k, 5500);
        assert!((b - 0.95).abs() < 1e-4);
        let (k, b) = tgt(7, 15);
        assert_eq!(k, 5500);
        assert!((b - 0.95).abs() < 1e-4);
    }

    #[test]
    fn wraps_past_midnight() {
        let (k, _) = target_at(at(23, 20), 23, 7, 4500, 90);
        assert_eq!(k, 6500 - (2000 * 2 / 3));
        assert_eq!(target_at(at(0, 10), 23, 7, 4500, 90), (4500, 0.9));
    }

    #[test]
    fn kelvin_6500_is_neutral() {
        let (r, g, b) = kelvin_to_rgb(6500);
        assert!((r - 1.0).abs() < 1e-6 && (g - 1.0).abs() < 1e-6 && (b - 1.0).abs() < 1e-6);
    }

    #[test]
    fn lower_kelvin_cuts_blue_more_than_green() {
        let (r, g, b) = kelvin_to_rgb(4500);
        assert!(r >= 0.99);
        assert!(g < 1.0 && b < g);
        let (_, _, b2) = kelvin_to_rgb(3400);
        assert!(b2 < b);
    }

    #[test]
    fn identity_ramp_is_linear() {
        let r = identity_ramp();
        for c in 0..3 {
            assert_eq!(r[c][0], 0);
            assert_eq!(r[c][128], 128 * 257);
            assert_eq!(r[c][255], 65535);
        }
        assert_eq!(ramp(6500, 1.0), r);
    }

    #[test]
    fn ramp_scales_with_brightness() {
        let r = ramp(6500, 0.5);
        assert!((r[0][255] as i32 - 32767).abs() <= 1);
    }

    #[test]
    fn blend_moves_toward_identity() {
        let warm = ramp(3400, 0.7);
        let half = blend(&warm, 0.5);
        let id = identity_ramp();
        assert!(half[2][255] > warm[2][255] && half[2][255] < id[2][255]);
        assert_eq!(blend(&warm, 0.0), id);
        assert_eq!(blend(&warm, 1.0), warm);
    }
}
