# A test runner or dev server started in its watch mode never ends

Use when: you run the tests, a build or a server from a command that must come back.

Some test runners watch the files and run again on each change when they are started with no word saying otherwise, and a dev server or a build with `--watch` waits for ever. A command that never ends hangs whoever ran it until its time runs out. Run it once: use the script or the flag that runs and ends, such as a `run` subcommand, `--run` or `--watch=false`, and read the test script in `package.json` to see which it starts. Do not start a dev server to check a change; run the tests and the build.
