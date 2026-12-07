# The type check is a check of its own

Use when: you change TypeScript code, or a type error stands in your way.

Run the type check as well as the tests. A test runner that strips the types to run the code does not check them, so tests can be green over code that does not compile. Do not quiet a type error with `any`, a cast with `as`, a `!`, or a comment that suppresses it, such as `// @ts-ignore` or `// @ts-expect-error`: make the types say what is true. Where one cannot be put right inside the task, say so in the hand-in.
