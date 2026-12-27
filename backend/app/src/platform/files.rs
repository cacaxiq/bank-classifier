//! Files and folders only the owner may use, on every system that has such
//! permissions.

use std::fs;
use std::io::{self, Write};
use std::path::Path;

#[cfg(unix)]
const OWNER_ONLY_FOLDER: u32 = 0o700;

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
        builder.mode(OWNER_ONLY_FOLDER);
    }
    builder.create(folder)
}

/// Gives the folder back the permissions it is created with, when other
/// accounts can read or write in it. A link is left as it is: what it leads to
/// is not the folder of the product. Nothing is done on a system without such
/// permissions.
pub fn take_back_folder(folder: &Path) -> io::Result<()> {
    #[cfg(unix)]
    if fs::symlink_metadata(folder)?.is_dir() && open_to_others(folder)? {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(OWNER_ONLY_FOLDER))?;
    }
    #[cfg(not(unix))]
    let _ = folder;
    Ok(())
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
/// is no such file, or on a system without such permissions. Nor through a
/// link, which another account can have left while the folder was open: what it
/// leads to is not a file of the product (C25).
pub fn make_owner_only(file: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        const OWNER_ONLY: u32 = 0o600;
        let metadata = match fs::symlink_metadata(file) {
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
