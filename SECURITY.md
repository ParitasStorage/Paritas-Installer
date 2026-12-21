# Security

Paritas Installer writes to drives with an administrator's rights, and what
it writes is what a server trusts. Thank you for taking the time to report a
weakness in it.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem. Report it
privately instead, on GitHub: the repository's **Security** tab, then
**Report a vulnerability**. Only the maintainers see the report.

Please include the version (in the window's corner), your system, what an
attacker needs first, and the steps to show it.

## What to expect

- An answer within 7 days saying whether we can reproduce it.
- A fix in a release as soon as it can be made safely, with you told
  beforehand. Please give us 90 days, or until a release with the fix is out
  if that is sooner, before you publish.
- Credit in the release notes, unless you would rather not be named.

This is a small project without a bug bounty.

## What is in scope

This program: what it takes for a Paritas OS release, what it does as an
administrator, which drives it offers and writes to, and how its releases are
built. The system it writes is in
[ParitasOS](https://github.com/ParitasStorage/ParitasOS), with its own
security policy; report there, or here if unsure.
