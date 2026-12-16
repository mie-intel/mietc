# The Linux CI environment for ci/local.sh: what ubuntu-latest has for
# .github/workflows/mietc.yml and web.yml, plus pypy3 and a JDK so the
# Python and Java tests run instead of being skipped.
FROM node:22-bookworm-slim AS node

FROM ubuntu:24.04
ENV DEBIAN_FRONTEND=noninteractive
RUN apt-get update \
 && apt-get install -y --no-install-recommends \
      build-essential g++ gcc python3 pypy3 default-jdk-headless cmake git curl ca-certificates \
 && rm -rf /var/lib/apt/lists/*

# Node 22, as web.yml uses; pnpm comes from web/package.json through corepack.
COPY --from=node /usr/local/bin/node /usr/local/bin/node
COPY --from=node /usr/local/lib/node_modules /usr/local/lib/node_modules
RUN ln -s ../lib/node_modules/corepack/dist/corepack.js /usr/local/bin/corepack \
 && ln -s ../lib/node_modules/npm/bin/npm-cli.js /usr/local/bin/npm \
 && corepack enable
ENV COREPACK_ENABLE_DOWNLOAD_PROMPT=0

# Rust stable, as dtolnay/rust-toolchain@stable installs it.
ENV RUSTUP_HOME=/usr/local/rustup CARGO_HOME=/usr/local/cargo PATH=/usr/local/cargo/bin:$PATH
RUN curl -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal --default-toolchain stable

# Jobs run as a normal user, as on GitHub's runners: as root, permission tests
# (a read-only folder, for one) would pass where they must fail.
RUN useradd -m ci && chown -R ci:ci /usr/local/cargo

WORKDIR /work
