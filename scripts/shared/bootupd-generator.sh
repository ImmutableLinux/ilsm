#!/bin/bash

set -euo pipefail

BOOTUPD_DIR="/usr/lib/efi"
DISTRO="fedora"
TMP_DIR="/tmp/bootupd-gen"

GRUB_NAME=""
GRUB_VERSION=""

ARCH_MODULES="backtrace chain tpm usb usbserial_common usbserial_pl2303 usbserial_ftdi usbserial_usbdebug keylayouts at_keyboard"
MODDIR=""
for d in \
    "/usr/lib/grub/x86_64-efi" \
    "/usr/lib/grub2/x86_64-efi" \
    "/usr/share/grub2/x86_64-efi" \
    "/usr/share/grub/x86_64-efi"; do
    if [ -d "$d" ]; then MODDIR="$d"; break; fi
done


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
    bootupd_bin=$(command -v bootupctl || true)
    if [[ -z "$bootupd_bin" ]]; then
        echo "Bootupd is not installed skipping..."
        exit 0
    fi
}

setup_directory() {
    mkdir -p "$BOOTUPD_DIR/$GRUB_NAME/$GRUB_VERSION/EFI/$DISTRO"
    mkdir -p "$TMP_DIR"
}

generate_memdisk() {
    FONT_FILE=""
    for f in /usr/share/grub/unicode.pf2 /usr/share/grub2/unicode.pf2 \
             /boot/grub2/fonts/unicode.pf2 /boot/grub/fonts/unicode.pf2; do
        if [ -f "$f" ]; then FONT_FILE="$f"; break; fi;
    done

    mkdir -p "$TMP_DIR/memdisk/fonts"
    cp "$FONT_FILE" "$TMP_DIR/memdisk/fonts"
    mksquashfs "$TMP_DIR/memdisk" "$TMP_DIR/memdisk.squashfs" -comp lzo -noappend -quiet
}

generate_efi() {
    WANTED_MODULES="all_video boot blscfg btrfs blsuki \
    cat configfile cryptodisk \
    echo ext2 f2fs fat font \
    gcry_rijndael gcry_rsa gcry_serpent gcry_sha256 gcry_twofish gcry_whirlpool \
    gfxmenu gfxterm gzio \
    halt hfsplus http increment iso9660 \
    jpeg loadenv loopback linux lvm luks luks2 \
    memdisk \
    mdraid09 mdraid1x minicmd net \
    normal part_apple part_msdos part_gpt \
    password_pbkdf2 pgp png reboot regexp \
    search search_fs_uuid search_fs_file search_label serial sleep \
    squash4 syslinuxcfg \
    test tftp version video xfs zstd \
    efi_netfs efifwsetup efinet lsefi lsefimmap connectefi bli \
    ${ARCH_MODULES}"

    MODULES=()
    for m in $WANTED_MODULES; do
        if [ -f "$MODDIR/${m}.mod" ]; then
            dup=0
            for have in ${MODULES[@]+"${MODULES[@]}"}; do
                if [ "$have" = "$m" ]; then dup=1; break; fi
            done
            [ "$dup" -eq 0 ] && MODULES+=("$m")
        fi
    done

    generate_memdisk

    if command -v grub2-mkimage >/dev/null 2>&1; then
        MKIMAGE="grub2-mkimage"
    elif command -v grub-mkimage >/dev/null 2>&1; then
        MKIMAGE="grub-mkimage"
    else
        echo "grub mkimage doesnt exist"
        exit 1
    fi

    "$MKIMAGE" -O x86_64-efi -d "$MODDIR" \
        -m "$TMP_DIR/memdisk.squashfs" \
        -p "/EFI/$DISTRO" -o "$TMP_DIR/grubx64.efi" "${MODULES[@]}"

    chmod 0700 "$TMP_DIR/grubx64.efi"
    mv "$TMP_DIR/grubx64.efi" "$BOOTUPD_DIR/$GRUB_NAME/$GRUB_VERSION/EFI/$DISTRO/grubx64.efi"
}

rm -rf "$TMP_DIR"
check_bootupd
DISTRO=$(get_distro)
read -r GRUB_NAME GRUB_VERSION <<< "$(query_grub_owner)"
setup_directory
generate_efi
