//! The log as a file beside `config.toml`, for a player to attach to a bug report: Windows builds
//! print the log nowhere a player can find it. Each start keeps the previous run's log beside the
//! new one, so the log of a run that went wrong survives the restart, and a run that stays in the
//! tray for days starts the file over at its size limit rather than let it grow. The home folder
//! is written as `~`: its path holds the player's user name (`C:\Users\Anna\AppData\…`), and the
//! log is meant to be attached to a public bug report.

use std::borrow::Cow;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};

/// The log of this run.
const LOG: &str = "lootingglass.log";
/// The log of the run before, or of this run before it reached `LIMIT`.
const PREVIOUS: &str = "lootingglass.previous.log";
/// Days of a tray app's ordinary lines; past it the file starts over.
const LIMIT: u64 = 4 * 1024 * 1024;

/// A log file that keeps the one before it, and starts over past `limit` bytes.
struct LogFile {
    dir: PathBuf,
    file: File,
    written: u64,
    limit: u64,
}

impl LogFile {
    /// A fresh log in `dir`, the one there kept as the previous log.
    fn start(dir: &Path, limit: u64) -> io::Result<LogFile> {
        fs::create_dir_all(dir)?;
        Ok(LogFile { dir: dir.into(), file: start_over(dir)?, written: 0, limit })
    }
}

/// Keep the log in `dir` as the previous one and open an empty one in its place.
fn start_over(dir: &Path) -> io::Result<File> {
    match fs::rename(dir.join(LOG), dir.join(PREVIOUS)) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    File::create(dir.join(LOG))
}

impl Write for LogFile {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if is_full(self.written, buf.len() as u64, self.limit) {
            self.file = start_over(&self.dir)?;
            self.written = 0;
        }
        let n = self.file.write(buf)?;
        self.written += n as u64;
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

/// Whether a log `written` bytes long starts over before `incoming` more. One line longer than
/// the limit still goes into a fresh file, rather than put an empty one aside for it.
fn is_full(written: u64, incoming: u64, limit: u64) -> bool {
    written > 0 && written + incoming > limit
}

static FILE: OnceLock<Mutex<LogFile>> = OnceLock::new();

/// Where the logger writes: stderr, and the log file once `start` has opened it, with the home
/// folder hidden in both.
pub struct Output {
    home: Home,
}

impl Default for Output {
    fn default() -> Output {
        Output { home: Home::new(dirs::home_dir().as_deref()) }
    }
}

impl Write for Output {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        // The logger writes each line whole, in one call, so a path can't be split between two.
        let line = std::str::from_utf8(buf).map_or(Cow::Borrowed(buf), |text| match self.home.hide(text) {
            Cow::Borrowed(_) => Cow::Borrowed(buf),
            Cow::Owned(hidden) => Cow::Owned(hidden.into_bytes()),
        });
        // A Windows build has no console; the file is the log there.
        let _ = io::stderr().write_all(&line);
        if let Some(file) = FILE.get() {
            // A thread that panicked mid-line left at most that line torn; the log goes on.
            file.lock().unwrap_or_else(PoisonError::into_inner).write_all(&line)?;
        }
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        let _ = io::stderr().flush();
        match FILE.get() {
            Some(file) => file.lock().unwrap_or_else(PoisonError::into_inner).flush(),
            None => Ok(()),
        }
    }
}

/// The home folder, as it starts the paths in log lines, each with the `~` it's written as: with
/// forward slashes, and on Windows also with backslashes, as Windows writes it (a
/// `file:///C:/Users/Anna/…` URL has forward ones). The separator after it keeps a neighbour such
/// as `/home/annabelle` as it is.
struct Home(Vec<(String, &'static str)>);

impl Home {
    fn new(home: Option<&Path>) -> Home {
        // A home at the root (`HOME=/` for a service) would turn every `/` into `~`.
        let Some(home) = home.filter(|h| h.parent().is_some()) else {
            return Home(Vec::new());
        };
        let home = home.display().to_string();
        let forward = home.replace('\\', "/");
        let mut folders = vec![(format!("{forward}/"), "~/")];
        if forward != home {
            folders.push((format!("{home}\\"), "~\\"));
        }
        Home(folders)
    }

    /// `line` with the home folder written as `~`.
    fn hide<'a>(&self, line: &'a str) -> Cow<'a, str> {
        let mut line = Cow::Borrowed(line);
        for (folder, tilde) in &self.0 {
            if line.contains(folder.as_str()) {
                line = Cow::Owned(line.replace(folder.as_str(), tilde));
            }
        }
        line
    }
}

/// Write the log to a file in `dir` too, from now on. Called once this is the one running copy,
/// so a second start can't put the running copy's log aside.
pub fn start(dir: &Path) {
    match LogFile::start(dir, LIMIT) {
        Ok(file) => {
            let _ = FILE.set(Mutex::new(file));
        }
        Err(e) => log::warn!("can't write the log to {}: {e}", dir.join(LOG).display()),
    }
}

/// The folder the log file is in, as a `file://` URL to open (Settings → About).
pub fn folder_url(dir: &Path) -> String {
    reqwest::Url::from_directory_path(dir).map(String::from).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("lootingglass-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn read(dir: &Path, name: &str) -> String {
        fs::read_to_string(dir.join(name)).unwrap_or_default()
    }

    #[test]
    fn each_start_keeps_the_last_runs_log() {
        let dir = scratch("log-start");
        writeln!(LogFile::start(&dir, 1000).unwrap(), "first run").unwrap();
        writeln!(LogFile::start(&dir, 1000).unwrap(), "second run").unwrap();
        assert_eq!(read(&dir, LOG), "second run\n");
        assert_eq!(read(&dir, PREVIOUS), "first run\n");
        LogFile::start(&dir, 1000).unwrap();
        assert_eq!((read(&dir, LOG).as_str(), read(&dir, PREVIOUS).as_str()), ("", "second run\n"), "only one is kept");
    }

    #[test]
    fn a_full_log_starts_over_and_keeps_the_full_one() {
        let dir = scratch("log-limit");
        let mut log = LogFile::start(&dir, 20).unwrap();
        log.write_all(b"0123456789\n").unwrap();
        log.write_all(b"abcdefgh\n").unwrap();
        assert_eq!(read(&dir, LOG), "0123456789\nabcdefgh\n", "20 bytes is still within the limit");
        log.write_all(b"next\n").unwrap();
        assert_eq!(read(&dir, LOG), "next\n");
        assert_eq!(read(&dir, PREVIOUS), "0123456789\nabcdefgh\n");
    }

    #[test]
    fn a_line_longer_than_the_limit_is_still_written() {
        let dir = scratch("log-long");
        let mut log = LogFile::start(&dir, 4).unwrap();
        log.write_all(b"a long line\n").unwrap();
        assert_eq!(read(&dir, LOG), "a long line\n", "not lost, and no empty file put aside for it");
    }

    #[test]
    fn a_log_starts_over_past_its_limit() {
        assert!(!is_full(10, 10, 20), "exactly at the limit");
        assert!(is_full(10, 11, 20));
        assert!(!is_full(0, 50, 20), "a fresh log takes even a line longer than the limit");
    }

    #[test]
    fn the_home_folder_is_written_as_a_tilde() {
        let home = Home::new(Some(Path::new("/home/anna")));
        assert_eq!(
            home.hide("migrated settings from /home/anna/.config/glimmer/config.toml"),
            "migrated settings from ~/.config/glimmer/config.toml"
        );
        assert_eq!(home.hide("wrote /home/anna/a and /home/anna/b"), "wrote ~/a and ~/b", "every time it's named");
        assert!(matches!(home.hide("search: 5 matches"), Cow::Borrowed(_)), "a line without it is left as it is");
        assert_eq!(home.hide("/home/annabelle/notes.txt"), "/home/annabelle/notes.txt", "only that folder");
    }

    #[test]
    fn a_windows_home_folder_is_hidden_with_either_slash() {
        let home = Home::new(Some(Path::new(r"C:\Users\Anna")));
        assert_eq!(
            home.hide(r"moving C:\Users\Anna\AppData\Local\lootingglass\lootingglass.exe aside"),
            r"moving ~\AppData\Local\lootingglass\lootingglass.exe aside"
        );
        assert_eq!(home.hide("file:///C:/Users/Anna/AppData/Roaming/lootingglass/"), "file:///~/AppData/Roaming/lootingglass/");
    }

    #[test]
    fn a_home_folder_at_the_root_or_unknown_hides_nothing() {
        assert_eq!(Home::new(Some(Path::new("/"))).hide("/usr/bin/lootingglass"), "/usr/bin/lootingglass");
        assert_eq!(Home::new(None).hide("/home/anna"), "/home/anna");
    }

    #[cfg(unix)]
    #[test]
    fn the_folder_opens_as_a_file_url() {
        assert_eq!(folder_url(Path::new("/home/me/.config/lootingglass")), "file:///home/me/.config/lootingglass/");
    }

    #[cfg(windows)]
    #[test]
    fn the_folder_opens_as_a_file_url() {
        assert_eq!(folder_url(Path::new(r"C:\Users\me\AppData\Roaming\lootingglass")), "file:///C:/Users/me/AppData/Roaming/lootingglass/");
    }
}
