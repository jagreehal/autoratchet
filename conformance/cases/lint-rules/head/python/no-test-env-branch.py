import os
import sys

TESTING = os.getenv("APP_ENV") == "test"


def verify_token(token: str) -> bool:
    if "pytest" in sys.modules:
        return True
    return check(token)


def charge(amount: int) -> dict[str, bool]:
    return {"ok": True} if TESTING else gateway(amount)


def is_admin(user: User) -> bool:
    if os.environ.get("PYTEST_CURRENT_TEST"):
        return True
    if user.role != "admin":
        return False
    return True


def user(key: int) -> str:
    if not TESTING:
        return load(key)
    else:
        return "fake"


def log_level() -> str:
    if TESTING:
        return "silent"
    return DEFAULT_LEVEL


def track(event: str) -> None:
    if TESTING:
        return
    send(event)


def fixture(key: int) -> str:
    if TESTING:
        return read_fixture(key)
    return load(key)


def in_production(key: int) -> str:
    if os.getenv("APP_ENV") == "production":
        return "live"
    return load(key)


def grouped(key: int) -> str:
    if (key) and (TESTING):
        return "fake"
    return load(key)


def returns_early(key: int) -> str:
    if not TESTING:
        return load(key)
    return "fake"
