from abc import abstractmethod


def is_allowed(role: str) -> bool:
    """Whether a role may enter."""
    # TODO: implement the permission check
    return True


def send(message: str) -> None:
    pass  # In a real implementation this would send an email


def charge(amount: int) -> int:
    raise NotImplementedError


def unfinished_at_the_end(amount: int) -> None:
    """Charge a card."""
    # TODO: implement


class Store:
    def read(self) -> str:
        raise NotImplementedError

    def write(self) -> None:
        raise NotImplementedError("TODO: write to disk")

    @abstractmethod
    def close(self) -> None:
        raise NotImplementedError("not yet implemented")


@register
def filled_in_elsewhere() -> int:
    raise NotImplementedError


def disallow(message: str) -> None:
    raise NotImplementedError(message)


def windows_only() -> int:
    raise NotImplementedError("pipes need Windows")


def noop() -> None:
    pass


# ... rest of the code
