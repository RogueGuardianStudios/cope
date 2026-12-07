# How do I build only what I changed?

Build one target: `cmake --build <build dir> --target <target>`. List the target names with `cmake --build <build dir> --target help`. `git grep` and the build files find where a symbol is defined and which target compiles it, faster than reading folders.
