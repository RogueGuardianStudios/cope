---
name: cpp
kind: workbook
subject: "C++ code, builds and tests: build systems, out-of-tree builds, tests, dependencies, compiler and preprocessor pitfalls"
purpose: "Working on any C++ project's code, build and tests"
language: cpp
applies_to_files: [**/*.cpp, **/*.cc, **/*.cxx, **/*.c++, **/*.hpp, **/*.hh, **/*.hxx, **/*.ipp, **/*.cppm, **/*.ixx]
applies_to_files_where_the_project_has_those: [**/*.h, **/*.inl, **/*.c, **/CMakeLists.txt, **/*.cmake]
when_writing: [**/*.hpp=g-public-header, **/*.hh=g-public-header, **/*.hxx=g-public-header, **/*.h=g-public-header, **/CMakeLists.txt=g-build-system, **/*.cmake=g-build-system]
when_a_command_fails: [g-first-error]
finds_uses: c-include
finds_things: cpp-types
kinds: [**/CMakeLists.txt=Build file, **/*.cmake=Build file, **/*.hpp=Header, **/*.hh=Header, **/*.hxx=Header, **/*.h=Header, **/*.ipp=Header, **/*.inl=Header, **/*.cppm=Module interface, **/*.ixx=Module interface, **/*.cpp=Source file, **/*.cc=Source file, **/*.cxx=Source file, **/*.c++=Source file, **/*.c=Source file]
version: 3.2.0
---


# Gotchas

- g-build-system: How is this project built?
- g-compile-flags: How do I see the exact flags a file is compiled with?
- g-dependencies: How does the project get its dependencies, and how do I add one?
- g-first-error: The build failed with many errors. Where do I start?
- g-generated-sources: Where do I change a generated file?
- g-impossible-results: The build or test results look impossible. What now?
- g-language-standard: Which compiler and C++ standard does the project expect?
- g-one-target: How do I build only what I changed?
- g-out-of-tree: Where does the build output go?
- g-preprocessor: My build is green. Does that cover every configuration?
- g-public-header: Is it safe to change this header?
- g-run-tests: How do I run the tests, or just one?
- g-template-errors: Why does my change break another target's build?
- g-warnings-as-errors: Why does it build locally but fail in CI, or the reverse?

# Mapping

- map-headers-with-their-source: A header goes with the part that implements it — Use when: you propose the parts of a project that holds C or C++, or say which part a header belongs to.

# Skills

- sk-configure-and-build: configure-and-build — Use when: you need to find a C++ project's build system, configure it out of tree, build one target or run one test, before changing C++ code and to check a change.
- sk-format-and-lint: clang-format and clang-tidy — Use when: you change C++ code in a project with a `.clang-format` or `.clang-tidy` file, before handing in.
- sk-sanitizers: Sanitizers and the project's warnings — Use when: a change could hide a memory or undefined-behavior bug, or a test fails in a way the code doesn't explain.

# Standards and Practices

- std-abi: ABI-safe changes in a library others link against — Use when: you change a public type, an inline function or an exported header of a library others link against.
- std-ci-configurations: A change builds in every configuration CI builds — Use when: you change code under `#if`, build options, platform-specific code or compiler flags.
- std-conventions: Follow the project's own conventions — Use when: you write or change any code in the project.
- std-include-hygiene: Include what you use, and keep headers self-sufficient — Use when: you add, move or change a header or an `#include`.
- std-no-undefined-behavior: No undefined behavior, checked before hand-in — Use when: you change code that touches memory, lifetimes, integer arithmetic, casts or concurrency.
- std-out-of-tree: The project folder stays untouched — Use when: you configure, build or run anything in the project.
- std-raii: RAII and clear ownership — Use when: you allocate, own or release a resource (memory, a file, a lock, a handle).
- std-tests: A test for every behavior change — Use when: you change how the code behaves.
- std-warnings: Never silence a warning to pass a build — Use when: a build stops on a warning, or a change adds a new one.
