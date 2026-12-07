# How do I run the tests, or just one?

Run the tests the project defines. For CMake with CTest: `ctest --test-dir <build dir> --output-on-failure`, and `-R <regex>` for one test. Frameworks without CTest registration are run as the test executable, with its filter for one case: GoogleTest `--gtest_filter=<pattern>`, doctest `-tc=<name>`, Catch2 `"<test name>"`.
