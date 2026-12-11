import json


def names(path: str) -> list[str]:
    try:
        return json.loads(open(path).read())
    except Exception:  # noqa: BLE001
        return []


def settings(path: str) -> dict[str, str]:
    try:
        return json.loads(open(path).read())
    except:
        return {}


def cached(path: str) -> list[str]:
    try:
        return json.loads(open(path).read())
    except Exception:
        # A broken cache is the same as no cache.
        return []


def missing(path: str) -> list[str]:
    try:
        return json.loads(open(path).read())
    except FileNotFoundError:
        return []


def unknown(path: str) -> list[str] | None:
    try:
        return json.loads(open(path).read())
    except Exception:
        return None
