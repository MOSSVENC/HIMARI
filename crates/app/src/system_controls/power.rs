use windows_sys::Win32::Foundation::LocalFree;
use windows_sys::Win32::System::Power::{
    PowerGetActiveScheme, PowerReadACValueIndex, PowerReadDCValueIndex, PowerSetActiveScheme,
    PowerWriteACValueIndex, PowerWriteDCValueIndex,
};
use windows_sys::core::GUID;

struct ActivePowerScheme(*mut GUID);

impl ActivePowerScheme {
    fn get() -> Result<Self, String> {
        let mut scheme = std::ptr::null_mut();
        // SAFETY: the output pointer refers to a live local pointer variable;
        // on success Windows returns an allocation owned by this wrapper.
        let status = unsafe { PowerGetActiveScheme(std::ptr::null_mut(), &mut scheme) };
        if status != 0 || scheme.is_null() {
            return Err("could not read the active power scheme".to_owned());
        }
        Ok(Self(scheme))
    }

    fn as_ptr(&self) -> *const GUID {
        self.0
    }

    fn activate(&self) -> Result<(), String> {
        // SAFETY: `self.0` is the non-null GUID allocation owned by this value
        // until Drop, and PowerSetActiveScheme only borrows it for the call.
        let status = unsafe { PowerSetActiveScheme(std::ptr::null_mut(), self.0) };
        if status == 0 {
            Ok(())
        } else {
            Err(format!(
                "could not activate the power scheme (status {status})"
            ))
        }
    }
}

impl Drop for ActivePowerScheme {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: `self.0` is the allocation returned by
            // PowerGetActiveScheme and is freed exactly once here.
            unsafe { LocalFree(self.0.cast()) };
        }
    }
}

pub(super) fn read_pair(subgroup: &GUID, setting: &GUID) -> Result<(u32, u32), String> {
    let scheme = ActivePowerScheme::get()?;
    read_pair_for_scheme(&scheme, subgroup, setting)
}

pub(super) fn write_both(subgroup: &GUID, setting: &GUID, value: u32) -> Result<(), String> {
    write_pair(subgroup, setting, value, value)
}

pub(super) fn write_pair(
    subgroup: &GUID,
    setting: &GUID,
    ac_value: u32,
    dc_value: u32,
) -> Result<(), String> {
    let scheme = ActivePowerScheme::get()?;
    let previous = read_pair_for_scheme(&scheme, subgroup, setting)?;
    // SAFETY: the active scheme and GUID references remain valid for both
    // calls; the write functions only consume scalar values and borrowed inputs.
    let (ac_status, dc_status) = unsafe {
        (
            PowerWriteACValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                ac_value,
            ),
            PowerWriteDCValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                dc_value,
            ),
        )
    };
    if ac_status != 0 {
        // Nothing was written, so there is no half-applied state to undo.
        return Err(format!(
            "could not update AC power setting (status {ac_status})"
        ));
    }
    if dc_status != 0 {
        let restored = restore(&scheme, subgroup, setting, previous);
        return Err(format!(
            "could not update DC power setting (status {dc_status}); {restored}"
        ));
    }
    scheme.activate().map_err(|error| {
        let restored = restore(&scheme, subgroup, setting, previous);
        format!("{error}; {restored}")
    })
}

/// Re-applies the values captured before a partial write. Both values are
/// written unconditionally: an untouched half is a no-op write, and keeping one
/// code path makes the rollback auditable.
fn restore(
    scheme: &ActivePowerScheme,
    subgroup: &GUID,
    setting: &GUID,
    previous: (u32, u32),
) -> String {
    // SAFETY: the scheme allocation and GUID references outlive the call; both
    // write functions only consume scalar values and borrowed inputs.
    let (ac_status, dc_status) = unsafe {
        (
            PowerWriteACValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                previous.0,
            ),
            PowerWriteDCValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                previous.1,
            ),
        )
    };
    if ac_status != 0 || dc_status != 0 {
        return "rollback of previous AC/DC values failed".to_owned();
    }
    // SAFETY: `scheme` still owns its allocation for the duration of this call.
    if scheme.activate().is_err() {
        return "rollback of previous AC/DC values failed".to_owned();
    }
    "restored previous AC/DC values".to_owned()
}

fn read_pair_for_scheme(
    scheme: &ActivePowerScheme,
    subgroup: &GUID,
    setting: &GUID,
) -> Result<(u32, u32), String> {
    let mut ac = 0_u32;
    let mut dc = 0_u32;
    // SAFETY: the scheme allocation and GUID references are valid for the
    // call, and `ac`/`dc` are live mutable u32 outputs.
    let (ac_status, dc_status) = unsafe {
        (
            PowerReadACValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                &mut ac,
            ),
            PowerReadDCValueIndex(
                std::ptr::null_mut(),
                scheme.as_ptr(),
                subgroup,
                setting,
                &mut dc,
            ),
        )
    };
    if ac_status != 0 || dc_status != 0 {
        return Err("the active power scheme does not expose this setting".to_owned());
    }
    Ok((ac, dc))
}
