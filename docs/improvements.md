# Areas for improvement: Paritas Installer

A running list of things noticed that should be improved later. Each entry
says what was seen and why it matters. Remove an entry when it is done. The
lists of the system it installs are in
[ParitasOS](https://github.com/ParitasStorage/ParitasOS/blob/main/docs/improvements.md)
and [Paritas](https://github.com/ParitasStorage/Paritas/blob/main/docs/improvements.md).

## Priorities

First pass 2026-12-21.

It is published with Paritas OS 1.0.0, when the repositories become public.

**Before 1.0.0:** *No real drive was written yet*, then *The
release workflow has not run*.

**Soon after:** *The programs are not signed*, *A drive is not checked in
CI*, *No update of a drive that keeps its settings*.

## Entries

- **No real drive was written yet** (added 2026-12-21). What it writes was
  checked in image files, by `fsck.fat` and `sfdisk` and by starting
  virtual machines from them, and drives are listed on Windows and Linux.
  But opening a real one, the system's question for an administrator,
  taking the drive from Explorer or a file manager, and cancelling half way
  were not tried on any system; on macOS nothing but the build and the
  tests was.
- **The release workflow has not run** (added 2026-12-21): the programs it
  packs, the macOS app among them, were not downloaded and started.
- **It needs ParitasOS to be public**, which it will be with 1.0.0. It reads that repository's releases
  without a token; until then only *Use a File…* works, and the list says
  that no versions are published.
- **The programs are not signed.** Windows (SmartScreen) and macOS
  (Gatekeeper) warn before the first start, and the README has to say how
  to go on. A code-signing certificate and an Apple developer account cost
  money every year.
- **A drive is not checked in CI.** `tools/check-image.sh` needs a signed
  release; with a small one made and signed for the test, every change
  could write an image and check it.
- **No update of a drive that keeps its settings.** Only `paritas-usb
  update`, on Linux, does that, for a server that no longer starts.
- **It does not look for its own updates**, so an old one goes on being
  used. The window could say that there is a newer one.
- **x86-64 only on Windows and Linux.** Windows on ARM runs it emulated;
  Linux on ARM does not run it.
- **English only**, and the time zone is typed rather than chosen.
