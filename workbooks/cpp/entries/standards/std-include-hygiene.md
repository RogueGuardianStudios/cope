# Include what you use, and keep headers self-sufficient

Use when: you add, move or change a header or an `#include`.

Every header compiles on its own (it includes what it needs and has an include guard or `#pragma once`), and every source file includes what it uses rather than relying on a transitive include. Forward-declare in headers where a full definition is not needed, so a change to one header does not rebuild the project. Never include a `.cpp` file.
