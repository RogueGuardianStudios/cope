# A test for every behaviour change

Use when: you change how the code behaves.

Add or extend a test in the project's own framework for every behaviour change, and run it red before the change and green after. Where the project has no framework, use `unittest` from the standard library, so that nothing has to be installed to run it.
