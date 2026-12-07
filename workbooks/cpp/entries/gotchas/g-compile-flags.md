# How do I see the exact flags a file is compiled with?

Configure with `-DCMAKE_EXPORT_COMPILE_COMMANDS=ON` and read `compile_commands.json` in the build folder. It gives the exact flags and defines per file, which matters when a header's meaning depends on defines; clang-tidy and clangd read it too.
