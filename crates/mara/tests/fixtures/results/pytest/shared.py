"""Tests and a decorator that `test_notes.py` takes from another file."""

import pytest


class TestStorage:
    __test__ = False

    # @mara verifies REQ-SHARED
    @pytest.mark.filterwarnings("default")
    def test_opens(self):
        assert self.name


def retries(function):
    def attempt():
        function()

    return attempt
