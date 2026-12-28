//! UTF-16 Windows save paths. Missing files use defaults while malformed files reach the window title.

use std::{
    os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle, OwnedHandle},
    ptr::{null, null_mut},
};
use windows_sys::{
    Win32::{
        Foundation::*,
        Storage::FileSystem::*,
        System::{Environment::GetEnvironmentVariableW, Threading::GetCurrentProcessId},
    },
    core::w,
};

/// Absolute, NUL-terminated per-user directory.
pub struct Directory(Vec<u16>);

/// Append a child to an unterminated prefix and terminate the result.
fn terminated_path(mut prefix: Vec<u16>, child: &str) -> Vec<u16> {
    prefix.push(BACKSLASH);
    prefix.extend(child.encode_utf16());
    prefix.push(0);
    prefix
}

const BACKSLASH: u16 = b'\\' as u16;
const SLASH: u16 = b'/' as u16;

/// Environment roots accepted by the native backend.
enum Variable {
    LocalAppData,
    UserProfile,
}

/// Read an absolute root without its terminator, rejecting concurrent growth.
fn variable(variable: Variable) -> Option<Vec<u16>> {
    let name = match variable {
        Variable::LocalAppData => w!("LOCALAPPDATA"),
        Variable::UserProfile => w!("USERPROFILE"),
    };
    // SAFETY: Static terminated name, then a writable buffer of len UTF-16 units. Reject growth.
    unsafe {
        let len = GetEnvironmentVariableW(name, null_mut(), 0);
        if len == 0 {
            return None;
        }
        let mut value = vec![0; len as usize];
        let count = GetEnvironmentVariableW(name, value.as_mut_ptr(), len);
        if count == 0 || count >= len {
            return None;
        }
        value.truncate(count as usize);
        let absolute = value.starts_with(&[BACKSLASH, BACKSLASH])
            || (value.get(1) == Some(&(b':' as u16))
                && matches!(value.get(2).copied(), Some(BACKSLASH | SLASH)));
        absolute.then_some(value)
    }
}

impl Directory {
    /// Prefer local application data and fall back to the profile directory.
    pub fn user() -> Option<Self> {
        let dir = variable(Variable::LocalAppData).or_else(|| {
            let mut home = variable(Variable::UserProfile)?;
            home.extend(r"\AppData\Local".encode_utf16());
            Some(home)
        })?;
        Some(Self(terminated_path(dir, "RustyEgg")))
    }
    /// Replace the directory terminator with a separator before appending a filename.
    fn path(&self, name: &str) -> Vec<u16> {
        let prefix = self.0.strip_suffix(&[0]).expect("terminated directory");
        terminated_path(prefix.to_vec(), name)
    }
    /// Pass complete UTF-8 to the parser, treating absent files as a first launch.
    pub fn load(&self, name: &str, parse: impl FnOnce(&str) -> Option<()>) -> Result<(), ()> {
        let path = self.path(name);
        // SAFETY: path includes a terminator and remains live through this synchronous open.
        let file = unsafe {
            CreateFileW(
                path.as_ptr(),
                GENERIC_READ,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                null(),
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if file == INVALID_HANDLE_VALUE {
            // SAFETY: Read the calling thread’s error immediately after CreateFileW fails.
            return match unsafe { GetLastError() } {
                ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => Ok(()),
                _ => Err(()),
            };
        }
        // CreateFileW transferred a valid handle to this scope.
        // SAFETY: The successful open returned a unique handle, now owned solely by file.
        let file = unsafe { OwnedHandle::from_raw_handle(file) };
        let mut bytes = Vec::new();
        let mut part = [0; 512];
        loop {
            let mut n = 0;
            // SAFETY: Synchronous read into part with its exact capacity and a live byte count.
            if unsafe {
                ReadFile(
                    file.as_raw_handle(),
                    part.as_mut_ptr(),
                    part.len() as u32,
                    &mut n,
                    null_mut(),
                )
            } == 0
            {
                return Err(());
            }
            if n == 0 {
                break;
            }
            bytes.extend_from_slice(&part[..n as usize]);
        }
        drop(file);
        parse(std::str::from_utf8(&bytes).map_err(|_| ())?).ok_or(())
    }
    /// Write and close a new sibling before replacing the previous record.
    pub fn save(&self, name: &str, text: std::io::Result<String>) -> Result<(), ()> {
        let text = text.map_err(|_| ())?;
        let dest = self.path(name);
        // SAFETY: Directory stores a terminated path. No custom security descriptor is supplied.
        let status = unsafe {
            windows_sys::Win32::UI::Shell::SHCreateDirectoryExW(null_mut(), self.0.as_ptr(), null())
        } as u32;
        if !matches!(
            status,
            ERROR_SUCCESS | ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS
        ) {
            return Err(());
        }
        // Never truncate an existing file before a successful replacement.
        // SAFETY: Process ID queries need no handles or output buffers.
        let mut unique = unsafe { GetCurrentProcessId() }.to_string();
        unique.push('-');
        unique.push_str(
            // SAFETY: The system tick query takes no arguments and returns by value.
            &unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount64() }.to_string(),
        );
        unique.push_str(".tmp");
        let temp = self.path(&unique);
        // SAFETY: temp is terminated and borrowed only for the duration of CreateFileW.
        let file = unsafe {
            CreateFileW(
                temp.as_ptr(),
                GENERIC_WRITE,
                0,
                null(),
                CREATE_NEW,
                FILE_ATTRIBUTE_NORMAL,
                null_mut(),
            )
        };
        if file == INVALID_HANDLE_VALUE {
            return Err(());
        }
        let mut n = 0;
        // SAFETY: CREATE_NEW succeeded and no other owner will close this handle.
        let file = unsafe { OwnedHandle::from_raw_handle(file) };
        // SAFETY: Synchronous write borrows at most text.len() bytes and a separate count.
        let ok = unsafe {
            WriteFile(
                file.as_raw_handle(),
                text.as_ptr(),
                text.len() as u32,
                &mut n,
                null_mut(),
            )
        } != 0
            && n as usize == text.len();
        // SAFETY: into_raw_handle transfers sole responsibility for closing the handle here.
        if unsafe { CloseHandle(file.into_raw_handle()) } == 0
            || !ok
            // SAFETY: Both terminated path buffers remain live throughout replacement.
            || unsafe { MoveFileExW(temp.as_ptr(), dest.as_ptr(), MOVEFILE_REPLACE_EXISTING) } == 0
        {
            // SAFETY: temp still holds the terminated temporary path after a failed save.
            unsafe {
                DeleteFileW(temp.as_ptr());
            }
            return Err(());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{keymap, scores};
    use std::{fs, os::windows::ffi::OsStrExt};

    #[test]
    fn native_files_round_trip_and_reject_corruption() {
        let tmp = std::env::temp_dir().join(format!(
            "RustyEgg-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let root = tmp.join("résultats");
        let dir = Directory(root.as_os_str().encode_wide().chain([0]).collect());
        dir.load("keys.ini", |_| panic!("missing settings"))
            .unwrap();
        let keys = [0x32, 0x41, 0x51, 0x21, 0x62];
        dir.save("keys.ini", keymap::encode([0x67, 0x66, 0x61, 0x41, 0x62]))
            .unwrap();
        dir.save("keys.ini", keymap::encode(keys)).unwrap();
        let path = root.join("keys.ini");
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            "[Keys]\nRight=D\nLeft=A\nDown=S\nUp=W\nJump=Space\n"
        );
        let mut restarted = crate::Game::desktop();
        dir.load("keys.ini", |s| {
            keymap::parse(s).map(|v| restarted.restore_keys_on_boot(v))
        })
        .unwrap();
        let mut table = rustyegg::game::HighScores::default();
        for row in &mut table {
            row.name.copy_from_slice(b"NICK,A&F");
        }
        table[0].score.digits[0] = 1;
        dir.save("highscores.ini", scores::encode(&table)).unwrap();
        dir.load("highscores.ini", |s| {
            scores::parse(s).map(|v| restarted.restore_scores_on_boot(v))
        })
        .unwrap();
        restarted.step();
        assert_eq!(std::array::from_fn(|i| restarted.binding(i)), keys);
        assert_eq!(restarted.rankings(), &table);
        assert!(
            dir.save("keys.ini", Err(std::io::ErrorKind::InvalidData.into()))
                .is_err()
        );
        assert_eq!(
            keymap::parse(&fs::read_to_string(&path).unwrap()),
            Some(keys)
        );
        fs::write(&path, [0xff]).unwrap();
        assert!(dir.load("keys.ini", |_| Some(())).is_err());
        fs::remove_file(path).unwrap();
        fs::remove_file(root.join("highscores.ini")).unwrap();
        fs::remove_dir(root).unwrap();
        fs::remove_dir(tmp).unwrap();
    }
}
