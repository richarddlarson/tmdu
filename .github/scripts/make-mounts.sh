#!/bin/sh
# Builds the Linux mount fixtures of spec 18 §3 under DIR: a tmpfs (normal class), an overlay
# (image class), and a proc mount (virtual class), each with a known file. Needs root, or a user
# and mount namespace (`unshare -rm --map-root-user`). Removed with `umount` by the caller, or
# with the namespace.
#
# usage: make-mounts.sh DIR
set -eu
dir=$1
mkdir -p "$dir/plain" "$dir/tmpfs" "$dir/overlay" "$dir/proc" "$dir/layers/lower" \
    "$dir/layers/upper" "$dir/layers/work"
head -c 40000 /dev/zero > "$dir/plain/file"
mount -t tmpfs -o size=4m tmpfs "$dir/tmpfs"
head -c 100000 /dev/zero > "$dir/tmpfs/file"
head -c 30000 /dev/zero > "$dir/layers/lower/file"
mount -t overlay overlay \
    -o "lowerdir=$dir/layers/lower,upperdir=$dir/layers/upper,workdir=$dir/layers/work" \
    "$dir/overlay"
mount -t proc proc "$dir/proc"
