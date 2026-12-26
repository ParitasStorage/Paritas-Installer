# Working on Paritas Installer

Instructions for anyone, person or AI agent, changing this repository: the
program that makes a bootable USB drive for
[Paritas OS](https://github.com/ParitasStorage/ParitasOS).

## Layout

- `src/ui.rs`: the window (egui). `src/elevate.rs`: the program started
  again as an administrator, which alone writes to a drive.
- `src/job.rs`: what goes on a drive, writing it and reading it back;
  `src/gpt.rs` and `src/fat.rs`: its partition table and file system, made
  here rather than by each system's tools, so that they are the same
  everywhere.
- `src/release.rs`: the releases on GitHub, and checking their signature
  with the keys in `src/release-key.pub`.
- `src/drives.rs`: finding and opening drives, the only part that differs
  between Windows, Linux and macOS.
- `.github/workflows/`: `ci.yml` checks every change on all three,
  `release.yml` builds and publishes a version tag, and `keys.yml` compares
  the release keys with the updater's.

What the drive must hold is Paritas OS' (`docs/os.md` there): the label
`PARITAS`, `EFI/` and `paritas/` from the release, and `config/`. An empty
`config` with a file named `recover` asks the system to restore the newest
backup from the array at its first start.

## Privacy and secrets: on every commit

- **No personal information** in the repository, its history or commit
  metadata: no names, personal email addresses, local paths, host names or
  addresses of anyone's machines, serial numbers. Pictures show made-up
  drives.
- **Commit as the project's GitHub noreply identity.** The pre-commit hooks
  scan for personal information: never bypass them or edit their allowlist.
- Only the release keys' **public** halves are here. Tests make keys of their
  own when they run.

## Rules

- **A drive is erased only after the user confirmed that very drive**, and
  its size is compared again before writing. The system's own disk is never
  offered. Keep both true for every change to `drives.rs`.
- Nothing is written that is not signed by the project. A test build may
  also take a test key (`PARITAS_TEST_RELEASE_KEY` when it is compiled);
  never release one.
- `src/release-key.pub` has the same keys as `crates/paritasd/release-key.pub`
  in [Paritas](https://github.com/ParitasStorage/Paritas), the updater's:
  change both, that one first (`tools/check-keys.sh` compares them). When and
  how is in ParitasOS, `docs/os.md`, "The release keys".
- The helper runs as an administrator: it takes nothing from the window but
  the job, and keeps to that drive.
- Keep it one file with nothing to install.

## Testing

- `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D
  warnings` and `cargo test` must pass on Windows, Linux and macOS.
- Look at every step after changing the window:
  `PARITAS_SHOTS=<folder> cargo run --features shots` saves a picture of
  each.
- Write a whole drive to a file and check it, on Linux:
  `tools/check-image.sh <release.zip>`; then start a virtual machine from it.
  `PARITAS_HASH=<password> cargo test print_hashes -- --ignored --nocapture`
  gives the hashes for a job's `password`.
- Update `DEPENDENCIES.md` with `python3 tools/deps/update-deps.py` after
  any change to `Cargo.toml` or `Cargo.lock`.
- On a real drive set aside for it, and never another:
  `PARITAS_SHOTS=<folder> PARITAS_AUTO='<zip>|<drive>|<its size in bytes>'
  cargo run --features shots` makes a Fresh Install of it through the window
  and the administrator's prompt, and **erases it**.
- The icon, the logos in `docs/brand/` and the pictures in `assets/` are
  drawn by `brand/make.py` in ParitasOS: change them there. The window draws
  the mark itself (`logo` in `src/ui.rs`), after `assets/icon.svg`.

## Releases

Set `version` in `Cargo.toml`, commit, and push the tag `v<version>`; only
when the maintainer asks. Then put a short summary of the changes, in
categories, above "Full Changelog" in the release's notes.
