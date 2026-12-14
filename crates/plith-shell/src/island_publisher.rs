//! Publishes the island state to a named per-user file mapping and signals an auto-reset event
//! after every write (spec decisions 9 to 12). Readers poll the mapping with the seqlock in
//! `plith_core::island_state` and must not wait on the event unless they are the one consumer.
//!
//! Threading: write only from the UI thread. The type is single-writer by design and is not
//! `Send`.

use std::fmt;
use std::marker::PhantomData;
use std::sync::atomic::AtomicU32;

use plith_core::island_state::{self, BYTES, IslandState, WORDS};
use plith_ipc::security::{current_user_sid, pipe_sddl};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_ACCESS_DENIED, ERROR_ALREADY_EXISTS, FALSE, GetLastError, HANDLE, HLOCAL,
    INVALID_HANDLE_VALUE, LocalFree,
};
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, ConvertStringSidToSidW, GetSecurityInfo,
    SDDL_REVISION_1, SE_KERNEL_OBJECT, SetSecurityInfo,
};
use windows::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, EqualSid, GetSecurityDescriptorDacl, GetSecurityDescriptorSacl,
    LABEL_SECURITY_INFORMATION, OWNER_SECURITY_INFORMATION, PROTECTED_DACL_SECURITY_INFORMATION,
    PSECURITY_DESCRIPTOR, PSID, SECURITY_ATTRIBUTES,
};
use windows::Win32::System::Memory::{
    CreateFileMappingW, FILE_MAP_ALL_ACCESS, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile,
    PAGE_READWRITE, UnmapViewOfFile,
};
use windows::Win32::System::Threading::{CreateEventW, SetEvent};
use windows::core::{BOOL, PCWSTR};

#[cfg(test)]
mod tests;

/// Why the publisher could not be created.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PublishError {
    /// The name is already held by another user, or by an object we may not open.
    Squatted,
    /// Any other operating system failure, with the call that failed.
    Os(String),
}

impl fmt::Display for PublishError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Squatted => f.write_str("the island mapping name is held by another owner"),
            Self::Os(text) => f.write_str(text),
        }
    }
}

impl std::error::Error for PublishError {}

fn os(call: &str, e: impl fmt::Display) -> PublishError {
    PublishError::Os(format!("{call}: {e}"))
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// `BYTES` as the low size word; a build error if it ever outgrows 32 bits.
const MAPPING_SIZE: u32 = {
    assert!(BYTES <= u32::MAX as usize);
    #[allow(clippy::cast_possible_truncation)]
    {
        BYTES as u32
    }
};

/// The `SECURITY_ATTRIBUTES` for our objects: the current user only. Frees the descriptor on drop.
struct Attributes {
    descriptor: PSECURITY_DESCRIPTOR,
    attributes: SECURITY_ATTRIBUTES,
}

impl Attributes {
    fn for_user(sid: &str) -> Result<Self, PublishError> {
        // An explicit owner keeps the user the owner of the objects even when this process
        // runs elevated (the default owner would then be Administrators), so a medium run adopts.
        let sddl = wide(&format!("O:{sid}{}", pipe_sddl(sid)));
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: `sddl` is NUL-terminated and `descriptor` is a valid out pointer.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                PCWSTR(sddl.as_ptr()),
                SDDL_REVISION_1,
                &raw mut descriptor,
                None,
            )
        }
        .map_err(|e| os("security descriptor", e))?;
        let attributes = SECURITY_ATTRIBUTES {
            nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
            lpSecurityDescriptor: descriptor.0,
            bInheritHandle: FALSE,
        };
        Ok(Self {
            descriptor,
            attributes,
        })
    }
}

impl Attributes {
    /// Re-applies the DACL and the integrity label to an adopted object, so a same-user creator
    /// of lower integrity cannot keep its own descriptor. Any failure counts as squatted.
    fn reapply(&self, handle: HANDLE) -> Result<(), PublishError> {
        let (mut present, mut defaulted) = (BOOL(0), BOOL(0));
        let mut dacl = std::ptr::null_mut::<ACL>();
        let mut sacl = std::ptr::null_mut::<ACL>();
        // SAFETY: the descriptor is valid until `self` drops; the out pointers are valid and
        // the ACL pointers point into the descriptor.
        let found = unsafe {
            GetSecurityDescriptorDacl(
                self.descriptor,
                &raw mut present,
                &raw mut dacl,
                &raw mut defaulted,
            )
            .and_then(|()| {
                GetSecurityDescriptorSacl(
                    self.descriptor,
                    &raw mut present,
                    &raw mut sacl,
                    &raw mut defaulted,
                )
            })
        };
        if found.is_err() || dacl.is_null() || sacl.is_null() {
            return Err(PublishError::Squatted);
        }
        let info = DACL_SECURITY_INFORMATION
            | PROTECTED_DACL_SECURITY_INFORMATION
            | LABEL_SECURITY_INFORMATION;
        // SAFETY: `handle` is a valid kernel object handle; both ACLs live in the descriptor.
        let status = unsafe {
            SetSecurityInfo(
                handle,
                SE_KERNEL_OBJECT,
                info,
                None,
                None,
                Some(dacl),
                Some(sacl),
            )
        };
        if status.is_err() {
            return Err(PublishError::Squatted);
        }
        Ok(())
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: the descriptor was allocated by the conversion call and is freed once.
        unsafe {
            let _ = LocalFree(Some(HLOCAL(self.descriptor.0)));
        }
    }
}

/// Closes a kernel handle on drop, so every early return releases it.
struct Owned(HANDLE);

impl Owned {
    fn into_raw(self) -> HANDLE {
        let h = self.0;
        std::mem::forget(self);
        h
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        // SAFETY: the handle is valid and owned by this guard.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

/// Whether the kernel object behind `handle` is owned by the user with the string SID `sid`.
pub(crate) fn owned_by(handle: HANDLE, sid: &str) -> Result<bool, PublishError> {
    let wide_sid = wide(sid);
    let mut ours = PSID::default();
    // SAFETY: `wide_sid` is NUL-terminated; `ours` is a valid out pointer, freed below.
    unsafe { ConvertStringSidToSidW(PCWSTR(wide_sid.as_ptr()), &raw mut ours) }
        .map_err(|e| os("ConvertStringSidToSidW", e))?;
    let mut owner = PSID::default();
    let mut descriptor = PSECURITY_DESCRIPTOR::default();
    // SAFETY: `handle` is a valid mapping handle; the out pointers are valid. The owner SID
    // points into `descriptor`, which is freed after the comparison.
    let status = unsafe {
        GetSecurityInfo(
            handle,
            SE_KERNEL_OBJECT,
            OWNER_SECURITY_INFORMATION,
            Some(&raw mut owner),
            None,
            None,
            None,
            Some(&raw mut descriptor),
        )
    };
    let result = if status == ERROR_ACCESS_DENIED {
        Ok(false)
    } else if status.is_err() {
        Err(os("GetSecurityInfo", windows::core::Error::from(status)))
    } else {
        // SAFETY: both SIDs are valid for the duration of the call.
        Ok(unsafe { EqualSid(owner, ours) }.is_ok())
    };
    // SAFETY: both blocks were allocated by the calls above and are freed once.
    unsafe {
        let _ = LocalFree(Some(HLOCAL(ours.0)));
        let _ = LocalFree(Some(HLOCAL(descriptor.0)));
    }
    result
}

/// Owns the shared mapping, its view and the change event.
pub struct IslandPublisher {
    mapping: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
    event: HANDLE,
    /// Keeps the type off other threads: the writer is the UI thread only.
    _not_send: PhantomData<*const ()>,
}

impl IslandPublisher {
    /// Creates (or adopts) the current user's mapping and event.
    ///
    /// # Errors
    /// [`PublishError::Squatted`] when another owner holds the names, [`PublishError::Os`]
    /// otherwise.
    pub fn create() -> Result<Self, PublishError> {
        let sid = current_user_sid().map_err(PublishError::Os)?;
        Self::create_with_sid(
            &sid,
            &island_state::mapping_name(&sid),
            &island_state::event_name(&sid),
        )
    }

    /// Creates (or adopts) a mapping and an auto-reset event under explicit names.
    ///
    /// # Errors
    /// See [`IslandPublisher::create`].
    pub fn create_named(mapping: &str, event: &str) -> Result<Self, PublishError> {
        let sid = current_user_sid().map_err(PublishError::Os)?;
        Self::create_with_sid(&sid, mapping, event)
    }

    fn create_with_sid(sid: &str, mapping: &str, event: &str) -> Result<Self, PublishError> {
        let sa = Attributes::for_user(sid)?;
        let mapping = create_mapping(&sa, mapping, sid)?;
        // SAFETY: the mapping handle is valid and `BYTES` is what the mapping was sized for.
        let view = unsafe { MapViewOfFile(mapping.0, FILE_MAP_ALL_ACCESS, 0, 0, BYTES) };
        if view.Value.is_null() {
            return Err(os("MapViewOfFile", windows::core::Error::from_thread()));
        }
        let event = match create_event(&sa, event, sid) {
            Ok(e) => e,
            Err(e) => {
                // SAFETY: the view was mapped above and is released once.
                unsafe {
                    let _ = UnmapViewOfFile(view);
                }
                return Err(e);
            }
        };
        Ok(Self {
            mapping: mapping.into_raw(),
            view,
            event: event.into_raw(),
            _not_send: PhantomData,
        })
    }

    /// Publishes `s` under the seqlock, then signals the change event.
    pub fn write(&self, s: &IslandState) {
        island_state::publish(self.words(), s);
        // SAFETY: the event handle is valid for the life of `self`.
        // A failed signal only delays a reader that waits; readers poll, so it is ignored.
        unsafe {
            let _ = SetEvent(self.event);
        }
    }

    #[cfg(test)]
    pub(crate) fn mapping_handle(&self) -> HANDLE {
        self.mapping
    }

    pub(crate) fn words(&self) -> &[AtomicU32; WORDS] {
        // SAFETY: the view is page aligned (so aligned for `AtomicU32`), at least `BYTES`
        // (= `WORDS * 4`) long, mapped read-write, and lives until `drop`. Concurrent access
        // from other processes goes through the same atomics.
        unsafe { &*self.view.Value.cast::<[AtomicU32; WORDS]>() }
    }
}

fn create_mapping(sa: &Attributes, name: &str, sid: &str) -> Result<Owned, PublishError> {
    let wide_name = wide(name);
    // SAFETY: the name and attributes outlive the call.
    let handle = unsafe {
        CreateFileMappingW(
            INVALID_HANDLE_VALUE,
            Some(&raw const sa.attributes),
            PAGE_READWRITE,
            0,
            MAPPING_SIZE,
            PCWSTR(wide_name.as_ptr()),
        )
    };
    // SAFETY: read the error before any other call can overwrite it.
    let error = unsafe { GetLastError() };
    let handle = match handle {
        Ok(h) => Owned(h),
        Err(_) if error == ERROR_ACCESS_DENIED => return Err(PublishError::Squatted),
        Err(e) => return Err(os("CreateFileMappingW", e)),
    };
    adopt_checks(sa, &handle, error, sid)?;
    Ok(handle)
}

/// For an adopted object: the owner must be the user, then the descriptor is applied again.
fn adopt_checks(
    sa: &Attributes,
    handle: &Owned,
    error: windows::Win32::Foundation::WIN32_ERROR,
    sid: &str,
) -> Result<(), PublishError> {
    if error != ERROR_ALREADY_EXISTS {
        return Ok(());
    }
    if !owned_by(handle.0, sid)? {
        return Err(PublishError::Squatted);
    }
    sa.reapply(handle.0)
}

fn create_event(sa: &Attributes, name: &str, sid: &str) -> Result<Owned, PublishError> {
    let wide_name = wide(name);
    // SAFETY: the name and attributes outlive the call.
    let handle = unsafe {
        CreateEventW(
            Some(&raw const sa.attributes),
            false,
            false,
            PCWSTR(wide_name.as_ptr()),
        )
    };
    // SAFETY: read the error before any other call can overwrite it.
    let error = unsafe { GetLastError() };
    let handle = match handle {
        Ok(h) => Owned(h),
        Err(_) if error == ERROR_ACCESS_DENIED => return Err(PublishError::Squatted),
        Err(e) => return Err(os("CreateEventW", e)),
    };
    adopt_checks(sa, &handle, error, sid)?;
    Ok(handle)
}

impl Drop for IslandPublisher {
    fn drop(&mut self) {
        // SAFETY: the view and both handles were created in `create_named` and are released
        // once, view first.
        unsafe {
            let _ = UnmapViewOfFile(self.view);
            let _ = CloseHandle(self.mapping);
            let _ = CloseHandle(self.event);
        }
    }
}
