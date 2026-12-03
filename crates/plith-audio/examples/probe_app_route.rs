//! Step 0 of R4b: does `IAudioPolicyConfigFactory` work on this Windows build?
//!
//! It opens its OWN silent render stream, then talks to the factory about its OWN process id
//! only: Get (expect empty), Set to an active endpoint, Get (must read back that id), Set none
//! (clear), Get (empty). It never touches another process, never calls the global reset, and a
//! drop guard clears its own route on every exit path, a panic included.
//!
//! Run: `cargo run --release -p plith-audio --example probe_app_route`. Exit code 0 when every
//! step passed, 1 otherwise. Any session, RDP is fine: it measures no motion.

#[cfg(windows)]
mod probe {
    use std::time::Duration;

    use plith_audio::app_route::{PolicyFactory, RenderSession, list_sessions, windows_build};
    use plith_audio::endpoints::{EndpointService, Status};
    use windows::Win32::Media::Audio::{
        AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, IAudioClient, IAudioRenderClient,
        IMMDeviceEnumerator, MMDeviceEnumerator, eConsole, eRender,
    };
    use windows::Win32::System::Com::{
        CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
    };

    /// A silent shared-mode render stream on the default endpoint, so this process has a session.
    struct SilentStream {
        client: IAudioClient,
        _render: IAudioRenderClient,
    }

    impl SilentStream {
        fn open() -> windows::core::Result<Self> {
            // SAFETY: plain activation and initialization of a shared render stream; the mix
            // format is owned by COM and only read; the one buffer is released as silence.
            unsafe {
                let en: IMMDeviceEnumerator =
                    CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
                let device = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
                let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
                let format = client.GetMixFormat()?;
                client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 10_000_000, 0, format, None)?;
                let render: IAudioRenderClient = client.GetService()?;
                let frames = client.GetBufferSize()?;
                render.GetBuffer(frames)?;
                render.ReleaseBuffer(frames, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
                client.Start()?;
                Ok(Self {
                    client,
                    _render: render,
                })
            }
        }
    }

    impl Drop for SilentStream {
        fn drop(&mut self) {
            // SAFETY: stops the stream this struct started.
            let _ = unsafe { self.client.Stop() };
        }
    }

    /// Clears this process's own route when dropped.
    struct ClearOnDrop<'a>(&'a PolicyFactory, u32);

    impl Drop for ClearOnDrop<'_> {
        fn drop(&mut self) {
            match self.0.set(self.1, None) {
                Ok(()) => println!("cleanup: own route cleared"),
                Err(e) => println!("cleanup: FAILED to clear own route: {e}"),
            }
        }
    }

    fn own_sessions(pid: u32) -> Vec<RenderSession> {
        list_sessions()
            .unwrap_or_default()
            .into_iter()
            .filter(|s| s.process.pid == pid)
            .collect()
    }

    fn show_sessions(label: &str, pid: u32) {
        let own = own_sessions(pid);
        if own.is_empty() {
            println!("{label}: own session not found");
        }
        for s in own {
            println!(
                "{label}: own session on {} (active={}, exe={:?}, aumid={:?})",
                s.endpoint_id,
                s.process.pid != 0 && s.active,
                s.process.exe_stem,
                s.process.aumid
            );
        }
    }

    fn verdict(name: &str, ok: bool, pass: &mut bool) {
        println!("{} {name}", if ok { "PASS" } else { "FAIL" });
        *pass &= ok;
    }

    pub fn run() -> bool {
        // SAFETY: joins the multithreaded apartment for the whole run.
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        let pid = std::process::id();
        let build = windows_build();
        println!("windows build: {build}");
        println!("own pid: {pid}");
        let mut pass = true;

        let factory = match PolicyFactory::activate(build) {
            Ok(f) => f,
            Err(e) => {
                println!("FAIL activation: {e}");
                return false;
            }
        };
        println!("PASS activation: IAudioPolicyConfigFactory (21H2 id) activated");

        let service = EndpointService::new();
        if matches!(service.start(), Status::Unavailable(_)) {
            println!("FAIL endpoints unavailable");
            return false;
        }
        let state = service.snapshot();
        println!("default endpoint: {:?}", state.default_id);
        for e in &state.active {
            println!("  active: {} | {}", e.friendly_name, e.id);
        }
        let target = state
            .active
            .iter()
            .find(|e| state.default_id.as_deref() != Some(e.id.as_str()))
            .or_else(|| state.active.first());
        let Some(target) = target else {
            println!("FAIL no active render endpoint");
            return false;
        };
        println!("target endpoint: {} | {}", target.friendly_name, target.id);
        if state.active.len() < 2 {
            println!("note: only one endpoint, the route is set to the default one itself");
        }

        let _stream = match SilentStream::open() {
            Ok(s) => s,
            Err(e) => {
                println!("FAIL silent stream: {e}");
                return false;
            }
        };
        std::thread::sleep(Duration::from_millis(500));
        show_sessions("before", pid);

        let _guard = ClearOnDrop(&factory, pid);
        let first = factory.get(pid);
        println!("get #1: {first:?}");
        verdict("get #1 is S_OK and empty", first == Ok(None), &mut pass);

        let set = factory.set(pid, Some(&target.id));
        println!("set -> target: {set:?}");
        verdict("set to the target succeeded", set.is_ok(), &mut pass);
        let second = factory.get(pid);
        println!("get #2: {second:?}");
        verdict(
            "get #2 reads back the target",
            second.as_ref().is_ok_and(|v| {
                v.as_deref()
                    .is_some_and(|got| got.eq_ignore_ascii_case(&target.id))
            }),
            &mut pass,
        );
        std::thread::sleep(Duration::from_millis(500));
        show_sessions("after set", pid);

        let clear = factory.set(pid, None);
        println!("set -> none: {clear:?}");
        verdict("clear succeeded", clear.is_ok(), &mut pass);
        let third = factory.get(pid);
        println!("get #3: {third:?}");
        verdict("get #3 is empty again", third == Ok(None), &mut pass);
        std::thread::sleep(Duration::from_millis(500));
        show_sessions("after clear", pid);
        println!("RESULT: {}", if pass { "PASS" } else { "FAIL" });
        pass
    }
}

#[cfg(windows)]
fn main() {
    if !probe::run() {
        std::process::exit(1);
    }
}

#[cfg(not(windows))]
fn main() {}
