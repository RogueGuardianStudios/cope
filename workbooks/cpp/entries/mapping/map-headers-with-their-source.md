# A header goes with the part that implements it

Use when: you propose the parts of a project that holds C or C++, or say which part a header belongs to.

C and C++ keep what a piece of code declares apart from what implements it: a header and its source file. Many projects also keep the headers that others may include in a folder of their own, away from the sources.

- Put each header in the part whose source files implement what it declares, wherever the header is kept.
- Do not make one part of a folder of headers. Every other part includes them, so every part would use that one, and the map could not show which part uses which.
- A header with no source file of its own, such as one that holds only templates, inline functions, constants or types, goes with the part whose files include it most. Where the whole project includes it, it goes with the part of code the whole project shares. Say which you chose.
- A header that only includes other headers, so that a user of the library has one thing to include, is no one part's code. Tie it to the part that stands for the library as a whole where there is one, and to no part where there is not, and say so.
- One part's use of another often shows only as an include of the other's header. That is a use of the part the header belongs to.
