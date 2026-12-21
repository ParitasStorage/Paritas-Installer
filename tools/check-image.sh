#!/bin/bash
# Writes a release to image files, as to a drive, and checks them with the
# system's own tools, on Linux:
#
#   tools/check-image.sh RELEASE.zip
#
# Needs: dosfstools, mtools, fdisk, unzip. For a release signed with a test
# key, set PARITAS_TEST_RELEASE_KEY, as for the build.
set -euo pipefail
PATH=$PATH:/usr/sbin:/sbin
zip=$(realpath "${1:?usage: $0 RELEASE.zip}")
cd "$(dirname "$0")/.."
cargo build --release -q
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
unzip -q "$zip" -d "$work/zip"
job() { # mode hostname
  printf '{"release":"%s","drive":"","drive_bytes":0,"mode":"%s","backup":null,"hostname":"%s","timezone":"","ssh_key":""}' \
    "$zip" "$1" "$2" > "$work/job.json"
}
check() { # GiB, a file that must be there
  img=$work/drive.img
  rm -f "$img"
  target/release/paritas-installer --image "$work/job.json" "$img" "$1"
  sfdisk --verify "$img" | grep -q 'No errors detected' || { sfdisk --verify "$img"; return 1; }
  read -r start size < <(sfdisk -J "$img" | tr -d ' ,"\n' | sed 's/.*start:\([0-9]*\)size:\([0-9]*\).*/\1 \2\n/')
  truncate -s 0 "$work/part"
  # Only what is used is copied: the rest of the image is empty.
  dd if="$img" of="$work/part" bs=1M skip=$((start / 2048)) count=$((size / 2048)) conv=sparse status=none
  fsck.fat -n "$work/part"
  rm -rf "$work/out"
  mkdir "$work/out"
  MTOOLS_SKIP_CHECK=1 mcopy -s -m -n -i "$work/part" ::/ "$work/out"
  diff -r "$work"/zip/paritas-*/EFI "$work/out/EFI"
  diff -r "$work"/zip/paritas-*/paritas "$work/out/paritas"
  test -f "$work/out/$2"
  MTOOLS_SKIP_CHECK=1 mlabel -s -i "$work/part" :: | grep -q PARITAS
  echo "$1 GiB: whole"
}
job Fresh tower
check 15 config/hostname
job Recovery ''
check 58 config/recover
check 300 config/recover
echo "all passed"
