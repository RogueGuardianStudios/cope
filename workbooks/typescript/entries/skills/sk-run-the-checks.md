# Find how the project runs its tests, type check and build, and run one

Use when: you need to run a TypeScript project's tests, its type check or its build, before changing its code and to check a change.

1. Read the `scripts` in `package.json`: they say how the project runs its tests, its type check and its build, and under which names. The task's own checks are the first place to look, since they are what the work is held to.
2. Use the project's own package manager, which its lock file names: `package-lock.json` is npm, `pnpm-lock.yaml` is pnpm, `yarn.lock` is yarn. A script is run as `npm run <name>`, or the same with the other manager.
3. One test file is most often the test script with the file's path after it: `npm test -- path/to/file.test.ts`. The `--` hands what follows to the test runner and not to npm.
4. Where there is no script for the type check, it is `npx tsc --noEmit`, with `-p` and the `tsconfig` the project builds with where it has more than one.
5. Run from the folder that holds the `package.json`, so that modules resolve the way they will when the checks are run.
6. A test that needs a file should make it in a temporary folder of its own, and never in the project.
