#!/bin/bash

set -euo pipefail

BOOTUPD_DIR="/usr/lib/efi"
DISTRO="fedora"

GRUB_NAME=""
GRUB_VERSION=""

get_distro () {
    (source /etc/os-release && echo "$ID")
}

query_grub_owner() {
    local grub_bin
    grub_bin=$(command -v grub2-install || command -v grub-install)
    /usr/lib/bootupd/packagesystem/qwery-owner "$grub_bin"
}

check_bootupd() {
    local bootupd_bin
    bootupd_bin=$(command -v bootupctl)
    if [[ -z "$bootupd_bin" ]]; then
        echo "Bootupd is not installed skipping..."
        exit 0
    fi
}

setup_directory() {
    mkdir -p /usr/lib/efi/
}

check_bootupd
