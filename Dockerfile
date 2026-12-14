FROM rust:1.100.1-trixie AS builder
ARG TARGETARCH
ENV DX_TELEMETRY_ENABLED=false
RUN apt-get update && apt-get install -y --no-install-recommends pkg-config libssl-dev \
    && rm -rf /var/lib/apt/lists/*
# Official CLI archives require glibc >= 2.39 (provided by Trixie).
RUN case "$TARGETARCH" in \
      amd64) triple=x86_64-unknown-linux-gnu; digest=44c195b7e73951c722ca0a87d6acef2b7ccf2cb7910fbb8cd1f0f7fd9f15cf04 ;; \
      arm64) triple=aarch64-unknown-linux-gnu; digest=be478ffa02973a11dae486f2b08eb303a93a743edbbf86555f8513623a0a8b90 ;; \
      *) echo "Unsupported builder architecture: $TARGETARCH"; exit 1 ;; \
    esac \
    && curl -fL "https://github.com/DioxusLabs/dioxus/releases/download/v0.7.11/dx-$triple.tar.gz" -o /tmp/dx.tar.gz \
    && printf '%s  /tmp/dx.tar.gz\n' "$digest" | sha256sum -c - \
    && tar -xzf /tmp/dx.tar.gz -C /usr/local/bin dx \
    && rm /tmp/dx.tar.gz \
    && dx --version \
    && rustup target add wasm32-unknown-unknown
WORKDIR /app
COPY Cargo.toml Cargo.lock ./
COPY crates ./crates
COPY apps/jauto-web ./apps/jauto-web
COPY apps/jauto-desktop ./apps/jauto-desktop
RUN dx build --web --package jauto-web --release --debug-symbols false --locked

FROM nginx:stable-alpine
COPY nginx.conf /etc/nginx/conf.d/default.conf
COPY --from=builder /app/target/dx/jauto-web/release/web/public /usr/share/nginx/html
EXPOSE 80
HEALTHCHECK --interval=30s --timeout=3s CMD wget -q -O /dev/null http://127.0.0.1/health || exit 1
CMD ["nginx", "-g", "daemon off;"]
