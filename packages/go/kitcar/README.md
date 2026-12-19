# kitcar

Go client for the [kitcar sidecar protocol](https://wvanelteren.github.io/kitcar/reference/protocol/). It spawns a `kitcar` binary, speaks the length-prefixed frame protocol over its stdin and stdout, and exposes sessions and ops as typed Go calls.

Generated client packages depend on this one. Use it directly to drive a binary that has no generated package, or several targets from one process.

## Install

```
go get github.com/wvanelteren/kitcar/packages/go/kitcar
```

## Usage

```go
ctx := context.Background()

sc, err := kitcar.Connect(ctx, kitcar.Options{
	Binary:           "/path/to/kitcar",
	ExpectSchemaHash: "0f3a9c2b1d4e5f60",
})
if err != nil {
	log.Fatal(err)
}
defer sc.Close()

sess, err := sc.Open(ctx, "example", map[string]any{"headless": true})
if err != nil {
	log.Fatal(err)
}
defer sess.Close(ctx)

var solved struct {
	Body string `json:"body"`
}
err = sess.Call(ctx, "solve", map[string]any{"url": "https://acme.example/"}, &solved)
if err != nil {
	if kitcar.IsKind(err, kitcar.KindBlocked) {
		log.Println("challenged, retry later")
	}
	log.Fatal(err)
}
fmt.Println(solved.Body)
```

## Events

Events are correlated by call id and delivered to one callback for the whole connection:

```go
sc, err := kitcar.Connect(ctx, kitcar.Options{
	Binary: "/path/to/kitcar",
	OnEvent: func(id uint64, event string, data json.RawMessage) {
		log.Printf("call %d %s %s", id, event, data)
	},
})
```

The callback runs on the reader goroutine, so keep it short and do not call back into the sidecar from it.

## Deadlines and cancellation

The context deadline travels on the wire, so the sidecar stops the work rather than the caller abandoning the call. A context that expires yields `KindTimeout`, one that is cancelled yields `KindCancelled`, and both send a cancel frame.

```go
ctx, cancel := context.WithTimeout(ctx, 20*time.Second)
defer cancel()
```

## Sidecar output

The sidecar writes its log to its own stderr, which is discarded by default so a library does not print into a host process. Set `Options.Stderr` to `os.Stderr` to see it. `KITCAR_STDERR=inherit` or `KITCAR_STDERR=ignore` overrides that field, which is the way to turn the log on in a deployed binary without touching code.

## Binary resolution

Set `KITCAR_BINARY` to an absolute path to skip the download cache and hash check. Without it, `ResolveBinary` looks in `KITCAR_CACHE_DIR` (or `XDG_CACHE_HOME`/`~/.cache`/`%LOCALAPPDATA%` depending on platform) under `bin/<version>/<triple>/kitcar`, downloading and verifying against the given SHA256 when a `BinarySpec.URL` is set.

## Errors

Every failure is a `*kitcar.Error` with a stable `Kind`. Branch on it with `kitcar.IsKind`:

| kind | meaning | retryable by default |
| --- | --- | --- |
| `bad_input` | parameters failed validation | no |
| `unsupported` | no such op, target or option in this build | no |
| `target_drift` | the shipped script no longer matches what the client expects | no |
| `blocked` | the service answered with a challenge or a block | yes |
| `timeout` | the deadline passed | yes |
| `cancelled` | the caller cancelled the context | no |
| `resource` | something the client needs is missing or exhausted | yes |
| `protocol` | malformed frame, envelope or version mismatch | no |
| `internal` | unclassified | no |

`err.Retryable` reflects what the host sent for that specific failure and can differ from the table.

## Diagnostics

A failed call writes a report and puts its path in the error detail. `KITCAR_DIAG=always` records every call, `KITCAR_DIAG=off` records none, and a `diag` call with `{"write": true, "events": true}` writes one on demand.

