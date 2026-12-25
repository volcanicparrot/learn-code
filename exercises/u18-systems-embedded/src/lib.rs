//! Unit 18 exercise stubs — layout + fixed-capacity core (18.6, 18.11).
//! Hardware targets stay in the lessons; this is the host-runnable core.
//! Run: cargo test --manifest-path exercises/u18-systems-embedded/Cargo.toml

/// 18.11: sizes/offsets must match the compiled probes:
/// PacketHeader (repr C): size 8, offsets kind=0 len=2 flags=4.
pub fn header_layout() -> (usize, usize, usize, usize) {
    todo!("18.11 repr(C) layout")
}

/// 18.6 shape: fixed-capacity collect — 65 bytes into cap 64 returns
/// Err(7) (the rejected element's value), never panics.
pub fn collect_frame(bytes: &[u8]) -> Result<Vec<u8>, u8> {
    todo!("18.6 fixed-capacity collect")
}
