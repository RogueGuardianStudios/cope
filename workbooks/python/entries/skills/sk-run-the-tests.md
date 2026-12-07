# Find how the project runs its tests, and run one

Use when: you need to run a Python project's tests, before changing its code and to check a change.

1. Look for what says how tests are run: a `[tool.pytest.ini_options]` table in `pyproject.toml`, a `pytest.ini`, a `tox.ini`, or a `tests` folder of `test_*.py` files. The task's own checks are the first place to look, since they are what the work is held to.
2. Where the project uses pytest, one test file is `python -m pytest path/to/test_file.py`, and one test in it is that with `::test_name` added.
3. Where it uses the standard library, the whole folder is `python -m unittest discover -s tests`, one file is that with `-p test_file.py` added, and one test is `python -m unittest tests.test_file.TestClass.test_name`.
4. Run from the root of the project, so that imports resolve the way they will when the checks are run.
5. A test that needs a file should make it in a temporary folder of its own, and never in the project.
