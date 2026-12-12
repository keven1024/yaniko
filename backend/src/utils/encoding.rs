use brotli::CompressorWriter;
use brotli::Decompressor;
use flate2::Compression;
use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::GzEncoder;
use flate2::write::ZlibEncoder;
use std::error::Error;
use std::io::Read;
use std::io::{Cursor, Write};

use crate::config::get_config;

pub fn get_compress_byte(encoding: &str, raw: Vec<u8>) -> Result<Vec<u8>, Box<dyn Error>> {
    let compressed = match encoding {
        "zstd" => zstd::stream::encode_all(Cursor::new(raw), 0)?,
        "deflate" => {
            let mut e = ZlibEncoder::new(Vec::new(), Compression::default());
            e.write_all(&raw)?;
            e.finish()?
        }
        "gzip" => {
            let mut e = GzEncoder::new(Vec::new(), Compression::default());
            e.write_all(&raw)?;
            e.finish()?
        }
        "br" => {
            let mut e = CompressorWriter::new(Vec::new(), 4096, 5, 22);
            e.write_all(&raw)?;
            e.into_inner()
        }
        _ => raw,
    };
    Ok(compressed)
}

pub fn get_decompress_byte(encoding: &str, compressed: Vec<u8>) -> Result<Vec<u8>, Box<dyn Error>> {
    let limit = get_config().max_body_size;
    match encoding {
        "zstd" => read_limited(
            zstd::stream::read::Decoder::new(Cursor::new(compressed))?,
            limit,
        ),
        "deflate" => read_limited(ZlibDecoder::new(Cursor::new(compressed)), limit),
        "gzip" => read_limited(GzDecoder::new(Cursor::new(compressed)), limit),
        "br" => read_limited(Decompressor::new(Cursor::new(compressed), 4096), limit),
        "identity" => Ok(compressed),
        _ => Err(format!("Unsupported encoding: {encoding}").into()),
    }
}

fn read_limited(reader: impl Read, limit: usize) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut decoded = Vec::new();
    reader
        .take(u64::try_from(limit)?.saturating_add(1))
        .read_to_end(&mut decoded)?;
    if decoded.len() > limit {
        return Err("Decompressed body exceeds the maximum allowed size".into());
    }
    Ok(decoded)
}

pub fn get_compress_json(
    encoding: &str,
    data: serde_json::Value,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let raw: Vec<u8> = serde_json::to_vec(&data)?;
    get_compress_byte(encoding, raw)
}

pub fn get_compress_str(encoding: &str, data: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let raw: Vec<u8> = data.as_bytes().to_vec();
    get_compress_byte(encoding, raw)
}
