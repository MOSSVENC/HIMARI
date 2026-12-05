//! Early reconciliation for the OEM keyboard class filter.
//!
//! The signed filter remains installed and loaded. HIMARI does
//! not use its macro interception path, so the guard keeps the filter in
//! pass-through mode and excludes USB keyboards from it. The boot service and
//! the interactive process both invoke the guard; it also repairs the state if
//! the vendor stack rewrites the filter flags later in the boot sequence.
//!
//! The filter device is machine-wide and shared with the vendor stack, and it
//! exposes no read-back, so a correction is a blind write that cannot be
//! verified. Repeating that write on a timer therefore cannot detect or repair
//! drift - it only adds load on a device the firmware also owns. The guard now
//! writes once when it starts and once more only when the vendor console exits
//! and ownership returns; in between it only watches for that transition.

#[cfg(any(windows, test))]
use std::time::Duration;
#[cfg(windows)]
use std::time::Instant;

/// How often the guard looks for the vendor console starting or stopping.
///
/// This is a process-list scan, not a device write: the device itself is written
/// once per ownership change.
#[cfg(any(windows, test))]
const OWNERSHIP_POLL: Duration = Duration::from_secs(30);

/// Start the process-lifetime filter guard once.
pub(crate) fn start_filter_guard() {
    #[cfg(windows)]
    {
        use std::sync::OnceLock;

        static STARTED: OnceLock<()> = OnceLock::new();
        if STARTED.set(()).is_err() {
            return;
        }
        let result = std::thread::Builder::new()
            .name("input-filter-guard".to_owned())
            .spawn(guard_loop);
        if let Err(error) = result {
            crate::diagnostics::log_action(&format!("input filter guard could not start: {error}"));
        }
    }
}

#[cfg(windows)]
fn guard_loop() {
    let mut last_error: Option<String> = None;
    let mut applied = false;
    let mut yielded = false;
    loop {
        // A blind write on a timer cannot detect drift, because the device has no
        // read-back. Apply once, then apply again only when ownership changes.
        let vendor_console = original_control_center_running();
        if vendor_console {
            if !yielded {
                log_guard("original Control Center is running; input filter ownership yielded");
            }
            yielded = true;
            applied = false;
            last_error = None;
            std::thread::sleep(OWNERSHIP_POLL);
            continue;
        }
        if yielded {
            log_guard("original Control Center exited; input filter ownership resumed");
            yielded = false;
        }
        if !applied {
            match reconcile_once() {
                Ok(()) => {
                    log_guard("keyboard interception disabled; USB keyboard bypass active");
                    applied = true;
                    last_error = None;
                }
                Err(error) => {
                    if last_error.as_deref() != Some(error.as_str()) {
                        log_guard(&error);
                    }
                    last_error = Some(error);
                }
            }
        }
        std::thread::sleep(OWNERSHIP_POLL);
    }
}

#[cfg(windows)]
fn original_control_center_running() -> bool {
    crate::process_query::any_running(&[
        "CC40.exe",
        "ControlCenter30.exe",
        "COUWP.exe",
        "ControlCenter.exe",
    ])
}

#[cfg(windows)]
fn log_guard(message: &str) {
    use std::io::Write as _;

    crate::diagnostics::log_action(&format!("input filter guard: {message}"));
    let root = crate::product::product_data_dir();
    if std::fs::create_dir_all(&root).is_err() {
        return;
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join("input-guard.log"))
    {
        // The boot-time ordering question ("did the guard run before the first
        // key press?") is unanswerable without a timestamp on every line.
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|elapsed| elapsed.as_millis())
            .unwrap_or_default();
        let _ = writeln!(file, "{stamp} {message}");
    }
}

#[cfg(windows)]
fn reconcile_once() -> Result<(), String> {
    use himari_protocol::KeyboardFilter;

    let filter = KeyboardFilter::open()
        .map_err(|error| format!("could not open the keyboard filter device: {error}"))?;
    let usb = filter.set_usb_enabled(false);
    let interception = filter.set_enabled(false);
    match (usb, interception) {
        (_, Err(error)) => Err(format!("could not disable keyboard interception: {error}")),
        (Err(error), Ok(())) => Err(format!(
            "keyboard interception is disabled, but USB bypass is unavailable: {error}"
        )),
        (Ok(()), Ok(())) => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The filter device has no read-back, so a periodic blind write cannot
    /// repair drift - it only adds load on a device the firmware also owns. The
    /// guard therefore writes once per ownership change and only polls the
    /// process list in between.
    #[test]
    fn guard_writes_on_ownership_change_not_on_a_timer() {
        assert_eq!(OWNERSHIP_POLL, Duration::from_secs(30));
        let source = include_str!("input_recovery.rs");
        let start = source.find("fn guard_loop()").expect("guard loop present");
        let end = source
            .find("fn original_control_center_running")
            .expect("helper present");
        let loop_body = &source[start..end];
        assert_eq!(
            loop_body.matches("reconcile_once()").count(),
            1,
            "the guard loop must reach the device through a single guarded call"
        );
        assert!(
            loop_body.contains("if !applied"),
            "the write must be gated on a state transition"
        );
    }
}
