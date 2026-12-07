# RAII and clear ownership

Use when: you allocate, own or release a resource (memory, a file, a lock, a handle).

Prefer RAII and clear ownership: `std::unique_ptr` for single owners, values where possible. Keep another ownership model where the project uses it deliberately, as many performance-sensitive codebases do.
