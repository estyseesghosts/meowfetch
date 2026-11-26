//! Terminal presentation. All external text is sanitized before rendering.

use std::env;
use std::fmt::Write;

use crate::snapshot::Snapshot;

const CAT: [&str; 7] = [
    r"   /\_/\",
    r"  ( o.o )",
    r"   > ^ <",
    r"  /     \",
    r" (  | |  )__",
    r"  \_m_m_/  )",
    r"       (___/",
];
const ART_WIDTH: usize = 13;
const LABEL_WIDTH: usize = 8;
const ACCENT: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";
const UNKNOWN: &str = "unknown";

#[derive(Clone, Copy)]
pub(crate) enum Color {
    Plain,
    Ansi,
}

impl Color {
    pub(crate) fn from_enabled(enabled: bool) -> Self {
        if enabled {
            Self::Ansi
        } else {
            Self::Plain
        }
    }

    fn codes(self) -> (&'static str, &'static str) {
        match self {
            Self::Plain => ("", ""),
            Self::Ansi => (ACCENT, RESET),
        }
    }
}

pub(crate) fn render(snapshot: &Snapshot, color: Color) -> String {
    let user = snapshot.user.as_deref().unwrap_or(UNKNOWN);
    let host = snapshot.host.as_deref().unwrap_or(UNKNOWN);
    let header = format!("{user}@{host}");
    let uptime = snapshot.uptime_seconds.map(format_uptime);
    let memory = snapshot.memory.as_ref().map(|memory| {
        const BYTES_PER_GIB: f64 = 1_073_741_824.0;
        let used = memory.used_bytes() as f64 / BYTES_PER_GIB;
        let total = memory.total_bytes() as f64 / BYTES_PER_GIB;
        format!("{used:.1} / {total:.1} GiB")
    });
    let mut fields = vec![
        ("OS", snapshot.os.as_str()),
        ("KERNEL", snapshot.kernel.as_deref().unwrap_or(UNKNOWN)),
        ("UPTIME", uptime.as_deref().unwrap_or(UNKNOWN)),
        ("MEMORY", memory.as_deref().unwrap_or(UNKNOWN)),
        ("ARCH", env::consts::ARCH),
    ];
    if let Some(shell) = &snapshot.shell {
        fields.push(("SHELL", shell));
    }
    if let Some(desktop) = &snapshot.desktop {
        fields.push(("DESKTOP", desktop));
    }

    let (accent, reset) = color.codes();
    let mut output = String::new();
    let row_count = CAT.len().max(fields.len() + 1);
    for row in 0..row_count {
        let art = CAT.get(row).copied().unwrap_or("");
        if row == 0 {
            // Writing to a String is infallible.
            let _ = writeln!(
                output,
                "{accent}{art:ART_WIDTH$}{reset}  {accent}{}{reset}",
                sanitize(&header)
            );
        } else if let Some((label, value)) = fields.get(row - 1) {
            let label = format!("{label}:");
            let _ = writeln!(
                output,
                "{accent}{art:ART_WIDTH$}{reset}  {accent}{label:LABEL_WIDTH$}{reset} {}",
                sanitize(value)
            );
        } else {
            let _ = writeln!(output, "{accent}{art}{reset}");
        }
    }
    output
}

fn format_uptime(seconds: u64) -> String {
    let days = seconds / 86_400;
    let hours = (seconds / 3_600) % 24;
    let minutes = (seconds / 60) % 60;
    if days > 0 {
        format!("{days}d {hours}h {minutes}m")
    } else if hours > 0 {
        format!("{hours}h {minutes}m")
    } else if minutes > 0 {
        format!("{minutes}m")
    } else {
        format!("{seconds}s")
    }
}

// A hostname or environment variable must not be able to emit terminal escapes,
// insert new rows, or reorder the surrounding labels using bidi controls.
fn sanitize(value: &str) -> String {
    value
        .chars()
        .map(|character| match character {
            '\u{061c}'
            | '\u{200e}'
            | '\u{200f}'
            | '\u{2028}'..='\u{202e}'
            | '\u{2066}'..='\u{2069}' => '?',
            character if character.is_control() => '?',
            character => character,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::snapshot::{Memory, Snapshot};

    use super::Color;
    use super::{format_uptime, render, sanitize};

    #[test]
    fn formats_uptime_boundaries() {
        assert_eq!(format_uptime(59), "59s");
        assert_eq!(format_uptime(60), "1m");
        assert_eq!(format_uptime(3_599), "59m");
        assert_eq!(format_uptime(3_600), "1h 0m");
        assert_eq!(format_uptime(90_061), "1d 1h 1m");
    }

    #[test]
    fn sanitizes_control_characters() {
        assert_eq!(sanitize("a\x1b[31m\nb\u{202e}"), "a?[31m?b?");
        assert_eq!(sanitize("日本語"), "日本語");
    }

    #[test]
    fn renders_known_and_missing_values_without_ansi() {
        let snapshot = Snapshot {
            user: Some("miso".into()),
            host: Some("box".into()),
            os: "Test OS".into(),
            kernel: None,
            uptime_seconds: Some(60),
            memory: Memory::new(8 * 1_073_741_824, 2 * 1_073_741_824),
            shell: None,
            desktop: Some("KDE".into()),
        };
        let output = render(&snapshot, Color::Plain);
        assert!(output.contains("miso@box"));
        assert!(output.contains("KERNEL:  unknown"));
        assert!(output.contains("6.0 / 8.0 GiB"));
        assert!(output.contains("DESKTOP: KDE"));
        assert!(!output.contains("SHELL:"));
        assert!(!output.contains('\x1b'));
        assert_eq!(output.lines().count(), 7);
        let colored = render(&snapshot, Color::Ansi);
        assert!(colored.contains("\x1b[33m"));
        assert_eq!(
            colored.replace("\x1b[33m", "").replace("\x1b[0m", ""),
            output
        );
    }
}
