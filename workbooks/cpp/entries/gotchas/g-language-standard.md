# Which compiler and C++ standard does the project expect?

Read `CMAKE_CXX_STANDARD`, `target_compile_features` and any `-std=` (or `/std:`) flags in the build files before changing code, and stay within that standard. Do not use a newer language or library feature than the project builds with.
