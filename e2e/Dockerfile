# Built with the repository root as the context, so the workspace is available.
FROM docker.io/library/rust:alpine AS build
RUN apk add --no-cache musl-dev
WORKDIR /src
COPY . .
# One binary per feature combination. Each is named after its features.
RUN set -eu; mkdir /out; \
    for features in none postgres chrono postgres,chrono; do \
        selected="$features"; \
        if [ "$features" = none ]; then selected=""; fi; \
        cargo build --release --package e2e --no-default-features --features "$selected"; \
        cp target/release/e2e "/out/$features"; \
    done

FROM docker.io/library/alpine:3
COPY --from=build /out /e2e
COPY e2e/entrypoint.sh /entrypoint.sh
USER nobody
ENTRYPOINT ["sh", "/entrypoint.sh"]
