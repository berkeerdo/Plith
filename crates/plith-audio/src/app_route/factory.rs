//! The undocumented `IAudioPolicyConfigFactory`, the only way to route one app to another
//! output (Windows Settings > Sound > Volume mixer uses it). Declared by hand, with no
//! contract: every use is fail closed (see the parent module).

// The `interface` expansion transmutes pointer references; that code is not ours.
#![allow(clippy::transmute_ptr_to_ptr)]

use core::ffi::c_void;

use plith_core::app_route::{factory_iid_is_21h2, unwrap_render_id, wrap_render_id};
use windows::Win32::Media::Audio::{EDataFlow, ERole, eConsole, eMultimedia, eRender};
use windows::Win32::System::WinRT::RoGetActivationFactory;
use windows::core::{HRESULT, HSTRING};
use windows_core::{IUnknown, IUnknown_Vtbl, interface};

use super::RouteError;

/// The runtime class that holds the factory.
const CLASS: &str = "Windows.Media.Internal.AudioPolicyConfig";

/// `IAudioPolicyConfigFactory` of build 21390 and later (the Windows 11 variant). It is an
/// `IInspectable`; the macro has no such base, so its three methods are declared as the first
/// three slots after `IUnknown`. Vtable after
/// `IInspectable`: NINETEEN slots we never call (volume groups, ringer, chat application),
/// then `SetPersistedDefaultAudioEndpoint`, `GetPersistedDefaultAudioEndpoint` and
/// `ClearAllPersistedApplicationDefaultEndpoints`. The count comes from `EarTrumpet`'s source and
/// is proven on this machine by the probe example, as the miscount of `IPolicyConfig` was.
///
/// The device id travels as a raw `HSTRING` handle (`*mut c_void`): an `HSTRING` passed by value
/// would be moved into the call and leak, and a reference is one indirection too many.
#[interface("ab3d4648-e242-459f-b02f-541c70306324")]
unsafe trait IAudioPolicyConfigFactory: IUnknown {
    fn inspectable_1(&self) -> HRESULT;
    fn inspectable_2(&self) -> HRESULT;
    fn inspectable_3(&self) -> HRESULT;
    fn reserved_01(&self) -> HRESULT;
    fn reserved_02(&self) -> HRESULT;
    fn reserved_03(&self) -> HRESULT;
    fn reserved_04(&self) -> HRESULT;
    fn reserved_05(&self) -> HRESULT;
    fn reserved_06(&self) -> HRESULT;
    fn reserved_07(&self) -> HRESULT;
    fn reserved_08(&self) -> HRESULT;
    fn reserved_09(&self) -> HRESULT;
    fn reserved_10(&self) -> HRESULT;
    fn reserved_11(&self) -> HRESULT;
    fn reserved_12(&self) -> HRESULT;
    fn reserved_13(&self) -> HRESULT;
    fn reserved_14(&self) -> HRESULT;
    fn reserved_15(&self) -> HRESULT;
    fn reserved_16(&self) -> HRESULT;
    fn reserved_17(&self) -> HRESULT;
    fn reserved_18(&self) -> HRESULT;
    fn reserved_19(&self) -> HRESULT;
    fn set_persisted(
        &self,
        process_id: u32,
        flow: EDataFlow,
        role: ERole,
        device_id: *mut c_void,
    ) -> HRESULT;
    fn get_persisted(
        &self,
        process_id: u32,
        flow: EDataFlow,
        role: ERole,
        device_id: *mut *mut c_void,
    ) -> HRESULT;
    fn clear_all(&self) -> HRESULT;
}

/// The activated factory. `ClearAll` is never called: it is a global reset.
pub struct PolicyFactory {
    inner: IAudioPolicyConfigFactory,
}

impl PolicyFactory {
    /// Activates the factory of Windows build `build`. Fails on builds before the 21H2
    /// variant (their interface id is not declared) and when Windows refuses the class.
    ///
    /// # Errors
    /// [`RouteError`] with the HRESULT of the refusal.
    pub fn activate(build: u32) -> Result<Self, RouteError> {
        if !factory_iid_is_21h2(build) {
            return Err(RouteError::new("build older than 21390", 0));
        }
        // SAFETY: activation of a runtime class by name; the interface id is the declared one.
        let inner: IAudioPolicyConfigFactory =
            unsafe { RoGetActivationFactory(&HSTRING::from(CLASS)) }
                .map_err(|e| RouteError::new("RoGetActivationFactory", e.code().0))?;
        Ok(Self { inner })
    }

    /// The render endpoint id `pid` is routed to, `None` when it follows the default. An
    /// answer that is not a clean render id (or a call that is not `S_OK`) is an error.
    ///
    /// # Errors
    /// [`RouteError`] when the call fails or returns text that is not a wrapped render id.
    pub fn get(&self, pid: u32) -> Result<Option<String>, RouteError> {
        let mut raw: *mut c_void = core::ptr::null_mut();
        // SAFETY: `raw` is a valid out slot; the callee stores an owned HSTRING handle in it.
        let code = unsafe {
            self.inner
                .get_persisted(pid, eRender, eMultimedia, &raw mut raw)
        };
        // SAFETY: an HSTRING is exactly one pointer; this takes ownership of the returned one.
        let text: HSTRING = unsafe { core::mem::transmute::<*mut c_void, HSTRING>(raw) };
        if code.0 != 0 {
            return Err(RouteError::new("GetPersistedDefaultAudioEndpoint", code.0));
        }
        if text.is_empty() {
            return Ok(None);
        }
        let wrapped = text.to_string_lossy();
        unwrap_render_id(&wrapped)
            .map(|id| Some(id.to_owned()))
            .ok_or_else(|| RouteError::new("unparsable route id", 0))
    }

    /// Routes `pid` to the render endpoint `endpoint_id`, or back to the default for `None`.
    /// Writes eMultimedia and eConsole, never eCommunications. The caller reads back with
    /// [`get`](Self::get).
    ///
    /// # Errors
    /// [`RouteError`] for the first role whose write failed.
    pub fn set(&self, pid: u32, endpoint_id: Option<&str>) -> Result<(), RouteError> {
        let id = endpoint_id
            .map(wrap_render_id)
            .map(HSTRING::from)
            .unwrap_or_default();
        // SAFETY: the handle borrowed from `id` stays alive for both calls; the callee copies it.
        let raw: *mut c_void = unsafe { core::mem::transmute_copy(&id) };
        let mut first = None;
        for role in route_roles() {
            // SAFETY: `raw` is a valid HSTRING handle or null (clear); the factory is live.
            let code = unsafe { self.inner.set_persisted(pid, eRender, role, raw) };
            if code.0 != 0 && first.is_none() {
                first = Some(RouteError::new("SetPersistedDefaultAudioEndpoint", code.0));
            }
        }
        first.map_or(Ok(()), Err)
    }
}

/// The roles a route is written for: Multimedia, then Console. Communications is left alone.
fn route_roles() -> [ERole; 2] {
    [eMultimedia, eConsole]
}
