//! The files an installer carries. They are packed behind the end of the program itself, so the
//! same program without them is the uninstaller.
//!
//! The layout is the program, a gzip stream of files, and a footer: the length of the stream and
//! [`MARK`]. A file in the stream is the length of its name, the name, its size and its bytes.

use std::fs::File;
use std::io::{BufReader, BufWriter, Read, Seek as _, SeekFrom, Write};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context as _, Result, bail};
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;

const MARK: &[u8; 8] = b"KASANA\x01\x00";
const FOOTER: u64 = 16;
/// No name in the stream comes near this, so a longer one means the file is damaged.
const LONGEST_NAME: u32 = 1024;

/// Where the packed files start in `file` and how long their stream is, when it has any.
fn find(file: &mut File) -> Result<Option<(u64, u64)>> {
    let size = file.metadata()?.len();
    if size < FOOTER {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(size - FOOTER))?;
    let mut footer = [0u8; FOOTER as usize];
    file.read_exact(&mut footer)?;
    let (length, mark) = footer.split_at(8);
    if mark != MARK {
        return Ok(None);
    }
    let length = u64::from_le_bytes(length.try_into()?);
    let start = (size - FOOTER)
        .checked_sub(length)
        .context("the installer is damaged")?;
    Ok(Some((start, length)))
}

/// Whether `program` carries files to install.
pub fn carried(program: &Path) -> bool {
    File::open(program)
        .map_err(anyhow::Error::from)
        .and_then(|mut file| find(&mut file))
        .is_ok_and(|found| found.is_some())
}

/// Writes `program` without the files it carries to `to`.
pub fn bare(program: &Path, to: &Path) -> Result<()> {
    let mut file = File::open(program)?;
    let end = match find(&mut file)? {
        Some((start, _)) => start,
        None => file.metadata()?.len(),
    };
    file.seek(SeekFrom::Start(0))?;
    std::io::copy(&mut file.take(end), &mut File::create(to)?)?;
    Ok(())
}

/// Writes an installer to `to`: `program` with every file of `files`, by its name, behind it.
pub fn pack(program: &Path, files: &[(String, PathBuf)], to: &Path) -> Result<()> {
    bare(program, to)?;
    let mut out = File::options().append(true).open(to)?;
    let start = out.metadata()?.len();
    let mut stream = GzEncoder::new(BufWriter::new(&mut out), Compression::best());
    stream.write_all(&(files.len() as u32).to_le_bytes())?;
    for (name, path) in files {
        let mut file = File::open(path).with_context(|| path.display().to_string())?;
        stream.write_all(&(name.len() as u32).to_le_bytes())?;
        stream.write_all(name.as_bytes())?;
        stream.write_all(&file.metadata()?.len().to_le_bytes())?;
        std::io::copy(&mut file, &mut stream)?;
    }
    stream.finish()?.flush()?;
    let length = out.metadata()?.len() - start;
    out.write_all(&length.to_le_bytes())?;
    out.write_all(MARK)?;
    Ok(())
}

/// A name that stays inside the folder it is joined to.
pub fn inside(name: &str) -> bool {
    !name.is_empty()
        && Path::new(name)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

/// Unpacks the files `program` carries. `place` names the file each one goes to, and `moved` hears
/// what share of the stream was read. Returns the names in the order they were packed.
pub fn unpack(
    program: &Path,
    mut place: impl FnMut(&str) -> PathBuf,
    mut moved: impl FnMut(f32),
) -> Result<Vec<String>> {
    let mut file = File::open(program)?;
    let (start, length) = find(&mut file)?.context("the installer carries no files")?;
    file.seek(SeekFrom::Start(start))?;
    let mut stream = GzDecoder::new(BufReader::new(file.take(length)));
    let mut names = Vec::new();
    let mut buffer = vec![0u8; 1 << 20];
    for _ in 0..number(&mut stream)? {
        let long = number(&mut stream)?;
        if long > LONGEST_NAME {
            bail!("the installer is damaged");
        }
        let mut name = vec![0u8; long as usize];
        stream.read_exact(&mut name)?;
        let name = String::from_utf8(name)?;
        if !inside(&name) {
            bail!("the installer is damaged");
        }
        let mut size = [0u8; 8];
        stream.read_exact(&mut size)?;
        let mut left = u64::from_le_bytes(size);

        let path = place(&name);
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let mut out = File::create(&path).with_context(|| path.display().to_string())?;
        while left > 0 {
            let most = buffer
                .len()
                .min(usize::try_from(left).unwrap_or(usize::MAX));
            stream.read_exact(&mut buffer[..most])?;
            out.write_all(&buffer[..most])?;
            left -= most as u64;
            let read = length - stream.get_ref().get_ref().limit();
            moved(read as f32 / length.max(1) as f32);
        }
        names.push(name);
    }
    // the checksum at the end of the stream is read with its last byte
    let mut rest = Vec::new();
    stream.read_to_end(&mut rest)?;
    if !rest.is_empty() {
        bail!("the installer is damaged");
    }
    Ok(names)
}

fn number(stream: &mut impl Read) -> Result<u32> {
    let mut bytes = [0u8; 4];
    stream.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_packed_unpacks_and_the_bare_program_is_the_one_it_was_packed_with() {
        let folder = std::env::temp_dir().join(format!("kasana-pack-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        let at = |name: &str| folder.join(name);
        std::fs::write(at("program"), b"MZ a program").unwrap();
        std::fs::write(at("one"), vec![7u8; 3_000_000]).unwrap();
        std::fs::write(at("two"), b"").unwrap();
        let files = [
            ("one.bin".to_owned(), at("one")),
            ("icons/two".to_owned(), at("two")),
        ];

        assert!(!carried(&at("program")));
        pack(&at("program"), &files, &at("setup")).unwrap();
        assert!(carried(&at("setup")));
        // packing a packed one replaces what it carries
        pack(&at("setup"), &files, &at("again")).unwrap();
        assert_eq!(
            std::fs::read(at("again")).unwrap(),
            std::fs::read(at("setup")).unwrap()
        );

        let names = unpack(&at("setup"), |name| at("out").join(name), |_| ()).unwrap();
        assert_eq!(names, ["one.bin", "icons/two"]);
        assert_eq!(std::fs::read(at("out/one.bin")).unwrap().len(), 3_000_000);
        bare(&at("setup"), &at("bare")).unwrap();
        assert_eq!(std::fs::read(at("bare")).unwrap(), b"MZ a program");

        // one flipped byte in the middle never installs
        let mut broken = std::fs::read(at("setup")).unwrap();
        let middle = broken.len() / 2;
        broken[middle] ^= 0x55;
        std::fs::write(at("broken"), broken).unwrap();
        assert!(unpack(&at("broken"), |name| at("bad").join(name), |_| ()).is_err());
        std::fs::remove_dir_all(&folder).unwrap();
    }

    #[test]
    fn a_name_never_leaves_the_folder() {
        for name in ["kasana.exe", "icons/LICENSE"] {
            assert!(inside(name));
        }
        for name in ["", "../x", "a/../../x", "/x", r"C:\x", r"\\host\x"] {
            assert!(!inside(name), "{name}");
        }
    }
}
