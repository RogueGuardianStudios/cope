# How does the project get its dependencies, and how do I add one?

They arrive many ways: system packages, a package manager (`vcpkg.json`, `conanfile.txt` or `conanfile.py`), CMake `FetchContent` or `ExternalProject`, git submodules, or a vendored copy. Find which the project uses before adding one, and add a new dependency the same way. When configuring fails for a missing package, record it as a missing dependency rather than installing system packages the plan does not allow.
