FROM rust:1.100-alpine AS builder
RUN apk add --no-cache build-base
WORKDIR /src
# gt-core's build script reads the server version from package.json, the one place a release bumps it.
COPY package.json ./
COPY rust ./rust
RUN cargo build --release --locked --manifest-path rust/app/Cargo.toml

FROM alpine:3.25
# The binary is static and carries its own TLS root certificates, so the image needs no runtime packages.
# The cache dir is created owned by gt so it does not depend on the umask at build or run time.
RUN addgroup -S gt && adduser -S -G gt gt && install -d -o gt -g gt -m 0700 /home/gt/.gt-mcp-cache
COPY --from=builder --chmod=755 /src/rust/app/target/release/gt-mcp /usr/local/bin/gt-mcp
USER gt
EXPOSE 3100
# Containers must listen beyond loopback, so the image refuses to start without GT_AUTH_TOKEN.
ENV GT_HTTP_PORT=3100 GT_HTTP_HOST=0.0.0.0 GT_CACHE_DIR=/home/gt/.gt-mcp-cache
# Shell form so the token and port expand at run time; /health stays behind auth.
HEALTHCHECK CMD wget -qO- --header="Authorization: Bearer ${GT_AUTH_TOKEN}" "http://127.0.0.1:${GT_HTTP_PORT}/health" || exit 1
ENTRYPOINT ["gt-mcp"]
