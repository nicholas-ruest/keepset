//! Interchange envelope. Checked wire layout and bounded Brotli before canonical replay.
use keepset_contract::VERSION;
use keepset_snapshot::{MAX_STATE, Snapshot, decode, encode};
use std::io::{Read, Write};
use zerocopy::{
    FromBytes, Immutable, IntoBytes, KnownLayout, Unaligned, byteorder::little_endian::U32,
};

const MAGIC: [u8; 4] = *b"KSTP";
pub const MAX_PACK: usize = MAX_STATE + 1024;

#[derive(FromBytes, IntoBytes, KnownLayout, Immutable, Unaligned)]
#[repr(C)]
struct Header {
    magic: [u8; 4],
    version: u8,
    codec: u8,
    reserved: [u8; 2],
    expanded_bytes: U32,
    payload_bytes: U32,
}

pub fn pack(snapshot: &Snapshot) -> Result<Vec<u8>, String> {
    let state = encode(snapshot)?;
    let mut compressed = Vec::new();
    {
        let mut writer = brotli::CompressorWriter::new(&mut compressed, 4096, 4, 18);
        writer
            .write_all(state.as_bytes())
            .map_err(|e| e.to_string())?;
    }
    if compressed.len() > MAX_PACK - size_of::<Header>() {
        return Err("Replay pack exceeds the file budget.".into());
    }
    let header = Header {
        magic: MAGIC,
        version: VERSION,
        codec: 1,
        reserved: [0; 2],
        expanded_bytes: U32::new(state.len() as u32),
        payload_bytes: U32::new(compressed.len() as u32),
    };
    let mut file = Vec::with_capacity(size_of::<Header>() + compressed.len());
    file.extend_from_slice(header.as_bytes());
    file.extend(compressed);
    Ok(file)
}

pub fn unpack(file: &[u8]) -> Result<Snapshot, String> {
    if file.len() > MAX_PACK {
        return Err("Replay pack exceeds the file budget.".into());
    }
    let (header, payload) =
        Header::ref_from_prefix(file).map_err(|_| "Replay pack header is incomplete.")?;
    let expanded = header.expanded_bytes.get() as usize;
    if header.magic != MAGIC
        || header.version != VERSION
        || header.codec != 1
        || header.reserved != [0; 2]
        || expanded == 0
        || expanded > MAX_STATE
        || header.payload_bytes.get() as usize != payload.len()
    {
        return Err("Replay pack header is invalid or unsupported.".into());
    }
    let mut json = String::new();
    brotli::Decompressor::new(payload, 4096)
        .take(expanded as u64 + 1)
        .read_to_string(&mut json)
        .map_err(|e| format!("Brotli replay payload: {e}"))?;
    if json.len() != expanded {
        return Err("Replay payload does not match its declared size.".into());
    }
    decode(&json)
}

#[cfg(test)]
mod tests {
    use super::*;
    use keepset_contract::{Origin, Recipe, Trace};
    #[test]
    fn brotli_round_trip_and_expansion_rejection() {
        let trace = Trace {
            version: 1,
            id: "test".into(),
            title: "test".into(),
            origin: Origin::Synthetic,
            events: vec![],
        };
        let state = keepset_snapshot::seal(
            trace,
            Recipe {
                slots: 5,
                diversity: 40,
            },
        )
        .unwrap();
        let bytes = pack(&state).unwrap();
        assert_eq!(unpack(&bytes).unwrap(), state);
        assert!(unpack(&bytes[..3]).is_err());
        let mut wrong_bound = bytes.clone();
        wrong_bound[8..12].copy_from_slice(&1u32.to_le_bytes());
        assert!(unpack(&wrong_bound).unwrap_err().contains("declared size"));
        let mut wrong_length = bytes;
        wrong_length.push(0);
        assert!(unpack(&wrong_length).unwrap_err().contains("header"));
    }
}
