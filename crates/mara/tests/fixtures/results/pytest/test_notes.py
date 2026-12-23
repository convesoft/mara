"""What a pytest report can hold. `../pytest.xml` is the report of this run:

pytest 9.2.0 and pytest-rerunfailures, from the directory above `web`:
pytest --rootdir=. --continue-on-collection-errors -o junit_family=xunit1 --junit-xml=pytest.xml web
"""

import unittest

import pytest
from shared import TestStorage, retries

attempts = []


# @mara verifies REQ-FIXTURE
@pytest.fixture
def test_note():
    return "note"


@pytest.fixture
def closing():
    yield
    raise OSError("cannot close")


# @mara verifies REQ-PLAIN
def test_saves(test_note):
    assert test_note


# @mara verifies REQ-TABLE
@pytest.mark.parametrize(
    "text",
    ["a", "[b]::c", ""],
)
# The marker belongs to the function below the decorators.
@pytest.mark.filterwarnings("default")
def test_adds(text):
    assert text


class TestSearch:
    # @mara verifies REQ-SEARCH
    @pytest.mark.parametrize("text", ["a", "b"])
    def test_finds(self, text):
        assert text

    class TestTitles:
        # @mara verifies REQ-TITLES
        def test_finds(self):
            assert not "found"


class TestLocal(TestStorage):
    __test__ = True
    name = "local"

    # @mara verifies REQ-LOCAL
    def test_finds(self):
        pass


class TestRemote(TestStorage):
    __test__ = True
    name = ""


class Notes(unittest.TestCase):
    # @mara verifies REQ-UNITTEST
    def test_prints(self):
        self.assertTrue(True)


# @mara verifies REQ-SKIPPED
@pytest.mark.skip(reason="no printer")
def test_prints():
    pass


# @mara verifies REQ-EXPECTED-FAILURE
@pytest.mark.xfail
def test_exports():
    assert not "exported"


# @mara verifies REQ-FLAKY
@pytest.mark.flaky(reruns=1)
def test_syncs():
    attempts.append(1)
    assert len(attempts) == 2


# @mara verifies REQ-TEARDOWN
def test_closes(closing):
    pass


# @mara verifies REQ-REPLACED
@retries
def test_retries():
    pass


def ignores(function):
    def attempt():
        pass

    return attempt


# @mara verifies REQ-REPLACED-HERE
@ignores
def test_ignores():
    assert not "called"


if attempts:
    # @mara verifies REQ-TWICE
    def test_twice():
        assert not "called"
else:
    # @mara verifies REQ-ELSE
    def test_twice():
        pass
