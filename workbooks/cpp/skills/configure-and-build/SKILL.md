---
name: configure-and-build
description: you need to find a C++ project's build system, configure it out of tree, build one target or run one test, before changing C++ code and to check a change.
---

# Configure and build a C++ project

1. **Find how the project builds.** Read the README, CONTRIBUTING and the CI workflow files first; they name the real commands. Otherwise go by the build files at the root:
   - `CMakePresets.json`: `cmake --list-presets`, then `cmake --preset <name>` and `cmake --build --preset <name>`.
   - `CMakeLists.txt`: `cmake -S . -B <build dir> -DCMAKE_BUILD_TYPE=Debug -DCMAKE_EXPORT_COMPILE_COMMANDS=ON`, then `cmake --build <build dir> --parallel`.
   - `meson.build`: `meson setup <build dir>`, then `meson compile -C <build dir>`.
   - `Makefile`: `make -j<n>` with the variables the README names; out of tree only if the Makefile supports it.
   - `*.sln`: `msbuild <solution> /p:Configuration=Debug /m`.
2. **Build out of tree.** Use a fresh folder that is git-ignored or outside the project. Never write build output into the source tree.
3. **Build the smallest thing.** `cmake --build <build dir> --target <target>` builds one target; find target names with `cmake --build <build dir> --target help`.
4. **Run one test.** `ctest --test-dir <build dir> -R <regex> --output-on-failure`, or run the test binary with its filter (`--gtest_filter=`, doctest `-tc=`, Catch2 `"<test name>"`).
5. **When it fails,** read the first error, not the last. If the configure step fails for a missing package, record it as a missing dependency; do not install system packages unless the plan allows it.

Record the exact commands that worked, so the next step reuses them instead of rediscovering them.
