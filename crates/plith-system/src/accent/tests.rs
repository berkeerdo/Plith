use super::*;

#[test]
fn a_windows_colour_keeps_its_channels_and_drops_alpha() {
    let c = Color {
        A: 7,
        R: 0x00,
        G: 0x78,
        B: 0xD4,
    };
    assert_eq!(Rgb::from(c), Rgb([0x00, 0x78, 0xD4]));
}

/// Reads the real value once: `cargo test -p plith-system -- --ignored --nocapture live`.
#[test]
#[ignore = "reads the live Windows accent"]
fn live_accent_reads_once() {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};
    // SAFETY: initialises COM for this test thread; a repeat call is harmless.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
    let watch = AccentWatch::start(|| {}).expect("start");
    let accent = watch.current().expect("an accent");
    println!(
        "windows accent: #{:02X}{:02X}{:02X}",
        accent.0[0], accent.0[1], accent.0[2]
    );
}
