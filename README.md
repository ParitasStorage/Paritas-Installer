<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/brand/logo-dark.svg">
    <img src="docs/brand/logo-light.svg" alt="Paritas Installer" height="64">
  </picture>
</h1>

Makes the USB drive a [Paritas OS](https://github.com/ParitasStorage/ParitasOS)
server starts from, on Windows, Linux and macOS. One file, nothing to install.

> **New to Paritas?** Start at
> **[ParitasOS](https://github.com/ParitasStorage/ParitasOS#getting-started)**,
> the main project: what it is, what it needs, and what to do once the drive
> is made. This repository is only the program that makes the drive.

![The window: type, version and USB drive, then Next](docs/window.png)

## Getting started

1. **Download it** from the [releases page](https://github.com/ParitasStorage/Paritas-Installer/releases):

   | Your computer | File |
   | --- | --- |
   | Windows 10 or 11 | `Paritas-Installer-<version>-windows-x64.exe` |
   | macOS 11 or later | `Paritas-Installer-<version>-macos.zip` |
   | Linux (x86-64) | `Paritas-Installer-<version>-linux-x64.tar.gz` |

2. **Start it.** It is not signed by a company the system knows yet, so the
   first time:
   - *Windows* says "Windows protected your PC": **More info**, then **Run
     anyway**.
   - *macOS* refuses: open **System Settings › Privacy & Security** and
     choose **Open Anyway**.
   - *Linux*: unpack it and run `./paritas-installer`.
3. **Choose** what the drive is for, the version, and a USB drive of 8 GB or more (16 GB with
   version 0.1.0-rc.1 of this program). Everything on the drive is erased.

   **Until Paritas OS 1.0.0, tick *Show development versions*** in the list of versions: every
   release before it is a test version, and is not listed otherwise. Later, the newest finished one
   is chosen already.
4. Put the drive in your server and start from it.

## Fresh Install or Recovery Drive

**Fresh Install** is for a new server. You choose its password, and can give
it a name, a time zone and an SSH key; everything else is set on its web
page, `https://<name>.local`, where you log in with that password. It is
also root's, on the server's own screen. Only its hashes are put on the
drive, and nobody on your network can choose one before you.

**Recovery Drive** is for a server whose USB drive is lost or failing. The
array and its files are on the server's disks and are not touched; what was
on the drive is the server's settings, and they come back one of two ways:

- **On the array** (the easiest): the server keeps backups of its settings
  on its disks. At its first start from the new drive it finds the newest,
  puts it on the drive, and restarts by itself. Leave it for a few minutes,
  and do not choose a password on its web page before it has restarted: that
  tells it that you are setting it up afresh.
- **In a backup file**: one you downloaded from *Settings › Boot Disk* on
  the server's web page (or made with `paritas system backup`). It is put on
  the drive as it is made, passwords and all, so keep both safe.

## What it does to be safe

- A release is written only if the Paritas project signed it, whether it was
  downloaded or chosen as a file, and every file must match the signed list.
- Only USB drives and memory cards are offered, never the disk your system
  runs from, and one larger than 300 GB comes with a warning.
- The window runs without special rights. Only the writing asks for an
  administrator, and does nothing else.
- The whole drive is read back and compared at the end.
- It asks GitHub for the versions there are, and tells you when there is a newer one of itself. It
  sends nothing of yours.

## Building it

With [Rust](https://rustup.rs): `cargo run --release`. See
[CONTRIBUTING.md](CONTRIBUTING.md), and [AGENTS.md](AGENTS.md) for how it is laid out and tested.

[GPL-3.0](LICENSE)
