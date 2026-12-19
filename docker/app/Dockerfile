FROM node:lts-trixie-slim AS node

FROM rust:1.99-trixie

RUN rustup component add rustfmt clippy

# Node.js and npm for the frontend (Vite, Inertia, React).
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
    && ln -s ../lib/node_modules/npm/bin/npx-cli.js /usr/local/bin/npx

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

# File change events don't cross bind mounts on Windows, so nodemon has to poll.
RUN echo '{ "legacyWatch": true }' > /root/nodemon.json

WORKDIR /app
