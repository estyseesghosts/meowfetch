# meowfetch

A small, cat-themed system information command for Linux and Windows, inspired
by ufetch. It collects a snapshot, prints it, and exits. There are no third-party
crates, subprocesses, network requests, background tasks, or configuration files.

```text
   /\_/\       miso@workstation
  ( o.o )      OS:      Fedora Linux 43
   > ^ <       KERNEL:  6.17.1
  /     \      UPTIME:  2h 14m
 (  | |  )__   MEMORY:  5.2 / 32.0 GiB
  \_m_m_/  )   ARCH:    x86_64
       (___/   SHELL:   bash
               DESKTOP: KDE
```

## Build and install

Use stable Rust 1.70 or later. Windows 10/11 and current Linux distributions
are the intended targets. Linux requires procfs for kernel and memory fields.

```sh
cargo build --release --locked
cargo install --path . --locked
meowfetch
```

The release binary is `target/release/meowfetch` on Linux and
`target\release\meowfetch.exe` on Windows. After installation, ensure Cargo's
bin directory is on `PATH`. The command is the same in PowerShell, Command
Prompt, and Linux shells.

```sh
meowfetch --no-color
meowfetch --help
meowfetch --version
```

Color is automatic for interactive terminals. `--no-color`, a nonempty
`NO_COLOR`, `TERM=dumb`, and redirected stdout disable it. Windows temporarily
requests virtual-terminal processing when needed and restores the original
console mode after writing; unsupported consoles use plain text.

## Information sources and limitations

- Identity comes from the login environment; Linux prefers the kernel hostname.
  It is a display value, not an authentication claim.
- Linux distribution comes from `/etc/os-release` (or `/usr/lib/os-release`
  if the former cannot be read); kernel, uptime, and RAM come from `/proc`.
- Windows uses native `RtlGetVersion`, `GetTickCount64`, and
  `GlobalMemoryStatusEx`. OS is shown as Windows, with the actual kernel build
  on the next line, rather than guessing a product edition from the build.
- Memory is total minus available physical RAM, not total minus free RAM.
  On containerized Linux, procfs may expose host-level rather than cgroup values.
- Architecture is the compiled binary architecture, not a hardware inventory.
- Linux `SHELL` describes the configured login shell, not necessarily the
  currently running shell. Desktop comes from the XDG/session environment.
  These optional fields are omitted when unavailable; Windows does not guess.
- Missing required display values are shown as `unknown`. If no Linux release
  name is readable, the platform name is shown. Invalid measurements are not
  replaced with zero. External text is stripped of terminal control effects.

Package counts, GPU enumeration, CPU benchmarking, themes, and automatic shell
startup changes are intentionally outside the initial scope.

## Source layout

- `src/main.rs`: command-line arguments, output policy, exit status.
- `src/snapshot.rs`: shared data and memory invariants.
- `src/report.rs`: cat artwork, formatting, and terminal text sanitization.
- `src/linux.rs`: Linux information collection and output.
- `src/windows.rs`: Windows information collection and console mode handling;
  the only module containing unsafe code, with documented SDK layouts.
- `tests/cli.rs`: executable-level smoke tests.

## Release tags

Releases use date-and-commit tags in the form `vYY-MM-xxxxxx`, where `YY` and
`MM` come from the commit date and `xxxxxx` is the six-character commit SHA.
The Cargo package version stays fixed because Cargo manifests require semantic
versioning. Pushing a `v*` tag runs the checks, then publishes Windows and Linux
archives with a `SHA256SUMS` file to the matching GitHub release.

## Verification

```sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked
cargo build --release --locked
```

A GitHub Actions matrix runs these checks on Windows and Linux. All checks were
executed locally on Windows 11 and Fedora Linux 44 (WSL2) with stable Rust
1.98.1. The lockfile is a minimal version-3 lockfile for this dependency-free
crate.
