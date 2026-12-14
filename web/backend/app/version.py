"""Reported app version.

pyproject.toml is the source the release workflow compares to the git tag.
An installed copy that no longer sits next to that file falls back to package
metadata, which `pip install .` records from the same table.
"""

import tomllib
from importlib.metadata import PackageNotFoundError
from importlib.metadata import version as dist_version
from pathlib import Path

_PYPROJECT = Path(__file__).resolve().parents[1] / "pyproject.toml"
_DIST_NAME = "qualsched-web-backend"


def package_version() -> str:
    if _PYPROJECT.is_file():
        with _PYPROJECT.open("rb") as fh:
            value = tomllib.load(fh)["project"]["version"]
        if isinstance(value, str) and value:
            return value
        raise RuntimeError(f"project.version missing in {_PYPROJECT}")
    try:
        return dist_version(_DIST_NAME)
    except PackageNotFoundError as exc:
        raise RuntimeError(f"{_PYPROJECT} is missing and {_DIST_NAME} is not installed") from exc
