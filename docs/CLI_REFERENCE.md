# Generator CLI reference

Standalone Rust scaffold: only `atto-gen -h/--help` or `--version` as a sole argument; all other requests fail exit 2. Source `cli/src/main.rs`, blob 5a7d1c2adcdbb2d44088452f40ab2920cec5937b.

Operational generator currently belongs to [atto-cli](https://github.com/atto-lang/atto-cli/blob/main/README.md). Documented commands: `atto gen module NAME [--dir DIR]`, `atto gen actor NAME [--dir DIR] [--serial]`; default dir current directory. Both support mutually exclusive `--dry-run` (print exact source; no writes) and `--check` (compare existing regular file; missing/changed exit 2). Normal mode creates one new file and refuses existing files. Managed installation: `atto toolchain install gen` when catalog provides it. Candidate `atto gen schema-ir DOCUMENT --identity IDENTITIES` [#58](https://github.com/atto-lang/atto-cli/pull/58) and checked AI scaffold `--compiler-check` [#60](https://github.com/atto-lang/atto-cli/pull/60) are not main support. Preserve direct/launcher equivalence before standalone registration.

Central recovery: [atto-cli-spec.md #6](https://github.com/atto-lang/atto-cli-spec.md/pull/6). Source inspection only; binaries and CI not executed in this pass. Do not infer release qualification or backend parity.
