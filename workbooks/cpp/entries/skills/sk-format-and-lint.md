# clang-format and clang-tidy

Use when: you change C++ code in a project with a `.clang-format` or `.clang-tidy` file, before handing in.

A `.clang-format` or `.clang-tidy` file is the project's word on formatting and lint. Run them on the code you change (clang-tidy reads `compile_commands.json`, g-compile-flags), not over the whole project.
