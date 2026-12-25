//! Worked solutions for exercises/u18-systems-embedded.

use std::mem::{offset_of, size_of};

#[repr(C)]
struct PacketHeader {
    kind: u8,
    len: u16,
    flags: u32,
}

pub fn header_layout() -> (usize, usize, usize, usize) {
    (
        size_of::<PacketHeader>(),
        offset_of!(PacketHeader, kind),
        offset_of!(PacketHeader, len),
        offset_of!(PacketHeader, flags),
    )
}

pub fn collect_frame(bytes: &[u8]) -> Result<Vec<u8>, u8> {
    const CAP: usize = 64;
    let mut buf: Vec<u8> = Vec::with_capacity(CAP);
    for &b in bytes {
        if buf.len() == CAP {
            return Err(b); // rejected element handed back (18.6 shape)
        }
        buf.push(b);
    }
    Ok(buf)
}
