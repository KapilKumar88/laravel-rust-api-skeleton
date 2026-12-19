FROM rust:1.99-trixie

RUN rustup component add rustfmt clippy

# Restarts the server and queue worker when files change.
RUN CARGO_HTTP_MULTIPLEXING=false cargo install --locked watchexec-cli && rm -rf /usr/local/cargo/registry

# Laravel CLI (installs to ~/.laravel/bin). Not piped into sh, so that a failed
# download stops the build.
ENV PATH="/root/.laravel/bin:${PATH}"
RUN curl -fsSL --retry 3 https://laravel.com/install.sh -o /tmp/install.sh \
    && sh /tmp/install.sh \
    && rm /tmp/install.sh \
    && laravel --version

# Keep build output off the bind mount, which is slow on Windows and macOS.
ENV CARGO_TARGET_DIR=/cargo-target

# Cargo's HTTP/2 multiplexing stalls on Docker Desktop.
ENV CARGO_HTTP_MULTIPLEXING=false

WORKDIR /app
