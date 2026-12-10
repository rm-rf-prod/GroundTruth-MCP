//! What a script sees of its process: the repo root, the npm version variables, PATH, the temp
//! directory and today's date, plus the two output streams. Passing them in keeps every script
//! testable without touching the real environment.

use crate::error::JsError;
use std::ffi::OsString;
use std::io::Write;
use std::path::PathBuf;

pub struct Env {
    pub root: PathBuf,
    pub new_version: Option<String>,
    pub old_version: Option<String>,
    /// PATH used to find git, gh and npx.
    pub path: Option<OsString>,
    pub tmpdir: PathBuf,
    /// `new Date().toISOString().slice(0, 10)`: today in UTC.
    pub today: String,
}

impl Env {
    pub fn from_process(root: PathBuf) -> Env {
        let var = |name: &str| std::env::var_os(name).map(|v| v.to_string_lossy().into_owned());
        Env {
            root,
            new_version: var("npm_new_version"),
            old_version: var("npm_old_version"),
            path: std::env::var_os("PATH"),
            tmpdir: std::env::temp_dir(),
            today: utc_date(std::time::SystemTime::now()),
        }
    }
}

/// YYYY-MM-DD of an instant, proleptic Gregorian, UTC.
pub fn utc_date(t: std::time::SystemTime) -> String {
    let secs = match t.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_secs()).unwrap_or(0),
        Err(e) => -i64::try_from(e.duration().as_secs()).unwrap_or(0),
    };
    let z = secs.div_euclid(86_400) + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

pub struct Io<'a> {
    pub out: &'a mut dyn Write,
    pub err: &'a mut dyn Write,
}

impl Io<'_> {
    /// console.log. A closed pipe has nobody to tell, so a failed write is dropped.
    pub fn log(&mut self, line: &str) {
        let _ = writeln!(self.out, "{line}");
    }

    /// console.error.
    pub fn error(&mut self, line: &str) {
        let _ = writeln!(self.err, "{line}");
    }
}

/// How a script ends early: an uncaught exception, or process.exit(code) after its own message.
#[derive(Debug)]
pub enum Fail {
    Js(JsError),
    Exit(i32),
}

impl From<JsError> for Fail {
    fn from(e: JsError) -> Fail {
        Fail::Js(e)
    }
}

pub type Res<T> = Result<T, Fail>;

/// Runs a script body and turns its end into an exit code, printing an uncaught error as Node does.
pub fn finish(io: &mut Io, body: impl FnOnce(&mut Io) -> Res<()>) -> i32 {
    match body(io) {
        Ok(()) => 0,
        Err(Fail::Exit(code)) => code,
        Err(Fail::Js(e)) => {
            io.error(&e.to_string());
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, UNIX_EPOCH};

    #[test]
    fn dates_match_the_calendar() {
        let at = |s: u64| utc_date(UNIX_EPOCH + Duration::from_secs(s));
        assert_eq!(at(0), "1970-01-01");
        assert_eq!(at(951_782_400), "2000-02-29");
        assert_eq!(at(1_700_000_000), "2023-11-14");
        assert_eq!(at(1_798_761_599), "2026-12-31");
        assert_eq!(at(1_798_761_600), "2027-01-01");
    }
}
