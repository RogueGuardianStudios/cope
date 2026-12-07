# Installing packages may write the lock file

Use when: you run the package manager's install, or find a file changed that you did not change.

`npm install` may write `package-lock.json`, and `package.json` where a package is added, even when you meant only to fetch what was already named. `npm ci` installs exactly what the lock file says and writes neither. What a command writes is not part of what you hand in unless it is inside your task's paths: where a file outside them was changed by a command, say so in the hand-in and do not count it as your work.
