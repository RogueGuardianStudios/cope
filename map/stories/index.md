# Story

* [Deciding a node](01-deciding-a-node.md) - The user and the Orc agree something about a node, and it reaches the map as a validated change.
* [Cutting tickets](02-cutting-tickets.md) - An agreed spec becomes tickets in Beads.
* [A ticket to landing](03-ticket-to-landing.md) - One ready ticket is claimed, built, checked and landed on the integration branch.
* [Checks fail](04-checks-fail.md) - A ticket's raw results do not meet its condition, and it goes up the fix ladder: fix rounds, one tier up, then to the user.
* [A question while away](05-question-while-away.md) - A Runner asks the Orc something only the user can decide, while the CLI is open and the user is not answering. The step parks, other work carries on, and it resumes on the answer.
* [The final merge](06-final-merge.md) - Every ticket of a plan has landed. The work is reviewed, shown to the user, approved and merged to main.
* [A Retro proposal](07-retro-proposal.md) - After a plan closes, a Runner reads the record and proposes a check, and the user adopts it.
* [Loosening a safety setting](08-loosening-a-setting.md) - The user loosens a safety setting in the frontend. It takes effect only after they confirm it in the CLI.
* [A hand edit](09-hand-edit.md) - A map file is changed outside COPE, by a person or a git merge. It is treated as a proposal, not as truth.
* [Extracting a map](10-extracting-a-map.md) - First contact with existing code. The Gate runs First Contact to its end with nobody asked, and gives a taxonomy, a code graph and an ontology of what is there. Then the user corrects it.
* [Starting COPE](11-starting-cope.md) - The user runs /cope in a fresh CLI session, picks or creates a project, and the Orc pins its goal.
* [Closing COPE](12-closing-cope.md) - The CLI closes. Nothing new starts, running Runners finish or are parked, and COPE shuts down.
* [Placing a Domain ontology](13-placing-a-domain-ontology.md) - The goal is a game. Standard Domain ontologies exist for Input and Inventory, and they are placed on the map.
* [Going down a level](14-going-down-a-level.md) - The Input ontology says where input comes from and how it should reach the player. The user and the Orc flesh it out until it can be specified, and its spec is written and agreed.
* [Recovering from a crash](15-recovering-from-a-crash.md) - COPE died without closing: the CLI was killed or the machine restarted. At the next start nothing is lost, nothing is half-landed, and the user is told what was interrupted.
* [A bug](16-a-bug.md) - The user says something does not do what was agreed. The Orc has a Runner check it, or goes straight to a plan to fix it.
* [Stopping a Runner](17-stopping-a-runner.md) - The user sees a Runner going wrong and stops it. Its work is kept, and the user decides what happens next.
* [Changing something agreed](18-changing-something-agreed.md) - The user decides a feature or a process is not running as intended, or not as they now want it. Where the change conflicts with a standing plan, a spec or the map, they work out the new shape with the Orc, the artifacts are updated, and a new plan is made.
* [A change outside COPE](19-a-change-outside-cope.md) - The workspace was changed without a ticket: by hand, by a pull, by another tool. If it could affect what COPE holds, every journey is walked again, and then the lower levels it touches are found.
* [A report that disagrees](20-a-report-that-disagrees.md) - A Runner's report says one thing and the raw results the Gate captured say another. It goes to the Orc to judge, and is marked for a Retro.
* [Asking about the project](21-asking-about-the-project.md) - The user asks where things stand, or what a piece of landed work did. The Orc answers from what it has, or has a read-only Runner gather the context.
* [Running a benchmark](22-running-a-benchmark.md) - The user has a saved task run again to try something: a model, an effort level, a change to guidance or a setting. The outcome is compared with the original and with the best so far.
* [Looking in the frontend](23-looking-in-the-frontend.md) - The user opens the page to see the map, the plan, the record or the settings. No agent is involved.
* [Setting up a new project](24-setting-up-a-new-project.md) - A new project has just been created. A preset that fits it is offered, and the settings that cannot be changed later are confirmed before they are locked in.
* [A baseline for existing code](25-a-baseline-for-existing-code.md) - The code was written before COPE made contact. The Orc asks whether it may run the project's tests. Where there are none, or the user says no, nothing is assumed to work.
* [Reading an outside source](26-reading-an-outside-source.md) - The details of the project are written down somewhere outside COPE, such as a wiki. The user gives the link, allows it to be read, and the pages become sources.
* [A map from documents](27-a-map-from-documents.md) - The sources are read into a proposed map: the goal, the systems, how they talk and what each is for. The user is walked through it, contradictions and vague words first.
* [A source changes](28-a-source-changes.md) - A wiki page the map was built from is edited later. The map does not change by itself: the user is told and decides.
* [Setting up a port](29-setting-up-a-port.md) - The goal is to port a repo to another language. The original becomes the project's reference, never written to, and what the user cannot say about it is found out by running it.
* [An outside tool the project needs](30-an-outside-tool.md) - The project needs an outside tool to run. The user has a link to it and does not know how it works. It is read up on, put on the map, explained, and the user decides what becomes of it.
* [Pinning what the original does](31-pinning-what-the-original-does.md) - Before a node is ported, what the original does for it is recorded: inputs written by a Runner, outputs captured by running the original.
* [Proving a ported part](32-proving-a-ported-part.md) - A node has been ported. The port and the original are run on the same inputs, then on inputs nobody used, and a tool works out the verdict.
* [Charting open decisions](33-charting-open-decisions.md) - Something is too big to settle in one conversation: a fresh project, a new feature, or a large change. The destination is agreed, the open decisions are written down as tickets, and research starts.
* [Settling a decision](34-settling-a-decision.md) - One open decision is taken up, settled by the user, and put into the map. What it makes clear becomes new tickets; what it rules out is written down.
* [Prototyping to decide](35-prototyping-to-decide.md) - The question is how something should behave or look, and cannot be answered on paper. A Runner builds something rough and throwaway for the user to drive.
* [Handing off to a fresh context](36-handing-off-to-a-fresh-context.md) - The Orc's context is getting full. It writes a handoff to its inbox, clears its context, and picks up from the handoff with only what the next step needs.
* [A call outside a task's paths](37-a-call-outside-a-tasks-paths.md) - A Runner reaches for something its task does not give it. The Gate refuses before anything happens, and the Runner carries on inside its paths or asks for more room.
* [A command that was not granted](38-a-command-that-was-not-granted.md) - A Runner needs to run a command it was not granted. Nothing runs until the user allows it, for this ticket or from now on.
* [A grilling](39-a-grilling.md) - A decision is the user's and is not on the map. The Orc asks in rounds, each question with a recommended answer, until nothing is left to ask and the user confirms.

# Note

* [About the stories](about.md) - What a story is, the scale stories come at, and what walking the first ones found.
