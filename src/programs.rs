//! Snapshot the configured Hands launchers without starting them.
use crate::tools::{PROGRAMS, Program};
use serde_json::{Value, json};
use std::{
    env,
    path::{Path, PathBuf},
};

/// Use the same precedence for the runner and its diagnostic. Never send
/// a configured path back to the client in a lookup response.
pub(crate) fn command(p: &Program) -> (String, Option<&'static str>) {
    let legacy = (p.tool == "screen.playwright").then_some("JOONS_HANDS_PLAYWRIGHT_CMD");
    for key in [Some(p.env_key), legacy].into_iter().flatten() {
        if let Ok(value) = env::var(key)
            && !value.is_empty()
        {
            return (value, Some(key));
        }
    }
    #[cfg(windows)]
    if p.tool == "hands.deskdive"
        && let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from)
    {
        let candidate = local.join("Programs").join("DeskDive").join("deskdive.exe");
        if candidate.is_file() {
            return (candidate.to_string_lossy().into_owned(), None);
        }
    }
    (p.command.to_owned(), None)
}

#[derive(Debug, PartialEq, Eq)]
enum Status {
    Found,
    Missing,
    Unusable,
}

fn inspect(path: &Path) -> Status {
    match path.metadata() {
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::NotFound
                    | std::io::ErrorKind::NotADirectory
                    | std::io::ErrorKind::InvalidFilename
            ) =>
        {
            return Status::Missing;
        }
        Ok(info) if info.is_file() => (),
        _ => return Status::Unusable,
    }
    #[cfg(target_os = "linux")]
    {
        use rustix::fs::{Access, AtFlags, CWD, accessat};
        if accessat(CWD, path, Access::EXEC_OK, AtFlags::EACCESS).is_err() {
            return Status::Unusable;
        }
    }
    Status::Found
}

fn directories() -> Vec<PathBuf> {
    let mut dirs = vec![];
    #[cfg(windows)]
    {
        if let Ok(exe) = env::current_exe()
            && let Some(dir) = exe.parent()
        {
            dirs.push(dir.to_owned());
        }
        if let Some(root) = env::var_os("SystemRoot").map(PathBuf::from) {
            dirs.push(root.join("System32"));
            dirs.push(root);
        }
    }
    let path = env::var_os("PATH");
    #[cfg(unix)]
    let path = path.or_else(|| Some("/bin:/usr/bin".into()));
    if let Some(path) = path {
        let entries = env::split_paths(&path);
        #[cfg(windows)]
        let entries = entries.filter(|x| !x.as_os_str().is_empty());
        dirs.extend(entries);
    }
    dirs
}

fn locate(dirs: &[PathBuf], name: &str) -> Status {
    let path = Path::new(name);
    #[cfg(windows)]
    let filename = if path.extension().is_none() {
        PathBuf::from(format!("{name}.exe"))
    } else {
        path.to_owned()
    };
    #[cfg(not(windows))]
    let filename = path.to_owned();
    if path.parent().is_some_and(|dir| !dir.as_os_str().is_empty())
        || name.contains(std::path::MAIN_SEPARATOR)
    {
        return inspect(&filename);
    }
    let mut status = Status::Missing;
    for dir in dirs {
        match inspect(&dir.join(filename.as_os_str())) {
            Status::Found => return Status::Found,
            Status::Unusable => status = Status::Unusable,
            Status::Missing => (),
        }
    }
    status
}

/// Only the 23 fixed program entries are inspected. No arguments or paths
/// are taken from the call. The result says nothing about session readiness.
pub fn report() -> Value {
    let dirs = directories();
    let mut tools = serde_json::Map::new();
    for p in PROGRAMS {
        let (name, source) = command(p);
        let mut row = match locate(&dirs, &name) {
            Status::Found => json!({"status":"found"}),
            Status::Missing => json!({"status":"missing","reason_code":"EXECUTABLE_NOT_FOUND"}),
            Status::Unusable => json!({"status":"unusable","reason_code":"EXECUTABLE_UNUSABLE"}),
        };
        row["default_command"] = json!(p.command);
        if let Some(key) = source {
            row["configured_by"] = json!(key);
        }
        tools.insert(p.tool.to_owned(), row);
    }
    json!({"lookup_only":true,"platform":env::consts::OS,"tools":tools})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_follows_the_order_and_honors_explicit_paths() {
        let root = tempfile::tempdir().unwrap();
        let a = root.path().join("a");
        let b = root.path().join("b");
        let name = if cfg!(windows) {
            "fixture.exe"
        } else {
            "fixture"
        };
        std::fs::create_dir_all(a.join(name)).unwrap();
        std::fs::create_dir(&b).unwrap();
        let dirs = [a.clone(), b.clone()];
        assert_eq!(locate(&dirs, "fixture"), Status::Unusable);
        assert_eq!(locate(&dirs, "missing"), Status::Missing);
        let malformed = [PathBuf::from("\"C:\\Windows;C:\\Program Files\"")];
        assert_eq!(locate(&malformed, "missing"), Status::Missing);
        let quoted = [PathBuf::from("\"C:\\Windows\"")];
        assert_eq!(locate(&quoted, "missing"), Status::Missing);
        let file = b.join(name);
        std::fs::write(&file, b"fixture").unwrap();
        #[cfg(target_os = "linux")]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
            assert_eq!(locate(&dirs, "fixture"), Status::Unusable);
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        assert_eq!(locate(&dirs, "fixture"), Status::Found);
        assert_eq!(locate(&[], file.to_str().unwrap()), Status::Found);
        assert_eq!(
            locate(&dirs, a.join(name).to_str().unwrap()),
            Status::Unusable
        );
        assert_eq!(
            locate(&dirs, b.join("missing").to_str().unwrap()),
            Status::Missing
        );
    }
}
