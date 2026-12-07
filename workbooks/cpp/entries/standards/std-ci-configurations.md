# A change builds in every configuration CI builds

Use when: you change code under `#if`, build options, platform-specific code or compiler flags.

Before calling a change done, build it with the flags and configurations the CI workflow files name (warnings as errors, Debug and Release, each platform the project ships), not only your local one. A configuration you cannot build locally is named in the hand-in as not built, never assumed.
