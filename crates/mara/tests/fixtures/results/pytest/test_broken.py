"""pytest cannot import this module."""

import a_module_that_does_not_exist


# @mara verifies REQ-BROKEN
def test_never_runs():
    pass
