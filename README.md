# Ignition

Ignition is Airscrape's vendored V8 sandbox toolkit. It runs JavaScript sensor
scripts headlessly in a V8 realm and exposes a small sidecar protocol plus
generated Python bindings.

It is based on the MIT-licensed web-re-toolkit (see `LICENSE`).

## Build the sidecar

```bash
cargo build --release -p ignition-clientd --no-default-features --features target-sensor
```

The release binary is `target/release/ignition`. Point `IGNITION_BINARY` at it
or place it under `packages/ignition/src/ignition/bin/<triple>/ignition`.
