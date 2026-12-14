//! The 28-word wire format and its seqlock. One writer publishes, any number of readers copy
//! the words and retry while a write is in flight.
//!
//! Offsets (ADR 0037), one `u32` word each, little endian; a `u64` is a low word then a high word:
//!
//! | word | field |
//! |---|---|
//! | 0 | `layout` (1) |
//! | 1 | `seq` (seqlock, odd while a write is in flight) |
//! | 2 | `pid` |
//! | 3 | `phase` (byte 0), `situation` (byte 1), bytes 2 and 3 zero |
//! | 4, 5 | `create_time` (low, high) |
//! | 6, 7 | `hwnd` (low, high) |
//! | 8, 9 | `monitor` (low, high) |
//! | 10 to 13 | `monitor_rect` (left, top, right, bottom, `i32`) |
//! | 14 to 17 | `rest_rect` (left, top, right, bottom, `i32`) |
//! | 18 to 25 | `theme_id` (32 UTF-8 bytes, zero padded) |
//! | 26 | `accent_wanted` (R, G, B, 0) |
//! | 27 | `flow_collapsed` (R, G, B, 0) |

use std::sync::atomic::{AtomicU32, Ordering, fence};

use super::{IslandState, LAYOUT, Phase, SituationCode, WORDS};
use crate::theme::colour::Rgb;

/// The index of the sequence word.
pub const SEQ: usize = 1;
const TRIES: usize = 64;

fn lo(v: u64) -> u32 {
    (v & 0xFFFF_FFFF) as u32
}

fn hi(v: u64) -> u32 {
    (v >> 32) as u32
}

fn join(low: u32, high: u32) -> u64 {
    u64::from(low) | (u64::from(high) << 32)
}

fn rgb_word(c: Rgb) -> u32 {
    let [r, g, b] = c.0;
    u32::from(r) | (u32::from(g) << 8) | (u32::from(b) << 16)
}

#[allow(clippy::cast_possible_truncation)]
fn word_rgb(w: u32) -> Rgb {
    Rgb([w as u8, (w >> 8) as u8, (w >> 16) as u8])
}

/// The words of a state; word 1 (`seq`) is left 0.
#[must_use]
pub fn encode(s: &IslandState) -> [u32; WORDS] {
    let mut w = [0u32; WORDS];
    w[0] = LAYOUT;
    w[2] = s.pid;
    w[3] = u32::from(s.phase as u8) | (u32::from(s.situation as u8) << 8);
    w[4] = lo(s.create_time);
    w[5] = hi(s.create_time);
    w[6] = lo(s.hwnd);
    w[7] = hi(s.hwnd);
    w[8] = lo(s.monitor);
    w[9] = hi(s.monitor);
    for i in 0..4 {
        w[10 + i] = s.monitor_rect[i].cast_unsigned();
        w[14 + i] = s.rest_rect[i].cast_unsigned();
    }
    for i in 0..8 {
        let b = &s.theme_id[i * 4..i * 4 + 4];
        w[18 + i] = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    }
    w[26] = rgb_word(s.accent_wanted);
    w[27] = rgb_word(s.flow_collapsed);
    w
}

/// The state of a block of words; `None` unless word 0 is the layout this build reads.
#[must_use]
pub fn decode(w: &[u32; WORDS]) -> Option<IslandState> {
    if w[0] != LAYOUT {
        return None;
    }
    let mut s = IslandState {
        pid: w[2],
        phase: Phase::from_byte((w[3] & 0xFF) as u8),
        situation: SituationCode::from_byte(((w[3] >> 8) & 0xFF) as u8),
        create_time: join(w[4], w[5]),
        hwnd: join(w[6], w[7]),
        monitor: join(w[8], w[9]),
        accent_wanted: word_rgb(w[26]),
        flow_collapsed: word_rgb(w[27]),
        ..IslandState::default()
    };
    for i in 0..4 {
        s.monitor_rect[i] = w[10 + i].cast_signed();
        s.rest_rect[i] = w[14 + i].cast_signed();
    }
    for i in 0..8 {
        s.theme_id[i * 4..i * 4 + 4].copy_from_slice(&w[18 + i].to_le_bytes());
    }
    Some(s)
}

/// Writes `s` under the seqlock: `seq` is odd while the words change. One writer only.
pub fn publish(words: &[AtomicU32; WORDS], s: &IslandState) {
    let new = encode(s);
    let mut seq = words[SEQ].load(Ordering::Relaxed);
    if seq % 2 == 1 {
        seq = seq.wrapping_add(1);
    }
    words[SEQ].store(seq.wrapping_add(1), Ordering::Relaxed);
    fence(Ordering::Release);
    for (i, v) in new.iter().enumerate() {
        if i != SEQ {
            words[i].store(*v, Ordering::Relaxed);
        }
    }
    words[SEQ].store(seq.wrapping_add(2), Ordering::Release);
}

/// The outcome of one `read`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Read {
    /// A consistent state.
    State(IslandState),
    /// A write kept the block busy for every try.
    Busy,
    /// The block holds another layout version (its number).
    OtherLayout(u32),
    /// Nothing has been published yet.
    Empty,
}

/// Reads a consistent copy of the block, retrying while a write is in flight.
#[must_use]
pub fn read(words: &[AtomicU32; WORDS]) -> Read {
    for _ in 0..TRIES {
        let s1 = words[SEQ].load(Ordering::Acquire);
        if s1 % 2 == 1 {
            continue;
        }
        let mut copy = [0u32; WORDS];
        for (c, w) in copy.iter_mut().zip(words.iter()) {
            *c = w.load(Ordering::Relaxed);
        }
        fence(Ordering::Acquire);
        if words[SEQ].load(Ordering::Relaxed) != s1 {
            continue;
        }
        return match copy[0] {
            0 => Read::Empty,
            LAYOUT => decode(&copy).map_or(Read::Empty, Read::State),
            other => Read::OtherLayout(other),
        };
    }
    Read::Busy
}
