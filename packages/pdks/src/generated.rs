//! `.polydeukes/generated.yaml`: a readable copy of the compiled config. The judge compiles the
//! config itself on every run and never reads this file, so editing the copy changes no verdict.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::baseline::hex;
use crate::check::{configured_log, destination, resolve_from, same_file};
use crate::core::config::{Config, Delegation};
use crate::load_config::{CONFIG_FILENAMES, discover_config_path, parse_config_source};

pub(crate) const PATH: &str = ".polydeukes/generated.yaml";
const DIRECTORY: &str = ".polydeukes";
const FILE: &str = "generated.yaml";

/// The compiled config as YAML under a header that names its source and compiler. Block scalars
/// are off, so a long string is one quoted line and never a folded one.
pub(crate) fn render(config: &Config, source: &str) -> Result<String, String> {
    let options = serde_saphyr::ser_options! { prefer_block_scalars: false };
    let body = serde_saphyr::to_string_with_options(&config.ir, options)
        .map_err(|error| error.to_string())?;
    Ok(format!(
        "# polydeukes-generated: v1\n# source-sha256: {}\n# compiler-version: {}\n{body}",
        hex(&Sha256::digest(source.as_bytes())),
        env!("CARGO_PKG_VERSION"),
    ))
}

fn load(root: &Path) -> Result<(Config, String), String> {
    let path = discover_config_path(root)?;
    let bytes = fs::read(root.join(&path)).map_err(|error| format!("{path}: {error}"))?;
    let source = String::from_utf8_lossy(&bytes);
    let config = parse_config_source(root, &source, &path)?;
    let text = render(&config, &source)?;
    Ok((config, text))
}

/// `pdks explain --ir`: the compiled config, with nothing written.
pub fn show(root: &Path) -> Result<String, String> {
    load(root).map(|(_, text)| text)
}

/// `pdks compile`: the compiled config, with the copy on disk brought up to date.
pub fn compile(root: &Path) -> Result<String, String> {
    let (config, text) = load(root)?;
    let log = configured_log(root, &config.log_path);
    if let Err(error) = sync(root, &config, &log, &text) {
        // A closed stderr must not cost the text on stdout.
        writeln!(
            io::stderr().lock(),
            "pdks compile: {PATH} was not written: {error}"
        )
        .ok();
    }
    Ok(text)
}

/// Replace the copy when it is missing or differs. `log` is the telemetry log of this run; the
/// one the config names is kept as well, since other runs write there. Every config name counts:
/// the copy could be the missing target of a second one, which would make the config ambiguous.
pub(crate) fn sync(root: &Path, config: &Config, log: &Path, text: &str) -> io::Result<()> {
    let configured = resolve_from(root, &config.log_path);
    let delegated = config.delegation.as_ref().map(Delegation::path);
    if CONFIG_FILENAMES
        .into_iter()
        .chain(delegated)
        .map(Path::new)
        .chain([log, &configured])
        .any(|file| collides(root, file))
    {
        return Err(refused(
            "a config file, the delegated file or a telemetry log uses this path",
        ));
    }
    let directory = root.join(DIRECTORY);
    match fs::create_dir(&directory) {
        Err(error) if error.kind() != io::ErrorKind::AlreadyExists => Err(error),
        _ => replace(&directory, text.as_bytes()),
    }
}

/// Whether writing the copy could replace `file` or stand in its way. A path that cannot be
/// followed counts as one, and letter case is ignored because some filesystems ignore it.
fn collides(root: &Path, file: &Path) -> bool {
    let mut parents = Vec::new();
    let copy = destination(&root.join(PATH), &mut 40, &mut Vec::new());
    let file = destination(&root.join(file), &mut 40, &mut parents);
    let (Some(copy), Some(file)) = (copy, file) else {
        return true;
    };
    if same_file(&copy, &file) {
        return true;
    }
    let folded = |path: &Path| PathBuf::from(path.to_string_lossy().to_lowercase());
    let (copy, file) = (folded(&copy), folded(&file));
    file.starts_with(&copy)
        || copy.starts_with(&file)
        || parents.iter().any(|parent| {
            let folded = folded(parent);
            // A path that leaves a missing directory by `..` resolves once the copy creates it.
            folded.starts_with(&copy) || (copy.starts_with(&folded) && !parent.exists())
        })
}

fn refused(reason: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, reason)
}

/// Unpredictable, so a name prepared in advance does not make every write fail.
fn temporary_name() -> String {
    use std::hash::{BuildHasher, RandomState};
    let random = RandomState::new().hash_one(std::process::id());
    format!(".generated.{}.{random:016x}.tmp", std::process::id())
}

/// Every step goes through one directory descriptor, so swapping `.polydeukes` or the file for a
/// link after the check redirects no write. `rename` replaces a link instead of following it.
#[cfg(unix)]
fn replace(directory: &Path, text: &[u8]) -> io::Result<()> {
    use rustix::fs::{AtFlags, Mode, OFlags, open, openat, renameat, unlinkat};
    use std::io::Read;
    use std::os::unix::fs::MetadataExt;

    let flags = OFlags::CLOEXEC | OFlags::NOFOLLOW;
    let directory = open(
        directory,
        flags | OFlags::RDONLY | OFlags::DIRECTORY,
        Mode::empty(),
    )?;
    // A pipe at this path would block a plain open until something writes to it.
    match openat(
        &directory,
        FILE,
        flags | OFlags::RDONLY | OFlags::NONBLOCK,
        Mode::empty(),
    ) {
        Err(rustix::io::Errno::NOENT) => {}
        Err(error) => return Err(error.into()),
        Ok(existing) => {
            let existing = fs::File::from(existing);
            let meta = existing.metadata()?;
            if !meta.is_file() || meta.nlink() != 1 {
                return Err(refused("the path is not a regular file with one link"));
            }
            if meta.len() == text.len() as u64 {
                let mut current = Vec::new();
                existing.take(meta.len()).read_to_end(&mut current)?;
                if current == text {
                    return Ok(());
                }
            }
        }
    }
    let temporary = temporary_name();
    let file = openat(
        &directory,
        &temporary,
        flags | OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL,
        Mode::from_raw_mode(0o666),
    )?;
    let mut file = fs::File::from(file);
    let written = file
        .write_all(text)
        .and_then(|()| file.sync_all())
        .and_then(|()| Ok(renameat(&directory, &temporary, &directory, FILE)?));
    if written.is_err() {
        // The first error is the one to report.
        unlinkat(&directory, &temporary, AtFlags::empty()).ok();
    }
    written
}

/// The standard library has no directory-relative calls here. A symbolic link at either path is
/// refused and `rename` replaces a link swapped in later, but a swap of `.polydeukes` itself
/// between the check and the write is left to the directory's own permissions.
#[cfg(not(unix))]
fn replace(directory: &Path, text: &[u8]) -> io::Result<()> {
    if !fs::symlink_metadata(directory)?.is_dir() {
        return Err(refused("the parent is not a directory"));
    }
    let target = directory.join(FILE);
    match fs::symlink_metadata(&target) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(error),
        Ok(meta) if !meta.is_file() => return Err(refused("the path is not a regular file")),
        Ok(meta) => {
            if meta.len() == text.len() as u64 && fs::read(&target)? == text {
                return Ok(());
            }
        }
    }
    let temporary = directory.join(temporary_name());
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let written = file.write_all(text).and_then(|()| file.sync_all());
    drop(file);
    let written = written.and_then(|()| fs::rename(&temporary, &target));
    if written.is_err() {
        // The first error is the one to report.
        fs::remove_file(&temporary).ok();
    }
    written
}
