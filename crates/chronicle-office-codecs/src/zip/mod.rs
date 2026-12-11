//! Self-contained ZIP package reader and writer.

pub mod minizip;

pub use minizip::{ZipError, ZipPackage, crc32};
