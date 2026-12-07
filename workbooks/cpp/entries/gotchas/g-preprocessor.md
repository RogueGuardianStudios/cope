# My build is green. Does that cover every configuration?

No. Code under `#if`, build options or platform macros may not compile in your configuration, so a green local build does not cover the other branches. Platforms differ in path separators, line endings, symbol export (`__declspec(dllexport)` against visibility attributes) and which runtime library is linked; do not assume one platform.
