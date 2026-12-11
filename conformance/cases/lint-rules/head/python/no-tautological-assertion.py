import unittest


def test_adds() -> None:
    assert True
    assert 1 + 1 == 2
    assert (add(1, 2) == 4, "adds")
    assert add(1, 2) == 3
    total = add(1, 2)
    assert total == total
    assert False, "unreachable"


class Adds(unittest.TestCase):
    def test_adds(self) -> None:
        self.assertTrue(True)
        self.assertEqual(3, 3)
        self.assertEqual(add(1, 2), 3)
