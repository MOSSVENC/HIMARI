#[cfg(windows)]
use super::registry::{
    broadcast_setting_change, delete_registry_value, read_registry_dword, read_registry_string,
    wide, write_registry_dword, write_registry_string,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DisplayCareState {
    pub taskbar_auto_hide: bool,
    pub taskbar_transparency: bool,
    pub dark_mode: bool,
    pub monitor_ac_minutes: u32,
    pub monitor_dc_minutes: u32,
    pub screen_saver_enabled: bool,
    pub screen_saver_type: u8,
    pub screen_saver_minutes: u32,
}

/// One-line outcome note for a restore attempt, shared by every setter so that
/// the error text stays uniform and the setter bodies stay readable.
#[cfg(windows)]
fn restored(result: Result<(), String>, what: &str) -> String {
    result.map_or_else(
        |error| format!("could not restore {what}: {error}"),
        |()| format!("restored {what}"),
    )
}

#[cfg(windows)]
pub fn display_care_state() -> Result<DisplayCareState, String> {
    let (monitor_ac_minutes, monitor_dc_minutes) =
        timeouts_in_minutes(read_monitor_timeout_seconds()?);
    let (screen_saver_enabled, screen_saver_seconds) = read_screen_saver_parameters()?;
    let screen_saver_type = read_screen_saver_type()?;
    Ok(DisplayCareState {
        taskbar_auto_hide: read_taskbar_auto_hide()?,
        taskbar_transparency: read_registry_dword(
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
            "EnableTransparency",
        )?
        .unwrap_or(1)
            != 0,
        dark_mode: read_dark_mode()?,
        monitor_ac_minutes,
        monitor_dc_minutes,
        screen_saver_enabled,
        screen_saver_type,
        screen_saver_minutes: timeout_seconds_to_minutes(screen_saver_seconds),
    })
}

#[cfg(not(windows))]
pub fn display_care_state() -> Result<DisplayCareState, String> {
    Err("display care is only available on Windows".to_owned())
}

#[cfg(windows)]
pub fn set_taskbar_auto_hide(enabled: bool) -> Result<(), String> {
    let previous = read_taskbar_auto_hide()?;
    set_taskbar_auto_hide_raw(enabled)?;
    if read_taskbar_auto_hide()? == enabled {
        return Ok(());
    }
    let rollback = restored(set_taskbar_auto_hide_raw(previous), "taskbar auto-hide");
    Err(format!(
        "taskbar auto-hide readback expected {enabled}; {rollback}"
    ))
}

#[cfg(not(windows))]
pub fn set_taskbar_auto_hide(_enabled: bool) -> Result<(), String> {
    Err("taskbar auto-hide is only available on Windows".to_owned())
}

#[cfg(windows)]
pub fn set_taskbar_transparency(enabled: bool) -> Result<(), String> {
    let previous = read_registry_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
    )?
    .unwrap_or(1);
    write_registry_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        u32::from(enabled),
    )?;
    broadcast_setting_change("ImmersiveColorSet");
    let actual = read_registry_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
    )?
    .unwrap_or(1)
        != 0;
    if actual == enabled {
        return Ok(());
    }
    let _ = write_registry_dword(
        r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
        "EnableTransparency",
        previous,
    );
    broadcast_setting_change("ImmersiveColorSet");
    Err(format!(
        "taskbar transparency readback expected {enabled}, got {actual}"
    ))
}

#[cfg(not(windows))]
pub fn set_taskbar_transparency(_enabled: bool) -> Result<(), String> {
    Err("taskbar transparency is only available on Windows".to_owned())
}

#[cfg(windows)]
pub fn set_dark_mode(enabled: bool) -> Result<(), String> {
    // Both registry values are captured separately: they are distinct settings
    // that happen to be driven together, and a shared `bool` would flatten a
    // user's divergent pair into one value on rollback.
    let previous = read_dark_mode_values()?;
    if let Err(error) = set_dark_mode_raw(enabled) {
        let rollback = restored(
            set_dark_mode_values(previous.0, previous.1),
            "appearance mode",
        );
        return Err(format!("{error}; {rollback}"));
    }
    let actual = read_dark_mode()?;
    if actual == enabled {
        return Ok(());
    }
    let rollback = restored(
        set_dark_mode_values(previous.0, previous.1),
        "appearance mode",
    );
    Err(format!(
        "appearance-mode readback expected {enabled}, got {actual}; {rollback}"
    ))
}

#[cfg(not(windows))]
pub fn set_dark_mode(_enabled: bool) -> Result<(), String> {
    Err("appearance mode is only available on Windows".to_owned())
}

#[cfg(windows)]
pub fn set_monitor_timeouts(ac_minutes: u32, dc_minutes: u32) -> Result<(), String> {
    if ac_minutes > 1_440 || dc_minutes > 1_440 {
        return Err("monitor timeout must be within 24 hours".to_owned());
    }
    let previous = read_monitor_timeout_seconds()?;
    write_monitor_timeouts_raw(ac_minutes, dc_minutes)?;
    // Compare in seconds so sub-minute precision in the stored value does not
    // masquerade as a failed write.
    let actual = read_monitor_timeout_seconds()?;
    let expected = (ac_minutes.saturating_mul(60), dc_minutes.saturating_mul(60));
    if actual == expected {
        return Ok(());
    }
    let rollback = restored(
        write_monitor_timeouts_raw(previous.0 / 60, previous.1 / 60),
        "monitor timeouts",
    );
    let (actual_ac, actual_dc) = timeouts_in_minutes(actual);
    Err(format!(
        "monitor timeout readback expected AC={ac_minutes} DC={dc_minutes}, got AC={actual_ac} DC={actual_dc}; {rollback}"
    ))
}

#[cfg(not(windows))]
pub fn set_monitor_timeouts(_ac_minutes: u32, _dc_minutes: u32) -> Result<(), String> {
    Err("monitor timeout is only available on Windows".to_owned())
}

#[cfg(windows)]
pub fn set_screen_saver(enabled: bool, screen_saver_type: u8, minutes: u32) -> Result<(), String> {
    if screen_saver_type > 6 {
        return Err("unknown screen-saver type".to_owned());
    }
    if enabled && screen_saver_type == 0 {
        return Err("choose a screen saver before enabling it".to_owned());
    }
    if minutes > 999 {
        return Err("screen-saver timeout must be at most 999 minutes".to_owned());
    }
    let previous = display_care_state()?;
    let previous_seconds = read_screen_saver_timeout_seconds()?;
    let previous_saver = (
        previous.screen_saver_enabled,
        previous.screen_saver_type,
        previous_seconds,
    );
    if let Err(error) = set_screen_saver_raw(enabled, screen_saver_type, minutes) {
        let rollback = restored(
            set_screen_saver_raw_seconds(previous_saver.0, previous_saver.1, previous_saver.2),
            "screen saver",
        );
        return Err(format!("{error}; {rollback}"));
    }
    let actual = read_screen_saver_parameters().and_then(|(active, seconds)| {
        read_screen_saver_type().map(|kind| (active, seconds, kind))
    })?;
    let (actual_enabled, actual_seconds, actual_type) = actual;
    // Compare in seconds: storing a timeout that is not a whole minute and then
    // comparing rounded minutes would report a false mismatch.
    if actual_enabled == enabled
        && actual_type == screen_saver_type
        && actual_seconds == minutes.saturating_mul(60)
    {
        return Ok(());
    }
    let rollback = restored(
        set_screen_saver_raw_seconds(previous_saver.0, previous_saver.1, previous_saver.2),
        "screen saver",
    );
    Err(format!(
        "screen-saver readback expected enabled={enabled} type={screen_saver_type} minutes={minutes}, got enabled={actual_enabled} type={actual_type} minutes={}; {rollback}",
        timeout_seconds_to_minutes(actual_seconds)
    ))
}

#[cfg(not(windows))]
pub fn set_screen_saver(
    _enabled: bool,
    _screen_saver_type: u8,
    _minutes: u32,
) -> Result<(), String> {
    Err("screen saver is only available on Windows".to_owned())
}

#[cfg(windows)]
fn read_taskbar_auto_hide() -> Result<bool, String> {
    use windows_sys::Win32::UI::Shell::{ABM_GETSTATE, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};

    let mut data = APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        ..APPBARDATA::default()
    };
    // SAFETY: `data` is a live APPBARDATA with cbSize initialized, satisfying
    // SHAppBarMessage's pointer and layout requirements for ABM_GETSTATE.
    let state = unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) };
    Ok(state as u32 & ABS_AUTOHIDE != 0)
}

#[cfg(windows)]
fn set_taskbar_auto_hide_raw(enabled: bool) -> Result<(), String> {
    use windows_sys::Win32::UI::Shell::{
        ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::FindWindowW;

    let class = wide("Shell_TrayWnd");
    // SAFETY: `class` is NUL-terminated and remains alive through the call.
    let hwnd = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
    if hwnd.is_null() {
        return Err("the Windows taskbar window was not found".to_owned());
    }
    let mut data = APPBARDATA {
        cbSize: std::mem::size_of::<APPBARDATA>() as u32,
        hWnd: hwnd,
        lParam: if enabled {
            (ABS_AUTOHIDE | ABS_ALWAYSONTOP) as isize
        } else {
            ABS_ALWAYSONTOP as isize
        },
        ..APPBARDATA::default()
    };
    // SAFETY: `data` is a live APPBARDATA whose cbSize and hWnd are initialized
    // for ABM_SETSTATE; SHAppBarMessage may update the structure in place.
    unsafe {
        SHAppBarMessage(ABM_SETSTATE, &mut data);
    }
    Ok(())
}

#[cfg(windows)]
fn read_dark_mode_values() -> Result<(u32, u32), String> {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    Ok((
        read_registry_dword(KEY, "AppsUseLightTheme")?.unwrap_or(1),
        read_registry_dword(KEY, "SystemUsesLightTheme")?.unwrap_or(1),
    ))
}

#[cfg(windows)]
fn read_dark_mode() -> Result<bool, String> {
    // A divergent pair (apps light, system dark) cannot be expressed by one
    // bool. Treat it as a mismatch so the caller does not report success for a
    // state it never wrote.
    let (apps, system) = read_dark_mode_values()?;
    if apps == system {
        Ok(apps == 0)
    } else {
        Err(format!(
            "the appearance mode values disagree (AppsUseLightTheme={apps}, SystemUsesLightTheme={system})"
        ))
    }
}

#[cfg(windows)]
fn set_dark_mode_values(apps_light: u32, system_light: u32) -> Result<(), String> {
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    write_registry_dword(KEY, "AppsUseLightTheme", apps_light)?;
    write_registry_dword(KEY, "SystemUsesLightTheme", system_light)?;
    broadcast_setting_change("ImmersiveColorSet");
    Ok(())
}

#[cfg(windows)]
fn set_dark_mode_raw(enabled: bool) -> Result<(), String> {
    let light = u32::from(!enabled);
    set_dark_mode_values(light, light)
}

/// Reads a timeout expressed in seconds back as whole minutes, rounding up so
/// that stored sub-minute values are not silently reported as a smaller state.
#[cfg(any(windows, test))]
fn timeout_seconds_to_minutes(seconds: u32) -> u32 {
    seconds.div_ceil(60)
}

/// The power API stores seconds. Callers that show minutes must round up:
/// truncating would let a 90-second timeout read back as "1 minute", and the
/// readback guard would then reject a value Windows had accepted.
#[cfg(windows)]
fn timeouts_in_minutes(seconds: (u32, u32)) -> (u32, u32) {
    (
        timeout_seconds_to_minutes(seconds.0),
        timeout_seconds_to_minutes(seconds.1),
    )
}

#[cfg(windows)]
fn read_monitor_timeout_seconds() -> Result<(u32, u32), String> {
    use super::power;
    use windows_sys::core::GUID;

    const VIDEO_SUBGROUP: GUID = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
    const VIDEO_POWERDOWN: GUID = GUID::from_u128(0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e);

    power::read_pair(&VIDEO_SUBGROUP, &VIDEO_POWERDOWN)
        .map_err(|_| "the active power scheme does not expose monitor timeout".to_owned())
}

#[cfg(windows)]
fn write_monitor_timeouts_raw(ac: u32, dc: u32) -> Result<(), String> {
    use super::power;
    use windows_sys::core::GUID;

    const VIDEO_SUBGROUP: GUID = GUID::from_u128(0x7516b95f_f776_4464_8c53_06167f40cc99);
    const VIDEO_POWERDOWN: GUID = GUID::from_u128(0x3c0bc021_c8a8_4e07_a973_6b14cbcb2b7e);
    power::write_pair(
        &VIDEO_SUBGROUP,
        &VIDEO_POWERDOWN,
        ac.saturating_mul(60),
        dc.saturating_mul(60),
    )
    .map_err(|_| "could not update monitor timeouts".to_owned())
}

#[cfg(windows)]
fn read_screen_saver_parameters() -> Result<(bool, u32), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_GETSCREENSAVEACTIVE, SPI_GETSCREENSAVETIMEOUT, SystemParametersInfoW,
    };

    let mut active = 0_i32;
    let mut seconds = 0_u32;
    // SAFETY: each SystemParametersInfoW call uses the documented output type
    // and a live mutable local of the matching size.
    let (active_ok, timeout_ok) = unsafe {
        (
            SystemParametersInfoW(
                SPI_GETSCREENSAVEACTIVE,
                0,
                (&mut active as *mut i32).cast(),
                0,
            ),
            SystemParametersInfoW(
                SPI_GETSCREENSAVETIMEOUT,
                0,
                (&mut seconds as *mut u32).cast(),
                0,
            ),
        )
    };
    let enabled = if active_ok == 0 {
        read_registry_string(r"Control Panel\Desktop", "ScreenSaveActive")?.as_deref() == Some("1")
    } else {
        active != 0
    };
    if timeout_ok == 0 {
        seconds = read_registry_string(r"Control Panel\Desktop", "ScreenSaveTimeOut")?
            .and_then(|value| value.parse::<u32>().ok())
            .unwrap_or(0);
    }
    Ok((enabled, seconds))
}

#[cfg(windows)]
fn read_screen_saver_timeout_seconds() -> Result<u32, String> {
    Ok(read_screen_saver_parameters()?.1)
}

#[cfg(windows)]
fn read_screen_saver_type() -> Result<u8, String> {
    let Some(path) = read_registry_string("Control Panel\\Desktop", "SCRNSAVE.EXE")? else {
        return Ok(0);
    };
    Ok(screen_saver_type_from_path(&path))
}

#[cfg(windows)]
fn screen_saver_type_from_path(path: &str) -> u8 {
    let name = path
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or(path)
        .to_ascii_lowercase();
    match name.as_str() {
        "sstext3d.scr" => 1,
        "scrnsave.scr" => 2,
        "bubbles.scr" => 3,
        "mystify.scr" => 4,
        "photoscreensaver.scr" => 5,
        "ribbons.scr" => 6,
        _ => 0,
    }
}

#[cfg(windows)]
fn screen_saver_path(screen_saver_type: u8) -> Option<String> {
    let file = match screen_saver_type {
        1 => "ssText3d.scr",
        2 => "scrnsave.scr",
        3 => "Bubbles.scr",
        4 => "Mystify.scr",
        5 => "PhotoScreensaver.scr",
        6 => "Ribbons.scr",
        _ => return None,
    };
    let root = std::env::var_os("SystemRoot").unwrap_or_else(|| "C:\\Windows".into());
    Some(
        std::path::PathBuf::from(root)
            .join("System32")
            .join(file)
            .to_string_lossy()
            .to_string(),
    )
}

#[cfg(windows)]
fn set_screen_saver_raw(enabled: bool, screen_saver_type: u8, minutes: u32) -> Result<(), String> {
    set_screen_saver_raw_seconds(enabled, screen_saver_type, minutes.saturating_mul(60))
}

#[cfg(windows)]
fn set_screen_saver_raw_seconds(
    enabled: bool,
    screen_saver_type: u8,
    seconds: u32,
) -> Result<(), String> {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        SPI_SETSCREENSAVEACTIVE, SPI_SETSCREENSAVETIMEOUT, SPIF_SENDWININICHANGE,
        SystemParametersInfoW,
    };

    write_registry_string(
        "Control Panel\\Desktop",
        "ScreenSaveActive",
        if enabled { "1" } else { "0" },
    )?;
    match screen_saver_path(screen_saver_type) {
        Some(path) => write_registry_string("Control Panel\\Desktop", "SCRNSAVE.EXE", &path)?,
        None => delete_registry_value("Control Panel\\Desktop", "SCRNSAVE.EXE")?,
    }
    write_registry_string(
        "Control Panel\\Desktop",
        "ScreenSaveTimeOut",
        &seconds.to_string(),
    )?;
    // SAFETY: the setter actions take scalar parameters and null output pointers;
    // both calls use documented flags and need no additional buffer storage.
    let (active_ok, timeout_ok) = unsafe {
        (
            SystemParametersInfoW(
                SPI_SETSCREENSAVEACTIVE,
                u32::from(enabled),
                std::ptr::null_mut(),
                SPIF_SENDWININICHANGE,
            ),
            SystemParametersInfoW(
                SPI_SETSCREENSAVETIMEOUT,
                seconds,
                std::ptr::null_mut(),
                SPIF_SENDWININICHANGE,
            ),
        )
    };
    if active_ok == 0 || timeout_ok == 0 {
        return Err("Windows rejected the screen-saver update".to_owned());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    use super::screen_saver_type_from_path;
    use super::timeout_seconds_to_minutes;

    /// The readback guard compares stored seconds, so the minute view must not
    /// round a stored value down and then claim Windows ignored the write.
    #[test]
    fn stored_seconds_round_up_to_whole_minutes() {
        assert_eq!(timeout_seconds_to_minutes(0), 0);
        assert_eq!(timeout_seconds_to_minutes(1), 1);
        assert_eq!(timeout_seconds_to_minutes(59), 1);
        assert_eq!(timeout_seconds_to_minutes(60), 1);
        assert_eq!(timeout_seconds_to_minutes(61), 2);
        assert_eq!(timeout_seconds_to_minutes(90), 2);
        assert_eq!(timeout_seconds_to_minutes(600), 10);
    }

    #[cfg(windows)]
    #[test]
    fn maps_vendor_screen_saver_types() {
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\ssText3d.scr"),
            1
        );
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\scrnsave.scr"),
            2
        );
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\Bubbles.scr"),
            3
        );
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\Mystify.scr"),
            4
        );
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\PhotoScreensaver.scr"),
            5
        );
        assert_eq!(
            screen_saver_type_from_path(r"C:\Windows\System32\Ribbons.scr"),
            6
        );
        assert_eq!(screen_saver_type_from_path(r"C:\Other\saver.scr"), 0);
    }
}
