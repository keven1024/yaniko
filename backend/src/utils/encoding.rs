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

pub(crate) enum Encoder {
    Gzip(GzEncoder<Vec<u8>>),
    Deflate(ZlibEncoder<Vec<u8>>),
    Brotli(Box<CompressorWriter<Vec<u8>>>),
    Zstd(zstd::stream::write::Encoder<'static, Vec<u8>>),
    Identity(Vec<u8>),
}

impl Encoder {
    pub fn new(encoding: &str) -> std::io::Result<Self> {
        Ok(match encoding {
            "gzip" => Self::Gzip(GzEncoder::new(Vec::new(), Compression::default())),
            "deflate" => Self::Deflate(ZlibEncoder::new(Vec::new(), Compression::default())),
            "br" => Self::Brotli(Box::new(CompressorWriter::new(Vec::new(), 4096, 5, 22))),
            "zstd" => Self::Zstd(zstd::stream::write::Encoder::new(Vec::new(), 0)?),
            _ => Self::Identity(Vec::new()),
        })
    }

    fn writer(&mut self) -> &mut dyn Write {
        match self {
            Self::Gzip(e) => e,
            Self::Deflate(e) => e,
            Self::Brotli(e) => e,
            Self::Zstd(e) => e,
            Self::Identity(bytes) => bytes,
        }
    }

    pub fn chunk(&mut self, value: &serde_json::Value) -> std::io::Result<Vec<u8>> {
        let writer = self.writer();
        serde_json::to_writer(&mut *writer, value)?;
        writer.flush()?;
        // 只取走已输出的字节，保留压缩器状态供下一块使用。
        Ok(std::mem::take(match self {
            Self::Gzip(e) => e.get_mut(),
            Self::Deflate(e) => e.get_mut(),
            Self::Brotli(e) => e.get_mut(),
            Self::Zstd(e) => e.get_mut(),
            Self::Identity(bytes) => bytes,
        }))
    }

    pub fn finish(self) -> std::io::Result<Vec<u8>> {
        match self {
            Self::Gzip(e) => e.finish(),
            Self::Deflate(e) => e.finish(),
            Self::Brotli(e) => Ok(e.into_inner()),
            Self::Zstd(e) => e.finish(),
            Self::Identity(bytes) => Ok(bytes),
        }
    }
}

pub fn get_compress_byte(encoding: &str, raw: Vec<u8>) -> Result<Vec<u8>, Box<dyn Error>> {
    let mut encoder = Encoder::new(encoding)?;
    if matches!(encoder, Encoder::Identity(_)) {
        return Ok(raw);
    }
    encoder.writer().write_all(&raw)?;
    Ok(encoder.finish()?)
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
    data: &serde_json::Value,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let raw: Vec<u8> = serde_json::to_vec(data)?;
    get_compress_byte(encoding, raw)
}

pub fn get_compress_str(encoding: &str, data: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let raw: Vec<u8> = data.as_bytes().to_vec();
    get_compress_byte(encoding, raw)
}
