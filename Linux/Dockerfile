# The Linux build and test environment. Ubuntu 22.04 is the oldest target, so binaries built here run on
# every newer target distro (glibc 2.35).
FROM ubuntu:22.04

ARG RUST_VERSION=1.99.1
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update && apt-get install -y --no-install-recommends \
        build-essential ca-certificates curl pkg-config \
        libgtk-4-dev libdbus-1-dev \
        xvfb xauth dbus-x11 rpm \
        desktop-file-utils file librsvg2-common \
    && rm -rf /var/lib/apt/lists/*

# The AppImage tools, for x64 only, since that's the only release build. Each is pinned by version and
# checksum, and unpacked because a container can't mount an AppImage. The dd blanks the AppImage mark in the
# file header, which x64 emulation on an ARM machine refuses to run.
ARG LINUXDEPLOY_VERSION=1-alpha-20251107-1
ARG LINUXDEPLOY_SHA256=c20cd71e3a4e3b80c3483cef793cda3f4e990aca14014d23c544ca3ce1270b4d
ARG APPIMAGETOOL_VERSION=1.9.1
ARG APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
ARG APPIMAGE_RUNTIME_VERSION=20251108
ARG APPIMAGE_RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d
RUN if [ "$(uname -m)" = x86_64 ]; then set -eu; cd /opt; \
        releases=https://github.com; \
        curl -sSfLo linuxdeploy.AppImage "$releases/linuxdeploy/linuxdeploy/releases/download/$LINUXDEPLOY_VERSION/linuxdeploy-x86_64.AppImage"; \
        curl -sSfLo appimagetool.AppImage "$releases/AppImage/appimagetool/releases/download/$APPIMAGETOOL_VERSION/appimagetool-x86_64.AppImage"; \
        curl -sSfLo appimage-runtime "$releases/AppImage/type2-runtime/releases/download/$APPIMAGE_RUNTIME_VERSION/runtime-x86_64"; \
        printf '%s  %s\n' "$LINUXDEPLOY_SHA256" linuxdeploy.AppImage "$APPIMAGETOOL_SHA256" appimagetool.AppImage \
            "$APPIMAGE_RUNTIME_SHA256" appimage-runtime | sha256sum -c; \
        for tool in linuxdeploy appimagetool; do \
            dd if=/dev/zero of="$tool.AppImage" bs=1 seek=8 count=3 conv=notrunc status=none; \
            chmod +x "$tool.AppImage"; "./$tool.AppImage" --appimage-extract >/dev/null; \
            mv squashfs-root "$tool"; rm "$tool.AppImage"; \
        done; \
    fi

ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain ${RUST_VERSION}
