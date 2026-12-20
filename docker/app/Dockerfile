FROM rust:1.99-trixie

RUN rustup component add rustfmt clippy

# Restarts the server and queue worker when files change.
RUN CARGO_HTTP_MULTIPLEXING=false cargo install --locked watchexec-cli && rm -rf /usr/local/cargo/registry

# Laravel CLI (installs to ~/.laravel/bin). The installer is pinned by checksum, and it
# verifies the binary it downloads.
ENV PATH="/root/.laravel/bin:${PATH}"
RUN curl -fsSL --retry 3 https://github.com/laravel/cli-releases/releases/download/v0.5.5/laravel-cli-installer.sh -o /tmp/install.sh \
    && echo "9eaa465b09550323f510ce4877a59c8b8c565f0ffb69d72475bebb972428f78f  /tmp/install.sh" | sha256sum -c - \
    && sh /tmp/install.sh \
    && rm /tmp/install.sh \
    && laravel --version

# Keep build output off the bind mount, which is slow on Windows and macOS.
ENV CARGO_TARGET_DIR=/cargo-target

# Cargo's HTTP/2 multiplexing stalls on Docker Desktop.
ENV CARGO_HTTP_MULTIPLEXING=false

WORKDIR /app
