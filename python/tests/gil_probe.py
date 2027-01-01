"""Measure the Python lock before and after importing the package in a fresh process."""

import json
import sys
import sysconfig


def compare(before: bool, after: bool, *, free_threaded: bool) -> bool:
    """Accept unchanged lock state, requiring no lock on a free-threaded interpreter."""
    return before is after and (not free_threaded or before is False)


def main() -> None:
    """Print the observed lock state and fail if import enables the lock."""
    before = sys._is_gil_enabled() if hasattr(sys, "_is_gil_enabled") else True
    import pyrmathroots  # Import only after the first measurement.

    after = sys._is_gil_enabled() if hasattr(sys, "_is_gil_enabled") else True
    free_threaded = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))
    print(
        json.dumps(
            {
                "before": before,
                "after": after,
                "free_threaded": free_threaded,
                "backend": pyrmathroots.BACKEND,
            }
        )
    )
    if not compare(before, after, free_threaded=free_threaded):
        sys.exit("package import changed the Python lock state")


if __name__ == "__main__":
    main()
