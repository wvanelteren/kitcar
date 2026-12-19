from __future__ import annotations

import os
from typing import Any, Callable, Mapping, Optional, Sequence

from .runtime import Session, Sidecar, Unsupported, IgnitionError, connect, current_triple, resolve_binary

from ._meta import BINARY_VERSION, BUNDLE, CLIENT_VERSION, SCHEMA_HASH, SHA256, TARGET
from .types import *
from . import types as _types

def binary_path() -> str:
    if os.environ.get("IGNITION_BINARY"):
        return resolve_binary()

    triple = current_triple()
    digest = SHA256.get(triple)
    if digest is None:
        raise Unsupported("this package ships no binary for " + triple + ", set IGNITION_BINARY to an ignition binary you built")

    return resolve_binary(package_dir=os.path.dirname(__file__), sha256=digest)


class IgnitionClient:
    def __init__(self, sidecar: Sidecar, session: Session, owned: bool = False) -> None:
        self.sidecar = sidecar
        self.session = session
        self.owned = owned
        self._closed = False

    @classmethod
    def open(cls, config: Optional["IgnitionConfig"] = None, binary: Optional[str] = None, args: Sequence[str] = (), env: Optional[Mapping[str, str]] = None, cwd: Optional[str] = None, stderr: str = "ignore", on_event: Optional[Callable[[int, str, dict], None]] = None, check_schema: bool = True, startup_timeout: float = 30.0) -> "IgnitionClient":
        sidecar = connect(
            binary=binary or binary_path(),
            args=args,
            env=env,
            cwd=cwd,
            stderr=stderr,
            on_event=on_event,
            expect_schema_hash=SCHEMA_HASH if check_schema else None,
            startup_timeout=startup_timeout,
        )

        try:
            session = sidecar.open(TARGET, dict(config or {}))
        except BaseException:
            sidecar.close()
            raise

        return cls(sidecar, session, owned=True)

    @classmethod
    def attach(cls, sidecar: Sidecar, config: Optional["IgnitionConfig"] = None) -> "IgnitionClient":
        session = sidecar.open(TARGET, dict(config or {}))
        return cls(sidecar, session, owned=False)

    def info(self, deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Info":
        return self.session.call("info", {}, deadline=deadline, on_event=on_event)

    def discover(self, params: "DiscoverInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Discovered":
        return self.session.call("discover", dict(params), deadline=deadline, on_event=on_event)

    def solve(self, params: "SolveInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Solved":
        return self.session.call("solve", dict(params), deadline=deadline, on_event=on_event)

    def payload(self, params: "PayloadInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Payload":
        return self.session.call("payload", dict(params), deadline=deadline, on_event=on_event)

    def post(self, params: "PostInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Posted":
        return self.session.call("post", dict(params), deadline=deadline, on_event=on_event)

    def request(self, params: "RequestInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Answered":
        return self.session.call("request", dict(params), deadline=deadline, on_event=on_event)

    def relay(self, params: "RelayInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Relayed":
        return self.session.call("relay", dict(params), deadline=deadline, on_event=on_event)

    def page(self, deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "PageState":
        return self.session.call("page", {}, deadline=deadline, on_event=on_event)

    def cookies(self, params: "CookiesInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Cookies":
        return self.session.call("cookies", dict(params), deadline=deadline, on_event=on_event)

    def pow(self, params: "PowInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "PowAnswer":
        return self.session.call("pow", dict(params), deadline=deadline, on_event=on_event)

    def pixel(self, deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Pixel":
        return self.session.call("pixel", {}, deadline=deadline, on_event=on_event)

    def script(self, deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Script":
        return self.session.call("script", {}, deadline=deadline, on_event=on_event)

    def eval(self, params: "EvalInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Evaluated":
        return self.session.call("eval", dict(params), deadline=deadline, on_event=on_event)

    def reset(self, params: "ResetInput", deadline: Optional[float] = None, on_event: Optional[Callable[[int, str, dict], None]] = None) -> "Reset":
        return self.session.call("reset", dict(params), deadline=deadline, on_event=on_event)

    def warmup(self) -> Any:
        return self.session.warmup()

    def health(self) -> Any:
        return self.session.health()

    def metrics(self) -> Any:
        return self.sidecar.metrics()

    def diagnose(self, write: bool = True) -> Any:
        return self.session.call("diag", {"write": write, "events": True})

    def close(self) -> None:
        if self._closed:
            return
        self._closed = True
        try:
            self.session.close()
        finally:
            if self.owned:
                self.sidecar.close()

    def __enter__(self) -> "IgnitionClient":
        return self

    def __exit__(self, exc_type: Any, exc: Any, tb: Any) -> None:
        self.close()


def open_client(config: Optional["IgnitionConfig"] = None, **kwargs: Any) -> IgnitionClient:
    return IgnitionClient.open(config, **kwargs)


__all__ = ["IgnitionClient", "open_client", "binary_path", "IgnitionError", "TARGET", "BUNDLE", "CLIENT_VERSION", "BINARY_VERSION", "SCHEMA_HASH"] + list(_types.__all__)
