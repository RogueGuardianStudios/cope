---
name: python
kind: workbook
subject: "Python code and its tests: how a project's tests are found and run, and the kinds of file a Python project is made of"
purpose: "Working on any Python project's code and tests"
language: python
finds_uses: python-import
finds_things: python-classes
applies_to_files: [**/*.py, **/pyproject.toml, **/setup.py, **/setup.cfg]
kinds: [**/test_*.py=Test, **/*_test.py=Test, **/tests/**=Test, **/conftest.py=Test, **/pyproject.toml=Build file, **/setup.py=Build file, **/setup.cfg=Build file, **/requirements*.txt=Build file, **/__main__.py=Program, **/*.py=Module]
version: 0.1.0
---


# Skills

- sk-run-the-tests: Find how the project runs its tests, and run one — Use when: you need to run a Python project's tests, before changing its code and to check a change.

# Standards and Practices

- std-tests: A test for every behaviour change — Use when: you change how the code behaves.
- std-the-interpreter-in-hand: Run Python as the project does — Use when: you run a script, a module or the tests.
