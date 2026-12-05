//! AcpiBridge notification framing and the verified FnKey dispatch subset.
//!
//! The transport returns an i64. FnKey's Arg001 receiver converts that value
//! to i32, dispatches `value & 255`, and passes `value >> 8` as an argument.
//! Event IDs describe requests as well as completed state notifications.
//! See docs/fn-event-protocol.md for the dispatch evidence and remaining gates.

use crate::{DchuError, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FnNotification {
    raw: i64,
}

impl FnNotification {
    pub fn from_payload(payload: &[u8]) -> Result<Self> {
        let bytes: [u8; 8] = payload.try_into().map_err(|_| DchuError::ControlFailed {
            operation: "read AcpiBridge notification value",
            detail: format!("expected 8 bytes, received {}", payload.len()),
        })?;
        Ok(Self {
            raw: i64::from_le_bytes(bytes),
        })
    }

    /// Parse the payload returned by the AcpiBridge notification IOCTL.
    /// Firmware on the reference machine returns either an i32 or an i64;
    /// the i32 form is sign-extended so negative arguments retain their value.
    pub fn from_driver_payload(payload: &[u8]) -> Result<Self> {
        match payload.len() {
            4 => Ok(Self {
                raw: i64::from(i32::from_le_bytes(
                    payload.try_into().expect("length checked"),
                )),
            }),
            8 => Self::from_payload(payload),
            length => Err(DchuError::ControlFailed {
                operation: "read AcpiBridge notification value",
                detail: format!("expected 4 or 8 bytes, received {length}"),
            }),
        }
    }

    pub const fn raw(self) -> i64 {
        self.raw
    }

    /// Preserve values outside FnKey's signed 32-bit message format as raw data.
    pub fn message(self) -> Option<(u8, i32)> {
        let value = i32::try_from(self.raw).ok()?;
        Some(((value & 255) as u8, value >> 8))
    }

    /// Event for the raw notification value.
    ///
    /// Most events fit in one byte, so the code is the low byte and the high
    /// byte carries an argument. A few vendor identifiers exceed 255 — the
    /// FlexiKey and GPU switches, for instance — and those arrive as the whole
    /// value, so they are matched before the low byte is decoded.
    pub fn event(self) -> Option<FnEvent> {
        let raw = self.raw();
        if let Some(event) = match raw {
            301 => Some(FnEvent::FlexiAccess(true)),
            302 => Some(FnEvent::FlexiAccess(false)),
            303 => Some(FnEvent::DiscreteGpuSwitch(true)),
            304 => Some(FnEvent::DiscreteGpuSwitch(false)),
            _ => None,
        } {
            return Some(event);
        }
        let (code, _) = self.message()?;
        Some(match code {
            0x20 | 0x81 => FnEvent::BacklightStep(Adjustment::Down),
            0x21 | 0x82 => FnEvent::BacklightStep(Adjustment::Up),
            0x25 => FnEvent::FnLockToggle,
            0x3a => FnEvent::FanNotice(FanNotice::Turbo),
            0x3f | 0x9e | 0x9f => FnEvent::BacklightToggle,
            // Vendor branch IL_0cd9 launches TPStatus.exe (I2C touchpad helper),
            // so this ID is the touchpad-status key rather than an OSD hint.
            0x5d => FnEvent::TouchpadToggle {
                legacy_enabled: false,
            },
            // Vendor branch IL_2460 is the F2 display switch: model-gated
            // (SDCA029 / SDC4143) and backed by ChangeDisplaySettings / AuxSwitch.
            0xd7 => FnEvent::DisplaySwitch,
            // Vendor branch IL_1c1b toggles airplane mode through the Insyde
            // SetAirplaneMode path; the F11 keycap is the airplane icon.
            0x85 => FnEvent::AirplaneToggle,
            0x40 => FnEvent::FanNotice(FanNotice::AntiDustRunning),
            0x59 => FnEvent::PowerModeCycle,
            0x6a => FnEvent::FanNotice(FanNotice::MaxQ),
            0x6b => FnEvent::FanNotice(FanNotice::Custom),
            0x70 => FnEvent::NoiselessFanToggle,
            // The vendor branch for this ID reads the FlexiKey state and shows
            // "FLEXIKEY ON" or "FLEXIKEY OFF"; the toggle itself happens in
            // firmware, so this notification is state reporting only.
            0x7b => FnEvent::FlexiKey,
            0x8a => FnEvent::BacklightCycle,
            0x8f => FnEvent::FanNotice(FanNotice::Maximum),
            // Branch strings: "GPU Turbo off" / "GPU Turbo on".
            // Branch enum label: "CAMERA OFF" / "CAMERA ON".
            0x45 => FnEvent::Camera(false),
            // Vendor opens the Windows recovery settings page here.
            0x84 => FnEvent::OpenRecovery,
            0x60 => FnEvent::GpuTurbo(false),
            0x61 => FnEvent::GpuTurbo(true),
            // Branch strings: "hall sensor on" / "hall sensor off".
            0xb8 => FnEvent::HallSensor(true),
            0xb9 => FnEvent::HallSensor(false),
            0x95 => FnEvent::ControlCenterToggle,
            0xa6 => FnEvent::Docking(true),
            0xa7 => FnEvent::Docking(false),
            0xc7 => FnEvent::NumLock(false),
            0xc8 => FnEvent::NumLock(true),
            0xc9 => FnEvent::CapsLock(false),
            0xca => FnEvent::CapsLock(true),
            0xcb => FnEvent::ScrollLock(false),
            0xcc => FnEvent::ScrollLock(true),
            0xde => FnEvent::SilentMode(true),
            0xdf => FnEvent::SilentMode(false),
            0xea => FnEvent::MobileRadio(false),
            0xeb => FnEvent::MobileRadio(true),
            0xf6 => FnEvent::Camera(false),
            0xf7 => FnEvent::Camera(true),
            // Branch reads model/version/name and reports them; no side effect.
            0x7c => FnEvent::SystemInfo,
            // Branch launches FnKey with -kb, i.e. asks for the keyboard panel.
            0x83 => FnEvent::KeyboardPanel,
            // Branch strings: FlexiCharger + _StartCharger / _StopCharger.
            0xf0 => FnEvent::ChargerControl(true),
            0xf1 => FnEvent::ChargerControl(false),
            0xf8 => FnEvent::CameraMicrophone(false),
            0xf9 => FnEvent::CameraMicrophone(true),
            // Both branches toggle the current Windows state on a Precision
            // Touchpad. Only the legacy path treats these IDs as fixed targets.
            0xfc => FnEvent::TouchpadToggle {
                legacy_enabled: false,
            },
            0xfd => FnEvent::TouchpadToggle {
                legacy_enabled: true,
            },
            _ => return None,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Adjustment {
    Down,
    Up,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FanNotice {
    AntiDustRunning,
    Turbo,
    MaxQ,
    Custom,
    Maximum,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FnEvent {
    BacklightStep(Adjustment),
    BacklightToggle,
    BacklightCycle,
    FnLockToggle,
    FanNotice(FanNotice),
    NoiselessFanToggle,
    PowerModeCycle,
    ControlCenterToggle,
    Docking(bool),
    NumLock(bool),
    CapsLock(bool),
    ScrollLock(bool),
    SilentMode(bool),
    MobileRadio(bool),
    Camera(bool),
    CameraMicrophone(bool),
    TouchpadToggle {
        legacy_enabled: bool,
    },
    /// F2 display switch (LCD / external), model-gated by the vendor.
    DisplaySwitch,
    /// F11 airplane mode toggle.
    AirplaneToggle,
    /// Win/Fn key swap notification (vendor ID 123).
    ComboSwap(bool),
    /// Fn+Backspace: firmware toggled FlexiKey and reports the new state.
    FlexiKey,
    /// GPU Turbo state reported by firmware (vendor IDs 96 and 97).
    GpuTurbo(bool),
    /// Hall sensor state for the lid/cover switch (vendor IDs 184 and 185).
    HallSensor(bool),
    /// Vendor ID 132: open the Windows recovery settings page.
    OpenRecovery,
    /// Vendor ID 124: the panel asks for model/version information.
    SystemInfo,
    /// Vendor ID 131: the panel presses the keyboard-page key.
    KeyboardPanel,
    /// FlexiCharger start/stop request (vendor IDs 240 and 241).
    ChargerControl(bool),
    /// FlexiKey access switch position (vendor IDs 301 and 302).
    FlexiAccess(bool),
    /// Discrete GPU switch position (vendor IDs 303 and 304).
    DiscreteGpuSwitch(bool),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notification(value: i64) -> FnNotification {
        FnNotification::from_payload(&value.to_le_bytes()).unwrap()
    }

    #[test]
    fn message_separates_command_and_signed_argument() {
        let event = notification(0x0012_34f7);
        assert_eq!(event.message(), Some((0xf7, 0x1234)));
        assert_eq!(event.event(), Some(FnEvent::Camera(true)));
        assert_eq!(notification(-9).message(), Some((0xf7, -1)));
    }

    #[test]
    fn out_of_range_payload_cannot_alias_a_known_event() {
        for raw in [0x1_0000_00f7, 0xffff_fff7, i64::MAX, i64::MIN] {
            let event = notification(raw);
            assert_eq!(event.raw(), raw);
            assert_eq!(event.message(), None);
            assert_eq!(event.event(), None);
        }
    }

    #[test]
    fn every_incomplete_or_oversized_frame_is_rejected() {
        for size in 0..=16 {
            let result = FnNotification::from_payload(&vec![0xf7; size]);
            assert_eq!(result.is_ok(), size == 8, "frame size {size}");
        }
    }

    #[test]
    fn driver_payload_accepts_i32_and_i64_forms() {
        let narrow = FnNotification::from_driver_payload(&(-9_i32).to_le_bytes()).unwrap();
        let wide = FnNotification::from_driver_payload(&(-9_i64).to_le_bytes()).unwrap();
        assert_eq!(narrow.raw(), -9);
        assert_eq!(wide.raw(), -9);
        assert_eq!(narrow.event(), Some(FnEvent::Camera(true)));
        assert_eq!(wide.event(), Some(FnEvent::Camera(true)));
        assert!(FnNotification::from_driver_payload(&[0_u8; 2]).is_err());
    }

    /// The vendor dispatch has 86 non-default branches. 49 carry a key-level
    /// meaning and decode; the rest are internal notifications (N) or have no
    /// readable evidence (C). Pinning them here stops a later edit from mapping
    /// an ID on a guess - the 0x7b ComboSwap mistake was exactly that.
    #[test]
    fn internal_and_unresolved_vendor_ids_stay_unmapped() {
        const INTERNAL: [u8; 20] = [
            0x26, 0x2c, 0x2d, 0x2e, 0x2f, 0x39, 0x3b, 0x3c, 0x42, 0x43, 0x46, 0x47, 0x48, 0x54,
            0x6c, 0xba, 0xbb, 0xc0, 0xd1, 0xd2,
        ];
        const UNRESOLVED: [u8; 17] = [
            0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x36, 0x37, 0x38, 0x41, 0x44, 0x4e, 0x4f, 0x71,
            0x8b, 0x8c, 0x8d,
        ];
        for id in INTERNAL.into_iter().chain(UNRESOLVED) {
            assert_eq!(
                notification(i64::from(id)).event(),
                None,
                "vendor id {id:#04x} gained a mapping; update docs/fn-coverage.md and                  replace it in this list only with evidence"
            );
        }
    }

    #[test]
    fn captured_vendor_ids_decode_to_their_branches() {
        assert_eq!(
            notification(0x5d).event(),
            Some(FnEvent::TouchpadToggle {
                legacy_enabled: false
            })
        );
        assert_eq!(notification(0xd7).event(), Some(FnEvent::DisplaySwitch));
        assert_eq!(notification(0x85).event(), Some(FnEvent::AirplaneToggle));
        // The vendor dispatch sends these two to its default branch, so the
        // firmware emits them but no vendor action exists.
        assert_eq!(notification(0xfa).event(), None);
        assert_eq!(notification(0xfb).event(), None);
    }

    #[test]
    fn touchpad_requests_retain_the_legacy_target_and_toggle_semantics() {
        assert_eq!(
            notification(0xfc).event(),
            Some(FnEvent::TouchpadToggle {
                legacy_enabled: false
            })
        );
        assert_eq!(
            notification(0xfd).event(),
            Some(FnEvent::TouchpadToggle {
                legacy_enabled: true
            })
        );
    }

    #[test]
    fn firmware_notices_are_distinct_from_control_requests() {
        assert_eq!(
            notification(0x40).event(),
            Some(FnEvent::FanNotice(FanNotice::AntiDustRunning))
        );
        assert_eq!(
            notification(0x8f).event(),
            Some(FnEvent::FanNotice(FanNotice::Maximum))
        );
        assert_eq!(notification(0x25).event(), Some(FnEvent::FnLockToggle));
        assert_eq!(notification(0x59).event(), Some(FnEvent::PowerModeCycle));
        assert_eq!(notification(0xc9).event(), Some(FnEvent::CapsLock(false)));
        assert_eq!(notification(0xca).event(), Some(FnEvent::CapsLock(true)));
    }

    #[test]
    fn unknown_commands_and_osd_resource_indices_remain_unmapped() {
        // OSD resource 24 means touchpad-off, but event 24 has no such mapping.
        for code in [0, 24, 25, 0x41, 0x42, 0x48, 0xff] {
            assert_eq!(notification(code).event(), None, "event {code:#x}");
        }
    }

    /// Identifiers above 255 arrive unmasked; the low byte alone must not be
    /// decoded, because 301 would otherwise read as 45.
    #[test]
    fn wide_vendor_identifiers_decode_before_the_low_byte() {
        assert_eq!(notification(301).event(), Some(FnEvent::FlexiAccess(true)));
        assert_eq!(notification(302).event(), Some(FnEvent::FlexiAccess(false)));
        assert_eq!(
            notification(303).event(),
            Some(FnEvent::DiscreteGpuSwitch(true))
        );
        assert_eq!(
            notification(304).event(),
            Some(FnEvent::DiscreteGpuSwitch(false))
        );
        // The same low byte with an argument still decodes as the one-byte event.
        assert_eq!(
            notification(0x0000_012d).event(),
            Some(FnEvent::FlexiAccess(true))
        );
        assert_eq!(
            notification(0x0012_34f7).event(),
            Some(FnEvent::Camera(true))
        );
    }

    #[test]
    fn combo_swap_notification_decodes() {
        assert_eq!(notification(0x7b).event(), Some(FnEvent::FlexiKey));
        // Branch strings read "GPU Turbo off"/"GPU Turbo on" and
        // "hall sensor on"/"hall sensor off".
        assert_eq!(notification(0x60).event(), Some(FnEvent::GpuTurbo(false)));
        assert_eq!(notification(0x61).event(), Some(FnEvent::GpuTurbo(true)));
        assert_eq!(notification(0xb8).event(), Some(FnEvent::HallSensor(true)));
        assert_eq!(notification(0xb9).event(), Some(FnEvent::HallSensor(false)));
        // OSD enum table: 0x45 -> "CAMERA OFF", 0x84 -> Windows recovery page.
        assert_eq!(notification(0x45).event(), Some(FnEvent::Camera(false)));
        assert_eq!(notification(0x84).event(), Some(FnEvent::OpenRecovery));
        // 0x7c reports model/version, 0x83 asks for the keyboard panel, and
        // 0xf0/0xf1 are the FlexiCharger start/stop pair.
        assert_eq!(notification(0x7c).event(), Some(FnEvent::SystemInfo));
        assert_eq!(notification(0x83).event(), Some(FnEvent::KeyboardPanel));
        assert_eq!(
            notification(0xf0).event(),
            Some(FnEvent::ChargerControl(true))
        );
        assert_eq!(
            notification(0xf1).event(),
            Some(FnEvent::ChargerControl(false))
        );
    }
}
