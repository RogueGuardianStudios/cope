# The build or test results look impossible. What now?

A stale build folder hides errors and keeps old objects. Build again in a fresh folder before looking further. If behavior changes with no code change, or with link order, suspect the one-definition rule (two different definitions of one name) or static initialization order across translation units.
