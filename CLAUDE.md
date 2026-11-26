# Development rules

Read [README.md](README.md) before making changes. Follow the upstream
[code-quality standard] and [project Rust guide], plus the
[Google Rust Style Guide], [Rust Style Guide], and [Rust API Guidelines].
Use the upstream [Markdown style guide] for documentation.

- Keep the command synchronous and dependency-free unless a concrete need
  justifies a change. Do not spawn shell commands to obtain system information.
- Keep system collection separate from terminal formatting. Do not add a
  framework, plugin interface, cache, global state, or unnecessary abstraction.
- Confine Windows FFI to `src/windows.rs`. Verify ABI layouts and document the
  safety invariant of every unsafe operation.
- Treat missing and malformed OS information explicitly. Do not invent values.
  Sanitize external text before it reaches the terminal.
- Add behavior-oriented tests for new parsing, formatting, and error cases.
- Run the checks in the README on both platforms before claiming validation.
  Report any checks that could not be executed.

[code-quality standard]: https://github.com/estyseesghosts/style-guides/blob/master/README.md
[project Rust guide]: https://github.com/estyseesghosts/style-guides/blob/master/rust-style-guide.md
[Google Rust Style Guide]: https://google.github.io/styleguide/rustguide.html
[Rust Style Guide]: https://doc.rust-lang.org/style-guide/
[Rust API Guidelines]: https://rust-lang.github.io/api-guidelines/
[Markdown style guide]: https://github.com/estyseesghosts/style-guides/blob/master/markdown-style-guide.md
