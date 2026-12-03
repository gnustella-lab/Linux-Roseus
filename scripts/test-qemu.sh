#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

VERSION="$(cat VERSION)"
ISO="${1:-$ROOT/dist/roseus-${VERSION}-amd64.iso}"

if [ ! -f "$ISO" ]; then
	echo "erro: ISO nao encontrado: $ISO" >&2
	exit 1
fi

if ! command -v qemu-system-x86_64 >/dev/null 2>&1; then
	echo "erro: instale qemu-system-x86 para testar o ISO." >&2
	exit 1
fi

accel=()
if [ -w /dev/kvm ]; then
	accel=(-enable-kvm -cpu host)
fi

exec qemu-system-x86_64 \
	-m 4096 \
	-smp 4 \
	"${accel[@]}" \
	-cdrom "$ISO" \
	-boot d \
	-vga virtio \
	-display gtk \
	-device virtio-net-pci,netdev=net0 \
	-netdev user,id=net0
