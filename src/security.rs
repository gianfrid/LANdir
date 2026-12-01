//! Name sanitizing and path containment — the security core of the server.
//!
//! Rules (mirror landir.py, do not regress — see SPEC.md):
//! - every uploaded filename goes through `safe_name`: URL-decode, backslash
//!   normalization, basename, control-char strip, leading-dot strip, character
//!   whitelist, then a canonicalized containment check against the uploads dir
//! - every client-requested download name goes through `download_lookup` with
//!   the same whitelist and containment, resolving only regular files inside
//!   the uploads dir
//! - names that resolve to an existing file get a timestamp suffix

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Short bounded retries for Win32 sharing violations (AV scanner /
/// indexer briefly holding a staged file, or the key file at startup).
/// Mirrors landir.py's `_TEMP_RETRY_DELAYS`.
pub(crate) const TEMP_RETRY_DELAYS: &[Duration] = &[
    Duration::from_millis(10),
    Duration::from_millis(20),
    Duration::from_millis(50),
];

fn is_ctrl(c: char) -> bool {
    ('\u{0}'..='\u{1f}').contains(&c) || c == '\u{7f}'
}

fn is_whitelisted(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | ' ' | '(' | ')' | '[' | ']' | '-')
}

/// True for names Win32 cannot store: reserved device names (CON, PRN,
/// AUX, NUL, COM1-9, LPT1-9 — any case, with or without extension) and
/// names ending in a dot (Win32 strips trailing dots/spaces silently).
/// Rejected on every platform so stored names stay portable across hosts
/// (SPEC.md rule 1; mirrors landir.py `_win32_unsafe`).
fn win32_unsafe(name: &str) -> bool {
    if name.ends_with('.') {
        return true;
    }
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    matches!(
        stem.as_str(),
        "CON" | "PRN" | "AUX" | "NUL"
            | "COM1" | "COM2" | "COM3" | "COM4" | "COM5" | "COM6" | "COM7" | "COM8" | "COM9"
            | "LPT1" | "LPT2" | "LPT3" | "LPT4" | "LPT5" | "LPT6" | "LPT7" | "LPT8" | "LPT9"
    )
}

fn basename(s: &str) -> &str {
    s.rsplit('/').next().unwrap_or("")
}

/// Normalize a path for containment comparison: forward slashes, no Win32
/// verbatim prefix (`\\?\` / `\\.\`), and on Windows case-folded (mirrors
/// Python's ntpath.normcase, which commonpath applies on both sides).
fn norm_for_containment(p: &Path) -> String {
    let mut s = p.to_string_lossy().replace('\\', "/");
    for prefix in ["//?/", "//./"] {
        if let Some(stripped) = s.strip_prefix(prefix) {
            s = stripped.to_string();
            break;
        }
    }
    if cfg!(windows) {
        s = s.to_lowercase();
    }
    s
}

/// Containment check robust to `\\?\` verbatim prefixes: Windows
/// `canonicalize` returns them on one side but not necessarily the other.
fn path_starts_with(path: &Path, root: &Path) -> bool {
    let p = norm_for_containment(path);
    let r = norm_for_containment(root);
    let r = r.trim_end_matches('/');
    p == r || p.starts_with(&format!("{r}/"))
}

fn decode(s: &str) -> String {
    percent_encoding::percent_decode_str(s)
        .decode_utf8_lossy()
        .into_owned()
}

/// "YYYYMMDD_HHMMSS" local time, for collision suffixes.
fn timestamp_now() -> String {
    chrono::Local::now().format("%Y%m%d_%H%M%S").to_string()
}

/// "YYYYMMDD_HHMMSS_ffffff" (microseconds) local time, for generated names.
fn timestamp_now_micros() -> String {
    let now = chrono::Local::now();
    format!("{}_{:06}", now.format("%Y%m%d_%H%M%S"), now.timestamp_subsec_micros())
}

/// Reduce a client-supplied filename to a safe bare name inside the uploads
/// dir. Returns None if the resolved path would escape the uploads dir.
/// Existing names get a timestamp suffix instead of being overwritten.
pub fn safe_name(raw: &str, upload_real: &Path) -> Option<String> {
    let name = decode(raw).replace('\\', "/");
    let name = basename(&name);
    let name: String = name.chars().filter(|c| !is_ctrl(*c)).collect();
    let name = name.trim();
    let name = name.trim_start_matches('.');
    let name: String = name
        .chars()
        .map(|c| if is_whitelisted(c) { c } else { '_' })
        .collect();
    // Cap at 255 chars — the per-component limit on NTFS/ext4/APFS (the
    // whitelist is ASCII, so chars == bytes); applied on every platform
    // so stored names stay portable (SPEC.md rule 1)
    let name: String = name.chars().take(255).collect();
    // Reject Win32-forbidden names (reserved devices, trailing dot)
    let name = if win32_unsafe(&name) { String::new() } else { name };
    let name = if name.is_empty() || name.trim_matches('.').is_empty() {
        format!("file_{}", timestamp_now_micros())
    } else {
        name
    };
    // Defense in depth: resolved path MUST stay inside the uploads dir
    let candidate = upload_real.join(&name);
    let resolved = if candidate.exists() {
        fs::canonicalize(&candidate).unwrap_or_else(|_| candidate.clone())
    } else {
        // broken symlink or dangling name: reject anything that is a symlink
        if fs::symlink_metadata(&candidate)
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
        {
            return None;
        }
        candidate.clone()
    };
    if !path_starts_with(&resolved, upload_real) {
        return None;
    }
    // Avoid overwriting: if the name exists, add a timestamp suffix and keep
    // bumping a counter until the candidate does not exist yet (the timestamp
    // alone has 1-second resolution, so it can collide on rapid re-uploads).
    if candidate.exists() {
        let (stem, ext) = split_ext(&name);
        let ts = timestamp_now();
        let mut suffixed = format!("{stem}_{ts}{ext}");
        let mut n = 1;
        while upload_real.join(&suffixed).exists() {
            n += 1;
            suffixed = format!("{stem}_{ts}_{n}{ext}");
        }
        return Some(suffixed);
    }
    Some(name)
}

/// Split into (stem, ext) at the last dot, unless the dot is leading.
fn split_ext(name: &str) -> (&str, &str) {
    match name.rfind('.').filter(|&i| i > 0) {
        Some(i) => (&name[..i], &name[i..]),
        None => (name, ""),
    }
}

/// Next candidate name when `name` was claimed by a concurrent upload:
/// re-suffix with a microsecond timestamp so the retry is unique.
pub fn collision_bump(name: &str) -> String {
    let (stem, ext) = split_ext(name);
    format!("{stem}_{}{ext}", timestamp_now_micros())
}

/// Write an upload body to a unique hidden staging file inside the uploads
/// dir. Staging in the same directory (same filesystem) keeps the atomic
/// publish below possible; the dot prefix keeps in-flight uploads out of
/// the listings, which filter hidden names.
fn stage_temp(upload_dir: &Path, data: &[u8]) -> std::io::Result<PathBuf> {
    loop {
        let tmp = upload_dir.join(format!(
            ".landir_tmp_{}_{}",
            timestamp_now_micros(),
            std::process::id()
        ));
        match fs::OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(mut f) => {
                if let Err(e) = std::io::Write::write_all(&mut f, data) {
                    // best-effort: the original write error is what we return
                    let _ = drop_temp(&tmp);
                    return Err(e);
                }
                return Ok(tmp);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                continue // same-microsecond collision: re-roll the name
            }
            Err(e) => return Err(e),
        }
    }
}

/// Atomically publish a staged file under its final name; false if the
/// name is already taken. `hard_link` is the atomic publication step: it
/// fails with AlreadyExists instead of overwriting (SPEC rule 4), so a
/// concurrent same-name upload can never clobber an existing file. A
/// transient lock on the rename fallback is retried briefly; any other
/// failure there is returned as Err — a real save failure the caller
/// answers with a 500.
fn publish(tmp: &Path, target: &Path) -> std::io::Result<bool> {
    publish_with(tmp, target, TEMP_RETRY_DELAYS)
}

fn publish_with(tmp: &Path, target: &Path, delays: &[Duration]) -> std::io::Result<bool> {
    match fs::hard_link(tmp, target) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(_) => {
            // Filesystem without hardlink support (e.g. vfat/exfat): a
            // no-replace rename where the platform has one — closing
            // the overwrite window SPEC rule 4 forbids — else the
            // checked rename. The exists() race window that remains on
            // filesystems with neither is a documented SPEC limitation;
            // the suffix re-roll in save_unique still guarantees a
            // free name.
            match rename_noreplace_with(tmp, target, delays)? {
                Some(published) => Ok(published),
                None => {
                    if target.exists() {
                        Ok(false)
                    } else {
                        rename_into_place_with(tmp, target, delays)
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "linux")]
mod linux_rename {
    use std::ffi::{c_int, c_long, c_uint, CString};
    use std::io;
    use std::path::Path;

    // No libc crate (AGENTS: no new dependency), and the container is
    // musl-static, which does not export renameat2(3) — so this is the
    // raw syscall(2) via an extern block (glibc and musl both export it;
    // link verified on both targets). syscall() returns -1 and sets
    // errno (never -errno): the errno is read via last_os_error().
    const AT_FDCWD: c_int = -100;
    const RENAME_NOREPLACE: c_uint = 1;
    #[cfg(target_arch = "x86_64")]
    const SYS_RENAMEAT2: c_long = 316;
    #[cfg(target_arch = "aarch64")]
    const SYS_RENAMEAT2: c_long = 276;

    extern "C" {
        fn syscall(num: c_long, ...) -> c_long;
    }

    /// renameat2(RENAME_NOREPLACE): Ok(Some(true)) published,
    /// Ok(Some(false)) name taken, Ok(None) unsupported here.
    pub fn renameat2_noreplace(tmp: &Path, target: &Path) -> io::Result<Option<bool>> {
        #[cfg(not(any(target_arch = "x86_64", target_arch = "aarch64")))]
        {
            // no syscall number pinned for this arch: checked fallback
            return Ok(None);
        }
        #[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
        {
            use std::os::unix::ffi::OsStrExt;
            let old = CString::new(tmp.as_os_str().as_bytes())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
            let new = CString::new(target.as_os_str().as_bytes())
                .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
            let rc = unsafe {
                syscall(
                    SYS_RENAMEAT2,
                    AT_FDCWD,
                    old.as_ptr(),
                    AT_FDCWD,
                    new.as_ptr(),
                    RENAME_NOREPLACE,
                )
            };
            if rc == 0 {
                Ok(Some(true))
            } else {
                map_errno(std::io::Error::last_os_error().raw_os_error().unwrap_or(0))
            }
        }
    }

    /// Pure errno mapping (unit-tested): EEXIST = taken (re-roll);
    /// EINVAL / ENOSYS / EOPNOTSUPP = no no-replace support here
    /// (checked-rename fallback); EACCES / EPERM = a transient lock;
    /// anything else = a real failure (→ 500).
    pub fn map_errno(e: i32) -> io::Result<Option<bool>> {
        match e {
            17 => Ok(Some(false)),       // EEXIST
            22 | 38 | 95 => Ok(None),    // EINVAL, ENOSYS, EOPNOTSUPP
            1 | 13 => Err(io::Error::from(io::ErrorKind::PermissionDenied)), // EPERM, EACCES
            _ => Err(io::Error::from_raw_os_error(e)),
        }
    }
}

#[cfg(target_os = "windows")]
mod win_rename {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    const ERROR_SHARING_VIOLATION: u32 = 32;
    const ERROR_FILE_EXISTS: u32 = 80;
    const ERROR_ALREADY_EXISTS: u32 = 183;

    #[link(name = "kernel32")]
    extern "system" {
        fn MoveFileExW(src: *const u16, dst: *const u16, flags: u32) -> i32;
        fn GetLastError() -> u32;
    }

    fn wide(p: &Path) -> Vec<u16> {
        p.as_os_str().encode_wide().chain([0]).collect()
    }

    /// MoveFileExW with flags = 0 — no MOVEFILE_REPLACE_EXISTING, the
    /// opposite of fs::rename (which passes that flag on Windows and
    /// would clobber the target: the checked fallback's overwrite
    /// window). Ok(Some(true)) published, Ok(Some(false)) name taken.
    pub fn move_file_noreplace(tmp: &Path, target: &Path) -> io::Result<Option<bool>> {
        let rc = unsafe { MoveFileExW(wide(tmp).as_ptr(), wide(target).as_ptr(), 0) };
        if rc != 0 {
            Ok(Some(true))
        } else {
            map_win_error(unsafe { GetLastError() })
        }
    }

    /// Pure GetLastError mapping (unit-tested on the Windows leg). The
    /// sharing violation is mapped explicitly: std's win32 decode does
    /// not promise a PermissionDenied kind for it.
    pub fn map_win_error(code: u32) -> io::Result<Option<bool>> {
        match code {
            ERROR_ALREADY_EXISTS | ERROR_FILE_EXISTS => Ok(Some(false)),
            ERROR_SHARING_VIOLATION => Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                format!("MoveFileExW: sharing violation (win32 error {code})"),
            )),
            _ => Err(io::Error::from_raw_os_error(code as i32)),
        }
    }
}

/// One no-replace rename attempt: Ok(Some(true)) published,
/// Ok(Some(false)) name taken, Ok(None) no no-replace rename on this
/// platform/filesystem (the checked fallback below takes over).
fn rename_noreplace_once(tmp: &Path, target: &Path) -> std::io::Result<Option<bool>> {
    #[cfg(target_os = "linux")]
    return linux_rename::renameat2_noreplace(tmp, target);
    #[cfg(target_os = "windows")]
    return win_rename::move_file_noreplace(tmp, target);
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    Ok(None)
}

/// No-replace rename with the same bounded transient-lock retry as the
/// checked fallback: only PermissionDenied is retried, then the error
/// is returned as Err (a real save failure, 500).
fn rename_noreplace_with(
    tmp: &Path,
    target: &Path,
    delays: &[Duration],
) -> std::io::Result<Option<bool>> {
    retry_on(delays, |e| e.kind() == ErrorKind::PermissionDenied, || {
        rename_noreplace_once(tmp, target)
    })
}

/// Checked-rename fallback. Ok(true) if published, Ok(false) if the name
/// is taken. Only AlreadyExists means "name taken" (re-roll); a
/// PermissionDenied is a transient lock (Win32 sharing violation): retried
/// briefly, then returned as Err so the request fails as a 500.
fn rename_into_place_with(tmp: &Path, target: &Path, delays: &[Duration]) -> std::io::Result<bool> {
    let result = retry_on(delays, |e| e.kind() == ErrorKind::PermissionDenied, || {
        fs::rename(tmp, target)
    });
    rename_outcome(result)
}

/// Map a rename result to the publish outcome (pure, unit-tested).
fn rename_outcome(result: std::io::Result<()>) -> std::io::Result<bool> {
    match result {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

/// Run `op`, retrying errors that `retryable` accepts, sleeping through
/// `delays` in turn. Gives up (returning the last error) when the delays
/// are exhausted or the error is not retryable.
pub(crate) fn retry_on<T>(
    delays: &[Duration],
    retryable: impl Fn(&std::io::Error) -> bool,
    mut op: impl FnMut() -> std::io::Result<T>,
) -> std::io::Result<T> {
    let mut attempt = 0;
    loop {
        match op() {
            Err(e) if retryable(&e) && attempt < delays.len() => {
                std::thread::sleep(delays[attempt]);
                attempt += 1;
            }
            other => return other,
        }
    }
}

/// Best-effort removal of a staged temp file. A file that is already gone
/// counts as removed. Errors are returned for the caller to ignore: a
/// leftover dot-prefixed temp is never listed or served, and cleanup must
/// never fail a request or mask the error that is propagating.
fn drop_temp(path: &Path) -> std::io::Result<()> {
    drop_temp_with(path, TEMP_RETRY_DELAYS)
}

fn drop_temp_with(path: &Path, delays: &[Duration]) -> std::io::Result<()> {
    match retry_on(delays, |e| e.kind() != ErrorKind::NotFound, || fs::remove_file(path)) {
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        other => other,
    }
}

/// Write data to a not-yet-existing file in the uploads dir, never
/// overwriting. The body is staged in a hidden temp file and only becomes
/// visible under its final name once fully written (atomic link), so
/// concurrent listings and downloads never see a partial file. If another
/// upload claimed the name in the meantime, retries with a fresh
/// microsecond-timestamp suffix. Ok(None) means no free name could be
/// claimed; Err is a server-side IO failure (disk full, dir gone, …).
pub fn save_unique(
    name: &str,
    data: &[u8],
    upload_dir: &Path,
) -> std::io::Result<Option<String>> {
    let mut name = name.to_string();
    for _ in 0..100 {
        let tmp = stage_temp(upload_dir, data)?;
        let published = publish(&tmp, &upload_dir.join(&name));
        // best-effort: the staging name is dropped either way; the data
        // lives under the published name, or is restaged below
        let _ = drop_temp(&tmp);
        if published? {
            return Ok(Some(name));
        }
        name = collision_bump(&name);
    }
    Ok(None)
}

pub fn inside_uploads(path: &Path, upload_real: &Path) -> bool {
    match fs::canonicalize(path) {
        Ok(p) => path_starts_with(&p, upload_real),
        Err(_) => false,
    }
}

/// Sanitize a single path component (filename or directory name).
/// Returns None if invalid.
pub fn safe_path_component(raw: &str) -> Option<String> {
    component_impl(raw, true)
}

/// Same, but the name is taken verbatim (no percent-decoding) — the sealed
/// endpoints carry the path inside the encrypted envelope, not URL-encoded
/// on the wire, so a real folder named "100%20off" must not be mangled.
pub fn safe_path_component_raw(raw: &str) -> Option<String> {
    component_impl(raw, false)
}

fn component_impl(raw: &str, decode_url: bool) -> Option<String> {
    let name = if decode_url { decode(raw) } else { raw.to_string() };
    let name = name.replace('\\', "/");
    let name = basename(&name);
    let name: String = name.chars().filter(|c| !is_ctrl(*c)).collect();
    let name = name.trim();
    if name.is_empty() || name.starts_with('.') {
        return None;
    }
    if !name.chars().all(is_whitelisted) {
        return None;
    }
    if win32_unsafe(&name) {
        return None;
    }
    // Cap at 255 chars — the per-component limit on NTFS/ext4/APFS
    Some(name.chars().take(255).collect())
}

/// Resolve a client-requested file name to a path inside the uploads dir.
/// Returns None if the name is rejected. Supports subdirectory paths.
pub fn download_lookup(raw: &str, upload_dir: &Path, upload_real: &Path) -> Option<PathBuf> {
    download_lookup_impl(raw, upload_dir, upload_real, true)
}

/// Same, but the path is taken verbatim (no percent-decoding) — the sealed
/// download endpoint carries the path inside the encrypted envelope.
pub fn download_lookup_raw(raw: &str, upload_dir: &Path, upload_real: &Path) -> Option<PathBuf> {
    download_lookup_impl(raw, upload_dir, upload_real, false)
}

fn download_lookup_impl(
    raw: &str,
    upload_dir: &Path,
    upload_real: &Path,
    decode_url: bool,
) -> Option<PathBuf> {
    let raw = if decode_url { decode(raw) } else { raw.to_string() };
    let mut parts = Vec::new();
    for part in raw.split('/') {
        parts.push(component_impl(part, decode_url)?);
    }
    if parts.is_empty() {
        return None;
    }
    let mut path = upload_dir.to_path_buf();
    for p in &parts {
        path.push(p);
    }
    if !inside_uploads(&path, upload_real) {
        return None;
    }
    if !path.is_file() {
        return None;
    }
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_uploads(tag: &str) -> (PathBuf, PathBuf) {
        let dir = std::env::temp_dir().join(format!(
            "landir-security-test-{}-{}-{}",
            tag,
            std::process::id(),
            timestamp_now_micros()
        ));
        fs::create_dir_all(&dir).unwrap();
        let real = fs::canonicalize(&dir).unwrap();
        (dir, real)
    }

    #[test]
    fn plain_names_kept() {
        let (_d, real) = tmp_uploads("plain");
        for raw in ["f.txt", "pwn", "photo (1).jpg", "weird [a-b].tar.gz"] {
            assert_eq!(safe_name(raw, &real).unwrap(), raw, "raw={raw}");
        }
    }

    #[test]
    fn traversal_collapsed_to_basename() {
        let (_d, real) = tmp_uploads("trav");
        for (raw, expected) in [
            ("../../pwn", "pwn"),
            ("../../../etc/pwn", "pwn"),
            ("..\\..\\pwn", "pwn"),
            ("../pwn", "pwn"),
            ("/etc/passwd", "passwd"),
            ("C:\\temp\\pwn", "pwn"),
            ("%2e%2e%2fpwn", "pwn"),
            ("%2e%2e%5cpwn", "pwn"),
        ] {
            assert_eq!(safe_name(raw, &real).unwrap(), expected, "raw={raw}");
        }
    }

    #[test]
    fn hidden_and_dot_names() {
        let (_d, real) = tmp_uploads("dots");
        assert_eq!(safe_name(".bashrc", &real).unwrap(), "bashrc");
        for raw in [".", "..", "...", ""] {
            let n = safe_name(raw, &real).unwrap();
            assert!(n.starts_with("file_"), "raw={raw:?} -> {n}");
        }
    }

    #[test]
    fn win32_reserved_names_get_generated_name() {
        let (_d, real) = tmp_uploads("win32");
        for raw in ["CON", "con.txt", "AuX", "nul.md", "COM1", "LPT9", "lpt3.tar.gz"] {
            let n = safe_name(raw, &real).unwrap();
            assert!(n.starts_with("file_"), "raw={raw} -> {n}");
        }
    }

    #[test]
    fn win32_trailing_dot_gets_generated_name() {
        let (_d, real) = tmp_uploads("win32dot");
        for raw in ["foo.", "foo. ", "a.."] {
            let n = safe_name(raw, &real).unwrap();
            assert!(n.starts_with("file_"), "raw={raw} -> {n}");
        }
    }

    #[test]
    fn win32_lookalikes_stay_valid() {
        let (_d, real) = tmp_uploads("win32like");
        for (raw, expected) in [
            ("console.txt", "console.txt"),
            ("COM10", "COM10"),
            ("cone.md", "cone.md"),
            ("auxiliary.txt", "auxiliary.txt"),
        ] {
            assert_eq!(safe_name(raw, &real).unwrap(), expected, "raw={raw}");
        }
    }

    #[test]
    fn win32_names_rejected_in_download_lookup() {
        let (d, real) = tmp_uploads("win32dl");
        for raw in ["CON", "con.txt", "foo.", "sub/COM1"] {
            assert!(download_lookup(raw, &d, &real).is_none(), "raw={raw}");
        }
    }

    #[test]
    fn name_length_capped_at_255() {
        // per-component limit on NTFS/ext4/APFS; whitelist is ASCII so
        // chars == bytes. Applied on every platform (windows-9)
        let (_d, real) = tmp_uploads("cap");
        assert_eq!(safe_name(&"a".repeat(255), &real).unwrap(), "a".repeat(255));
        assert_eq!(safe_name(&"a".repeat(300), &real).unwrap(), "a".repeat(255));
        assert_eq!(component_impl(&"b".repeat(300), true).unwrap(), "b".repeat(255));
    }

    #[test]
    fn containment_ignores_verbatim_prefix_and_separators() {
        // Windows canonicalize returns \\?\-prefixed paths on one side but
        // not necessarily the other; comparison must normalize both
        // (windows-6). Synthetic paths so this runs on any OS.
        let root = Path::new(r"\\?\C:\uploads");
        assert!(path_starts_with(Path::new(r"\\?\C:\uploads\f.txt"), root));
        assert!(path_starts_with(Path::new(r"C:\uploads/f.txt"), root));
        assert!(path_starts_with(Path::new(r"C:/uploads/f.txt"), root));
        assert!(!path_starts_with(Path::new(r"\\?\C:\etc\passwd"), root));
        assert!(!path_starts_with(Path::new(r"\\?\D:\uploads"), root));
        // a sibling whose name merely starts with the root's last component
        assert!(!path_starts_with(Path::new(r"\\?\C:\uploads2\x"), root));
        // unix paths unaffected
        assert!(path_starts_with(Path::new("/a/b/c"), Path::new("/a/b")));
        assert!(!path_starts_with(Path::new("/a/bc"), Path::new("/a/b")));
    }

    #[test]
    fn control_and_unsafe_chars() {
        let (_d, real) = tmp_uploads("chars");
        assert_eq!(safe_name("na\u{0}me\u{7}.txt", &real).unwrap(), "name.txt");
        assert_eq!(safe_name("run\r\nsh", &real).unwrap(), "runsh");
        assert_eq!(safe_name("héü&$;ls.txt", &real).unwrap(), "h_____ls.txt");
        assert_eq!(safe_name("it's;rm -rf", &real).unwrap(), "it_s_rm -rf");
    }

    #[test]
    fn existing_file_gets_timestamp_suffix() {
        let (d, real) = tmp_uploads("exists");
        fs::write(d.join("exists.txt"), b"").unwrap();
        let n = safe_name("exists.txt", &real).unwrap();
        assert!(n.starts_with("exists_") && n.ends_with(".txt"), "got {n}");
        assert_ne!(n, "exists.txt");
        assert!(d.join("exists.txt").exists());
    }

    #[test]
    fn taken_timestamp_suffix_gets_unique_name() {
        // two same-name uploads within the same second must not collide:
        // occupy both the plain name and the first timestamped candidate
        let (d, real) = tmp_uploads("exists2");
        fs::write(d.join("exists.txt"), b"").unwrap();
        let first = safe_name("exists.txt", &real).unwrap();
        fs::write(d.join(&first), b"").unwrap();
        let second = safe_name("exists.txt", &real).unwrap();
        assert_ne!(first, second);
        assert!(second.starts_with("exists_") && second.ends_with(".txt"), "got {second}");
        // the returned name must be free, and the earlier files untouched
        assert!(!d.join(&second).exists());
        assert!(d.join("exists.txt").exists());
        assert!(d.join(&first).exists());
    }

    #[test]
    fn save_unique_clean_save_leaves_no_temp() {
        let (d, real) = tmp_uploads("clean");
        let name = save_unique("clean.bin", b"abc", &real).unwrap();
        assert_eq!(name.as_deref(), Some("clean.bin"));
        let mut names: Vec<_> = fs::read_dir(&d)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        assert_eq!(names, vec!["clean.bin".to_string()]);
        assert_eq!(fs::read(d.join("clean.bin")).unwrap(), b"abc");
    }

    #[test]
    fn save_unique_same_name_rerolls_and_keeps_both() {
        let (d, real) = tmp_uploads("reroll");
        let a = save_unique("doc.bin", b"one", &real).unwrap().unwrap();
        let b = save_unique("doc.bin", b"two", &real).unwrap().unwrap();
        assert_ne!(a, b);
        assert_eq!(fs::read(d.join(&a)).unwrap(), b"one");
        assert_eq!(fs::read(d.join(&b)).unwrap(), b"two");
    }

    #[test]
    fn publish_with_existing_target_is_name_taken() {
        // hard_link fails AlreadyExists -> Ok(false): re-roll, not an error
        let (d, real) = tmp_uploads("taken");
        fs::write(d.join("t.bin"), b"old").unwrap();
        let tmp = stage_temp(&real, b"new").unwrap();
        assert!(!publish_with(&tmp, &real.join("t.bin"), &[]).unwrap());
        assert_eq!(fs::read(d.join("t.bin")).unwrap(), b"old");
        drop_temp_with(&tmp, &[]).unwrap();
    }

    #[test]
    fn rename_outcome_maps_kinds() {
        assert!(rename_outcome(Ok(())).unwrap());
        assert!(!rename_outcome(Err(std::io::Error::from(ErrorKind::AlreadyExists))).unwrap());
        // a lock is a real failure, never a silent re-roll
        assert_eq!(
            rename_outcome(Err(std::io::Error::from(ErrorKind::PermissionDenied)))
                .unwrap_err()
                .kind(),
            ErrorKind::PermissionDenied
        );
    }

    #[test]
    #[cfg(any(
        all(target_os = "linux", target_arch = "x86_64"),
        all(target_os = "linux", target_arch = "aarch64"),
        target_os = "windows"
    ))]
    fn rename_noreplace_publishes_and_refuses() {
        // the real platform no-replace rename, un-mocked (renameat2 on
        // Linux, MoveFileExW flags-0 on Windows)
        let (d, real) = tmp_uploads("noreplace");
        let tmp = stage_temp(&real, b"nr").unwrap();
        assert_eq!(
            rename_noreplace_with(&tmp, &real.join("nr.bin"), &[]).unwrap(),
            Some(true)
        );
        assert_eq!(fs::read(d.join("nr.bin")).unwrap(), b"nr");
        // a taken name is refused, never replaced
        let tmp2 = stage_temp(&real, b"other").unwrap();
        assert_eq!(
            rename_noreplace_with(&tmp2, &real.join("nr.bin"), &[]).unwrap(),
            Some(false)
        );
        assert_eq!(fs::read(d.join("nr.bin")).unwrap(), b"nr");
        drop_temp_with(&tmp2, &[]).unwrap();
    }

    #[test]
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    fn rename_noreplace_unsupported_here() {
        // e.g. macOS: no no-replace rename reachable without a new
        // crate, the checked rename remains the fallback
        let (d, real) = tmp_uploads("nrsup");
        let tmp = stage_temp(&real, b"x").unwrap();
        assert_eq!(
            rename_noreplace_with(&tmp, &real.join("x.bin"), &[]).unwrap(),
            None
        );
        drop_temp_with(&tmp, &[]).unwrap();
    }

    #[test]
    #[cfg(all(target_os = "linux", any(target_arch = "x86_64", target_arch = "aarch64")))]
    fn renameat2_errno_mapping() {
        assert_eq!(linux_rename::map_errno(17).unwrap(), Some(false)); // EEXIST: re-roll
        assert_eq!(linux_rename::map_errno(22).unwrap(), None); // EINVAL (e.g. vfat)
        assert_eq!(linux_rename::map_errno(38).unwrap(), None); // ENOSYS (old kernel)
        assert_eq!(linux_rename::map_errno(95).unwrap(), None); // EOPNOTSUPP
        // transient locks are retried by the caller, then fail as 500
        assert_eq!(
            linux_rename::map_errno(13).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        ); // EACCES
        assert_eq!(
            linux_rename::map_errno(1).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        ); // EPERM
        // a real failure (disk full) propagates with its errno intact
        assert_eq!(linux_rename::map_errno(28).unwrap_err().raw_os_error(), Some(28));
    }

    #[test]
    #[cfg(target_os = "windows")]
    fn move_file_error_mapping() {
        assert_eq!(win_rename::map_win_error(183).unwrap(), Some(false)); // ERROR_ALREADY_EXISTS
        assert_eq!(win_rename::map_win_error(80).unwrap(), Some(false)); // ERROR_FILE_EXISTS
        assert_eq!(
            win_rename::map_win_error(32).unwrap_err().kind(),
            ErrorKind::PermissionDenied
        ); // ERROR_SHARING_VIOLATION: retried, then 500
        assert_eq!(
            win_rename::map_win_error(5).unwrap_err().raw_os_error(),
            Some(5)
        ); // ERROR_ACCESS_DENIED: a real failure
    }

    #[test]
    fn retry_on_bounded_for_persistent_lock() {
        let mut calls = 0;
        let r: std::io::Result<()> = retry_on(
            &[Duration::ZERO, Duration::ZERO],
            |e| e.kind() == ErrorKind::PermissionDenied,
            || {
                calls += 1;
                Err(std::io::Error::from(ErrorKind::PermissionDenied))
            },
        );
        assert_eq!(r.unwrap_err().kind(), ErrorKind::PermissionDenied);
        assert_eq!(calls, 3); // 1 attempt + 2 retries, then stop
    }

    #[test]
    fn retry_on_recovers_after_transient_lock() {
        let mut calls = 0;
        let r = retry_on(
            &[Duration::ZERO],
            |e| e.kind() == ErrorKind::PermissionDenied,
            || {
                calls += 1;
                if calls == 1 {
                    Err(std::io::Error::from(ErrorKind::PermissionDenied))
                } else {
                    Ok(7)
                }
            },
        );
        assert_eq!(r.unwrap(), 7);
        assert_eq!(calls, 2);
    }

    #[test]
    fn retry_on_skips_non_retryable() {
        let mut calls = 0;
        let r: std::io::Result<()> = retry_on(
            &[Duration::ZERO, Duration::ZERO],
            |e| e.kind() == ErrorKind::PermissionDenied,
            || {
                calls += 1;
                Err(std::io::Error::from(ErrorKind::NotFound))
            },
        );
        assert!(r.is_err());
        assert_eq!(calls, 1);
    }

    #[test]
    fn drop_temp_missing_file_is_ok() {
        let (d, _real) = tmp_uploads("gone");
        assert!(drop_temp_with(&d.join(".landir_tmp_none"), &[]).is_ok());
    }

    #[cfg(unix)]
    #[test]
    fn symlink_escape_rejected() {
        // defense in depth (SPEC rule 1): a symlink planted inside the
        // uploads dir must not make safe_name/download_lookup resolve
        // outside it — this is the containment branch's whole purpose
        let (d, real) = tmp_uploads("symlink");
        std::os::unix::fs::symlink("/etc/passwd", d.join("evil")).unwrap();
        assert!(safe_name("evil", &real).is_none());
        assert!(download_lookup("evil", &d, &real).is_none());
        // a dangling symlink is rejected too (never written through)
        std::os::unix::fs::symlink("/nonexistent-target-xyz", d.join("dangling")).unwrap();
        assert!(safe_name("dangling", &real).is_none());
    }

    #[test]
    fn raw_variants_skip_percent_decoding() {
        // sealed endpoints carry the path verbatim inside the envelope:
        // "100%20off" must NOT be decoded to "100 off" (plaintext routes do)
        assert_eq!(safe_path_component("100%20off").as_deref(), Some("100 off"));
        assert!(safe_path_component_raw("100%20off").is_none()); // '%' not whitelisted
        assert_eq!(safe_path_component_raw("plain dir").as_deref(), Some("plain dir"));
        let (d, real) = tmp_uploads("raw");
        fs::write(d.join("100%20off.txt"), b"").unwrap();
        assert!(download_lookup("100%20off.txt", &d, &real).is_none()); // decodes to "100 off.txt"
        assert!(download_lookup_raw("100%20off.txt", &d, &real).is_none()); // '%' rejected verbatim
        fs::write(d.join("plain.txt"), b"").unwrap();
        assert!(download_lookup_raw("plain.txt", &d, &real).is_some());
        assert!(download_lookup_raw("../plain.txt", &d, &real).is_none());
    }

    #[test]
    fn download_lookup_cases() {
        let (d, real) = tmp_uploads("lookup");
        fs::write(d.join("good file (1) [x].txt"), b"").unwrap();
        fs::create_dir(d.join("sub")).unwrap();
        let found = download_lookup("good%20file%20(1)%20%5Bx%5D.txt", &d, &real).unwrap();
        assert_eq!(
            found.file_name().unwrap().to_string_lossy(),
            "good file (1) [x].txt"
        );
        for raw in [
            "sub",
            "sub/",
            ".bashrc",
            "..",
            "../../etc/passwd",
            "%2e%2e/etc/passwd",
            "nope.txt",
            "",
            "a/b.txt",
            "na\u{0}me.txt",
        ] {
            assert!(download_lookup(raw, &d, &real).is_none(), "raw={raw:?}");
        }
    }
}
