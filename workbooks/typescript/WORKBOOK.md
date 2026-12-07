---
name: typescript
kind: workbook
subject: "TypeScript code and its tests: how a project's tests, type check and build are found and run, and the kinds of file a TypeScript project is made of"
purpose: "Working on any TypeScript project's code and tests"
language: typescript
finds_uses: es-import
applies_to_files: [**/*.ts, **/*.tsx, **/*.mts, **/*.cts, **/tsconfig*.json]
applies_to_files_where_the_project_has_those: [**/*.js, **/*.jsx, **/*.mjs, **/*.cjs, **/package.json, **/package-lock.json]
kinds: [**/*.test.*=Test, **/*.spec.*=Test, **/tests/**=Test, **/test/**=Test, **/__tests__/**=Test, **/*.d.ts=Type declarations, **/tsconfig*.json=Build file, **/package.json=Build file, **/package-lock.json=Build file, **/*.config.*=Build file, **/*.ts=Module, **/*.tsx=Module, **/*.mts=Module, **/*.cts=Module, **/*.js=Module, **/*.jsx=Module, **/*.mjs=Module, **/*.cjs=Module]
version: 0.1.0
---


# Skills

- sk-run-the-checks: Find how the project runs its tests, type check and build, and run one — Use when: you need to run a TypeScript project's tests, its type check or its build, before changing its code and to check a change.

# Standards and Practices

- std-tests: A test for every behaviour change — Use when: you change how the code behaves.
- std-the-type-check: The type check is a check of its own — Use when: you change TypeScript code, or a type error stands in your way.

# Gotchas

- g-watch-mode: A test runner or dev server started in its watch mode never ends — Use when: you run the tests, a build or a server from a command that must come back.
- g-install-writes-the-lock-file: Installing packages may write the lock file — Use when: you run the package manager's install, or find a file changed that you did not change.
