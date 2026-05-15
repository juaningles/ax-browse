FROM mcr.microsoft.com/devcontainers/rust:1-bullseye

# Install cargo-nextest for faster test runs
RUN cargo install cargo-nextest --locked

# Install insta CLI for snapshot review
RUN cargo install cargo-insta --locked

# Install clippy (included with rustup toolchain, but ensure it's present)
RUN rustup component add clippy rustfmt

# Chromium for Phase 2 headless CDP work
RUN apt-get update && apt-get install -y --no-install-recommends \
    chromium \
    && rm -rf /var/lib/apt/lists/*

ENV CHROMIUM_PATH=/usr/bin/chromium
