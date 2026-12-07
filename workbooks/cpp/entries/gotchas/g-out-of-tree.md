# Where does the build output go?

Out of tree, in a fresh folder that is git-ignored or outside the project. Never configure or build in the source folder. For CMake: `cmake -S . -B <build dir>` then `cmake --build <build dir>`, or `cmake --preset <name>` and `cmake --build --preset <name>` when presets exist. Read a project's own build script before running it: when it deletes or writes inside the project, run the out-of-tree commands it wraps instead.
