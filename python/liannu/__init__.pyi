from dataclasses import dataclass
from typing import Any, List, Literal, Mapping, Optional, Tuple, TypedDict, Union

JsonValue = Union[
    str,
    int,
    bool,
    None,
    List["JsonValue"],
    Tuple["JsonValue", ...],
    Mapping[str, "JsonValue"],
]
JsonObject = dict[str, Any]

class _TimeWindow(TypedDict):
    start: int
    end: int
    unit: Literal["ms", "s", "m", "h", "d"]

@dataclass(frozen=True)
class ModelEnvelope:
    contract_version: Literal["model-envelope/1"]
    model: Literal["mongodb", "elasticsearch", "redis", "milvus", "memcached"]
    product: str
    declared_version: str
    evidence: Literal["static_request", "plan", "runtime_sample", "aggregate"]
    completeness: Literal["complete", "sampled", "unknown"]
    verdict: Literal["PASS", "BLOCKED", "ERROR"]
    payload: JsonValue
    time_window: Optional[_TimeWindow] = ...

    def to_dict(self) -> JsonObject: ...
    def to_json(self) -> str: ...

class BlockedError(Exception):
    report_json: str
    report: JsonObject
    def __init__(self, report_json: str) -> None: ...

class InputError(Exception): ...
class PolicyError(Exception): ...
class EngineError(Exception): ...

class Engine:
    def __init__(self, dialect: str, *, max_depth: int | None = ..., max_length: int | None = ...) -> None: ...
    def check(self, sql: str, policy: Optional[Policy] = ...) -> JsonObject: ...
    def guard(self, sql: str, filter: str, policy: Optional[Policy] = ...) -> JsonObject: ...
    def guard_with_catalog(
        self,
        sql: str,
        filter: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def release_with_catalog(
        self,
        sql: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def advisory(
        self,
        sql: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def analyze(
        self,
        sql: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def lineage(
        self,
        sql: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def catalog(self, sql: str) -> Optional[JsonObject]: ...
    def format(self, sql: str, options: Optional[JsonObject] = ...) -> JsonObject: ...
    def interpret(
        self,
        sql: str,
        policy: Optional[Policy] = ...,
        catalog: Optional[JsonObject] = ...,
    ) -> JsonObject: ...
    def workload(self, input: Union[JsonObject, str]) -> JsonObject: ...
    def explain(self, plan_input: Union[JsonObject, str]) -> JsonObject: ...

class Policy:
    def __init__(self, doc: Optional[Union[JsonObject, str]] = ..., *, dialect: Optional[str] = ...) -> None: ...

def check(
    sql: str,
    dialect: str = ...,
    policy_doc: Optional[JsonObject] = ...,
) -> JsonObject: ...
def guard(
    sql: str,
    filter: str,
    dialect: str = ...,
    policy_doc: Optional[JsonObject] = ...,
) -> JsonObject: ...
def mongo(request: str, product: str, declared_version: str) -> ModelEnvelope: ...
def es(
    request: str,
    product: str,
    declared_version: str,
    targets: Optional[list[str]] = ...,
) -> ModelEnvelope: ...
def redis(request: str, product: str, declared_version: str) -> ModelEnvelope: ...
def milvus(
    request: str,
    endpoint: str,
    product: str,
    declared_version: str,
) -> ModelEnvelope: ...
def memcached(request: str, product: str, declared_version: str) -> ModelEnvelope: ...
def dialects() -> list[JsonObject]: ...
def default_policy_doc(dialect: str) -> JsonObject: ...
def self_check() -> bool: ...
def main(argv: Optional[list[str]] = ...) -> int: ...

__version__: str
CONTRACT_VERSION: str
DEFAULT_MAX_DEPTH: int
DEFAULT_MAX_SQL_LENGTH: int
