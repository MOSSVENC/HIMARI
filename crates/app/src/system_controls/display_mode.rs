//! Display topology switching for the Fn+F2 display key.
//!
//! The vendor key cycles the active output set. Windows exposes the same
//! operation through the CCD API: asking `SetDisplayConfig` for a named topology
//! with `SDC_APPLY` reconfigures the outputs without this crate tracking paths
//! and modes itself.

use crate::localization::tr;

/// The topology a display switch moves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Topology {
    /// Only the internal panel.
    Internal,
    /// Every connected output shows the same image.
    Clone,
    /// Outputs form one desktop.
    Extend,
    /// Only the external outputs.
    External,
}

impl Topology {
    const ORDER: [Self; 4] = [Self::Internal, Self::Clone, Self::Extend, Self::External];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Internal => tr("Internal display"),
            Self::Clone => tr("Duplicate"),
            Self::Extend => tr("Extend"),
            Self::External => tr("External display"),
        }
    }

    /// Next topology in the cycle. External falls back to internal, which is what
    /// the key does when only one output is present.
    pub(crate) fn next(self) -> Self {
        let index = Self::ORDER
            .iter()
            .position(|candidate| *candidate == self)
            .unwrap_or(0);
        Self::ORDER[(index + 1) % Self::ORDER.len()]
    }
}

/// Current topology, or `None` when the platform cannot report it.
pub(crate) fn current_topology() -> Option<Topology> {
    #[cfg(windows)]
    {
        platform::current()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Switch to `topology`, returning the condition that was applied.
pub(crate) fn apply(topology: Topology) -> Result<Topology, String> {
    #[cfg(windows)]
    {
        platform::apply(topology)
    }
    #[cfg(not(windows))]
    {
        let _ = topology;
        Err("display switching is only available on Windows".to_owned())
    }
}

/// Advance to the next topology and report where it landed.
pub(crate) fn cycle() -> Result<Topology, String> {
    let next = current_topology().map_or(Topology::Clone, Topology::next);
    apply(next)
}

#[cfg(windows)]
mod platform {
    use windows_sys::Win32::Devices::Display::{
        DISPLAYCONFIG_TOPOLOGY_CLONE, DISPLAYCONFIG_TOPOLOGY_EXTEND,
        DISPLAYCONFIG_TOPOLOGY_EXTERNAL, DISPLAYCONFIG_TOPOLOGY_ID,
        DISPLAYCONFIG_TOPOLOGY_INTERNAL, QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig, SDC_APPLY,
        SDC_TOPOLOGY_CLONE, SDC_TOPOLOGY_EXTEND, SDC_TOPOLOGY_EXTERNAL, SDC_TOPOLOGY_INTERNAL,
        SetDisplayConfig,
    };
    use windows_sys::Win32::Foundation::ERROR_SUCCESS;

    use super::Topology;

    pub(super) fn current() -> Option<Topology> {
        let mut paths = 0_u32;
        let mut modes = 0_u32;
        // SAFETY: both counters are writable local storage and the call only
        // reports how large the caller's arrays must be.
        let status = unsafe {
            windows_sys::Win32::Devices::Display::GetDisplayConfigBufferSizes(
                QDC_ONLY_ACTIVE_PATHS,
                &mut paths,
                &mut modes,
            )
        };
        if status != ERROR_SUCCESS || paths == 0 {
            return None;
        }
        let mut path_array = vec![
            windows_sys::Win32::Devices::Display::DISPLAYCONFIG_PATH_INFO::default();
            paths as usize
        ];
        let mut mode_array = vec![
            windows_sys::Win32::Devices::Display::DISPLAYCONFIG_MODE_INFO::default();
            modes as usize
        ];
        let mut topology: DISPLAYCONFIG_TOPOLOGY_ID = 0;
        // SAFETY: the arrays were sized by the call above, their lengths are
        // passed exactly, and `topology` is writable local storage.
        let status = unsafe {
            QueryDisplayConfig(
                QDC_ONLY_ACTIVE_PATHS,
                &mut paths,
                path_array.as_mut_ptr(),
                &mut modes,
                mode_array.as_mut_ptr(),
                &mut topology,
            )
        };
        if status != ERROR_SUCCESS {
            return None;
        }
        match topology {
            DISPLAYCONFIG_TOPOLOGY_INTERNAL => Some(Topology::Internal),
            DISPLAYCONFIG_TOPOLOGY_CLONE => Some(Topology::Clone),
            DISPLAYCONFIG_TOPOLOGY_EXTEND => Some(Topology::Extend),
            DISPLAYCONFIG_TOPOLOGY_EXTERNAL => Some(Topology::External),
            _ => None,
        }
    }

    pub(super) fn apply(topology: Topology) -> Result<Topology, String> {
        let flag = match topology {
            Topology::Internal => SDC_TOPOLOGY_INTERNAL,
            Topology::Clone => SDC_TOPOLOGY_CLONE,
            Topology::Extend => SDC_TOPOLOGY_EXTEND,
            Topology::External => SDC_TOPOLOGY_EXTERNAL,
        };
        // SAFETY: a topology request supplies no path or mode arrays, which the
        // API documents as valid, and the flags combine one topology with APPLY.
        let status =
            unsafe { SetDisplayConfig(0, std::ptr::null(), 0, std::ptr::null(), flag | SDC_APPLY) };
        if status == ERROR_SUCCESS as i32 {
            Ok(topology)
        } else {
            Err(format!("SetDisplayConfig returned {status}"))
        }
    }
}
