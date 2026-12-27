use std::{fs, io, path::Path, process::Command};

const DEFAULT_REPO_DIR: &str = ".twig";

// Trait to define the methods that a Git repo must have...methods resort to default signature if not implemented otherwise
pub trait Repository {
    fn create_new(&self) -> io::Result<()> {
        println!("Init command was called");
        Ok(())
    }

    fn reset(&self) -> io::Result<()> {
        println!("Reset command was called");
        Ok(())
    }
}

fn create_sub_dirs(root_path: &Path) -> io::Result<()> {
    for dir in ["hooks", "objects", "refs", "info"] {
        fs::create_dir(root_path.join(dir))?;
    }

    Ok(())
}

#[cfg(windows)]
fn hide_dirs(root_path: &Path) -> io::Result<()> {
    let status = Command::new("attrib").arg("+h").arg(root_path).status()?;

    if status.success() {
        Ok(())
    } else {
        Err(io::Error::other("Could not hide the directories"))
    }
}

pub struct GitRepository {}

impl Repository for GitRepository {
    fn create_new(&self) -> io::Result<()> {
        let root = Path::new(DEFAULT_REPO_DIR);

        // Fails here if it already exists, so nothing gets deleted
        fs::create_dir(root)?;

        // try hiding the created dirs
        hide_dirs(root)?;

        // create hooks, objects, refs and info
        // Revert if the creation fails
        if let Err(e) = create_sub_dirs(root) {
            if let Err(cleanup) = fs::remove_dir_all(root) {
                eprintln!("Clean up failed: {cleanup}");
            }
            return Err(e);
        }

        Ok(())
    }

    fn reset(&self) -> io::Result<()> {
        let root = Path::new(DEFAULT_REPO_DIR);

        if let Err(cleanup) = fs::remove_dir_all(root) {
            eprintln!("Clean up failed: {cleanup}");
            return Err(cleanup);
        }

        Ok(())
    }
}
