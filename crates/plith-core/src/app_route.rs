//! Per-app output routing, the pure half: the persisted-endpoint id wrapper Windows uses, which
//! process belongs to a media source, and which outputs the picker offers. The Windows calls
//! live in `plith-audio`.

pub mod matching;
pub mod stations;

/// Before the `MMDevice` endpoint id in a persisted route.
const PREFIX: &str = r"\\?\SWD#MMDEVAPI#";
/// After the id of a render endpoint (the capture one ends in `2eef81be-...`).
const RENDER_SUFFIX: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";

/// First Windows build whose policy factory has the 21H2 interface id.
const BUILD_21H2: u32 = 21390;

/// Whether the factory of `build` is the 21H2 variant (else the downlevel one).
#[must_use]
pub fn factory_iid_is_21h2(build: u32) -> bool {
    build >= BUILD_21H2
}

/// The id a persisted route is written with for the render endpoint `endpoint_id`.
#[must_use]
pub fn wrap_render_id(endpoint_id: &str) -> String {
    format!("{PREFIX}{endpoint_id}{RENDER_SUFFIX}")
}

/// The endpoint id inside a persisted route id; `None` for an empty text, a capture id or text
/// that is not the fixed wrapper around a non-empty id.
#[must_use]
pub fn unwrap_render_id(wrapped: &str) -> Option<&str> {
    let head = wrapped.get(..PREFIX.len())?;
    let tail_start = wrapped.len().checked_sub(RENDER_SUFFIX.len())?;
    let tail = wrapped.get(tail_start..)?;
    if !head.eq_ignore_ascii_case(PREFIX) || !tail.eq_ignore_ascii_case(RENDER_SUFFIX) {
        return None;
    }
    let inner = wrapped.get(PREFIX.len()..tail_start)?;
    (!inner.is_empty()).then_some(inner)
}

/// The factory's self check from reads on processes that have a render session (a process
/// without one gets `E_INVALIDARG`, measured 2026-12-03): `None` while there was nothing to
/// read, else whether any read was answered. `answered` holds one entry per process read.
#[must_use]
pub fn session_check(answered: &[bool]) -> Option<bool> {
    (!answered.is_empty()).then(|| answered.iter().any(|a| *a))
}

#[cfg(test)]
mod tests;
