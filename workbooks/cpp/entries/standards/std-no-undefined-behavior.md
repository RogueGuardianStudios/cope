# No undefined behavior, checked before hand-in

Use when: you change code that touches memory, lifetimes, integer arithmetic, casts or concurrency.

A change that could invoke undefined behavior (a dangling reference, an out-of-bounds access, a signed overflow, a data race, a use after move) is run under the project's sanitizer or debug configuration before hand-in (sk-sanitizers), and the run is named in the hand-in. "It passed the tests" is not evidence against undefined behavior.
