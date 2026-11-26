//! Linux collectors use procfs and os-release, without external processes.

use std::fs;
use std::io;
use std::io::{StdoutLock, Write};
use std::path::Path;

use crate::report;
use crate::report::Color;
use crate::snapshot;
use crate::snapshot::{Memory, Snapshot};

pub(crate) fn collect() -> Snapshot {
    Snapshot {
        user: snapshot::environment("USER").or_else(|| snapshot::environment("LOGNAME")),
        host: read_trimmed("/proc/sys/kernel/hostname")
            .or_else(|| snapshot::environment("HOSTNAME")),
        os: os_name().unwrap_or_else(|| "Linux".to_owned()),
        kernel: read_trimmed("/proc/sys/kernel/osrelease"),
        uptime_seconds: read_trimmed("/proc/uptime").and_then(|text| parse_uptime(&text)),
        memory: read_trimmed("/proc/meminfo").and_then(|text| parse_memory(&text)),
        shell: snapshot::environment("SHELL")
            .and_then(|path| Path::new(&path).file_name()?.to_str().map(str::to_owned)),
        desktop: snapshot::environment("XDG_CURRENT_DESKTOP")
            .or_else(|| snapshot::environment("DESKTOP_SESSION")),
    }
}

pub(crate) fn write_report(
    stdout: &mut StdoutLock<'_>,
    snapshot: &Snapshot,
    allow_color: bool,
) -> io::Result<()> {
    let output = report::render(snapshot, Color::from_enabled(allow_color));
    stdout.write_all(output.as_bytes())?;
    stdout.flush()
}

fn read_trimmed(path: &str) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let text = text.trim();
    if text.is_empty() {
        return None;
    }
    Some(text.to_owned())
}

fn os_name() -> Option<String> {
    // The vendor file is a fallback, not an additional source of fields.
    let text = match fs::read_to_string("/etc/os-release") {
        Ok(text) => text,
        Err(_) => fs::read_to_string("/usr/lib/os-release").ok()?,
    };
    parse_os_name(&text)
}

fn parse_os_name(text: &str) -> Option<String> {
    let mut pretty_name = None;
    let mut name = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        match key {
            "PRETTY_NAME" => pretty_name = parse_release_value(value),
            "NAME" => name = parse_release_value(value),
            _ => {}
        }
    }
    pretty_name.or(name)
}

// os-release uses shell-style quoting, but values must never be evaluated.
fn parse_release_value(value: &str) -> Option<String> {
    let value = value.trim();
    let mut decoded = String::new();
    if value.starts_with('\'') {
        let quoted = value.strip_prefix('\'')?.strip_suffix('\'')?;
        if quoted.contains('\'') {
            return None;
        }
        decoded.push_str(quoted);
    } else {
        let is_quoted = value.starts_with('"');
        let body = if is_quoted {
            value.strip_prefix('"')?.strip_suffix('"')?
        } else {
            value
        };
        let mut characters = body.chars();
        while let Some(character) = characters.next() {
            match character {
                '\\' => {
                    let escaped = characters.next()?;
                    if is_quoted && !matches!(escaped, '"' | '\\' | '$' | '`') {
                        decoded.push('\\');
                    }
                    decoded.push(escaped);
                }
                '"' => return None,
                '\'' if !is_quoted => return None,
                character if !is_quoted && character.is_whitespace() => return None,
                character => decoded.push(character),
            }
        }
    }
    if decoded.trim().is_empty() {
        return None;
    }
    Some(decoded)
}

fn parse_uptime(text: &str) -> Option<u64> {
    let seconds = text.split_whitespace().next()?;
    let whole = if let Some((whole, fraction)) = seconds.split_once('.') {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        whole
    } else {
        seconds
    };
    if whole.is_empty() || !whole.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    whole.parse().ok()
}

fn parse_memory(text: &str) -> Option<Memory> {
    let mut total = None;
    let mut available = None;
    for line in text.lines() {
        if let Some(value) = line.strip_prefix("MemTotal:") {
            total = parse_kibibytes(value);
        } else if let Some(value) = line.strip_prefix("MemAvailable:") {
            available = parse_kibibytes(value);
        }
    }
    Memory::new(total?, available?)
}

fn parse_kibibytes(value: &str) -> Option<u64> {
    let mut parts = value.split_whitespace();
    let amount: u64 = parts.next()?.parse().ok()?;
    if parts.next()? != "kB" || parts.next().is_some() {
        return None;
    }
    amount.checked_mul(1_024)
}

#[cfg(test)]
mod tests {
    use super::{parse_memory, parse_os_name, parse_uptime};

    #[test]
    fn reads_release_names_without_shell_evaluation() {
        assert_eq!(
            parse_os_name("NAME=Linux\nPRETTY_NAME=\"Fedora Linux 43\"\n").as_deref(),
            Some("Fedora Linux 43")
        );
        assert_eq!(
            parse_os_name("NAME='Test OS'\n").as_deref(),
            Some("Test OS")
        );
        assert_eq!(
            parse_os_name("PRETTY_NAME=\"A \\\"B\\\" \\$HOME\"\n").as_deref(),
            Some("A \"B\" $HOME")
        );
        assert_eq!(
            parse_os_name("NAME=Fallback\nPRETTY_NAME=\"bad\n").as_deref(),
            Some("Fallback")
        );
        assert_eq!(parse_os_name("# missing name\n"), None);
    }

    #[test]
    fn rejects_invalid_uptime() {
        assert_eq!(parse_uptime("123.45 678.90"), Some(123));
        assert_eq!(parse_uptime("0.00 0.00"), Some(0));
        assert_eq!(parse_uptime("-1.0"), None);
        assert_eq!(parse_uptime("1.xyz"), None);
        assert_eq!(parse_uptime("18446744073709551616.00"), None);
    }

    #[test]
    fn uses_available_not_free_memory() {
        let memory = parse_memory("MemTotal: 1000 kB\nMemFree: 100 kB\nMemAvailable: 400 kB\n")
            .expect("valid fixture");
        assert_eq!(memory.total_bytes(), 1_024_000);
        assert_eq!(memory.used_bytes(), 614_400);
        assert!(parse_memory("MemTotal: 100 kB\n").is_none());
        assert!(parse_memory("MemTotal: 100 kB\nMemAvailable: 200 kB\n").is_none());
        assert!(parse_memory("MemTotal: 18446744073709551615 kB\nMemAvailable: 1 kB\n").is_none());
        assert!(parse_memory("MemTotal: 100 MB\nMemAvailable: 10 kB\n").is_none());
    }
}
