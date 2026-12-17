# Quick Test CLI - Agent Context

## Project overview
- Quick Test CLI: stress testing for competitive programming. Subcommands: `cmp`, `stress`, `check`, `output`, `setup` (`config`/`reset`), `example`.
- Rust, edition 2018, toolchain pinned to **1.91** (`rust-toolchain.toml`). Two binaries (`quicktest`, `qt`) built from `src/main.rs`.
- Key crates: `structopt` (CLI parsing, `Opt::from_args`), `tokio` (`#[tokio::main]`), `failure` + `exitfailure` (errors), `serde_json` (language config), `colored`, `process_control`.
- Docs site: `website/` (Docusaurus 3.9.2, bun 1.3.14 per `.tool-versions`).

## Repository structure
- `src/cli/opt.rs` – structopt enum of subcommands; `src/cli/model/*_command.rs` – per-command arg structs implementing `AdapterCommand` (`traits.rs`).
- `src/controllers/cmd_*_async.rs` – one controller per subcommand (`XController::new(XCommand).run().await`). `cmd_cmp.rs` holds shared `compare_file`.
- `src/language/` – extension → language detection, compile/run command building from JSON config. `src/config/` – default language config (`languages_config.rs`) and load/save of `~/.quicktest/languages.config.json`.
- `src/runner/` – process execution, `StatusResponse`, `StateCounter`. `src/generator/`, `src/file_handler/`, `src/views/` (colored terminal output), `src/error/handle_error.rs`, `src/constants.rs`.
- `tests/cli/<cmd>_subcommand/` – integration tests per language (`cpp.rs`, `cpp_ce.rs`, `cpp_rte.rs`, `cpp_mle.rs`, ...); `tests/util/` – helpers/constants.
- `examples/` – sample programs per language; `website/` – docs; `.github/workflows/`, `.circleci/` – CI.

## Setup and commands
```shell
cargo build
cargo fmt
cargo clippy -- -D warnings
# one-time: point Python at python3 (CI also sets Cpp→g++-12, C→gcc-12 on Ubuntu)
./target/debug/quicktest setup config --label="Language::Python.PROGRAM" --value="python3"
# tests (must be single-threaded; need the debug binary built first)
cargo test cmp_subcommand -- --test-threads 1      # also: stress_, check_, output_, setup_subcommand
# single test
cargo test cmp_target_cpp_correct_cpp_gen_cpp -- --test-threads 1
```
- Tests need real compilers/runtimes (g++, gcc, python3, JDK, Go, kotlin, rustc) installed.
- Website: `cd website && bun install --frozen-lockfile && bun run start` (or `bun run build`).
- No database/migrations.

## Code style and conventions
- Every `.rs` file starts with the MIT license block comment (copy from any existing file).
- Run `cargo fmt`; clippy must pass with `-D warnings`.
- Errors: add a `throw_*_msg(...) -> Result<(), ExitFailure>` helper in `src/error/handle_error.rs`, with a `QTEST_*` context string:
  ```rust
  error.context("QTEST_COMPILER_ERROR")?
  ```
- File names, folders and binary paths live in `src/constants.rs` (`.qt/` cache, `test_cases/`, `#[cfg(windows)]` variants for `.exe`) – reuse constants, don't hardcode.
- Imports use `crate::...` grouped paths.

## Architecture notes
- `main.rs` matches on `Opt`, builds a `*Command` (arg model) and passes it to the matching async controller.
- To add a subcommand: variant in `cli/opt.rs` → model in `cli/model/` → controller in `controllers/` (+ `pub mod` in `controllers/mod.rs`) → arm in `main.rs` → tests in `tests/cli/`.
- `AdapterCommand` getters default to `unreachable!`; implement only those the command uses.
- Languages are data-driven via JSON config; adding a language means touching `src/language/` and `src/config/languages_config.rs`.

## Testing guidelines
- Integration tests only: `assert_cmd` + `predicates`, invoking `./target/debug/quicktest`; helpers in `tests/util/` write sample sources under `target/.code/<folder>` and assert e.g. `stdout(contains("[OK]").count(n))`.
- Follow the per-language file split (`<lang>.rs` for AC, `_ce`/`_rte`/`_mle` for failures), with source snippets in `codes.rs`.
- Register new test modules in the relevant `mod.rs`. Add tests for new behavior.

## Git and PR workflow
- Commits: `type(scope): subject (#PR)`, types seen: `feat`, `fix`, `chore`, `docs`, `housekeeping`. Version bumps are their own commit (`chore: Update Project Version to X`, edits `Cargo.toml`).
- PRs target `main`; use `.github/pull_request_template.md` (summary, type of change, how tested).
- Before a PR run: `cargo fmt`, `cargo build`, `cargo clippy -- -D warnings`, and the subcommand test suites above.
- CI: GitHub Actions (ubuntu/macos/windows) + CircleCI (Rust 1.91). TODO: confirm branch naming (CircleCI filters mention `feature*`, `QT*`, `housekeeping`).

## Boundaries and gotchas
- `src/controllers/legacy/` is not declared in `controllers/mod.rs` (not compiled). Don't build on it. TODO: confirm whether to delete.
- `tests/cli/mod.rs` currently declares check/cmp/output/setup only; `stress_subcommand` is not wired in, so those tests don't run. TODO: confirm intentional.
- Don't commit generated/local files: `target/`, `.qt/`, `test_cases/`, `output/`, `Cargo.lock` (gitignored), `website/build`, `website/node_modules`.
- `setup config`/`reset` and the tests write to `~/.quicktest/languages.config.json` – this changes your real user config.
- `Cargo.toml` `include`/`exclude` restricts crate contents; keep source in `*.rs`.
- README states macOS support is unverified.
- Existing `// TODO` markers (e.g. `get_language.rs`, `cmd_stress_async.rs` "Errors Refactor") are known debt.

## Security and environment
- No environment variables or secrets are used by the project.
- The tool compiles and executes arbitrary user source files via configured commands; be careful when changing command construction in `src/language/` and `src/runner/`.
