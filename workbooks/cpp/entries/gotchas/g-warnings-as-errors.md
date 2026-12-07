# Why does it build locally but fail in CI, or the reverse?

Warnings may be errors (`-Werror`, `/WX`) in CI but not locally, or the reverse, and CI may build other configurations. Build with the CI's flags and configurations before calling a change done.
