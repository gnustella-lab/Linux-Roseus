FROM debian:trixie-slim

ENV DEBIAN_FRONTEND=noninteractive

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
		live-build \
		debootstrap \
		cpio \
		apt-utils \
		bzip2 \
		file \
		xorriso \
		squashfs-tools \
		mtools \
		dosfstools \
		syslinux \
		syslinux-common \
		syslinux-utils \
		isolinux \
		grub-common \
		grub-pc-bin \
		grub-efi-amd64-bin \
		gnupg \
		debian-archive-keyring \
		ca-certificates \
		rsync \
		wget \
		git \
		python3-pil \
		python3-yaml \
		xz-utils \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /build
