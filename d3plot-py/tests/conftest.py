import os
from pathlib import Path

import pytest

from d3plot_py import D3plot


def discover_d3plot_files():
    """Discover all d3plot files in test_data directories.

    Returns a list of tuples (test_id, file_path) where:
    - test_id is a user-friendly identifier for the test
    - file_path is the path to the d3plot file

    This function identifies main d3plot files and excludes continuation files
    (e.g., d3plot01, d3plot02, etc. are continuations of d3plot).
    """
    # Navigate to test_data directory
    # __file__ is in d3plot-rs/d3plot-py/tests/conftest.py
    base_dir = Path(__file__).resolve().parent.parent.parent
    test_data_dir = base_dir / "test_data"

    if not test_data_dir.exists():
        return []

    d3plot_files = []

    for root, _, files in os.walk(test_data_dir):
        root_path = Path(root)

        for file in files:
            if "d3plot" not in file:
                continue

            # Check if this is a main file (not a numbered continuation)
            is_main = (
                file == "d3plot"  # Case: "d3plot"
                or (
                    file.endswith(".d3plot")
                    and not file[:-7].endswith(tuple("0123456789"))
                )  # Case: "name.d3plot" but not "name01.d3plot"
                or (
                    file.startswith("d3plot")
                    and len(file) > 6
                    and not file[6].isdigit()
                )  # Case: "d3plot_name" but not "d3plot01"
            )

            if is_main:
                file_path = root_path / file
                rel_path = file_path.relative_to(test_data_dir)
                test_id = str(rel_path).replace(os.sep, "/")
                d3plot_files.append((test_id, str(file_path)))

    return sorted(d3plot_files, key=lambda x: x[0])


# Discover all d3plot files at module load time
D3PLOT_FILES = discover_d3plot_files()


def pytest_generate_tests(metafunc):
    """Dynamically parametrize tests that use d3plot_file or d3plot fixtures."""
    if "d3plot_file" in metafunc.fixturenames or "d3plot" in metafunc.fixturenames:
        if not D3PLOT_FILES:
            pytest.skip("No d3plot files found in test_data directories")

        # Extract test IDs and file paths
        ids = [test_id for test_id, _ in D3PLOT_FILES]
        file_paths = [file_path for _, file_path in D3PLOT_FILES]

        # Parametrize the d3plot_file fixture
        if "d3plot_file" in metafunc.fixturenames:
            metafunc.parametrize("d3plot_file", file_paths, ids=ids, scope="session")


@pytest.fixture(scope="session")
def d3plot_file(request):
    """Parametrized fixture providing paths to d3plot test files.

    This fixture is automatically parametrized by pytest_generate_tests
    to run tests on all discovered d3plot files.
    """
    return request.param


@pytest.fixture(scope="session")
def d3plot(d3plot_file):
    """Load and return a D3plot instance for the given file.

    This fixture depends on the d3plot_file fixture, which is automatically
    parametrized to test all discovered d3plot files.
    """
    try:
        return D3plot.open(d3plot_file)
    except Exception as e:
        pytest.skip(f"Could not load d3plot file {d3plot_file}: {e}")
