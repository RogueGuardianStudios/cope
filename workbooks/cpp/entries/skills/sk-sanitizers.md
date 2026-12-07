# Sanitizers and the project's warnings

Use when: a change could hide a memory or undefined-behavior bug, or a test fails in a way the code doesn't explain.

Sanitizers (`-fsanitize=address,undefined` on GCC and Clang) and the warnings the project already enables are the cheapest checks for memory and undefined-behavior mistakes. Build with them in a separate out-of-tree folder, so the normal build stays as the project configures it.
