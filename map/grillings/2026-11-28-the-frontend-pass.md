---
type: Note
title: "Grilling: the frontend pass"
description: "The user's words of 2026-11-28 on the frontend pass: what the page of a project shows is arranged and connected better, with nothing new for COPE to do. Copied word for word from the planning record it was settled in and the handoff it was asked from, so that one spec can be written from the map."
state: sketched
status: draft
generated: { by: claude/fable-5.2, at: 2026-11-28T00:00:00Z }
---

# What this is

A copy, word for word, of what was asked and answered in a planning record outside the map, which is temporary and which nothing in COPE may depend on. Nothing here was decided while copying. Where a text names another question of that record, or a file kept beside it, the name is given in quotation marks and has no link. The part worked with the user comes first, then the handoff it was asked from.

# The frontend pass: what is still open before its spec

## Question

The whole of "the frontend pass", gathered with the user on 2026-11-28 while they clicked through the page of the walk's project. What the user has already decided is in the handoff and is not asked again.

The user's limits: "I don't want to add functionality to COPE from this pass, just better arange and connect what we already have." On the graphs: "the graph refactoring is like the least important thing going on right now. That if it's going to take a lot of time, we can drop it or do it later." And: "I'm hoping that we can get this done by, let's say, 3 p.m."

What is still to be decided so that a spec-writer can write the spec with nothing left to ask?

1. How the pass is cut: one spec or more, what is built first, and whether the graph layout is in it at all.
2. Which of the read-only things the Gate does not yet send the page are in the pass.
3. The graph layout by hand or with a library.
4. One label for a part's behaviours on the page.
5. What the right-hand panel becomes.
6. The top bar as a whole.
7. What the Overview shows.
8. Whether the seven rules of the handoff stand as written.

## Round one, as put to the user (2026-11-28)

Worded so that "yes" takes the recommendation.

1. **One spec, built in two slices, with the graph layout left out of it.** Slice one: views in the card layout for tickets, plans and decisions, with their links; the Overview made readable; the left panel and the Plan tab grouped by plan. Slice two: Guidance, Settings, the Wiki's search and Code group, the Record's side panel, the small graph links and the loud waiting state. The graph layout (levels, focus, filters, zoom, one shared component) becomes a later pass of its own.
2. **The Gate sends the page seven read-only things it holds and does not send:** a role's own words; which PlayBooks exist and their cards; First Contact's stages; the WorkBooks and which the project stands on; the whole of the project's settings; one record entry by its number; a decision ticket's question and cards. Not now: search inside the text of cards, and earlier pages of the record.
3. **The graphs stay hand-drawn, with no library.**
4. **"What it does" is the label on the page,** in the graph's panel and on the card's view; the card's own section keeps the name Behaviours.
5. **The right-hand panel becomes a short index of the guidance in force,** every name opening in the Guidance tab.
6. **The top bar becomes six tabs:** Overview, Plan, Guidance, Wiki, Graphs, Record. Graphs is one tab with a selector under it for the ontology, the code and the knowledge graph, as Guidance has for its four kinds.
7. **The Overview shows what it shows today, reordered and cut short, plus one line for the journeys.** What else belongs on it is decided after the user has seen it readable.
8. **The seven rules of the handoff stand as written.**

## Answer

The user, 2026-11-28, to round one as put above: "Yes".

Read as yes to each of the eight, since each was worded so that "yes" takes the recommendation; the user was told this reading when it was recorded.

1. One spec, built in two slices, with the graph layout left out of it and kept for a later pass of its own. Slice one: views in the card layout for tickets, plans and decisions, with their links; the Overview made readable; the left panel and the Plan tab grouped by plan. Slice two: Guidance, Settings, the Wiki's search and Code group, the Record's side panel, the small graph links and the loud waiting state.
2. The Gate sends the page seven read-only things it holds and does not send: a role's own words; which PlayBooks exist and their cards; First Contact's stages; the WorkBooks and which the project stands on; the whole of the project's settings; one record entry by its number; a decision ticket's question and cards. Not in the pass: search inside the text of cards, and earlier pages of the record.
3. The graphs stay hand-drawn, with no library.
4. "What it does" is the label on the page; the card's own section keeps the name Behaviours.
5. The right-hand panel becomes a short index of the guidance in force, every name opening in the Guidance tab.
6. The top bar becomes six tabs: Overview, Plan, Guidance, Wiki, Graphs, Record. Graphs is one tab with a selector for the ontology, the code and the knowledge graph.
7. The Overview shows what it shows today, reordered and cut short, plus one line for the journeys. What else belongs on it is decided after the user has seen it readable.
8. The seven rules of the handoff stand as written.

Decided, not built, on no card but the record card copied from this. The spec waits for a spec-writer's report and the user's word.

# The handoff it was asked from

Written at the user's word: "take everything that we just said and everything that we just talked about, put it all into a handoff, and then we're going to run that through the Wayfinder process and try and get the start building."

This is what the frontend pass changes, gathered with the user on 2026-11-28 while they clicked through the page of the walk's project (4BlockDrop). **Nothing in it is built, no card is written, and no spec-writer has been started.** The next act is to take it onto the route and through Wayfinder into a spec.

The pass was already on the route, under "Left out of the first pass of fixes": "The frontend pass, with the log shown beside the agents followed through the PlayBooks. The user: 'We are still going to have to do a frontend pass later.'"

### The user's limits on the pass

- "I don't want to add functionality to COPE from this pass, just better arange and connect what we already have."
- "Hopefully this is all light work, because we're not actually like rebuilding anything major systems. We're just redisplaying what's there. So I'm hoping that we can get this done by, let's say, 3 p.m." (said at about 10:30 on 2026-11-28)
- On the graphs: "the graph refactoring is like the least important thing going on right now. That if it's going to take a lot of time, we can drop it or do it later."

### Read first

| What | Where |
|---|---|
| The whole frontend: one file, 756 lines, read-only | `gate/web/index.html` |
| What the Gate sends the page | `gate/src/api.rs` (`state`, `guidance`, `playbooks`, `record`, `one_card`, `all_cards`), `gate/src/http.rs` (the routes), `gate/src/page.rs` (the code graph, made by a tool on each asking) |
| What a ticket carries (it already has `spec`, `plan`, `pointers`, `checks`, `paths`) | `gate/src/tracker.rs`, about line 128 |
| The PlayBooks on disk | `playbooks/runner` (roles and five patterns), `playbooks/charting`, `playbooks/grilling` (a front card and a method card each) |
| A real project to look at | `C:\walk\COPE_Ontology_Output\4BlockDrop` (109 tickets, 46 or more cards, a 790 MB record) |

### Words

The user says "plans" for what the page lists as tickets, and "playbooks" for what are the agent patterns of the one Runner PlayBook. Both are sorted out below. The user also said "card" and corrected it: "by view I mean basically the same thing as like a card, being displayed as a card". So: **a view in the card layout** is a page view laid out as a map card is in the Wiki (title, badges, sections, links). It is not a card on the map. Only the map's own cards are cards.

### Rules that came out of the sitting

Proposed by the agent as the sitting went; the user did not object to any, and did not say yes to each one by one.

1. **Every name on the page leads somewhere.** A role, a tier, a ticket, a plan, a decision, a card type, a file, a Runner, a step.
2. **Panels list, the middle shows.** A side panel is an index; clicking opens the thing in the main area (or, where the user likes it as it is, in the panel beside a graph).
3. **One layout for everything that is opened:** the card layout, for tickets, plans, decisions, roles, tiers, files, PlayBooks and record entries, as for map cards.
4. **Anything that is on a graph links to its place on that graph,** and the browser's Back returns to where the user was, with the same thing selected.
5. **Waiting is said loudly, and the same way everywhere.** After a few seconds, say why ("The Gate is busy").
6. **No list on a summary is longer than about five rows:** a count, the first few, and a link to the whole list.
7. **The page only reads.** Where a thing can be changed, its view gives its exact name and "to change this, tell the Orc". Editing from the page comes later, in the same place.

### The pass, area by area

#### 1. The far-left strip

It becomes three buttons: **Projects and COPE**, **Guidance**, **Settings**.

The user, on Settings: "I don't see anywhere that we have a settings tab, which we keep talking about for just settings for the project, and that's kind of where grants and things like that should live, because it'd be unique to the project. ... it should probably be off to the far left. Right now where it currently has the guidance and tools tab, there should probably be a settings tab underneath that."

#### 2. The "Projects and COPE" panel

- **Projects.** The user: "if you click on any of those projects lists, it does nothing. So let's just not even show them. Let's just say that the project is whatever the project currently is. Later, we will make it so that you can switch between projects from here, but that's not in the cards right now." Show the current project's name only. The line "One project is open in each sitting..." goes with the list.
- **This project's plan.** The user: "This becomes a massive list. That's fine, but let's make it collapsible. And when you click it, it just takes you to the generic plan overview tab ... those individual plans should be their own cards and have their own windows, or not windows, their own views". The list is tickets, flat. Each ticket already carries its plan and its spec, which the page receives and does not use. Group the tickets by plan; each plan is one collapsible row with a count ("5 of 15 landed"); finished plans start closed; tickets with no plan recorded go under "No plan recorded". Clicking a plan opens that plan's view; clicking a ticket opens that ticket's view.
- **This project's cards.** Collapsible. Clicking a type opens the Wiki with that group open, not the Wiki with nothing chosen.

#### 3. The right-hand panel ("Guidance and tools")

The user: "nothing over here is selectable in any way, shape, or form. ... You should be able to click it and take it to the builder's card, the checker's card, the reviewer's card ... And if they don't have a card, then it should take you to the playbook and show you the playbook for the card."

- It becomes **Guidance**: a short index of the guidance in force for this project. Every name in it opens the thing in the Guidance tab.
- **Roles** open the role's view (see 7). A role in no pattern opens in its PlayBook.
- **Tiers, tools and grants leave it** for Settings (see 8).
- **"LawBooks, WorkBooks, Domain ontologies: None installed yet."** is fixed text in the page; it does not ask the Gate. It is wrong for a project that stands on a WorkBook. The user: "If something here was installed, it would need to be clickable and inspectable by the person from here."

#### 4. The Overview

The user: "it's just a mess of lists that I don't understand ... because they don't do any type of cutoff, you have to scroll way far down ... So this just needs a reformatting so that it's actually readable and legible before we can even decide what's actually supposed to be shown here."

Why it scrolls: three lists with no end (every Runner of the sitting, ended ones too; every landed file by name; every ticket again at the bottom).

- Rule 6 applies to every box. The Overview fits one screen.
- Ordered by who has to act: **Goal** (labelled as the goal: the user had to guess what the top line was); **Waiting on you** (open decisions, and landed work waiting for the merge); **Happening now** (running Runners only, each linking to its ticket; ended ones a count); **Where the project stands** (the plan and the map, one line each, linking out).
- The Orc's inbox moves down or collapses. Its own caption says none of it needs the user.
- **Open decisions.** The user: "anything that says open decisions or like, hey, we need a user decision, clicking on it should take you to an explanation of that decision." Clicking opens a view in the card layout: the question in full, the cards it came from, what it waits on, and "to settle this, tell the Orc".
- **What the Overview should show at all is not decided.** The user: reformat first. Noted for then: whether the journeys belong here ("journeys, stories, all that type of stuff, that's probably going to have to be talked about more over the overview or the plan"), and whether "How far it is trusted" means anything as written.

#### 5. The Plan tab

The user: "each one of these entries should be its own view so that we can know ... you're not just getting this another wall of a wall of lists". And: "if you click on the plan and the project's plan, it should take you to basically that card style view of the plan that was there with any additional questions and anything else about that plan or issues that popped up with that plan. This is also how we would start to have humans detect and isolate problems and particularly rough plans that were enacted for benchmarks and evaluations by the retro. But we're not doing that right now, but just keep that in mind".

- **The tab becomes the list of plans,** each leading to its plan's view. The one table of every ticket goes.
- **A plan's view:** its spec (a link), its progress, its tickets as compact rows in the order they build, each opening its ticket. Tickets that needed fix rounds, used up their rounds or stopped carry a mark. A section **"How it went"**, holding today what the record gives (how each step ended, fix rounds), laid out so that measures for the Retro have a place later.
- **A ticket's view:** title, what it delivers, state; its checks written out (the page receives each and shows only a count); its paths; what it waits on, as links by title; the cards it points at (received, never shown); its plan and its spec; its landed commit; and **what happened to it**: the step that built it, its builder, checker and reviewer, how it ended, its fix rounds, each linking to the step in its pattern and to the Record.
- A plan has no name of its own: a ticket's `plan` is a number and its `spec` is a card. A plan is named from its spec's title.
- **The plan's own story** (the planner's open decisions, the critic's objections, whether the amendment met them) is in the Runners' reports in the record. Whether the page can reach it by connecting was not checked: show it if it can, otherwise leave it a place.

#### 6. The Wiki

The user: "the wiki is functional. What I don't see is a way to search it." And, on code files: "it should have its own card with its own connections and everything else, and those cards should show up in the wiki as part of what's available under code or something along those lines."

- **Search** by title, description and type, narrowing the list as the user types: the page holds all of it already. One box that also finds tickets, plans, roles and decisions by name.
- **The list** gets collapsible groups, since it grows.
- **A "Code" group, by part,** listing each file. A file opens as **a view in the card layout, made from what COPE already knows**: its part, its kind, what it uses and what uses it, the types it declares (First Contact's facts cards), the tickets whose paths touched it, and its part's behaviours, said plainly to be the part's and not the file's. It is marked "made from the code, not a card on the map".
- **The loading line.** The user: "That loading screen for reading the card ... is very, very small, and I've missed it before ... we need to really broadcast that this is still loading". Rule 5.
- **Every card** gets the "See it in..." row of rule 4.
- **Implemented or not.** The user: "maybe links to tests or something that show that this has been implemented". A story's card in 4BlockDrop already carries a "Shown by:" list naming tests, for the whole flow and for its steps; a part's behaviours can end in "Shown by..." and some are marked "Said and not upheld". Make each of those a link to the file's view, and show the counts as evidence. No single yes or no is drawn: the map holds no such mark (see "Found").

#### 7. PlayBooks becomes Guidance

The user: "I really like the way playbooks is set up for the most part." Kept as it is: the net, the work moving through it, the roles, the trails ("That is perfect. We need to keep that.").

The user, on being told the tab shows only the Runner PlayBook's patterns: "The playbooks tab should then open up a window that says, hey, what type of playbooks are you looking at for? Because you also need to be able to inspect what first contact is and how to look at all that, and all the playbooks for the orcs". And: "I'd be okay with swapping playbooks to guidance, and then once you click into guidance, having ... some type of selector underneath it that goes into, hey, are you looking at playbooks, workbooks, domain ontologies, law books, and then we have a way to display them all right here. And then that can break up into whether it's for the runner or for the orc or for whoever, or whatever else changes in the future."

- **The tab is "Guidance", with a selector of the four kinds:** PlayBooks, WorkBooks, LawBooks, Domain ontologies.
- **Within a kind, grouped by who it is for,** drawn from the data and not fixed in the page. For PlayBooks today: what the Orc follows (Charting, Grilling, each read as its method); what Runners follow (the Runner PlayBook, leading to the pattern nets, unchanged); how COPE reads existing code (First Contact: its stages in order, the role at each, a link to its results).
- **In force for this project first,** then the rest. A catalogue down the side that can be searched ("there could be thousands of playbooks, and I'm not seeing that work with them going across the top"); a short strip of what is under way and most used stays on top.
- **An empty kind says what the kind is** and that none exists yet, from the Gate and not from fixed text.
- **A role's view,** where it is now beside the net, in the card layout, with the role's own words. The user: "This should be its card on its own, or displayed as a card ... there's not a way to talk about it or edit it or anything else, which might be fine." Rule 7 gives the way to talk about it.
- **Helping a person understand a PlayBook:** the pattern's description first, in plain words, above the badges; the key "How to read it" on the drawing itself and always in view (it is at the bottom of the side panel today); a front page for each PlayBook.
- **"Work put through".** The user: "this is the type of thing that is perfect to capture as an eval or a benchmark for later retro and testing. So I definitely want to keep that. It probably is going to need some type of squashing or drop down ... if it got up to like 1,000 things, that could be a problem." A summary line of counts by how each ended; what is under way always shown; then the newest ten or so and "show all"; narrowing by how it ended and by ticket; in the build pattern, grouped by plan. Nothing is dropped.
- First Contact cannot be drawn as a net: its stages run from the Gate's code, not from a pattern. Listed and readable now; a net when that parked work is done.

#### 8. Settings (new place, existing things)

A full view in the middle, opened from the far-left strip. The project's settings in plain words under headings, each with one line saying what it is: tiers (model and effort, and the roles on each); grants (the commands themselves, not a count); what the Gate runs on the map (the checks before a change, the steps after one); limits; reach (the Internet setting, the never-read list); the command environment; the goal and where the cards are kept.

- **Tiers.** The user: "These tiers you should be able to click into and see what that actually means for the system currently, and not right now, but later on. This is also where we would have a human start adjusting them, but not right now, but keep that in mind."
- **Tools.** The user: "I'm not 100% sure what this all is even showing us here." Named for what they do, each with a sentence.
- Read-only, rule 7. Laid out so that editing has a place later.

#### 9. The graphs

Small, and with the main pass:

- "See it in the ontology graph / knowledge graph / code graph" on every card and file view, and the way back (rule 4). The user: "there's no way to go back once I click on the card to back to the ontology graph"; the same of the knowledge graph.
- **"What it does"** in the ontology graph's side panel is the card's Behaviours section, cut short, under another name, so the user could not find it on the card. One label in both places; the panel the short form, the card the whole.
- A part with no parts of its own says so when selected. (Going down a level is built and works where a part has inner parts; 4BlockDrop's map has none. See "Found".)
- The loud waiting state on the code graph, and its result kept while the user moves between tabs. (It reads the whole code again each time the tab is opened.)

Large, last, and dropped or put off first, on the user's word:

- The user: "We need to talk about setting in some type of sorting or some type of filtering for these nodes so that it's not just a jumbled mess of wires ... the just general layout of the graphs need to be thought about as well ... graph layout overall for all of them and how to do graph maintenance should be thought about."
- The code graph by level: parts only at the top, one line for each pair of parts; a part opened shows its files, with stubs to its neighbours.
- Parts in the same places in the code graph as in the ontology graph.
- An order that means something inside a group, in place of the spiral.
- Focus (only the selected thing and what it touches), the key as the filter, a switch to hide tests, find, zoom and pan.
- One shared graph component for the three, and a rule for growth: past a number of nodes a group draws as one box with a count.

#### 10. The Record

The user: "All these things, all these different events, they're small and they get cut off. So if I click on one, I would like to see the full event off to the side."

- Clicking a line opens the whole entry in a side panel, laid out to be read, with links to the Runner, the step, the ticket, the card changed and the captured output, and "previous / next by this Runner".
- Entries the record withholds (research not yet screened) stay withheld in the full view.
- A very large entry shows its first part and "show the rest".
- Narrowing the shown entries by who and by kind.
- The loud waiting state.

### What needs more from the Gate

The user's limit is no new functionality. Each of these is read-only: something the Gate already holds and does not send the page. Each is named so the user can say yes or no to it when the spec is written.

1. A role's own words (today only their hash).
2. Which PlayBooks exist besides the one in force, and their cards (Charting, Grilling).
3. First Contact's stages, as a list.
4. The WorkBooks: which exist, what each brings, which this project stands on. And an answer for LawBooks and Domain ontologies in place of fixed text.
5. The whole of the project's settings (today: tiers, check names, a count of grants, the environment list).
6. One record entry by its number.
7. Search inside the text of cards.
8. Earlier pages of the record than the newest batch. Wanted, not needed.

### Decisions for the user, at the route's sitting

1. Whether each item of the list above is in the pass.
2. Graph layout by hand or with a library. The agent recommends by hand: the page stays one file inside the Gate with nothing to ship or update, and levels remove most of what a library would solve. Asked, not answered.
3. "What it does" or "Behaviours" as the one label. The agent recommends "What it does" on the page, the card's section keeping its name.
4. The right-hand panel as a short index of guidance in force (recommended), or removed.
5. The top bar as a whole. Not talked through: the user said twice it "is going to have to change" and the sitting ended first. Known so far: PlayBooks becomes Guidance; Settings is on the left strip; there are three graph tabs.
6. What the Overview shows, once it can be read.
7. The order, as the agent put it and the user did not correct: card-layout views and links; the Overview; the left panel and the Plan tab; Guidance and Settings; Wiki search and the Code group; the graph layout last.

### Wanted later, not in this pass

- Switching between projects from the panel.
- A person adjusting tiers and settings from the page; editing or talking about a role from the page.
- A card on the map for each code file, saying what the file is for. It needs something to write the cards and keep them in step with the code.
- Marking which settings are the project's own and which are the machine's defaults. The settings file does not say.
- The plan and "work put through" views as the source of benchmarks and evaluations for the Retro.

### Found, and not acted on

For the route; none of it is the page's to fix.

- **The page waits on a busy Gate.** Most of the page's reads take the Gate's one lock. The user found the graphs, the cards and the Record slow to appear while the Gate was building. Thought to be the cause; not measured (the user stopped the timing).
- **No part of 4BlockDrop's map has parts of its own.** The user: "there's massive systems that probably should be broken up into subsystems". Going down a level is the Orc's walk with a part as the level; nothing made the map deeper.
- **No mark for "this story is implemented".** The route already holds: "'The map shows a behaviour as shown' needs a state the cards may not have today."
- **The code graph is read afresh on every opening of its tab.**

### Not checked

- Whether an open decision ticket's question and cards reach the page today, or only its name and standing.
- How uniformly cards carry "Shown by" outside 4BlockDrop.
- Whether the Gate's report of where the code differs from the map names a pair of parts, so that such a line could be drawn in a warning colour.
- Whether the page's kept cards hold across tabs.
- The PlayBooks tab's net drawing and the code of `net()` were not read; only its side panel was.

# The spec-writer's open decisions, first report

The spec-writer reported `not ready` on 2026-11-28 with six open decisions and seventeen readings. Each decision was put to the user with its choices, what each gains and loses, and a recommendation, worded so that "yes" takes the recommendation; five of the readings were put in full and the rest named as being in the draft. The user: "yes to all".

Read as: the recommendation for each of the six decisions, and every one of the seventeen readings confirmed.

## The six decisions

1. When there are no LawBooks (or no Domain ontologies), the page should say what that kind of guidance is. The Gate has no words for this today. Where should that one line come from?
   - (a) Written once in the Gate, beside its answer, taken from COPE's own card 'Guidance unit'. Gains: Comes from the Gate, as the handoff asks. The same words wherever they are shown. Loses: A few new sentences in the Gate, kept in step with the map by hand.
   - (b) Written in the page. The Gate says only how many there are. Gains: No new words in the Gate. Loses: Fixed text in the page, which the handoff said to avoid, although the fault there was a wrong claim, not a definition.
   - (c) Say only 'none yet', with no line about the kind. Gains: Nothing new anywhere. Loses: Leaves out the user's wish that an empty kind says what the kind is.
   - Recommended, and taken by the user's "yes to all": (a)
2. Three small numbers on the page. (i) How soon the waiting mark appears. (ii) When it adds 'The Gate is busy'; the handoff says only 'a few seconds'. (iii) How much of a very large record entry is shown before 'show the rest'.
   - (i) At once, or after half a second. Gains: At once: no wait is ever hidden. After half a second: a quick answer never flashes the mark. Loses: At once: the mark flashes on every quick answer. After half a second: a wait under half a second shows nothing.
   - (ii) After 3 seconds, or after 5. Gains: 3 seconds: said before the page's next refresh, which comes every 4 seconds. 5 seconds: said only when the Gate is really held up. Loses: 3 seconds: sometimes said when the Gate is only slow. 5 seconds: the user waits longer without knowing why.
   - (iii) The first 4,000 characters, or the first 40,000 (the cap spec 08 uses for search and read). Gains: 4,000: readable in the panel at once. 40,000: one cap across COPE. Loses: 4,000: more clicks on 'show the rest'. 40,000: the panel is slow and long.
   - Recommended, and taken by the user's "yes to all": After half a second; after 3 seconds; the first 4,000 characters.
3. Some settings are not in a project's settings file, so COPE uses its own first values for them. For 4BlockDrop that is the Internet setting, the never-read list, the command and research limits, and spec 08's five. Those first values are written in many places in the Gate's code and are not sent. What should Settings show for them?
   - (a) 'Not set for this project: COPE's first value holds', without the value. Gains: Stays within the seven agreed reads. Loses: The user cannot see, for example, that the Internet is off.
   - (b) The Gate also sends the first value of each setting the Settings view names. Gains: The view is complete. Loses: An eighth thing to send. The Gate must gather values spread through its code into one list, which can fall out of step with them.
   - Recommended, and taken by the user's "yes to all": (a) for this pass; (b) when editing settings from the page comes.
4. Settings gives each setting one line saying what it is. The Gate has words for only the six settings the Orc may write. Where should the lines come from?
   - (a) The page holds one line for each setting it puts under a heading. Any other setting is shown by its name and value only. Gains: Nothing new in the Gate. Loses: The page holds words about settings, to be changed by hand when a setting changes.
   - (b) The Gate sends a line for each setting, adding to the words it has for the six. Gains: One place for the words, shared with the Orc's tool. Loses: New words in the Gate, beyond the seven agreed reads.
   - Recommended, and taken by the user's "yes to all": (a)
5. The Record's side panel was to link to a command's captured output. The entry holds only the exit code, a count of lines and a pointer to a file holding the whole output, and none of the seven reads opens that file. What should the link do?
   - (a) Show the exit code, the count of lines and the file's name, with 'to read it, ask the Orc'. Gains: Stays within the seven agreed reads. Loses: One name on the page leads nowhere, against rule 1.
   - (b) Add an eighth read: a command's captured output, by its pointer. Gains: The link works. Loses: More than was agreed, and some outputs are very large.
   - Recommended, and taken by the user's "yes to all": (a)
6. The page throws away the cards it has read whenever anything at all changes, which is every few seconds while work runs, and asks for them again. With the loud waiting state, the Wiki would show the waiting mark again and again during a build. Should the page keep cards it has read for longer?
   - (a) Keep them until the list of cards changes. Gains: A card shows at once when the user goes back to it, the busy Gate is asked less, and nothing flashes. Loses: A change to a card's text alone, with its title, description and links unchanged, is not shown until the page is opened again.
   - (b) Keep today's behaviour and rely on the half-second delay in decision 2. Gains: Always fresh. Loses: During a busy build the card is still asked for again every few seconds, and the mark can still show.
   - (c) Keep them until the list of cards changes, and throw them all away at least once a minute. Gains: Most of what (a) gains, and a changed text shows within a minute. Loses: A card's text can be up to a minute old.
   - Recommended, and taken by the user's "yes to all": (c)

## The seventeen readings, each confirmed

1. Answer 1 did not place the top bar, the far-left strip, the right-hand panel or the 'What it does' label in either slice. I put them in slice two, with the Guidance, Settings and graphs they lead to. G7 is built with slice one; G1 to G6 with slice two.
2. 'No list on a summary is longer than about five rows': read as at most five, and applied to the Overview's boxes. The left panel is read as an index, not a summary, so it is not cut.
3. 'The Overview fits one screen': read as a 1920 by 1080 window at 100% zoom with the left panel open, on 4BlockDrop.
4. 'The Orc's inbox moves down or collapses': read as both. It goes last and starts closed, with its count.
5. 'Waiting on you' holds what the user named: open decisions, and landed work waiting for the merge. Retro proposals the user has not decided, which the Gate already sends, are left off, because answer 7 says the Overview shows what it shows today.
6. 'What it does ... on the card's view': read as the Wiki showing the card's Behaviours section under the label 'What it does', while the card file keeps the heading 'Behaviours'.
7. PlayBooks are grouped by what each one holds, because no PlayBook says who it is for: a method means the Orc follows it, patterns mean Runners follow it, and a First Contact means it is how COPE reads existing code. 'In force first' is read as the PlayBook the settings name first. The test PlayBook kept beside the others ('for checks only') is listed with the rest, because the data holds it.
8. The strip 'what is under way and most used' is made from pattern steps only. The Orc's own unfinished work is not in the page's reads.
9. 'In the build pattern, grouped by plan' is read as grouped by plan wherever steps carry tickets, so that the page names no pattern.
10. G2's 'their cards' is read as a list of cards, with one card's text sent when asked for, not every card's text at once.
11. G4 includes a WorkBook entry's words, sent when asked for, for 'clickable and inspectable by the person'.
12. G6 also gives the numbers of the entries before and after in the same session, which the agreed 'previous / next by this Runner' needs. It sends a very large entry whole, with no cap; caps on other tools are already on the route for later.
13. 'The tickets whose paths touched it' is read as tickets whose paths fit the file. That is what a ticket was allowed to write, not what it did write.
14. Where two plans share a spec, each is named by the spec's title with its number beside it. A plan is 'finished' when every ticket in it is landed or withdrawn.
15. Fix rounds are counted as the moves of a step that took one of its rounds. 'Used up its rounds' is a step with none left. 'Stopped' is a step that ended other than landed.
16. The one search box also finds code files by their path.
17. In slice one, clicking a card type shows that type's group first in the Wiki. Groups that open and close come in slice two.

# The spec-writer's open decision, second report

The spec-writer's second report, on 2026-11-28, was `not ready` with one new decision: the user chose that the line saying what an empty kind of guidance is comes from COPE's own card on a guidance unit, and that card has a line for a Domain ontology and none for a LawBook. Its three choices: (a) take each line from where COPE's map already says it (the Domain ontology line from the guidance unit card, the LawBook line from the Runner's Guidance card, a WorkBook line from the first sentence of the shipped WorkBooks' own guide, and no line for PlayBooks); (b) first add one line for each of the four kinds to the guidance unit card, a map change on the user's word; (c) the Domain ontology line only, a LawBook showing just "none yet". It recommended (a).

The user was asked three things together, each worded so that "yes" takes the recommendation: whether it is (a); whether the spec is agreed with that answer folded in, having been told that most of its checks are a person's look at the page and that after slice one the top bar still looks as it does today; and whether to plan it at once, slice one first. The user: "looks good".

Read as yes to each of the three.
