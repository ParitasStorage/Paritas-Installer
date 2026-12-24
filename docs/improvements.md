# Areas for improvement: Paritas Installer

A running list of things noticed that should be improved later. Each entry
says what was seen and why it matters. Remove an entry when it is done. The
lists of the system it installs are in
[ParitasOS](https://github.com/ParitasStorage/ParitasOS/blob/main/docs/improvements.md)
and [Paritas](https://github.com/ParitasStorage/Paritas/blob/main/docs/improvements.md).

## Priorities

Ranked again 2026-12-23, with the lists of the system it installs: the order of all three is in
[the roadmap](https://github.com/ParitasStorage/ParitasOS/blob/main/docs/roadmap.md).

The repositories are public since 2026-12-24; 0.9.9 is the beta of 1.0.0.

**Before 0.9.9:** *The released programs have not been started*.

**On the day:** *Microsoft Defender quarantined a test build*, if it
happens again.

**For 1.0.0:** *A real drive was written on Windows only*, then *The programs are not signed*.

**After that:** *A drive is not checked in CI*, *No update of a drive that keeps its settings*.

## Entries

- **Microsoft Defender quarantined a test build** (2026-12-22), as
  `Behavior:Win32/Persistence.A!ml`, just as it finished writing a real
  drive. The drive was complete. The program installs nothing that starts by
  itself (no registry entries, tasks or services); which of its actions was
  taken for that is not known. It was a `shots` build, unsigned, which
  worked the window by itself; a build as released wrote the same drive
  the same day without a detection. That is one run on one computer, so
  watch the first release candidate, and sign the program (*The programs are
  not signed*). Never tell people to turn their antivirus off.
- **A real drive was written on Windows only** (2026-12-22): a 32 GB USB
  stick, with the administrator's prompt, taken from Explorer, written and
  read back in under four minutes; then read on Linux, where
  its file system was clean and every file matched the signed list. Not
  tried: a real drive on Linux and macOS, cancelling half way, a drive with
  a file open on it, and a memory card.
- **The released programs have not been started** (the release workflow ran
  2026-12-23, for v0.1.0-rc.1): their checksums match and the macOS app is whole, but
  nobody has opened the files as they are downloaded, on any of the three systems.
- **The programs are not signed.** Windows (SmartScreen) and macOS
  (Gatekeeper) warn before the first start, and the README has to say how
  to go on. A code-signing certificate and an Apple developer account cost
  money every year.
- **A drive is not checked in CI.** `tools/check-image.sh` needs a signed
  release; with a small one made and signed for the test, every change
  could write an image and check it.
- **No update of a drive that keeps its settings.** Only `paritas-usb
  update`, on Linux, does that, for a server that no longer starts.
- **It tells of a newer version, and does not get it** (2026-12-24): a line in the window leads to
  the page to download it from. It cannot say that a version is too old to write a certain Paritas.
- **x86-64 only on Windows and Linux.** Windows on ARM runs it emulated;
  Linux on ARM does not run it.
- **English only**, and the time zone is typed rather than chosen.
