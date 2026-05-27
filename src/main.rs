//! Bridges the EPOS B20 vendor-defined HID mute report to a synthetic KEY_MICMUTE
//! press via uinput.
//!
//! Report shape on /dev/hidrawN (interface 3, EP 0x88 IN):
//!   `80 02 <state> FF`
//!   - state 0x00 = unmuted
//!   - state 0x01 = muted
//!
//! Reports are state-based, not edge-based: the device only emits on
//! transitions. We synthesise a momentary press+release for each transition
//! so compositors toggling KEY_MICMUTE flip once per button press.

use std::fs::File;
use std::io::Read;
use std::thread;
use std::time::Duration;

use evdev::{
    uinput::{VirtualDevice, VirtualDeviceBuilder},
    AttributeSet, EventType, InputEvent, Key,
};

const HIDRAW_SYMLINK: &str = "/dev/epos-b20-mute";
const RECONNECT_DELAY: Duration = Duration::from_secs(2);
const BUF_SIZE: usize = 64; // EP wMaxPacketSize is 16 bytes; 64 is paranoia.

fn main() -> std::io::Result<()> {
    let mut uinput = build_uinput_device()?;
    eprintln!("epos-b20-mute: uinput device ready");

    loop {
        match run_session(&mut uinput) {
            Ok(()) => eprintln!("epos-b20-mute: device EOF; reconnecting"),
            Err(e) => eprintln!("epos-b20-mute: session error: {e}; reconnecting"),
        }
        thread::sleep(RECONNECT_DELAY);
    }
}

/// Creates the virtual uinput device exposing only KEY_MICMUTE.
fn build_uinput_device() -> std::io::Result<VirtualDevice> {
    let mut keys = AttributeSet::<Key>::new();
    keys.insert(Key::KEY_MICMUTE);
    VirtualDeviceBuilder::new()?
        .name("epos-b20-mute-bridge")
        .with_keys(&keys)?
        .build()
}

/// Runs one session: opens the hidraw node and reads until EOF or error.
fn run_session(uinput: &mut VirtualDevice) -> std::io::Result<()> {
    let mut hidraw = File::open(HIDRAW_SYMLINK)?;
    eprintln!("epos-b20-mute: connected to {HIDRAW_SYMLINK}");

    let mut buf = [0u8; BUF_SIZE];
    let mut last_state: Option<u8> = None;

    loop {
        let n = hidraw.read(&mut buf)?;
        if n == 0 {
            return Ok(());
        }
        last_state = handle_report(&buf[..n], last_state, uinput)?;
    }
}

/// Parses a single HID report and emits KEY_MICMUTE on state transitions.
///
/// Returns the updated mute state (carried across loop iterations).
fn handle_report(
    report: &[u8],
    last_state: Option<u8>,
    uinput: &mut VirtualDevice,
) -> std::io::Result<Option<u8>> {
    if !is_mute_report(report) {
        return Ok(last_state);
    }

    let state = report[2];
    if last_state == Some(state) {
        return Ok(last_state); // dedupe — defensive; firmware seems edge-only
    }

    emit_key_pulse(uinput, Key::KEY_MICMUTE)?;
    Ok(Some(state))
}

/// Returns true when the report matches the mute-state pattern `80 02 ?? FF`.
fn is_mute_report(report: &[u8]) -> bool {
    report.len() >= 4 && report[0] == 0x80 && report[1] == 0x02 && report[3] == 0xFF
}

/// Emits a momentary press+release for the given key.
fn emit_key_pulse(uinput: &mut VirtualDevice, key: Key) -> std::io::Result<()> {
    let press = InputEvent::new(EventType::KEY, key.code(), 1);
    let release = InputEvent::new(EventType::KEY, key.code(), 0);
    uinput.emit(&[press])?;
    uinput.emit(&[release])
}
