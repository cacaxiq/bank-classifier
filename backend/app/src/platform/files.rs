//! Files and folders only the owner may use, on every system that has such
//! permissions.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Creates the folder for the owner only. An existing folder is left as it
/// is: it may be one the person chose.
pub fn create_owner_only_folder(folder: &Path) -> io::Result<()> {
    if folder.is_dir() {
        return Ok(());
    }
    if let Some(parent) = folder.parent() {
        fs::create_dir_all(parent)?;
    }
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(folder)
}

/// Whether other accounts can read **or** write in the folder. Always `false`
/// on a system without such permissions.
pub fn open_to_others(folder: &Path) -> io::Result<bool> {
    let metadata = fs::metadata(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const READ_OR_WRITE_BY_OTHERS: u32 = 0o066;
        Ok(metadata.permissions().mode() & READ_OR_WRITE_BY_OTHERS != 0)
    }
    #[cfg(not(unix))]
    {
        let _ = metadata;
        Ok(false)
    }
}

/// Takes an existing file back from other accounts. Nothing is done when there
/// is no such file, or on a system without such permissions.
pub fn make_owner_only(file: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const OWNER_ONLY: u32 = 0o600;
        let metadata = match fs::metadata(file) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
            metadata => metadata?,
        };
        if metadata.is_file() && metadata.permissions().mode() & 0o777 != OWNER_ONLY {
            fs::set_permissions(file, fs::Permissions::from_mode(OWNER_ONLY))?;
        }
    }
    #[cfg(not(unix))]
    let _ = file;
    Ok(())
}

/// Options that create a file readable by the owner only from the start, so
/// its content is never readable by others.
pub fn owner_only_options() -> fs::OpenOptions {
    let mut options = fs::OpenOptions::new();
    options.write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options
}

/// Replaces the file by a new, empty and owner-only one.
pub fn replace_by_owner_only_file(file: &Path) -> io::Result<fs::File> {
    remove_if_present(file)?;
    owner_only_options().create_new(true).open(file)
}

/// Replaces the file by a new owner-only one with this content.
pub fn write_owner_only_file(file: &Path, content: &str) -> io::Result<()> {
    replace_by_owner_only_file(file)?.write_all(content.as_bytes())
}

pub fn remove_if_present(file: &Path) -> io::Result<()> {
    match fs::remove_file(file) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}
