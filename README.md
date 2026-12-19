# Kitcar

Kitcar is Airscrape's vendored V8 sandbox toolkit. It runs JavaScript sensor
scripts headlessly in a V8 realm and exposes a small sidecar protocol plus
generated Python bindings.

It is based on the MIT-licensed web-re-toolkit (see `LICENSE`).

## Build the sidecar

```bash
cargo build --release -p kitcar-clientd --no-default-features --features target-sensor
```

The release binary is `target/release/kitcar`. Point `KITCAR_BINARY` at it
or place it under `packages/kitcar/src/kitcar/bin/<triple>/kitcar`.
