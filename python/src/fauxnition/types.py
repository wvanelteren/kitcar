from __future__ import annotations

from typing import Any, Dict, List, Literal, Optional, TypedDict

class FauxnitionConfig(TypedDict, total=False):
    page_url: Optional[str]
    profile: Optional[str]
    random_profile: bool
    random_machine: bool
    proxy: Optional[str]
    fingerprint: Optional[str]
    user_agent: Optional[str]
    wait_ms: int
    init_cost_ms: int
    friction_ms: float
    script_rate: float
    behaviour: bool
    pixel: bool
    keep_payloads: bool
    prelude: Optional[str]
    load_posts_ms: float
    warp: float
    typed: str
    live_xhr: bool
    wire_pace: bool
    rounds: int
    timeout_ms: int
    seed: Optional[int]
    workers: int
    max_attempts: int

class InfoInput(TypedDict):
    pass

class Info(TypedDict):
    target: str
    version: str
    profile: str
    profiles: List[str]
    user_agent: str
    fingerprint: str
    open: bool

class DiscoverInput(TypedDict, total=False):
    url: Optional[str]

class Discovered(TypedDict):
    url: str
    status: int
    protected: bool
    surface: Any
    cookies: Any
    set_cookie: List[str]

class SolveInput(TypedDict, total=False):
    url: Optional[str]
    rounds: Optional[int]
    wait_ms: Optional[int]
    post: Optional[bool]

class SolvedRequired(TypedDict):
    url: str
    posts: Any
    cookies: Any
    challenge: Any
    run: Any

class Solved(SolvedRequired, total=False):
    telemetry: Optional[str]
    payload: Optional[str]
    endpoint: Optional[str]

class PayloadInput(TypedDict, total=False):
    nudge_ms: Optional[int]

class Payload(TypedDict, total=False):
    telemetry: Optional[str]
    payload: Optional[str]
    endpoint: Optional[str]

class PostInput(TypedDict, total=False):
    payload: Optional[str]
    endpoint: Optional[str]
    rounds: Optional[int]

class Posted(TypedDict):
    posts: Any
    cookies: Any

class RequestInputRequired(TypedDict):
    url: str

class RequestInput(RequestInputRequired, total=False):
    method: Optional[str]
    headers: Optional[Dict[str, str]]
    body: Optional[str]
    telemetry: Optional[bool]
    form: Optional[Dict[str, str]]
    json: Optional[Any]
    kind: Optional[str]

class Answered(TypedDict):
    status: int
    url: str
    headers: Any
    body: str
    cookies: Any
    refused: bool

class RelayInputRequired(TypedDict):
    url: str

class RelayInput(RelayInputRequired, total=False):
    method: Optional[str]
    headers: Optional[Any]
    body_b64: Optional[str]

class Relayed(TypedDict):
    status: int
    url: str
    headers: Any
    body_b64: str
    cookies: Any

class PageInput(TypedDict):
    pass

class PageState(TypedDict):
    url: str
    html: str
    fields: Dict[str, str]
    bytes: int

class CookiesInput(TypedDict, total=False):
    set: Optional[str]

class Cookies(TypedDict):
    header: str
    summary: Any
    names: List[str]

class PowInput(TypedDict, total=False):
    abck: Optional[str]
    challenge: Optional[str]
    start_ts: Optional[int]
    rounds: Optional[int]

class PowAnswer(TypedDict):
    challenge: Any
    prefix: str
    nonces: List[str]
    attempts: List[int]
    elapsed_ms: List[int]
    answer: str

class PixelInput(TypedDict):
    pass

class Pixel(TypedDict):
    pixel: Any

class ScriptInput(TypedDict):
    pass

class Script(TypedDict):
    url: str
    bytes: int
    source: str

class EvalInputRequired(TypedDict):
    expression: str

class EvalInput(EvalInputRequired, total=False):
    nudge_ms: Optional[int]

class EvaluatedRequired(TypedDict):
    value: Any

class Evaluated(EvaluatedRequired, total=False):
    error: Optional[str]

class ResetInput(TypedDict, total=False):
    cookies: Optional[bool]

class Reset(TypedDict):
    open: bool

__all__ = ["FauxnitionConfig", "InfoInput", "Info", "DiscoverInput", "Discovered", "SolveInput", "Solved", "PayloadInput", "Payload", "PostInput", "Posted", "RequestInput", "Answered", "RelayInput", "Relayed", "PageInput", "PageState", "CookiesInput", "Cookies", "PowInput", "PowAnswer", "PixelInput", "Pixel", "ScriptInput", "Script", "EvalInput", "Evaluated", "ResetInput", "Reset"]
