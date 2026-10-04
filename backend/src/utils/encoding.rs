use brotli::CompressorWriter;
use flate2::write::GzEncoder;
use flate2::write::ZlibEncoder;
use flate2::Compression;
use std::io::{Cursor, Write};

pub fn get_compress_byte(encoding: &str, raw: Vec<u8>) -> Result<Vec<u8>, String> {
    let compressed = match encoding {
        "zstd" => zstd::stream::encode_all(Cursor::new(raw), 0).map_err(|e| e.to_string())?,
        "deflate" => {
            let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
            e.write_all(&raw).map_err(|e| e.to_string())?;
            e.finish().map_err(|e| e.to_string())?
        }
        "gzip" => {
            let mut e = GzEncoder::new(Vec::new(), Compression::default());
            e.write_all(&raw).map_err(|e| e.to_string())?;
            e.finish().map_err(|e| e.to_string())?
        }
        "br" => {
            let mut e = CompressorWriter::new(Vec::new(), 4096, 5, 22);
            e.write_all(&raw).map_err(|e| e.to_string())?;
            e.into_inner()
        }
        _ => raw,
    };
    Ok(compressed)
}

pub fn get_compress_json(encoding: &str, data: serde_json::Value) -> Result<Vec<u8>, String> {
    let raw: Vec<u8> = serde_json::to_vec(&data).map_err(|e| e.to_string())?;
    get_compress_byte(encoding, raw)
}

pub fn get_compress_str(encoding: &str, data: &str) -> Result<Vec<u8>, String> {
    let raw: Vec<u8> = data.as_bytes().to_vec();
    get_compress_byte(encoding, raw)
}
