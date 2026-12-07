# Why does my change break another target's build?

Header-only and template code is compiled where it is used, so its errors show up in the builds of the targets that include it, not where it is written. Build the targets that use it, not only the one that holds it.
