//! mezip-core: first Rust modules ported from the meZip C++ code base.
//! Phase 1: format sniffing, archive listing, extraction, zip/zstd creation.
use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] io::Error),
    #[error("zip: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("unsupported format: {0}")]
    Unsupported(&'static str),
    #[error("unsafe path in archive: {0}")]
    UnsafePath(String),
}
pub type Result<T> = std::result::Result<T, Error>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format { Zip, Zstd, SevenZ, Gzip, Xz, Bzip2, Rar, Unknown }

/// Detect format from magic bytes (ported idea from 7-Zip's signature table).
pub fn sniff(head: &[u8]) -> Format {
    match head {
        [b'P', b'K', 3, 4, ..] | [b'P', b'K', 5, 6, ..] => Format::Zip,
        [0x28, 0xB5, 0x2F, 0xFD, ..] => Format::Zstd,
        [b'7', b'z', 0xBC, 0xAF, 0x27, 0x1C, ..] => Format::SevenZ,
        [0x1F, 0x8B, ..] => Format::Gzip,
        [0xFD, b'7', b'z', b'X', b'Z', 0, ..] => Format::Xz,
        [b'B', b'Z', b'h', ..] => Format::Bzip2,
        [b'R', b'a', b'r', b'!', ..] => Format::Rar,
        _ => Format::Unknown,
    }
}

pub fn detect(path: &Path) -> Result<Format> {
    let mut buf = [0u8; 8];
    let n = File::open(path)?.read(&mut buf)?;
    Ok(sniff(&buf[..n]))
}

#[derive(Debug, Clone)]
pub struct Entry { pub name: String, pub size: u64, pub packed: u64, pub is_dir: bool }

pub fn list(path: &Path) -> Result<Vec<Entry>> {
    match detect(path)? {
        Format::Zip => {
            let mut z = zip::ZipArchive::new(File::open(path)?)?;
            (0..z.len()).map(|i| {
                let f = z.by_index(i)?;
                Ok(Entry { name: f.name().to_string(), size: f.size(), packed: f.compressed_size(), is_dir: f.is_dir() })
            }).collect()
        }
        Format::Zstd => {
            let size = zstd::stream::decode_all(File::open(path)?)?.len() as u64;
            let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            Ok(vec![Entry { name, size, packed: std::fs::metadata(path)?.len(), is_dir: false }])
        }
        Format::SevenZ => Err(Error::Unsupported("7z (not ported yet; still handled by the C++ core)")),
        Format::Gzip => Err(Error::Unsupported("gzip")),
        Format::Xz => Err(Error::Unsupported("xz")),
        Format::Bzip2 => Err(Error::Unsupported("bzip2")),
        Format::Rar => Err(Error::Unsupported("rar")),
        Format::Unknown => Err(Error::Unsupported("unknown")),
    }
}

/// Reject zip-slip paths.
fn safe_join(base: &Path, name: &str) -> Result<PathBuf> {
    let p = Path::new(name);
    if p.is_absolute() || p.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::Prefix(_))) {
        return Err(Error::UnsafePath(name.to_string()));
    }
    Ok(base.join(p))
}

pub fn extract(path: &Path, dest: &Path) -> Result<usize> {
    std::fs::create_dir_all(dest)?;
    match detect(path)? {
        Format::Zip => {
            let mut z = zip::ZipArchive::new(File::open(path)?)?;
            let mut n = 0;
            for i in 0..z.len() {
                let mut f = z.by_index(i)?;
                let out = safe_join(dest, f.name())?;
                if f.is_dir() { std::fs::create_dir_all(&out)?; continue; }
                if let Some(p) = out.parent() { std::fs::create_dir_all(p)?; }
                io::copy(&mut f, &mut File::create(&out)?)?;
                n += 1;
            }
            Ok(n)
        }
        Format::Zstd => {
            let stem = path.file_stem().map(|s| s.to_os_string()).unwrap_or_else(|| "out".into());
            let mut d = zstd::stream::Decoder::new(File::open(path)?)?;
            io::copy(&mut d, &mut File::create(dest.join(stem))?)?;
            Ok(1)
        }
        _ => Err(Error::Unsupported("format not ported yet")),
    }
}

/// Create a .zip (deflate) or .zst (single file) archive.
pub fn create(out: &Path, inputs: &[PathBuf]) -> Result<usize> {
    let ext = out.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "zst" {
        if inputs.len() != 1 { return Err(Error::Unsupported(".zst holds exactly one file")); }
        zstd::stream::copy_encode(File::open(&inputs[0])?, File::create(out)?, 19)?;
        return Ok(1);
    }
    let mut w = zip::ZipWriter::new(File::create(out)?);
    let opts = zip::write::SimpleFileOptions::default();
    let mut n = 0;
    fn walk(w: &mut zip::ZipWriter<File>, opts: zip::write::SimpleFileOptions, root: &Path, p: &Path, n: &mut usize) -> Result<()> {
        let rel = p.strip_prefix(root.parent().unwrap_or(Path::new(""))).unwrap_or(p).to_string_lossy().replace('\\', "/");
        if p.is_dir() {
            w.add_directory(format!("{rel}/"), opts)?;
            for e in std::fs::read_dir(p)? { walk(w, opts, root, &e?.path(), n)?; }
        } else {
            w.start_file(rel, opts)?;
            io::copy(&mut File::open(p)?, w)?;
            *n += 1;
        }
        Ok(())
    }
    for i in inputs { walk(&mut w, opts, i, i, &mut n)?; }
    w.finish()?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sniff_works() {
        assert_eq!(sniff(b"PK\x03\x04"), Format::Zip);
        assert_eq!(sniff(&[0x28, 0xB5, 0x2F, 0xFD]), Format::Zstd);
        assert_eq!(sniff(b"7z\xBC\xAF\x27\x1C"), Format::SevenZ);
    }
    #[test]
    fn roundtrip_zip_and_zst() {
        let d = std::env::temp_dir().join(format!("mezip-rt-{}", std::process::id()));
        std::fs::create_dir_all(d.join("src/sub")).unwrap();
        std::fs::write(d.join("src/a.txt"), b"hello hello hello").unwrap();
        std::fs::write(d.join("src/sub/b.txt"), b"world").unwrap();
        create(&d.join("t.zip"), &[d.join("src")]).unwrap();
        assert!(list(&d.join("t.zip")).unwrap().iter().any(|e| e.name == "src/sub/b.txt"));
        extract(&d.join("t.zip"), &d.join("out")).unwrap();
        assert_eq!(std::fs::read(d.join("out/src/a.txt")).unwrap(), b"hello hello hello");
        create(&d.join("a.txt.zst"), &[d.join("src/a.txt")]).unwrap();
        extract(&d.join("a.txt.zst"), &d.join("out2")).unwrap();
        assert_eq!(std::fs::read(d.join("out2/a.txt")).unwrap(), b"hello hello hello");
        std::fs::remove_dir_all(d).ok();
    }
    #[test]
    fn zip_slip_rejected() {
        assert!(safe_join(Path::new("/x"), "../evil").is_err());
        assert!(safe_join(Path::new("/x"), "ok/file").is_ok());
    }
}
